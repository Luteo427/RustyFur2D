# Записи 127001–128000

[По модулям](README.md) · [Предыдущий том](symbols-0127.md) · [Следующий том](symbols-0129.md)

<a id="sym-127001"></a>

## FCompositeDetailKeyframeHandler::GetSequencers

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.cpp, строка 11 · function

```
TArray<TWeakPtr<ISequencer>> FCompositeDetailKeyframeHandler::GetSequencers() const
```

AST · строки 11–14

```
13 Возвращает FLevelEditorSequencerIntegration::Get().GetSequencers()
```

<a id="sym-127002"></a>

## FCompositeDetailKeyframeHandler::IsPropertyKeyable

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.cpp, строка 16 · function

```
bool FCompositeDetailKeyframeHandler::IsPropertyKeyable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

AST · строки 16–30

```
18 Объявляет — FCanKeyPropertyParams CanKeyPropertyParams(InObjectClass, PropertyHandle);
20 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : GetSequencers())
22   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
23   Если (Sequencer.IsValid() && Sequencer->CanKeyProperty(CanKeyPropertyParams) && !Sequencer->IsReadOnly())
25     Возвращает true
29 Возвращает false
```

<a id="sym-127003"></a>

## FCompositeDetailKeyframeHandler::IsPropertyKeyingEnabled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.cpp, строка 32 · function

```
bool FCompositeDetailKeyframeHandler::IsPropertyKeyingEnabled() const
```

AST · строки 32–44

```
34 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : GetSequencers())
36   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
37   Если (Sequencer.IsValid() && Sequencer->GetFocusedMovieSceneSequence() && Sequencer->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly)
39     Возвращает true
43 Возвращает false
```

<a id="sym-127004"></a>

## FCompositeDetailKeyframeHandler::IsPropertyAnimated

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.cpp, строка 46 · function

```
bool FCompositeDetailKeyframeHandler::IsPropertyAnimated(const IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

AST · строки 46–92

```
48 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : GetSequencers())
50   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
51   Если (Sequencer.IsValid() && Sequencer->GetFocusedMovieSceneSequence())
53     Объявляет — constexpr bool bCreateHandleIfMissing = false;
54     Объявляет — FGuid ObjectHandle = Sequencer->GetHandleToObject(ParentObject, bCreateHandleIfMissing);
55     Если (ObjectHandle.IsValid())
57       Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
63       Объявляет — FProperty* LeafProperty = PropertyHandle.GetProperty();
64       Если (!LeafProperty)
66         Переходит к следующей итерации — continue;
69       Объявляет — TArray<FProperty*> PropertyChain;
70       Вызывает PropertyChain.Add(LeafProperty)
71       Цикл — for (TSharedPtr<IPropertyHandle> Current = PropertyHandle.GetParentHandle(); Current.IsValid() && Current->GetProperty(); Current = Current->GetParentHandle())
73         Вызывает PropertyChain.Add(Current->GetProperty())
76       Объявляет — TSharedRef<FPropertyPath> PropertyPath = FPropertyPath::CreateEmpty();
77       Цикл — for (int32 Index = PropertyChain.Num() - 1; Index >= 0; --Index)
79         Вызывает PropertyPath->AddProperty(FPropertyInfo(PropertyChain[Index]))
81       Объявляет — FName PropertyName(*PropertyPath->ToString(TEXT(".")));
83       Если (MovieScene->FindTrack(UMovieSceneTrack::StaticClass(), ObjectHandle, PropertyName) != nullptr)
85         Возвращает true
91 Возвращает false
```

<a id="sym-127005"></a>

## FCompositeDetailKeyframeHandler::OnKeyPropertyClicked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.cpp, строка 94 · function

```
void FCompositeDetailKeyframeHandler::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

AST · строки 94–114

```
96 Объявляет — TArray<UObject*> Objects;
97 Вызывает KeyedPropertyHandle.GetOuterObjects(Objects)
99 Объявляет — TArray<UObject*> EachObject;
100 Вызывает EachObject.SetNum(1)
101 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : GetSequencers())
103   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
104   Если (Sequencer.IsValid())
106     Перебор — for (UObject* Object : Objects)
108       Записывает в EachObject[0] значение Object
109       Объявляет — FKeyPropertyParams KeyPropertyParams(EachObject, KeyedPropertyHandle, ESequencerKeyMode::ManualKeyForced);
110       Вызывает Sequencer->KeyProperty(KeyPropertyParams)
```

<a id="sym-127006"></a>

## FCompositeDetailKeyframeHandler::GetPropertyKeyedStatus

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.cpp, строка 116 · function

```
EPropertyKeyedStatus FCompositeDetailKeyframeHandler::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

AST · строки 116–129

```
118 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
119 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : GetSequencers())
121   Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
123     Объявляет — EPropertyKeyedStatus NewKeyedStatus = Sequencer->GetPropertyKeyedStatus(PropertyHandle);
124     Записывает в KeyedStatus значение FMath::Max(KeyedStatus, NewKeyedStatus)
128 Возвращает KeyedStatus
```

<a id="sym-127007"></a>

## FCompositeDetailKeyframeHandler::IsPropertyKeyable

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.h, строка 17 · prototype

```
bool FCompositeDetailKeyframeHandler::IsPropertyKeyable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127002)

<a id="sym-127008"></a>

## FCompositeDetailKeyframeHandler::IsPropertyKeyingEnabled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.h, строка 18 · prototype

```
bool FCompositeDetailKeyframeHandler::IsPropertyKeyingEnabled() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127003)

<a id="sym-127009"></a>

## FCompositeDetailKeyframeHandler::IsPropertyAnimated

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.h, строка 19 · prototype

```
bool FCompositeDetailKeyframeHandler::IsPropertyAnimated(const IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127004)

<a id="sym-127010"></a>

## FCompositeDetailKeyframeHandler::OnKeyPropertyClicked

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.h, строка 20 · prototype

```
void FCompositeDetailKeyframeHandler::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

[Разбор связанной реализации](symbols-0128.md#sym-127005)

<a id="sym-127011"></a>

## FCompositeDetailKeyframeHandler::GetPropertyKeyedStatus

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.h, строка 21 · prototype

```
EPropertyKeyedStatus FCompositeDetailKeyframeHandler::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127006)

<a id="sym-127012"></a>

## FCompositeDetailKeyframeHandler::GetSequencers

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Sequencer/CompositeDetailKeyframeHandler.h, строка 24 · prototype

```
TArray<TWeakPtr<ISequencer>> FCompositeDetailKeyframeHandler::GetSequencers() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127001)

<a id="sym-127013"></a>

## FCompositeLayerPassListOwner::FCompositeLayerPassListOwner

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 10 · function

```
FCompositeLayerPassListOwner::FCompositeLayerPassListOwner(const TWeakObjectPtr<UCompositeLayerBase> & InLayer)
```

AST · строки 10–13

```
11 Инициализирует — : Layer(InLayer)
12 Пустое тело функции.
```

<a id="sym-127014"></a>

## FCompositeLayerPassListOwner::IsObjectValid

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 15 · function

```
bool FCompositeLayerPassListOwner::IsObjectValid()
```

Возвращает результат Layer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает Layer.IsValid()
```

<a id="sym-127015"></a>

## FCompositeLayerPassListOwner::GetObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 20 · function

```
TStrongObjectPtr<UObject> FCompositeLayerPassListOwner::GetObject()
```

Возвращает результат Layer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает Layer.Pin()
```

<a id="sym-127016"></a>

## FCompositeLayerPassListOwner::IsPassListPropertyName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 25 · function

```
bool FCompositeLayerPassListOwner::IsPassListPropertyName(const FName & InPropertyName)
```

AST · строки 25–28

```
27 Возвращает InPropertyName == GET_MEMBER_NAME_CHECKED(UCompositeLayerBase, LayerPasses)
```

<a id="sym-127017"></a>

## FCompositeLayerPassListOwner::IsValidPassIndex

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 30 · function

```
bool FCompositeLayerPassListOwner::IsValidPassIndex(int32 InGroupIndex,int32 InPassIndex)
```

AST · строки 30–35

```
32 Если (InGroupIndex != INDEX_NONE)
32   Возвращает false
33 Объявляет — TStrongObjectPtr<UCompositeLayerBase> Pinned = Layer.Pin();
34 Возвращает Pinned.IsValid() && Pinned->LayerPasses.IsValidIndex(InPassIndex)
```

<a id="sym-127018"></a>

## FCompositeLayerPassListOwner::GetPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 37 · function

```
UCompositePassBase * FCompositeLayerPassListOwner::GetPass(int32 InGroupIndex,int32 InPassIndex)
```

AST · строки 37–43

```
39 Если (InGroupIndex != INDEX_NONE)
39   Возвращает nullptr
40 Объявляет — TStrongObjectPtr<UCompositeLayerBase> Pinned = Layer.Pin();
41 Если (!Pinned.IsValid() || !Pinned->LayerPasses.IsValidIndex(InPassIndex))
41   Возвращает nullptr
42 Возвращает Pinned->LayerPasses[InPassIndex]
```

<a id="sym-127019"></a>

## FCompositeLayerPassListOwner::GetPassesForGroup

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 45 · function

```
TArray<TObjectPtr<UCompositePassBase>> & FCompositeLayerPassListOwner::GetPassesForGroup(int32 InGroupIndex)
```

Границы Ctags · строки 45–50

```
47 Объявляет — TStrongObjectPtr<UCompositeLayerBase> Pinned = Layer.Pin();
48 Вызывает check(Pinned.IsValid())
49 Возвращает Pinned->LayerPasses
```

<a id="sym-127020"></a>

## FCompositeLayerPassListOwner::CanAddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 52 · function

```
bool FCompositeLayerPassListOwner::CanAddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex) const
```

AST · строки 52–62

```
54 Если (InGroupIndex != INDEX_NONE)
54   Возвращает false
55 Объявляет — TStrongObjectPtr<UCompositeLayerBase> Pinned = Layer.Pin();
56 Если (!Pinned.IsValid())
56   Возвращает false
58 Объявляет — FProperty* Prop = GetPassListProperty();
59 Объявляет — TArray<const UClass*> Allowed, Disallowed;
60 Вызывает PropertyEditorUtils::GetAllowedAndDisallowedClasses({ Pinned.Get() }, *Prop, Allowed, Disallowed, false)
61 Возвращает (Allowed.IsEmpty() || Allowed.Contains(InPassClass)) && !Disallowed.Contains(InPassClass)
```

<a id="sym-127021"></a>

## FCompositeLayerPassListOwner::AddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 64 · function

```
int32 FCompositeLayerPassListOwner::AddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex)
```

AST · строки 64–81

```
66 Если (InGroupIndex != INDEX_NONE)
66   Возвращает INDEX_NONE
67 Объявляет — TStrongObjectPtr<UCompositeLayerBase> Pinned = Layer.Pin();
68 Если (!Pinned.IsValid())
68   Возвращает INDEX_NONE
70 Объявляет — const int32 ClampedIndex = FMath::Clamp(InPassIndex, 0, Pinned->LayerPasses.Num());
72 Вызывает Pinned->Modify()
73 Объявляет — UCompositePassBase* NewPass = NewObject<UCompositePassBase>(Pinned.Get(), InPassClass, NAME_None, RF_Transactional);
75 Объявляет — FProperty* Prop = GetPassListProperty();
76 Вызывает Pinned->PreEditChange(Prop)
77 Объявляет — int32 NewIndex = Pinned->LayerPasses.Insert(NewPass, ClampedIndex);
78 Объявляет — FPropertyChangedEvent Event(Prop, EPropertyChangeType::ArrayAdd);
79 Вызывает Pinned->PostEditChangeProperty(Event)
80 Возвращает NewIndex
```

<a id="sym-127022"></a>

## FCompositeLayerPassListOwner::CopyPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 83 · function

```
TArray<int32> FCompositeLayerPassListOwner::CopyPasses(const TArray<UCompositePassBase * > & InPassesToCopy,int32 InGroupIndex,int32 InPassIndex)
```

AST · строки 83–107

```
85 Объявляет — TArray<int32> Out;
86 Если (InGroupIndex != INDEX_NONE)
86   Возвращает Out
87 Объявляет — TStrongObjectPtr<UCompositeLayerBase> Pinned = Layer.Pin();
88 Если (!Pinned.IsValid())
88   Возвращает Out
90 Вызывает Pinned->Modify()
92 Объявляет — FProperty* Prop = GetPassListProperty();
93 Вызывает Pinned->PreEditChange(Prop)
95 Объявляет — int32 Dest = FMath::Clamp(InPassIndex, 0, Pinned->LayerPasses.Num());
96 Перебор — for (UCompositePassBase* Pass : InPassesToCopy)
98   Объявляет — UCompositePassBase* Copy = DuplicateObject(Pass, Pinned.Get());
99   Вызывает Copy->SetFlags(RF_Transactional)
100   Вызывает Out.Add(Pinned->LayerPasses.Insert(Copy, Dest))
101   Операция — ++Dest
104 Объявляет — FPropertyChangedEvent Event(Prop, EPropertyChangeType::ArrayAdd);
105 Вызывает Pinned->PostEditChangeProperty(Event)
106 Возвращает Out
```

<a id="sym-127023"></a>

## FCompositeLayerPassListOwner::MovePass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 109 · function

```
void FCompositeLayerPassListOwner::MovePass(int32 InSourceGroupIndex,int32 InSourcePassIndex,int32 InDestGroupIndex,int32 InDestPassIndex)
```

AST · строки 109–127

```
111 Если (InSourceGroupIndex != INDEX_NONE || InDestGroupIndex != INDEX_NONE)
111   Завершает вызов без значения
112 Объявляет — TStrongObjectPtr<UCompositeLayerBase> Pinned = Layer.Pin();
113 Если (!Pinned.IsValid())
113   Завершает вызов без значения
114 Если (!Pinned->LayerPasses.IsValidIndex(InSourcePassIndex))
114   Завершает вызов без значения
116 Вызывает Pinned->Modify()
117 Объявляет — FProperty* Prop = GetPassListProperty();
118 Объявляет — UCompositePassBase* Pass = Pinned->LayerPasses[InSourcePassIndex];
121 Вызывает Pinned->PreEditChange(Prop)
122 Вызывает Pinned->LayerPasses.RemoveAt(InSourcePassIndex)
123 Вызывает Pinned->LayerPasses.Insert(Pass, FMath::Clamp(InDestPassIndex, 0, Pinned->LayerPasses.Num()))
125 Объявляет — FPropertyChangedEvent Event(Prop, EPropertyChangeType::ArrayMove);
126 Вызывает Pinned->PostEditChangeProperty(Event)
```

<a id="sym-127024"></a>

## FCompositeLayerPassListOwner::RemovePasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 129 · function

```
void FCompositeLayerPassListOwner::RemovePasses(int32 InGroupIndex,const TArray<int32> & InPassIndices)
```

AST · строки 129–158

```
131 Если (InGroupIndex != INDEX_NONE)
131   Завершает вызов без значения
132 Объявляет — TStrongObjectPtr<UCompositeLayerBase> Pinned = Layer.Pin();
133 Если (!Pinned.IsValid())
133   Завершает вызов без значения
135 Вызывает Pinned->Modify()
137 Объявляет — TArray<int32> Sorted = InPassIndices;
138 Вызывает Sorted.Sort()
140 Объявляет — FProperty* Prop = GetPassListProperty();
141 Вызывает Pinned->PreEditChange(Prop)
143 Цикл — for (int32 i = Sorted.Num() - 1; i >= 0; --i)
145   Если (!Pinned->LayerPasses.IsValidIndex(Sorted[i]))
145     Переходит к следующей итерации — continue;
146   Объявляет — TObjectPtr<UCompositePassBase>& PassToRemove = Pinned->LayerPasses[Sorted[i]];
147   Если (IsValid(PassToRemove))
149     Вызывает PassToRemove->Modify()
150     Вызывает PassToRemove->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
152   Вызывает Pinned->LayerPasses.RemoveAt(Sorted[i], EAllowShrinking::No)
155 Вызывает Pinned->LayerPasses.Shrink()
156 Объявляет — FPropertyChangedEvent Event(Prop, EPropertyChangeType::ArrayRemove);
157 Вызывает Pinned->PostEditChangeProperty(Event)
```

<a id="sym-127025"></a>

## FCompositeLayerPassListOwner::GetPassListProperty

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.cpp, строка 160 · function

```
FProperty * FCompositeLayerPassListOwner::GetPassListProperty()
```

AST · строки 160–163

```
162 Возвращает FindFProperty<FProperty>(UCompositeLayerBase::StaticClass(), GET_MEMBER_NAME_CHECKED(UCompositeLayerBase, LayerPasses))
```

<a id="sym-127026"></a>

## FCompositeLayerPassListOwner::FCompositeLayerPassListOwner

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 18 · prototype

```
FCompositeLayerPassListOwner::FCompositeLayerPassListOwner(const TWeakObjectPtr<UCompositeLayerBase> & InLayer)
```

[Разбор связанной реализации](symbols-0128.md#sym-127013)

<a id="sym-127027"></a>

## FCompositeLayerPassListOwner::IsObjectValid

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 20 · prototype

```
bool FCompositeLayerPassListOwner::IsObjectValid()
```

[Разбор связанной реализации](symbols-0128.md#sym-127014)

<a id="sym-127028"></a>

## FCompositeLayerPassListOwner::GetObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 21 · prototype

```
TStrongObjectPtr<UObject> FCompositeLayerPassListOwner::GetObject()
```

[Разбор связанной реализации](symbols-0128.md#sym-127015)

<a id="sym-127029"></a>

## FCompositeLayerPassListOwner::IsPassListPropertyName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 22 · prototype

```
bool FCompositeLayerPassListOwner::IsPassListPropertyName(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0128.md#sym-127016)

<a id="sym-127030"></a>

## FCompositeLayerPassListOwner::IsValidPassIndex

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 23 · prototype

```
bool FCompositeLayerPassListOwner::IsValidPassIndex(int32 InGroupIndex,int32 InPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127017)

<a id="sym-127031"></a>

## FCompositeLayerPassListOwner::GetPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 24 · prototype

```
UCompositePassBase * FCompositeLayerPassListOwner::GetPass(int32 InGroupIndex,int32 InPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127018)

<a id="sym-127032"></a>

## FCompositeLayerPassListOwner::GetNumGroups

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 25 · function

```
int32 FCompositeLayerPassListOwner::GetNumGroups() const
```

AST · строки 25–25

```
25 Возвращает INDEX_NONE
```

<a id="sym-127033"></a>

## FCompositeLayerPassListOwner::GetPassesForGroup

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 26 · prototype

```
TArray<TObjectPtr<UCompositePassBase>> & FCompositeLayerPassListOwner::GetPassesForGroup(int32 InGroupIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127019)

<a id="sym-127034"></a>

## FCompositeLayerPassListOwner::GetGroupFilterString

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 28 · function

```
FString FCompositeLayerPassListOwner::GetGroupFilterString(int32 InGroupIndex)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("")
```

<a id="sym-127035"></a>

## FCompositeLayerPassListOwner::GetGroupIcon

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 29 · function

```
const FSlateBrush * FCompositeLayerPassListOwner::GetGroupIcon(int32 InGroupIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-127036"></a>

## FCompositeLayerPassListOwner::GetGroupDisplayName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 30 · function

```
FText FCompositeLayerPassListOwner::GetGroupDisplayName(int32 InGroupIndex)
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FText::GetEmpty()
```

<a id="sym-127037"></a>

## FCompositeLayerPassListOwner::GetGroupFilterConfig

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 31 · function

```
FGroupFilterConfig FCompositeLayerPassListOwner::GetGroupFilterConfig(int32 InGroupIndex)
```

Возвращает результат FGroupFilterConfig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает FGroupFilterConfig()
```

<a id="sym-127038"></a>

## FCompositeLayerPassListOwner::GetDefaultGroupForNewPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 32 · function

```
int32 FCompositeLayerPassListOwner::GetDefaultGroupForNewPass(const UClass * InPassClass) const
```

AST · строки 32–32

```
32 Возвращает INDEX_NONE
```

<a id="sym-127039"></a>

## FCompositeLayerPassListOwner::CanAddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 34 · prototype

```
bool FCompositeLayerPassListOwner::CanAddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127020)

<a id="sym-127040"></a>

## FCompositeLayerPassListOwner::AddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 35 · prototype

```
int32 FCompositeLayerPassListOwner::AddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127021)

<a id="sym-127041"></a>

## FCompositeLayerPassListOwner::CopyPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 36 · prototype

```
TArray<int32> FCompositeLayerPassListOwner::CopyPasses(const TArray<UCompositePassBase * > & InPassesToCopy,int32 InGroupIndex,int32 InPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127022)

<a id="sym-127042"></a>

## FCompositeLayerPassListOwner::MovePass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 37 · prototype

```
void FCompositeLayerPassListOwner::MovePass(int32 InSourceGroupIndex,int32 InSourcePassIndex,int32 InDestGroupIndex,int32 InDestPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127023)

<a id="sym-127043"></a>

## FCompositeLayerPassListOwner::RemovePasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 38 · prototype

```
void FCompositeLayerPassListOwner::RemovePasses(int32 InGroupIndex,const TArray<int32> & InPassIndices)
```

[Разбор связанной реализации](symbols-0128.md#sym-127024)

<a id="sym-127044"></a>

## FCompositeLayerPassListOwner::GetPassListProperty

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositeLayerPassListOwner.h, строка 41 · prototype

```
FProperty * FCompositeLayerPassListOwner::GetPassListProperty()
```

[Разбор связанной реализации](symbols-0128.md#sym-127025)

<a id="sym-127045"></a>

## FCompositePlatePassListOwner::IsObjectValid

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 13 · function

```
bool FCompositePlatePassListOwner::IsObjectValid()
```

Возвращает результат Plate.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Plate.IsValid()
```

<a id="sym-127046"></a>

## FCompositePlatePassListOwner::GetObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 18 · function

```
TStrongObjectPtr<UObject> FCompositePlatePassListOwner::GetObject()
```

Возвращает результат Plate.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает Plate.Pin()
```

<a id="sym-127047"></a>

## FCompositePlatePassListOwner::IsPassListPropertyName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 23 · function

```
bool FCompositePlatePassListOwner::IsPassListPropertyName(const FName & InPropertyName)
```

AST · строки 23–28

```
25 Возвращает InPropertyName == GET_MEMBER_NAME_CHECKED(UCompositeLayerPlate, MediaPasses) || InPropertyName == GET_MEMBER_NAME_CHECKED(UCompositeLayerPlate, LayerPasses)
```

<a id="sym-127048"></a>

## FCompositePlatePassListOwner::IsValidPassIndex

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 30 · function

```
bool FCompositePlatePassListOwner::IsValidPassIndex(int32 InGroupIndex,int32 InPassIndex)
```

AST · строки 30–39

```
32 Если (!Plate.IsValid())
34   Возвращает false
37 Объявляет — TArray<TObjectPtr<UCompositePassBase>>& PassList = GetPassList((EPassType)InGroupIndex);
38 Возвращает PassList.IsValidIndex(InPassIndex)
```

<a id="sym-127049"></a>

## FCompositePlatePassListOwner::GetPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 41 · function

```
UCompositePassBase * FCompositePlatePassListOwner::GetPass(int32 InGroupIndex,int32 InPassIndex)
```

AST · строки 41–56

```
43 Если (!Plate.IsValid())
45   Возвращает nullptr
48 Объявляет — TArray<TObjectPtr<UCompositePassBase>>& PassList = GetPassList((EPassType)InGroupIndex);
50 Если (!PassList.IsValidIndex(InPassIndex))
52   Возвращает nullptr
55 Возвращает PassList[InPassIndex]
```

<a id="sym-127050"></a>

## FCompositePlatePassListOwner::GetPassesForGroup

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 58 · function

```
TArray<TObjectPtr<UCompositePassBase>> & FCompositePlatePassListOwner::GetPassesForGroup(int32 InGroupIndex)
```

Границы Ctags · строки 58–61

```
60 Возвращает GetPassList((EPassType)InGroupIndex)
```

<a id="sym-127051"></a>

## FCompositePlatePassListOwner::GetGroupFilterString

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 63 · function

```
FString FCompositePlatePassListOwner::GetGroupFilterString(int32 InGroupIndex)
```

AST · строки 63–72

```
65 Объявляет — static FString PassTypeFilterStrings[] = { TEXT("Layer Passes"), TEXT("Media Passes") };
71 Возвращает PassTypeFilterStrings[InGroupIndex]
```

<a id="sym-127052"></a>

## FCompositePlatePassListOwner::GetGroupIcon

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 74 · function

```
const FSlateBrush * FCompositePlatePassListOwner::GetGroupIcon(int32 InGroupIndex)
```

AST · строки 74–83

```
76 Объявляет — static const FSlateBrush* PassTypeIcons[] = { FCompositeEditorStyle::Get().GetBrush("CompositeEditor.Passes.Layer"), FCompositeEditorStyle::Get().GetBrush("CompositeEditor.Passes.Media") };
82 Возвращает PassTypeIcons[InGroupIndex]
```

<a id="sym-127053"></a>

## FCompositePlatePassListOwner::GetGroupDisplayName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 85 · function

```
FText FCompositePlatePassListOwner::GetGroupDisplayName(int32 InGroupIndex)
```

AST · строки 85–94

```
87 Объявляет — static FText PassTypeLabels[] = { LOCTEXT("LayerPassTypeLabel", "Layer Passes"), LOCTEXT("MediaPassTypeLabel", "Media Passes"), };
93 Возвращает PassTypeLabels[InGroupIndex]
```

<a id="sym-127054"></a>

## FCompositePlatePassListOwner::GetGroupFilterConfig

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 96 · function

```
ICompositePassListOwner::FGroupFilterConfig FCompositePlatePassListOwner::GetGroupFilterConfig(int32 InGroupIndex)
```

AST · строки 96–105

```
98 Объявляет — static TArray<FGroupFilterConfig> PassTypeFilterConfigs = { { TEXT("LayerPassesFilter"), LOCTEXT("LayerPassesFilterName", "Layer Passes"), LOCTEXT("LayerPassesFilterToolTip", "Only show layer passes") }, { TEXT("MediaPassesFilter"), LOCTEXT("MediaPassesFilterName", "Media Passes"), LOCTEXT("MediaPassesFilterToolTip", "Only show media passes") } };
104 Возвращает PassTypeFilterConfigs[InGroupIndex]
```

<a id="sym-127055"></a>

## FCompositePlatePassListOwner::GetDefaultGroupForNewPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 107 · function

```
int32 FCompositePlatePassListOwner::GetDefaultGroupForNewPass(const UClass * InPassClass) const
```

AST · строки 107–110

```
109 Возвращает (int32)EPassType::Media
```

<a id="sym-127056"></a>

## FCompositePlatePassListOwner::CanAddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 112 · function

```
bool FCompositePlatePassListOwner::CanAddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex) const
```

AST · строки 112–131

```
114 Объявляет — TStrongObjectPtr<UCompositeLayerPlate> PinnedPlate = Plate.Pin();
115 Если (!PinnedPlate.IsValid())
117   Возвращает false
120 Объявляет — const EPassType DestPassType = (EPassType)InGroupIndex;
121 Объявляет — FProperty* PassListProperty = GetPassListProperty(DestPassType);
123 Объявляет — TArray<const UClass*> AllowedClassFilters;
124 Объявляет — TArray<const UClass*> DisallowedClassFilters;
125 Вызывает PropertyEditorUtils::GetAllowedAndDisallowedClasses({ PinnedPlate.Get() }, *PassListProperty, AllowedClassFilters, DisallowedClassFilters, false)
127 Объявляет — bool bIsAllowed = AllowedClassFilters.IsEmpty() || AllowedClassFilters.Contains(InPassClass);
128 Объявляет — bool bIsDisallowed = DisallowedClassFilters.Contains(InPassClass);
130 Возвращает bIsAllowed && !bIsDisallowed
```

<a id="sym-127057"></a>

## FCompositePlatePassListOwner::AddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 133 · function

```
int32 FCompositePlatePassListOwner::AddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex)
```

AST · строки 133–157

```
135 Объявляет — TStrongObjectPtr<UCompositeLayerPlate> PinnedPlate = Plate.Pin();
136 Если (!PinnedPlate.IsValid())
138   Возвращает INDEX_NONE
141 Вызывает PinnedPlate->Modify()
143 Объявляет — const EPassType DestPassType = (EPassType)InGroupIndex;
145 Объявляет — UCompositePassBase* NewPass = NewObject<UCompositePassBase>(PinnedPlate.Get(), InPassClass, NAME_None, RF_Transactional);
146 Объявляет — TArray<TObjectPtr<UCompositePassBase>>& PassList = GetPassList(DestPassType);
148 Объявляет — FProperty* PassListProperty = GetPassListProperty(DestPassType);
149 Вызывает PinnedPlate->PreEditChange(PassListProperty)
151 Объявляет — int32 NewPassIndex = PassList.Insert(NewPass, InPassIndex);
153 Объявляет — FPropertyChangedEvent PropertyChangedEvent(PassListProperty, EPropertyChangeType::ArrayAdd);
154 Вызывает PinnedPlate->PostEditChangeProperty(PropertyChangedEvent)
156 Возвращает NewPassIndex
```

<a id="sym-127058"></a>

## FCompositePlatePassListOwner::CopyPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 159 · function

```
TArray<int32> FCompositePlatePassListOwner::CopyPasses(const TArray<UCompositePassBase * > & InPassesToCopy,int32 InGroupIndex,int32 InPassIndex)
```

AST · строки 159–188

```
161 Объявляет — TArray<int32> OutNewPassIndices;
162 Объявляет — TStrongObjectPtr<UCompositeLayerPlate> PinnedPlate = Plate.Pin();
163 Если (!PinnedPlate.IsValid())
165   Возвращает OutNewPassIndices
168 Объявляет — const EPassType PassTypeToCopyTo = (EPassType)InGroupIndex;
169 Объявляет — TArray<TObjectPtr<UCompositePassBase>>& PassList = GetPassList(PassTypeToCopyTo);
171 Объявляет — FProperty* PassListProperty = GetPassListProperty(PassTypeToCopyTo);
172 Вызывает PinnedPlate->PreEditChange(PassListProperty)
174 Объявляет — int32 IndexToCopyTo = InPassIndex;
175 Перебор — for (UCompositePassBase* PassToPaste : InPassesToCopy)
177   Объявляет — UCompositePassBase* NewPass = DuplicateObject(PassToPaste, PinnedPlate.Get());
179   Объявляет — const int32 NewPassIndex = PassList.Insert(NewPass, IndexToCopyTo);
180   Вызывает OutNewPassIndices.Add(NewPassIndex)
181   Операция — ++IndexToCopyTo
184 Объявляет — FPropertyChangedEvent PropertyChangedEvent(PassListProperty, EPropertyChangeType::ArrayAdd);
185 Вызывает PinnedPlate->PostEditChangeProperty(PropertyChangedEvent)
187 Возвращает OutNewPassIndices
```

<a id="sym-127059"></a>

## FCompositePlatePassListOwner::MovePass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 190 · function

```
void FCompositePlatePassListOwner::MovePass(int32 InSourceGroupIndex,int32 InSourcePassIndex,int32 InDestGroupIndex,int32 InDestPassIndex)
```

AST · строки 190–235

```
192 Объявляет — TStrongObjectPtr<UCompositeLayerPlate> PinnedPlate = Plate.Pin();
193 Если (!PinnedPlate.IsValid())
195   Завершает вызов без значения
198 Вызывает PinnedPlate->Modify()
200 Объявляет — const EPassType SourcePassType = (EPassType)InSourceGroupIndex;
201 Объявляет — const EPassType DestPassType = (EPassType)InDestGroupIndex;
203 Объявляет — TArray<TObjectPtr<UCompositePassBase>>& SourcePassList = GetPassList(SourcePassType);
204 Объявляет — TArray<TObjectPtr<UCompositePassBase>>& DestPassList = GetPassList(DestPassType);
206 Объявляет — FProperty* SourcePassListProperty = GetPassListProperty(SourcePassType);
207 Объявляет — FProperty* DestPassListProperty = GetPassListProperty(DestPassType);
209 Объявляет — UCompositePassBase* Pass = SourcePassList[InSourcePassIndex];
211 Вызывает PinnedPlate->PreEditChange(SourcePassListProperty)
212 Вызывает SourcePassList.RemoveAt(InSourcePassIndex)
215 Если (SourcePassType != DestPassType)
217   Объявляет — FPropertyChangedEvent SourceListChangedEvent(SourcePassListProperty, EPropertyChangeType::ArrayRemove);
218   Вызывает PinnedPlate->PostEditChangeProperty(SourceListChangedEvent)
219   Вызывает PinnedPlate->PreEditChange(DestPassListProperty)
222 Вызывает DestPassList.Insert(Pass, InDestPassIndex)
225 Если (SourcePassType != DestPassType)
227   Объявляет — FPropertyChangedEvent DestListChangedEvent(DestPassListProperty, EPropertyChangeType::ArrayAdd);
228   Вызывает PinnedPlate->PostEditChangeProperty(DestListChangedEvent)
230 Иначе
232   Объявляет — FPropertyChangedEvent MoveChangedEvent(SourcePassListProperty, EPropertyChangeType::ArrayMove);
233   Вызывает PinnedPlate->PostEditChangeProperty(MoveChangedEvent)
```

<a id="sym-127060"></a>

## FCompositePlatePassListOwner::RemovePasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 237 · function

```
void FCompositePlatePassListOwner::RemovePasses(int32 InGroupIndex,const TArray<int32> & InPassIndices)
```

AST · строки 237–275

```
239 Объявляет — TStrongObjectPtr<UCompositeLayerPlate> PinnedPlate = Plate.Pin();
240 Если (!PinnedPlate.IsValid())
242   Завершает вызов без значения
246 Объявляет — TArray<int32> SortedPassIndices = InPassIndices;
247 Вызывает SortedPassIndices.Sort()
249 Объявляет — const EPassType PassType = (EPassType)InGroupIndex;
250 Объявляет — TArray<TObjectPtr<UCompositePassBase>>& PassList = GetPassList(PassType);
252 Объявляет — FProperty* PassListProperty = GetPassListProperty(PassType);
253 Вызывает PinnedPlate->PreEditChange(PassListProperty)
255 Цикл — for (int32 Index = SortedPassIndices.Num() - 1; Index >= 0; --Index)
257   Объявляет — const int32 PassIndex = SortedPassIndices[Index];
261   Объявляет — TObjectPtr<UCompositePassBase>& PassToRemove = PassList[PassIndex];
262   Если (IsValid(PassToRemove))
264     Вызывает PassToRemove->Modify()
265     Вызывает PassToRemove->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
268   Вызывает PassList.RemoveAt(PassIndex, EAllowShrinking::No)
271 Вызывает PassList.Shrink()
273 Объявляет — FPropertyChangedEvent PropertyChangedEvent(PassListProperty, EPropertyChangeType::ArrayRemove);
274 Вызывает PinnedPlate->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-127061"></a>

## FCompositePlatePassListOwner::GetPassList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 277 · function

```
TArray<TObjectPtr<UCompositePassBase>> & FCompositePlatePassListOwner::GetPassList(EPassType InPassType)
```

Границы Ctags · строки 277–291

```
279 Объявляет — TStrongObjectPtr<UCompositeLayerPlate> PinnedPlate = Plate.Pin();
280 Вызывает check(PinnedPlate.IsValid())
282 Выбор ветви — switch (InPassType)
284   Ветка EPassType::Media
285     Возвращает PinnedPlate->MediaPasses
287   Ветка EPassType::Layer
288   Ветка default
289     Возвращает PinnedPlate->LayerPasses
```

<a id="sym-127062"></a>

## FCompositePlatePassListOwner::GetPassListProperty

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.cpp, строка 293 · function

```
FProperty * FCompositePlatePassListOwner::GetPassListProperty(EPassType InPassType)
```

AST · строки 293–305

```
295 Выбор ветви — switch (InPassType)
297   Ветка EPassType::Media
298     Возвращает FindFProperty<FProperty>(UCompositeLayerPlate::StaticClass(), GET_MEMBER_NAME_CHECKED(UCompositeLayerPlate, MediaPasses))
300   Ветка EPassType::Layer
301   Ветка default
303     Возвращает FindFProperty<FProperty>(UCompositeLayerBase::StaticClass(), GET_MEMBER_NAME_CHECKED(UCompositeLayerBase, LayerPasses))
```

<a id="sym-127063"></a>

## FCompositePlatePassListOwner::FCompositePlatePassListOwner

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 21 · function

```
FCompositePlatePassListOwner::FCompositePlatePassListOwner(const TWeakObjectPtr<UCompositeLayerPlate> & InPlate)
```

AST · строки 21–23

```
22 Инициализирует — : Plate(InPlate)
23 Пустое тело функции.
```

<a id="sym-127064"></a>

## FCompositePlatePassListOwner::IsObjectValid

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 28 · prototype

```
bool FCompositePlatePassListOwner::IsObjectValid()
```

[Разбор связанной реализации](symbols-0128.md#sym-127045)

<a id="sym-127065"></a>

## FCompositePlatePassListOwner::GetObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 29 · prototype

```
TStrongObjectPtr<UObject> FCompositePlatePassListOwner::GetObject()
```

[Разбор связанной реализации](symbols-0128.md#sym-127046)

<a id="sym-127066"></a>

## FCompositePlatePassListOwner::IsPassListPropertyName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 30 · prototype

```
bool FCompositePlatePassListOwner::IsPassListPropertyName(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0128.md#sym-127047)

<a id="sym-127067"></a>

## FCompositePlatePassListOwner::IsValidPassIndex

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 32 · prototype

```
bool FCompositePlatePassListOwner::IsValidPassIndex(int32 InGroupIndex,int32 InPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127048)

<a id="sym-127068"></a>

## FCompositePlatePassListOwner::GetPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 33 · prototype

```
UCompositePassBase * FCompositePlatePassListOwner::GetPass(int32 InGroupIndex,int32 InPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127049)

<a id="sym-127069"></a>

## FCompositePlatePassListOwner::GetNumGroups

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 34 · function

```
int32 FCompositePlatePassListOwner::GetNumGroups() const
```

AST · строки 34–34

```
34 Возвращает (int32)EPassType::MAX
```

<a id="sym-127070"></a>

## FCompositePlatePassListOwner::GetPassesForGroup

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 35 · prototype

```
TArray<TObjectPtr<UCompositePassBase>> & FCompositePlatePassListOwner::GetPassesForGroup(int32 InGroupIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127050)

<a id="sym-127071"></a>

## FCompositePlatePassListOwner::GetGroupFilterString

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 37 · prototype

```
FString FCompositePlatePassListOwner::GetGroupFilterString(int32 InGroupIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127051)

<a id="sym-127072"></a>

## FCompositePlatePassListOwner::GetGroupIcon

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 38 · prototype

```
const FSlateBrush * FCompositePlatePassListOwner::GetGroupIcon(int32 InGroupIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127052)

<a id="sym-127073"></a>

## FCompositePlatePassListOwner::GetGroupDisplayName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 39 · prototype

```
FText FCompositePlatePassListOwner::GetGroupDisplayName(int32 InGroupIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127053)

<a id="sym-127074"></a>

## FCompositePlatePassListOwner::GetGroupFilterConfig

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 40 · prototype

```
FGroupFilterConfig FCompositePlatePassListOwner::GetGroupFilterConfig(int32 InGroupIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127054)

<a id="sym-127075"></a>

## FCompositePlatePassListOwner::GetDefaultGroupForNewPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 42 · prototype

```
int32 FCompositePlatePassListOwner::GetDefaultGroupForNewPass(const UClass * InPassClass) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127055)

<a id="sym-127076"></a>

## FCompositePlatePassListOwner::CanAddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 43 · prototype

```
bool FCompositePlatePassListOwner::CanAddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127056)

<a id="sym-127077"></a>

## FCompositePlatePassListOwner::AddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 44 · prototype

```
int32 FCompositePlatePassListOwner::AddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127057)

<a id="sym-127078"></a>

## FCompositePlatePassListOwner::CopyPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 45 · prototype

```
TArray<int32> FCompositePlatePassListOwner::CopyPasses(const TArray<UCompositePassBase * > & InPassesToCopy,int32 InGroupIndex,int32 InPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127058)

<a id="sym-127079"></a>

## FCompositePlatePassListOwner::MovePass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 46 · prototype

```
void FCompositePlatePassListOwner::MovePass(int32 InSourceGroupIndex,int32 InSourcePassIndex,int32 InDestGroupIndex,int32 InDestPassIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127059)

<a id="sym-127080"></a>

## FCompositePlatePassListOwner::RemovePasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 47 · prototype

```
void FCompositePlatePassListOwner::RemovePasses(int32 InGroupIndex,const TArray<int32> & InPassIndices)
```

[Разбор связанной реализации](symbols-0128.md#sym-127060)

<a id="sym-127081"></a>

## FCompositePlatePassListOwner::GetPassList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 53 · prototype

```
TArray<TObjectPtr<UCompositePassBase>> & FCompositePlatePassListOwner::GetPassList(EPassType InPassType)
```

[Разбор связанной реализации](symbols-0128.md#sym-127061)

Комментарий исходника

```
Gets a reference to the pass list that corresponds to the specified pass type in the plate. The plate pointer must be valid to call properly
```

<a id="sym-127082"></a>

## FCompositePlatePassListOwner::GetPassListProperty

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/CompositePlatePassListOwner.h, строка 56 · prototype

```
FProperty * FCompositePlatePassListOwner::GetPassListProperty(EPassType InPassType)
```

[Разбор связанной реализации](symbols-0128.md#sym-127062)

Комментарий исходника

```
Gets the FProperty object for the list that corresponds to the specified pass type in the plate
```

<a id="sym-127083"></a>

## FCompositeActorPickerSelectedColumn::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 25 · prototype

```
FCompositeActorPickerSelectedColumn::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnGetActorSelected,AActor *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnGetActorSelected,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-127084"></a>

## FCompositeActorPickerSelectedColumn::DECLARE_DELEGATE_TwoParams

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 26 · prototype

```
FCompositeActorPickerSelectedColumn::DECLARE_DELEGATE_TwoParams(FOnActorSelected,AActor *,bool)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActorSelected,AActor *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-127085"></a>

## FCompositeActorPickerSelectedColumn::DECLARE_DELEGATE_TwoParams

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 27 · prototype

```
FCompositeActorPickerSelectedColumn::DECLARE_DELEGATE_TwoParams(FOnAllActorsSelected,const TArray<AActor * > &,bool)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAllActorsSelected,const TArray<AActor * > &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-127086"></a>

## FCompositeActorPickerSelectedColumn::FCompositeActorPickerSelectedColumn

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 30 · function

```
FCompositeActorPickerSelectedColumn::FCompositeActorPickerSelectedColumn(ISceneOutliner & InSceneOutliner)
```

AST · строки 30–33

```
32 Записывает в SceneOutliner значение StaticCastSharedRef<ISceneOutliner>(InSceneOutliner.AsShared())
```

<a id="sym-127087"></a>

## FCompositeActorPickerSelectedColumn::GetID

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 35 · function

```
FName FCompositeActorPickerSelectedColumn::GetID()
```

AST · строки 35–35

```
35 Возвращает "IsSelected"
```

<a id="sym-127088"></a>

## FCompositeActorPickerSelectedColumn::GetColumnID

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 38 · function

```
FName FCompositeActorPickerSelectedColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetID()
```

<a id="sym-127089"></a>

## FCompositeActorPickerSelectedColumn::ConstructHeaderRowColumn

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 43 · function

```
SHeaderRow::FColumn::FArguments FCompositeActorPickerSelectedColumn::ConstructHeaderRowColumn()
```

AST · строки 43–57

```
45 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.0f) .DefaultLabel(FText::GetEmpty()) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &FCompositeActorPickerSelectedColumn::GetHeaderCheckState) .OnCheckStateChanged(this, &FCompositeActorPickerSelectedColumn::OnHeaderCheckStateChangedHandler) ]
```

<a id="sym-127090"></a>

## FCompositeActorPickerSelectedColumn::ConstructRowWidget

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 59 · function

```
const TSharedRef<SWidget> FCompositeActorPickerSelectedColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef InTreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 59–69

```
61 Если (InTreeItem->IsA<FActorTreeItem>())
63   Возвращает SNew(SCheckBox) .IsChecked(this, &FCompositeActorPickerSelectedColumn::GetTreeItemSelectedCheckState, InTreeItem) .OnCheckStateChanged(this, &FCompositeActorPickerSelectedColumn::OnTreeItemSelectedCheckStateChanged, InTreeItem)
68 Возвращает SNullWidget::NullWidget
```

<a id="sym-127091"></a>

## FCompositeActorPickerSelectedColumn::ForEachOutlinerActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 74 · function

```
void FCompositeActorPickerSelectedColumn::ForEachOutlinerActor(TFunctionRef<void (AActor *)> Visitor) const
```

AST · строки 74–109

```
76 Объявляет — TSharedPtr<ISceneOutliner> Outliner = SceneOutliner.Pin();
77 Если (!Outliner.IsValid())
79   Завершает вызов без значения
83 Объявляет — TFunction<void(const ISceneOutlinerTreeItem&)> VisitItem = [&](const ISceneOutlinerTreeItem& InItem) { if (const FActorTreeItem* ActorTreeItem = InItem.CastTo<FActorTreeItem>()) { if (TStrongObjectPtr<AActor> PinnedActor = ActorTreeItem->Actor.Pin()) { Visitor(PinnedActor.Get()); } } for (const TWeakPtr<ISceneOutlinerTreeItem>& ChildWeak : InItem.GetChildren()) { if (TSharedPtr<ISceneOutlinerTreeItem> Child = ChildWeak.Pin()) { VisitItem(*Child); } } };
102 Перебор — for (const FSceneOutlinerTreeItemPtr& RootItem : Outliner->GetTree().GetRootItems())
104   Если (RootItem.IsValid())
106     Вызывает VisitItem(*RootItem)
```

<a id="sym-127092"></a>

## FCompositeActorPickerSelectedColumn::ForEachOutlinerActor::__anona8487bc10102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 84 · function

```
FCompositeActorPickerSelectedColumn::ForEachOutlinerActor::__anona8487bc10102(const ISceneOutlinerTreeItem& InItem)
```

Лямбда AST · строки 84–100

```
83 Захват лямбды — [&]
85 Если (const FActorTreeItem* ActorTreeItem = InItem.CastTo<FActorTreeItem>())
87   Если (TStrongObjectPtr<AActor> PinnedActor = ActorTreeItem->Actor.Pin())
89     Вызывает Visitor(PinnedActor.Get())
93 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& ChildWeak : InItem.GetChildren())
95   Если (TSharedPtr<ISceneOutlinerTreeItem> Child = ChildWeak.Pin())
97     Вызывает VisitItem(*Child)
```

<a id="sym-127093"></a>

## FCompositeActorPickerSelectedColumn::GetHeaderCheckState

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 112 · function

```
ECheckBoxState FCompositeActorPickerSelectedColumn::GetHeaderCheckState() const
```

AST · строки 112–140

```
114 Если (!OnGetActorSelected.IsBound())
116   Возвращает ECheckBoxState::Unchecked
119 Объявляет — bool bAnySelected = false;
120 Объявляет — bool bAnyUnselected = false;
122 Вызывает ForEachOutlinerActor([&](AActor* Actor) { if (OnGetActorSelected.Execute(Actor)) { bAnySelected = true; } else { bAnyUnselected = true; } })
134 Если (bAnySelected)
136   Возвращает bAnyUnselected ? ECheckBoxState::Undetermined : ECheckBoxState::Checked
139 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-127094"></a>

## FCompositeActorPickerSelectedColumn::GetHeaderCheckState::__anona8487bc10202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 123 · function

```
FCompositeActorPickerSelectedColumn::GetHeaderCheckState::__anona8487bc10202(AActor* Actor)
```

Лямбда AST · строки 123–132

```
122 Захват лямбды — [&]
124 Если (OnGetActorSelected.Execute(Actor))
126   Записывает в bAnySelected значение true
128 Иначе
130   Записывает в bAnyUnselected значение true
```

<a id="sym-127095"></a>

## FCompositeActorPickerSelectedColumn::OnHeaderCheckStateChangedHandler

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 143 · function

```
void FCompositeActorPickerSelectedColumn::OnHeaderCheckStateChangedHandler(ECheckBoxState InNewCheckState)
```

AST · строки 143–167

```
145 Если (!OnAllActorsSelected.IsBound() || !OnGetActorSelected.IsBound())
147   Завершает вызов без значения
151 Объявляет — TArray<AActor*> Actors;
152 Объявляет — bool bAllSelected = true;
154 Вызывает ForEachOutlinerActor([&](AActor* Actor) { Actors.Add(Actor); if (!OnGetActorSelected.Execute(Actor)) { bAllSelected = false; } })
163 Если (!Actors.IsEmpty())
165   Вызывает OnAllActorsSelected.Execute(Actors, !bAllSelected)
```

<a id="sym-127096"></a>

## FCompositeActorPickerSelectedColumn::OnHeaderCheckStateChangedHandler::__anona8487bc10302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 155 · function

```
FCompositeActorPickerSelectedColumn::OnHeaderCheckStateChangedHandler::__anona8487bc10302(AActor* Actor)
```

Лямбда AST · строки 155–161

```
154 Захват лямбды — [&]
156 Вызывает Actors.Add(Actor)
157 Если (!OnGetActorSelected.Execute(Actor))
159   Записывает в bAllSelected значение false
```

<a id="sym-127097"></a>

## FCompositeActorPickerSelectedColumn::GetTreeItemSelectedCheckState

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 169 · function

```
ECheckBoxState FCompositeActorPickerSelectedColumn::GetTreeItemSelectedCheckState(FSceneOutlinerTreeItemRef InTreeItem) const
```

AST · строки 169–187

```
171 Если (FActorTreeItem* ActorTreeItem = InTreeItem->CastTo<FActorTreeItem>())
173   Если (!OnGetActorSelected.IsBound())
175     Возвращает ECheckBoxState::Unchecked
178   Если (TStrongObjectPtr<AActor> PinnedActor = ActorTreeItem->Actor.Pin())
180     Возвращает OnGetActorSelected.Execute(PinnedActor.Get()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
183   Возвращает ECheckBoxState::Unchecked
186 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-127098"></a>

## FCompositeActorPickerSelectedColumn::OnTreeItemSelectedCheckStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 189 · function

```
void FCompositeActorPickerSelectedColumn::OnTreeItemSelectedCheckStateChanged(ECheckBoxState InNewCheckState,FSceneOutlinerTreeItemRef InTreeItem)
```

AST · строки 189–198

```
191 Если (FActorTreeItem* ActorTreeItem = InTreeItem->CastTo<FActorTreeItem>())
193   Если (TStrongObjectPtr<AActor> PinnedActor = ActorTreeItem->Actor.Pin())
195     Вызывает OnActorSelected.ExecuteIfBound(PinnedActor.Get(), InNewCheckState == ECheckBoxState::Checked)
```

<a id="sym-127099"></a>

## SCompositeActorPickerSceneOutliner::Construct

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 209 · function

```
void SCompositeActorPickerSceneOutliner::Construct(const FArguments & InArgs,const FCompositeActorPickerListRef & InActorListRef)
```

AST · строки 209–262

```
211 Записывает в ActorListRef значение InActorListRef
212 Записывает в OnActorListChanged значение InArgs._OnActorListChanged
214 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
216 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
218 Записывает в InitOptions.bShowHeaderRow значение true
219 Записывает в InitOptions.bShowSearchBox значение true
220 Записывает в InitOptions.bShowCreateNewFolder значение false
221 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
222 Записывает в InitOptions.Filters значение InArgs._SceneOutlinerFilters
226 Записывает в InitOptions.bShowTransient значение true
228 Вызывает InitOptions.ColumnMap.Add(FCompositeActorPickerSelectedColumn::GetID(), FSceneOutlinerColumnInfo( ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn::CreateLambda([this](ISceneOutliner& Outliner) { TSharedPtr<FCompositeActorPickerSelectedColumn> Column = MakeShared<FCompositeActorPickerSelectedColumn>(Outliner); Column->OnGetActorSelected.BindSP(this, &SCompositeActorPickerSceneOutliner::OnGetActorSelected); Column->OnActorSelected.BindSP(this, &SCompositeActorPickerSceneOutliner::OnActorSelected); Column->OnAllActorsSelected.BindSP(this, &SCompositeActorPickerSceneOutliner::OnAllActorsSelected); return Column.ToSharedRef(); }) ))
242 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 1))
243 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::ActorInfo(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 2))
246 Операция — ChildSlot [ SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateLambda([&](AActor* Actor) { OnActorSelected(Actor, true); FSlateApplication::Get().DismissAllMenus(); }) ) ] ]
```

<a id="sym-127100"></a>

## SCompositeActorPickerSceneOutliner::Construct::__anona8487bc10402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 232 · function

```
SCompositeActorPickerSceneOutliner::Construct::__anona8487bc10402(ISceneOutliner& Outliner)
```

Лямбда AST · строки 232–239

```
231 Захват лямбды — [this]
233 Объявляет — TSharedPtr<FCompositeActorPickerSelectedColumn> Column = MakeShared<FCompositeActorPickerSelectedColumn>(Outliner);
234 Вызывает Column->OnGetActorSelected.BindSP(this, &SCompositeActorPickerSceneOutliner::OnGetActorSelected)
235 Вызывает Column->OnActorSelected.BindSP(this, &SCompositeActorPickerSceneOutliner::OnActorSelected)
236 Вызывает Column->OnAllActorsSelected.BindSP(this, &SCompositeActorPickerSceneOutliner::OnAllActorsSelected)
238 Возвращает Column.ToSharedRef()
```

<a id="sym-127101"></a>

## SCompositeActorPickerSceneOutliner::Construct::__anona8487bc10502

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 255 · function

```
SCompositeActorPickerSceneOutliner::Construct::__anona8487bc10502(AActor* Actor)
```

Лямбда AST · строки 255–258

```
254 Захват лямбды — [&]
256 Вызывает OnActorSelected(Actor, true)
257 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-127102"></a>

## SCompositeActorPickerSceneOutliner::OnGetActorSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 264 · function

```
bool SCompositeActorPickerSceneOutliner::OnGetActorSelected(AActor * InActor)
```

AST · строки 264–272

```
266 Если (!ActorListRef.IsValid())
268   Возвращает false
271 Возвращает ActorListRef.ActorList->Contains(InActor)
```

<a id="sym-127103"></a>

## SCompositeActorPickerSceneOutliner::OnActorSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 274 · function

```
void SCompositeActorPickerSceneOutliner::OnActorSelected(AActor * InActor,bool bIsSelected)
```

AST · строки 274–325

```
276 Если (!ActorListRef.IsValid())
278   Завершает вызов без значения
281 Если (bIsSelected && !SCompositeActorPickerTable::IsAllowedActor(InActor))
283   Завершает вызов без значения
286 Объявляет — TStrongObjectPtr<UObject> PinnedListOwner = ActorListRef.ActorListOwner.Pin();
288 Объявляет — const bool bIsAdding = bIsSelected && !ActorListRef.ActorList->Contains(InActor);
289 Объявляет — const bool bIsRemoving = !bIsSelected && ActorListRef.ActorList->Contains(InActor);
291 Если (!bIsAdding && !bIsRemoving)
293   Завершает вызов без значения
296 Объявляет — FScopedTransaction SelectActorTransaction(LOCTEXT("SelectActorTransaction", "Select Actor"));
297 Вызывает PinnedListOwner->Modify()
299 Вызывает ActorListRef.NotifyPreEditChange()
300 Объявляет — int32 LastModifiedIndex = INDEX_NONE;
302 Объявляет — EPropertyChangeType::Type ChangeType = EPropertyChangeType::Unspecified;
303 Если (bIsAdding)
305   Вызывает ActorListRef.ActorList->Add(InActor)
306   Записывает в LastModifiedIndex значение ActorListRef.ActorList->Num() - 1
307   Записывает в ChangeType значение EPropertyChangeType::ArrayAdd
309 Иначе
309   Если (bIsRemoving)
311     Вызывает ActorListRef.ActorList->Remove(InActor)
312     Записывает в ChangeType значение EPropertyChangeType::ArrayRemove
315 Если (bIsAdding)
317   Объявляет — TArray<TSoftObjectPtr<AActor>> AddedActors;
318   Вызывает AddedActors.Add(InActor)
320   Вызывает ActorListRef.OnActorsAdded.ExecuteIfBound(AddedActors)
323 Вызывает ActorListRef.NotifyPostEditChangeList(ChangeType, LastModifiedIndex)
324 Вызывает OnActorListChanged.ExecuteIfBound()
```

<a id="sym-127104"></a>

## SCompositeActorPickerSceneOutliner::OnAllActorsSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.cpp, строка 327 · function

```
void SCompositeActorPickerSceneOutliner::OnAllActorsSelected(const TArray<AActor * > & InActors,bool bIsSelected)
```

AST · строки 327–387

```
329 Если (!ActorListRef.IsValid())
331   Завершает вызов без значения
334 Объявляет — TStrongObjectPtr<UObject> PinnedListOwner = ActorListRef.ActorListOwner.Pin();
336 Объявляет — FScopedTransaction Transaction(bIsSelected ? LOCTEXT("SelectAllActorsTransaction", "Select All Actors") : LOCTEXT("DeselectAllActorsTransaction", "Deselect All Actors"));
339 Вызывает PinnedListOwner->Modify()
341 Вызывает ActorListRef.NotifyPreEditChange()
343 Объявляет — bool bModified = false;
345 Объявляет — TArray<TSoftObjectPtr<AActor>> AddedActors;
346 Перебор — for (AActor* Actor : InActors)
348   Если (!Actor)
350     Переходит к следующей итерации — continue;
353   Если (bIsSelected && !SCompositeActorPickerTable::IsAllowedActor(Actor))
355     Переходит к следующей итерации — continue;
358   Объявляет — const bool bIsInList = ActorListRef.ActorList->Contains(Actor);
360   Если (bIsSelected && !bIsInList)
362     Вызывает ActorListRef.ActorList->Add(Actor)
363     Вызывает AddedActors.Add(Actor)
364     Записывает в bModified значение true
366   Иначе
366     Если (!bIsSelected && bIsInList)
368       Вызывает ActorListRef.ActorList->Remove(Actor)
369       Записывает в bModified значение true
373 Если (bModified)
375   Если (!AddedActors.IsEmpty())
377     Вызывает ActorListRef.OnActorsAdded.ExecuteIfBound(AddedActors)
380   Вызывает ActorListRef.NotifyPostEditChangeList(bIsSelected ? EPropertyChangeType::ArrayAdd : EPropertyChangeType::ArrayRemove)
381   Вызывает OnActorListChanged.ExecuteIfBound()
383 Иначе
385   Вызывает Transaction.Cancel()
```

<a id="sym-127105"></a>

## SCompositeActorPickerSceneOutliner::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.h, строка 16 · function

```
SCompositeActorPickerSceneOutliner::SLATE_BEGIN_ARGS(SCompositeActorPickerSceneOutliner)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-127106"></a>

## SCompositeActorPickerSceneOutliner::SLATE_EVENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.h, строка 17 · prototype

```
SCompositeActorPickerSceneOutliner::SLATE_EVENT(FSimpleDelegate,OnActorListChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-127107"></a>

## SCompositeActorPickerSceneOutliner::OnGetActorSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.h, строка 25 · prototype

```
bool SCompositeActorPickerSceneOutliner::OnGetActorSelected(AActor * InActor)
```

[Разбор связанной реализации](symbols-0128.md#sym-127102)

Комментарий исходника

```
Raised when the selection state of a specific actor needs to be determined
```

<a id="sym-127108"></a>

## SCompositeActorPickerSceneOutliner::OnActorSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.h, строка 28 · prototype

```
void SCompositeActorPickerSceneOutliner::OnActorSelected(AActor * InActor,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0128.md#sym-127103)

Комментарий исходника

```
Raised when the selection state of a specific actor has changed
```

<a id="sym-127109"></a>

## SCompositeActorPickerSceneOutliner::OnAllActorsSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerSceneOutliner.h, строка 31 · prototype

```
void SCompositeActorPickerSceneOutliner::OnAllActorsSelected(const TArray<AActor * > & InActors,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0128.md#sym-127104)

Комментарий исходника

```
Raised when the header checkbox toggles to select or deselect all actors at once
```

<a id="sym-127110"></a>

## SCompositeActorPickerToolbar::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 54 · function

```
SCompositeActorPickerToolbar::SLATE_BEGIN_ARGS(SCompositeActorPickerToolbar)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-127111"></a>

## SCompositeActorPickerToolbar::SLATE_ATTRIBUTE

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 55 · function

```
SCompositeActorPickerToolbar::SLATE_ATTRIBUTE(TSharedPtr<FSceneOutlinerFilters>,SceneOutlinerFilters)
```

Границы Ctags · строки 55–149

```
63 Записывает в ActorListRef значение InActorListRef
64 Записывает в SceneOutlinerFilters значение InArgs._SceneOutlinerFilters
65 Записывает в OnFilterChanged значение InArgs._OnFilterChanged
66 Записывает в OnActorListChanged значение InArgs._OnActorListChanged
67 Записывает в OnExtendAddMenu значение InArgs._OnExtendAddMenu
69 Вызывает InitializeFilters()
72 Объявляет — const TSharedRef<SLayeredImage> AddIcon = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("LevelEditor.OpenAddContent.Background"));
76 Вызывает AddIcon->AddLayer(FAppStyle::GetBrush("LevelEditor.OpenAddContent.Overlay"))
78 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SComboButton) .HasDownArrow(true) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ToolTipText(LOCTEXT("AddActorButtonToolTip", "Add a level actor to the list of selected actors")) .VAlign(VAlign_Center) .OnGetMenuContent(this, &SCompositeActorPickerToolbar::GetAddActorMenuContent) .ButtonContent() [ AddIcon ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .Padding(4.0) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .Type(ESlateCheckBoxType::ToggleButton) .ToolTipText(LOCTEXT("SyncSelectionToolTip", "Sync the world outliner selection with this table's selection")) .IsChecked_Lambda([] { if (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>()) { return Settings->bSyncActorSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState CheckState) { if (UCompositeEditorPanelSettings* Settings = GetMutableDefault<UCompositeEditorPanelSettings>()) { Settings->bSyncActorSelection = CheckState == ECheckBoxState::Checked; Settings->SaveConfig(); } }) [ SNew(SImage) .Image(FCompositeEditorStyle::Get().GetBrush("CompositeEditor.SyncSelection")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(TextFilterSearchBox, SFilterSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search for specific actors")) .OnTextChanged_Lambda([this](const FText& InText) { TreeTextFilter->SetRawFilterText(InText); }) ] ] ]
```

<a id="sym-127112"></a>

## SCompositeActorPickerToolbar::SLATE_ATTRIBUTE::__anond4958a490102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 113 · function

```
SCompositeActorPickerToolbar::SLATE_ATTRIBUTE::__anond4958a490102
```

Лямбда AST · строки 113–120

```
112 Захват лямбды — []
114 Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
116   Возвращает Settings->bSyncActorSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
119 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-127113"></a>

## SCompositeActorPickerToolbar::SLATE_ATTRIBUTE::__anond4958a490202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 122 · function

```
SCompositeActorPickerToolbar::SLATE_ATTRIBUTE::__anond4958a490202(ECheckBoxState CheckState)
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [this]
123 Если (UCompositeEditorPanelSettings* Settings = GetMutableDefault<UCompositeEditorPanelSettings>())
125   Записывает в Settings->bSyncActorSelection значение CheckState == ECheckBoxState::Checked
126   Вызывает Settings->SaveConfig()
```

<a id="sym-127114"></a>

## SCompositeActorPickerToolbar::SLATE_ATTRIBUTE::__anond4958a490302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 143 · function

```
SCompositeActorPickerToolbar::SLATE_ATTRIBUTE::__anond4958a490302(const FText& InText)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [this]
144 Вызывает TreeTextFilter->SetRawFilterText(InText)
```

<a id="sym-127115"></a>

## SCompositeActorPickerToolbar::ItemPassesFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 151 · function

```
bool SCompositeActorPickerToolbar::ItemPassesFilters(const FFilterType & InItem) const
```

Возвращает результат TreeTextFilter->PassesFilter с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает TreeTextFilter->PassesFilter(InItem)
```

<a id="sym-127116"></a>

## SCompositeActorPickerToolbar::ClearFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 156 · function

```
void SCompositeActorPickerToolbar::ClearFilters()
```

AST · строки 156–159

```
158 Вызывает TextFilterSearchBox->SetText(FText::GetEmpty())
```

<a id="sym-127117"></a>

## SCompositeActorPickerToolbar::InitializeFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 163 · function

```
void SCompositeActorPickerToolbar::InitializeFilters()
```

AST · строки 163–174

```
165 Записывает в TreeTextFilter значение MakeShared<FTreeFilter>(FTreeFilter::FItemToStringArray::CreateLambda([](const FFilterType& InItem, TArray<FString>& OutStrings) { if (InItem.IsValid() && InItem->Actor.IsValid()) { OutStrings.Add(InItem->Actor->GetActorNameOrLabel()); OutStrings.Add(InItem->Actor->GetClass()->GetDisplayNameText().ToString()); } }))
173 Вызывает TreeTextFilter->OnChanged().AddSP(this, &SCompositeActorPickerToolbar::FilterChanged)
```

<a id="sym-127118"></a>

## SCompositeActorPickerToolbar::InitializeFilters::__anond4958a490402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 166 · function

```
SCompositeActorPickerToolbar::InitializeFilters::__anond4958a490402(const FFilterType& InItem, TArray<FString>& OutStrings)
```

Лямбда AST · строки 166–172

```
165 Захват лямбды — []
167 Если (InItem.IsValid() && InItem->Actor.IsValid())
169   Вызывает OutStrings.Add(InItem->Actor->GetActorNameOrLabel())
170   Вызывает OutStrings.Add(InItem->Actor->GetClass()->GetDisplayNameText().ToString())
```

<a id="sym-127119"></a>

## SCompositeActorPickerToolbar::GetAddActorMenuContent

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 177 · function

```
TSharedRef<SWidget> SCompositeActorPickerToolbar::GetAddActorMenuContent()
```

AST · строки 177–214

```
179 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
180 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuAfterSelection, nullptr);
182 Вызывает MenuBuilder.BeginSection("Add", LOCTEXT("AddSectionLabel", "Add Actor"))
184 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AddSelectedEntryLabel", "Add Selected in Outliner"), LOCTEXT("AddSelectionEntryToolTip", "Adds all actors currently selected in the level editor"), FSlateIcon(FAppStyle::GetAppStyleSetName(),"FoliageEditMode.SetSelect"), FUIAction( FExecuteAction::CreateSP(this, &SCompositeActorPickerToolbar::AddSelectedActors), FCanExecuteAction::CreateSP(this, &SCompositeActorPickerToolbar::CanAddSelectedActors)) )
192 Вызывает OnExtendAddMenu.ExecuteIfBound(MenuBuilder)
194 Вызывает MenuBuilder.EndSection()
196 Вызывает MenuBuilder.BeginSection("SceneOutliner", LOCTEXT("SceneOutlinerSectionLabel", "Browse"))
198 Объявляет — TSharedPtr<FSceneOutlinerFilters> Filters = SceneOutlinerFilters.Get(nullptr);
199 Если (!Filters)
201   Записывает в Filters значение SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters()
204 Объявляет — TSharedRef<SWidget> SceneOutliner = SNew(SCompositeActorPickerSceneOutliner, ActorListRef) .SceneOutlinerFilters(Filters) .OnActorListChanged(OnActorListChanged);
209 Вызывает MenuBuilder.AddWidget(SceneOutliner, FText::GetEmpty(), true)
211 Вызывает MenuBuilder.EndSection()
213 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-127120"></a>

## SCompositeActorPickerToolbar::AddSelectedActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 217 · function

```
void SCompositeActorPickerToolbar::AddSelectedActors()
```

AST · строки 217–274

```
219 Если (!ActorListRef.IsValid())
221   Завершает вызов без значения
224 Объявляет — TStrongObjectPtr<UObject> PinnedListOwner = ActorListRef.ActorListOwner.Pin();
226 Объявляет — TArray<AActor*> SelectedActors;
227 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
229 Если (SelectedActors.IsEmpty())
231   Завершает вызов без значения
234 Объявляет — TSharedPtr<FScopedTransaction> AddActorsTransaction = nullptr;
235 Объявляет — int32 LastModifiedIndex = INDEX_NONE;
237 Объявляет — TArray<TSoftObjectPtr<AActor>> AddedActors;
238 Перебор — for (AActor* SelectedActor : SelectedActors)
240   Если (!SCompositeActorPickerTable::IsAllowedActor(SelectedActor))
242     Переходит к следующей итерации — continue;
245   Если (ActorListRef.ActorList->Contains(SelectedActor))
247     Переходит к следующей итерации — continue;
250   Если (!AddActorsTransaction.IsValid())
252     Записывает в AddActorsTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("AddActorsTransaction", "Add Actors"))
253     Вызывает PinnedListOwner->Modify()
255     Вызывает ActorListRef.NotifyPreEditChange()
258   Вызывает ActorListRef.ActorList->Add(SelectedActor)
259   Вызывает AddedActors.Add(SelectedActor)
260   Записывает в LastModifiedIndex значение ActorListRef.ActorList->Num() - 1
263 Если (AddActorsTransaction.IsValid())
265   Если (!AddedActors.IsEmpty())
267     Вызывает ActorListRef.OnActorsAdded.ExecuteIfBound(AddedActors)
270   Вызывает ActorListRef.NotifyPostEditChangeList(EPropertyChangeType::ArrayAdd, LastModifiedIndex)
272   Вызывает OnActorListChanged.ExecuteIfBound()
```

<a id="sym-127121"></a>

## SCompositeActorPickerToolbar::CanAddSelectedActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 277 · function

```
bool SCompositeActorPickerToolbar::CanAddSelectedActors()
```

AST · строки 277–283

```
279 Объявляет — TArray<AActor*> SelectedActors;
280 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
282 Возвращает ActorListRef.IsValid() && SelectedActors.Num() > 0
```

<a id="sym-127122"></a>

## SCompositeActorPickerToolbar::FilterChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 286 · function

```
void SCompositeActorPickerToolbar::FilterChanged()
```

Передаёт управление OnFilterChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-127123"></a>

## SCompositeActorListItemRow::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 314 · function

```
SCompositeActorListItemRow::SLATE_BEGIN_ARGS(SCompositeActorListItemRow)
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-127124"></a>

## SCompositeActorListItemRow::SLATE_EVENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 315 · function

```
SCompositeActorListItemRow::SLATE_EVENT(FOnGenerateColumnWidget,OnGenerateColumnWidget)
```

Границы Ctags · строки 315–331

```
322 Записывает в ActorItem значение InActorItem
323 Записывает в OnGenerateColumnWidget значение InArgs._OnGenerateColumnWidget
324 Записывает в SpawnableBindings значение InArgs._SpawnableBindings
325 Записывает в BindingsOwner значение InArgs._BindingsOwner
327 Объявляет — STableRow<FActorListItemRef>::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
330 Вызывает SMultiColumnTableRow::Construct(Args, InOwnerTable)
```

<a id="sym-127125"></a>

## SCompositeActorListItemRow::GenerateWidgetForColumn

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 333 · function

```
TSharedRef<SWidget> SCompositeActorListItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 333–368

```
335 Если (InColumnName == CompositeActorPickerTable::ActorListColumn_ActorName)
337   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 1.0f, 6.0f, 1.0f) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage).Image(this, &SCompositeActorListItemRow::GetActorIcon) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock).Text(this, &SCompositeActorListItemRow::GetActorName) ]
358 Иначе
358   Если (InColumnName == CompositeActorPickerTable::ActorListColumn_Type)
360     Возвращает SNew(STextBlock).Text(this, &SCompositeActorListItemRow::GetActorType)
362   Иначе
362     Если (OnGenerateColumnWidget.IsBound() && ActorItem.IsValid() && ActorItem->Actor.IsValid())
364       Возвращает OnGenerateColumnWidget.Execute(ActorItem->Actor, InColumnName)
367 Возвращает SNullWidget::NullWidget
```

<a id="sym-127126"></a>

## SCompositeActorListItemRow::GetActorIcon

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 372 · function

```
const FSlateBrush * SCompositeActorListItemRow::GetActorIcon() const
```

AST · строки 372–380

```
374 Если (ActorItem.IsValid() && ActorItem->Actor.IsValid())
376   Возвращает FSlateIconFinder::FindIconForClass(ActorItem->Actor->GetClass()).GetIcon()
379 Возвращает nullptr
```

<a id="sym-127127"></a>

## SCompositeActorListItemRow::GetActorName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 383 · function

```
FText SCompositeActorListItemRow::GetActorName() const
```

AST · строки 383–401

```
385 Если (ActorItem.IsValid() && ActorItem->Actor.IsValid())
387   Возвращает FText::FromString(ActorItem->Actor->GetActorNameOrLabel())
394 Если (ActorItem.IsValid() && BindingsOwner.IsValid() && SpawnableBindings != nullptr && SpawnableBindings->HasBindingAt(ActorItem->Index))
397   Возвращает LOCTEXT("SpawnableRef", "[Pending Spawnable]")
400 Возвращает LOCTEXT("NoneActorLabel", "None")
```

<a id="sym-127128"></a>

## SCompositeActorListItemRow::GetActorType

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 404 · function

```
FText SCompositeActorListItemRow::GetActorType() const
```

AST · строки 404–412

```
406 Если (ActorItem.IsValid() && ActorItem->Actor.IsValid())
408   Возвращает ActorItem->Actor->GetClass()->GetDisplayNameText()
411 Возвращает LOCTEXT("InvalidActorTypeLabel", "-")
```

<a id="sym-127129"></a>

## FCompositeActorPickerListRef::FCompositeActorPickerListRef

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 424 · function

```
FCompositeActorPickerListRef::FCompositeActorPickerListRef(const TWeakObjectPtr<UObject> & InActorListOwner,const FName & InActorListPropertyName,TArray<TSoftObjectPtr<AActor>> * InActorList,const FCompositeSpawnableBindings * InSpawnableBindings)
```

AST · строки 424–434

```
425 Инициализирует — : ActorListOwner(InActorListOwner) , ActorListPropertyName(InActorListPropertyName) , ActorList(InActorList) , SpawnableBindings(InSpawnableBindings)
430 Если (TStrongObjectPtr<UObject> PinnedOwner = ActorListOwner.Pin())
432   Записывает в ActorListProperty значение FindFProperty<FProperty>(PinnedOwner->GetClass(), ActorListPropertyName)
```

<a id="sym-127130"></a>

## FCompositeActorPickerListRef::IsValid

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 436 · function

```
bool FCompositeActorPickerListRef::IsValid() const
```

AST · строки 436–439

```
438 Возвращает ActorListOwner.IsValid() && ActorListProperty != nullptr && ActorList != nullptr
```

<a id="sym-127131"></a>

## FCompositeActorPickerListRef::NotifyPreEditChange

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 441 · function

```
void FCompositeActorPickerListRef::NotifyPreEditChange()
```

AST · строки 441–452

```
443 Если (!IsValid())
445   Завершает вызов без значения
448 Если (TStrongObjectPtr<UObject> PinnedOwner = ActorListOwner.Pin())
450   Вызывает PinnedOwner->PreEditChange(ActorListProperty)
```

<a id="sym-127132"></a>

## FCompositeActorPickerListRef::NotifyPostEditChangeList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 454 · function

```
void FCompositeActorPickerListRef::NotifyPostEditChangeList(EPropertyChangeType::Type InChangeType,int32 LastModifiedIndex)
```

AST · строки 454–474

```
456 Если (!IsValid())
458   Завершает вызов без значения
461 Если (TStrongObjectPtr<UObject> PinnedOwner = ActorListOwner.Pin())
463   Объявляет — FPropertyChangedEvent ChangedEvent(ActorListProperty, InChangeType);
467   Объявляет — TMap<FString, int32> ArrayIndexPerObject;
468   Вызывает ArrayIndexPerObject.Add(ActorListPropertyName.ToString(), LastModifiedIndex)
469   Записывает в ChangedEvent.ObjectIteratorIndex значение 0
470   Вызывает ChangedEvent.SetArrayIndexPerObject(MakeArrayView(&ArrayIndexPerObject, 1))
472   Вызывает PinnedOwner->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-127133"></a>

## FCompositeActorPickerListRef::GetToolTipText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 476 · function

```
FText FCompositeActorPickerListRef::GetToolTipText(bool bShortTooltip) const
```

AST · строки 476–479

```
478 Возвращает ActorListProperty ? ActorListProperty->GetToolTipText(bShortTooltip) : FText::GetEmpty()
```

<a id="sym-127134"></a>

## SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 481 · function

```
TSharedPtr<FSceneOutlinerFilters> SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters(bool bExcludeCompositeMeshActors)
```

AST · строки 481–512

```
483 Объявляет — TSharedPtr<FSceneOutlinerFilters> Filters = MakeShared<FSceneOutlinerFilters>();
485 Вызывает Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda([bExcludeCompositeMeshActors](const AActor* InActor) { if (!IsAllowedActor(const_cast<AActor*>(InActor))) { return false; } if (bExcludeCompositeMeshActors && InActor->IsA<ACompositeMeshActor>()) { return false; } const UCompositeCorePluginSettings* Settings = GetDefault<UCompositeCorePluginSettings>(); TInlineComponentArray<UPrimitiveComponent*> PrimComponents(InActor); for (const UPrimitiveComponent* PrimitiveComponent : PrimComponents) { if (Settings->IsAllowedPrimitiveClass(PrimitiveComponent)) { return true; } } return false; }))
511 Возвращает Filters
```

<a id="sym-127135"></a>

## SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters::__anond4958a490502

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 486 · function

```
SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters::__anond4958a490502(const AActor* InActor)
```

Лямбда AST · строки 486–509

```
485 Захват лямбды — [bExcludeCompositeMeshActors]
487 Если (!IsAllowedActor(const_cast<AActor*>(InActor)))
489   Возвращает false
492 Если (bExcludeCompositeMeshActors && InActor->IsA<ACompositeMeshActor>())
494   Возвращает false
497 Объявляет — const UCompositeCorePluginSettings* Settings = GetDefault<UCompositeCorePluginSettings>();
498 Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents(InActor);
500 Перебор — for (const UPrimitiveComponent* PrimitiveComponent : PrimComponents)
502   Если (Settings->IsAllowedPrimitiveClass(PrimitiveComponent))
504     Возвращает true
508 Возвращает false
```

<a id="sym-127136"></a>

## SCompositeActorPickerTable::IsAllowedActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 514 · function

```
bool SCompositeActorPickerTable::IsAllowedActor(AActor * InActor)
```

AST · строки 514–529

```
516 Если (!IsValid(InActor))
518   Возвращает false
521 Если (!InActor->HasAnyFlags(RF_Transient))
523   Возвращает true
528 Возвращает UE::Composite::DetectSpawnableBinding(InActor, InActor->GetWorld()).IsValid()
```

<a id="sym-127137"></a>

## SCompositeActorPickerTable::Construct

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 531 · function

```
void SCompositeActorPickerTable::Construct(const FArguments & InArgs,const FCompositeActorPickerListRef & InActorListRef)
```

AST · строки 531–619

```
533 Записывает в ActorListRef значение InActorListRef
534 Записывает в OnExtendContextMenu значение InArgs._OnExtendContextMenu
535 Записывает в OnLayoutSizeChanged значение InArgs._OnLayoutSizeChanged
536 Записывает в bShowApplyMaterialSection значение InArgs._ShowApplyMaterialSection
537 Записывает в OnApplyMaterialToActor значение InArgs._OnApplyMaterialToActor
539 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SCompositeActorPickerTable::OnObjectPropertyChanged)
540 Вызывает USelection::SelectionChangedEvent.AddSP(this, &SCompositeActorPickerTable::OnLevelSelectionChanged)
541 Вызывает USelection::SelectObjectEvent.AddSP(this, &SCompositeActorPickerTable::OnLevelSelectionChanged)
543 Если (GEditor)
545   Вызывает GEditor->RegisterForUndo(this)
548 Записывает в CommandList значение MakeShared<FUICommandList>()
549 Вызывает BindCommands()
551 Записывает в HeaderRow значение SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .HiddenColumnsList(InArgs._HiddenColumnsList) .OnHiddenColumnsListChanged(InArgs._OnHiddenColumnsListChanged) +SHeaderRow::Column(CompositeActorPickerTable::ActorListColumn_ActorName) .FillWidth(0.6) .DefaultLabel(LOCTEXT("ActorNameColumnLabel", "Item Label")) +SHeaderRow::Column(CompositeActorPickerTable::ActorListColumn_Type) .FillWidth(0.4) .DefaultLabel(LOCTEXT("ActorTypeColumnLabel", "Type"))
565 Вызывает InArgs._OnGenerateHeaderColumns.ExecuteIfBound(HeaderRow.ToSharedRef())
567 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f) [ SAssignNew(Toolbar, SCompositeActorPickerToolbar, ActorListRef) .SceneOutlinerFilters(InArgs._SceneOutlinerFilters) .OnFilterChanged(this, &SCompositeActorPickerTable::OnFilterChanged) .OnActorListChanged_Lambda([this] { FillActorList(); }) .OnExtendAddMenu(InArgs._OnExtendAddMenu) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SDropTarget) .OnAllowDrop(this, &SCompositeActorPickerTable::OnAllowListDrop) .OnDropped(this, &SCompositeActorPickerTable::OnListDropped) [ SAssignNew(ListView, SListView<FActorListItemRef>) .HeaderRow(HeaderRow) .ListItemsSource(&FilteredActorListItems) .OnGenerateRow_Lambda([OnGenerateColumnWidget = InArgs._OnGenerateColumnWidget, SpawnableBindings = ActorListRef.SpawnableBindings, BindingsOwner = ActorListRef.ActorListOwner](FActorListItemRef InListItem, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SCompositeActorListItemRow, OwnerTable, InListItem) .OnGenerateColumnWidget(OnGenerateColumnWidget) .SpawnableBindings(SpawnableBindings) .BindingsOwner(BindingsOwner); }) .OnContextMenuOpening(this, &SCompositeActorPickerTable::CreateListContextMenu) .OnSelectionChanged(this, &SCompositeActorPickerTable::OnActorSelectionChanged) ] ] +SVerticalBox::Slot() .AutoHeight() .MinHeight(24.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SCompositeActorPickerTable::GetFilterStatusText) .ColorAndOpacity(this, &SCompositeActorPickerTable::GetFilterStatusTextColor) ] ]
618 Вызывает FillActorList()
```

<a id="sym-127138"></a>

## SCompositeActorPickerTable::Construct::__anond4958a490602

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 579 · function

```
SCompositeActorPickerTable::Construct::__anond4958a490602
```

Лямбда AST · строки 579–581

```
578 Захват лямбды — [this]
580 Вызывает FillActorList()
```

<a id="sym-127139"></a>

## SCompositeActorPickerTable::Construct::__anond4958a490702

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 596 · function

```
SCompositeActorPickerTable::Construct::__anond4958a490702(FActorListItemRef InListItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 596–601

```
595 Захват лямбды — [OnGenerateColumnWidget = InArgs._OnGenerateColumnWidget, SpawnableBindings = ActorListRef.SpawnableBindings, BindingsOwner = ActorListRef.ActorListOwner]
597 Возвращает SNew(SCompositeActorListItemRow, OwnerTable, InListItem) .OnGenerateColumnWidget(OnGenerateColumnWidget) .SpawnableBindings(SpawnableBindings) .BindingsOwner(BindingsOwner)
```

<a id="sym-127140"></a>

## SCompositeActorPickerTable::~SCompositeActorPickerTable

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 621 · function

```
SCompositeActorPickerTable::~SCompositeActorPickerTable()
```

AST · строки 621–631

```
623 Если (GEditor)
625   Вызывает GEditor->UnregisterForUndo(this)
628 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
629 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
630 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
```

<a id="sym-127141"></a>

## SCompositeActorPickerTable::Tick

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 633 · function

```
void SCompositeActorPickerTable::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 633–649

```
635 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
638 Вызывает FillActorList()
643 Объявляет — const int32 ListViewNumChildren = ListView.IsValid() ? ListView->GetNumGeneratedChildren() : 0;
644 Если (ListViewNumChildren != CachedListViewNumChildren)
646   Вызывает OnLayoutSizeChanged.ExecuteIfBound()
647   Записывает в CachedListViewNumChildren значение ListViewNumChildren
```

<a id="sym-127142"></a>

## SCompositeActorPickerTable::OnKeyDown

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 651 · function

```
FReply SCompositeActorPickerTable::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 651–659

```
653 Если (CommandList->ProcessCommandBindings(InKeyEvent))
655   Возвращает FReply::Handled()
658 Возвращает FReply::Unhandled()
```

<a id="sym-127143"></a>

## SCompositeActorPickerTable::PostUndo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 661 · function

```
void SCompositeActorPickerTable::PostUndo(bool bSuccess)
```

Передаёт управление FillActorList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 661–664

```
663 Вызывает FillActorList()
```

<a id="sym-127144"></a>

## SCompositeActorPickerTable::PostRedo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 666 · function

```
void SCompositeActorPickerTable::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 666–669

```
668 Вызывает PostUndo(bSuccess)
```

<a id="sym-127145"></a>

## SCompositeActorPickerTable::GetHiddenColumnsList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 671 · function

```
TArray<FName> SCompositeActorPickerTable::GetHiddenColumnsList() const
```

AST · строки 671–679

```
673 Если (HeaderRow.IsValid())
675   Возвращает HeaderRow->GetHiddenColumnIds()
678 Возвращает TArray<FName>()
```

<a id="sym-127146"></a>

## SCompositeActorPickerTable::BindCommands

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 681 · function

```
void SCompositeActorPickerTable::BindCommands()
```

AST · строки 681–686

```
683 Вызывает CommandList->MapAction(FCompositeEditorCommands::Get().RemoveActor, FExecuteAction::CreateSP(this, &SCompositeActorPickerTable::RemoveActors), FCanExecuteAction::CreateSP(this, &SCompositeActorPickerTable::CanEditActors))
```

<a id="sym-127147"></a>

## SCompositeActorPickerTable::FillActorList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 688 · function

```
void SCompositeActorPickerTable::FillActorList()
```

AST · строки 688–761

```
690 Если (!ActorListRef.IsValid())
692   Завершает вызов без значения
697 Объявляет — bool bNeedsRefresh = false;
698 Если (ActorListItems.Num() != ActorListRef.ActorList->Num())
700   Записывает в bNeedsRefresh значение true
702 Иначе
704   Цикл — for (int32 Index = 0; Index < ActorListItems.Num(); ++Index)
706     Объявляет — const FActorListItemRef& ActorListItem = ActorListItems[Index];
707     Если (!ActorListItem.IsValid() || ActorListItem->Actor != (*ActorListRef.ActorList)[Index])
709       Записывает в bNeedsRefresh значение true
710       Выходит из ближайшего цикла или switch — break;
715 Если (!bNeedsRefresh)
717   Завершает вызов без значения
720 Вызывает ActorListItems.Empty()
722 Цикл — for (int32 Index = 0; Index < ActorListRef.ActorList->Num(); ++Index)
724   Вызывает ActorListItems.Add(MakeShared<FActorListItem>((*ActorListRef.ActorList)[Index], Index))
727 Вызывает FilterActorList()
729 Если (ListView.IsValid())
731   Вызывает ListView->RequestListRefresh()
735   Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
737     Если (Settings->bSyncActorSelection)
739       Если (USelection* Selection = GEditor->GetSelectedActors())
741         Объявляет — TArray<AActor*> SelectedActors;
742         Вызывает Selection->GetSelectedObjects<AActor>(SelectedActors)
744         Вызывает ListView->ClearSelection()
745         Перебор — for (const AActor* Actor : SelectedActors)
747           Объявляет — FActorListItemRef* ActorToSelect = FilteredActorListItems.FindByPredicate([&Actor](const FActorListItemRef& Item) { return Item.IsValid() && Item->Actor.IsValid() && Item->Actor.Get() == Actor; });
752           Если (ActorToSelect)
754             Вызывает ListView->SetItemSelection(*ActorToSelect, true)
```

<a id="sym-127148"></a>

## SCompositeActorPickerTable::FillActorList::__anond4958a490802

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 748 · function

```
SCompositeActorPickerTable::FillActorList::__anond4958a490802(const FActorListItemRef& Item)
```

Лямбда AST · строки 748–750

```
747 Захват лямбды — [&Actor]
749 Возвращает Item.IsValid() && Item->Actor.IsValid() && Item->Actor.Get() == Actor
```

<a id="sym-127149"></a>

## SCompositeActorPickerTable::FilterActorList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 763 · function

```
void SCompositeActorPickerTable::FilterActorList()
```

AST · строки 763–775

```
765 Вызывает FilteredActorListItems.Empty()
767 Перебор — for (const FActorListItemRef& Actor : ActorListItems)
769   Объявляет — const bool bPassesFilter = Toolbar.IsValid() ? Toolbar->ItemPassesFilters(Actor) : true;
770   Если (bPassesFilter)
772     Вызывает FilteredActorListItems.Add(Actor)
```

<a id="sym-127150"></a>

## SCompositeActorPickerTable::OnFilterChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 777 · function

```
void SCompositeActorPickerTable::OnFilterChanged()
```

AST · строки 777–785

```
779 Вызывает FilterActorList()
781 Если (ListView.IsValid())
783   Вызывает ListView->RequestListRefresh()
```

<a id="sym-127151"></a>

## SCompositeActorPickerTable::CreateListContextMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 787 · function

```
TSharedPtr<SWidget> SCompositeActorPickerTable::CreateListContextMenu()
```

AST · строки 787–870

```
789 Если (!ListView.IsValid())
791   Возвращает SNullWidget::NullWidget
794 Объявляет — const int32 NumItems = ListView->GetNumItemsSelected();
795 Если (NumItems >= 1)
797   Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
798   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
800   Если (bShowApplyMaterialSection.Get())
802     Вызывает MenuBuilder.BeginSection("ApplyMaterial", LOCTEXT("ApplyMaterial", "Apply Material"))
804     Объявляет — const FString LitMaterialPath = TEXT("/Composite/Materials/M_CompositeMesh_Lit_Masked.M_CompositeMesh_Lit_Masked");
805     Объявляет — const FString UnlitMaterialPath = TEXT("/Composite/Materials/M_CompositeMesh_Unlit_AlphaComposite.M_CompositeMesh_Unlit_AlphaComposite");
806     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ApplyLitMaskedMaterial", "Apply Lit Masked Material To Selected Actors"), LOCTEXT("ApplyLitMaskedMaterialToolTip", "Apply the plugin default lit masked material to selected actors: best for catching shadows and reflections."), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.LitMaterial"), FUIAction( FExecuteAction::CreateSP(this, &SCompositeActorPickerTable::ApplyMaterialToActors, LitMaterialPath), FCanExecuteAction::CreateSP(this, &SCompositeActorPickerTable::CanEditActors) ) )
816     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ApplyUnlitAlphaMaterial", "Apply Unlit Alpha Material To Selected Actors"), LOCTEXT("ApplyUnlitAlphaMaterialToolTip", "Apply the plugin default unlit alpha material to selected actors: best for keying media."), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.UnlitMaterial"), FUIAction( FExecuteAction::CreateSP(this, &SCompositeActorPickerTable::ApplyMaterialToActors, UnlitMaterialPath), FCanExecuteAction::CreateSP(this, &SCompositeActorPickerTable::CanEditActors) ) )
826     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ApplyCustomMaterial", "Apply Custom Material To Selected Actors"), LOCTEXT("ApplyCustomMaterialToolTip", "Apply a custom material to selected actors"), FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.CustomMaterial"), FUIAction( FExecuteAction::CreateSP(this, &SCompositeActorPickerTable::ApplyMaterialToActors, FString()), FCanExecuteAction::CreateSP(this, &SCompositeActorPickerTable::CanApplyCustomMaterial) ) )
836     Вызывает MenuBuilder.AddSeparator()
838     Вызывает MenuBuilder.AddSubMenu( TAttribute<FText>::CreateSP(this, &SCompositeActorPickerTable::GetCustomMaterialSubMenuLabel), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SCompositeActorPickerTable::CreateCustomMaterialSubMenu), false, FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.CustomMaterial"), false )
847     Вызывает MenuBuilder.EndSection()
850   Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("Edit", "Edit"))
851   Вызывает MenuBuilder.AddMenuEntry(FCompositeEditorCommands::Get().RemoveActor)
852   Вызывает MenuBuilder.EndSection()
854   Если (OnExtendContextMenu.IsBound())
856     Объявляет — TArray<TSoftObjectPtr<AActor>> SelectedActors;
857     Объявляет — TArray<FActorListItemRef> SelectedItems = ListView->GetSelectedItems();
858     Вызывает Algo::Transform(SelectedItems, SelectedActors, [](const FActorListItemRef& Item) { return Item->Actor; })
863     Вызывает OnExtendContextMenu.ExecuteIfBound(MenuBuilder, SelectedActors)
866   Возвращает MenuBuilder.MakeWidget()
869 Возвращает SNullWidget::NullWidget
```

<a id="sym-127152"></a>

## SCompositeActorPickerTable::CreateListContextMenu::__anond4958a490902

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 859 · function

```
SCompositeActorPickerTable::CreateListContextMenu::__anond4958a490902(const FActorListItemRef& Item)
```

Лямбда AST · строки 859–861

```
858 Захват лямбды — []
860 Возвращает Item->Actor
```

<a id="sym-127153"></a>

## SCompositeActorPickerTable::OnActorSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 872 · function

```
void SCompositeActorPickerTable::OnActorSelectionChanged(FActorListItemRef ActorListItem,ESelectInfo::Type InSelectType)
```

AST · строки 872–921

```
874 Если (InSelectType == ESelectInfo::Direct)
876   Завершает вызов без значения
879 Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
881   Если (Settings->bSyncActorSelection)
883     Объявляет — TArray<FActorListItemRef> SelectedActors = ListView->GetSelectedItems();
885     Объявляет — TArray<AActor*> ValidActorsToSelect;
886     Вызывает ValidActorsToSelect.Reserve(SelectedActors.Num())
887     Перебор — for (const FActorListItemRef& Actor : SelectedActors)
889       Если (Actor.IsValid() && Actor->Actor.IsValid())
891         Вызывает ValidActorsToSelect.Add(Actor->Actor.Get())
897     Если (ValidActorsToSelect.IsEmpty())
899       Завершает вызов без значения
902     Вызывает GEditor->GetSelectedActors()->Modify()
904     Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
905     Вызывает GEditor->GetSelectedActors()->DeselectAll()
907     Перебор — for (AActor* Actor : ValidActorsToSelect)
909       Объявляет — constexpr bool bIsSelected = true;
910       Объявляет — constexpr bool bNotifyAfterSelect = false;
911       Объявляет — constexpr bool bSelectEvenIfHidden = true;
912       Вызывает GEditor->SelectActor(Actor, bIsSelected, bNotifyAfterSelect, bSelectEvenIfHidden)
915     Объявляет — constexpr bool bNotify = false;
916     Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(bNotify)
918     Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-127154"></a>

## SCompositeActorPickerTable::OnLevelSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 923 · function

```
void SCompositeActorPickerTable::OnLevelSelectionChanged(UObject * NewSelection)
```

AST · строки 923–958

```
925 Объявляет — USelection* Selection = Cast<USelection>(NewSelection);
926 Если (!Selection)
928   Завершает вызов без значения
931 Если (!ListView.IsValid())
933   Завершает вызов без значения
936 Если (const UCompositeEditorPanelSettings* Settings = GetDefault<UCompositeEditorPanelSettings>())
938   Если (Settings->bSyncActorSelection)
940     Объявляет — TArray<AActor*> SelectedActors;
941     Вызывает Selection->GetSelectedObjects<AActor>(SelectedActors)
943     Вызывает ListView->ClearSelection()
944     Перебор — for (const AActor* Actor : SelectedActors)
946       Объявляет — FActorListItemRef* ActorToSelect = FilteredActorListItems.FindByPredicate([&Actor](const FActorListItemRef& Item) { return Item.IsValid() && Item->Actor.IsValid() && Item->Actor.Get() == Actor; });
951       Если (ActorToSelect)
953         Вызывает ListView->SetItemSelection(*ActorToSelect, true)
```

<a id="sym-127155"></a>

## SCompositeActorPickerTable::OnLevelSelectionChanged::__anond4958a490a02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 947 · function

```
SCompositeActorPickerTable::OnLevelSelectionChanged::__anond4958a490a02(const FActorListItemRef& Item)
```

Лямбда AST · строки 947–949

```
946 Захват лямбды — [&Actor]
948 Возвращает Item.IsValid() && Item->Actor.IsValid() && Item->Actor.Get() == Actor
```

<a id="sym-127156"></a>

## SCompositeActorPickerTable::OnAllowListDrop

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 960 · function

```
bool SCompositeActorPickerTable::OnAllowListDrop(TSharedPtr<FDragDropOperation> InDragDropOperation)
```

AST · строки 960–964

```
963 Возвращает InDragDropOperation->IsOfType<FActorDragDropGraphEdOp>() || InDragDropOperation->IsOfType<FSceneOutlinerDragDropOp>()
```

<a id="sym-127157"></a>

## SCompositeActorPickerTable::OnListDropped

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 966 · function

```
FReply SCompositeActorPickerTable::OnListDropped(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 966–1027

```
968 Если (!ActorListRef.IsValid())
970   Возвращает FReply::Unhandled()
973 Объявляет — TStrongObjectPtr<UObject> PinnedListOwner = ActorListRef.ActorListOwner.Pin();
975 Объявляет — TArray<AActor*> DroppedActors;
976 Если (const TSharedPtr<FActorDragDropGraphEdOp> ActorOperation = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>())
978   Вызывает Algo::TransformIf(ActorOperation->Actors, DroppedActors, [](const TWeakObjectPtr<AActor>& Actor) { return IsAllowedActor(Actor.Get()); }, [](const TWeakObjectPtr<AActor>& Actor) { return Actor.Get(); })
982 Иначе
982   Если (const TSharedPtr<FSceneOutlinerDragDropOp> SceneOperation = DragDropEvent.GetOperationAs<FSceneOutlinerDragDropOp>())
984     Если (const TSharedPtr<FFolderDragDropOp> FolderOp = SceneOperation->GetSubOp<FFolderDragDropOp>())
986       Вызывает FActorFolders::GetActorsFromFolders(*FolderOp->World.Get(), FolderOp->Folders, DroppedActors)
987       Вызывает DroppedActors.RemoveAll([](AActor* Actor) { return !IsAllowedActor(Actor); })
991 Объявляет — TSharedPtr<FScopedTransaction> AddActorsTransaction = nullptr;
992 Объявляет — int32 LastModifiedIndex = INDEX_NONE;
993 Объявляет — TArray<TSoftObjectPtr<AActor>> AddedActors;
994 Перебор — for (AActor* DroppedActor : DroppedActors)
996   Если (ActorListRef.ActorList->Contains(DroppedActor))
998     Переходит к следующей итерации — continue;
1001   Если (!AddActorsTransaction.IsValid())
1003     Записывает в AddActorsTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("AddActorsTransaction", "Add Actors"))
1004     Вызывает PinnedListOwner->Modify()
1006     Вызывает ActorListRef.NotifyPreEditChange()
1009   Вызывает ActorListRef.ActorList->Add(DroppedActor)
1010   Вызывает AddedActors.Add(DroppedActor)
1011   Записывает в LastModifiedIndex значение ActorListRef.ActorList->Num() - 1
1014 Если (AddActorsTransaction.IsValid())
1016   Если (!AddedActors.IsEmpty())
1018     Вызывает ActorListRef.OnActorsAdded.ExecuteIfBound(AddedActors)
1021   Вызывает ActorListRef.NotifyPostEditChangeList(EPropertyChangeType::ArrayAdd, LastModifiedIndex)
1023   Вызывает FillActorList()
1026 Возвращает FReply::Handled()
```

<a id="sym-127158"></a>

## SCompositeActorPickerTable::OnListDropped::__anond4958a490b02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 979 · function

```
SCompositeActorPickerTable::OnListDropped::__anond4958a490b02(const TWeakObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 979–979

```
979 Захват лямбды — []
979 Возвращает IsAllowedActor(Actor.Get())
```

<a id="sym-127159"></a>

## SCompositeActorPickerTable::OnListDropped::__anond4958a490c02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 980 · function

```
SCompositeActorPickerTable::OnListDropped::__anond4958a490c02(const TWeakObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 980–980

```
980 Захват лямбды — []
980 Возвращает Actor.Get()
```

<a id="sym-127160"></a>

## SCompositeActorPickerTable::OnListDropped::__anond4958a490d02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 987 · function

```
SCompositeActorPickerTable::OnListDropped::__anond4958a490d02(AActor* Actor)
```

Лямбда AST · строки 987–987

```
987 Захват лямбды — []
987 Возвращает !IsAllowedActor(Actor)
```

<a id="sym-127161"></a>

## SCompositeActorPickerTable::GetFilterStatusText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1029 · function

```
FText SCompositeActorPickerTable::GetFilterStatusText() const
```

AST · строки 1029–1076

```
1031 Объявляет — const int32 NumActors = ActorListItems.Num();
1032 Объявляет — const int32 NumFiltered = FilteredActorListItems.Num();
1033 Объявляет — const int32 NumSelected = ListView.IsValid() ? ListView->GetNumItemsSelected() : 0;
1035 Объявляет — const FText ActorLabel = NumActors > 1 ? LOCTEXT("ActorPlural", "Actors") : LOCTEXT("ActorSingular", "Actor");
1036 Если (NumActors > 0 && NumActors == NumFiltered)
1038   Если (NumSelected > 0)
1040     Возвращает FText::Format(LOCTEXT("NumActorsAndSelectedTextFormat", "{0} {1}, {2} Selected"), FText::AsNumber(NumActors), ActorLabel, FText::AsNumber(NumSelected))
1042   Иначе
1044     Возвращает FText::Format(LOCTEXT("NumActorsTextFormat", "{0} {1}"), FText::AsNumber(NumActors), ActorLabel)
1047 Иначе
1047   Если (NumFiltered > 0)
1049     Если (NumSelected > 0)
1051       Возвращает FText::Format(LOCTEXT("NumActorsWithFilteredAndSelectedTextFormat", "Showing {0} of {1} {2}, {3} Selected"), FText::AsNumber(NumFiltered), FText::AsNumber(NumActors), ActorLabel, FText::AsNumber(NumSelected))
1057     Иначе
1059       Возвращает FText::Format(LOCTEXT("NumActorsWithFilteredTextFormat", "Showing {0} of {1} {2}"), FText::AsNumber(NumFiltered), FText::AsNumber(NumActors), ActorLabel)
1065   Иначе
1067     Если (NumActors > 0)
1069       Возвращает FText::Format(LOCTEXT("NoMatchingActorsTextFormat", "No matching actors ({0} {1})"), FText::AsNumber(NumActors), ActorLabel)
1071     Иначе
1073       Возвращает LOCTEXT("NoActorsFoundLabel", "0 Actors")
```

<a id="sym-127162"></a>

## SCompositeActorPickerTable::GetFilterStatusTextColor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1078 · function

```
FSlateColor SCompositeActorPickerTable::GetFilterStatusTextColor() const
```

AST · строки 1078–1089

```
1080 Объявляет — const int32 NumActors = ActorListItems.Num();
1081 Объявляет — const int32 NumFiltered = FilteredActorListItems.Num();
1083 Если (NumActors > 0 && NumFiltered == 0)
1085   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
1088 Возвращает FSlateColor::UseForeground()
```

<a id="sym-127163"></a>

## SCompositeActorPickerTable::RemoveActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1091 · function

```
void SCompositeActorPickerTable::RemoveActors()
```

AST · строки 1091–1136

```
1093 Объявляет — TArray<FActorListItemRef> SelectedActors = ListView.IsValid() ? ListView->GetSelectedItems() : TArray<FActorListItemRef>();
1094 Если (SelectedActors.IsEmpty())
1096   Завершает вызов без значения
1099 Если (!ActorListRef.IsValid())
1101   Завершает вызов без значения
1104 Объявляет — TStrongObjectPtr<UObject> PinnedListOwner = ActorListRef.ActorListOwner.Pin();
1106 Объявляет — TArray<int32> ActorIndicesToRemove;
1107 Перебор — for (const FActorListItemRef& ActorItem : SelectedActors)
1109   Если (!ActorListRef.ActorList->IsValidIndex(ActorItem->Index))
1111     Завершает вызов без значения
1114   Вызывает ActorIndicesToRemove.Add(ActorItem->Index)
1117 Если (ActorIndicesToRemove.IsEmpty())
1119   Завершает вызов без значения
1123 Вызывает ActorIndicesToRemove.Sort()
1125 Объявляет — FScopedTransaction RemoveActorsTransaction(LOCTEXT("RemoveActorsTransaction", "Remove Actors"));
1126 Вызывает PinnedListOwner->Modify()
1127 Вызывает ActorListRef.NotifyPreEditChange()
1129 Цикл — for (int32 Index = ActorIndicesToRemove.Num() - 1; Index >= 0; --Index)
1131   Вызывает ActorListRef.ActorList->RemoveAt(ActorIndicesToRemove[Index])
1134 Вызывает ActorListRef.NotifyPostEditChangeList(EPropertyChangeType::ArrayRemove)
1135 Вызывает FillActorList()
```

<a id="sym-127164"></a>

## SCompositeActorPickerTable::ApplyMaterialToActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1138 · function

```
void SCompositeActorPickerTable::ApplyMaterialToActors(FString InMaterialPath)
```

AST · строки 1138–1224

```
1140 Объявляет — UMaterialInterface* LoadedMaterial = nullptr;
1142 Если (InMaterialPath.IsEmpty())
1144   Если (CustomMaterialAsset.IsValid() && CustomMaterialAsset.IsInstanceOf(UMaterialInterface::StaticClass()))
1146     Записывает в LoadedMaterial значение Cast<UMaterialInterface>(CustomMaterialAsset.GetAsset())
1149 Иначе
1151   Записывает в LoadedMaterial значение LoadObject<UMaterialInterface>(nullptr, InMaterialPath)
1154 Если (LoadedMaterial == nullptr)
1156   Завершает вызов без значения
1159 Объявляет — TArray<FActorListItemRef> SelectedActors = ListView.IsValid() ? ListView->GetSelectedItems() : TArray<FActorListItemRef>();
1160 Если (SelectedActors.IsEmpty())
1162   Завершает вызов без значения
1165 Если (!ActorListRef.IsValid())
1167   Завершает вызов без значения
1170 Объявляет — TArray<int32> ActorIndicesToEdit;
1171 Перебор — for (const FActorListItemRef& ActorItem : SelectedActors)
1173   Если (!ActorListRef.ActorList->IsValidIndex(ActorItem->Index))
1175     Завершает вызов без значения
1178   Вызывает ActorIndicesToEdit.Add(ActorItem->Index)
1181 Если (ActorIndicesToEdit.IsEmpty())
1183   Завершает вызов без значения
1186 Объявляет — TStrongObjectPtr<UObject> PinnedListOwner = ActorListRef.ActorListOwner.Pin();
1188 Объявляет — FScopedTransaction UpdateActorsMaterialTransaction(LOCTEXT("UpdateActorsMaterial", "Update Actors Material"));
1189 Вызывает PinnedListOwner->Modify()
1190 Вызывает ActorListRef.NotifyPreEditChange()
1192 Перебор — for (int32 Index : ActorIndicesToEdit)
1194   Объявляет — TSoftObjectPtr<AActor>& Actor = (*ActorListRef.ActorList)[Index];
1195   Если (!Actor.IsValid())
1197     Переходит к следующей итерации — continue;
1202   Если (OnApplyMaterialToActor.IsBound())
1204     Вызывает OnApplyMaterialToActor.Execute(Actor, LoadedMaterial)
1206   Иначе
1208     Перебор — for (UActorComponent* Component : Actor->GetComponents())
1210       Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
1212         Вызывает PrimitiveComponent->Modify()
1213         Объявляет — const int32 MaterialCount = PrimitiveComponent->GetNumMaterials();
1214         Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; MaterialIndex++)
1216           Вызывает PrimitiveComponent->SetMaterial(MaterialIndex, LoadedMaterial)
1223 Вызывает ActorListRef.NotifyPostEditChangeList(EPropertyChangeType::Unspecified)
```

<a id="sym-127165"></a>

## SCompositeActorPickerTable::CanEditActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1226 · function

```
bool SCompositeActorPickerTable::CanEditActors() const
```

AST · строки 1226–1240

```
1228 Объявляет — const int32 NumSelected = ListView.IsValid() ? ListView->GetNumItemsSelected() : 0;
1229 Если (NumSelected == 0)
1231   Возвращает false
1234 Если (!ActorListRef.IsValid())
1236   Возвращает false
1239 Возвращает true
```

<a id="sym-127166"></a>

## SCompositeActorPickerTable::CanApplyCustomMaterial

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1242 · function

```
bool SCompositeActorPickerTable::CanApplyCustomMaterial() const
```

AST · строки 1242–1245

```
1244 Возвращает CanEditActors() && CustomMaterialAsset.IsValid() && CustomMaterialAsset.IsInstanceOf(UMaterialInterface::StaticClass())
```

<a id="sym-127167"></a>

## SCompositeActorPickerTable::GetCustomMaterialSubMenuLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1247 · function

```
FText SCompositeActorPickerTable::GetCustomMaterialSubMenuLabel() const
```

AST · строки 1247–1255

```
1249 Если (CustomMaterialAsset.IsValid() && CustomMaterialAsset.IsInstanceOf(UMaterialInterface::StaticClass()))
1251   Возвращает FText::FromName(CustomMaterialAsset.AssetName)
1254 Возвращает LOCTEXT("SelectCustomMaterial", "Select a Custom Material")
```

<a id="sym-127168"></a>

## SCompositeActorPickerTable::CreateCustomMaterialSubMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1257 · function

```
void SCompositeActorPickerTable::CreateCustomMaterialSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 1257–1280

```
1259 Объявляет — FAssetPickerConfig AssetPickerConfig;
1260 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMaterial::StaticClass()->GetClassPathName())
1261 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMaterialInstance::StaticClass()->GetClassPathName())
1262 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
1263 Записывает в AssetPickerConfig.bAllowNullSelection значение false
1264 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SCompositeActorPickerTable::OnCustomMaterialSelected)
1265 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
1266 Записывает в AssetPickerConfig.InitialAssetSelection значение CustomMaterialAsset
1268 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1270 Вызывает InMenuBuilder.AddWidget( SNew(SBox) .MaxDesiredHeight(600.0f) .WidthOverride(256.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText(), true )
```

<a id="sym-127169"></a>

## SCompositeActorPickerTable::OnCustomMaterialSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1282 · function

```
void SCompositeActorPickerTable::OnCustomMaterialSelected(const FAssetData & InAssetData)
```

AST · строки 1282–1286

```
1284 Записывает в CustomMaterialAsset значение InAssetData
1285 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-127170"></a>

## SCompositeActorPickerTable::OnObjectPropertyChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.cpp, строка 1288 · function

```
void SCompositeActorPickerTable::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1288–1304

```
1290 Если (!ActorListRef.IsValid())
1292   Завершает вызов без значения
1295 Если (InObject != ActorListRef.ActorListOwner.Get())
1297   Завершает вызов без значения
1300 Если (InPropertyChangedEvent.GetPropertyName() == ActorListRef.ActorListPropertyName)
1302   Вызывает FillActorList()
```

<a id="sym-127171"></a>

## FCompositeActorPickerListRef::DECLARE_DELEGATE_OneParam

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 24 · prototype

```
FCompositeActorPickerListRef::DECLARE_DELEGATE_OneParam(FOnActorsAdded,TArray<TSoftObjectPtr<AActor>> &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActorsAdded,TArray<TSoftObjectPtr<AActor>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-127172"></a>

## FCompositeActorPickerListRef::FCompositeActorPickerListRef

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 27 · prototype

```
FCompositeActorPickerListRef::FCompositeActorPickerListRef(const TWeakObjectPtr<UObject> & InActorListOwner,const FName & InActorListPropertyName,TArray<TSoftObjectPtr<AActor>> * InActorList,const FCompositeSpawnableBindings * InSpawnableBindings=nullptr)
```

[Разбор связанной реализации](symbols-0128.md#sym-127129)

<a id="sym-127173"></a>

## FCompositeActorPickerListRef::FCompositeActorPickerListRef

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 29 · function

```
FCompositeActorPickerListRef::FCompositeActorPickerListRef()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-127174"></a>

## FCompositeActorPickerListRef::IsValid

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 32 · prototype

```
bool FCompositeActorPickerListRef::IsValid() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127130)

Комментарий исходника

```
Gets whether the pointer to the actor list is valid
```

<a id="sym-127175"></a>

## FCompositeActorPickerListRef::NotifyPreEditChange

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 35 · prototype

```
void FCompositeActorPickerListRef::NotifyPreEditChange()
```

[Разбор связанной реализации](symbols-0128.md#sym-127131)

Комментарий исходника

```
Raises the owner's PreEditChange event for the actor list property
```

<a id="sym-127176"></a>

## FCompositeActorPickerListRef::NotifyPostEditChangeList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 38 · prototype

```
void FCompositeActorPickerListRef::NotifyPostEditChangeList(EPropertyChangeType::Type InChangeType,int32 LastModifiedIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0128.md#sym-127132)

Комментарий исходника

```
Raises the owner's PostEditchange event for the actor list property
```

<a id="sym-127177"></a>

## FCompositeActorPickerListRef::GetToolTipText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 41 · prototype

```
FText FCompositeActorPickerListRef::GetToolTipText(bool bShortTooltip=false) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127133)

Комментарий исходника

```
Finds the localized tooltip or native tooltip as a fallback.
```

<a id="sym-127178"></a>

## SCompositeActorPickerTable::FActorListItem::FActorListItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 77 · function

```
SCompositeActorPickerTable::FActorListItem::FActorListItem(const TSoftObjectPtr<AActor> & InActor,int32 InIndex)
```

AST · строки 77–80

```
78 Инициализирует — : Actor(InActor) , Index(InIndex)
80 Пустое тело функции.
```

<a id="sym-127179"></a>

## SCompositeActorPickerTable::DECLARE_DELEGATE_OneParam

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 85 · prototype

```
SCompositeActorPickerTable::DECLARE_DELEGATE_OneParam(FOnGenerateHeaderColumns,TSharedRef<SHeaderRow>)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGenerateHeaderColumns,TSharedRef<SHeaderRow>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-127180"></a>

## SCompositeActorPickerTable::DECLARE_DELEGATE_TwoParams

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 88 · prototype

```
SCompositeActorPickerTable::DECLARE_DELEGATE_TwoParams(FOnExtendContextMenu,FMenuBuilder &,TArray<TSoftObjectPtr<AActor>> &)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExtendContextMenu,FMenuBuilder &,TArray<TSoftObjectPtr<AActor>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-127181"></a>

## SCompositeActorPickerTable::DECLARE_DELEGATE_TwoParams

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 89 · prototype

```
SCompositeActorPickerTable::DECLARE_DELEGATE_TwoParams(FOnApplyMaterialToActor,TSoftObjectPtr<AActor> &,UMaterialInterface *)
```

Явное объявление · строки 89–89

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnApplyMaterialToActor,TSoftObjectPtr<AActor> &,UMaterialInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-127182"></a>

## SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 93 · prototype

```
TSharedPtr<FSceneOutlinerFilters> SCompositeActorPickerTable::MakeDefaultSceneOutlinerFilters(bool bExcludeCompositeMeshActors=true)
```

[Разбор связанной реализации](symbols-0128.md#sym-127134)

Комментарий исходника

```
Returns default scene outliner filters that check IsAllowedPrimitiveClass and optionally exclude ACompositeMeshActor.
```

<a id="sym-127183"></a>

## SCompositeActorPickerTable::IsAllowedActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 102 · prototype

```
bool SCompositeActorPickerTable::IsAllowedActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0128.md#sym-127136)

Комментарий исходника

```
True if InActor is eligible to be added to a Composite layer/pass actor list.
Non-transient actors always qualify. Transient actors only qualify when they are
sequencer spawnables — those resolve through the parallel FCompositeSpawnableBindings
side-channel. Other transients (editor previews, runtime-only spawns, drag-preview
duplicates) are rejected.
```

<a id="sym-127184"></a>

## SCompositeActorPickerTable::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 104 · function

```
SCompositeActorPickerTable::SLATE_BEGIN_ARGS(SCompositeActorPickerTable)
```

AST · строки 104–104

```
104 Инициализирует — : _ShowApplyMaterialSection(false)
104 Пустое тело функции.
```

<a id="sym-127185"></a>

## SCompositeActorPickerTable::SLATE_ATTRIBUTE

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 105 · prototype

```
SCompositeActorPickerTable::SLATE_ATTRIBUTE(TSharedPtr<FSceneOutlinerFilters>,SceneOutlinerFilters)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-127186"></a>

## SCompositeActorPickerTable::Tick

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 122 · prototype

```
void SCompositeActorPickerTable::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0128.md#sym-127141)

Комментарий исходника

```
SWidget interface
```

<a id="sym-127187"></a>

## SCompositeActorPickerTable::OnKeyDown

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 123 · prototype

```
FReply SCompositeActorPickerTable::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0128.md#sym-127142)

<a id="sym-127188"></a>

## SCompositeActorPickerTable::PostUndo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 127 · prototype

```
void SCompositeActorPickerTable::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0128.md#sym-127143)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-127189"></a>

## SCompositeActorPickerTable::PostRedo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 128 · prototype

```
void SCompositeActorPickerTable::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0128.md#sym-127144)

<a id="sym-127190"></a>

## SCompositeActorPickerTable::GetHiddenColumnsList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 132 · prototype

```
TArray<FName> SCompositeActorPickerTable::GetHiddenColumnsList() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127145)

Комментарий исходника

```
Gets the list of columns that are currently hidden in the actor table
```

<a id="sym-127191"></a>

## SCompositeActorPickerTable::BindCommands

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 136 · prototype

```
void SCompositeActorPickerTable::BindCommands()
```

[Разбор связанной реализации](symbols-0128.md#sym-127146)

Комментарий исходника

```
Binds any commands to callbacks for the actor list view
```

<a id="sym-127192"></a>

## SCompositeActorPickerTable::FillActorList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 139 · prototype

```
void SCompositeActorPickerTable::FillActorList()
```

[Разбор связанной реализации](symbols-0128.md#sym-127147)

Комментарий исходника

```
Fills the list view's source list with the valid actors from the actor list and applies any active filters
```

<a id="sym-127193"></a>

## SCompositeActorPickerTable::FilterActorList

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 142 · prototype

```
void SCompositeActorPickerTable::FilterActorList()
```

[Разбор связанной реализации](symbols-0128.md#sym-127149)

Комментарий исходника

```
Filters the actor list using any active filters
```

<a id="sym-127194"></a>

## SCompositeActorPickerTable::OnFilterChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 145 · prototype

```
void SCompositeActorPickerTable::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0128.md#sym-127150)

Комментарий исходника

```
Raised when the toolbar filter has changed
```

<a id="sym-127195"></a>

## SCompositeActorPickerTable::CreateListContextMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 148 · prototype

```
TSharedPtr<SWidget> SCompositeActorPickerTable::CreateListContextMenu()
```

[Разбор связанной реализации](symbols-0128.md#sym-127151)

Комментарий исходника

```
Create the right click context menu for the actor list view
```

<a id="sym-127196"></a>

## SCompositeActorPickerTable::OnActorSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 151 · prototype

```
void SCompositeActorPickerTable::OnActorSelectionChanged(FActorListItemRef ActorListItem,ESelectInfo::Type InSelectType)
```

[Разбор связанной реализации](symbols-0128.md#sym-127153)

Комментарий исходника

```
Raised when an actor item is selected in the list view
```

<a id="sym-127197"></a>

## SCompositeActorPickerTable::OnLevelSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 154 · prototype

```
void SCompositeActorPickerTable::OnLevelSelectionChanged(UObject * NewSelection)
```

[Разбор связанной реализации](symbols-0128.md#sym-127154)

Комментарий исходника

```
Raised when the editor selection is changed
```

<a id="sym-127198"></a>

## SCompositeActorPickerTable::OnAllowListDrop

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 157 · prototype

```
bool SCompositeActorPickerTable::OnAllowListDrop(TSharedPtr<FDragDropOperation> InDragDropOperation)
```

[Разбор связанной реализации](symbols-0128.md#sym-127156)

Комментарий исходника

```
Raised when a drag drop operation is trying to be dropped on the actor list
```

<a id="sym-127199"></a>

## SCompositeActorPickerTable::OnListDropped

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 160 · prototype

```
FReply SCompositeActorPickerTable::OnListDropped(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0128.md#sym-127157)

Комментарий исходника

```
Raised when a drag drop operation is being dropped on the actor list
```

<a id="sym-127200"></a>

## SCompositeActorPickerTable::GetFilterStatusText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 163 · prototype

```
FText SCompositeActorPickerTable::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127161)

Комментарий исходника

```
Gets the filter status text
```

<a id="sym-127201"></a>

## SCompositeActorPickerTable::GetFilterStatusTextColor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 166 · prototype

```
FSlateColor SCompositeActorPickerTable::GetFilterStatusTextColor() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127162)

Комментарий исходника

```
Gets the color for the filter status text
```

<a id="sym-127202"></a>

## SCompositeActorPickerTable::RemoveActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 169 · prototype

```
void SCompositeActorPickerTable::RemoveActors()
```

[Разбор связанной реализации](symbols-0128.md#sym-127163)

Комментарий исходника

```
Removes the selected actors from the list
```

<a id="sym-127203"></a>

## SCompositeActorPickerTable::ApplyMaterialToActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 172 · prototype

```
void SCompositeActorPickerTable::ApplyMaterialToActors(FString InMaterialPath)
```

[Разбор связанной реализации](symbols-0128.md#sym-127164)

Комментарий исходника

```
Apply the specified material to the the selected actors from the list
```

<a id="sym-127204"></a>

## SCompositeActorPickerTable::CanEditActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 175 · prototype

```
bool SCompositeActorPickerTable::CanEditActors() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127165)

Комментарий исходника

```
Gets whether the contextual menu commands can be used
```

<a id="sym-127205"></a>

## SCompositeActorPickerTable::CanApplyCustomMaterial

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 178 · prototype

```
bool SCompositeActorPickerTable::CanApplyCustomMaterial() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127166)

Комментарий исходника

```
Gets whether a custom material can be applied to the selected actors
```

<a id="sym-127206"></a>

## SCompositeActorPickerTable::GetCustomMaterialSubMenuLabel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 181 · prototype

```
FText SCompositeActorPickerTable::GetCustomMaterialSubMenuLabel() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127167)

Комментарий исходника

```
Gets the label for the custom material sub-menu in the context menu
```

<a id="sym-127207"></a>

## SCompositeActorPickerTable::CreateCustomMaterialSubMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 184 · prototype

```
void SCompositeActorPickerTable::CreateCustomMaterialSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0128.md#sym-127168)

Комментарий исходника

```
Creates the custom material sub-menu in the context menu
```

<a id="sym-127208"></a>

## SCompositeActorPickerTable::OnCustomMaterialSelected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 187 · prototype

```
void SCompositeActorPickerTable::OnCustomMaterialSelected(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0128.md#sym-127169)

Комментарий исходника

```
Raised when a new material is selected in the material browser in the custom material sub-menu
```

<a id="sym-127209"></a>

## SCompositeActorPickerTable::OnObjectPropertyChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeActorPickerTable.h, строка 190 · prototype

```
void SCompositeActorPickerTable::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0128.md#sym-127170)

Комментарий исходника

```
Raised when a property on the object has changed
```

<a id="sym-127210"></a>

## CompositingEditorPanel::CreateTab

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 48 · function

```
TSharedRef<SDockTab> CompositingEditorPanel::CreateTab(const FSpawnTabArgs & InArgs)
```

AST · строки 48–56

```
50 Возвращает SNew(SDockTab) .Label(LOCTEXT("PanelTabLabel", "Composure")) .TabRole(ETabRole::PanelTab) [ SNew(SCompositeEditorPanel) ]
```

<a id="sym-127211"></a>

## FCompositeActorPanelDetailCustomization::CustomizeDetails

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 62 · function

```
void FCompositeActorPanelDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 62–146

```
64 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
67 Объявляет — static const FName CompositeCategoryName = "Composite";
69 Объявляет — TArray<FName> CategoryNames;
70 Вызывает DetailBuilder.GetCategoryNames(CategoryNames)
72 Перебор — for (const FName& CategoryName : CategoryNames)
74   Если (CategoryName == CompositeCategoryName)
76     Переходит к следующей итерации — continue;
79   Вызывает DetailBuilder.HideCategory(CategoryName)
83 Вызывает DetailBuilder.HideCategory(TEXT("TransformCommon"))
85 Объявляет — IDetailCategoryBuilder& CompositeCategory = DetailBuilder.EditCategory(CompositeCategoryName, LOCTEXT("CompositeActorCategoryName", "Composite Actor"));
87 Операция — CompositeCategory.AddCustomRow(LOCTEXT("CompositeActorNameFilterText", "Name")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CompositeActorNameProperty", "Name")) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) ] .ValueContent() [ SNew(SEditableTextBox) .Text_Lambda([this] { if (ObjectsBeingCustomized.Num() == 1 && ObjectsBeingCustomized[0].IsValid() && ObjectsBeingCustomized[0]->IsA<AActor>()) { return FText::FromString(Cast<AActor>(ObjectsBeingCustomized[0])->GetActorLabel()); } if (ObjectsBeingCustomized.Num() > 1) { return LOCTEXT("MultipleValuesLabel", "Multiple Values"); } return FText::GetEmpty(); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { if (ObjectsBeingCustomized.Num() == 1 && ObjectsBeingCustomized[0].IsValid() && ObjectsBeingCustomized[0]->IsA<AActor>()) { FScopedTransaction RenameActorTransaction(LOCTEXT("RenameActorTransaction", "Rename Composite Actor")); FActorLabelUtilities::RenameExistingActor(Cast<AActor>(ObjectsBeingCustomized[0]), InText.ToString(), true); } }) .IsEnabled_Lambda([this] { return ObjectsBeingCustomized.Num() == 1; }) ]
124 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(ACompositeActor, bIsActive))
125 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(ACompositeActor, CompositeLayers))
127 Объявляет — TSharedPtr<IPropertyHandle> CameraActorHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACompositeActor, CameraActor));
128 Вызывает CompositeCustomizationHelpers::CustomizeCameraActorProperty(DetailBuilder, CameraActorHandle)
132 Операция — CompositeCategory.AddCustomRow(LOCTEXT("EnableCameraProjectionFilterText", "Enable Camera Projection"), /*bForAdvanced=*/ true) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("EnableCameraProjectionLabel", "Enable Camera Projection")) .ToolTipText(LOCTEXT("EnableCameraProjectionTooltip", "Convenience toggle that drives the enabled state of the Composite Actor's Camera View Projection component.\nDisabling it detaches the projection source from the camera, freezing the Material Parameter Collection at its last value.")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FCompositeActorPanelDetailCustomization::GetCameraProjectionEnabledState) .OnCheckStateChanged(this, &FCompositeActorPanelDetailCustomization::OnCameraProjectionEnabledChanged) ]
```

<a id="sym-127212"></a>

## FCompositeActorPanelDetailCustomization::CustomizeDetails::__anon1bd554010102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 98 · function

```
FCompositeActorPanelDetailCustomization::CustomizeDetails::__anon1bd554010102
```

Лямбда AST · строки 98–109

```
97 Захват лямбды — [this]
99 Если (ObjectsBeingCustomized.Num() == 1 && ObjectsBeingCustomized[0].IsValid() && ObjectsBeingCustomized[0]->IsA<AActor>())
101   Возвращает FText::FromString(Cast<AActor>(ObjectsBeingCustomized[0])->GetActorLabel())
103 Если (ObjectsBeingCustomized.Num() > 1)
105   Возвращает LOCTEXT("MultipleValuesLabel", "Multiple Values")
108 Возвращает FText::GetEmpty()
```

<a id="sym-127213"></a>

## FCompositeActorPanelDetailCustomization::CustomizeDetails::__anon1bd554010202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 111 · function

```
FCompositeActorPanelDetailCustomization::CustomizeDetails::__anon1bd554010202(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 111–117

```
110 Захват лямбды — [this]
112 Если (ObjectsBeingCustomized.Num() == 1 && ObjectsBeingCustomized[0].IsValid() && ObjectsBeingCustomized[0]->IsA<AActor>())
114   Объявляет — FScopedTransaction RenameActorTransaction(LOCTEXT("RenameActorTransaction", "Rename Composite Actor"));
115   Вызывает FActorLabelUtilities::RenameExistingActor(Cast<AActor>(ObjectsBeingCustomized[0]), InText.ToString(), true)
```

<a id="sym-127214"></a>

## FCompositeActorPanelDetailCustomization::CustomizeDetails::__anon1bd554010302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 119 · function

```
FCompositeActorPanelDetailCustomization::CustomizeDetails::__anon1bd554010302
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this]
120 Возвращает ObjectsBeingCustomized.Num() == 1
```

<a id="sym-127215"></a>

## FCompositeActorPanelDetailCustomization::GetCameraProjectionEnabledState

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 149 · function

```
ECheckBoxState FCompositeActorPanelDetailCustomization::GetCameraProjectionEnabledState() const
```

AST · строки 149–181

```
151 Объявляет — TOptional<bool> Aggregate;
152 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : ObjectsBeingCustomized)
154   Объявляет — ACompositeActor* Actor = Cast<ACompositeActor>(WeakObject.Get());
155   Если (!Actor)
157     Переходит к следующей итерации — continue;
160   Объявляет — UCompositeViewProjectionComponent* Component = Actor->GetComponentByClass<UCompositeViewProjectionComponent>();
161   Если (!Component)
163     Переходит к следующей итерации — continue;
166   Если (!Aggregate.IsSet())
168     Записывает в Aggregate значение Component->bIsEnabled
170   Иначе
170     Если (Aggregate.GetValue() != Component->bIsEnabled)
172       Возвращает ECheckBoxState::Undetermined
176 Если (!Aggregate.IsSet())
178   Возвращает ECheckBoxState::Unchecked
180 Возвращает Aggregate.GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-127216"></a>

## FCompositeActorPanelDetailCustomization::OnCameraProjectionEnabledChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 183 · function

```
void FCompositeActorPanelDetailCustomization::OnCameraProjectionEnabledChanged(ECheckBoxState NewState)
```

AST · строки 183–215

```
185 Если (NewState == ECheckBoxState::Undetermined || GetCameraProjectionEnabledState() == NewState)
187   Завершает вызов без значения
190 Объявляет — const bool bNewValue = (NewState == ECheckBoxState::Checked);
192 Объявляет — FProperty* Property = FindFProperty<FProperty>(UCompositeViewProjectionComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UCompositeViewProjectionComponent, bIsEnabled));
193 Объявляет — FPropertyChangedEvent PropertyEvent(Property, EPropertyChangeType::ValueSet);
195 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetEnableCameraProjection", "Set Enable Camera Projection"));
197 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : ObjectsBeingCustomized)
199   Объявляет — ACompositeActor* Actor = Cast<ACompositeActor>(WeakObject.Get());
200   Если (!Actor)
202     Переходит к следующей итерации — continue;
205   Объявляет — UCompositeViewProjectionComponent* Component = Actor->GetComponentByClass<UCompositeViewProjectionComponent>();
206   Если (!Component || Component->bIsEnabled == bNewValue)
208     Переходит к следующей итерации — continue;
211   Вызывает Component->PreEditChange(Property)
212   Записывает в Component->bIsEnabled значение bNewValue
213   Вызывает Component->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-127217"></a>

## SCompositeEditorPanel::RegisterTabSpawner

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 221 · function

```
void SCompositeEditorPanel::RegisterTabSpawner()
```

AST · строки 221–232

```
223 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
224 Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
226   Вызывает LevelEditorTabManager->RegisterTabSpawner(CompositingEditorPanel::CompositeEditorTabName, FOnSpawnTab::CreateStatic(&CompositingEditorPanel::CreateTab)) .SetDisplayName(LOCTEXT("PanelDisplayName", "Composure")) .SetTooltipText(LOCTEXT("PanelTooltipText", "Panel for viewing and editing compositing actors in the current level")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory()) .SetIcon(FSlateIcon(FCompositeEditorStyle::Get().GetStyleSetName(), "CompositeEditor.Composure"))
```

<a id="sym-127218"></a>

## SCompositeEditorPanel::UnregisterTabSpawner

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 234 · function

```
void SCompositeEditorPanel::UnregisterTabSpawner()
```

AST · строки 234–241

```
236 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
237 Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
239   Вызывает LevelEditorTabManager->UnregisterTabSpawner(CompositingEditorPanel::CompositeEditorTabName)
```

<a id="sym-127219"></a>

## SCompositeEditorPanel::UpdateActivePanelSelection

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 243 · function

```
void SCompositeEditorPanel::UpdateActivePanelSelection(const TArray<UObject * > & InSelection)
```

AST · строки 243–262

```
245 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
246 Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
248   Если (TSharedPtr<SDockTab> Tab = LevelEditorTabManager->FindExistingLiveTab(CompositingEditorPanel::CompositeEditorTabName))
250     Если (TSharedPtr<SCompositeEditorPanel> CompositePanel = StaticCastSharedPtr<SCompositeEditorPanel>(Tab->GetContent().ToSharedPtr()))
252       Вызывает CompositePanel->SelectObjects(InSelection)
255       Если (CompositePanel->GetSelectedObjects().Num() > 0)
257         Вызывает LevelEditorTabManager->DrawAttention(Tab.ToSharedRef())
```

<a id="sym-127220"></a>

## SCompositeEditorPanel::GetActivePanelSelection

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 264 · function

```
TArray<UObject * > SCompositeEditorPanel::GetActivePanelSelection()
```

AST · строки 264–279

```
266 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
267 Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
269   Если (TSharedPtr<SDockTab> Tab = LevelEditorTabManager->FindExistingLiveTab(CompositingEditorPanel::CompositeEditorTabName))
271     Если (TSharedPtr<SCompositeEditorPanel> CompositePanel = StaticCastSharedPtr<SCompositeEditorPanel>(Tab->GetContent().ToSharedPtr()))
273       Возвращает CompositePanel->GetSelectedObjects()
278 Возвращает { }
```

<a id="sym-127221"></a>

## SCompositeEditorPanel::Construct

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 281 · function

```
void SCompositeEditorPanel::Construct(const FArguments & InArgs)
```

AST · строки 281–332

```
283 Объявляет — FDetailsViewArgs DetailsViewArgs;
284 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
285 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
286 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
288 Записывает в DetailsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs)
289 Вызывает DetailsView->SetKeyframeHandler(MakeShared<FCompositeDetailKeyframeHandler>())
290 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(ACompositeActor::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([] { return MakeShared<FCompositeActorPanelDetailCustomization>(); }))
297 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UCompositeLayerPlate::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(this, &SCompositeEditorPanel::CreateCustomization<UCompositeLayerPlate, FCompositeLayerPlateCustomization>))
299 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UCompositeLayerSceneCapture::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(this, &SCompositeEditorPanel::CreateCustomization<UCompositeLayerSceneCapture, FCompositeLayerSceneCaptureCustomization>))
301 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UCompositeLayerPlanarReflection::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(this, &SCompositeEditorPanel::CreateCustomization<UCompositeLayerPlanarReflection, FCompositeLayerPlanarReflectionCustomization>))
303 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UCompositeLayerShadowReflection::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(this, &SCompositeEditorPanel::CreateCustomization<UCompositeLayerShadowReflection, FCompositeLayerShadowReflectionCustomization>))
305 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UCompositeLayerSingleLightShadow::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(this, &SCompositeEditorPanel::CreateCustomization<UCompositeLayerSingleLightShadow, FCompositeLayerSingleLightShadowCustomization>))
307 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UCompositeLayerMainRender::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(this, &SCompositeEditorPanel::CreateCustomization<UCompositeLayerMainRender, FCompositeLayerSimplePassesCustomization>))
309 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UCompositeLayerProcessing::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(this, &SCompositeEditorPanel::CreateCustomization<UCompositeLayerProcessing, FCompositeLayerSimplePassesCustomization>))
312 Операция — ChildSlot [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(0.25f) .MinSize(this, &SCompositeEditorPanel::GetLayerTreeMinHeight) [ SAssignNew(LayerTree, SCompositePanelLayerTree) .OnSelectionChanged(this, &SCompositeEditorPanel::OnLayerSelectionChanged) .OnLayerStateChanged(this, &SCompositeEditorPanel::OnLayerStateChanged) ] +SSplitter::Slot() .Value(0.75f) [ DetailsView.ToSharedRef() ] ]
```

<a id="sym-127222"></a>

## SCompositeEditorPanel::Construct::__anon1bd554010402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 291 · function

```
SCompositeEditorPanel::Construct::__anon1bd554010402
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — []
292 Возвращает MakeShared<FCompositeActorPanelDetailCustomization>()
```

<a id="sym-127223"></a>

## SCompositeEditorPanel::SelectCompositeActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 334 · function

```
void SCompositeEditorPanel::SelectCompositeActors(const TArray<TWeakObjectPtr<ACompositeActor>> & InCompositeActors)
```

AST · строки 334–340

```
336 Если (LayerTree.IsValid())
338   Вызывает LayerTree->SelectCompositeActors(InCompositeActors)
```

<a id="sym-127224"></a>

## SCompositeEditorPanel::SelectObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 342 · function

```
void SCompositeEditorPanel::SelectObjects(const TArray<UObject * > & InSelection)
```

AST · строки 342–422

```
344 Объявляет — TArray<UObject*> CompositeActorsAndLayers;
345 Объявляет — TMap<UCompositeLayerBase*, TArray<UCompositePassBase*>> CompositePasses;
347 Перебор — for (UObject* Object : InSelection)
349   Если (!Object)
351     Переходит к следующей итерации — continue;
354   Если (Object->IsA<ACompositeActor>() || Object->IsA<UCompositeLayerBase>())
356     Вызывает CompositeActorsAndLayers.Add(Object)
359   Объявляет — UCompositePassBase* Pass = Cast<UCompositePassBase>(Object);
360   Если (Pass && !Pass->IsA<UCompositeLayerBase>())
362     Если (UCompositeLayerBase* ParentLayer = Pass->GetTypedOuter<UCompositeLayerBase>())
364       Вызывает CompositeActorsAndLayers.Add(ParentLayer)
366       Если (!CompositePasses.Contains(ParentLayer))
368         Вызывает CompositePasses.Add(ParentLayer)
371       Вызывает CompositePasses[ParentLayer].Add(Pass)
376 Если (LayerTree.IsValid())
378   Вызывает LayerTree->SelectObjects(CompositeActorsAndLayers)
381 Перебор — for (const TTuple<UClass*, TArray<TWeakPtr<IDetailCustomization>>>& CustomizationsForClass : InstancedCustomizations)
383   Объявляет — UClass* LayerClass = CustomizationsForClass.Key;
384   Если (!LayerClass || !LayerClass->IsChildOf(UCompositeLayerBase::StaticClass()))
386     Переходит к следующей итерации — continue;
389   Перебор — for (const TPair<UCompositeLayerBase*, TArray<UCompositePassBase*>>& PassesForLayer : CompositePasses)
391     Объявляет — UCompositeLayerBase* Layer = PassesForLayer.Key;
392     Если (!Layer || !Layer->IsA(LayerClass))
394       Переходит к следующей итерации — continue;
397     Объявляет — TArray<UCompositePassBase*> Passes = PassesForLayer.Value;
399     Перебор — for (const TWeakPtr<IDetailCustomization>& WeakCustomization : CustomizationsForClass.Value)
401       Объявляет — TSharedPtr<IDetailCustomization> Pinned = WeakCustomization.Pin();
402       Если (!Pinned.IsValid())
404         Переходит к следующей итерации — continue;
409       Объявляет — FCompositeLayerCustomization* Host = static_cast<FCompositeLayerCustomization*>(Pinned.Get());
410       Если (!Host->IsCustomizingObject(Layer))
412         Переходит к следующей итерации — continue;
415       Если (TSharedPtr<SCompositePassTreePanel> PassPanel = Host->GetPassPanelWidget())
417         Вызывает PassPanel->SelectPasses(Passes)
```

<a id="sym-127225"></a>

## SCompositeEditorPanel::GetSelectedObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 424 · function

```
TArray<UObject * > SCompositeEditorPanel::GetSelectedObjects() const
```

AST · строки 424–459

```
426 Объявляет — TArray<UObject*> SelectedObjects;
427 Если (LayerTree.IsValid())
429   Вызывает SelectedObjects.Append(LayerTree->GetSelectedObjects())
432 Перебор — for (const TTuple<UClass*, TArray<TWeakPtr<IDetailCustomization>>>& CustomizationsForClass : InstancedCustomizations)
434   Объявляет — UClass* LayerClass = CustomizationsForClass.Key;
435   Если (!LayerClass || !LayerClass->IsChildOf(UCompositeLayerBase::StaticClass()))
437     Переходит к следующей итерации — continue;
440   Перебор — for (const TWeakPtr<IDetailCustomization>& WeakCustomization : CustomizationsForClass.Value)
442     Объявляет — TSharedPtr<IDetailCustomization> Pinned = WeakCustomization.Pin();
443     Если (!Pinned.IsValid())
445       Переходит к следующей итерации — continue;
450     Объявляет — FCompositeLayerCustomization* Host = static_cast<FCompositeLayerCustomization*>(Pinned.Get());
451     Если (TSharedPtr<SCompositePassTreePanel> PassPanel = Host->GetPassPanelWidget())
453       Вызывает SelectedObjects.Append(PassPanel->GetSelectedPasses())
458 Возвращает SelectedObjects
```

<a id="sym-127226"></a>

## SCompositeEditorPanel::OnLayerSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 461 · function

```
void SCompositeEditorPanel::OnLayerSelectionChanged(const TArray<UObject * > & SelectedLayers)
```

AST · строки 461–472

```
463 Если (DetailsView.IsValid())
466   Вызывает InstancedCustomizations.Empty()
468   Вызывает DetailsView->SetObjects(SelectedLayers)
471 Вызывает GetOnSelectionChanged().Broadcast()
```

<a id="sym-127227"></a>

## SCompositeEditorPanel::OnLayerStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 474 · function

```
void SCompositeEditorPanel::OnLayerStateChanged()
```

AST · строки 474–480

```
476 Если (DetailsView.IsValid())
478   Вызывает DetailsView->ForceRefresh()
```

<a id="sym-127228"></a>

## SCompositeEditorPanel::GetLayerTreeMinHeight

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.cpp, строка 482 · function

```
float SCompositeEditorPanel::GetLayerTreeMinHeight() const
```

AST · строки 482–498

```
484 Если (LayerTree.IsValid())
486   Объявляет — const float PanelHeight = GetCachedGeometry().GetAbsoluteSize().Y;
487   Объявляет — const float LayerTreeHeight = LayerTree->GetMinimumHeight();
491   Если (PanelHeight > LayerTreeHeight)
493     Возвращает LayerTreeHeight
497 Возвращает 0.0f
```

<a id="sym-127229"></a>

## SCompositeEditorPanel::DECLARE_MULTICAST_DELEGATE

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 19 · prototype

```
SCompositeEditorPanel::DECLARE_MULTICAST_DELEGATE(FOnSelectionChanged)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-127230"></a>

## SCompositeEditorPanel::UnregisterTabSpawner

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 25 · prototype

```
void SCompositeEditorPanel::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-0128.md#sym-127218)

Комментарий исходника

```
Unregisters the tab spawner for the panel with the editor
```

<a id="sym-127231"></a>

## SCompositeEditorPanel::UpdateActivePanelSelection

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 28 · prototype

```
void SCompositeEditorPanel::UpdateActivePanelSelection(const TArray<UObject * > & InSelection)
```

[Разбор связанной реализации](symbols-0128.md#sym-127219)

Комментарий исходника

```
Updates the selected composite actors, layers, and passes in the active Composure panel, if one is open
```

<a id="sym-127232"></a>

## SCompositeEditorPanel::GetActivePanelSelection

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 31 · prototype

```
TArray<UObject * > SCompositeEditorPanel::GetActivePanelSelection()
```

[Разбор связанной реализации](symbols-0128.md#sym-127220)

Комментарий исходника

```
Gets the currently selected composite actors, layers, and passes in the active Composure panel, if one is open
```

<a id="sym-127233"></a>

## SCompositeEditorPanel::GetOnSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 34 · function

```
FOnSelectionChanged & SCompositeEditorPanel::GetOnSelectionChanged()
```

Границы Ctags · строки 34–34

```
34 Объявляет — static FOnSelectionChanged Instance;
34 Возвращает Instance
```

<a id="sym-127234"></a>

## SCompositeEditorPanel::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 37 · function

```
SCompositeEditorPanel::SLATE_BEGIN_ARGS(SCompositeEditorPanel)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-127235"></a>

## SCompositeEditorPanel::SLATE_END_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 38 · prototype

```
SCompositeEditorPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-127236"></a>

## SCompositeEditorPanel::SelectCompositeActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 43 · prototype

```
void SCompositeEditorPanel::SelectCompositeActors(const TArray<TWeakObjectPtr<ACompositeActor>> & InCompositeActors)
```

[Разбор связанной реализации](symbols-0128.md#sym-127223)

Комментарий исходника

```
Selects the specified composite actors in the layer tree
```

<a id="sym-127237"></a>

## SCompositeEditorPanel::SelectObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 47 · prototype

```
void SCompositeEditorPanel::SelectObjects(const TArray<UObject * > & InSelection)
```

[Разбор связанной реализации](symbols-0128.md#sym-127224)

Комментарий исходника

```
Selects any composite actors, layers, and passes in the specified list of objects
```

<a id="sym-127238"></a>

## SCompositeEditorPanel::GetSelectedObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 50 · prototype

```
TArray<UObject * > SCompositeEditorPanel::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127225)

Комментарий исходника

```
Gets the actively selected composite actors, layers, and passes in this panel
```

<a id="sym-127239"></a>

## SCompositeEditorPanel::OnLayerSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 53 · prototype

```
void SCompositeEditorPanel::OnLayerSelectionChanged(const TArray<UObject * > & SelectedLayers)
```

[Разбор связанной реализации](symbols-0128.md#sym-127226)

Комментарий исходника

```
Raised when the selected layers in the tree view have changed
```

<a id="sym-127240"></a>

## SCompositeEditorPanel::OnLayerStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 56 · prototype

```
void SCompositeEditorPanel::OnLayerStateChanged()
```

[Разбор связанной реализации](symbols-0128.md#sym-127227)

Комментарий исходника

```
Raised when a layer's editable state changes (e.g. Solo toggled); forces details view to re-evaluate CanEditChange
```

<a id="sym-127241"></a>

## SCompositeEditorPanel::GetLayerTreeMinHeight

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 59 · prototype

```
float SCompositeEditorPanel::GetLayerTreeMinHeight() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127228)

Комментарий исходника

```
Gets the minimum height to display the full layer tree
```

<a id="sym-127242"></a>

## SCompositeEditorPanel::CreateCustomization

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositeEditorPanel.h, строка 66 · function

```
TSharedRef<IDetailCustomization> SCompositeEditorPanel::CreateCustomization()
```

AST · строки 66–78

```
68 Объявляет — TSharedRef<IDetailCustomization> Customization = TCustomization::MakeInstance();
70 Если (!InstancedCustomizations.Contains(TClass::StaticClass()))
72   Вызывает InstancedCustomizations.Add(TClass::StaticClass(), { })
75 Вызывает InstancedCustomizations[TClass::StaticClass()].Add(Customization)
77 Возвращает Customization
```

<a id="sym-127243"></a>

## SCompositeMeshVisualizationToolBarButton::DECLARE_DELEGATE_RetVal

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 60 · function

```
SCompositeMeshVisualizationToolBarButton::DECLARE_DELEGATE_RetVal(TSharedRef<SWidget>,FOnGetMenuContent)
```

Границы Ctags · строки 60–62

```
62 Пустое тело функции.
```

<a id="sym-127244"></a>

## SCompositeMeshVisualizationToolBarButton::SLATE_ARGUMENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 63 · function

```
SCompositeMeshVisualizationToolBarButton::SLATE_ARGUMENT(FText,ToolTipText)
```

Границы Ctags · строки 63–95

```
71 Записывает в OnGetMenuContent значение InArgs._OnGetMenuContent
73 Вызывает SetToolTipText(InArgs._ToolTipText)
77 Объявляет — const FToolBarStyle& RaisedToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("ViewportToolbar.Raised");
78 Записывает в ComboStyle значение FComboButtonStyle(RaisedToolbarStyle.ComboButtonStyle) .SetButtonStyle(RaisedToolbarStyle.ButtonStyle)
81 Операция — ChildSlot [ SNew(SComboButton) .ContentPadding(FMargin(2.0f, 4.0f)) .ComboButtonStyle(&ComboStyle) .HasDownArrow(true) .OnGetMenuContent(this, &SCompositeMeshVisualizationToolBarButton::HandleGetMenuContent) .ButtonContent() [ SNew(SImage) .Image(InArgs._IconBrush) .ColorAndOpacity(InArgs._IconColor) ] ]
```

<a id="sym-127245"></a>

## SCompositeMeshVisualizationToolBarButton::HandleGetMenuContent

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 98 · function

```
TSharedRef<SWidget> SCompositeMeshVisualizationToolBarButton::HandleGetMenuContent()
```

AST · строки 98–101

```
100 Возвращает OnGetMenuContent.IsBound() ? OnGetMenuContent.Execute() : SNullWidget::NullWidget
```

<a id="sym-127246"></a>

## SCompositePanelLayerTreeToolbar::DECLARE_DELEGATE_OneParam

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 117 · prototype

```
SCompositePanelLayerTreeToolbar::DECLARE_DELEGATE_OneParam(FOnPilotCameraToggled,bool)
```

Явное объявление · строки 117–117

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPilotCameraToggled,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-127247"></a>

## SCompositePanelLayerTreeToolbar::DECLARE_DELEGATE_OneParam

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 118 · function

```
SCompositePanelLayerTreeToolbar::DECLARE_DELEGATE_OneParam(FOnLayerAdded,const UClass *)
```

Границы Ctags · строки 118–121

```
121 Пустое тело функции.
```

<a id="sym-127248"></a>

## SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 122 · function

```
SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE(bool,CanAddLayer)
```

Границы Ctags · строки 122–249

```
135 Записывает в IsPilotingCamera значение InArgs._IsPilotingCamera
136 Записывает в CanAddLayer значение InArgs._CanAddLayer
137 Записывает в MeshVisualizationMode значение InArgs._MeshVisualizationMode
138 Записывает в OnPilotCameraToggled значение InArgs._OnPilotCameraToggled
139 Записывает в OnMeshVisualizationModeChanged значение InArgs._OnMeshVisualizationModeChanged
140 Записывает в OnFilterChanged значение InArgs._OnFilterChanged
141 Записывает в OnCompositeActorAdded значение InArgs._OnCompositeActorAdded
142 Записывает в OnLayerAdded значение InArgs._OnLayerAdded
144 Вызывает InitializeFilters()
146 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddMediaButtonLabel", "Add")) .ToolTipText(LOCTEXT("AddMediaButtonToolTip", "Add new composite layer to the selected composite actor")) .OnGetMenuContent(this, &SCompositePanelLayerTreeToolbar::GetAddMenuContent) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 4.f, 0.f) [ SNew(SCheckBox) .Padding(FMargin(8.0f, 8.0f)) .Style(&FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("ViewportToolbar.Raised").ToggleButton) .Type(ESlateCheckBoxType::ToggleButton) .ToolTipText(LOCTEXT("PilotButtonToolTip", "Pilot the camera actor associated with the selected composite actor")) .IsEnabled(InArgs._CanPilotCamera) .IsChecked_Lambda([this] { return IsPilotingCamera.Get(false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState CheckState) { OnPilotCameraToggled.ExecuteIfBound(CheckState == ECheckBoxState::Checked); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("LevelViewport.PilotSelectedActor")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SCompositeMeshVisualizationToolBarButton) .ToolTipText(LOCTEXT("MeshVisualizationButtonToolTip", "Composite mesh visualization mode.\n\n" "Drives the scalar parameter \"MeshVisualization\" on the material parameter collection MPC_Composite (0 = off, 1 = on).\n\n" "The default plugin composite-mesh materials sample this parameter to overlay a debug UV grid. " "Custom materials can opt in by sampling the same parameter on MPC_Composite and using the " "MF_CompositeMeshVizGrid material function to generate the grid mask.")) .IconBrush(FCompositeEditorStyle::Get().GetBrush("CompositeEditor.CompositeMeshVisualization")) .IconColor_Lambda([this]() -> FSlateColor { return MeshVisualizationMode.Get(ECompositeMeshVisualizationMode::Disabled) != ECompositeMeshVisualizationMode::Disabled ? FSlateColor(FStyleColors::AccentBlue) : FSlateColor::UseForeground(); }) .OnGetMenuContent(this, &SCompositePanelLayerTreeToolbar::GetMeshVisualizationMenuContent) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ UE::MediaProfile::Menus::CreateMediaProfileToolBarButton(LOCTEXT("MediaProfileToolBarButtonTooltip", "Open or select a media profile")) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SFilterSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search for specific composite layers")) .OnTextChanged_Lambda([this](const FText& InText) { TextFilter->SetRawFilterText(InText); }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] ] ]
```

<a id="sym-127249"></a>

## SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE::__anonc10334270102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 179 · function

```
SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE::__anonc10334270102
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [this]
180 Возвращает IsPilotingCamera.Get(false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-127250"></a>

## SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE::__anonc10334270202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 183 · function

```
SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE::__anonc10334270202(ECheckBoxState CheckState)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [this]
184 Вызывает OnPilotCameraToggled.ExecuteIfBound(CheckState == ECheckBoxState::Checked)
```

<a id="sym-127251"></a>

## SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE::__anonc10334270302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 206 · function

```
FSlateColor SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE::__anonc10334270302()
```

Лямбда AST · строки 206–210

```
205 Захват лямбды — [this]
207 Возвращает MeshVisualizationMode.Get(ECompositeMeshVisualizationMode::Disabled) != ECompositeMeshVisualizationMode::Disabled ? FSlateColor(FStyleColors::AccentBlue) : FSlateColor::UseForeground()
```

<a id="sym-127252"></a>

## SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE::__anonc10334270402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 228 · function

```
SCompositePanelLayerTreeToolbar::SLATE_ATTRIBUTE::__anonc10334270402(const FText& InText)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [this]
229 Вызывает TextFilter->SetRawFilterText(InText)
```

<a id="sym-127253"></a>

## SCompositePanelLayerTreeToolbar::ItemPassesFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 252 · function

```
bool SCompositePanelLayerTreeToolbar::ItemPassesFilters(const FFilterType & InItem) const
```

Возвращает результат TextFilter->PassesFilter с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает TextFilter->PassesFilter(InItem)
```

<a id="sym-127254"></a>

## SCompositePanelLayerTreeToolbar::ClearFilter

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 258 · function

```
void SCompositePanelLayerTreeToolbar::ClearFilter()
```

AST · строки 258–261

```
260 Вызывает TextFilter->SetRawFilterText(FText::GetEmpty())
```

<a id="sym-127255"></a>

## SCompositePanelLayerTreeToolbar::InitializeFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 265 · function

```
void SCompositePanelLayerTreeToolbar::InitializeFilters()
```

AST · строки 265–290

```
267 Записывает в TextFilter значение MakeShared<FCompositeLayersFilter>(FCompositeLayersFilter::FItemToStringArray::CreateLambda([](const FFilterType& InItem, TArray<FString>& OutStrings) { if (!InItem.IsValid()) { return; } if (!InItem->HasValidCompositeActor()) { return; } OutStrings.Add(InItem->CompositeActor->GetActorNameOrLabel()); OutStrings.Add(InItem->CompositeActor->GetClass()->GetDisplayNameText().ToString()); if (UCompositeLayerBase* CompositeLayer = InItem->GetCompositeLayer()) { OutStrings.Add(CompositeLayer->GetDisplayName()); OutStrings.Add(CompositeLayer->GetClass()->GetDisplayNameText().ToString()); } }))
289 Вызывает TextFilter->OnChanged().AddSP(this, &SCompositePanelLayerTreeToolbar::FilterChanged)
```

<a id="sym-127256"></a>

## SCompositePanelLayerTreeToolbar::InitializeFilters::__anonc10334270502

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 268 · function

```
SCompositePanelLayerTreeToolbar::InitializeFilters::__anonc10334270502(const FFilterType& InItem, TArray<FString>& OutStrings)
```

Лямбда AST · строки 268–287

```
267 Захват лямбды — []
269 Если (!InItem.IsValid())
271   Завершает вызов без значения
274 Если (!InItem->HasValidCompositeActor())
276   Завершает вызов без значения
279 Вызывает OutStrings.Add(InItem->CompositeActor->GetActorNameOrLabel())
280 Вызывает OutStrings.Add(InItem->CompositeActor->GetClass()->GetDisplayNameText().ToString())
282 Если (UCompositeLayerBase* CompositeLayer = InItem->GetCompositeLayer())
284   Вызывает OutStrings.Add(CompositeLayer->GetDisplayName())
285   Вызывает OutStrings.Add(CompositeLayer->GetClass()->GetDisplayNameText().ToString())
```

<a id="sym-127257"></a>

## SCompositePanelLayerTreeToolbar::GetAddMenuContent

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 293 · function

```
TSharedRef<SWidget> SCompositePanelLayerTreeToolbar::GetAddMenuContent()
```

AST · строки 293–372

```
295 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
296 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuAfterSelection, nullptr);
298 Вызывает MenuBuilder.BeginSection("Actor", LOCTEXT("AddActorSectionLabel", "Actor"))
300 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PlaceCompositeActorLabel", "Place Composite Actor"), LOCTEXT("PlaceCompositeActorToolTip", "Add a new Composite Actor to the level"), FSlateIconFinder::FindIconForClass(ACompositeActor::StaticClass()), FUIAction(FExecuteAction::CreateSP(this, &SCompositePanelLayerTreeToolbar::AddActor)))
306 Вызывает MenuBuilder.EndSection()
308 Вызывает MenuBuilder.BeginSection("Actor", LOCTEXT("AddLayerSectionLabel", "Layer"))
310 Объявляет — TArray<UClass*> BaseLayerTypes;
311 Объявляет — const bool bRecursive = false;
312 Вызывает GetDerivedClasses(UCompositeLayerBase::StaticClass(), BaseLayerTypes, bRecursive)
314 Объявляет — auto ShouldSkipClass = [](const UClass* InClass) { constexpr EClassFlags InvalidClassFlags = CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract; return InClass->HasAnyClassFlags(InvalidClassFlags) || InClass->GetName().StartsWith(TEXT("SKEL_")) || InClass->GetName().StartsWith(TEXT("REINST_")); };
323 Перебор — for (const UClass* BaseLayerType : BaseLayerTypes)
325   Если (ShouldSkipClass(BaseLayerType))
327     Переходит к следующей итерации — continue;
330   Вызывает MenuBuilder.AddMenuEntry( BaseLayerType->GetDisplayNameText(), BaseLayerType->GetToolTipText(), FSlateIconFinder::FindIconForClass(BaseLayerType), FUIAction( FExecuteAction::CreateSP(this, &SCompositePanelLayerTreeToolbar::AddLayer, BaseLayerType), FCanExecuteAction::CreateLambda([this] { return CanAddLayer.Get(true); })))
340 Объявляет — bool bHasAddedSeparator = false;
341 Перебор — for (const UClass* BaseLayerType : BaseLayerTypes)
343   Объявляет — TArray<UClass*> ChildLayerTypes;
344   Вызывает GetDerivedClasses(BaseLayerType, ChildLayerTypes)
346   Перебор — for (const UClass* ChildLayerType : ChildLayerTypes)
348     Если (ShouldSkipClass(ChildLayerType))
350       Переходит к следующей итерации — continue;
353     Если (!bHasAddedSeparator)
355       Вызывает MenuBuilder.AddSeparator()
356       Записывает в bHasAddedSeparator значение true
359     Вызывает MenuBuilder.AddMenuEntry( ChildLayerType->GetDisplayNameText(), ChildLayerType->GetToolTipText(), FSlateIconFinder::FindIconForClass(ChildLayerType), FUIAction( FExecuteAction::CreateSP(this, &SCompositePanelLayerTreeToolbar::AddLayer, ChildLayerType), FCanExecuteAction::CreateLambda([this] { return CanAddLayer.Get(true); })))
369 Вызывает MenuBuilder.EndSection()
371 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-127258"></a>

## SCompositePanelLayerTreeToolbar::GetAddMenuContent::__anonc10334270602

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 315 · function

```
SCompositePanelLayerTreeToolbar::GetAddMenuContent::__anonc10334270602(const UClass* InClass)
```

Лямбда AST · строки 315–320

```
314 Захват лямбды — []
316 Объявляет — constexpr EClassFlags InvalidClassFlags = CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract;
317 Возвращает InClass->HasAnyClassFlags(InvalidClassFlags) || InClass->GetName().StartsWith(TEXT("SKEL_")) || InClass->GetName().StartsWith(TEXT("REINST_"))
```

<a id="sym-127259"></a>

## SCompositePanelLayerTreeToolbar::GetAddMenuContent::__anonc10334270702

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 336 · function

```
SCompositePanelLayerTreeToolbar::GetAddMenuContent::__anonc10334270702
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [this]
336 Возвращает CanAddLayer.Get(true)
```

<a id="sym-127260"></a>

## SCompositePanelLayerTreeToolbar::GetAddMenuContent::__anonc10334270802

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 365 · function

```
SCompositePanelLayerTreeToolbar::GetAddMenuContent::__anonc10334270802
```

Лямбда AST · строки 365–365

```
365 Захват лямбды — [this]
365 Возвращает CanAddLayer.Get(true)
```

<a id="sym-127261"></a>

## SCompositePanelLayerTreeToolbar::GetMeshVisualizationMenuContent

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 375 · function

```
TSharedRef<SWidget> SCompositePanelLayerTreeToolbar::GetMeshVisualizationMenuContent()
```

AST · строки 375–420

```
377 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
378 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuAfterSelection, nullptr);
380 Вызывает MenuBuilder.BeginSection("CompositeMeshVisualization", LOCTEXT("MeshVisualizationSectionLabel", "Composite Mesh Visualization"))
382 Объявляет — auto MakeEntry = [this, &MenuBuilder](ECompositeMeshVisualizationMode InMode, const FText& Label, const FText& ToolTip) { MenuBuilder.AddMenuEntry( Label, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, InMode] { OnMeshVisualizationModeChanged.ExecuteIfBound(InMode); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, InMode] { return MeshVisualizationMode.Get(ECompositeMeshVisualizationMode::Disabled) == InMode; })), NAME_None, EUserInterfaceActionType::RadioButton); };
402 Вызывает MakeEntry( ECompositeMeshVisualizationMode::Disabled, LOCTEXT("MeshVisualizationDisabled", "Disable Visualization"), LOCTEXT("MeshVisualizationDisabledToolTip", "Composite mesh visualization is off."))
407 Вызывает MakeEntry( ECompositeMeshVisualizationMode::EnabledWhenNotPiloting, LOCTEXT("MeshVisualizationEnabledWhenNotPiloting", "Visualize When Not Piloting"), LOCTEXT("MeshVisualizationEnabledWhenNotPilotingToolTip", "Show the composite mesh debug grid only when the active composite actor's camera is not being piloted."))
412 Вызывает MakeEntry( ECompositeMeshVisualizationMode::Enabled, LOCTEXT("MeshVisualizationEnabled", "Always Visualize"), LOCTEXT("MeshVisualizationEnabledToolTip", "Always show the composite mesh debug grid."))
417 Вызывает MenuBuilder.EndSection()
419 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-127262"></a>

## SCompositePanelLayerTreeToolbar::GetMeshVisualizationMenuContent::__anonc10334270902

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 383 · function

```
SCompositePanelLayerTreeToolbar::GetMeshVisualizationMenuContent::__anonc10334270902(ECompositeMeshVisualizationMode InMode, const FText& Label, const FText& ToolTip)
```

Лямбда AST · строки 383–400

```
382 Захват лямбды — [this, &MenuBuilder]
384 Вызывает MenuBuilder.AddMenuEntry( Label, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, InMode] { OnMeshVisualizationModeChanged.ExecuteIfBound(InMode); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, InMode] { return MeshVisualizationMode.Get(ECompositeMeshVisualizationMode::Disabled) == InMode; })), NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-127263"></a>

## SCompositePanelLayerTreeToolbar::GetMeshVisualizationMenuContent::__anonc10334270902::__anonc10334270a02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 390 · function

```
SCompositePanelLayerTreeToolbar::GetMeshVisualizationMenuContent::__anonc10334270902::__anonc10334270a02
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [this, InMode]
391 Вызывает OnMeshVisualizationModeChanged.ExecuteIfBound(InMode)
```

<a id="sym-127264"></a>

## SCompositePanelLayerTreeToolbar::GetMeshVisualizationMenuContent::__anonc10334270902::__anonc10334270b02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 395 · function

```
SCompositePanelLayerTreeToolbar::GetMeshVisualizationMenuContent::__anonc10334270902::__anonc10334270b02
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [this, InMode]
396 Возвращает MeshVisualizationMode.Get(ECompositeMeshVisualizationMode::Disabled) == InMode
```

<a id="sym-127265"></a>

## SCompositePanelLayerTreeToolbar::AddActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 423 · function

```
void SCompositePanelLayerTreeToolbar::AddActor()
```

Передаёт управление OnCompositeActorAdded.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 423–426

```
425 Вызывает OnCompositeActorAdded.ExecuteIfBound()
```

<a id="sym-127266"></a>

## SCompositePanelLayerTreeToolbar::AddLayer

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 429 · function

```
void SCompositePanelLayerTreeToolbar::AddLayer(const UClass * InLayerType)
```

Передаёт управление OnLayerAdded.ExecuteIfBound с аргументами InLayerType. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает OnLayerAdded.ExecuteIfBound(InLayerType)
```

<a id="sym-127267"></a>

## SCompositePanelLayerTreeToolbar::FilterChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 435 · function

```
void SCompositePanelLayerTreeToolbar::FilterChanged()
```

Передаёт управление OnFilterChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-127268"></a>

## SCompositePanelLayerTreeItemRow::FCompositeLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 477 · function

```
SCompositePanelLayerTreeItemRow::FCompositeLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FCompositeLayerDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 477–485

```
481 Объявляет — TSharedRef<FCompositeLayerDragDropOp> Operation = MakeShared<FCompositeLayerDragDropOp>();
482 Записывает в Operation->DraggedItem значение InDraggedItem
483 Вызывает Operation->Construct()
484 Возвращает Operation
```

<a id="sym-127269"></a>

## SCompositePanelLayerTreeItemRow::FCompositeLayerDragDropOp::Construct

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 487 · function

```
void SCompositePanelLayerTreeItemRow::FCompositeLayerDragDropOp::Construct()
```

AST · строки 487–500

```
489 Если (FTreeItemPtr PinnedItem = DraggedItem.Pin())
491   Если (UCompositeLayerBase* CompositeLayer = PinnedItem->GetCompositeLayer())
493     Объявляет — const FString LayerName = !CompositeLayer->GetDisplayName().IsEmpty() ? CompositeLayer->GetDisplayName() : CompositeLayer->GetName();
494     Объявляет — const FSlateBrush* LayerIcon = FSlateIconFinder::FindIconForClass(CompositeLayer->GetClass()).GetIcon();
495     Вызывает SetToolTip(FText::FromString(LayerName), LayerIcon)
499 Вызывает FDecoratedDragDropOp::Construct()
```

<a id="sym-127270"></a>

## SCompositePanelLayerTreeItemRow::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 506 · function

```
SCompositePanelLayerTreeItemRow::SLATE_BEGIN_ARGS(SCompositePanelLayerTreeItemRow)
```

AST · строки 506–506

```
506 Пустое тело функции.
```

<a id="sym-127271"></a>

## SCompositePanelLayerTreeItemRow::SLATE_EVENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 507 · function

```
SCompositePanelLayerTreeItemRow::SLATE_EVENT(FOnCompositeActorActivated,OnCompositeActorActivated)
```

Границы Ctags · строки 507–526

```
514 Записывает в TreeItem значение InTreeItem
515 Записывает в OnCompositeActorActivated значение InArgs._OnCompositeActorActivated
516 Записывает в OnLayerSoloToggled значение InArgs._OnLayerSoloToggled
517 Записывает в OnLayerMoved значение InArgs._OnLayerMoved
519 Объявляет — STableRow<FTreeItemPtr>::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")) .OnDragDetected(this, &SCompositePanelLayerTreeItemRow::HandleDragDetected) .OnCanAcceptDrop(this, &SCompositePanelLayerTreeItemRow::HandleCanAcceptDrop) .OnAcceptDrop(this, &SCompositePanelLayerTreeItemRow::HandleAcceptDrop);
525 Вызывает SMultiColumnTableRow::Construct(Args, InOwnerTable)
```

<a id="sym-127272"></a>

## SCompositePanelLayerTreeItemRow::RequestRename

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 529 · function

```
void SCompositePanelLayerTreeItemRow::RequestRename()
```

AST · строки 529–535

```
531 Если (NameTextBlock.IsValid())
533   Вызывает NameTextBlock->EnterEditingMode()
```

<a id="sym-127273"></a>

## SCompositePanelLayerTreeItemRow::GenerateWidgetForColumn

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 538 · function

```
TSharedRef<SWidget> SCompositePanelLayerTreeItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 538–644

```
542 Объявляет — constexpr float FirstColumnHorizontalPadding = 3.5f;
543 Объявляет — constexpr float SplitterSize = 1.0f;
544 Объявляет — constexpr float ColumnHorizontalPadding = FirstColumnHorizontalPadding + SplitterSize;
546 Если (InColumnName == CompositePanelLayerTree::LayerTreeColumn_Active)
548   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FirstColumnHorizontalPadding, 0.0f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .ToolTipText(LOCTEXT("ItemActiveTooltip", "Activate this composite actor (only one can be active at a time)")) .Visibility(this, &SCompositePanelLayerTreeItemRow::IsItemActiveVisible) .IsChecked(this, &SCompositePanelLayerTreeItemRow::IsItemActive) .IsEnabled(this, &SCompositePanelLayerTreeItemRow::IsItemActiveEnabled) .OnCheckStateChanged(this, &SCompositePanelLayerTreeItemRow::OnIsItemActiveChanged) ]
561 Иначе
561   Если (InColumnName == CompositePanelLayerTree::LayerTreeColumn_Enabled)
563     Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(ColumnHorizontalPadding, 0.0f) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ItemEnabledTooltip", "Enable rendering of this layer")) .IsChecked(this, &SCompositePanelLayerTreeItemRow::IsItemEnabled) .OnCheckStateChanged(this, &SCompositePanelLayerTreeItemRow::OnIsItemEnabledChanged) ]
573   Иначе
573     Если (InColumnName == CompositePanelLayerTree::LayerTreeColumn_Solo)
575       Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(ColumnHorizontalPadding, 0.0f) [ SAssignNew(SoloButtonImage, SImage).Image(FAppStyle::GetBrush("MediaAsset.AssetActions.Solo.Small")) .ToolTipText(LOCTEXT("ItemSoloTooltip", "Solo this layer (hides all others)")) .ColorAndOpacity_Raw(this, &SCompositePanelLayerTreeItemRow::GetItemSoloIconColor) .OnMouseButtonDown(this, &SCompositePanelLayerTreeItemRow::OnItemSoloIconMouseButtonDown) ]
585     Иначе
585       Если (InColumnName == CompositePanelLayerTree::LayerTreeColumn_Name)
587         Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(12) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 1.0f, 6.0f, 1.0f) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage).Image(this, &SCompositePanelLayerTreeItemRow::GetItemIcon) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(NameTextBlock, SInlineEditableTextBlock) .Text(this, &SCompositePanelLayerTreeItemRow::GetItemName) .ToolTipText(this, &SCompositePanelLayerTreeItemRow::GetItemToolTip) .OnTextCommitted(this, &SCompositePanelLayerTreeItemRow::OnItemNameChanged) .IsSelected(FIsSelected::CreateSP(this, &SCompositePanelLayerTreeItemRow::IsSelectedExclusively)) ]
620       Иначе
620         Если (InColumnName == CompositePanelLayerTree::LayerTreeColumn_Type)
622           Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(ColumnHorizontalPadding, 0.0f) [ SNew(STextBlock) .Text(this, &SCompositePanelLayerTreeItemRow::GetItemType) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
631         Иначе
631           Если (InColumnName == CompositePanelLayerTree::LayerTreeColumn_Operation)
633             Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(ColumnHorizontalPadding, 0.0f) [ SNew(STextBlock) .Text(this, &SCompositePanelLayerTreeItemRow::GetItemOperation) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
643 Возвращает SNullWidget::NullWidget
```

<a id="sym-127274"></a>

## SCompositePanelLayerTreeItemRow::GetCompositeActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 646 · function

```
TStrongObjectPtr<ACompositeActor> SCompositePanelLayerTreeItemRow::GetCompositeActor() const
```

AST · строки 646–649

```
648 Возвращает TreeItem->HasValidCompositeActor() ? TreeItem->CompositeActor.Pin() : nullptr
```

<a id="sym-127275"></a>

## SCompositePanelLayerTreeItemRow::IsItemActiveVisible

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 652 · function

```
EVisibility SCompositePanelLayerTreeItemRow::IsItemActiveVisible() const
```

AST · строки 652–658

```
655 Объявляет — const bool bIsVisible = TreeItem->HasValidCompositeActor() && !TreeItem->HasValidCompositeLayer();
657 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-127276"></a>

## SCompositePanelLayerTreeItemRow::IsItemActive

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 661 · function

```
ECheckBoxState SCompositePanelLayerTreeItemRow::IsItemActive() const
```

AST · строки 661–669

```
663 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
665   Возвращает CompositeActor->GetIsActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
668 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-127277"></a>

## SCompositePanelLayerTreeItemRow::IsItemActiveEnabled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 672 · function

```
bool SCompositePanelLayerTreeItemRow::IsItemActiveEnabled() const
```

AST · строки 672–680

```
674 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
676   Возвращает CompositeActor->IsInVPRole()
679 Возвращает true
```

<a id="sym-127278"></a>

## SCompositePanelLayerTreeItemRow::OnIsItemActiveChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 683 · function

```
void SCompositePanelLayerTreeItemRow::OnIsItemActiveChanged(ECheckBoxState InCheckBoxState)
```

AST · строки 683–692

```
685 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
687   Объявляет — const bool bIsActive = (InCheckBoxState == ECheckBoxState::Checked);
689   Вызывает CompositeActor->SetIsActive(bIsActive)
690   Вызывает OnCompositeActorActivated.ExecuteIfBound(bIsActive ? CompositeActor : nullptr)
```

<a id="sym-127279"></a>

## SCompositePanelLayerTreeItemRow::IsItemEnabled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 695 · function

```
ECheckBoxState SCompositePanelLayerTreeItemRow::IsItemEnabled() const
```

AST · строки 695–714

```
697 Если (TreeItem->HasValidCompositeLayer())
699   Если (UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
701     Возвращает CompositeLayer->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
705   Возвращает ECheckBoxState::Unchecked
708 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
710   Возвращает CompositeActor->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
713 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-127280"></a>

## SCompositePanelLayerTreeItemRow::OnIsItemEnabledChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 717 · function

```
void SCompositePanelLayerTreeItemRow::OnIsItemEnabledChanged(ECheckBoxState InCheckBoxState)
```

AST · строки 717–742

```
719 Если (TreeItem->HasValidCompositeLayer())
721   Если (UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
723     Объявляет — FScopedTransaction SetEnabledTransaction(LOCTEXT("SetEnabledTransaction", "Set Enabled"));
724     Вызывает CompositeLayer->Modify()
726     Вызывает CompositeLayer->SetIsEnabled(InCheckBoxState == ECheckBoxState::Checked)
727     Завершает вызов без значения
731   Завершает вызов без значения
734 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
736   Объявляет — FScopedTransaction SetEnabledTransaction(LOCTEXT("SetEnabledTransaction", "Set Enabled"));
737   Вызывает CompositeActor->Modify()
739   Вызывает CompositeActor->SetIsEnabled(InCheckBoxState == ECheckBoxState::Checked)
740   Завершает вызов без значения
```

<a id="sym-127281"></a>

## SCompositePanelLayerTreeItemRow::GetItemSoloIconColor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 745 · function

```
FSlateColor SCompositePanelLayerTreeItemRow::GetItemSoloIconColor() const
```

AST · строки 745–766

```
747 Объявляет — bool bIsLayer = false;
748 Объявляет — bool bIsLayerSolo = false;
749 Если (UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
751   Записывает в bIsLayer значение true
752   Записывает в bIsLayerSolo значение CompositeLayer->bIsSolo
755 Если (!bIsLayer)
757   Возвращает FLinearColor::Transparent
760 Если (SoloButtonImage->IsHovered())
762   Возвращает FStyleColors::ForegroundHover
765 Возвращает (bIsLayerSolo || IsHovered()) ? FSlateColor::UseForeground() : FLinearColor::Transparent
```

<a id="sym-127282"></a>

## SCompositePanelLayerTreeItemRow::OnItemSoloIconMouseButtonDown

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 769 · function

```
FReply SCompositePanelLayerTreeItemRow::OnItemSoloIconMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 769–782

```
771 Если (PointerEvent.GetEffectingButton() != EKeys::LeftMouseButton)
773   Возвращает FReply::Unhandled()
776 Если (OnLayerSoloToggled.IsBound())
778   Возвращает OnLayerSoloToggled.Execute(TreeItem)
781 Возвращает FReply::Unhandled()
```

<a id="sym-127283"></a>

## SCompositePanelLayerTreeItemRow::GetItemSoloVisibility

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 785 · function

```
EVisibility SCompositePanelLayerTreeItemRow::GetItemSoloVisibility() const
```

AST · строки 785–794

```
787 Объявляет — bool bIsLayerSolo = false;
788 Если (UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
790   Записывает в bIsLayerSolo значение CompositeLayer->bIsSolo
793 Возвращает (IsHighlighted() || bIsLayerSolo) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-127284"></a>

## SCompositePanelLayerTreeItemRow::GetItemIcon

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 797 · function

```
const FSlateBrush * SCompositePanelLayerTreeItemRow::GetItemIcon() const
```

AST · строки 797–816

```
799 Если (TreeItem->HasValidCompositeLayer())
801   Если (UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
803     Возвращает FSlateIconFinder::FindIconForClass(CompositeLayer->GetClass()).GetIcon()
807   Возвращает nullptr
810 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
812   Возвращает FSlateIconFinder::FindIconForClass(CompositeActor->GetClass()).GetIcon()
815 Возвращает nullptr
```

<a id="sym-127285"></a>

## SCompositePanelLayerTreeItemRow::GetItemName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 819 · function

```
FText SCompositePanelLayerTreeItemRow::GetItemName() const
```

AST · строки 819–844

```
821 Если (TreeItem->HasValidCompositeLayer())
823   Если (UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
825     Если (CompositeLayer->GetDisplayName().IsEmpty())
828       Возвращает FText::FromString(CompositeLayer->GetName())
831     Возвращает FText::FromString(CompositeLayer->GetDisplayName())
835   Возвращает LOCTEXT("LayerNotConfiguredLabel", "Layer not configured")
838 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
840   Возвращает FText::FromString(CompositeActor->GetActorNameOrLabel())
843 Возвращает FText::GetEmpty()
```

<a id="sym-127286"></a>

## SCompositePanelLayerTreeItemRow::OnItemNameChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 847 · function

```
void SCompositePanelLayerTreeItemRow::OnItemNameChanged(const FText & InNewName,ETextCommit::Type InCommitType)
```

AST · строки 847–869

```
849 Если (TreeItem->HasValidCompositeLayer())
851   Если (UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
853     Объявляет — FScopedTransaction SetLayerNameTransaction(LOCTEXT("SetLayerNameTransaction", "Set Layer Name"));
854     Вызывает CompositeLayer->Modify()
856     Вызывает CompositeLayer->SetDisplayName(InNewName.ToString())
857     Завершает вызов без значения
861   Завершает вызов без значения
864 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
866   Объявляет — FScopedTransaction RenameActorTransaction(LOCTEXT("RenameActorTransaction", "Rename Composite Actor"));
867   Вызывает FActorLabelUtilities::RenameExistingActor(CompositeActor.Get(), InNewName.ToString(), true)
```

<a id="sym-127287"></a>

## SCompositePanelLayerTreeItemRow::GetItemToolTip

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 872 · function

```
FText SCompositePanelLayerTreeItemRow::GetItemToolTip() const
```

AST · строки 872–890

```
874 Если (TreeItem.IsValid())
876   Если (TreeItem->HasValidCompositeLayer())
878     Если (const UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
880       Возвращает CompositeLayer->GetClass()->GetToolTipText()
883   Иначе
883     Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
885       Возвращает CompositeActor->GetClass()->GetToolTipText()
889 Возвращает FText::GetEmpty()
```

<a id="sym-127288"></a>

## SCompositePanelLayerTreeItemRow::GetItemType

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 893 · function

```
FText SCompositePanelLayerTreeItemRow::GetItemType() const
```

AST · строки 893–911

```
895 Если (TreeItem->HasValidCompositeLayer())
897   Если (UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
899     Возвращает CompositeLayer->GetClass()->GetDisplayNameText()
902   Возвращает LOCTEXT("NoneTypeLabel", "None")
905 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = GetCompositeActor())
907   Возвращает CompositeActor->GetClass()->GetDisplayNameText()
910 Возвращает FText::GetEmpty()
```

<a id="sym-127289"></a>

## SCompositePanelLayerTreeItemRow::GetItemOperation

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 914 · function

```
FText SCompositePanelLayerTreeItemRow::GetItemOperation() const
```

AST · строки 914–922

```
916 Если (UCompositeLayerBase* CompositeLayer = TreeItem->GetCompositeLayer())
918   Возвращает StaticEnum<ECompositeCoreMergeOp>()->GetDisplayNameTextByValue((int64)CompositeLayer->Operation)
921 Возвращает LOCTEXT("NullOperationLabel", "-")
```

<a id="sym-127290"></a>

## SCompositePanelLayerTreeItemRow::HandleDragDetected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 925 · function

```
FReply SCompositePanelLayerTreeItemRow::HandleDragDetected(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 925–944

```
927 Если (!TreeItem.IsValid())
929   Возвращает FReply::Unhandled()
932 Если (!TreeItem->HasValidCompositeLayer())
934   Возвращает FReply::Unhandled()
937 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
939   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = FCompositeLayerDragDropOp::New(TreeItem);
940   Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
943 Возвращает FReply::Unhandled()
```

<a id="sym-127291"></a>

## SCompositePanelLayerTreeItemRow::HandleCanAcceptDrop

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 947 · function

```
TOptional<EItemDropZone> SCompositePanelLayerTreeItemRow::HandleCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,FTreeItemPtr InTreeItem)
```

AST · строки 947–968

```
949 Объявляет — TSharedPtr<FCompositeLayerDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FCompositeLayerDragDropOp>();
951 Если (!DragDropOp.IsValid() || !DragDropOp->DraggedItem.IsValid())
953   Возвращает TOptional<EItemDropZone>()
956 Объявляет — FTreeItemPtr DraggedItem = DragDropOp->DraggedItem.Pin();
957 Если (DraggedItem->HasValidCompositeActor() && DraggedItem->CompositeActor.Get() == InTreeItem->CompositeActor.Get())
959   Если (!InTreeItem->HasValidCompositeLayer())
961     Возвращает EItemDropZone::BelowItem
964   Возвращает InItemDropZone == EItemDropZone::OntoItem ? EItemDropZone::AboveItem : InItemDropZone
967 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-127292"></a>

## SCompositePanelLayerTreeItemRow::HandleAcceptDrop

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 971 · function

```
FReply SCompositePanelLayerTreeItemRow::HandleAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,FTreeItemPtr InTreeItem)
```

AST · строки 971–996

```
973 Объявляет — TSharedPtr<FCompositeLayerDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FCompositeLayerDragDropOp>();
975 Если (!DragDropOp.IsValid() || !DragDropOp->DraggedItem.IsValid())
977   Возвращает FReply::Unhandled()
980 Если (OnLayerMoved.IsBound())
982   Объявляет — int32 DestIndex = InItemDropZone == EItemDropZone::AboveItem ? InTreeItem->LayerIndex: InTreeItem->LayerIndex + 1;
986   Если (InTreeItem->LayerIndex > DragDropOp->DraggedItem.Pin()->LayerIndex)
988     Операция — --DestIndex
991   Вызывает OnLayerMoved.Execute(DragDropOp->DraggedItem.Pin(), DestIndex)
992   Возвращает FReply::Handled()
995 Возвращает FReply::Unhandled()
```

<a id="sym-127293"></a>

## SCompositePanelLayerTree::FCompositeActorTreeItem::HasValidCompositeActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1018 · function

```
bool SCompositePanelLayerTree::FCompositeActorTreeItem::HasValidCompositeActor() const
```

Возвращает результат CompositeActor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1018–1021

```
1020 Возвращает CompositeActor.IsValid()
```

<a id="sym-127294"></a>

## SCompositePanelLayerTree::FCompositeActorTreeItem::HasValidCompositeLayer

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1023 · function

```
bool SCompositePanelLayerTree::FCompositeActorTreeItem::HasValidCompositeLayer() const
```

Границы Ctags · строки 1023–1026

```
1025 Возвращает CompositeActor.IsValid() && CompositeActor->CompositeLayers.IsValidIndex(LayerIndex)
```

<a id="sym-127295"></a>

## SCompositePanelLayerTree::FCompositeActorTreeItem::GetCompositeLayer

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1028 · function

```
UCompositeLayerBase * SCompositePanelLayerTree::FCompositeActorTreeItem::GetCompositeLayer() const
```

Границы Ctags · строки 1028–1031

```
1030 Возвращает HasValidCompositeLayer() ? CompositeActor->CompositeLayers[LayerIndex] : nullptr
```

<a id="sym-127296"></a>

## SCompositePanelLayerTree::Construct

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1033 · function

```
void SCompositePanelLayerTree::Construct(const FArguments & InArgs)
```

AST · строки 1033–1233

```
1035 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
1036 Записывает в OnLayerStateChanged значение InArgs._OnLayerStateChanged
1038 Если (GEditor)
1040   Вызывает GEditor->RegisterForUndo(this)
1043 Если (GEngine)
1045   Вызывает GEngine->OnLevelActorAdded().AddSP(this, &SCompositePanelLayerTree::OnActorAddedToLevel)
1046   Вызывает GEngine->OnLevelActorListChanged().AddSP(this, &SCompositePanelLayerTree::OnLevelActorListChanged)
1047   Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &SCompositePanelLayerTree::OnActorRemovedFromLevel)
1050 Вызывает FEditorDelegates::MapChange.AddSP(this, &SCompositePanelLayerTree::OnMapChange)
1051 Вызывает FEditorDelegates::NewCurrentLevel.AddSP(this, &SCompositePanelLayerTree::OnNewCurrentLevel)
1052 Вызывает FWorldDelegates::LevelAddedToWorld.AddSP(this, &SCompositePanelLayerTree::OnLevelAdded)
1053 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddSP(this, &SCompositePanelLayerTree::OnLevelRemoved)
1054 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &SCompositePanelLayerTree::OnObjectReplaced)
1055 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SCompositePanelLayerTree::OnObjectPropertyChanged)
1057 Записывает в CommandList значение MakeShared<FUICommandList>()
1058 Вызывает BindCommands()
1060 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 8.0f, 4.0f) [ SAssignNew(Toolbar, SCompositePanelLayerTreeToolbar) .CanAddLayer(this, &SCompositePanelLayerTree::CanAddLayer) .CanPilotCamera(this, &SCompositePanelLayerTree::CanPilotCamera) .IsPilotingCamera(this, &SCompositePanelLayerTree::IsPilotingCamera) .OnPilotCameraToggled(this, &SCompositePanelLayerTree::OnPilotCameraToggled) .MeshVisualizationMode(this, &SCompositePanelLayerTree::GetMeshVisualizationMode) .OnMeshVisualizationModeChanged(this, &SCompositePanelLayerTree::SetMeshVisualizationMode) .OnFilterChanged(this, &SCompositePanelLayerTree::OnFilterChanged) .OnCompositeActorAdded(this, &SCompositePanelLayerTree::AddCompositeActor) .OnLayerAdded(this, &SCompositePanelLayerTree::OnLayerAdded) ] +SVerticalBox::Slot() [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]{ return CompositeActorTreeItems.IsEmpty() ? 0 : 1; }) +SWidgetSwitcher::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0, 12.0, 0.0, 8.0) [ SNew(STextBlock) .Text(LOCTEXT("AddCompositeActorLabel", "Add a Composite Actor")) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 10)) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0, 0.0, 12.0, 0.0) [ SNew(SButton) .OnClicked_Lambda([this](){ AddCompositeActor(); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(ACompositeActor::StaticClass())) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2, 0, 0, 0)) [ SNew(STextBlock) .Text(LOCTEXT("PlaceCompositeActorButtonLabel", "Place Composite Actor")) ] ] ] ] +SWidgetSwitcher::Slot() [ SAssignNew(TreeView, STreeView<FCompositeActorTreeItemPtr>) .TreeItemsSource(&FilteredCompositeActorTreeItems) .HeaderRow( SNew(SHeaderRow) +SHeaderRow::Column(CompositePanelLayerTree::LayerTreeColumn_Active) .DefaultLabel(FText::GetEmpty()) .FixedWidth(24.0f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .ToolTipText(LOCTEXT("HeaderActiveTooltip", "Toggle the active composite actor")) .IsChecked(this, &SCompositePanelLayerTree::GetGlobalActiveCheckState) .OnCheckStateChanged(this, &SCompositePanelLayerTree::OnGlobalActiveCheckStateChanged) ] +SHeaderRow::Column(CompositePanelLayerTree::LayerTreeColumn_Enabled) .DefaultLabel(FText::GetEmpty()) .FixedWidth(24.0f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("HeaderEnabledTooltip", "Toggle rendering of all layers")) .IsChecked(this, &SCompositePanelLayerTree::GetGlobalEnabledCheckState) .OnCheckStateChanged(this, &SCompositePanelLayerTree::OnGlobalEnabledCheckStateChanged) ] +SHeaderRow::Column(CompositePanelLayerTree::LayerTreeColumn_Solo) .DefaultLabel(FText::GetEmpty()) .FixedWidth(24.0f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("MediaAsset.AssetActions.Solo.Small")) .ToolTipText(LOCTEXT("HeaderSoloTooltip", "Soloed layer")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHeaderRow::Column(CompositePanelLayerTree::LayerTreeColumn_Name) .DefaultLabel(LOCTEXT("LayerTreeColumnLabel", "Layer")) .FillWidth(0.55) +SHeaderRow::Column(CompositePanelLayerTree::LayerTreeColumn_Type) .DefaultLabel(LOCTEXT("TypeTreeColumnLabel", "Type")) .FillWidth(0.3) +SHeaderRow::Column(CompositePanelLayerTree::LayerTreeColumn_Operation) .DefaultLabel(LOCTEXT("OperationTreeColumnLabel", "Operation")) .FillWidth(0.15) ) .OnGenerateRow_Lambda([this](FCompositeActorTreeItemPtr InTreeItem, const TSharedRef<STableViewBase>& InOwnerTable) { return SNew(SCompositePanelLayerTreeItemRow, InOwnerTable, InTreeItem) .OnCompositeActorActivated(this, &SCompositePanelLayerTree::OnCompositeActorActivated) .OnLayerSoloToggled(this, &SCompositePanelLayerTree::OnLayerSoloToggled) .OnLayerMoved(this, &SCompositePanelLayerTree::OnLayerMoved); }) .OnGetChildren_Lambda([](FCompositeActorTreeItemPtr InTreeItem, TArray<FCompositeActorTreeItemPtr>& OutChildren) { if (InTreeItem.IsValid()) { for (FCompositeActorTreeItemPtr& Child : InTreeItem->Children) { if (Child.IsValid() && !Child->bFilteredOut) { OutChildren.Add(Child); } } } }) .OnSelectionChanged(this, &SCompositePanelLayerTree::OnLayerSelectionChanged) .OnContextMenuOpening(this, &SCompositePanelLayerTree::CreateTreeContextMenu) ] ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FooterContainer, SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(14, 9)) [ SNew( STextBlock ) .Text(this, &SCompositePanelLayerTree::GetFilterStatusText) .ColorAndOpacity(this, &SCompositePanelLayerTree::GetFilterStatusTextColor) ] ] ]
1232 Вызывает FillCompositeActorTree()
```

<a id="sym-127297"></a>

## SCompositePanelLayerTree::Construct::__anonc10334270c02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1083 · function

```
SCompositePanelLayerTree::Construct::__anonc10334270c02
```

Лямбда AST · строки 1083–1083

```
1083 Захват лямбды — [this]
1083 Возвращает CompositeActorTreeItems.IsEmpty() ? 0 : 1
```

<a id="sym-127298"></a>

## SCompositePanelLayerTree::Construct::__anonc10334270d02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1105 · function

```
SCompositePanelLayerTree::Construct::__anonc10334270d02()
```

Лямбда AST · строки 1105–1105

```
1105 Захват лямбды — [this]
1105 Вызывает AddCompositeActor()
1105 Возвращает FReply::Handled()
```

<a id="sym-127299"></a>

## SCompositePanelLayerTree::Construct::__anonc10334270e02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1192 · function

```
SCompositePanelLayerTree::Construct::__anonc10334270e02(FCompositeActorTreeItemPtr InTreeItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 1192–1197

```
1191 Захват лямбды — [this]
1193 Возвращает SNew(SCompositePanelLayerTreeItemRow, InOwnerTable, InTreeItem) .OnCompositeActorActivated(this, &SCompositePanelLayerTree::OnCompositeActorActivated) .OnLayerSoloToggled(this, &SCompositePanelLayerTree::OnLayerSoloToggled) .OnLayerMoved(this, &SCompositePanelLayerTree::OnLayerMoved)
```

<a id="sym-127300"></a>

## SCompositePanelLayerTree::Construct::__anonc10334270f02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1199 · function

```
SCompositePanelLayerTree::Construct::__anonc10334270f02(FCompositeActorTreeItemPtr InTreeItem, TArray<FCompositeActorTreeItemPtr>& OutChildren)
```

Лямбда AST · строки 1199–1210

```
1198 Захват лямбды — []
1200 Если (InTreeItem.IsValid())
1202   Перебор — for (FCompositeActorTreeItemPtr& Child : InTreeItem->Children)
1204     Если (Child.IsValid() && !Child->bFilteredOut)
1206       Вызывает OutChildren.Add(Child)
```

<a id="sym-127301"></a>

## SCompositePanelLayerTree::~SCompositePanelLayerTree

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1235 · function

```
SCompositePanelLayerTree::~SCompositePanelLayerTree()
```

AST · строки 1235–1264

```
1238 Если (UMaterialParameterCollection* MPC = CachedVisualizationMPC.Get())
1240   Если (UWorld* LastWorld = CachedVisualizationWorld.Get())
1242     Вызывает UKismetMaterialLibrary::SetScalarParameterValue(LastWorld, MPC, CompositePanelLayerTree::MeshVisualizationParameterName, 0.0f)
1246 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
1247 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
1248 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
1249 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
1250 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
1251 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
1253 Если (GEngine)
1255   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
1256   Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
1257   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
1260 Если (GEditor)
1262   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-127302"></a>

## SCompositePanelLayerTree::Tick

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1266 · function

```
void SCompositePanelLayerTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1266–1283

```
1268 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
1271 Записывает в bCachedIsPilotingCamera значение false
1273 Объявляет — AActor* CompositeCameraActor = GetActiveCompositeActorCamera();
1274 Если (IsValid(CompositeCameraActor))
1276   Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
1278     Записывает в bCachedIsPilotingCamera значение CompositeCameraActor == LevelEditorSubsystem->GetPilotLevelActor()
1282 Вызывает UpdateMeshVisualizationMPC()
```

<a id="sym-127303"></a>

## SCompositePanelLayerTree::GetMeshVisualizationMode

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1285 · function

```
ECompositeMeshVisualizationMode SCompositePanelLayerTree::GetMeshVisualizationMode() const
```

AST · строки 1285–1288

```
1287 Возвращает GetDefault<UCompositeEditorPanelSettings>()->MeshVisualizationMode
```

<a id="sym-127304"></a>

## SCompositePanelLayerTree::SetMeshVisualizationMode

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1290 · function

```
void SCompositePanelLayerTree::SetMeshVisualizationMode(ECompositeMeshVisualizationMode InMode)
```

AST · строки 1290–1302

```
1292 Объявляет — UCompositeEditorPanelSettings* Settings = GetMutableDefault<UCompositeEditorPanelSettings>();
1293 Если (Settings->MeshVisualizationMode == InMode)
1295   Завершает вызов без значения
1298 Записывает в Settings->MeshVisualizationMode значение InMode
1299 Вызывает Settings->SaveConfig()
1301 Вызывает UpdateMeshVisualizationMPC()
```

<a id="sym-127305"></a>

## SCompositePanelLayerTree::ResolveMeshVisualizationValue

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1304 · function

```
float SCompositePanelLayerTree::ResolveMeshVisualizationValue(ECompositeMeshVisualizationMode InMode,bool bIsPilotingCompositeCamera)
```

AST · строки 1304–1316

```
1306 Выбор ветви — switch (InMode)
1308   Ветка ECompositeMeshVisualizationMode::Enabled
1309     Возвращает 1.0f
1310   Ветка ECompositeMeshVisualizationMode::EnabledWhenNotPiloting
1311     Возвращает bIsPilotingCompositeCamera ? 0.0f : 1.0f
1312   Ветка ECompositeMeshVisualizationMode::Disabled
1313   Ветка default
1314     Возвращает 0.0f
```

<a id="sym-127306"></a>

## SCompositePanelLayerTree::UpdateMeshVisualizationMPC

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1318 · function

```
void SCompositePanelLayerTree::UpdateMeshVisualizationMPC()
```

AST · строки 1318–1360

```
1320 Если (!GEditor)
1322   Завершает вызов без значения
1325 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
1326 Если (!World)
1328   Завершает вызов без значения
1332 Если (CachedVisualizationWorld.Get() != World)
1334   Вызывает LastWrittenMeshVisualization.Reset()
1335   Записывает в CachedVisualizationWorld значение World
1338 Объявляет — const ECompositeMeshVisualizationMode Mode = GetMeshVisualizationMode();
1339 Объявляет — const float NewValue = ResolveMeshVisualizationValue(Mode, bCachedIsPilotingCamera);
1341 Если (LastWrittenMeshVisualization.IsSet() && LastWrittenMeshVisualization.GetValue() == NewValue)
1343   Завершает вызов без значения
1346 Если (!CachedVisualizationMPC.IsValid())
1348   Записывает в CachedVisualizationMPC значение Cast<UMaterialParameterCollection>(CompositePanelLayerTree::MPCCompositePath.TryLoad())
1351 Объявляет — UMaterialParameterCollection* MPC = CachedVisualizationMPC.Get();
1352 Если (!MPC)
1354   Завершает вызов без значения
1357 Вызывает UKismetMaterialLibrary::SetScalarParameterValue(World, MPC, CompositePanelLayerTree::MeshVisualizationParameterName, NewValue)
1359 Записывает в LastWrittenMeshVisualization значение NewValue
```

<a id="sym-127307"></a>

## SCompositePanelLayerTree::OnKeyDown

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1362 · function

```
FReply SCompositePanelLayerTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1362–1370

```
1364 Если (this->CommandList->ProcessCommandBindings(InKeyEvent))
1366   Возвращает FReply::Handled()
1369 Возвращает FReply::Unhandled()
```

<a id="sym-127308"></a>

## SCompositePanelLayerTree::PostUndo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1372 · function

```
void SCompositePanelLayerTree::PostUndo(bool bSuccess)
```

AST · строки 1372–1378

```
1374 Объявляет — constexpr bool bPreserveSelection = true;
1375 Вызывает FillCompositeActorTree(bPreserveSelection)
1377 Вызывает VerifyActiveCompositeActorPiloting()
```

<a id="sym-127309"></a>

## SCompositePanelLayerTree::PostRedo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1380 · function

```
void SCompositePanelLayerTree::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 1380–1383

```
1382 Вызывает PostUndo(bSuccess)
```

<a id="sym-127310"></a>

## SCompositePanelLayerTree::SelectCompositeActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1385 · function

```
void SCompositePanelLayerTree::SelectCompositeActors(const TArray<TWeakObjectPtr<ACompositeActor>> & InCompositeActors)
```

AST · строки 1385–1406

```
1387 Если (!TreeView.IsValid())
1389   Завершает вызов без значения
1392 Вызывает TreeView->ClearSelection()
1394 Перебор — for (const TWeakObjectPtr<ACompositeActor>& Actor : InCompositeActors)
1396   Объявляет — FCompositeActorTreeItemPtr* TreeItem = CompositeActorTreeItems.FindByPredicate([&Actor](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->CompositeActor == Actor.Get(); });
1401   Если (TreeItem)
1403     Вызывает TreeView->SetItemSelection(*TreeItem, true)
```

<a id="sym-127311"></a>

## SCompositePanelLayerTree::SelectCompositeActors::__anonc10334271002

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1397 · function

```
SCompositePanelLayerTree::SelectCompositeActors::__anonc10334271002(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 1397–1399

```
1396 Захват лямбды — [&Actor]
1398 Возвращает InTreeItem.IsValid() && InTreeItem->CompositeActor == Actor.Get()
```

<a id="sym-127312"></a>

## SCompositePanelLayerTree::SelectObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1408 · function

```
void SCompositePanelLayerTree::SelectObjects(const TArray<UObject * > & InObjects)
```

AST · строки 1408–1469

```
1410 Если (!TreeView.IsValid())
1412   Завершает вызов без значения
1415 Вызывает TreeView->ClearSelection()
1417 Объявляет — bool bSelectionChanged = false;
1420 Объявляет — TGuardValue<bool> SilenceSelectionChangesGuard(bSilenceSelectionChanges, true);
1421 Перебор — for (const UObject* Object : InObjects)
1423   Если (const ACompositeActor* CompositeActor = Cast<ACompositeActor>(Object))
1425     Объявляет — FCompositeActorTreeItemPtr* TreeItem = CompositeActorTreeItems.FindByPredicate([&CompositeActor](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->CompositeActor == CompositeActor; });
1430     Если (TreeItem)
1432       Вызывает TreeView->SetItemSelection(*TreeItem, true)
1433       Записывает в bSelectionChanged значение true
1436   Иначе
1436     Если (const UCompositeLayerBase* CompositeLayer = Cast<UCompositeLayerBase>(Object))
1438       Объявляет — FCompositeActorTreeItemPtr* TreeItem = nullptr;
1439       Перебор — for (const FCompositeActorTreeItemPtr& ActorTreeItem : CompositeActorTreeItems)
1441         Если (!ActorTreeItem.IsValid())
1443           Переходит к следующей итерации — continue;
1446         Записывает в TreeItem значение ActorTreeItem->Children.FindByPredicate([&CompositeLayer](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->HasValidCompositeLayer() && InTreeItem->GetCompositeLayer() == CompositeLayer; })
1451         Если (TreeItem)
1453           Выходит из ближайшего цикла или switch — break;
1457       Если (TreeItem)
1459         Вызывает TreeView->SetItemSelection(*TreeItem, true)
1460         Записывает в bSelectionChanged значение true
1465 Если (bSelectionChanged)
1467   Вызывает InvokeLayerSelectionChanged()
```

<a id="sym-127313"></a>

## SCompositePanelLayerTree::SelectObjects::__anonc10334271102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1426 · function

```
SCompositePanelLayerTree::SelectObjects::__anonc10334271102(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 1426–1428

```
1425 Захват лямбды — [&CompositeActor]
1427 Возвращает InTreeItem.IsValid() && InTreeItem->CompositeActor == CompositeActor
```

<a id="sym-127314"></a>

## SCompositePanelLayerTree::SelectObjects::__anonc10334271202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1447 · function

```
SCompositePanelLayerTree::SelectObjects::__anonc10334271202(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 1447–1449

```
1446 Захват лямбды — [&CompositeLayer]
1448 Возвращает InTreeItem.IsValid() && InTreeItem->HasValidCompositeLayer() && InTreeItem->GetCompositeLayer() == CompositeLayer
```

<a id="sym-127315"></a>

## SCompositePanelLayerTree::GetSelectedObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1471 · function

```
TArray<UObject * > SCompositePanelLayerTree::GetSelectedObjects()
```

AST · строки 1471–1497

```
1473 Объявляет — TArray<UObject*> SelectedObjects;
1475 Если (TreeView.IsValid())
1477   Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedTreeItems = TreeView->GetSelectedItems();
1478   Перебор — for (const FCompositeActorTreeItemPtr& TreeItem : SelectedTreeItems)
1480     Если (!TreeItem.IsValid())
1482       Переходит к следующей итерации — continue;
1485     Если (TreeItem->HasValidCompositeLayer())
1487       Вызывает SelectedObjects.Add(TreeItem->GetCompositeLayer())
1489     Иначе
1489       Если (TreeItem->CompositeActor.IsValid())
1491         Вызывает SelectedObjects.Add(TreeItem->CompositeActor.Get())
1496 Возвращает SelectedObjects
```

<a id="sym-127316"></a>

## SCompositePanelLayerTree::GetMinimumHeight

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1499 · function

```
float SCompositePanelLayerTree::GetMinimumHeight() const
```

AST · строки 1499–1517

```
1502 Объявляет — int32 NumRows = 0;
1503 Перебор — for (const FCompositeActorTreeItemPtr& TreeItem : FilteredCompositeActorTreeItems)
1505   Обновляет NumRows операцией += с TreeItem->Children.Num() + 1
1508 Объявляет — constexpr float HeaderHeight = 24.0f;
1509 Объявляет — constexpr float RowHeight = 18.0f;
1511 Объявляет — const float ToolbarHeight = Toolbar->GetCachedGeometry().GetAbsoluteSize().Y + 12.0f;
1512 Объявляет — const float FooterHeight = FooterContainer->GetCachedGeometry().GetAbsoluteSize().Y;
1513 Объявляет — const float TreeHeight = NumRows > 0 ? RowHeight * NumRows : 48.0f;
1516 Возвращает ToolbarHeight + HeaderHeight + TreeHeight + FooterHeight + 2.0f
```

<a id="sym-127317"></a>

## SCompositePanelLayerTree::BindCommands

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1519 · function

```
void SCompositePanelLayerTree::BindCommands()
```

AST · строки 1519–1548

```
1521 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SCompositePanelLayerTree::CopySelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePanelLayerTree::CanCopySelectedItems))
1525 Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SCompositePanelLayerTree::CutSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePanelLayerTree::CanCutSelectedItems))
1529 Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SCompositePanelLayerTree::PasteSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePanelLayerTree::CanPasteSelectedItems))
1533 Вызывает CommandList->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SCompositePanelLayerTree::DuplicateSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePanelLayerTree::CanDuplicateSelectedItems))
1537 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SCompositePanelLayerTree::DeleteSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePanelLayerTree::CanDeleteSelectedItems))
1541 Вызывает CommandList->MapAction(FGenericCommands::Get().Rename, FUIAction(FExecuteAction::CreateSP(this, &SCompositePanelLayerTree::RenameSelectedItem), FCanExecuteAction::CreateSP(this, &SCompositePanelLayerTree::CanRenameSelectedItem)))
1545 Вызывает CommandList->MapAction(FCompositeEditorCommands::Get().Enable, FExecuteAction::CreateSP(this, &SCompositePanelLayerTree::EnableSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePanelLayerTree::CanEnableSelectedItems))
```

<a id="sym-127318"></a>

## SCompositePanelLayerTree::FillCompositeActorTree

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1550 · function

```
void SCompositePanelLayerTree::FillCompositeActorTree(bool bPreserveSelection)
```

AST · строки 1550–1653

```
1552 Объявляет — TArray<TPair<ACompositeActor*, int32>> ItemsToReselect;
1553 Если (bPreserveSelection)
1555   Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
1556   Перебор — for (const FCompositeActorTreeItemPtr& Item : SelectedItems)
1558     Если (Item->CompositeActor.IsValid())
1560       Вызывает ItemsToReselect.Add(TPair<ACompositeActor*, int32>(Item->CompositeActor.Get(), Item->LayerIndex))
1565 Вызывает CompositeActorTreeItems.Empty()
1566 Вызывает FilteredCompositeActorTreeItems.Empty()
1568 Если (!GEditor)
1570   Завершает вызов без значения
1573 Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
1575   Цикл — for (TActorIterator<ACompositeActor> It(World); It; ++It)
1577     Объявляет — ACompositeActor* CompositeActor = *It;
1578     Если (!IsValid(CompositeActor))
1580       Переходит к следующей итерации — continue;
1583     Объявляет — FCompositeActorTreeItemPtr NewActorTreeItem = MakeShared<FCompositeActorTreeItem>();
1584     Записывает в NewActorTreeItem->CompositeActor значение CompositeActor
1585     Записывает в NewActorTreeItem->bFilteredOut значение Toolbar.IsValid() ? !Toolbar->ItemPassesFilters(NewActorTreeItem) : false
1587     Вызывает FillCompositeActorTreeItem(NewActorTreeItem)
1589     Объявляет — const bool bAnyChildPassesFilter = NewActorTreeItem->Children.ContainsByPredicate([](const FCompositeActorTreeItemPtr& InChildItem) { return !InChildItem->bFilteredOut; });
1594     Вызывает CompositeActorTreeItems.Add(NewActorTreeItem)
1595     Если (!NewActorTreeItem->bFilteredOut || bAnyChildPassesFilter)
1597       Вызывает FilteredCompositeActorTreeItems.Add(NewActorTreeItem)
1602 Вызывает RefreshAndExpandTreeView()
1604 Если (TreeView.IsValid())
1608   Объявляет — bool bSelectionChanged = false;
1610   Объявляет — TGuardValue<bool> SilenceSelectionChangesGuard(bSilenceSelectionChanges, true);
1612   Перебор — for (const TPair<ACompositeActor*, int32>& Pair : ItemsToReselect)
1614     Объявляет — ACompositeActor* CompositeActorToReselect = Pair.Key;
1615     Объявляет — int32 LayerToReselect = Pair.Value;
1617     Объявляет — const int32 CompositeActorItemIndex = FilteredCompositeActorTreeItems.IndexOfByPredicate([CompositeActorToReselect](const FCompositeActorTreeItemPtr& InItem) { return InItem->CompositeActor == CompositeActorToReselect; });
1622     Если (CompositeActorItemIndex == INDEX_NONE)
1626       Записывает в bSelectionChanged значение true
1627       Переходит к следующей итерации — continue;
1630     Объявляет — FCompositeActorTreeItemPtr CompositeActorItem = FilteredCompositeActorTreeItems[CompositeActorItemIndex];
1631     Если (LayerToReselect == CompositeActorItem->LayerIndex)
1633       Вызывает TreeView->SetItemSelection(CompositeActorItem, true)
1635     Иначе
1635       Если (CompositeActorItem->Children.IsValidIndex(LayerToReselect) && !CompositeActorItem->Children[LayerToReselect]->bFilteredOut)
1637         Вызывает TreeView->SetItemSelection(CompositeActorItem->Children[LayerToReselect], true)
1639       Иначе
1643         Записывает в bSelectionChanged значение true
1648   Если (bSelectionChanged)
1650     Вызывает OnLayerSelectionChanged(nullptr, ESelectInfo::Direct)
```

<a id="sym-127319"></a>

## SCompositePanelLayerTree::FillCompositeActorTree::__anonc10334271302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1590 · function

```
SCompositePanelLayerTree::FillCompositeActorTree::__anonc10334271302(const FCompositeActorTreeItemPtr& InChildItem)
```

Лямбда AST · строки 1590–1592

```
1589 Захват лямбды — []
1591 Возвращает !InChildItem->bFilteredOut
```

<a id="sym-127320"></a>

## SCompositePanelLayerTree::FillCompositeActorTree::__anonc10334271402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1618 · function

```
SCompositePanelLayerTree::FillCompositeActorTree::__anonc10334271402(const FCompositeActorTreeItemPtr& InItem)
```

Лямбда AST · строки 1618–1620

```
1617 Захват лямбды — [CompositeActorToReselect]
1619 Возвращает InItem->CompositeActor == CompositeActorToReselect
```

<a id="sym-127321"></a>

## SCompositePanelLayerTree::FillCompositeActorTreeItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1655 · function

```
void SCompositePanelLayerTree::FillCompositeActorTreeItem(FCompositeActorTreeItemPtr & InOutTreeItem)
```

AST · строки 1655–1676

```
1657 Если (!InOutTreeItem.IsValid())
1659   Завершает вызов без значения
1662 Вызывает InOutTreeItem->Children.Empty()
1664 Если (TStrongObjectPtr<ACompositeActor> CompositeActor = InOutTreeItem->CompositeActor.Pin())
1666   Цикл — for (int32 Index = 0; Index < CompositeActor->CompositeLayers.Num(); ++Index)
1668     Объявляет — FCompositeActorTreeItemPtr NewLayerTreeItem = MakeShared<FCompositeActorTreeItem>();
1669     Записывает в NewLayerTreeItem->CompositeActor значение CompositeActor.Get()
1670     Записывает в NewLayerTreeItem->LayerIndex значение Index
1671     Записывает в NewLayerTreeItem->bFilteredOut значение Toolbar.IsValid() ? !Toolbar->ItemPassesFilters(NewLayerTreeItem) : false
1673     Вызывает InOutTreeItem->Children.Add(NewLayerTreeItem)
```

<a id="sym-127322"></a>

## SCompositePanelLayerTree::RefreshCompositeActorLayers

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1678 · function

```
void SCompositePanelLayerTree::RefreshCompositeActorLayers(ACompositeActor * InCompositeActor,bool bRefreshTree,bool bPreserveSelection)
```

AST · строки 1678–1720

```
1680 Объявляет — TArray<int32> LayersToSelect;
1681 Если (bPreserveSelection)
1683   Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
1684   Перебор — for (const FCompositeActorTreeItemPtr& SelectedItem : SelectedItems)
1686     Если (SelectedItem->CompositeActor.Get() == InCompositeActor)
1688       Вызывает LayersToSelect.Add(SelectedItem->LayerIndex)
1693 Объявляет — int32 TreeItemIndex = CompositeActorTreeItems.IndexOfByPredicate([InCompositeActor](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->CompositeActor == InCompositeActor; });
1698 Если (TreeItemIndex != INDEX_NONE)
1700   Вызывает FillCompositeActorTreeItem(CompositeActorTreeItems[TreeItemIndex])
1702   Если (bRefreshTree)
1704     Вызывает RefreshAndExpandTreeView()
1707   Если (!LayersToSelect.IsEmpty())
1709     Перебор — for (int32 LayerIndex : LayersToSelect)
1711       Объявляет — const bool bIsValidIndex = CompositeActorTreeItems[TreeItemIndex]->Children.IsValidIndex(LayerIndex);
1712       Объявляет — FCompositeActorTreeItemPtr LayerToSelect = bIsValidIndex ? CompositeActorTreeItems[TreeItemIndex]->Children[LayerIndex] : nullptr;
1713       Если (LayerToSelect.IsValid() && TreeView.IsValid())
1715         Вызывает TreeView->SetItemSelection(LayerToSelect, true)
```

<a id="sym-127323"></a>

## SCompositePanelLayerTree::RefreshCompositeActorLayers::__anonc10334271502

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1694 · function

```
SCompositePanelLayerTree::RefreshCompositeActorLayers::__anonc10334271502(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 1694–1696

```
1693 Захват лямбды — [InCompositeActor]
1695 Возвращает InTreeItem.IsValid() && InTreeItem->CompositeActor == InCompositeActor
```

<a id="sym-127324"></a>

## SCompositePanelLayerTree::SelectCompositeActorLayers

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1722 · function

```
void SCompositePanelLayerTree::SelectCompositeActorLayers(ACompositeActor * InCompositeActor,const TArray<int32> & InLayersToSelect)
```

AST · строки 1722–1745

```
1724 Если (!TreeView.IsValid())
1726   Завершает вызов без значения
1729 Объявляет — int32 TreeItemIndex = CompositeActorTreeItems.IndexOfByPredicate([InCompositeActor](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->CompositeActor == InCompositeActor; });
1734 Если (TreeItemIndex != INDEX_NONE)
1736   Объявляет — FCompositeActorTreeItemPtr& CompositeActorTreeItem = CompositeActorTreeItems[TreeItemIndex];
1737   Перебор — for (const int32 LayerIndex : InLayersToSelect)
1739     Если (CompositeActorTreeItem->Children.IsValidIndex(LayerIndex))
1741       Вызывает TreeView->SetItemSelection(CompositeActorTreeItem->Children[LayerIndex], true)
```

<a id="sym-127325"></a>

## SCompositePanelLayerTree::SelectCompositeActorLayers::__anonc10334271602

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1730 · function

```
SCompositePanelLayerTree::SelectCompositeActorLayers::__anonc10334271602(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 1730–1732

```
1729 Захват лямбды — [InCompositeActor]
1731 Возвращает InTreeItem.IsValid() && InTreeItem->CompositeActor == InCompositeActor
```

<a id="sym-127326"></a>

## SCompositePanelLayerTree::RefreshAndExpandTreeView

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1747 · function

```
void SCompositePanelLayerTree::RefreshAndExpandTreeView()
```

AST · строки 1747–1758

```
1749 Если (TreeView.IsValid())
1751   Вызывает TreeView->RebuildList()
1753   Цикл — for (int32 Index = 0; Index < FilteredCompositeActorTreeItems.Num(); ++Index)
1755     Вызывает TreeView->SetItemExpansion(FilteredCompositeActorTreeItems[Index], true)
```

<a id="sym-127327"></a>

## SCompositePanelLayerTree::CanAddLayer

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1760 · function

```
bool SCompositePanelLayerTree::CanAddLayer() const
```

AST · строки 1760–1768

```
1762 Если (CompositeActorTreeItems.Num() == 1)
1764   Возвращает CompositeActorTreeItems[0]->CompositeActor.IsValid()
1767 Возвращает TreeView.IsValid() && !TreeView->GetSelectedItems().IsEmpty()
```

<a id="sym-127328"></a>

## SCompositePanelLayerTree::CanPilotCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1770 · function

```
bool SCompositePanelLayerTree::CanPilotCamera() const
```

AST · строки 1770–1795

```
1773 Если (bCachedIsPilotingCamera)
1775   Возвращает true
1778 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
1779 Если (!SelectedItems.IsEmpty())
1782   Объявляет — const bool bSelectionContainsActiveCompositeActor = SelectedItems.ContainsByPredicate([](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->HasValidCompositeActor() && InTreeItem->CompositeActor->GetIsActive(); });
1787   Если (!bSelectionContainsActiveCompositeActor)
1789     Возвращает false
1793 Объявляет — AActor* CompositeCameraActor = GetActiveCompositeActorCamera();
1794 Возвращает IsValid(CompositeCameraActor)
```

<a id="sym-127329"></a>

## SCompositePanelLayerTree::CanPilotCamera::__anonc10334271702

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1783 · function

```
SCompositePanelLayerTree::CanPilotCamera::__anonc10334271702(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 1783–1785

```
1782 Захват лямбды — []
1784 Возвращает InTreeItem.IsValid() && InTreeItem->HasValidCompositeActor() && InTreeItem->CompositeActor->GetIsActive()
```

<a id="sym-127330"></a>

## SCompositePanelLayerTree::IsPilotingCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1797 · function

```
bool SCompositePanelLayerTree::IsPilotingCamera() const
```

AST · строки 1797–1800

```
1799 Возвращает bCachedIsPilotingCamera
```

<a id="sym-127331"></a>

## SCompositePanelLayerTree::OnPilotCameraToggled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1802 · function

```
void SCompositePanelLayerTree::OnPilotCameraToggled(bool bPilotCamera)
```

AST · строки 1802–1834

```
1804 Если (bPilotCamera)
1806   Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
1807   Если (!SelectedItems.IsEmpty())
1810     Объявляет — const bool bSelectionContainsActiveCompositeActor = SelectedItems.ContainsByPredicate([](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->HasValidCompositeActor() && InTreeItem->CompositeActor->GetIsActive(); });
1815     Если (!bSelectionContainsActiveCompositeActor)
1817       Завершает вызов без значения
1821   Объявляет — AActor* CompositeCameraActor = GetActiveCompositeActorCamera();
1823   Если (!IsValid(CompositeCameraActor))
1825     Завершает вызов без значения
1828   Вызывает PilotCamera(CompositeCameraActor)
1830 Иначе
1832   Вызывает StopPilotingCamera()
```

<a id="sym-127332"></a>

## SCompositePanelLayerTree::OnPilotCameraToggled::__anonc10334271802

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1811 · function

```
SCompositePanelLayerTree::OnPilotCameraToggled::__anonc10334271802(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 1811–1813

```
1810 Захват лямбды — []
1812 Возвращает InTreeItem.IsValid() && InTreeItem->HasValidCompositeActor() && InTreeItem->CompositeActor->GetIsActive()
```

<a id="sym-127333"></a>

## SCompositePanelLayerTree::GetActiveCompositeActorCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1836 · function

```
AActor * SCompositePanelLayerTree::GetActiveCompositeActorCamera() const
```

AST · строки 1836–1855

```
1838 Объявляет — TStrongObjectPtr<ACompositeActor> ActiveCompositeActor = nullptr;
1839 Объявляет — const FCompositeActorTreeItemPtr* ActiveTreeItem = CompositeActorTreeItems.FindByPredicate([](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->HasValidCompositeActor() && InTreeItem->CompositeActor->GetIsActive(); });
1844 Если (ActiveTreeItem)
1846   Записывает в ActiveCompositeActor значение (*ActiveTreeItem)->CompositeActor.Pin()
1849 Если (ActiveCompositeActor.IsValid())
1851   Возвращает ActiveCompositeActor->GetCameraActor().Get()
1854 Возвращает nullptr
```

<a id="sym-127334"></a>

## SCompositePanelLayerTree::GetActiveCompositeActorCamera::__anonc10334271902

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1840 · function

```
SCompositePanelLayerTree::GetActiveCompositeActorCamera::__anonc10334271902(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 1840–1842

```
1839 Захват лямбды — []
1841 Возвращает InTreeItem.IsValid() && InTreeItem->HasValidCompositeActor() && InTreeItem->CompositeActor->GetIsActive()
```

<a id="sym-127335"></a>

## SCompositePanelLayerTree::PilotCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1857 · function

```
void SCompositePanelLayerTree::PilotCamera(AActor * InCameraActorToPilot)
```

AST · строки 1857–1880

```
1859 Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
1861   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1862   Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = nullptr;
1863   Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
1864   Если (LevelEditor.IsValid())
1866     Записывает в ActiveLevelViewport значение LevelEditor->GetActiveViewportInterface()
1870   Если (ActiveLevelViewport.IsValid())
1872     Объявляет — FLevelEditorViewportClient& Client = ActiveLevelViewport->GetLevelViewportClient();
1873     Записывает в CachedPerspectiveCameraTransform значение Client.GetViewTransform()
1874     Записывает в CachedViewFOV значение Client.ViewFOV
1877   Вызывает LevelEditorSubsystem->PilotLevelActor(InCameraActorToPilot)
1878   Вызывает LevelEditorSubsystem->SetExactCameraView(true)
```

<a id="sym-127336"></a>

## SCompositePanelLayerTree::StopPilotingCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1882 · function

```
void SCompositePanelLayerTree::StopPilotingCamera()
```

AST · строки 1882–1918

```
1884 Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
1887   Если (!LevelEditorSubsystem->GetPilotLevelActor())
1889     Завершает вызов без значения
1892   Вызывает LevelEditorSubsystem->EjectPilotLevelActor()
1894   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1895   Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = nullptr;
1896   Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
1897   Если (LevelEditor.IsValid())
1899     Записывает в ActiveLevelViewport значение LevelEditor->GetActiveViewportInterface()
1902   Если (ActiveLevelViewport.IsValid())
1905     Объявляет — FLevelEditorViewportClient& Client = ActiveLevelViewport->GetLevelViewportClient();
1906     Если (CachedPerspectiveCameraTransform.IsSet())
1908       Вызывает Client.SetViewLocation(CachedPerspectiveCameraTransform.GetValue().GetLocation())
1909       Вызывает Client.SetViewRotation(CachedPerspectiveCameraTransform.GetValue().GetRotation())
1912     Если (CachedViewFOV.IsSet())
1914       Записывает в Client.ViewFOV значение CachedViewFOV.GetValue()
```

<a id="sym-127337"></a>

## SCompositePanelLayerTree::VerifyActiveCompositeActorPiloting

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1920 · function

```
void SCompositePanelLayerTree::VerifyActiveCompositeActorPiloting()
```

AST · строки 1920–1940

```
1922 Если (bCachedIsPilotingCamera)
1925   Объявляет — bool bIsStillPilotingCamera = false;
1926   Объявляет — AActor* CompositeCameraActor = GetActiveCompositeActorCamera();
1927   Если (IsValid(CompositeCameraActor))
1929     Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
1931       Записывает в bIsStillPilotingCamera значение CompositeCameraActor == LevelEditorSubsystem->GetPilotLevelActor()
1935   Если (!bIsStillPilotingCamera)
1937     Вызывает StopPilotingCamera()
```

<a id="sym-127338"></a>

## SCompositePanelLayerTree::GetGlobalActiveCheckState

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1942 · function

```
ECheckBoxState SCompositePanelLayerTree::GetGlobalActiveCheckState() const
```

AST · строки 1942–1960

```
1944 Объявляет — bool bAnyEnabled = false;
1946 Перебор — for (const FCompositeActorTreeItemPtr& TreeItem : FilteredCompositeActorTreeItems)
1948   Если (!TreeItem.IsValid() || !TreeItem->HasValidCompositeActor() || TreeItem->HasValidCompositeLayer())
1950     Переходит к следующей итерации — continue;
1953   Если (TreeItem->CompositeActor->GetIsActive())
1955     Записывает в bAnyEnabled значение true
1959 Возвращает bAnyEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-127339"></a>

## SCompositePanelLayerTree::OnGlobalActiveCheckStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 1962 · function

```
void SCompositePanelLayerTree::OnGlobalActiveCheckStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 1962–2024

```
1964 Если (CheckBoxState == ECheckBoxState::Checked)
1966   Объявляет — bool bActivated = false;
1967   Перебор — for (const FCompositeActorTreeItemPtr& TreeItem : FilteredCompositeActorTreeItems)
1969     Если (!TreeItem.IsValid() || !TreeItem->HasValidCompositeActor() || TreeItem->HasValidCompositeLayer())
1971       Переходит к следующей итерации — continue;
1974     Объявляет — TStrongObjectPtr<ACompositeActor> CompositeActor = TreeItem->CompositeActor.Pin();
1975     Если (CompositeActor.Get() == LastActiveActor.Get())
1977       Если (CompositeActor->IsInVPRole())
1979         Вызывает CompositeActor->SetIsActive(true)
1980         Вызывает OnCompositeActorActivated(CompositeActor)
1981         Записывает в bActivated значение true
1987   Если (!bActivated)
1989     Перебор — for (const FCompositeActorTreeItemPtr& TreeItem : FilteredCompositeActorTreeItems)
1991       Если (!TreeItem.IsValid() || !TreeItem->HasValidCompositeActor() || TreeItem->HasValidCompositeLayer())
1993         Переходит к следующей итерации — continue;
1996       Объявляет — TStrongObjectPtr<ACompositeActor> CompositeActor = TreeItem->CompositeActor.Pin();
1997       Если (CompositeActor->IsInVPRole())
1999         Вызывает CompositeActor->SetIsActive(true)
2000         Вызывает OnCompositeActorActivated(CompositeActor)
2001         Выходит из ближайшего цикла или switch — break;
2006 Иначе
2008   Перебор — for (const FCompositeActorTreeItemPtr& TreeItem : FilteredCompositeActorTreeItems)
2010     Если (!TreeItem.IsValid() || !TreeItem->HasValidCompositeActor() || TreeItem->HasValidCompositeLayer())
2012       Переходит к следующей итерации — continue;
2015     Если (TreeItem->CompositeActor->GetIsActive())
2017       Записывает в LastActiveActor значение TreeItem->CompositeActor
2020     Вызывает TreeItem->CompositeActor->SetIsActive(false)
2021     Вызывает OnCompositeActorActivated(nullptr)
```

<a id="sym-127340"></a>

## SCompositePanelLayerTree::GetGlobalEnabledCheckState

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2026 · function

```
ECheckBoxState SCompositePanelLayerTree::GetGlobalEnabledCheckState() const
```

AST · строки 2026–2077

```
2028 Объявляет — bool bAnyEnabled = false;
2029 Объявляет — bool bAnyDisabled = false;
2030 Перебор — for (const FCompositeActorTreeItemPtr& TreeItem : FilteredCompositeActorTreeItems)
2032   Если (!TreeItem.IsValid() || !TreeItem->HasValidCompositeActor())
2034     Переходит к следующей итерации — continue;
2037   Если (TreeItem->CompositeActor->GetIsEnabled())
2039     Записывает в bAnyEnabled значение true
2041   Иначе
2043     Записывает в bAnyDisabled значение true
2046   Перебор — for (const FCompositeActorTreeItemPtr& ChildTreeItem : TreeItem->Children)
2048     Если (!ChildTreeItem.IsValid() || !ChildTreeItem->HasValidCompositeLayer() || ChildTreeItem->bFilteredOut)
2052       Переходит к следующей итерации — continue;
2055     Если (UCompositeLayerBase* CompositeLayer = ChildTreeItem->GetCompositeLayer())
2057       Если (CompositeLayer->GetIsEnabled())
2059         Записывает в bAnyEnabled значение true
2061       Иначе
2063         Записывает в bAnyDisabled значение true
2069 Если (bAnyEnabled)
2071   Возвращает bAnyDisabled ? ECheckBoxState::Undetermined : ECheckBoxState::Checked
2073 Иначе
2075   Возвращает bAnyDisabled ? ECheckBoxState::Unchecked : ECheckBoxState::Undetermined
```

<a id="sym-127341"></a>

## SCompositePanelLayerTree::OnGlobalEnabledCheckStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2079 · function

```
void SCompositePanelLayerTree::OnGlobalEnabledCheckStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 2079–2114

```
2081 Объявляет — TSharedPtr<FScopedTransaction> GlobalSetEnabledTransaction = nullptr;
2083 Перебор — for (const FCompositeActorTreeItemPtr& TreeItem : FilteredCompositeActorTreeItems)
2085   Если (!TreeItem.IsValid() || !TreeItem->HasValidCompositeActor())
2087     Переходит к следующей итерации — continue;
2090   Если (!GlobalSetEnabledTransaction.IsValid())
2092     Записывает в GlobalSetEnabledTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("GlobalSetEnabledTransaction", "Set Enabled"))
2095   Вызывает TreeItem->CompositeActor->Modify()
2096   Вызывает TreeItem->CompositeActor->SetIsEnabled(CheckBoxState == ECheckBoxState::Checked)
2098   Перебор — for (const FCompositeActorTreeItemPtr& ChildTreeItem : TreeItem->Children)
2100     Если (!ChildTreeItem.IsValid() || !ChildTreeItem->HasValidCompositeLayer() || ChildTreeItem->bFilteredOut)
2104       Переходит к следующей итерации — continue;
2107     Если (UCompositeLayerBase* CompositeLayer = ChildTreeItem->GetCompositeLayer())
2109       Вызывает CompositeLayer->Modify()
2110       Вызывает CompositeLayer->SetIsEnabled(CheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-127342"></a>

## SCompositePanelLayerTree::OnLayerSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2116 · function

```
void SCompositePanelLayerTree::OnLayerSelectionChanged(FCompositeActorTreeItemPtr InTreeItem,ESelectInfo::Type SelectInfo)
```

AST · строки 2116–2122

```
2118 Если (!bSilenceSelectionChanges)
2120   Вызывает InvokeLayerSelectionChanged()
```

<a id="sym-127343"></a>

## SCompositePanelLayerTree::InvokeLayerSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2124 · function

```
void SCompositePanelLayerTree::InvokeLayerSelectionChanged()
```

AST · строки 2124–2152

```
2126 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2128 Объявляет — TArray<UObject*> SelectedLayers;
2129 Вызывает SelectedLayers.Reserve(SelectedItems.Num())
2131 Перебор — for (const FCompositeActorTreeItemPtr& Item : SelectedItems)
2133   Если (!Item->HasValidCompositeActor())
2135     Переходит к следующей итерации — continue;
2138   Если (Item->LayerIndex == INDEX_NONE)
2140     Вызывает SelectedLayers.Add(Item->CompositeActor.Get())
2142   Иначе
2142     Если (Item->HasValidCompositeLayer())
2144       Если (UCompositeLayerBase* CompositeLayer = Item->GetCompositeLayer())
2146         Вызывает SelectedLayers.Add(CompositeLayer)
2151 Вызывает OnSelectionChanged.ExecuteIfBound(SelectedLayers)
```

<a id="sym-127344"></a>

## SCompositePanelLayerTree::OnFilterChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2154 · function

```
void SCompositePanelLayerTree::OnFilterChanged()
```

AST · строки 2154–2179

```
2156 Вызывает FilteredCompositeActorTreeItems.Empty()
2158 Перебор — for (FCompositeActorTreeItemPtr& TreeItem : CompositeActorTreeItems)
2160   Записывает в TreeItem->bFilteredOut значение Toolbar.IsValid() ? !Toolbar->ItemPassesFilters(TreeItem) : false
2162   Объявляет — bool bChildLayerPassesFilter = false;
2163   Перебор — for (FCompositeActorTreeItemPtr& ChildTreeItem : TreeItem->Children)
2165     Записывает в ChildTreeItem->bFilteredOut значение Toolbar.IsValid() ? !Toolbar->ItemPassesFilters(ChildTreeItem) : false
2166     Если (!ChildTreeItem->bFilteredOut)
2168       Записывает в bChildLayerPassesFilter значение true
2172   Если (!TreeItem->bFilteredOut || bChildLayerPassesFilter)
2174     Вызывает FilteredCompositeActorTreeItems.Add(TreeItem)
2178 Вызывает RefreshAndExpandTreeView()
```

<a id="sym-127345"></a>

## SCompositePanelLayerTree::GetFilterStatusText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2181 · function

```
FText SCompositePanelLayerTree::GetFilterStatusText() const
```

AST · строки 2181–2230

```
2183 Объявляет — const int32 NumActors = CompositeActorTreeItems.Num();
2184 Объявляет — const int32 NumFiltered = FilteredCompositeActorTreeItems.Num();
2186 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2187 Объявляет — const int32 NumSelected = SelectedItems.Num();
2189 Объявляет — const FText ActorLabel = NumActors > 1 ? LOCTEXT("ActorPlural", "Composite Actors") : LOCTEXT("ActorSingular", "Composite Actor");
2190 Если (NumActors > 0 && NumActors == NumFiltered)
2192   Если (NumSelected > 0)
2194     Возвращает FText::Format(LOCTEXT("NumActorsAndSelectedTextFormat", "{0} {1}, {2} Selected"), FText::AsNumber(NumActors), ActorLabel, FText::AsNumber(NumSelected))
2196   Иначе
2198     Возвращает FText::Format(LOCTEXT("NumActorsTextFormat", "{0} {1}"), FText::AsNumber(NumActors), ActorLabel)
2201 Иначе
2201   Если (NumFiltered > 0)
2203     Если (NumSelected > 0)
2205       Возвращает FText::Format(LOCTEXT("NumActorsWithFilteredAndSelectedTextFormat", "Showing {0} of {1} {2}, {3} Selected"), FText::AsNumber(NumFiltered), FText::AsNumber(NumActors), ActorLabel, FText::AsNumber(NumSelected))
2211     Иначе
2213       Возвращает FText::Format(LOCTEXT("NumActorsWithFilteredTextFormat", "Showing {0} of {1} {2}"), FText::AsNumber(NumFiltered), FText::AsNumber(NumActors), ActorLabel)
2219   Иначе
2221     Если (NumActors > 0)
2223       Возвращает FText::Format(LOCTEXT("NoMatchingActorsTextFormat", "No matching actors or layers ({0} {1})"), FText::AsNumber(NumActors), ActorLabel)
2225     Иначе
2227       Возвращает LOCTEXT("NoActorsFoundLabel", "0 Composite Actors")
```

<a id="sym-127346"></a>

## SCompositePanelLayerTree::GetFilterStatusTextColor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2232 · function

```
FSlateColor SCompositePanelLayerTree::GetFilterStatusTextColor() const
```

AST · строки 2232–2243

```
2234 Объявляет — const int32 NumActors = CompositeActorTreeItems.Num();
2235 Объявляет — const int32 NumFiltered = FilteredCompositeActorTreeItems.Num();
2237 Если (NumActors > 0 && NumFiltered == 0)
2239   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
2242 Возвращает FSlateColor::UseForeground()
```

<a id="sym-127347"></a>

## SCompositePanelLayerTree::CreateTreeContextMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2245 · function

```
TSharedPtr<SWidget> SCompositePanelLayerTree::CreateTreeContextMenu()
```

AST · строки 2245–2273

```
2247 Если (!TreeView.IsValid())
2249   Возвращает SNullWidget::NullWidget
2252 Объявляет — const int32 NumItems = TreeView->GetNumItemsSelected();
2253 Если (NumItems >= 1)
2255   Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
2256   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
2258   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
2259   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
2260   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
2261   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
2262   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
2263   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
2265   Вызывает MenuBuilder.AddSeparator()
2267   Вызывает MenuBuilder.AddMenuEntry(FCompositeEditorCommands::Get().Enable)
2269   Возвращает MenuBuilder.MakeWidget()
2272 Возвращает SNullWidget::NullWidget
```

<a id="sym-127348"></a>

## SCompositePanelLayerTree::AddCompositeActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2275 · function

```
void SCompositePanelLayerTree::AddCompositeActor()
```

AST · строки 2275–2322

```
2277 Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
2278 Если (!World)
2280   Завершает вызов без значения
2283 Объявляет — FScopedTransaction AddCompositeActorTransaction(LOCTEXT("AddCompositeActorTransaction", "Add Composite Actor"));
2285 Объявляет — ACompositeActor* AddedActor = nullptr;
2287 Если (GEditor)
2289   Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(ACompositeActor::StaticClass());
2290   Если (ActorFactory)
2292     Записывает в AddedActor значение Cast<ACompositeActor>(ActorFactory->CreateActor(ACompositeActor::StaticClass(), World->GetCurrentLevel(), FTransform()))
2297 Если (!AddedActor)
2299   Записывает в AddedActor значение World->SpawnActor<ACompositeActor>(ACompositeActor::StaticClass())
2302 Если (AddedActor)
2304   Если (GEditor)
2306     Вызывает GEditor->SelectNone(true, true)
2307     Вызывает GEditor->SelectActor(AddedActor, true, true)
2310   Вызывает RefreshAndExpandTreeView()
2312   Объявляет — FCompositeActorTreeItemPtr* TreeItem = CompositeActorTreeItems.FindByPredicate([AddedActor](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->CompositeActor == AddedActor; });
2317   Если (TreeItem && TreeView.IsValid())
2319     Вызывает TreeView->SetSelection(*TreeItem)
```

<a id="sym-127349"></a>

## SCompositePanelLayerTree::AddCompositeActor::__anonc10334271a02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2313 · function

```
SCompositePanelLayerTree::AddCompositeActor::__anonc10334271a02(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 2313–2315

```
2312 Захват лямбды — [AddedActor]
2314 Возвращает InTreeItem.IsValid() && InTreeItem->CompositeActor == AddedActor
```

<a id="sym-127350"></a>

## SCompositePanelLayerTree::OnLayerAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2324 · function

```
void SCompositePanelLayerTree::OnLayerAdded(const UClass * InLayerClass)
```

AST · строки 2324–2372

```
2326 Объявляет — TWeakObjectPtr<ACompositeActor> CompositeActorWeak = nullptr;
2327 Объявляет — int32 NewLayerIndex = 0;
2329 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2330 Если (!SelectedItems.IsEmpty() && SelectedItems[0].IsValid())
2332   Записывает в CompositeActorWeak значение SelectedItems[0]->CompositeActor
2333   Записывает в NewLayerIndex значение SelectedItems[0]->LayerIndex + 1
2335 Иначе
2335   Если (CompositeActorTreeItems.Num() == 1)
2337     Записывает в CompositeActorWeak значение CompositeActorTreeItems[0]->CompositeActor
2340 Объявляет — TStrongObjectPtr<ACompositeActor> CompositeActor = CompositeActorWeak.Pin();
2342 Если (!CompositeActor.IsValid())
2344   Завершает вызов без значения
2347 Объявляет — FScopedTransaction LayerAddedTransaction(LOCTEXT("LayerAddedTransaction", "Add Layer"));
2348 Вызывает CompositeActor->Modify()
2350 Объявляет — UCompositeLayerBase* NewLayer = NewObject<UCompositeLayerBase>(CompositeActor.Get(), InLayerClass, NAME_None, RF_Transactional);
2352 Объявляет — FProperty* CompositeLayersProperty = FindFProperty<FProperty>(ACompositeActor::StaticClass(), GET_MEMBER_NAME_CHECKED(ACompositeActor, CompositeLayers));
2353 Вызывает CompositeActor->PreEditChange(CompositeLayersProperty)
2355 Вызывает CompositeActor->CompositeLayers.Insert(NewLayer, NewLayerIndex)
2358 Объявляет — const FString UniqueName = UCompositePassBase::MakeUniqueDisplayName(NewLayer->GetDisplayName(), MakeArrayView(CompositeActor->CompositeLayers), NewLayer);
2359 Вызывает NewLayer->SetDisplayName(UniqueName)
2361 Объявляет — FEditPropertyChain EditChain;
2362 Вызывает EditChain.AddTail(CompositeLayersProperty)
2363 Вызывает EditChain.SetActivePropertyNode(CompositeLayersProperty)
2365 Объявляет — FPropertyChangedEvent ChangeEvent(CompositeLayersProperty, EPropertyChangeType::ArrayAdd);
2366 Объявляет — FPropertyChangedChainEvent ChainEvent(EditChain, ChangeEvent);
2367 Вызывает CompositeActor->PostEditChangeChainProperty(ChainEvent)
2369 Вызывает Composite::Analytics::RecordLayerAdded(*NewLayer)
2371 Вызывает RefreshCompositeActorLayers(CompositeActor.Get())
```

<a id="sym-127351"></a>

## SCompositePanelLayerTree::OnCompositeActorActivated

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2374 · function

```
void SCompositePanelLayerTree::OnCompositeActorActivated(const TStrongObjectPtr<ACompositeActor> & CompositeActor)
```

AST · строки 2374–2400

```
2376 Если (!CompositeActor.IsValid())
2378   Вызывает StopPilotingCamera()
2379   Завершает вызов без значения
2383 Записывает в LastActiveActor значение CompositeActor.Get()
2385 Объявляет — AActor* CompositeCameraActor = CompositeActor->GetCameraActor().Get();
2387 Если (!IsValid(CompositeCameraActor))
2389   Вызывает StopPilotingCamera()
2390   Завершает вызов без значения
2393 Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
2395   Если (CompositeCameraActor != LevelEditorSubsystem->GetPilotLevelActor())
2397     Вызывает StopPilotingCamera()
```

<a id="sym-127352"></a>

## SCompositePanelLayerTree::OnLayerSoloToggled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2402 · function

```
FReply SCompositePanelLayerTree::OnLayerSoloToggled(const FCompositeActorTreeItemPtr & InLayerTreeItem)
```

AST · строки 2402–2437

```
2404 Если (!InLayerTreeItem.IsValid() || !InLayerTreeItem->HasValidCompositeLayer())
2407   Возвращает FReply::Unhandled()
2410 Объявляет — TStrongObjectPtr<ACompositeActor> CompositeActor = InLayerTreeItem->CompositeActor.Pin();
2411 Если (!CompositeActor.IsValid())
2413   Возвращает FReply::Unhandled()
2416 Объявляет — UCompositeLayerBase* CompositeLayer = InLayerTreeItem->GetCompositeLayer();
2418 Если (!CompositeLayer)
2420   Возвращает FReply::Unhandled()
2423 Объявляет — FScopedTransaction SoloLayerTransaction(LOCTEXT("SoloLayerTransaction", "Solo Layer"));
2424 Вызывает CompositeActor->Modify()
2427 Объявляет — FProperty* SoloProperty = FindFProperty<FProperty>(UCompositeLayerBase::StaticClass(), GET_MEMBER_NAME_CHECKED(UCompositeLayerBase, bIsSolo));
2428 Вызывает CompositeLayer->PreEditChange(SoloProperty)
2429 Записывает в CompositeLayer->bIsSolo значение !CompositeLayer->bIsSolo
2430 Объявляет — FPropertyChangedEvent SoloChangedEvent(SoloProperty, EPropertyChangeType::ValueSet);
2431 Вызывает CompositeLayer->PostEditChangeProperty(SoloChangedEvent)
2434 Вызывает OnLayerStateChanged.ExecuteIfBound()
2436 Возвращает FReply::Handled()
```

<a id="sym-127353"></a>

## SCompositePanelLayerTree::OnLayerMoved

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2439 · function

```
void SCompositePanelLayerTree::OnLayerMoved(const FCompositeActorTreeItemPtr & InTreeItem,int32 InDestIndex)
```

AST · строки 2439–2479

```
2441 Если (!InTreeItem.IsValid() || !InTreeItem->HasValidCompositeActor() || !InTreeItem->HasValidCompositeLayer())
2445   Завершает вызов без значения
2448 Объявляет — TStrongObjectPtr<ACompositeActor> CompositeActor = InTreeItem->CompositeActor.Pin();
2449 Если (!CompositeActor.IsValid())
2451   Завершает вызов без значения
2454 Объявляет — UCompositeLayerBase* CompositeLayer = InTreeItem->GetCompositeLayer();
2456 Если (!CompositeLayer || !CompositeActor->CompositeLayers.IsValidIndex(InDestIndex))
2458   Завершает вызов без значения
2461 Объявляет — FScopedTransaction MoveLayerTransaction(LOCTEXT("MoveLayerTransaction", "Move Layer"));
2462 Вызывает CompositeActor->Modify()
2464 Объявляет — FProperty* CompositeLayersProperty = FindFProperty<FProperty>(ACompositeActor::StaticClass(), GET_MEMBER_NAME_CHECKED(ACompositeActor, CompositeLayers));
2465 Вызывает CompositeActor->PreEditChange(CompositeLayersProperty)
2467 Вызывает CompositeActor->CompositeLayers.RemoveAt(InTreeItem->LayerIndex)
2468 Вызывает CompositeActor->CompositeLayers.Insert(CompositeLayer, InDestIndex)
2470 Объявляет — FEditPropertyChain EditChain;
2471 Вызывает EditChain.AddTail(CompositeLayersProperty)
2472 Вызывает EditChain.SetActivePropertyNode(CompositeLayersProperty)
2474 Объявляет — FPropertyChangedEvent ChangeEvent(CompositeLayersProperty, EPropertyChangeType::ArrayMove);
2475 Объявляет — FPropertyChangedChainEvent ChainEvent(EditChain, ChangeEvent);
2476 Вызывает CompositeActor->PostEditChangeChainProperty(ChainEvent)
2478 Вызывает RefreshCompositeActorLayers(CompositeActor.Get())
```

<a id="sym-127354"></a>

## SCompositePanelLayerTree::OnActorAddedToLevel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2481 · function

```
void SCompositePanelLayerTree::OnActorAddedToLevel(AActor * Actor)
```

AST · строки 2481–2487

```
2483 Если (Actor->IsA<ACompositeActor>())
2485   Вызывает FillCompositeActorTree()
```

<a id="sym-127355"></a>

## SCompositePanelLayerTree::OnLevelActorListChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2489 · function

```
void SCompositePanelLayerTree::OnLevelActorListChanged()
```

Передаёт управление FillCompositeActorTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2489–2492

```
2491 Вызывает FillCompositeActorTree()
```

<a id="sym-127356"></a>

## SCompositePanelLayerTree::OnActorRemovedFromLevel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2494 · function

```
void SCompositePanelLayerTree::OnActorRemovedFromLevel(AActor * Actor)
```

AST · строки 2494–2501

```
2496 Если (Actor->IsA<ACompositeActor>())
2498   Вызывает FillCompositeActorTree()
2499   Вызывает VerifyActiveCompositeActorPiloting()
```

<a id="sym-127357"></a>

## SCompositePanelLayerTree::OnMapChange

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2503 · function

```
void SCompositePanelLayerTree::OnMapChange(uint32 MapFlags)
```

Передаёт управление FillCompositeActorTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2503–2506

```
2505 Вызывает FillCompositeActorTree()
```

<a id="sym-127358"></a>

## SCompositePanelLayerTree::OnNewCurrentLevel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2508 · function

```
void SCompositePanelLayerTree::OnNewCurrentLevel()
```

Передаёт управление FillCompositeActorTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2508–2511

```
2510 Вызывает FillCompositeActorTree()
```

<a id="sym-127359"></a>

## SCompositePanelLayerTree::OnLevelAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2513 · function

```
void SCompositePanelLayerTree::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

Передаёт управление FillCompositeActorTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2513–2516

```
2515 Вызывает FillCompositeActorTree()
```

<a id="sym-127360"></a>

## SCompositePanelLayerTree::OnLevelRemoved

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2518 · function

```
void SCompositePanelLayerTree::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

Передаёт управление FillCompositeActorTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2518–2521

```
2520 Вызывает FillCompositeActorTree()
```

<a id="sym-127361"></a>

## SCompositePanelLayerTree::OnObjectReplaced

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2523 · function

```
void SCompositePanelLayerTree::OnObjectReplaced(const TMap<UObject *,UObject * > & Tuples)
```

AST · строки 2523–2539

```
2525 Объявляет — bool bContainsCompositeActor = false;
2526 Перебор — for (const FCompositeActorTreeItemPtr& TreeItem : CompositeActorTreeItems)
2528   Если (Tuples.Contains(TreeItem->CompositeActor.GetEvenIfUnreachable()))
2530     Записывает в bContainsCompositeActor значение true
2534 Если (bContainsCompositeActor)
2536   Вызывает FillCompositeActorTree()
2537   Вызывает VerifyActiveCompositeActorPiloting()
```

<a id="sym-127362"></a>

## SCompositePanelLayerTree::OnObjectPropertyChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2541 · function

```
void SCompositePanelLayerTree::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2541–2572

```
2543 Если (Object->IsA<ACompositeActor>())
2545   Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
2546   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACompositeActor, CompositeLayers))
2548     Объявляет — constexpr bool bRefreshTree = true;
2549     Объявляет — constexpr bool bPreserveSelection = true;
2550     Вызывает RefreshCompositeActorLayers(Cast<ACompositeActor>(Object), bRefreshTree, bPreserveSelection)
2552   Иначе
2552     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACompositeActor, CameraActor))
2554       Объявляет — ACompositeActor* CompositeActor = Cast<ACompositeActor>(Object);
2555       Объявляет — AActor* CompositeCameraActor = CompositeActor->GetCameraActor().Get();
2557       Если (!IsValid(CompositeCameraActor))
2559         Вызывает StopPilotingCamera()
2560         Завершает вызов без значения
2563       Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
2565         Если (CompositeCameraActor != LevelEditorSubsystem->GetPilotLevelActor())
2567           Вызывает StopPilotingCamera()
```

<a id="sym-127363"></a>

## SCompositePanelLayerTree::CopySelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2574 · function

```
void SCompositePanelLayerTree::CopySelectedItems()
```

AST · строки 2574–2606

```
2576 Объявляет — TArray<UObject*> ObjectsToCopy;
2578 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2579 Перебор — for (const FCompositeActorTreeItemPtr& SelectedItem : SelectedItems)
2581   Если (SelectedItem.IsValid() && SelectedItem->HasValidCompositeLayer())
2583     Если (UCompositeLayerBase* CompositeLayer = SelectedItem->GetCompositeLayer())
2585       Вызывает ObjectsToCopy.Add(CompositeLayer)
2590 Если (ObjectsToCopy.IsEmpty())
2592   Завершает вызов без значения
2595 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
2597 Объявляет — FStringOutputDevice Archive;
2598 Объявляет — const FExportObjectInnerContext Context;
2600 Перебор — for (UObject* Object : ObjectsToCopy)
2602   Вызывает UExporter::ExportToOutputDevice(&Context, Object, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, nullptr)
2605 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-127364"></a>

## SCompositePanelLayerTree::CanCopySelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2608 · function

```
bool SCompositePanelLayerTree::CanCopySelectedItems()
```

AST · строки 2608–2622

```
2610 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2611 Если (!SelectedItems.Num())
2613   Возвращает false
2616 Объявляет — const bool bContainsLayer = SelectedItems.ContainsByPredicate([](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->HasValidCompositeLayer() && InTreeItem->GetCompositeLayer(); });
2621 Возвращает bContainsLayer
```

<a id="sym-127365"></a>

## SCompositePanelLayerTree::CanCopySelectedItems::__anonc10334271b02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2617 · function

```
SCompositePanelLayerTree::CanCopySelectedItems::__anonc10334271b02(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 2617–2619

```
2616 Захват лямбды — []
2618 Возвращает InTreeItem.IsValid() && InTreeItem->HasValidCompositeLayer() && InTreeItem->GetCompositeLayer()
```

<a id="sym-127366"></a>

## SCompositePanelLayerTree::CutSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2624 · function

```
void SCompositePanelLayerTree::CutSelectedItems()
```

AST · строки 2624–2628

```
2626 Вызывает CopySelectedItems()
2627 Вызывает DeleteSelectedItems()
```

<a id="sym-127367"></a>

## SCompositePanelLayerTree::CanCutSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2630 · function

```
bool SCompositePanelLayerTree::CanCutSelectedItems()
```

AST · строки 2630–2633

```
2632 Возвращает CanCopySelectedItems() && CanDeleteSelectedItems()
```

<a id="sym-127368"></a>

## FCompositeLayerObjectTextFactory::FCompositeLayerObjectTextFactory

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2638 · function

```
FCompositeLayerObjectTextFactory::FCompositeLayerObjectTextFactory()
```

AST · строки 2638–2638

```
2638 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
2638 Пустое тело функции.
```

<a id="sym-127369"></a>

## FCompositeLayerObjectTextFactory::CanCreateClass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2640 · function

```
bool FCompositeLayerObjectTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 2640–2643

```
2642 Возвращает ObjectClass->IsChildOf(UCompositeLayerBase::StaticClass())
```

<a id="sym-127370"></a>

## FCompositeLayerObjectTextFactory::ProcessConstructedObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2645 · function

```
void FCompositeLayerObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 2645–2653

```
2647 Вызывает check(NewObject)
2649 Если (UCompositeLayerBase* CompositeLayer = Cast<UCompositeLayerBase>(NewObject))
2651   Вызывает CompositeLayers.Add(CompositeLayer)
```

<a id="sym-127371"></a>

## SCompositePanelLayerTree::PasteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2659 · function

```
void SCompositePanelLayerTree::PasteSelectedItems()
```

AST · строки 2659–2741

```
2661 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2662 Если (SelectedItems.IsEmpty())
2664   Завершает вызов без значения
2668 Объявляет — TMap<ACompositeActor*, int32> CompositeActorsToPasteTo;
2669 Перебор — for (const FCompositeActorTreeItemPtr& SelectedItem : SelectedItems)
2671   Если (SelectedItem.IsValid() && SelectedItem->HasValidCompositeActor())
2673     Если (CompositeActorsToPasteTo.Contains(SelectedItem->CompositeActor.Get()))
2675       Записывает в CompositeActorsToPasteTo[SelectedItem->CompositeActor.Get()] значение FMath::Max(SelectedItem->LayerIndex + 1, CompositeActorsToPasteTo[SelectedItem->CompositeActor.Get()])
2677     Иначе
2679       Вызывает CompositeActorsToPasteTo.Add(SelectedItem->CompositeActor.Get(), SelectedItem->LayerIndex + 1)
2684 Если (CompositeActorsToPasteTo.IsEmpty())
2686   Завершает вызов без значения
2689 Объявляет — FString ClipboardContent;
2690 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
2692 Объявляет — FCompositeLayerObjectTextFactory Factory;
2693 Вызывает Factory.ProcessBuffer(GetTransientPackage(), RF_Transactional, ClipboardContent)
2695 Если (Factory.CompositeLayers.IsEmpty())
2697   Завершает вызов без значения
2700 Объявляет — TMap<ACompositeActor*, TArray<int32>> LayersToSelect;
2701 Объявляет — FScopedTransaction PasteLayersTransaction(LOCTEXT("PasteLayersTransaction", "Paste Layers"));
2702 Перебор — for (const TPair<ACompositeActor*, int32>& Pair : CompositeActorsToPasteTo)
2704   Объявляет — ACompositeActor* CompositeActor = Pair.Key;
2705   Объявляет — int32 IndexToPasteAt = Pair.Value;
2707   Вызывает LayersToSelect.Add(CompositeActor, TArray<int32>())
2709   Вызывает CompositeActor->Modify()
2710   Перебор — for (UCompositeLayerBase* LayerToPaste : Factory.CompositeLayers)
2712     Объявляет — UCompositeLayerBase* NewLayer = DuplicateObject(LayerToPaste, CompositeActor);
2714     Объявляет — FProperty* CompositeLayersProperty = FindFProperty<FProperty>(ACompositeActor::StaticClass(), GET_MEMBER_NAME_CHECKED(ACompositeActor, CompositeLayers));
2715     Вызывает CompositeActor->PreEditChange(CompositeLayersProperty)
2717     Вызывает CompositeActor->CompositeLayers.Insert(NewLayer, IndexToPasteAt)
2719     Объявляет — FEditPropertyChain EditChain;
2720     Вызывает EditChain.AddTail(CompositeLayersProperty)
2721     Вызывает EditChain.SetActivePropertyNode(CompositeLayersProperty)
2723     Объявляет — FPropertyChangedEvent ChangeEvent(CompositeLayersProperty, EPropertyChangeType::ArrayAdd);
2724     Объявляет — FPropertyChangedChainEvent ChainEvent(EditChain, ChangeEvent);
2725     Вызывает CompositeActor->PostEditChangeChainProperty(ChainEvent)
2727     Вызывает LayersToSelect[CompositeActor].Add(IndexToPasteAt)
2728     Операция — ++IndexToPasteAt
2731   Объявляет — constexpr bool bRefreshTree = false;
2732   Вызывает RefreshCompositeActorLayers(CompositeActor, bRefreshTree)
2735 Вызывает RefreshAndExpandTreeView()
2737 Перебор — for (const TPair<ACompositeActor*, TArray<int32>>& Pair : LayersToSelect)
2739   Вызывает SelectCompositeActorLayers(Pair.Key, Pair.Value)
```

<a id="sym-127372"></a>

## SCompositePanelLayerTree::CanPasteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2743 · function

```
bool SCompositePanelLayerTree::CanPasteSelectedItems()
```

AST · строки 2743–2772

```
2745 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2746 Если (SelectedItems.IsEmpty())
2748   Возвращает false
2751 Объявляет — const bool bHasValidCompositeActor = SelectedItems.ContainsByPredicate([](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->HasValidCompositeActor(); });
2756 Если (!bHasValidCompositeActor)
2758   Возвращает false
2762 Объявляет — FString ClipboardContent;
2763 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
2764 Если (!ClipboardContent.IsEmpty())
2766   Объявляет — FCompositeLayerObjectTextFactory Factory;
2767   Вызывает Factory.ProcessBuffer(GetTransientPackage(), RF_Transactional | RF_Transient, ClipboardContent)
2768   Возвращает !Factory.CompositeLayers.IsEmpty()
2771 Возвращает false
```

<a id="sym-127373"></a>

## SCompositePanelLayerTree::CanPasteSelectedItems::__anonc10334271c02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2752 · function

```
SCompositePanelLayerTree::CanPasteSelectedItems::__anonc10334271c02(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 2752–2754

```
2751 Захват лямбды — []
2753 Возвращает InTreeItem.IsValid() && InTreeItem->HasValidCompositeActor()
```

<a id="sym-127374"></a>

## SCompositePanelLayerTree::DuplicateSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2774 · function

```
void SCompositePanelLayerTree::DuplicateSelectedItems()
```

AST · строки 2774–2778

```
2776 Вызывает CopySelectedItems()
2777 Вызывает PasteSelectedItems()
```

<a id="sym-127375"></a>

## SCompositePanelLayerTree::CanDuplicateSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2780 · function

```
bool SCompositePanelLayerTree::CanDuplicateSelectedItems()
```

Возвращает результат CanCopySelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2780–2783

```
2782 Возвращает CanCopySelectedItems()
```

<a id="sym-127376"></a>

## SCompositePanelLayerTree::DeleteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2785 · function

```
void SCompositePanelLayerTree::DeleteSelectedItems()
```

AST · строки 2785–2907

```
2787 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2789 Объявляет — TSet<ACompositeActor*> ActorsToDelete;
2790 Перебор — for (const FCompositeActorTreeItemPtr& Item : SelectedItems)
2793   Если (!Item.IsValid() || !Item->HasValidCompositeActor() || Item->HasValidCompositeLayer())
2797     Переходит к следующей итерации — continue;
2800   Вызывает ActorsToDelete.Add(Item->CompositeActor.Get())
2803 Объявляет — TMap<ACompositeActor*, TArray<int32>> LayersToDelete;
2804 Перебор — for (const FCompositeActorTreeItemPtr& Item : SelectedItems)
2806   Если (!Item.IsValid() || !Item->HasValidCompositeLayer())
2809     Переходит к следующей итерации — continue;
2813   Если (ActorsToDelete.Contains(Item->CompositeActor.Get()))
2815     Переходит к следующей итерации — continue;
2818   Если (LayersToDelete.Contains(Item->CompositeActor.Get()))
2820     Вызывает LayersToDelete[Item->CompositeActor.Get()].Add(Item->LayerIndex)
2822   Иначе
2824     Вызывает LayersToDelete.Add(Item->CompositeActor.Get(), TArray<int32> { Item->LayerIndex })
2828 Если (ActorsToDelete.IsEmpty() && LayersToDelete.IsEmpty())
2830   Завершает вызов без значения
2833 Объявляет — FScopedTransaction DeleteActorTransaction(LOCTEXT("DeleteTransaction", "Delete Actors/Layers"));
2835 Если (ActorsToDelete.Num())
2837   Перебор — for (ACompositeActor* Actor : ActorsToDelete)
2839     Если (IsValid(Actor))
2841       Вызывает Actor->Destroy()
2846 Если (LayersToDelete.Num())
2848   Перебор — for (TPair<ACompositeActor*, TArray<int32>>& CompositeActorLayerList : LayersToDelete)
2850     Объявляет — ACompositeActor* CompositeActor = CompositeActorLayerList.Key;
2851     Вызывает CompositeActor->Modify()
2854     Объявляет — TArray<int32>& LayerIndices = CompositeActorLayerList.Value;
2855     Вызывает LayerIndices.Sort()
2857     Объявляет — FProperty* CompositeLayersProperty = FindFProperty<FProperty>(ACompositeActor::StaticClass(), GET_MEMBER_NAME_CHECKED(ACompositeActor, CompositeLayers));
2858     Вызывает CompositeActor->PreEditChange(CompositeLayersProperty)
2860     Цикл — for (int32 Index = LayerIndices.Num() - 1; Index >= 0; --Index)
2862       Объявляет — const int32 LayerIndex = LayerIndices[Index];
2866       Объявляет — TObjectPtr<UCompositeLayerBase>& LayerToRemove = CompositeActor->CompositeLayers[LayerIndex];
2867       Если (IsValid(LayerToRemove))
2869         Вызывает LayerToRemove->Modify()
2870         Вызывает LayerToRemove->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
2873       Вызывает CompositeActor->CompositeLayers.RemoveAt(LayerIndex)
2876     Объявляет — FEditPropertyChain EditChain;
2877     Вызывает EditChain.AddTail(CompositeLayersProperty)
2878     Вызывает EditChain.SetActivePropertyNode(CompositeLayersProperty)
2880     Объявляет — FPropertyChangedEvent ChangeEvent(CompositeLayersProperty, EPropertyChangeType::ArrayRemove);
2881     Объявляет — FPropertyChangedChainEvent ChainEvent(EditChain, ChangeEvent);
2882     Вызывает CompositeActor->PostEditChangeChainProperty(ChainEvent)
2884     Объявляет — int32 TreeItemIndex = CompositeActorTreeItems.IndexOfByPredicate([CompositeActor](const FCompositeActorTreeItemPtr& InTreeItem) { return InTreeItem->CompositeActor.Get() == CompositeActor; });
2889     Если (TreeItemIndex != INDEX_NONE && ActorsToDelete.IsEmpty())
2891       Вызывает FillCompositeActorTreeItem(CompositeActorTreeItems[TreeItemIndex])
2896 Если (!ActorsToDelete.IsEmpty())
2899   Объявляет — constexpr bool bPreserveSelection = false;
2900   Вызывает FillCompositeActorTree(bPreserveSelection)
2902 Иначе
2902   Если (!LayersToDelete.IsEmpty())
2905     Вызывает RefreshAndExpandTreeView()
```

<a id="sym-127377"></a>

## SCompositePanelLayerTree::DeleteSelectedItems::__anonc10334271d02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2885 · function

```
SCompositePanelLayerTree::DeleteSelectedItems::__anonc10334271d02(const FCompositeActorTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 2885–2887

```
2884 Захват лямбды — [CompositeActor]
2886 Возвращает InTreeItem->CompositeActor.Get() == CompositeActor
```

<a id="sym-127378"></a>

## SCompositePanelLayerTree::CanDeleteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2909 · function

```
bool SCompositePanelLayerTree::CanDeleteSelectedItems()
```

AST · строки 2909–2913

```
2911 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2912 Возвращает !SelectedItems.IsEmpty()
```

<a id="sym-127379"></a>

## SCompositePanelLayerTree::RenameSelectedItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2915 · function

```
void SCompositePanelLayerTree::RenameSelectedItem()
```

AST · строки 2915–2928

```
2917 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2918 Если (SelectedItems.Num() != 1 || !SelectedItems[0]->HasValidCompositeLayer() || !SelectedItems[0]->GetCompositeLayer())
2920   Завершает вызов без значения
2923 Объявляет — TSharedPtr<ITableRow> RowWidget = TreeView->WidgetFromItem(SelectedItems[0]);
2924 Если (TSharedPtr<SCompositePanelLayerTreeItemRow> TreeItemRowWidget = StaticCastSharedPtr<SCompositePanelLayerTreeItemRow>(RowWidget))
2926   Вызывает TreeItemRowWidget->RequestRename()
```

<a id="sym-127380"></a>

## SCompositePanelLayerTree::CanRenameSelectedItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2930 · function

```
bool SCompositePanelLayerTree::CanRenameSelectedItem()
```

AST · строки 2930–2939

```
2932 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2933 Если (SelectedItems.Num() == 1)
2935   Возвращает SelectedItems[0].IsValid() && SelectedItems[0]->HasValidCompositeLayer() && SelectedItems[0]->GetCompositeLayer()
2938 Возвращает false
```

<a id="sym-127381"></a>

## SCompositePanelLayerTree::EnableSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 2941 · function

```
void SCompositePanelLayerTree::EnableSelectedItems()
```

AST · строки 2941–2998

```
2943 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
2945 Объявляет — bool bAnyEnabled = false;
2946 Перебор — for (const FCompositeActorTreeItemPtr& Item : SelectedItems)
2948   Объявляет — TStrongObjectPtr<ACompositeActor> PinnedCompositeActor = Item->CompositeActor.Pin();
2949   Если (!PinnedCompositeActor.IsValid())
2951     Переходит к следующей итерации — continue;
2954   Если (Item->HasValidCompositeLayer())
2956     Если (UCompositeLayerBase* Layer = Item->GetCompositeLayer())
2958       Если (Layer->GetIsEnabled())
2960         Записывает в bAnyEnabled значение true
2964   Иначе
2966     Если (PinnedCompositeActor->GetIsEnabled())
2968       Записывает в bAnyEnabled значение true
2973 Объявляет — const bool bSetEnabled = !bAnyEnabled;
2975 Объявляет — FScopedTransaction SetEnabledTransaction(LOCTEXT("SetEnabledTransaction", "Set Enabled"));
2976 Перебор — for (const FCompositeActorTreeItemPtr& Item : SelectedItems)
2978   Объявляет — TStrongObjectPtr<ACompositeActor> PinnedCompositeActor = Item->CompositeActor.Pin();
2979   Если (!PinnedCompositeActor.IsValid())
2981     Переходит к следующей итерации — continue;
2984   Если (Item->HasValidCompositeLayer())
2986     Если (UCompositeLayerBase* Layer = Item->GetCompositeLayer())
2988       Вызывает Layer->Modify()
2989       Вызывает Layer->SetIsEnabled(bSetEnabled)
2992   Иначе
2994     Вызывает PinnedCompositeActor->Modify()
2995     Вызывает PinnedCompositeActor->SetIsEnabled(bSetEnabled)
```

<a id="sym-127382"></a>

## SCompositePanelLayerTree::CanEnableSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.cpp, строка 3000 · function

```
bool SCompositePanelLayerTree::CanEnableSelectedItems()
```

AST · строки 3000–3004

```
3002 Объявляет — TArray<FCompositeActorTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FCompositeActorTreeItemPtr>();
3003 Возвращает !SelectedItems.IsEmpty()
```

<a id="sym-127383"></a>

## SCompositePanelLayerTree::DECLARE_DELEGATE_OneParam

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 24 · prototype

```
SCompositePanelLayerTree::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,const TArray<UObject * > &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-127384"></a>

## SCompositePanelLayerTree::DECLARE_DELEGATE

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 25 · prototype

```
SCompositePanelLayerTree::DECLARE_DELEGATE(FOnLayerStateChanged)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLayerStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-127385"></a>

## SCompositePanelLayerTree::FCompositeActorTreeItem::HasValidCompositeActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 44 · prototype

```
bool SCompositePanelLayerTree::FCompositeActorTreeItem::HasValidCompositeActor() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127293)

Комментарий исходника

```
Gets whether this tree item references a valid composite actor
```

<a id="sym-127386"></a>

## SCompositePanelLayerTree::FCompositeActorTreeItem::HasValidCompositeLayer

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 47 · prototype

```
bool SCompositePanelLayerTree::FCompositeActorTreeItem::HasValidCompositeLayer() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127294)

Комментарий исходника

```
Gets whether this tree item references a valid composite layer
```

<a id="sym-127387"></a>

## SCompositePanelLayerTree::FCompositeActorTreeItem::GetCompositeLayer

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 50 · prototype

```
UCompositeLayerBase * SCompositePanelLayerTree::FCompositeActorTreeItem::GetCompositeLayer() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127295)

Комментарий исходника

```
Gets the composite layer this tree item references
```

<a id="sym-127388"></a>

## SCompositePanelLayerTree::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 56 · function

```
SCompositePanelLayerTree::SLATE_BEGIN_ARGS(SCompositePanelLayerTree)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-127389"></a>

## SCompositePanelLayerTree::SLATE_EVENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 57 · prototype

```
SCompositePanelLayerTree::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-127390"></a>

## SCompositePanelLayerTree::Tick

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 66 · prototype

```
void SCompositePanelLayerTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0128.md#sym-127302)

Комментарий исходника

```
SWidget interface
```

<a id="sym-127391"></a>

## SCompositePanelLayerTree::OnKeyDown

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 67 · prototype

```
FReply SCompositePanelLayerTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0128.md#sym-127307)

<a id="sym-127392"></a>

## SCompositePanelLayerTree::PostUndo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 71 · prototype

```
void SCompositePanelLayerTree::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0128.md#sym-127308)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-127393"></a>

## SCompositePanelLayerTree::PostRedo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 72 · prototype

```
void SCompositePanelLayerTree::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0128.md#sym-127309)

<a id="sym-127394"></a>

## SCompositePanelLayerTree::SelectCompositeActors

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 76 · prototype

```
void SCompositePanelLayerTree::SelectCompositeActors(const TArray<TWeakObjectPtr<ACompositeActor>> & InCompositeActors)
```

[Разбор связанной реализации](symbols-0128.md#sym-127310)

Комментарий исходника

```
Selects the specified composite actors in the layer tree
```

<a id="sym-127395"></a>

## SCompositePanelLayerTree::SelectObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 79 · prototype

```
void SCompositePanelLayerTree::SelectObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0128.md#sym-127312)

Комментарий исходника

```
Selects all matching composite actors and layers in the tree from the specified list of objects
```

<a id="sym-127396"></a>

## SCompositePanelLayerTree::GetSelectedObjects

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 82 · prototype

```
TArray<UObject * > SCompositePanelLayerTree::GetSelectedObjects()
```

[Разбор связанной реализации](symbols-0128.md#sym-127315)

Комментарий исходника

```
Gets a list of the currently selected composite actors and layers in the tree
```

<a id="sym-127397"></a>

## SCompositePanelLayerTree::GetMinimumHeight

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 85 · prototype

```
float SCompositePanelLayerTree::GetMinimumHeight() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127316)

Комментарий исходника

```
Computes the minimum height necessary to display the layer tree with all layers visible
```

<a id="sym-127398"></a>

## SCompositePanelLayerTree::BindCommands

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 89 · prototype

```
void SCompositePanelLayerTree::BindCommands()
```

[Разбор связанной реализации](symbols-0128.md#sym-127317)

Комментарий исходника

```
Binds commands and callbacks to the command list
```

<a id="sym-127399"></a>

## SCompositePanelLayerTree::FillCompositeActorTree

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 92 · prototype

```
void SCompositePanelLayerTree::FillCompositeActorTree(bool bPreserveSelection=false)
```

[Разбор связанной реализации](symbols-0128.md#sym-127318)

Комментарий исходника

```
Fills the tree view with all composite actors found on the current level
```

<a id="sym-127400"></a>

## SCompositePanelLayerTree::FillCompositeActorTreeItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 95 · prototype

```
void SCompositePanelLayerTree::FillCompositeActorTreeItem(FCompositeActorTreeItemPtr & InOutTreeItem)
```

[Разбор связанной реализации](symbols-0128.md#sym-127321)

Комментарий исходника

```
Fills the children of the composite actor tree item with tree items for each of the composite actor's layers
```

<a id="sym-127401"></a>

## SCompositePanelLayerTree::RefreshCompositeActorLayers

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 98 · prototype

```
void SCompositePanelLayerTree::RefreshCompositeActorLayers(ACompositeActor * InCompositeActor,bool bRefreshTree=true,bool bPreserveSelection=false)
```

[Разбор связанной реализации](symbols-0128.md#sym-127322)

Комментарий исходника

```
Refreshes the child tree elements for the specified composite actor
```

<a id="sym-127402"></a>

## SCompositePanelLayerTree::SelectCompositeActorLayers

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 101 · prototype

```
void SCompositePanelLayerTree::SelectCompositeActorLayers(ACompositeActor * InCompositeActor,const TArray<int32> & InLayersToSelect)
```

[Разбор связанной реализации](symbols-0128.md#sym-127324)

Комментарий исходника

```
Selects the specified layers of a composite actor in the tree view
```

<a id="sym-127403"></a>

## SCompositePanelLayerTree::RefreshAndExpandTreeView

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 104 · prototype

```
void SCompositePanelLayerTree::RefreshAndExpandTreeView()
```

[Разбор связанной реализации](symbols-0128.md#sym-127326)

Комментарий исходника

```
Refreshes the tree view and expands all tree view items
```

<a id="sym-127404"></a>

## SCompositePanelLayerTree::CanAddLayer

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 107 · prototype

```
bool SCompositePanelLayerTree::CanAddLayer() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127327)

Комментарий исходника

```
Gets whether it is possible to add a layer based on active selection or lack thereof.
```

<a id="sym-127405"></a>

## SCompositePanelLayerTree::CanPilotCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 110 · prototype

```
bool SCompositePanelLayerTree::CanPilotCamera() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127328)

Комментарий исходника

```
Gets whether the currently selected composite actor has a camera that can be piloted
```

<a id="sym-127406"></a>

## SCompositePanelLayerTree::IsPilotingCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 113 · prototype

```
bool SCompositePanelLayerTree::IsPilotingCamera() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127330)

Комментарий исходника

```
Gets whether camera actor of the currently selected composite actor is being piloted
```

<a id="sym-127407"></a>

## SCompositePanelLayerTree::OnPilotCameraToggled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 116 · prototype

```
void SCompositePanelLayerTree::OnPilotCameraToggled(bool bPilotCamera)
```

[Разбор связанной реализации](symbols-0128.md#sym-127331)

Комментарий исходника

```
Sets the piloted actor to the currently selected composite actor camera, or clears it if it is already being piloted
```

<a id="sym-127408"></a>

## SCompositePanelLayerTree::GetActiveCompositeActorCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 119 · prototype

```
AActor * SCompositePanelLayerTree::GetActiveCompositeActorCamera() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127333)

Комментарий исходника

```
Gets the currently active composite actor's camera, or nullptr if no active composite actor or no valid camera was found
```

<a id="sym-127409"></a>

## SCompositePanelLayerTree::PilotCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 122 · prototype

```
void SCompositePanelLayerTree::PilotCamera(AActor * InCameraActorToPilot)
```

[Разбор связанной реализации](symbols-0128.md#sym-127335)

Комментарий исходника

```
Starts piloting the specified camera actor
```

<a id="sym-127410"></a>

## SCompositePanelLayerTree::StopPilotingCamera

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 125 · prototype

```
void SCompositePanelLayerTree::StopPilotingCamera()
```

[Разбор связанной реализации](symbols-0128.md#sym-127336)

Комментарий исходника

```
Stops piloting the currently piloted camera actor
```

<a id="sym-127411"></a>

## SCompositePanelLayerTree::VerifyActiveCompositeActorPiloting

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 128 · prototype

```
void SCompositePanelLayerTree::VerifyActiveCompositeActorPiloting()
```

[Разбор связанной реализации](symbols-0128.md#sym-127337)

Комментарий исходника

```
Checks whether the current active composite actor's camera is still the actor being piloted, and if not, stops piloting
```

<a id="sym-127412"></a>

## SCompositePanelLayerTree::GetMeshVisualizationMode

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 131 · prototype

```
ECompositeMeshVisualizationMode SCompositePanelLayerTree::GetMeshVisualizationMode() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127303)

Комментарий исходника

```
Gets the currently selected composite mesh visualization mode from the editor settings.
```

<a id="sym-127413"></a>

## SCompositePanelLayerTree::SetMeshVisualizationMode

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 134 · prototype

```
void SCompositePanelLayerTree::SetMeshVisualizationMode(ECompositeMeshVisualizationMode InMode)
```

[Разбор связанной реализации](symbols-0128.md#sym-127304)

Комментарий исходника

```
Updates the editor settings with the new visualization mode and refreshes the MPC scalar immediately.
```

<a id="sym-127414"></a>

## SCompositePanelLayerTree::ResolveMeshVisualizationValue

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 137 · prototype

```
float SCompositePanelLayerTree::ResolveMeshVisualizationValue(ECompositeMeshVisualizationMode InMode,bool bIsPilotingCompositeCamera)
```

[Разбор связанной реализации](symbols-0128.md#sym-127305)

Комментарий исходника

```
Computes the effective visualization scalar (0 or 1) for the given mode and piloting state.
```

<a id="sym-127415"></a>

## SCompositePanelLayerTree::UpdateMeshVisualizationMPC

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 140 · prototype

```
void SCompositePanelLayerTree::UpdateMeshVisualizationMPC()
```

[Разбор связанной реализации](symbols-0128.md#sym-127306)

Комментарий исходника

```
Writes the effective visualization scalar to MPC_Composite if it differs from the last-written value.
```

<a id="sym-127416"></a>

## SCompositePanelLayerTree::GetGlobalActiveCheckState

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 143 · prototype

```
ECheckBoxState SCompositePanelLayerTree::GetGlobalActiveCheckState() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127338)

Комментарий исходника

```
Gets the global active checkbox state.
```

<a id="sym-127417"></a>

## SCompositePanelLayerTree::OnGlobalActiveCheckStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 146 · prototype

```
void SCompositePanelLayerTree::OnGlobalActiveCheckStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0128.md#sym-127339)

Комментарий исходника

```
Sets the Active flag for all currently filtered items in the tree view
```

<a id="sym-127418"></a>

## SCompositePanelLayerTree::GetGlobalEnabledCheckState

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 149 · prototype

```
ECheckBoxState SCompositePanelLayerTree::GetGlobalEnabledCheckState() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127340)

Комментарий исходника

```
Gets the check state for the global enabled checkbox
```

<a id="sym-127419"></a>

## SCompositePanelLayerTree::OnGlobalEnabledCheckStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 152 · prototype

```
void SCompositePanelLayerTree::OnGlobalEnabledCheckStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0128.md#sym-127341)

Комментарий исходника

```
Sets the Enabled flag for all currently filtered items in the tree view
```

<a id="sym-127420"></a>

## SCompositePanelLayerTree::OnLayerSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 155 · prototype

```
void SCompositePanelLayerTree::OnLayerSelectionChanged(FCompositeActorTreeItemPtr InTreeItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0128.md#sym-127342)

Комментарий исходника

```
Callback that is raised when the selected items in the tree view change
```

<a id="sym-127421"></a>

## SCompositePanelLayerTree::InvokeLayerSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 158 · prototype

```
void SCompositePanelLayerTree::InvokeLayerSelectionChanged()
```

[Разбор связанной реализации](symbols-0128.md#sym-127343)

Комментарий исходника

```
Invokes the OnSelectionChanged delegate with the appropriate selected layers
```

<a id="sym-127422"></a>

## SCompositePanelLayerTree::OnFilterChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 161 · prototype

```
void SCompositePanelLayerTree::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0128.md#sym-127344)

Комментарий исходника

```
Callback that is raised when the tree view filter is changed, applies the new filter to the composite actor tree items
```

<a id="sym-127423"></a>

## SCompositePanelLayerTree::GetFilterStatusText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 164 · prototype

```
FText SCompositePanelLayerTree::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127345)

Комментарий исходника

```
Gets the status text to display at the bottom of the tree view that shows the number of actors filtered and selected
```

<a id="sym-127424"></a>

## SCompositePanelLayerTree::GetFilterStatusTextColor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 167 · prototype

```
FSlateColor SCompositePanelLayerTree::GetFilterStatusTextColor() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127346)

Комментарий исходника

```
Gets the color of the filter status text
```

<a id="sym-127425"></a>

## SCompositePanelLayerTree::CreateTreeContextMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 170 · prototype

```
TSharedPtr<SWidget> SCompositePanelLayerTree::CreateTreeContextMenu()
```

[Разбор связанной реализации](symbols-0128.md#sym-127347)

Комментарий исходника

```
Creates the right click context menu for the tree view
```

<a id="sym-127426"></a>

## SCompositePanelLayerTree::AddCompositeActor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 173 · prototype

```
void SCompositePanelLayerTree::AddCompositeActor()
```

[Разбор связанной реализации](symbols-0128.md#sym-127348)

Комментарий исходника

```
Adds a new composite actor to the level
```

<a id="sym-127427"></a>

## SCompositePanelLayerTree::OnLayerAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 176 · prototype

```
void SCompositePanelLayerTree::OnLayerAdded(const UClass * InLayerClass)
```

[Разбор связанной реализации](symbols-0128.md#sym-127350)

Комментарий исходника

```
Raised when a new layer is being added to the selected composite actor
```

<a id="sym-127428"></a>

## SCompositePanelLayerTree::OnCompositeActorActivated

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 179 · prototype

```
void SCompositePanelLayerTree::OnCompositeActorActivated(const TStrongObjectPtr<ACompositeActor> & CompositeActor)
```

[Разбор связанной реализации](symbols-0128.md#sym-127351)

Комментарий исходника

```
Raised when a composite actor is made the composite actor
```

<a id="sym-127429"></a>

## SCompositePanelLayerTree::OnLayerSoloToggled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 182 · prototype

```
FReply SCompositePanelLayerTree::OnLayerSoloToggled(const FCompositeActorTreeItemPtr & InLayerTreeItem)
```

[Разбор связанной реализации](symbols-0128.md#sym-127352)

Комментарий исходника

```
Raised when the Solo button has been toggled on the specified layer tree item
```

<a id="sym-127430"></a>

## SCompositePanelLayerTree::OnLayerMoved

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 185 · prototype

```
void SCompositePanelLayerTree::OnLayerMoved(const FCompositeActorTreeItemPtr & InTreeItem,int32 InDestIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127353)

Комментарий исходника

```
Raised when a layer has been moved via a drag drop operation to the specified destination index
```

<a id="sym-127431"></a>

## SCompositePanelLayerTree::OnActorAddedToLevel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 188 · prototype

```
void SCompositePanelLayerTree::OnActorAddedToLevel(AActor * Actor)
```

[Разбор связанной реализации](symbols-0128.md#sym-127354)

Комментарий исходника

```
Callbacks for any editor events that may necessitate updating the composite actors being displayed in the tree view
```

<a id="sym-127432"></a>

## SCompositePanelLayerTree::OnLevelActorListChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 189 · prototype

```
void SCompositePanelLayerTree::OnLevelActorListChanged()
```

[Разбор связанной реализации](symbols-0128.md#sym-127355)

<a id="sym-127433"></a>

## SCompositePanelLayerTree::OnActorRemovedFromLevel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 190 · prototype

```
void SCompositePanelLayerTree::OnActorRemovedFromLevel(AActor * Actor)
```

[Разбор связанной реализации](symbols-0128.md#sym-127356)

<a id="sym-127434"></a>

## SCompositePanelLayerTree::OnMapChange

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 191 · prototype

```
void SCompositePanelLayerTree::OnMapChange(uint32 MapFlags)
```

[Разбор связанной реализации](symbols-0128.md#sym-127357)

<a id="sym-127435"></a>

## SCompositePanelLayerTree::OnNewCurrentLevel

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 192 · prototype

```
void SCompositePanelLayerTree::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-0128.md#sym-127358)

<a id="sym-127436"></a>

## SCompositePanelLayerTree::OnLevelAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 193 · prototype

```
void SCompositePanelLayerTree::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0128.md#sym-127359)

<a id="sym-127437"></a>

## SCompositePanelLayerTree::OnLevelRemoved

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 194 · prototype

```
void SCompositePanelLayerTree::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0128.md#sym-127360)

<a id="sym-127438"></a>

## SCompositePanelLayerTree::OnObjectReplaced

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 195 · prototype

```
void SCompositePanelLayerTree::OnObjectReplaced(const TMap<UObject *,UObject * > & Tuples)
```

[Разбор связанной реализации](symbols-0128.md#sym-127361)

<a id="sym-127439"></a>

## SCompositePanelLayerTree::OnObjectPropertyChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 196 · prototype

```
void SCompositePanelLayerTree::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0128.md#sym-127362)

<a id="sym-127440"></a>

## SCompositePanelLayerTree::CopySelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 199 · prototype

```
void SCompositePanelLayerTree::CopySelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127363)

Комментарий исходника

```
Generic command callbacks to handle copy, cut, paste, delete, and rename
```

<a id="sym-127441"></a>

## SCompositePanelLayerTree::CanCopySelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 200 · prototype

```
bool SCompositePanelLayerTree::CanCopySelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127364)

<a id="sym-127442"></a>

## SCompositePanelLayerTree::CutSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 201 · prototype

```
void SCompositePanelLayerTree::CutSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127366)

<a id="sym-127443"></a>

## SCompositePanelLayerTree::CanCutSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 202 · prototype

```
bool SCompositePanelLayerTree::CanCutSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127367)

<a id="sym-127444"></a>

## SCompositePanelLayerTree::PasteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 203 · prototype

```
void SCompositePanelLayerTree::PasteSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127371)

<a id="sym-127445"></a>

## SCompositePanelLayerTree::CanPasteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 204 · prototype

```
bool SCompositePanelLayerTree::CanPasteSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127372)

<a id="sym-127446"></a>

## SCompositePanelLayerTree::DuplicateSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 205 · prototype

```
void SCompositePanelLayerTree::DuplicateSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127374)

<a id="sym-127447"></a>

## SCompositePanelLayerTree::CanDuplicateSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 206 · prototype

```
bool SCompositePanelLayerTree::CanDuplicateSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127375)

<a id="sym-127448"></a>

## SCompositePanelLayerTree::DeleteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 207 · prototype

```
void SCompositePanelLayerTree::DeleteSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127376)

<a id="sym-127449"></a>

## SCompositePanelLayerTree::CanDeleteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 208 · prototype

```
bool SCompositePanelLayerTree::CanDeleteSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127378)

<a id="sym-127450"></a>

## SCompositePanelLayerTree::RenameSelectedItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 209 · prototype

```
void SCompositePanelLayerTree::RenameSelectedItem()
```

[Разбор связанной реализации](symbols-0128.md#sym-127379)

<a id="sym-127451"></a>

## SCompositePanelLayerTree::CanRenameSelectedItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 210 · prototype

```
bool SCompositePanelLayerTree::CanRenameSelectedItem()
```

[Разбор связанной реализации](symbols-0128.md#sym-127380)

<a id="sym-127452"></a>

## SCompositePanelLayerTree::EnableSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 211 · prototype

```
void SCompositePanelLayerTree::EnableSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127381)

<a id="sym-127453"></a>

## SCompositePanelLayerTree::CanEnableSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePanelLayerTree.h, строка 212 · prototype

```
bool SCompositePanelLayerTree::CanEnableSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127382)

<a id="sym-127454"></a>

## SCompositePassesFilterBar::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 52 · function

```
SCompositePassesFilterBar::SLATE_BEGIN_ARGS(SCompositePassesFilterBar)
```

AST · строки 52–53

```
53 Пустое тело функции.
```

<a id="sym-127455"></a>

## SCompositePassesFilterBar::SLATE_EVENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 54 · function

```
SCompositePassesFilterBar::SLATE_EVENT(SCompositePassesFilterBar<TFilterType>::FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 54–67

```
60 Объявляет — typename SBasicFilterBar<TFilterType>::FArguments Args;
61 Записывает в Args._OnFilterChanged значение InArgs._OnFilterChanged
62 Записывает в Args._CustomFilters значение InArgs._CustomFilters
63 Записывает в Args._UseSectionsForCategories значение true
64 Записывает в Args._bPinAllFrontendFilters значение true
66 Вызывает SBasicFilterBar<TFilterType>::Construct(Args.FilterPillStyle(EFilterPillStyle::Basic))
```

<a id="sym-127456"></a>

## SCompositePassesFilterBar::MakeAddFilterMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 70 · function

```
TSharedRef<SWidget> SCompositePassesFilterBar::MakeAddFilterMenu()
```

AST · строки 70–98

```
72 Объявляет — const FName FilterMenuName = "CompositePlatePassesFilterBar.FilterMenu";
73 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
75   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
76   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
77   Записывает в Menu->bCloseSelfOnly значение true
79   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>()) { Context->PopulateFilterMenu.ExecuteIfBound(InMenu); Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu); } }))
89 Объявляет — UFilterBarContext* FilterBarContext = NewObject<UFilterBarContext>();
90 Записывает в FilterBarContext->PopulateFilterMenu значение FOnPopulateAddFilterMenu::CreateLambda([this](UToolMenu* Menu) { Super::PopulateCommonFilterSections(Menu); Super::PopulateCustomFilters(Menu); })
95 Объявляет — FToolMenuContext ToolMenuContext(FilterBarContext);
97 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, ToolMenuContext)
```

<a id="sym-127457"></a>

## SCompositePassesFilterBar::MakeAddFilterMenu::__anon3a1db1f10102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 80 · function

```
SCompositePassesFilterBar::MakeAddFilterMenu::__anon3a1db1f10102(UToolMenu* InMenu)
```

Лямбда AST · строки 80–86

```
79 Захват лямбды — []
81 Если (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>())
83   Вызывает Context->PopulateFilterMenu.ExecuteIfBound(InMenu)
84   Вызывает Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu)
```

<a id="sym-127458"></a>

## SCompositePassesFilterBar::MakeAddFilterMenu::__anon3a1db1f10202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 91 · function

```
SCompositePassesFilterBar::MakeAddFilterMenu::__anon3a1db1f10202(UToolMenu* Menu)
```

Лямбда AST · строки 91–94

```
90 Захват лямбды — [this]
92 Вызывает Super::PopulateCommonFilterSections(Menu)
93 Вызывает Super::PopulateCustomFilters(Menu)
```

<a id="sym-127459"></a>

## FCompositePassTreeFilter::FCompositePassTreeFilter

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 108 · function

```
FCompositePassTreeFilter::FCompositePassTreeFilter(const TSharedPtr<FFilterCategory> & InCategory,const FString & InName,const FText & DisplayName,const FOnItemFiltered & InFilterDelegate)
```

AST · строки 108–113

```
112 Инициализирует — : FGenericFilter<TSharedPtr<SCompositePassTree::FPassTreeItem>>(InCategory, InName, DisplayName, InFilterDelegate)
113 Пустое тело функции.
```

<a id="sym-127460"></a>

## FCompositePassTreeFilter::ActivateFilter

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 116 · function

```
void FCompositePassTreeFilter::ActivateFilter()
```

AST · строки 116–120

```
118 Объявляет — TGuardValue<bool> Guard(bStateChangeGuard, true);
119 Вызывает SetActive(true)
```

<a id="sym-127461"></a>

## FCompositePassTreeFilter::DeactivateFilter

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 123 · function

```
void FCompositePassTreeFilter::DeactivateFilter()
```

AST · строки 123–127

```
125 Объявляет — TGuardValue<bool> Guard(bStateChangeGuard, true);
126 Вызывает SetActive(false)
```

<a id="sym-127462"></a>

## FCompositePassTreeFilter::ActiveStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 130 · function

```
void FCompositePassTreeFilter::ActiveStateChanged(bool bActive)
```

AST · строки 130–138

```
132 Если (bStateChangeGuard)
134   Завершает вызов без значения
137 Вызывает OnActiveStateChanged.ExecuteIfBound(bActive)
```

<a id="sym-127463"></a>

## SCompositePassTreeToolbar::DECLARE_DELEGATE_OneParam

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 154 · prototype

```
FOnFilterChanged SCompositePassTreeToolbar::DECLARE_DELEGATE_OneParam(FOnPassAdded,const UClass *)
```

Явное объявление · строки 154–154

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPassAdded,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-127464"></a>

## SCompositePassTreeToolbar::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 157 · function

```
SCompositePassTreeToolbar::SLATE_BEGIN_ARGS(SCompositePassTreeToolbar)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-127465"></a>

## SCompositePassTreeToolbar::SLATE_EVENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 158 · function

```
SCompositePassTreeToolbar::SLATE_EVENT(FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 158–221

```
165 Записывает в PassListOwner значение InPassListOwner
166 Записывает в OnFilterChanged значение InArgs._OnFilterChanged
167 Записывает в OnPassAdded значение InArgs._OnPassAdded
168 Записывает в OnFilterNewPassType значение InArgs._OnFilterNewPassType
170 Объявляет — TArray<TSharedRef<FFilterBase<FFilterType>>> AllFilters;
171 Вызывает InitializeFilters(AllFilters)
173 Записывает в FilterBar значение SNew(SCompositePassesFilterBar<FFilterType>) .CustomFilters(AllFilters) .OnFilterChanged(this, &SCompositePassTreeToolbar::FilterChanged)
177 Если (AllPassesFilter.IsValid())
179   Вызывает AllPassesFilter->SetActive(true)
182 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SActionButton) .ActionButtonType(EActionButtonType::Simple) .Icon(FAppStyle::GetBrush("Icons.PlusCircle")) .ToolTipText(LOCTEXT("AddPassButtonToolTip", "Add a new pass to the selected list of passes")) .OnGetMenuContent(this, &SCompositePassTreeToolbar::GetAddPassMenuContent) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(TextFilterSearchBox, SFilterSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search for specific passes")) .OnTextChanged_Lambda([this](const FText& InText) { TreeTextFilter->SetRawFilterText(InText); }) ] ] +SVerticalBox::Slot() .AutoHeight() [ FilterBar.ToSharedRef() ] ]
```

<a id="sym-127466"></a>

## SCompositePassTreeToolbar::SLATE_EVENT::__anon3a1db1f10302

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 209 · function

```
SCompositePassTreeToolbar::SLATE_EVENT::__anon3a1db1f10302(const FText& InText)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [this]
210 Вызывает TreeTextFilter->SetRawFilterText(InText)
```

<a id="sym-127467"></a>

## SCompositePassTreeToolbar::ItemPassesFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 223 · function

```
bool SCompositePassTreeToolbar::ItemPassesFilters(const FFilterType & InItem) const
```

AST · строки 223–247

```
226 Объявляет — auto PassesAnyFilterBarFilter = [this](const FFilterType& InItem) { TSharedPtr<TFilterCollection<FFilterType>> FilterCollection = FilterBar->GetAllActiveFilters(); const int32 NumFilters = FilterCollection->Num(); if (NumFilters == 0) { return true; } for (const TSharedPtr<IFilter<FFilterType>>& Filter : *FilterCollection.Get()) { if (Filter->PassesFilter(InItem)) { return true; } } return false; };
246 Возвращает TreeTextFilter->PassesFilter(InItem) && PassesAnyFilterBarFilter(InItem)
```

<a id="sym-127468"></a>

## SCompositePassTreeToolbar::ItemPassesFilters::__anon3a1db1f10402

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 227 · function

```
SCompositePassTreeToolbar::ItemPassesFilters::__anon3a1db1f10402(const FFilterType& InItem)
```

Лямбда AST · строки 227–244

```
226 Захват лямбды — [this]
228 Объявляет — TSharedPtr<TFilterCollection<FFilterType>> FilterCollection = FilterBar->GetAllActiveFilters();
229 Объявляет — const int32 NumFilters = FilterCollection->Num();
230 Если (NumFilters == 0)
232   Возвращает true
235 Перебор — for (const TSharedPtr<IFilter<FFilterType>>& Filter : *FilterCollection.Get())
237   Если (Filter->PassesFilter(InItem))
239     Возвращает true
243 Возвращает false
```

<a id="sym-127469"></a>

## SCompositePassTreeToolbar::GetActiveGroupFilterIndex

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 250 · function

```
int32 SCompositePassTreeToolbar::GetActiveGroupFilterIndex() const
```

AST · строки 250–261

```
252 Цикл — for (int32 Index = 0; Index < GroupFilters.Num(); ++Index)
254   Если (GroupFilters[Index].IsValid() && GroupFilters[Index]->IsActive())
256     Возвращает Index
260 Возвращает INDEX_NONE
```

<a id="sym-127470"></a>

## SCompositePassTreeToolbar::ClearFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 263 · function

```
void SCompositePassTreeToolbar::ClearFilters()
```

AST · строки 263–280

```
266 Объявляет — TGuardValue<bool> FilterChangedGuard(bFilterChangedGuard, true);
267 Перебор — for (const TSharedPtr<FCompositePassTreeFilter>& Filter : GroupFilters)
269   Вызывает Filter->DeactivateFilter()
272 Если (AllPassesFilter.IsValid())
274   Вызывает AllPassesFilter->ActivateFilter()
277 Вызывает TextFilterSearchBox->SetText(FText::GetEmpty())
279 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-127471"></a>

## SCompositePassTreeToolbar::InitializeFilters

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 284 · function

```
void SCompositePassTreeToolbar::InitializeFilters(TArray<TSharedRef<FFilterBase<FFilterType>>> & OutAllFilters)
```

AST · строки 284–354

```
286 Объявляет — TSharedPtr<FFilterCategory> BasicFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("BasicFiltersCategory", "Basic"), FText::GetEmpty());
288 Объявляет — const int32 NumGroups = PassListOwner.IsValid() ? PassListOwner->GetNumGroups() : 0;
289 Цикл — for (int32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
291   Объявляет — ICompositePassListOwner::FGroupFilterConfig FilterConfig = PassListOwner->GetGroupFilterConfig(GroupIndex);
292   Объявляет — TSharedPtr<FCompositePassTreeFilter> PassTypeFilter = MakeShared<FCompositePassTreeFilter>( BasicFiltersCategory, FilterConfig.FilterName, FilterConfig.DisplayName, FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([GroupIndex](FFilterType InItem) { if (!InItem.IsValid()) { return false; } return InItem->GroupIndex == GroupIndex; }));
306   Вызывает PassTypeFilter->SetToolTipText(FilterConfig.ToolTip)
307   Вызывает PassTypeFilter->OnActiveStateChanged.BindSP(this, &SCompositePassTreeToolbar::OnGroupFilterStateChanged, GroupIndex)
309   Вызывает GroupFilters.Add(PassTypeFilter)
310   Вызывает OutAllFilters.Add(PassTypeFilter.ToSharedRef())
313 Если (NumGroups > 0)
315   Записывает в AllPassesFilter значение MakeShared<FCompositePassTreeFilter>( BasicFiltersCategory, TEXT("AllPassesFilter"), LOCTEXT("AllPassesFilterName", "All Passes"), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([](FFilterType InItem) { return true; }))
324   Вызывает AllPassesFilter->SetToolTipText(LOCTEXT("AllPassesFilterToolTip", "Show all passes"))
325   Вызывает AllPassesFilter->OnActiveStateChanged.BindSP(this, &SCompositePassTreeToolbar::OnAllPassesFilterStateChanged)
327   Вызывает OutAllFilters.Add(AllPassesFilter.ToSharedRef())
330 Записывает в TreeTextFilter значение MakeShared<FTreeFilter>(FTreeFilter::FItemToStringArray::CreateLambda([](const FFilterType& InItem, TArray<FString>& OutStrings) { if (InItem.IsValid()) { if (InItem->HasValidPassIndex()) { if (UCompositePassBase* Pass = InItem->GetPass()) { OutStrings.Add(Pass->GetClass()->GetDisplayNameText().ToString()); } else { OutStrings.Add(TEXT("None")); } } const FString GroupFilterString = InItem->GetGroupFilterString(); if (!GroupFilterString.IsEmpty()) { OutStrings.Add(GroupFilterString); } } }))
353 Вызывает TreeTextFilter->OnChanged().AddSP(this, &SCompositePassTreeToolbar::FilterChanged)
```

<a id="sym-127472"></a>

## SCompositePassTreeToolbar::InitializeFilters::__anon3a1db1f10502

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 297 · function

```
SCompositePassTreeToolbar::InitializeFilters::__anon3a1db1f10502(FFilterType InItem)
```

Лямбда AST · строки 297–304

```
296 Захват лямбды — [GroupIndex]
298 Если (!InItem.IsValid())
300   Возвращает false
303 Возвращает InItem->GroupIndex == GroupIndex
```

<a id="sym-127473"></a>

## SCompositePassTreeToolbar::InitializeFilters::__anon3a1db1f10602

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 320 · function

```
SCompositePassTreeToolbar::InitializeFilters::__anon3a1db1f10602(FFilterType InItem)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — []
321 Возвращает true
```

<a id="sym-127474"></a>

## SCompositePassTreeToolbar::InitializeFilters::__anon3a1db1f10702

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 331 · function

```
SCompositePassTreeToolbar::InitializeFilters::__anon3a1db1f10702(const FFilterType& InItem, TArray<FString>& OutStrings)
```

Лямбда AST · строки 331–352

```
330 Захват лямбды — []
332 Если (InItem.IsValid())
334   Если (InItem->HasValidPassIndex())
336     Если (UCompositePassBase* Pass = InItem->GetPass())
338       Вызывает OutStrings.Add(Pass->GetClass()->GetDisplayNameText().ToString())
340     Иначе
342       Вызывает OutStrings.Add(TEXT("None"))
346   Объявляет — const FString GroupFilterString = InItem->GetGroupFilterString();
347   Если (!GroupFilterString.IsEmpty())
349     Вызывает OutStrings.Add(GroupFilterString)
```

<a id="sym-127475"></a>

## SCompositePassTreeToolbar::GetAddPassMenuContent

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 356 · function

```
TSharedRef<SWidget> SCompositePassTreeToolbar::GetAddPassMenuContent()
```

AST · строки 356–453

```
358 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
359 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuAfterSelection, nullptr);
361 Объявляет — TArray<UClass*> BasePassTypes;
362 Объявляет — const bool bRecursive = false;
363 Вызывает GetDerivedClasses(UCompositePassBase::StaticClass(), BasePassTypes, bRecursive)
365 Объявляет — auto ShouldSkipClass = [](const UClass* InClass) { constexpr EClassFlags InvalidClassFlags = CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract; return InClass->HasAnyClassFlags(InvalidClassFlags) || InClass->IsChildOf(UCompositeLayerBase::StaticClass()) || InClass->GetName().StartsWith(TEXT("SKEL_")) || InClass->GetName().StartsWith(TEXT("REINST_")); };
375 Объявляет — static TMap<UClass*, FText> SortNameOverrides = { // Ultimatte masking pass should display just below regular masking pass in sort order, so override its sort name to "Masking|Ultimatte Masking" { UCompositePassUltimatteMasking::StaticClass(), FText::Format(FText::FromString(TEXT("{0}|{1}")), UCompositePassMasking::StaticClass()->GetDisplayNameText(), UCompositePassUltimatteMasking::StaticClass()->GetDisplayNameText()) } };
385 Вызывает BasePassTypes.Sort([](const UClass& InClassA, const UClass& InClassB) { FText ADisplayName = SortNameOverrides.Contains(&InClassA) ? SortNameOverrides[&InClassA] : InClassA.GetDisplayNameText(); FText BDisplayName = SortNameOverrides.Contains(&InClassB) ? SortNameOverrides[&InClassB] : InClassB.GetDisplayNameText(); return ADisplayName.CompareToCaseIgnored(BDisplayName) < 0; })
394 Перебор — for (const UClass* BasePassType : BasePassTypes)
396   Если (ShouldSkipClass(BasePassType))
398     Переходит к следующей итерации — continue;
401   Если (OnFilterNewPassType.IsBound())
403     Если (OnFilterNewPassType.Execute(BasePassType))
405       Переходит к следующей итерации — continue;
409   Вызывает MenuBuilder.AddMenuEntry( BasePassType->GetDisplayNameText(), BasePassType->GetToolTipText(), FSlateIconFinder::FindIconForClass(BasePassType), FUIAction(FExecuteAction::CreateSP(this, &SCompositePassTreeToolbar::AddPass, BasePassType)))
417 Объявляет — bool bHasAddedSeparator = false;
418 Перебор — for (const UClass* BaseLayerType : BasePassTypes)
420   Объявляет — TArray<UClass*> ChildLayerTypes;
421   Вызывает GetDerivedClasses(BaseLayerType, ChildLayerTypes)
423   Перебор — for (const UClass* ChildLayerType : ChildLayerTypes)
425     Если (ShouldSkipClass(ChildLayerType))
427       Переходит к следующей итерации — continue;
430     Если (OnFilterNewPassType.IsBound())
432       Если (OnFilterNewPassType.Execute(ChildLayerType))
434         Переходит к следующей итерации — continue;
438     Если (!bHasAddedSeparator)
440       Вызывает MenuBuilder.AddSeparator()
441       Записывает в bHasAddedSeparator значение true
444     Вызывает MenuBuilder.AddMenuEntry( ChildLayerType->GetDisplayNameText(), ChildLayerType->GetToolTipText(), FSlateIconFinder::FindIconForClass(ChildLayerType), FUIAction(FExecuteAction::CreateSP(this, &SCompositePassTreeToolbar::AddPass, ChildLayerType)))
452 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-127476"></a>

## SCompositePassTreeToolbar::GetAddPassMenuContent::__anon3a1db1f10802

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 366 · function

```
SCompositePassTreeToolbar::GetAddPassMenuContent::__anon3a1db1f10802(const UClass* InClass)
```

Лямбда AST · строки 366–372

```
365 Захват лямбды — []
367 Объявляет — constexpr EClassFlags InvalidClassFlags = CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract;
368 Возвращает InClass->HasAnyClassFlags(InvalidClassFlags) || InClass->IsChildOf(UCompositeLayerBase::StaticClass()) || InClass->GetName().StartsWith(TEXT("SKEL_")) || InClass->GetName().StartsWith(TEXT("REINST_"))
```

<a id="sym-127477"></a>

## SCompositePassTreeToolbar::GetAddPassMenuContent::__anon3a1db1f10902

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 386 · function

```
SCompositePassTreeToolbar::GetAddPassMenuContent::__anon3a1db1f10902(const UClass& InClassA, const UClass& InClassB)
```

Лямбда AST · строки 386–391

```
385 Захват лямбды — []
387 Объявляет — FText ADisplayName = SortNameOverrides.Contains(&InClassA) ? SortNameOverrides[&InClassA] : InClassA.GetDisplayNameText();
388 Объявляет — FText BDisplayName = SortNameOverrides.Contains(&InClassB) ? SortNameOverrides[&InClassB] : InClassB.GetDisplayNameText();
390 Возвращает ADisplayName.CompareToCaseIgnored(BDisplayName) < 0
```

<a id="sym-127478"></a>

## SCompositePassTreeToolbar::AddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 455 · function

```
void SCompositePassTreeToolbar::AddPass(const UClass * InPassClass)
```

Передаёт управление OnPassAdded.ExecuteIfBound с аргументами InPassClass. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает OnPassAdded.ExecuteIfBound(InPassClass)
```

<a id="sym-127479"></a>

## SCompositePassTreeToolbar::OnGroupFilterStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 460 · function

```
void SCompositePassTreeToolbar::OnGroupFilterStateChanged(bool bActive,int32 GroupIndex)
```

AST · строки 460–484

```
462 Если (bActive)
464   Цикл — for (int32 Index = 0; Index < GroupFilters.Num(); ++Index)
466     Если (Index != GroupIndex && GroupFilters[Index]->IsActive())
468       Вызывает GroupFilters[Index]->SetActive(false)
472   Если (AllPassesFilter.IsValid() && AllPassesFilter->IsActive())
474     Вызывает AllPassesFilter->DeactivateFilter()
477 Иначе
479   Если (AllPassesFilter.IsValid() && !AllPassesFilter->IsActive())
481     Вызывает AllPassesFilter->ActivateFilter()
```

<a id="sym-127480"></a>

## SCompositePassTreeToolbar::OnAllPassesFilterStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 486 · function

```
void SCompositePassTreeToolbar::OnAllPassesFilterStateChanged(bool bActive)
```

AST · строки 486–508

```
488 Если (bActive)
490   Перебор — for (TSharedPtr<FCompositePassTreeFilter>& Filter : GroupFilters)
492     Если (Filter->IsActive())
494       Вызывает Filter->DeactivateFilter()
498 Иначе
500   Если (!GroupFilters.IsEmpty())
502     Если (!GroupFilters[0]->IsActive())
504       Вызывает GroupFilters[0]->ActivateFilter()
```

<a id="sym-127481"></a>

## SCompositePassTreeToolbar::FilterChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 510 · function

```
void SCompositePassTreeToolbar::FilterChanged()
```

AST · строки 510–518

```
512 Если (bFilterChangedGuard)
514   Завершает вызов без значения
517 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-127482"></a>

## SCompositePassTreeItemRow::FPassDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 552 · function

```
SCompositePassTreeItemRow::FPassDragDropOp::DRAG_DROP_OPERATOR_TYPE(FCompositeLayerDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 552–560

```
556 Объявляет — TSharedRef<FPassDragDropOp> Operation = MakeShared<FPassDragDropOp>();
557 Записывает в Operation->DraggedItem значение InDraggedItem
558 Вызывает Operation->Construct()
559 Возвращает Operation
```

<a id="sym-127483"></a>

## SCompositePassTreeItemRow::FPassDragDropOp::Construct

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 562 · function

```
void SCompositePassTreeItemRow::FPassDragDropOp::Construct()
```

AST · строки 562–575

```
564 Если (FTreeItemPtr PinnedItem = DraggedItem.Pin())
566   Если (UCompositePassBase* Pass = PinnedItem->GetPass())
568     Объявляет — const FText PassName = Pass->GetClass()->GetDisplayNameText();
569     Объявляет — const FSlateBrush* PassIcon = FSlateIconFinder::FindIconForClass(Pass->GetClass()).GetIcon();
570     Вызывает SetToolTip(PassName, PassIcon)
574 Вызывает FDecoratedDragDropOp::Construct()
```

<a id="sym-127484"></a>

## SCompositePassTreeItemRow::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 581 · function

```
SCompositePassTreeItemRow::SLATE_BEGIN_ARGS(SCompositePassTreeItemRow)
```

AST · строки 581–581

```
581 Пустое тело функции.
```

<a id="sym-127485"></a>

## SCompositePassTreeItemRow::SLATE_EVENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 582 · function

```
SCompositePassTreeItemRow::SLATE_EVENT(FOnPassMoved,OnPassMoved)
```

Границы Ctags · строки 582–597

```
587 Записывает в TreeItem значение InTreeItem
588 Записывает в OnPassMoved значение InArgs._OnPassMoved
590 Объявляет — STableRow<FTreeItemPtr>::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")) .OnDragDetected(this, &SCompositePassTreeItemRow::HandleDragDetected) .OnCanAcceptDrop(this, &SCompositePassTreeItemRow::HandleCanAcceptDrop) .OnAcceptDrop(this, &SCompositePassTreeItemRow::HandleAcceptDrop);
596 Вызывает SMultiColumnTableRow::Construct(Args, InOwnerTable)
```

<a id="sym-127486"></a>

## SCompositePassTreeItemRow::RequestRename

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 600 · function

```
void SCompositePassTreeItemRow::RequestRename()
```

AST · строки 600–606

```
602 Если (NameTextBlock.IsValid())
604   Вызывает NameTextBlock->EnterEditingMode()
```

<a id="sym-127487"></a>

## SCompositePassTreeItemRow::GenerateWidgetForColumn

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 609 · function

```
TSharedRef<SWidget> SCompositePassTreeItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 609–673

```
611 Если (InColumnName == CompositePassTree::PassTreeColumn_Enabled)
613   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Center) .Padding(3.5f, 0.0f) [ SNew(SCheckBox) .IsChecked(this, &SCompositePassTreeItemRow::IsItemEnabled) .OnCheckStateChanged(this, &SCompositePassTreeItemRow::OnIsItemEnabledChanged) .IsEnabled(this, &SCompositePassTreeItemRow::CanToggleEnabled) ]
624 Если (InColumnName == CompositePassTree::PassTreeColumn_Name)
626   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(12) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 1.0f, 6.0f, 1.0f) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage).Image(this, &SCompositePassTreeItemRow::GetItemIcon) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(NameTextBlock, SInlineEditableTextBlock) .Text(this, &SCompositePassTreeItemRow::GetItemName) .ToolTipText(this, &SCompositePassTreeItemRow::GetItemToolTip) .OnTextCommitted(this, &SCompositePassTreeItemRow::SetItemName) .IsReadOnly(this, &SCompositePassTreeItemRow::IsItemNameReadOnly) .IsSelected(FIsSelected::CreateSP(this, &SCompositePassTreeItemRow::IsSelectedExclusively)) ]
660 Если (InColumnName == CompositePassTree::PassTreeColumn_Type)
662   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(4.5f, 0.0f) [ SNew(STextBlock) .Text(this, &SCompositePassTreeItemRow::GetItemType) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
672 Возвращает SNullWidget::NullWidget
```

<a id="sym-127488"></a>

## SCompositePassTreeItemRow::IsItemEnabled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 676 · function

```
ECheckBoxState SCompositePassTreeItemRow::IsItemEnabled() const
```

AST · строки 676–724

```
678 Если (!TreeItem->HasValidOwner())
680   Возвращает ECheckBoxState::Unchecked
683 Если (TreeItem->HasValidPassIndex())
685   Если (UCompositePassBase* Pass = TreeItem->GetPass())
687     Возвращает Pass->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
691   Возвращает ECheckBoxState::Unchecked
696 Объявляет — bool bAnyEnabled = false;
697 Объявляет — bool bAnyDisabled = false;
698 Перебор — for (const FTreeItemPtr& ChildTreeItem : TreeItem->Children)
700   Если (!ChildTreeItem.IsValid() || !ChildTreeItem->HasValidOwner() || !ChildTreeItem->HasValidPassIndex())
702     Переходит к следующей итерации — continue;
705   Если (UCompositePassBase* Pass = ChildTreeItem->GetPass())
707     Если (Pass->GetIsEnabled())
709       Записывает в bAnyEnabled значение true
711     Иначе
713       Записывает в bAnyDisabled значение true
718 Если (bAnyEnabled)
720   Возвращает bAnyDisabled ? ECheckBoxState::Undetermined : ECheckBoxState::Checked
723 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-127489"></a>

## SCompositePassTreeItemRow::CanToggleEnabled

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 727 · function

```
bool SCompositePassTreeItemRow::CanToggleEnabled() const
```

AST · строки 727–742

```
729 Если (!TreeItem->HasValidOwner())
731   Возвращает false
735 Если (TreeItem->HasValidPassIndex())
737   Возвращает true
741 Возвращает !TreeItem->Children.IsEmpty()
```

<a id="sym-127490"></a>

## SCompositePassTreeItemRow::OnIsItemEnabledChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 745 · function

```
void SCompositePassTreeItemRow::OnIsItemEnabledChanged(ECheckBoxState InCheckBoxState)
```

AST · строки 745–782

```
747 Если (!TreeItem->HasValidOwner())
749   Завершает вызов без значения
752 Если (TreeItem->HasValidPassIndex())
754   Если (UCompositePassBase* Pass = TreeItem->GetPass())
756     Объявляет — FScopedTransaction SetEnabledTransaction(LOCTEXT("SetEnabledTransaction", "Set Enabled"));
757     Вызывает Pass->Modify()
759     Вызывает Pass->SetIsEnabled(InCheckBoxState == ECheckBoxState::Checked)
760     Завершает вызов без значения
764   Завершает вызов без значения
768 Объявляет — FScopedTransaction SetAllEnabledTransaction(LOCTEXT("SetAllEnabledTransaction", "Set All Enabled"));
769 Перебор — for (const FTreeItemPtr& ChildTreeItem : TreeItem->Children)
771   Если (!ChildTreeItem.IsValid() || !ChildTreeItem->HasValidOwner() || !ChildTreeItem->HasValidPassIndex())
773     Переходит к следующей итерации — continue;
776   Если (UCompositePassBase* Pass = ChildTreeItem->GetPass())
778     Вызывает Pass->Modify()
779     Вызывает Pass->SetIsEnabled(InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-127491"></a>

## SCompositePassTreeItemRow::GetItemIcon

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 785 · function

```
const FSlateBrush * SCompositePassTreeItemRow::GetItemIcon() const
```

AST · строки 785–805

```
787 Если (!TreeItem->HasValidOwner())
789   Возвращает nullptr
792 Если (TreeItem->HasValidPassIndex())
794   Если (UCompositePassBase* Pass = TreeItem->GetPass())
796     Возвращает FSlateIconFinder::FindIconForClass(Pass->GetClass()).GetIcon()
800   Возвращает nullptr
804 Возвращает TreeItem->GetGroupIcon()
```

<a id="sym-127492"></a>

## SCompositePassTreeItemRow::GetItemName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 808 · function

```
FText SCompositePassTreeItemRow::GetItemName() const
```

AST · строки 808–828

```
810 Если (!TreeItem->HasValidOwner())
812   Возвращает FText::GetEmpty()
815 Если (TreeItem->HasValidPassIndex())
817   Если (UCompositePassBase* Pass = TreeItem->GetPass())
819     Возвращает FText::FromString(Pass->GetDisplayName())
823   Возвращает LOCTEXT("PassNotSetLabel", "Pass not set")
827 Возвращает TreeItem->GetGroupDisplayName()
```

<a id="sym-127493"></a>

## SCompositePassTreeItemRow::GetItemToolTip

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 831 · function

```
FText SCompositePassTreeItemRow::GetItemToolTip() const
```

AST · строки 831–842

```
833 Если (TreeItem.IsValid() && TreeItem->HasValidOwner() && TreeItem->HasValidPassIndex())
835   Если (const UCompositePassBase* Pass = TreeItem->GetPass())
837     Возвращает Pass->GetClass()->GetToolTipText()
841 Возвращает FText::GetEmpty()
```

<a id="sym-127494"></a>

## SCompositePassTreeItemRow::SetItemName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 845 · function

```
void SCompositePassTreeItemRow::SetItemName(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 845–862

```
847 Если (!TreeItem->HasValidOwner())
849   Завершает вызов без значения
852 Если (TreeItem->HasValidPassIndex())
854   Если (UCompositePassBase* Pass = TreeItem->GetPass())
856     Объявляет — FScopedTransaction SetPassNameTransaction(LOCTEXT("SetPassNameTransaction", "Set Name"));
857     Вызывает Pass->Modify()
859     Вызывает Pass->SetDisplayName(InNewText.ToString())
```

<a id="sym-127495"></a>

## SCompositePassTreeItemRow::IsItemNameReadOnly

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 865 · function

```
bool SCompositePassTreeItemRow::IsItemNameReadOnly() const
```

AST · строки 865–881

```
867 Если (!TreeItem->HasValidOwner())
869   Возвращает true
872 Если (TreeItem->HasValidPassIndex())
874   Если (UCompositePassBase* Pass = TreeItem->GetPass())
876     Возвращает false
880 Возвращает true
```

<a id="sym-127496"></a>

## SCompositePassTreeItemRow::GetItemType

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 884 · function

```
FText SCompositePassTreeItemRow::GetItemType() const
```

AST · строки 884–903

```
886 Если (!TreeItem->HasValidOwner())
888   Возвращает FText::GetEmpty()
891 Если (TreeItem->HasValidPassIndex())
893   Если (UCompositePassBase* Pass = TreeItem->GetPass())
895     Возвращает Pass->GetClass()->GetDisplayNameText()
899   Возвращает LOCTEXT("NoneTypeLabel", "None")
902 Возвращает FText::GetEmpty()
```

<a id="sym-127497"></a>

## SCompositePassTreeItemRow::HandleDragDetected

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 906 · function

```
FReply SCompositePassTreeItemRow::HandleDragDetected(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 906–925

```
908 Если (!TreeItem->HasValidOwner())
910   Возвращает FReply::Unhandled()
913 Если (!TreeItem->HasValidPassIndex())
915   Возвращает FReply::Unhandled()
918 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
920   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = FPassDragDropOp::New(TreeItem);
921   Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
924 Возвращает FReply::Unhandled()
```

<a id="sym-127498"></a>

## SCompositePassTreeItemRow::HandleCanAcceptDrop

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 928 · function

```
TOptional<EItemDropZone> SCompositePassTreeItemRow::HandleCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,FTreeItemPtr InTreeItem)
```

AST · строки 928–958

```
930 Объявляет — TSharedPtr<FPassDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FPassDragDropOp>();
932 Если (!DragDropOp.IsValid() || !DragDropOp->DraggedItem.IsValid())
934   Возвращает TOptional<EItemDropZone>()
937 Объявляет — FTreeItemPtr DraggedItem = DragDropOp->DraggedItem.Pin();
938 Если (DraggedItem->HasValidOwner() && InTreeItem->HasValidOwner())
940   Если (UCompositePassBase* Pass = DraggedItem->GetPass())
942     Объявляет — const int32 DestIndex = InItemDropZone == EItemDropZone::AboveItem ? InTreeItem->PassIndex: InTreeItem->PassIndex + 1;
943     Если (!InTreeItem->Owner->CanAddPass(Pass->GetClass(), InTreeItem->GroupIndex, DestIndex))
945       Возвращает TOptional<EItemDropZone>()
949   Если (!InTreeItem->HasValidPassIndex())
951     Возвращает EItemDropZone::BelowItem
954   Возвращает InItemDropZone == EItemDropZone::OntoItem ? EItemDropZone::AboveItem : InItemDropZone
957 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-127499"></a>

## SCompositePassTreeItemRow::HandleAcceptDrop

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 961 · function

```
FReply SCompositePassTreeItemRow::HandleAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,FTreeItemPtr InTreeItem)
```

AST · строки 961–986

```
963 Объявляет — TSharedPtr<FPassDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FPassDragDropOp>();
965 Если (!DragDropOp.IsValid() || !DragDropOp->DraggedItem.IsValid())
967   Возвращает FReply::Unhandled()
970 Если (OnPassMoved.IsBound())
972   Объявляет — int32 DestIndex = InItemDropZone == EItemDropZone::AboveItem ? InTreeItem->PassIndex: InTreeItem->PassIndex + 1;
976   Если (InTreeItem->PassIndex > DragDropOp->DraggedItem.Pin()->PassIndex && InTreeItem->GroupIndex == DragDropOp->DraggedItem.Pin()->GroupIndex)
978     Операция — --DestIndex
981   Вызывает OnPassMoved.Execute(DragDropOp->DraggedItem.Pin(), InTreeItem->GroupIndex, DestIndex)
982   Возвращает FReply::Handled()
985 Возвращает FReply::Unhandled()
```

<a id="sym-127500"></a>

## SCompositePassTree::FPassTreeItem::HasValidOwner

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 999 · function

```
bool SCompositePassTree::FPassTreeItem::HasValidOwner() const
```

Границы Ctags · строки 999–1002

```
1001 Возвращает Owner.IsValid() && Owner->IsObjectValid()
```

<a id="sym-127501"></a>

## SCompositePassTree::FPassTreeItem::HasValidPassIndex

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1004 · function

```
bool SCompositePassTree::FPassTreeItem::HasValidPassIndex() const
```

Границы Ctags · строки 1004–1012

```
1006 Если (!Owner.IsValid())
1008   Возвращает false
1011 Возвращает Owner->IsValidPassIndex(GroupIndex, PassIndex)
```

<a id="sym-127502"></a>

## SCompositePassTree::FPassTreeItem::GetPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1014 · function

```
UCompositePassBase * SCompositePassTree::FPassTreeItem::GetPass() const
```

Границы Ctags · строки 1014–1022

```
1016 Если (!HasValidPassIndex())
1018   Возвращает nullptr
1021 Возвращает Owner->GetPass(GroupIndex, PassIndex)
```

<a id="sym-127503"></a>

## SCompositePassTree::FPassTreeItem::GetGroupFilterString

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1024 · function

```
FString SCompositePassTree::FPassTreeItem::GetGroupFilterString() const
```

Границы Ctags · строки 1024–1032

```
1026 Если (!Owner.IsValid())
1028   Возвращает TEXT("")
1031 Возвращает Owner->GetGroupFilterString(GroupIndex)
```

<a id="sym-127504"></a>

## SCompositePassTree::FPassTreeItem::GetGroupIcon

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1034 · function

```
const FSlateBrush * SCompositePassTree::FPassTreeItem::GetGroupIcon() const
```

Границы Ctags · строки 1034–1042

```
1036 Если (!Owner.IsValid())
1038   Возвращает nullptr
1041 Возвращает Owner->GetGroupIcon(GroupIndex)
```

<a id="sym-127505"></a>

## SCompositePassTree::FPassTreeItem::GetGroupDisplayName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1044 · function

```
FText SCompositePassTree::FPassTreeItem::GetGroupDisplayName() const
```

Границы Ctags · строки 1044–1052

```
1046 Если (!Owner.IsValid())
1048   Возвращает FText::GetEmpty()
1051 Возвращает Owner->GetGroupDisplayName(GroupIndex)
```

<a id="sym-127506"></a>

## SCompositePassTree::Construct

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1054 · function

```
void SCompositePassTree::Construct(const FArguments & InArgs,const TSharedPtr<ICompositePassListOwner> & InPassListOwner)
```

AST · строки 1054–1143

```
1056 Записывает в PassListOwner значение InPassListOwner
1057 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
1058 Записывает в OnLayoutChanged значение InArgs._OnLayoutChanged
1060 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SCompositePassTree::OnObjectPropertyChanged)
1062 Записывает в CommandList значение MakeShared<FUICommandList>()
1063 Вызывает BindCommands()
1065 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f) [ SAssignNew(Toolbar, SCompositePassTreeToolbar, PassListOwner) .OnFilterChanged(this, &SCompositePassTree::OnFilterChanged) .OnPassAdded(this, &SCompositePassTree::OnPassAdded) .OnFilterNewPassType(this, &SCompositePassTree::OnFilterNewPassType) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TreeView, STreeView<FPassTreeItemPtr>) .TreeItemsSource(&FilteredPassTreeItems) .HeaderRow( SNew(SHeaderRow) +SHeaderRow::Column(CompositePassTree::PassTreeColumn_Enabled) .DefaultLabel(FText::GetEmpty()) .FixedWidth(24.0f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SCompositePassTree::GetGlobalEnabledState) .OnCheckStateChanged(this, &SCompositePassTree::OnGlobalEnabledStateChanged) .IsEnabled(this, &SCompositePassTree::HasAnyPasses) ] +SHeaderRow::Column(CompositePassTree::PassTreeColumn_Name) .FillWidth(0.55) .DefaultLabel(LOCTEXT("PassNameColumnLabel", "Pass Name")) +SHeaderRow::Column(CompositePassTree::PassTreeColumn_Type) .FillWidth(0.45) .DefaultLabel(LOCTEXT("PassTypeColumnLabel", "Pass Type")) ) .OnGenerateRow_Lambda([this](FPassTreeItemPtr InTreeItem, const TSharedRef<STableViewBase>& InOwnerTable) { return SNew(SCompositePassTreeItemRow, InOwnerTable, InTreeItem) .OnPassMoved(this, &SCompositePassTree::OnPassMoved); }) .OnGetChildren_Lambda([](FPassTreeItemPtr InTreeItem, TArray<FPassTreeItemPtr>& OutChildren) { if (InTreeItem.IsValid()) { for (FPassTreeItemPtr& Child : InTreeItem->Children) { if (Child.IsValid() && !Child->bFilteredOut) { OutChildren.Add(Child); } } } }) .OnSelectionChanged(this, &SCompositePassTree::OnPassSelectionChanged) .OnContextMenuOpening(this, &SCompositePassTree::CreateTreeContextMenu) ] +SVerticalBox::Slot() .AutoHeight() .MinHeight(24.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SCompositePassTree::GetFilterStatusText) .ColorAndOpacity(this, &SCompositePassTree::GetFilterStatusColor) ] ]
1142 Вызывает FillPassTreeItems()
```

<a id="sym-127507"></a>

## SCompositePassTree::Construct::__anon3a1db1f10a02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1110 · function

```
SCompositePassTree::Construct::__anon3a1db1f10a02(FPassTreeItemPtr InTreeItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 1110–1113

```
1109 Захват лямбды — [this]
1111 Возвращает SNew(SCompositePassTreeItemRow, InOwnerTable, InTreeItem) .OnPassMoved(this, &SCompositePassTree::OnPassMoved)
```

<a id="sym-127508"></a>

## SCompositePassTree::Construct::__anon3a1db1f10b02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1115 · function

```
SCompositePassTree::Construct::__anon3a1db1f10b02(FPassTreeItemPtr InTreeItem, TArray<FPassTreeItemPtr>& OutChildren)
```

Лямбда AST · строки 1115–1126

```
1114 Захват лямбды — []
1116 Если (InTreeItem.IsValid())
1118   Перебор — for (FPassTreeItemPtr& Child : InTreeItem->Children)
1120     Если (Child.IsValid() && !Child->bFilteredOut)
1122       Вызывает OutChildren.Add(Child)
```

<a id="sym-127509"></a>

## SCompositePassTree::~SCompositePassTree

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1145 · function

```
SCompositePassTree::~SCompositePassTree()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1145–1148

```
1147 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-127510"></a>

## SCompositePassTree::OnKeyDown

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1150 · function

```
FReply SCompositePassTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1150–1158

```
1152 Если (CommandList->ProcessCommandBindings(InKeyEvent))
1154   Возвращает FReply::Handled()
1157 Возвращает FReply::Unhandled()
```

<a id="sym-127511"></a>

## SCompositePassTree::PostUndo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1160 · function

```
void SCompositePassTree::PostUndo(bool bSuccess)
```

AST · строки 1160–1164

```
1162 Объявляет — constexpr bool bPreserveSelection = true;
1163 Вызывает FillPassTreeItems(bPreserveSelection)
```

<a id="sym-127512"></a>

## SCompositePassTree::PostRedo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1166 · function

```
void SCompositePassTree::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 1166–1169

```
1168 Вызывает PostUndo(bSuccess)
```

<a id="sym-127513"></a>

## SCompositePassTree::SelectPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1171 · function

```
void SCompositePassTree::SelectPasses(const TArray<UCompositePassBase * > & InPasses)
```

AST · строки 1171–1200

```
1173 Если (!TreeView.IsValid())
1175   Завершает вызов без значения
1178 Вызывает TreeView->ClearSelection()
1180 Перебор — for (UCompositePassBase* Pass : InPasses)
1182   Перебор — for (const FPassTreeItemPtr& TreeItem : FilteredPassTreeItems)
1184     Если (!TreeItem.IsValid())
1186       Переходит к следующей итерации — continue;
1189     Объявляет — FPassTreeItemPtr* TreeItemToSelect = TreeItem->Children.FindByPredicate([Pass](const FPassTreeItemPtr& ChildItem) { return ChildItem.IsValid() && ChildItem->HasValidPassIndex() && ChildItem->GetPass() == Pass; });
1194     Если (TreeItemToSelect)
1196       Вызывает TreeView->SetItemSelection(*TreeItemToSelect, true)
```

<a id="sym-127514"></a>

## SCompositePassTree::SelectPasses::__anon3a1db1f10c02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1190 · function

```
SCompositePassTree::SelectPasses::__anon3a1db1f10c02(const FPassTreeItemPtr& ChildItem)
```

Лямбда AST · строки 1190–1192

```
1189 Захват лямбды — [Pass]
1191 Возвращает ChildItem.IsValid() && ChildItem->HasValidPassIndex() && ChildItem->GetPass() == Pass
```

<a id="sym-127515"></a>

## SCompositePassTree::GetSelectedPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1202 · function

```
TArray<UCompositePassBase * > SCompositePassTree::GetSelectedPasses() const
```

AST · строки 1202–1224

```
1204 Объявляет — TArray<UCompositePassBase*> SelectedPasses;
1206 Если (TreeView.IsValid())
1208   Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView->GetSelectedItems();
1209   Перебор — for (const FPassTreeItemPtr& SelectedItem : SelectedItems)
1211     Если (!SelectedItem.IsValid())
1213       Переходит к следующей итерации — continue;
1216     Если (UCompositePassBase* Pass = SelectedItem->GetPass())
1218       Вызывает SelectedPasses.Add(Pass)
1223 Возвращает SelectedPasses
```

<a id="sym-127516"></a>

## SCompositePassTree::BindCommands

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1226 · function

```
void SCompositePassTree::BindCommands()
```

AST · строки 1226–1255

```
1228 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SCompositePassTree::CopySelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePassTree::CanCopySelectedItems))
1232 Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SCompositePassTree::CutSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePassTree::CanCutSelectedItems))
1236 Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SCompositePassTree::PasteSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePassTree::CanPasteSelectedItems))
1240 Вызывает CommandList->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SCompositePassTree::DuplicateSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePassTree::CanDuplicateSelectedItems))
1244 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SCompositePassTree::DeleteSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePassTree::CanDeleteSelectedItems))
1248 Вызывает CommandList->MapAction(FGenericCommands::Get().Rename, FUIAction(FExecuteAction::CreateSP(this, &SCompositePassTree::RenameSelectedItem), FCanExecuteAction::CreateSP(this, &SCompositePassTree::CanRenameSelectedItem)))
1252 Вызывает CommandList->MapAction(FCompositeEditorCommands::Get().Enable, FExecuteAction::CreateSP(this, &SCompositePassTree::EnableSelectedItems), FCanExecuteAction::CreateSP(this, &SCompositePassTree::CanEnableSelectedItems))
```

<a id="sym-127517"></a>

## SCompositePassTree::FillPassTreeItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1257 · function

```
void SCompositePassTree::FillPassTreeItems(bool bPreserveSelection)
```

AST · строки 1257–1383

```
1260 Объявляет — TArray<UCompositePassBase*> PassesToReselect;
1261 Если (bPreserveSelection)
1263   Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
1264   Перебор — for (const FPassTreeItemPtr& Item : SelectedItems)
1266     Если (Item.IsValid() && Item->HasValidPassIndex())
1268       Если (UCompositePassBase* Pass = Item->GetPass())
1270         Вызывает PassesToReselect.Add(Pass)
1276 Вызывает PassTreeItems.Empty()
1278 Если (PassListOwner.IsValid() && PassListOwner->IsObjectValid())
1280   Объявляет — const int32 NumGroups = PassListOwner->GetNumGroups();
1281   Если (NumGroups <= 0)
1283     Объявляет — TArray<TObjectPtr<UCompositePassBase>>& Passes = PassListOwner->GetPassesForGroup(INDEX_NONE);
1284     Цикл — for (int32 Index = 0; Index < Passes.Num(); ++Index)
1286       Объявляет — FPassTreeItemPtr NewPassTreeItem = MakeShared<FPassTreeItem>();
1287       Записывает в NewPassTreeItem->Owner значение PassListOwner
1288       Записывает в NewPassTreeItem->GroupIndex значение INDEX_NONE
1289       Записывает в NewPassTreeItem->PassIndex значение Index
1291       Вызывает PassTreeItems.Add(NewPassTreeItem)
1294   Иначе
1296     Цикл — for (int32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
1298       Объявляет — FPassTreeItemPtr NewPassTypeTreeItem = MakeShared<FPassTreeItem>();
1299       Записывает в NewPassTypeTreeItem->Owner значение PassListOwner
1300       Записывает в NewPassTypeTreeItem->GroupIndex значение GroupIndex
1302       Вызывает PassTreeItems.Add(NewPassTypeTreeItem)
1304       Объявляет — TArray<TObjectPtr<UCompositePassBase>>& Passes = PassListOwner->GetPassesForGroup(GroupIndex);
1305       Цикл — for (int32 Index = 0; Index < Passes.Num(); ++Index)
1307         Объявляет — FPassTreeItemPtr NewPassTreeItem = MakeShared<FPassTreeItem>();
1308         Записывает в NewPassTreeItem->Owner значение PassListOwner
1309         Записывает в NewPassTreeItem->GroupIndex значение GroupIndex
1310         Записывает в NewPassTreeItem->PassIndex значение Index
1312         Вызывает NewPassTypeTreeItem->Children.Add(NewPassTreeItem)
1318 Вызывает FilterPassTreeItems()
1319 Вызывает RefreshAndExpandTreeView()
1321 Если (TreeView.IsValid())
1325   Объявляет — bool bSelectionChanged = false;
1327   Объявляет — TGuardValue<bool> SilenceSelectionChangesGuard(bSilenceSelectionChanges, true);
1329   Объявляет — auto FindTreeItemForPass = [this](const UCompositePassBase* Pass)->FPassTreeItemPtr { for (const FPassTreeItemPtr& TreeItem : FilteredPassTreeItems) { if (!TreeItem.IsValid() || !TreeItem->HasValidOwner()) { continue; } if (TreeItem->HasValidPassIndex()) { if (TreeItem->GetPass() == Pass) { return TreeItem; } continue; } for (const FPassTreeItemPtr& ChildItem : TreeItem->Children) { if (ChildItem->HasValidPassIndex()) { if (ChildItem->GetPass() == Pass) { return ChildItem; } } } } return nullptr; };
1363   Перебор — for (const UCompositePassBase* PassToReselect : PassesToReselect)
1365     Объявляет — FPassTreeItemPtr TreeItemToReselect = FindTreeItemForPass(PassToReselect);
1367     Если (!TreeItemToReselect.IsValid())
1370       Записывает в bSelectionChanged значение true
1371       Переходит к следующей итерации — continue;
1374     Вызывает TreeView->SetItemSelection(TreeItemToReselect, true)
1378   Если (bSelectionChanged)
1380     Вызывает OnPassSelectionChanged(nullptr, ESelectInfo::Direct)
```

<a id="sym-127518"></a>

## SCompositePassTree::FillPassTreeItems::__anon3a1db1f10d02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1330 · function

```
FPassTreeItemPtr SCompositePassTree::FillPassTreeItems::__anon3a1db1f10d02(const UCompositePassBase* Pass)
```

Лямбда AST · строки 1330–1361

```
1329 Захват лямбды — [this]
1331 Перебор — for (const FPassTreeItemPtr& TreeItem : FilteredPassTreeItems)
1333   Если (!TreeItem.IsValid() || !TreeItem->HasValidOwner())
1335     Переходит к следующей итерации — continue;
1338   Если (TreeItem->HasValidPassIndex())
1340     Если (TreeItem->GetPass() == Pass)
1342       Возвращает TreeItem
1345     Переходит к следующей итерации — continue;
1348   Перебор — for (const FPassTreeItemPtr& ChildItem : TreeItem->Children)
1350     Если (ChildItem->HasValidPassIndex())
1352       Если (ChildItem->GetPass() == Pass)
1354         Возвращает ChildItem
1360 Возвращает nullptr
```

<a id="sym-127519"></a>

## SCompositePassTree::FilterPassTreeItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1385 · function

```
void SCompositePassTree::FilterPassTreeItems()
```

AST · строки 1385–1413

```
1387 Вызывает FilteredPassTreeItems.Empty()
1389 Если (!Toolbar.IsValid())
1391   Завершает вызов без значения
1394 Перебор — for (FPassTreeItemPtr& TreeItem : PassTreeItems)
1396   Записывает в TreeItem->bFilteredOut значение !Toolbar->ItemPassesFilters(TreeItem)
1398   Объявляет — bool bHasUnfilteredChildren = false;
1399   Перебор — for (FPassTreeItemPtr& ChildTreeItem : TreeItem->Children)
1401     Записывает в ChildTreeItem->bFilteredOut значение !Toolbar->ItemPassesFilters(ChildTreeItem)
1402     Если (!ChildTreeItem->bFilteredOut)
1404       Записывает в bHasUnfilteredChildren значение true
1408   Если (!TreeItem->bFilteredOut || bHasUnfilteredChildren)
1410     Вызывает FilteredPassTreeItems.Add(TreeItem)
```

<a id="sym-127520"></a>

## SCompositePassTree::RefreshGroup

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1415 · function

```
void SCompositePassTree::RefreshGroup(int32 InGroupIndex,bool bRefreshTreeView)
```

AST · строки 1415–1464

```
1417 Если (InGroupIndex == INDEX_NONE)
1420   Вызывает PassTreeItems.RemoveAll([](const FPassTreeItemPtr& TreeItem) { return !TreeItem.IsValid() || TreeItem->GroupIndex == INDEX_NONE; })
1425   Объявляет — TArray<TObjectPtr<UCompositePassBase>>& Passes = PassListOwner->GetPassesForGroup(INDEX_NONE);
1426   Цикл — for (int32 Index = 0; Index < Passes.Num(); ++Index)
1428     Объявляет — FPassTreeItemPtr NewPassTreeItem = MakeShared<FPassTreeItem>();
1429     Записывает в NewPassTreeItem->Owner значение PassListOwner
1430     Записывает в NewPassTreeItem->GroupIndex значение INDEX_NONE
1431     Записывает в NewPassTreeItem->PassIndex значение Index
1433     Вызывает PassTreeItems.Add(NewPassTreeItem)
1436 Иначе
1438   Объявляет — FPassTreeItemPtr PassTypeTreeItem = PassTreeItems[InGroupIndex];
1439   Вызывает PassTypeTreeItem->Children.Empty()
1441   Если (!PassListOwner.IsValid() || !PassListOwner->IsObjectValid())
1443     Завершает вызов без значения
1446   Объявляет — TArray<TObjectPtr<UCompositePassBase>>& Passes = PassListOwner->GetPassesForGroup(InGroupIndex);
1447   Цикл — for (int32 Index = 0; Index < Passes.Num(); ++Index)
1449     Объявляет — FPassTreeItemPtr NewPassTreeItem = MakeShared<FPassTreeItem>();
1450     Записывает в NewPassTreeItem->Owner значение PassListOwner
1451     Записывает в NewPassTreeItem->GroupIndex значение InGroupIndex
1452     Записывает в NewPassTreeItem->PassIndex значение Index
1454     Вызывает PassTypeTreeItem->Children.Add(NewPassTreeItem)
1458 Вызывает FilterPassTreeItems()
1460 Если (bRefreshTreeView)
1462   Вызывает RefreshAndExpandTreeView()
```

<a id="sym-127521"></a>

## SCompositePassTree::RefreshGroup::__anon3a1db1f10e02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1421 · function

```
SCompositePassTree::RefreshGroup::__anon3a1db1f10e02(const FPassTreeItemPtr& TreeItem)
```

Лямбда AST · строки 1421–1423

```
1420 Захват лямбды — []
1422 Возвращает !TreeItem.IsValid() || TreeItem->GroupIndex == INDEX_NONE
```

<a id="sym-127522"></a>

## SCompositePassTree::RefreshAndExpandTreeView

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1466 · function

```
void SCompositePassTree::RefreshAndExpandTreeView()
```

AST · строки 1466–1479

```
1468 Если (TreeView.IsValid())
1470   Вызывает TreeView->RebuildList()
1472   Цикл — for (int32 Index = 0; Index < FilteredPassTreeItems.Num(); ++Index)
1474     Вызывает TreeView->SetItemExpansion(FilteredPassTreeItems[Index], true)
1477   Вызывает OnLayoutChanged.ExecuteIfBound()
```

<a id="sym-127523"></a>

## SCompositePassTree::CreateTreeContextMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1481 · function

```
TSharedPtr<SWidget> SCompositePassTree::CreateTreeContextMenu()
```

AST · строки 1481–1509

```
1483 Если (!TreeView.IsValid())
1485   Возвращает SNullWidget::NullWidget
1488 Объявляет — const int32 NumItems = TreeView->GetNumItemsSelected();
1489 Если (NumItems >= 1)
1491   Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
1492   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
1494   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1495   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
1496   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
1497   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
1498   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1499   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
1501   Вызывает MenuBuilder.AddSeparator()
1503   Вызывает MenuBuilder.AddMenuEntry(FCompositeEditorCommands::Get().Enable)
1505   Возвращает MenuBuilder.MakeWidget()
1508 Возвращает SNullWidget::NullWidget
```

<a id="sym-127524"></a>

## SCompositePassTree::GetGlobalEnabledState

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1511 · function

```
ECheckBoxState SCompositePassTree::GetGlobalEnabledState() const
```

AST · строки 1511–1563

```
1513 Если (!PassListOwner.IsValid() || !PassListOwner->IsObjectValid())
1515   Возвращает ECheckBoxState::Checked
1519 Объявляет — bool bAnyPassesEnabled = false;
1520 Объявляет — bool bAnyPassesDisabled = false;
1522 Объявляет — auto CheckPassListEnabledStatus = [this, &bAnyPassesEnabled, &bAnyPassesDisabled](int32 InGroupIndex) { const TArray<TObjectPtr<UCompositePassBase>>& PassList = PassListOwner->GetPassesForGroup(InGroupIndex); for (const TObjectPtr<UCompositePassBase>& Pass : PassList) { if (!Pass) { continue; } if (Pass->GetIsEnabled()) { bAnyPassesEnabled = true; } else { bAnyPassesDisabled = true; } } };
1544 Объявляет — const int32 NumGroups = PassListOwner->GetNumGroups();
1545 Если (NumGroups <= 0)
1547   Вызывает CheckPassListEnabledStatus(INDEX_NONE)
1549 Иначе
1551   Цикл — for (int32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
1553     Вызывает CheckPassListEnabledStatus(GroupIndex)
1557 Если (bAnyPassesEnabled)
1559   Возвращает bAnyPassesDisabled ? ECheckBoxState::Undetermined : ECheckBoxState::Checked
1562 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-127525"></a>

## SCompositePassTree::GetGlobalEnabledState::__anon3a1db1f10f02

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1523 · function

```
SCompositePassTree::GetGlobalEnabledState::__anon3a1db1f10f02(int32 InGroupIndex)
```

Лямбда AST · строки 1523–1542

```
1522 Захват лямбды — [this, &bAnyPassesEnabled, &bAnyPassesDisabled]
1524 Объявляет — const TArray<TObjectPtr<UCompositePassBase>>& PassList = PassListOwner->GetPassesForGroup(InGroupIndex);
1526 Перебор — for (const TObjectPtr<UCompositePassBase>& Pass : PassList)
1528   Если (!Pass)
1530     Переходит к следующей итерации — continue;
1533   Если (Pass->GetIsEnabled())
1535     Записывает в bAnyPassesEnabled значение true
1537   Иначе
1539     Записывает в bAnyPassesDisabled значение true
```

<a id="sym-127526"></a>

## SCompositePassTree::HasAnyPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1565 · function

```
bool SCompositePassTree::HasAnyPasses() const
```

AST · строки 1565–1587

```
1567 Если (!PassListOwner.IsValid() || !PassListOwner->IsObjectValid())
1569   Возвращает false
1572 Объявляет — const int32 NumGroups = PassListOwner->GetNumGroups();
1573 Если (NumGroups <= 0)
1575   Возвращает !PassListOwner->GetPassesForGroup(INDEX_NONE).IsEmpty()
1578 Цикл — for (int32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
1580   Если (!PassListOwner->GetPassesForGroup(GroupIndex).IsEmpty())
1582     Возвращает true
1586 Возвращает false
```

<a id="sym-127527"></a>

## SCompositePassTree::OnGlobalEnabledStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1589 · function

```
void SCompositePassTree::OnGlobalEnabledStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 1589–1638

```
1591 Если (!PassListOwner.IsValid())
1593   Завершает вызов без значения
1596 Объявляет — TStrongObjectPtr<UObject> OwnerObject = PassListOwner->GetObject();
1597 Если (!OwnerObject.IsValid())
1599   Завершает вызов без значения
1602 Объявляет — TSharedPtr<FScopedTransaction> AllEnabledTransaction;
1604 Объявляет — auto SetPassListEnabledStatus = [this, &AllEnabledTransaction, &OwnerObject, &CheckBoxState](int32 InGroupIndex) { const TArray<TObjectPtr<UCompositePassBase>>& PassList = PassListOwner->GetPassesForGroup(InGroupIndex); for (const TObjectPtr<UCompositePassBase>& Pass : PassList) { if (!Pass) { continue; } if (!AllEnabledTransaction.IsValid()) { AllEnabledTransaction = MakeShared<FScopedTransaction>(LOCTEXT("AllEnabledTransaction", "Set All Enabled")); OwnerObject->Modify(); } Pass->Modify(); Pass->SetIsEnabled(CheckBoxState == ECheckBoxState::Checked); } };
1626 Объявляет — const int32 NumGroups = PassListOwner->GetNumGroups();
1627 Если (NumGroups <= 0)
1629   Вызывает SetPassListEnabledStatus(INDEX_NONE)
1631 Иначе
1633   Цикл — for (int32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
1635     Вызывает SetPassListEnabledStatus(GroupIndex)
```

<a id="sym-127528"></a>

## SCompositePassTree::OnGlobalEnabledStateChanged::__anon3a1db1f11002

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1605 · function

```
SCompositePassTree::OnGlobalEnabledStateChanged::__anon3a1db1f11002(int32 InGroupIndex)
```

Лямбда AST · строки 1605–1624

```
1604 Захват лямбды — [this, &AllEnabledTransaction, &OwnerObject, &CheckBoxState]
1606 Объявляет — const TArray<TObjectPtr<UCompositePassBase>>& PassList = PassListOwner->GetPassesForGroup(InGroupIndex);
1608 Перебор — for (const TObjectPtr<UCompositePassBase>& Pass : PassList)
1610   Если (!Pass)
1612     Переходит к следующей итерации — continue;
1615   Если (!AllEnabledTransaction.IsValid())
1617     Записывает в AllEnabledTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("AllEnabledTransaction", "Set All Enabled"))
1618     Вызывает OwnerObject->Modify()
1621   Вызывает Pass->Modify()
1622   Вызывает Pass->SetIsEnabled(CheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-127529"></a>

## SCompositePassTree::OnPassMoved

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1640 · function

```
void SCompositePassTree::OnPassMoved(const TSharedPtr<FPassTreeItem> & InTreeItem,int32 InDestGroupIndex,int InDestIndex)
```

AST · строки 1640–1654

```
1642 Если (!InTreeItem.IsValid() || !InTreeItem->HasValidOwner() || !InTreeItem->HasValidPassIndex())
1646   Завершает вызов без значения
1649 Объявляет — FScopedTransaction MovePassTransaction(LOCTEXT("MovePassTransaction", "Move Pass"));
1650 Вызывает PassListOwner->MovePass(InTreeItem->GroupIndex, InTreeItem->PassIndex, InDestGroupIndex, InDestIndex)
1652 Вызывает RefreshGroup(InTreeItem->GroupIndex, /* bRefreshTreeView */ false)
1653 Вызывает RefreshGroup(InDestGroupIndex)
```

<a id="sym-127530"></a>

## SCompositePassTree::OnPassSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1656 · function

```
void SCompositePassTree::OnPassSelectionChanged(TSharedPtr<FPassTreeItem> InTreeItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1656–1685

```
1658 Если (bSilenceSelectionChanges)
1660   Завершает вызов без значения
1663 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
1665 Объявляет — TArray<UObject*> SelectedLayers;
1666 Вызывает SelectedLayers.Reserve(SelectedItems.Num())
1668 Перебор — for (const FPassTreeItemPtr& Item : SelectedItems)
1670   Если (!Item->HasValidOwner())
1672     Переходит к следующей итерации — continue;
1675   Если (Item->HasValidPassIndex())
1677     Если (UCompositePassBase* Pass = Item->GetPass())
1679       Вызывает SelectedLayers.Add(Pass)
1684 Вызывает OnSelectionChanged.ExecuteIfBound(SelectedLayers)
```

<a id="sym-127531"></a>

## SCompositePassTree::OnFilterChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1687 · function

```
void SCompositePassTree::OnFilterChanged()
```

AST · строки 1687–1691

```
1689 Вызывает FilterPassTreeItems()
1690 Вызывает RefreshAndExpandTreeView()
```

<a id="sym-127532"></a>

## SCompositePassTree::OnPassAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1693 · function

```
void SCompositePassTree::OnPassAdded(const UClass * InPassClass)
```

AST · строки 1693–1791

```
1695 Если (!PassListOwner.IsValid() || !PassListOwner->IsObjectValid())
1697   Завершает вызов без значения
1700 Если (!IsValid(InPassClass) || InPassClass->IsChildOf<UCompositeLayerBase>())
1702   Завершает вызов без значения
1705 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
1706 Если (SelectedItems.IsEmpty())
1709   Объявляет — const int32 ActiveGroupIndex = Toolbar.IsValid() ? Toolbar->GetActiveGroupFilterIndex() : INDEX_NONE;
1710   Объявляет — const int32 DefaultGroupIndex = (ActiveGroupIndex != INDEX_NONE) ? ActiveGroupIndex : PassListOwner->GetDefaultGroupForNewPass(InPassClass);
1711   Если (DefaultGroupIndex != INDEX_NONE)
1713     Если (PassTreeItems.IsValidIndex(DefaultGroupIndex))
1715       Вызывает SelectedItems.Add(PassTreeItems[DefaultGroupIndex])
1717     Иначе
1719       Вызывает SelectedItems.Add(PassTreeItems[0])
1722   Иначе
1724     Если (!PassTreeItems.IsEmpty())
1726       Вызывает SelectedItems.Add(PassTreeItems.Last())
1731 Объявляет — int32 GroupIndex = INDEX_NONE;
1732 Объявляет — int32 PassIndex = PassTreeItems.Num();
1735 Объявляет — FPassTreeItemPtr AnchorItem = !SelectedItems.IsEmpty() ? SelectedItems.Last() : nullptr;
1736 Если (AnchorItem.IsValid())
1738   Записывает в GroupIndex значение AnchorItem->GroupIndex
1739   Записывает в PassIndex значение AnchorItem->PassIndex + 1
1742 Если (!PassListOwner->CanAddPass(InPassClass, GroupIndex, PassIndex))
1744   Завершает вызов без значения
1747 Объявляет — FScopedTransaction AddPassTransaction(LOCTEXT("AddPassTransaction", "Add Pass"));
1748 Объявляет — const int32 NewPassIndex = PassListOwner->AddPass(InPassClass, GroupIndex, PassIndex);
1751 Если (UCompositePassBase* NewPass = PassListOwner->GetPass(GroupIndex, NewPassIndex))
1753   Объявляет — TArray<TObjectPtr<UCompositePassBase>>& Passes = PassListOwner->GetPassesForGroup(GroupIndex);
1754   Объявляет — const FString UniqueName = UCompositePassBase::MakeUniqueDisplayName(NewPass->GetDisplayName(), MakeArrayView(Passes), NewPass);
1756   Вызывает NewPass->SetDisplayName(UniqueName)
1758   Вызывает Composite::Analytics::RecordPassAdded(*NewPass)
1763 Если (Toolbar.IsValid() && Toolbar->GetActiveGroupFilterIndex() == INDEX_NONE)
1765   Вызывает Toolbar->ClearFilters()
1768 Вызывает RefreshGroup(GroupIndex)
1770 Объявляет — FPassTreeItemPtr PassToSelect = nullptr;
1771 Если (GroupIndex != INDEX_NONE)
1773   Если (PassTreeItems.IsValidIndex(GroupIndex) && PassTreeItems[GroupIndex]->Children.IsValidIndex(NewPassIndex))
1775     Записывает в PassToSelect значение PassTreeItems[GroupIndex]->Children[NewPassIndex]
1778 Иначе
1778   Если (PassTreeItems.IsValidIndex(NewPassIndex) && PassTreeItems[NewPassIndex]->HasValidPassIndex())
1780     Записывает в PassToSelect значение PassTreeItems[NewPassIndex]
1783 Если (TreeView.IsValid())
1785   Вызывает TreeView->ClearSelection()
1786   Если (PassToSelect.IsValid())
1788     Вызывает TreeView->SetItemSelection(PassToSelect, true)
```

<a id="sym-127533"></a>

## SCompositePassTree::OnFilterNewPassType

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1793 · function

```
bool SCompositePassTree::OnFilterNewPassType(const UClass * InPassType) const
```

AST · строки 1793–1834

```
1795 Если (!PassListOwner.IsValid() || !PassListOwner->IsObjectValid())
1797   Возвращает true
1800 Если (!IsValid(InPassType) || InPassType->IsChildOf<UCompositeLayerBase>())
1802   Возвращает true
1806 Если (InPassType->IsChildOf<UCompositePassDistortion>())
1808   Возвращает true
1811 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
1812 Если (SelectedItems.IsEmpty())
1815   Объявляет — const int32 ActiveGroupIndex = Toolbar.IsValid() ? Toolbar->GetActiveGroupFilterIndex() : INDEX_NONE;
1816   Если (ActiveGroupIndex != INDEX_NONE)
1818     Возвращает !PassListOwner->CanAddPass(InPassType, ActiveGroupIndex, INDEX_NONE)
1821   Возвращает false
1824 Перебор — for (const FPassTreeItemPtr& Item : SelectedItems)
1826   Если (!PassListOwner->CanAddPass(InPassType, Item->GroupIndex, Item->PassIndex))
1829     Возвращает true
1833 Возвращает false
```

<a id="sym-127534"></a>

## SCompositePassTree::GetFilterStatusText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1836 · function

```
FText SCompositePassTree::GetFilterStatusText() const
```

AST · строки 1836–1907

```
1838 Объявляет — int32 NumPasses = 0;
1839 Перебор — for (const FPassTreeItemPtr& PassTypeItem : PassTreeItems)
1841   Обновляет NumPasses операцией += с PassTypeItem->Children.Num()
1844 Объявляет — int32 NumFilteredPasses = 0;
1845 Перебор — for (const FPassTreeItemPtr& PassTypeItem : FilteredPassTreeItems)
1847   Перебор — for (const FPassTreeItemPtr& PassItem : PassTypeItem->Children)
1849     Если (!PassItem->bFilteredOut)
1851       Операция — ++NumFilteredPasses
1856 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
1857 Объявляет — int32 NumSelectedPasses = 0;
1858 Перебор — for (const FPassTreeItemPtr& PassItem : SelectedItems)
1860   Если (PassItem->HasValidPassIndex())
1862     Операция — ++NumSelectedPasses
1866 Объявляет — const FText PassLabel = NumPasses > 1 ? LOCTEXT("PassPlural", "Passes") : LOCTEXT("PassSingular", "Pass");
1867 Если (NumPasses > 0 && NumPasses == NumFilteredPasses)
1869   Если (NumSelectedPasses > 0)
1871     Возвращает FText::Format(LOCTEXT("NumPassesAndSelectedTextFormat", "{0} {1}, {2} Selected"), FText::AsNumber(NumPasses), PassLabel, FText::AsNumber(NumSelectedPasses))
1873   Иначе
1875     Возвращает FText::Format(LOCTEXT("NumPassesTextFormat", "{0} {1}"), FText::AsNumber(NumPasses), PassLabel)
1878 Иначе
1878   Если (NumFilteredPasses > 0)
1880     Если (NumSelectedPasses > 0)
1882       Возвращает FText::Format(LOCTEXT("NumPassesWithFilteredAndSelectedTextFormat", "Showing {0} of {1} {2}, {3} Selected"), FText::AsNumber(NumSelectedPasses), FText::AsNumber(NumPasses), PassLabel, FText::AsNumber(NumSelectedPasses))
1888     Иначе
1890       Возвращает FText::Format(LOCTEXT("NumPassesWithFilteredTextFormat", "Showing {0} of {1} {2}"), FText::AsNumber(NumFilteredPasses), FText::AsNumber(NumPasses), PassLabel)
1896   Иначе
1898     Если (NumPasses > 0)
1900       Возвращает FText::Format(LOCTEXT("NoMatchingPassesTextFormat", "No matching passes ({0} {1})"), FText::AsNumber(NumPasses), PassLabel)
1902     Иначе
1904       Возвращает LOCTEXT("NoPassesLabel", "0 Passes")
```

<a id="sym-127535"></a>

## SCompositePassTree::GetFilterStatusColor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1909 · function

```
FSlateColor SCompositePassTree::GetFilterStatusColor() const
```

AST · строки 1909–1935

```
1911 Объявляет — int32 NumPasses = 0;
1912 Перебор — for (const FPassTreeItemPtr& PassTypeItem : PassTreeItems)
1914   Обновляет NumPasses операцией += с PassTypeItem->Children.Num()
1917 Объявляет — int32 NumFilteredPasses = 0;
1918 Перебор — for (const FPassTreeItemPtr& PassTypeItem : FilteredPassTreeItems)
1920   Перебор — for (const FPassTreeItemPtr& PassItem : PassTypeItem->Children)
1922     Если (!PassItem->bFilteredOut)
1924       Операция — ++NumFilteredPasses
1929 Если (NumPasses > 0 && NumFilteredPasses == 0)
1931   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
1934 Возвращает FSlateColor::UseForeground()
```

<a id="sym-127536"></a>

## SCompositePassTree::OnObjectPropertyChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1937 · function

```
void SCompositePassTree::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1937–1954

```
1939 Если (!PassListOwner.IsValid())
1941   Завершает вызов без значения
1944 Если (InObject != PassListOwner->GetObject().Get())
1946   Завершает вызов без значения
1949 Объявляет — const FName PropName = InPropertyChangedEvent.GetPropertyName();
1950 Если (PassListOwner->IsPassListPropertyName(PropName))
1952   Вызывает FillPassTreeItems()
```

<a id="sym-127537"></a>

## SCompositePassTree::CopySelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1956 · function

```
void SCompositePassTree::CopySelectedItems()
```

AST · строки 1956–1988

```
1958 Объявляет — TArray<UObject*> ObjectsToCopy;
1960 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
1961 Перебор — for (const FPassTreeItemPtr& SelectedItem : SelectedItems)
1963   Если (SelectedItem.IsValid() && SelectedItem->HasValidPassIndex())
1965     Если (UCompositePassBase* Pass = SelectedItem->GetPass())
1967       Вызывает ObjectsToCopy.Add(Pass)
1972 Если (ObjectsToCopy.IsEmpty())
1974   Завершает вызов без значения
1977 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
1979 Объявляет — FStringOutputDevice Archive;
1980 Объявляет — const FExportObjectInnerContext Context;
1982 Перебор — for (UObject* Object : ObjectsToCopy)
1984   Вызывает UExporter::ExportToOutputDevice(&Context, Object, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, nullptr)
1987 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-127538"></a>

## SCompositePassTree::CanCopySelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1990 · function

```
bool SCompositePassTree::CanCopySelectedItems()
```

AST · строки 1990–2004

```
1992 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
1993 Если (!SelectedItems.Num())
1995   Возвращает false
1998 Объявляет — const bool bContainsPass = SelectedItems.ContainsByPredicate([](const FPassTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->HasValidPassIndex() && InTreeItem->GetPass(); });
2003 Возвращает bContainsPass
```

<a id="sym-127539"></a>

## SCompositePassTree::CanCopySelectedItems::__anon3a1db1f11102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 1999 · function

```
SCompositePassTree::CanCopySelectedItems::__anon3a1db1f11102(const FPassTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 1999–2001

```
1998 Захват лямбды — []
2000 Возвращает InTreeItem.IsValid() && InTreeItem->HasValidPassIndex() && InTreeItem->GetPass()
```

<a id="sym-127540"></a>

## SCompositePassTree::CutSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2006 · function

```
void SCompositePassTree::CutSelectedItems()
```

AST · строки 2006–2010

```
2008 Вызывает CopySelectedItems()
2009 Вызывает DeleteSelectedItems()
```

<a id="sym-127541"></a>

## SCompositePassTree::CanCutSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2012 · function

```
bool SCompositePassTree::CanCutSelectedItems()
```

AST · строки 2012–2015

```
2014 Возвращает CanCopySelectedItems() && CanDeleteSelectedItems()
```

<a id="sym-127542"></a>

## FCompositePassObjectTextFactory::FCompositePassObjectTextFactory

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2020 · function

```
FCompositePassObjectTextFactory::FCompositePassObjectTextFactory()
```

AST · строки 2020–2020

```
2020 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
2020 Пустое тело функции.
```

<a id="sym-127543"></a>

## FCompositePassObjectTextFactory::CanCreateClass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2022 · function

```
bool FCompositePassObjectTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 2022–2025

```
2024 Возвращает ObjectClass->IsChildOf(UCompositePassBase::StaticClass()) && !ObjectClass->IsChildOf(UCompositeLayerBase::StaticClass())
```

<a id="sym-127544"></a>

## FCompositePassObjectTextFactory::ProcessConstructedObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2027 · function

```
void FCompositePassObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 2027–2038

```
2029 Вызывает check(NewObject)
2031 Если (UCompositePassBase* Pass = Cast<UCompositePassBase>(NewObject))
2033   Если (!Pass->IsA<UCompositeLayerBase>())
2035     Вызывает CompositePasses.Add(Pass)
```

<a id="sym-127545"></a>

## SCompositePassTree::PasteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2044 · function

```
void SCompositePassTree::PasteSelectedItems()
```

AST · строки 2044–2144

```
2046 Если (!PassListOwner.IsValid())
2048   Завершает вызов без значения
2051 Объявляет — TStrongObjectPtr<UObject> OwnerObject = PassListOwner->GetObject();
2052 Если (!OwnerObject.IsValid())
2054   Завершает вызов без значения
2057 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
2058 Если (SelectedItems.IsEmpty())
2060   Завершает вызов без значения
2064 Объявляет — TMap<int32, int32> GroupsToPasteTo;
2065 Перебор — for (const FPassTreeItemPtr& SelectedItem : SelectedItems)
2067   Если (SelectedItem.IsValid())
2069     Если (GroupsToPasteTo.Contains(SelectedItem->GroupIndex))
2071       Записывает в GroupsToPasteTo[SelectedItem->GroupIndex] значение FMath::Max(SelectedItem->PassIndex + 1, GroupsToPasteTo[SelectedItem->GroupIndex])
2073     Иначе
2075       Вызывает GroupsToPasteTo.Add(SelectedItem->GroupIndex, SelectedItem->PassIndex + 1)
2080 Если (GroupsToPasteTo.IsEmpty())
2082   Завершает вызов без значения
2085 Объявляет — FString ClipboardContent;
2086 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
2088 Объявляет — FCompositePassObjectTextFactory Factory;
2089 Вызывает Factory.ProcessBuffer(GetTransientPackage(), RF_Transactional, ClipboardContent)
2091 Если (Factory.CompositePasses.IsEmpty())
2093   Завершает вызов без значения
2096 Объявляет — TMap<int32, TArray<int32>> PassesToSelect;
2097 Объявляет — FScopedTransaction PastePassesTransaction(LOCTEXT("PastePassesTransaction", "Paste Passes"));
2098 Вызывает OwnerObject->Modify()
2099 Перебор — for (const TPair<int32, int32>& Pair : GroupsToPasteTo)
2101   Объявляет — const int32 GroupToPasteAt = Pair.Key;
2102   Объявляет — int32 IndexToPasteAt = Pair.Value;
2104   Вызывает PassesToSelect.Add(GroupToPasteAt, PassListOwner->CopyPasses(Factory.CompositePasses, GroupToPasteAt, IndexToPasteAt))
2106   Объявляет — constexpr bool bRefreshTree = false;
2107   Вызывает RefreshGroup(GroupToPasteAt, bRefreshTree)
2110 Вызывает FilterPassTreeItems()
2111 Вызывает RefreshAndExpandTreeView()
2113 Если (TreeView.IsValid())
2115   Перебор — for (const TPair<int32, TArray<int32>>& Pair : PassesToSelect)
2117     Объявляет — const int32 GroupIndex = Pair.Key;
2119     Если (GroupIndex != INDEX_NONE)
2121       Если (PassTreeItems.IsValidIndex(GroupIndex))
2123         Перебор — for (int32 IndexToSelect : Pair.Value)
2125           Если (PassTreeItems[GroupIndex]->Children.IsValidIndex(IndexToSelect))
2127             Вызывает TreeView->SetItemSelection(PassTreeItems[GroupIndex]->Children[IndexToSelect], true)
2132     Иначе
2134       Перебор — for (int32 IndexToSelect : Pair.Value)
2136         Если (PassTreeItems.IsValidIndex(IndexToSelect) && PassTreeItems[IndexToSelect]->HasValidPassIndex())
2138           Вызывает TreeView->SetItemSelection(PassTreeItems[IndexToSelect], true)
```

<a id="sym-127546"></a>

## SCompositePassTree::CanPasteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2146 · function

```
bool SCompositePassTree::CanPasteSelectedItems()
```

AST · строки 2146–2165

```
2148 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
2149 Если (SelectedItems.IsEmpty())
2151   Возвращает false
2155 Объявляет — FString ClipboardContent;
2156 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
2157 Если (!ClipboardContent.IsEmpty())
2159   Объявляет — FCompositePassObjectTextFactory Factory;
2160   Вызывает Factory.ProcessBuffer(GetTransientPackage(), RF_Transactional | RF_Transient, ClipboardContent)
2161   Возвращает !Factory.CompositePasses.IsEmpty()
2164 Возвращает false
```

<a id="sym-127547"></a>

## SCompositePassTree::DuplicateSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2167 · function

```
void SCompositePassTree::DuplicateSelectedItems()
```

AST · строки 2167–2171

```
2169 Вызывает CopySelectedItems()
2170 Вызывает PasteSelectedItems()
```

<a id="sym-127548"></a>

## SCompositePassTree::CanDuplicateSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2173 · function

```
bool SCompositePassTree::CanDuplicateSelectedItems()
```

Возвращает результат CanCopySelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2173–2176

```
2175 Возвращает CanCopySelectedItems()
```

<a id="sym-127549"></a>

## SCompositePassTree::DeleteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2178 · function

```
void SCompositePassTree::DeleteSelectedItems()
```

AST · строки 2178–2229

```
2180 Если (!PassListOwner.IsValid())
2182   Завершает вызов без значения
2185 Объявляет — TStrongObjectPtr<UObject> OwnerObject = PassListOwner->GetObject();
2186 Если (!OwnerObject.IsValid())
2188   Завершает вызов без значения
2191 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
2193 Объявляет — TMap<int32, TArray<int32>> PassesToDelete;
2194 Перебор — for (const FPassTreeItemPtr& Item : SelectedItems)
2196   Если (!Item.IsValid() || !Item->HasValidPassIndex())
2198     Переходит к следующей итерации — continue;
2201   Если (PassesToDelete.Contains(Item->GroupIndex))
2203     Вызывает PassesToDelete[Item->GroupIndex].Add(Item->PassIndex)
2205   Иначе
2207     Вызывает PassesToDelete.Add(Item->GroupIndex, TArray<int32> { Item->PassIndex })
2211 Если (PassesToDelete.Num())
2213   Объявляет — FScopedTransaction DeletePassTransaction(LOCTEXT("DeletePassTransaction", "Delete Pass"));
2214   Вызывает OwnerObject->Modify()
2216   Перебор — for (TPair<int32, TArray<int32>>& PassesToDeleteByType : PassesToDelete)
2218     Объявляет — const int32 GroupIndex = PassesToDeleteByType.Key;
2219     Объявляет — TArray<int32>& PassIndicesToDelete = PassesToDeleteByType.Value;
2221     Вызывает PassListOwner->RemovePasses(GroupIndex, PassIndicesToDelete)
2223     Объявляет — constexpr bool bRefreshTreeView = false;
2224     Вызывает RefreshGroup(GroupIndex, bRefreshTreeView)
2227   Вызывает RefreshAndExpandTreeView()
```

<a id="sym-127550"></a>

## SCompositePassTree::CanDeleteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2231 · function

```
bool SCompositePassTree::CanDeleteSelectedItems()
```

AST · строки 2231–2240

```
2233 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
2234 Объявляет — const bool bContainsPassInSelection = SelectedItems.ContainsByPredicate([](const FPassTreeItemPtr& InTreeItem) { return InTreeItem.IsValid() && InTreeItem->HasValidPassIndex(); });
2239 Возвращает bContainsPassInSelection
```

<a id="sym-127551"></a>

## SCompositePassTree::CanDeleteSelectedItems::__anon3a1db1f11202

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2235 · function

```
SCompositePassTree::CanDeleteSelectedItems::__anon3a1db1f11202(const FPassTreeItemPtr& InTreeItem)
```

Лямбда AST · строки 2235–2237

```
2234 Захват лямбды — []
2236 Возвращает InTreeItem.IsValid() && InTreeItem->HasValidPassIndex()
```

<a id="sym-127552"></a>

## SCompositePassTree::RenameSelectedItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2242 · function

```
void SCompositePassTree::RenameSelectedItem()
```

AST · строки 2242–2255

```
2244 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
2245 Если (SelectedItems.Num() != 1 || !SelectedItems[0]->HasValidPassIndex() || !SelectedItems[0]->GetPass())
2247   Завершает вызов без значения
2250 Объявляет — TSharedPtr<ITableRow> RowWidget = TreeView->WidgetFromItem(SelectedItems[0]);
2251 Если (TSharedPtr<SCompositePassTreeItemRow> TreeItemRowWidget = StaticCastSharedPtr<SCompositePassTreeItemRow>(RowWidget))
2253   Вызывает TreeItemRowWidget->RequestRename()
```

<a id="sym-127553"></a>

## SCompositePassTree::CanRenameSelectedItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2257 · function

```
bool SCompositePassTree::CanRenameSelectedItem()
```

AST · строки 2257–2266

```
2259 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
2260 Если (SelectedItems.Num() == 1)
2262   Возвращает SelectedItems[0].IsValid() && SelectedItems[0]->HasValidPassIndex() && SelectedItems[0]->GetPass()
2265 Возвращает false
```

<a id="sym-127554"></a>

## SCompositePassTree::EnableSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2268 · function

```
void SCompositePassTree::EnableSelectedItems()
```

AST · строки 2268–2344

```
2270 Если (!PassListOwner.IsValid())
2272   Завершает вызов без значения
2275 Объявляет — TStrongObjectPtr<UObject> OwnerObject = PassListOwner->GetObject();
2276 Если (!OwnerObject.IsValid())
2278   Завершает вызов без значения
2281 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
2283 Объявляет — bool bAnyEnabled = false;
2284 Перебор — for (const FPassTreeItemPtr& Item : SelectedItems)
2286   Если (Item->HasValidPassIndex())
2288     Если (UCompositePassBase* Pass = Item->GetPass())
2290       Если (Pass->GetIsEnabled())
2292         Записывает в bAnyEnabled значение true
2296   Иначе
2298     Перебор — for (const FPassTreeItemPtr& ChildItem : Item->Children)
2300       Если (ChildItem->HasValidPassIndex())
2302         Если (UCompositePassBase* Pass = ChildItem->GetPass())
2304           Если (Pass->GetIsEnabled())
2306             Записывает в bAnyEnabled значение true
2314 Объявляет — const bool bSetEnabled = !bAnyEnabled;
2316 Объявляет — FScopedTransaction SetEnabledTransaction(LOCTEXT("SetEnabledTransaction", "Set Enabled"));
2317 Вызывает OwnerObject->Modify()
2319 Перебор — for (const FPassTreeItemPtr& Item : SelectedItems)
2321   Если (Item->HasValidPassIndex())
2323     Если (UCompositePassBase* Pass = Item->GetPass())
2325       Вызывает Pass->Modify()
2326       Вызывает Pass->SetIsEnabled(bSetEnabled)
2329   Иначе
2331     Перебор — for (const FPassTreeItemPtr& ChildItem : Item->Children)
2333       Если (ChildItem->HasValidPassIndex())
2335         Если (UCompositePassBase* Pass = ChildItem->GetPass())
2337           Вызывает Pass->Modify()
2338           Вызывает Pass->SetIsEnabled(bSetEnabled)
```

<a id="sym-127555"></a>

## SCompositePassTree::CanEnableSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.cpp, строка 2346 · function

```
bool SCompositePassTree::CanEnableSelectedItems()
```

AST · строки 2346–2350

```
2348 Объявляет — TArray<FPassTreeItemPtr> SelectedItems = TreeView.IsValid() ? TreeView->GetSelectedItems() : TArray<FPassTreeItemPtr>();
2349 Возвращает !SelectedItems.IsEmpty()
```

<a id="sym-127556"></a>

## ICompositePassListOwner::IsObjectValid

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 20 · prototype

```
bool ICompositePassListOwner::IsObjectValid()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127557"></a>

## ICompositePassListOwner::GetObject

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 23 · prototype

```
TStrongObjectPtr<UObject> ICompositePassListOwner::GetObject()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127558"></a>

## ICompositePassListOwner::IsPassListPropertyName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 26 · prototype

```
bool ICompositePassListOwner::IsPassListPropertyName(const FName & InPropertyName)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127559"></a>

## ICompositePassListOwner::IsValidPassIndex

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 29 · prototype

```
bool ICompositePassListOwner::IsValidPassIndex(int32 InGroupIndex,int32 InPassIndex)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127560"></a>

## ICompositePassListOwner::GetPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 32 · prototype

```
UCompositePassBase * ICompositePassListOwner::GetPass(int32 InGroupIndex,int32 InPassIndex)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127561"></a>

## ICompositePassListOwner::GetNumGroups

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 35 · prototype

```
int32 ICompositePassListOwner::GetNumGroups() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127562"></a>

## ICompositePassListOwner::GetPassesForGroup

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 38 · prototype

```
TArray<TObjectPtr<UCompositePassBase>> & ICompositePassListOwner::GetPassesForGroup(int32 InGroupIndex)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127563"></a>

## ICompositePassListOwner::GetGroupFilterString

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 41 · prototype

```
FString ICompositePassListOwner::GetGroupFilterString(int32 InGroupIndex)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127564"></a>

## ICompositePassListOwner::GetGroupIcon

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 44 · prototype

```
const FSlateBrush * ICompositePassListOwner::GetGroupIcon(int32 InGroupIndex)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127565"></a>

## ICompositePassListOwner::GetGroupDisplayName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 47 · prototype

```
FText ICompositePassListOwner::GetGroupDisplayName(int32 InGroupIndex)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127566"></a>

## ICompositePassListOwner::GetGroupFilterConfig

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 51 · prototype

```
FGroupFilterConfig ICompositePassListOwner::GetGroupFilterConfig(int32 InGroupIndex)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127567"></a>

## ICompositePassListOwner::GetDefaultGroupForNewPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 54 · prototype

```
int32 ICompositePassListOwner::GetDefaultGroupForNewPass(const UClass * InPassClass) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127568"></a>

## ICompositePassListOwner::CanAddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 57 · prototype

```
bool ICompositePassListOwner::CanAddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127569"></a>

## ICompositePassListOwner::AddPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 60 · prototype

```
int32 ICompositePassListOwner::AddPass(const UClass * InPassClass,int32 InGroupIndex,int32 InPassIndex)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127570"></a>

## ICompositePassListOwner::CopyPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 63 · prototype

```
TArray<int32> ICompositePassListOwner::CopyPasses(const TArray<UCompositePassBase * > & InPassesToCopy,int32 InGroupIndex,int32 InPassIndex)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127571"></a>

## ICompositePassListOwner::MovePass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 66 · prototype

```
void ICompositePassListOwner::MovePass(int32 InSourceGroupIndex,int32 InSourcePassIndex,int32 InDestGroupIndex,int32 InDestPassIndex)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127572"></a>

## ICompositePassListOwner::RemovePasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 69 · prototype

```
void ICompositePassListOwner::RemovePasses(int32 InGroupIndex,const TArray<int32> & InPassIndices)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127573"></a>

## SCompositePassTree::DECLARE_DELEGATE_OneParam

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 78 · prototype

```
SCompositePassTree::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,const TArray<UObject * > &)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-127574"></a>

## SCompositePassTree::FPassTreeItem::HasValidOwner

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 100 · prototype

```
bool SCompositePassTree::FPassTreeItem::HasValidOwner() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127500)

Комментарий исходника

```
Gets whether the pass list owner pointer is valid
```

<a id="sym-127575"></a>

## SCompositePassTree::FPassTreeItem::HasValidPassIndex

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 103 · prototype

```
bool SCompositePassTree::FPassTreeItem::HasValidPassIndex() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127501)

Комментарий исходника

```
Gets whether the pass index is valid within the plate's list of passes
```

<a id="sym-127576"></a>

## SCompositePassTree::FPassTreeItem::GetPass

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 106 · prototype

```
UCompositePassBase * SCompositePassTree::FPassTreeItem::GetPass() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127502)

Комментарий исходника

```
Gets the pass object referenced by this tree item
```

<a id="sym-127577"></a>

## SCompositePassTree::FPassTreeItem::GetGroupFilterString

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 109 · prototype

```
FString SCompositePassTree::FPassTreeItem::GetGroupFilterString() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127503)

Комментарий исходника

```
If this item is a group item, gets the filter string to use for the item
```

<a id="sym-127578"></a>

## SCompositePassTree::FPassTreeItem::GetGroupIcon

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 112 · prototype

```
const FSlateBrush * SCompositePassTree::FPassTreeItem::GetGroupIcon() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127504)

Комментарий исходника

```
If this item is a group item, gets the icon to use for the item
```

<a id="sym-127579"></a>

## SCompositePassTree::FPassTreeItem::GetGroupDisplayName

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 115 · prototype

```
FText SCompositePassTree::FPassTreeItem::GetGroupDisplayName() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127505)

Комментарий исходника

```
If this item is a group item, gets the display name to use for the item
```

<a id="sym-127580"></a>

## SCompositePassTree::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 120 · function

```
SCompositePassTree::SLATE_BEGIN_ARGS(SCompositePassTree)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-127581"></a>

## SCompositePassTree::SLATE_EVENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 121 · prototype

```
SCompositePassTree::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-127582"></a>

## SCompositePassTree::OnKeyDown

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 130 · prototype

```
FReply SCompositePassTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0128.md#sym-127510)

Комментарий исходника

```
SWidget interface
```

<a id="sym-127583"></a>

## SCompositePassTree::PostUndo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 134 · prototype

```
void SCompositePassTree::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0128.md#sym-127511)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-127584"></a>

## SCompositePassTree::PostRedo

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 135 · prototype

```
void SCompositePassTree::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0128.md#sym-127512)

<a id="sym-127585"></a>

## SCompositePassTree::SelectPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 139 · prototype

```
void SCompositePassTree::SelectPasses(const TArray<UCompositePassBase * > & InPasses)
```

[Разбор связанной реализации](symbols-0128.md#sym-127513)

Комментарий исходника

```
Selects the specified passes in the pass tree
```

<a id="sym-127586"></a>

## SCompositePassTree::GetSelectedPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 142 · prototype

```
TArray<UCompositePassBase * > SCompositePassTree::GetSelectedPasses() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127515)

Комментарий исходника

```
Gets a list of currently selected passes in the pass tree
```

<a id="sym-127587"></a>

## SCompositePassTree::BindCommands

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 146 · prototype

```
void SCompositePassTree::BindCommands()
```

[Разбор связанной реализации](symbols-0128.md#sym-127516)

Комментарий исходника

```
Binds commands in the command list to callbacks
```

<a id="sym-127588"></a>

## SCompositePassTree::FillPassTreeItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 149 · prototype

```
void SCompositePassTree::FillPassTreeItems(bool bPreserveSelection=false)
```

[Разбор связанной реализации](symbols-0128.md#sym-127517)

Комментарий исходника

```
Creates any tree items needed for all passes in the plate
```

<a id="sym-127589"></a>

## SCompositePassTree::FilterPassTreeItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 152 · prototype

```
void SCompositePassTree::FilterPassTreeItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127519)

Комментарий исходника

```
Applies the current filter to the pass tree items to build a filtered list of tree items
```

<a id="sym-127590"></a>

## SCompositePassTree::RefreshGroup

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 155 · prototype

```
void SCompositePassTree::RefreshGroup(int32 InGroupIndex,bool bRefreshTreeView=true)
```

[Разбор связанной реализации](symbols-0128.md#sym-127520)

Комментарий исходника

```
Refreshes the tree items for the passes in the specified group
```

<a id="sym-127591"></a>

## SCompositePassTree::RefreshAndExpandTreeView

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 158 · prototype

```
void SCompositePassTree::RefreshAndExpandTreeView()
```

[Разбор связанной реализации](symbols-0128.md#sym-127522)

Комментарий исходника

```
Refreshes the tree view's displayed list and automatically expands all tree items
```

<a id="sym-127592"></a>

## SCompositePassTree::CreateTreeContextMenu

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 161 · prototype

```
TSharedPtr<SWidget> SCompositePassTree::CreateTreeContextMenu()
```

[Разбор связанной реализации](symbols-0128.md#sym-127523)

Комментарий исходника

```
Creates the tree view right click context menu
```

<a id="sym-127593"></a>

## SCompositePassTree::GetGlobalEnabledState

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 164 · prototype

```
ECheckBoxState SCompositePassTree::GetGlobalEnabledState() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127524)

Комментарий исходника

```
Gets the global enabled state for all passes on the plate
```

<a id="sym-127594"></a>

## SCompositePassTree::OnGlobalEnabledStateChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 167 · prototype

```
void SCompositePassTree::OnGlobalEnabledStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0128.md#sym-127527)

Комментарий исходника

```
Sets the enabled state for all passes on the plate
```

<a id="sym-127595"></a>

## SCompositePassTree::HasAnyPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 170 · prototype

```
bool SCompositePassTree::HasAnyPasses() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127526)

Комментарий исходника

```
Gets whether any passes exist across all groups
```

<a id="sym-127596"></a>

## SCompositePassTree::OnPassMoved

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 173 · prototype

```
void SCompositePassTree::OnPassMoved(const TSharedPtr<FPassTreeItem> & InTreeItem,int32 InDestGroupIndex,int InDestIndex)
```

[Разбор связанной реализации](symbols-0128.md#sym-127529)

Комментарий исходника

```
Raised when a pass has been moved via a drag drop operation
```

<a id="sym-127597"></a>

## SCompositePassTree::OnPassSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 176 · prototype

```
void SCompositePassTree::OnPassSelectionChanged(TSharedPtr<FPassTreeItem> InTreeItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0128.md#sym-127530)

Комментарий исходника

```
Raised when the selected items in the tree view have bene changed
```

<a id="sym-127598"></a>

## SCompositePassTree::OnFilterChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 179 · prototype

```
void SCompositePassTree::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0128.md#sym-127531)

Комментарий исходника

```
Raised when the active filter has been changed
```

<a id="sym-127599"></a>

## SCompositePassTree::OnPassAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 182 · prototype

```
void SCompositePassTree::OnPassAdded(const UClass * InPassClass)
```

[Разбор связанной реализации](symbols-0128.md#sym-127532)

Комментарий исходника

```
Raised when a new pass is being added
```

<a id="sym-127600"></a>

## SCompositePassTree::OnFilterNewPassType

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 185 · prototype

```
bool SCompositePassTree::OnFilterNewPassType(const UClass * InPassType) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127533)

Комментарий исходника

```
Raised when the toolbar is adding pass types to the Add Pass menu, allowing types to be filtered out
```

<a id="sym-127601"></a>

## SCompositePassTree::GetFilterStatusText

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 188 · prototype

```
FText SCompositePassTree::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127534)

Комментарий исходника

```
Gets status text based on selection and active filter
```

<a id="sym-127602"></a>

## SCompositePassTree::GetFilterStatusColor

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 191 · prototype

```
FSlateColor SCompositePassTree::GetFilterStatusColor() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127535)

Комментарий исходника

```
Gets status text color based on selection and active filter
```

<a id="sym-127603"></a>

## SCompositePassTree::OnObjectPropertyChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 194 · prototype

```
void SCompositePassTree::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0128.md#sym-127536)

Комментарий исходника

```
Raised when a property on the object has changed
```

<a id="sym-127604"></a>

## SCompositePassTree::CopySelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 197 · prototype

```
void SCompositePassTree::CopySelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127537)

Комментарий исходника

```
Generic command callbacks to handle copy, cut, paste, delete, and enable
```

<a id="sym-127605"></a>

## SCompositePassTree::CanCopySelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 198 · prototype

```
bool SCompositePassTree::CanCopySelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127538)

<a id="sym-127606"></a>

## SCompositePassTree::CutSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 199 · prototype

```
void SCompositePassTree::CutSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127540)

<a id="sym-127607"></a>

## SCompositePassTree::CanCutSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 200 · prototype

```
bool SCompositePassTree::CanCutSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127541)

<a id="sym-127608"></a>

## SCompositePassTree::PasteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 201 · prototype

```
void SCompositePassTree::PasteSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127545)

<a id="sym-127609"></a>

## SCompositePassTree::CanPasteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 202 · prototype

```
bool SCompositePassTree::CanPasteSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127546)

<a id="sym-127610"></a>

## SCompositePassTree::DuplicateSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 203 · prototype

```
void SCompositePassTree::DuplicateSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127547)

<a id="sym-127611"></a>

## SCompositePassTree::CanDuplicateSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 204 · prototype

```
bool SCompositePassTree::CanDuplicateSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127548)

<a id="sym-127612"></a>

## SCompositePassTree::DeleteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 205 · prototype

```
void SCompositePassTree::DeleteSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127549)

<a id="sym-127613"></a>

## SCompositePassTree::CanDeleteSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 206 · prototype

```
bool SCompositePassTree::CanDeleteSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127550)

<a id="sym-127614"></a>

## SCompositePassTree::RenameSelectedItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 207 · prototype

```
void SCompositePassTree::RenameSelectedItem()
```

[Разбор связанной реализации](symbols-0128.md#sym-127552)

<a id="sym-127615"></a>

## SCompositePassTree::CanRenameSelectedItem

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 208 · prototype

```
bool SCompositePassTree::CanRenameSelectedItem()
```

[Разбор связанной реализации](symbols-0128.md#sym-127553)

<a id="sym-127616"></a>

## SCompositePassTree::EnableSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 209 · prototype

```
void SCompositePassTree::EnableSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127554)

<a id="sym-127617"></a>

## SCompositePassTree::CanEnableSelectedItems

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTree.h, строка 210 · prototype

```
bool SCompositePassTree::CanEnableSelectedItems()
```

[Разбор связанной реализации](symbols-0128.md#sym-127555)

<a id="sym-127618"></a>

## SCompositePassTreePanel::Construct

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.cpp, строка 16 · function

```
void SCompositePassTreePanel::Construct(const FArguments & InArgs,const TSharedPtr<ICompositePassListOwner> & InPassListOwner)
```

AST · строки 16–55

```
18 Записывает в OnLayoutSizeChanged значение InArgs._OnLayoutSizeChanged
20 Объявляет — FDetailsViewArgs DetailsViewArgs;
21 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
22 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
23 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
24 Записывает в DetailsViewArgs.bShowScrollBar значение false
25 Записывает в DetailsViewArgs.bAllowSearch значение false
27 Записывает в DetailsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs)
28 Вызывает DetailsView->SetKeyframeHandler(MakeShared<FCompositeDetailKeyframeHandler>())
30 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( UCompositePassBase::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCompositePassBaseCustomization::MakeInstance))
34 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TreeView, SCompositePassTree, InPassListOwner) .OnSelectionChanged(this, &SCompositePassTreePanel::OnTreeViewSelectionChanged) .OnLayoutChanged_Lambda([this] { OnLayoutSizeChanged.ExecuteIfBound(); }) ] +SVerticalBox::Slot() .AutoHeight() [ DetailsView.ToSharedRef() ] ]
```

<a id="sym-127619"></a>

## SCompositePassTreePanel::Construct::__anon1ba2f4610102

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.cpp, строка 44 · function

```
SCompositePassTreePanel::Construct::__anon1ba2f4610102
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [this]
45 Вызывает OnLayoutSizeChanged.ExecuteIfBound()
```

<a id="sym-127620"></a>

## SCompositePassTreePanel::Tick

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.cpp, строка 57 · function

```
void SCompositePassTreePanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 57–82

```
59 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
70 Если (bLayoutSizeChanged)
72   Вызывает OnLayoutSizeChanged.ExecuteIfBound()
73   Записывает в bLayoutSizeChanged значение false
76 Объявляет — const int32 RowCount = DetailsView->GetPropertyRowNumbers().Num();
77 Если (CachedDetailsViewRowCount != RowCount)
79   Записывает в CachedDetailsViewRowCount значение RowCount
80   Записывает в bLayoutSizeChanged значение true
```

<a id="sym-127621"></a>

## SCompositePassTreePanel::SelectPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.cpp, строка 84 · function

```
void SCompositePassTreePanel::SelectPasses(TArray<UCompositePassBase * > & InPasses)
```

AST · строки 84–90

```
86 Если (TreeView.IsValid())
88   Вызывает TreeView->SelectPasses(InPasses)
```

<a id="sym-127622"></a>

## SCompositePassTreePanel::GetSelectedPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.cpp, строка 92 · function

```
TArray<UCompositePassBase * > SCompositePassTreePanel::GetSelectedPasses() const
```

AST · строки 92–100

```
94 Если (TreeView)
96   Возвращает TreeView->GetSelectedPasses()
99 Возвращает { }
```

<a id="sym-127623"></a>

## SCompositePassTreePanel::OnTreeViewSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.cpp, строка 102 · function

```
void SCompositePassTreePanel::OnTreeViewSelectionChanged(const TArray<UObject * > & Objects)
```

AST · строки 102–112

```
104 Если (!DetailsView.IsValid())
106   Завершает вызов без значения
109 Вызывает DetailsView->SetObjects(Objects)
111 Вызывает SCompositeEditorPanel::GetOnSelectionChanged().Broadcast()
```

<a id="sym-127624"></a>

## SCompositePassTreePanel::SLATE_BEGIN_ARGS

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.h, строка 19 · function

```
SCompositePassTreePanel::SLATE_BEGIN_ARGS(SCompositePassTreePanel)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-127625"></a>

## SCompositePassTreePanel::SLATE_EVENT

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.h, строка 20 · prototype

```
SCompositePassTreePanel::SLATE_EVENT(FSimpleDelegate,OnLayoutSizeChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-127626"></a>

## SCompositePassTreePanel::Tick

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.h, строка 26 · prototype

```
void SCompositePassTreePanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0128.md#sym-127620)

Комментарий исходника

```
SWidget interface
```

<a id="sym-127627"></a>

## SCompositePassTreePanel::SelectPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.h, строка 30 · prototype

```
void SCompositePassTreePanel::SelectPasses(TArray<UCompositePassBase * > & InPasses)
```

[Разбор связанной реализации](symbols-0128.md#sym-127621)

Комментарий исходника

```
Selects the specified passes in the pass tree
```

<a id="sym-127628"></a>

## SCompositePassTreePanel::GetSelectedPasses

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.h, строка 33 · prototype

```
TArray<UCompositePassBase * > SCompositePassTreePanel::GetSelectedPasses() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127622)

Комментарий исходника

```
Gets a list of currently selected passes in the pass tree
```

<a id="sym-127629"></a>

## SCompositePassTreePanel::OnTreeViewSelectionChanged

Plugins/Compositing/Composite/Source/CompositeEditor/Private/UI/SCompositePassTreePanel.h, строка 37 · prototype

```
void SCompositePassTreePanel::OnTreeViewSelectionChanged(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0128.md#sym-127623)

Комментарий исходника

```
Raised when the selected items in the tree view have changed
```

<a id="sym-127630"></a>

## FScopedSequencerAutoKeySuppression::FScopedSequencerAutoKeySuppression

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Util/CompositeSequencerAutoKeySuppression.h, строка 19 · function

```
FScopedSequencerAutoKeySuppression::FScopedSequencerAutoKeySuppression()
```

AST · строки 19–29

```
21 Перебор — for (const TWeakPtr<ISequencer>& Weak : FLevelEditorSequencerIntegration::Get().GetSequencers())
23   Если (TSharedPtr<ISequencer> Pinned = Weak.Pin())
25     Вызывает CachedModes.Emplace(Weak, Pinned->GetAllowEditsMode())
26     Вызывает Pinned->SetAllowEditsMode(EAllowEditsMode::AllowLevelEditsOnly)
```

<a id="sym-127631"></a>

## FScopedSequencerAutoKeySuppression::~FScopedSequencerAutoKeySuppression

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Util/CompositeSequencerAutoKeySuppression.h, строка 31 · function

```
FScopedSequencerAutoKeySuppression::~FScopedSequencerAutoKeySuppression()
```

AST · строки 31–40

```
33 Перебор — for (TPair<TWeakPtr<ISequencer>, EAllowEditsMode>& Entry : CachedModes)
35   Если (TSharedPtr<ISequencer> Pinned = Entry.Key.Pin())
37     Вызывает Pinned->SetAllowEditsMode(Entry.Value)
```

<a id="sym-127632"></a>

## FScopedSequencerAutoKeySuppression::FScopedSequencerAutoKeySuppression

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Util/CompositeSequencerAutoKeySuppression.h, строка 42 · prototype

```
FScopedSequencerAutoKeySuppression::FScopedSequencerAutoKeySuppression(const FScopedSequencerAutoKeySuppression &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-127633"></a>

## FScopedSequencerAutoKeySuppression::operator =

Plugins/Compositing/Composite/Source/CompositeEditor/Private/Util/CompositeSequencerAutoKeySuppression.h, строка 43 · prototype

```
FScopedSequencerAutoKeySuppression & FScopedSequencerAutoKeySuppression::operator =(const FScopedSequencerAutoKeySuppression &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-127634"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCompositeEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for this module.
```

<a id="sym-127635"></a>

## FCompositeEditorModule::FCompositeEditorModule

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 21 · prototype

```
FCompositeEditorModule::FCompositeEditorModule()
```

[Разбор связанной реализации](symbols-0127.md#sym-126721)

<a id="sym-127636"></a>

## FCompositeEditorModule::~FCompositeEditorModule

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 22 · prototype

```
FCompositeEditorModule::~FCompositeEditorModule()
```

[Разбор связанной реализации](symbols-0127.md#sym-126722)

<a id="sym-127637"></a>

## FCompositeEditorModule::StartupModule

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 25 · prototype

```
void FCompositeEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0127.md#sym-126723)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-127638"></a>

## FCompositeEditorModule::ShutdownModule

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 26 · prototype

```
void FCompositeEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0127.md#sym-126724)

<a id="sym-127639"></a>

## FCompositeEditorModule::OnPostEngineInit

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 30 · prototype

```
void FCompositeEditorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0127.md#sym-126725)

Комментарий исходника

```
Called after the engine has initialized.
```

<a id="sym-127640"></a>

## FCompositeEditorModule::OnLevelActorAdded

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 33 · prototype

```
void FCompositeEditorModule::OnLevelActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-0127.md#sym-126726)

Комментарий исходника

```
Called when an Actor has been added to a level.
```

<a id="sym-127641"></a>

## FCompositeEditorModule::TriggerHoldoutCompositeWarning

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 36 · prototype

```
void FCompositeEditorModule::TriggerHoldoutCompositeWarning(const class UHoldoutCompositeComponent * InComponent)
```

[Разбор связанной реализации](symbols-0127.md#sym-126727)

Комментарий исходника

```
Callback to trigger warnings when an holdout composite component is created with a composite actor.
```

<a id="sym-127642"></a>

## FCompositeEditorModule::RegisterTabSpawners

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 39 · prototype

```
void FCompositeEditorModule::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0127.md#sym-126728)

Комментарий исходника

```
Register tab spawners.
```

<a id="sym-127643"></a>

## FCompositeEditorModule::UnregisterTabSpawners

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 42 · prototype

```
void FCompositeEditorModule::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0127.md#sym-126730)

Комментарий исходника

```
Unregister tab spawners.
```

<a id="sym-127644"></a>

## FCompositeEditorModule::RegisterCustomizations

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 44 · prototype

```
void FCompositeEditorModule::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-0127.md#sym-126731)

<a id="sym-127645"></a>

## FCompositeEditorModule::UnregisterCustomizations

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 45 · prototype

```
void FCompositeEditorModule::UnregisterCustomizations()
```

[Разбор связанной реализации](symbols-0127.md#sym-126732)

<a id="sym-127646"></a>

## FCompositeEditorModule::RegisterConcertApplyListener

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 48 · prototype

```
void FCompositeEditorModule::RegisterConcertApplyListener()
```

[Разбор связанной реализации](symbols-0127.md#sym-126733)

Комментарий исходника

```
Subscribe to Concert apply notifications to suppress Sequencer auto-key on the receiving editor.
```

<a id="sym-127647"></a>

## FCompositeEditorModule::UnregisterConcertApplyListener

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 51 · prototype

```
void FCompositeEditorModule::UnregisterConcertApplyListener()
```

[Разбор связанной реализации](symbols-0127.md#sym-126734)

Комментарий исходника

```
Unsubscribe and release any held suppression.
```

<a id="sym-127648"></a>

## FCompositeEditorModule::OnConcertApplyTransaction

Plugins/Compositing/Composite/Source/CompositeEditor/Public/CompositeEditorModule.h, строка 54 · prototype

```
void FCompositeEditorModule::OnConcertApplyTransaction(ETransactionNotification InNotification,const bool bIsSnapshot)
```

[Разбор связанной реализации](symbols-0127.md#sym-126735)

Комментарий исходника

```
Holds the Sequencer auto-key suppression for the duration of a Concert apply (Begin -> construct, End -> reset).
```

<a id="sym-127649"></a>

## CoverageCombined

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 4 · function

```
float CoverageCombined(float As,float Ad)
```

AST · строки 4–7

```
6 Возвращает As * Ad
```

<a id="sym-127650"></a>

## CoverageSrcOnly

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 10 · function

```
float CoverageSrcOnly(float As,float Ad)
```

AST · строки 10–13

```
12 Возвращает As * (1 - Ad)
```

<a id="sym-127651"></a>

## CoverageDstOnly

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 16 · function

```
float CoverageDstOnly(float As,float Ad)
```

AST · строки 16–19

```
18 Возвращает Ad * (1 - As)
```

<a id="sym-127652"></a>

## CoverageWeights

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 22 · function

```
float3 CoverageWeights(float As,float Ad)
```

AST · строки 22–29

```
24 Возвращает float3( CoverageCombined(As, Ad), CoverageSrcOnly(As, Ad), CoverageDstOnly(As, Ad) )
```

<a id="sym-127653"></a>

## Unpremult

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 32 · function

```
float3 Unpremult(float4 Color)
```

Возвращает результат select с аргументами Color.a > 0.0f, Color.rgb / Color.a, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает select(Color.a > 0.0f, Color.rgb / Color.a, 0.0f)
```

<a id="sym-127654"></a>

## ScreenBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 38 · function

```
float4 ScreenBlend(float4 Src,float4 Dst)
```

AST · строки 38–49

```
40 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
41 Объявляет — float3 SrcU = Unpremult(Src);
42 Объявляет — float3 DstU = Unpremult(Dst);
43 Объявляет — float3 Blend = SrcU + DstU - SrcU * DstU;
45 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127655"></a>

## OverlayBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 52 · function

```
float4 OverlayBlend(float4 Src,float4 Dst)
```

AST · строки 52–63

```
54 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
55 Объявляет — float3 SrcU = Unpremult(Src);
56 Объявляет — float3 DstU = Unpremult(Dst);
57 Объявляет — float3 Blend = select(DstU <= 0.5f, 2 * SrcU * DstU, 1 - 2 * (1 - SrcU) * (1 - DstU));
59 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127656"></a>

## DarkenBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 66 · function

```
float4 DarkenBlend(float4 Src,float4 Dst)
```

AST · строки 66–77

```
68 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
69 Объявляет — float3 SrcU = Unpremult(Src);
70 Объявляет — float3 DstU = Unpremult(Dst);
71 Объявляет — float3 Blend = min(SrcU, DstU);
73 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127657"></a>

## LightenBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 80 · function

```
float4 LightenBlend(float4 Src,float4 Dst)
```

AST · строки 80–91

```
82 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
83 Объявляет — float3 SrcU = Unpremult(Src);
84 Объявляет — float3 DstU = Unpremult(Dst);
85 Объявляет — float3 Blend = max(SrcU, DstU);
87 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127658"></a>

## ColorDodgeBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 93 · function

```
float ColorDodgeBlend(float Src,float Dst)
```

AST · строки 93–107

```
95 Если (Dst <= 0)
97   Возвращает 0
99 Иначе
99   Если (Dst > 0 && Dst < 1)
101     Возвращает select(Src < 1, min(1, Dst / (1 - Src)), 1.0f)
103   Иначе
105     Возвращает 1
```

<a id="sym-127659"></a>

## ColorDodgeBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 110 · function

```
float4 ColorDodgeBlend(float4 Src,float4 Dst)
```

AST · строки 110–125

```
112 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
113 Объявляет — float3 SrcU = Unpremult(Src);
114 Объявляет — float3 DstU = Unpremult(Dst);
115 Объявляет — float3 Blend = float3( ColorDodgeBlend(SrcU.r, DstU.r), ColorDodgeBlend(SrcU.g, DstU.g), ColorDodgeBlend(SrcU.b, DstU.b) );
121 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127660"></a>

## ColorBurnBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 127 · function

```
float ColorBurnBlend(float Src,float Dst)
```

AST · строки 127–141

```
129 Если (Dst <= 0)
131   Возвращает 0
133 Иначе
133   Если (Dst > 0 && Dst < 1)
135     Возвращает select(Src > 0, 1 - min(1, (1 - Dst) / Src), 0.0f)
137   Иначе
139     Возвращает 1
```

<a id="sym-127661"></a>

## ColorBurnBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 144 · function

```
float4 ColorBurnBlend(float4 Src,float4 Dst)
```

AST · строки 144–159

```
146 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
147 Объявляет — float3 SrcU = Unpremult(Src);
148 Объявляет — float3 DstU = Unpremult(Dst);
149 Объявляет — float3 Blend = float3( ColorBurnBlend(SrcU.r, DstU.r), ColorBurnBlend(SrcU.g, DstU.g), ColorBurnBlend(SrcU.b, DstU.b) );
155 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127662"></a>

## HardLightBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 162 · function

```
float4 HardLightBlend(float4 Src,float4 Dst)
```

AST · строки 162–173

```
164 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
165 Объявляет — float3 SrcU = Unpremult(Src);
166 Объявляет — float3 DstU = Unpremult(Dst);
167 Объявляет — float3 Blend = select(SrcU <= 0.5, 2 * SrcU * DstU, 1.0 - 2.0 * (1.0 - SrcU) * (1.0 - DstU));
169 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127663"></a>

## SoftLightBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 175 · function

```
float SoftLightBlend(float Src,float Dst)
```

AST · строки 175–189

```
177 Если (Src <= 0.5)
179   Возвращает Dst - (1 - 2 * Src) * Dst * (1 - Dst)
181 Иначе
181   Если (Src > 0.5 && Dst <= 0.25)
183     Возвращает Dst + (2 * Src - 1) * Dst * ((16 * Dst - 12) * Dst + 3)
185   Иначе
187     Возвращает Dst + (2 * Src - 1) * (sqrt(Dst) - Dst)
```

<a id="sym-127664"></a>

## SoftLightBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 192 · function

```
float4 SoftLightBlend(float4 Src,float4 Dst)
```

AST · строки 192–207

```
194 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
195 Объявляет — float3 SrcU = Unpremult(Src);
196 Объявляет — float3 DstU = Unpremult(Dst);
197 Объявляет — float3 Blend = float3( SoftLightBlend(SrcU.r, DstU.r), SoftLightBlend(SrcU.g, DstU.g), SoftLightBlend(SrcU.b, DstU.b) );
203 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127665"></a>

## DifferenceBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 210 · function

```
float4 DifferenceBlend(float4 Src,float4 Dst)
```

AST · строки 210–221

```
212 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
213 Объявляет — float3 SrcU = Unpremult(Src);
214 Объявляет — float3 DstU = Unpremult(Dst);
215 Объявляет — float3 Blend = abs(DstU - SrcU);
217 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127666"></a>

## ExclusionBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreBlending.ush, строка 224 · function

```
float4 ExclusionBlend(float4 Src,float4 Dst)
```

AST · строки 224–235

```
226 Объявляет — float3 W = CoverageWeights(Src.a, Dst.a);
227 Объявляет — float3 SrcU = Unpremult(Src);
228 Объявляет — float3 DstU = Unpremult(Dst);
229 Объявляет — float3 Blend = SrcU + DstU - 2 * SrcU * DstU;
231 Возвращает float4( Blend * W.x + SrcU * W.y + DstU * W.z, W.x + W.y + W.z )
```

<a id="sym-127667"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 48 · prototype

```
Input SCREEN_PASS_TEXTURE_VIEWPORT(Output)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-127668"></a>

## InvertAlpha

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 64 · function

```
float InvertAlpha(float InAlpha,uint bInvert)
```

Возвращает результат select с аргументами bInvert > 0u, 1.0f - InAlpha, InAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает select(bInvert > 0u, 1.0f - InAlpha, InAlpha)
```

<a id="sym-127669"></a>

## GetTileArrayIndexFromPixelOffset

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 112 · function

```
uint GetTileArrayIndexFromPixelOffset(in uint2 GroupThreadId,in int2 PixelOffset)
```

AST · строки 112–116

```
114 Объявляет — uint2 TilePos = GroupThreadId + uint2(PixelOffset + LDS_TILE_BORDER_SIZE);
115 Возвращает TilePos.x + TilePos.y * (LDS_TILE_BORDER_SIZE * 2 + TILE_SIZE)
```

<a id="sym-127670"></a>

## SampleCachedColors

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 118 · function

```
float4 SampleCachedColors(in uint2 GroupThreadId,int2 PixelOffset=int2 (0,0))
```

AST · строки 118–121

```
120 Возвращает SharedColor[GetTileArrayIndexFromPixelOffset(GroupThreadId, PixelOffset)]
```

<a id="sym-127671"></a>

## SafeRcp

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 123 · function

```
float SafeRcp(float x)
```

AST · строки 123–126

```
125 Возвращает x > 0.0 ? rcp(x) : 0.0
```

<a id="sym-127672"></a>

## Opacify

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 129 · function

```
float4 Opacify(float4 InColor)
```

AST · строки 129–133

```
131 Обновляет InColor.xyz операцией *= с SafeRcp(saturate(InColor.a))
132 Возвращает float4(InColor.xyz, 1.0f)
```

<a id="sym-127673"></a>

## AlphaCoupledThresholdedStep

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 146 · function

```
float4 AlphaCoupledThresholdedStep(float4 TexelColor,uint2 GroupThreadId)
```

AST с фрагментами · строки 146–181

```
148 Ветка препроцессора — #if MORPHOLOGY_ERODE
149   Объявляет — BRANCH if (TexelColor.a > 1.0f - AlphaThreshold)
152   Объявляет — UNROLL for (int i = 0;
153   Операция — i < KERNEL_COUNT
153   Фрагмент с неоднозначным синтаксисом — i++)
155   Объявляет — float4 NeighborColor = SampleCachedColors(GroupThreadId, kOffsets[i]);
156   Если (InvertAlpha(NeighborColor.a, bInvertedAlpha) < AlphaThreshold)
158     Записывает в TexelColor значение float4(0.0f, 0.0f, 0.0f, 0.0f)
159     Выходит из ближайшего цикла или switch — break;
163   Ветка препроцессора — #else
164     Объявляет — BRANCH if (TexelColor.a < AlphaThreshold)
167     Объявляет — UNROLL for (int i = 0;
168     Операция — i < KERNEL_COUNT
168     Фрагмент с неоднозначным синтаксисом — i++)
170     Объявляет — float4 OffsetColor = SampleCachedColors(GroupThreadId, kOffsets[i]);
171     Объявляет — float OffsetOpacity = InvertAlpha(OffsetColor.a, bInvertedAlpha);
172     Если (OffsetOpacity > TexelColor.a)
174       Записывает в TexelColor значение float4(OffsetColor.rgb, OffsetOpacity)
175       Выходит из ближайшего цикла или switch — break;
180 Возвращает TexelColor
```

<a id="sym-127674"></a>

## AlphaOnlyThresholdedStep

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 184 · function

```
float AlphaOnlyThresholdedStep(float SelfAlpha,uint2 GroupThreadId)
```

AST с фрагментами · строки 184–216

```
186 Ветка препроцессора — #if MORPHOLOGY_ERODE
187   Объявляет — BRANCH if (SelfAlpha > 1.0f - AlphaThreshold)
190   Объявляет — UNROLL for (int i = 0;
191   Операция — i < KERNEL_COUNT
191   Фрагмент с неоднозначным синтаксисом — i++)
193   Объявляет — float na = InvertAlpha(SampleCachedColors(GroupThreadId, kOffsets[i]).a, bInvertedAlpha);
194   Если (na < AlphaThreshold)
196     Возвращает 0.0f
200   Ветка препроцессора — #else
201     Объявляет — BRANCH if (SelfAlpha < AlphaThreshold)
204     Объявляет — UNROLL for (int i = 0;
205     Операция — i < KERNEL_COUNT
205     Фрагмент с неоднозначным синтаксисом — i++)
207     Объявляет — float na = InvertAlpha(SampleCachedColors(GroupThreadId, kOffsets[i]).a, bInvertedAlpha);
208     Если (na > SelfAlpha)
210       Возвращает na
215 Возвращает SelfAlpha
```

<a id="sym-127675"></a>

## PerChannelThresholdedStep

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 220 · function

```
float PerChannelThresholdedStep(float SelfValue,uint2 GroupThreadId,uint Channel)
```

AST с фрагментами · строки 220–252

```
222 Ветка препроцессора — #if MORPHOLOGY_ERODE
223   Объявляет — BRANCH if (SelfValue > 1.0f - AlphaThreshold)
226   Объявляет — UNROLL for (int i = 0;
227   Операция — i < KERNEL_COUNT
227   Фрагмент с неоднозначным синтаксисом — i++)
229   Объявляет — float nv = SampleCachedColors(GroupThreadId, kOffsets[i])[Channel];
230   Если (nv < AlphaThreshold)
232     Возвращает 0.0f
236   Ветка препроцессора — #else
237     Объявляет — BRANCH if (SelfValue < AlphaThreshold)
240     Объявляет — UNROLL for (int i = 0;
241     Операция — i < KERNEL_COUNT
241     Фрагмент с неоднозначным синтаксисом — i++)
243     Объявляет — float nv = SampleCachedColors(GroupThreadId, kOffsets[i])[Channel];
244     Если (nv >= AlphaThreshold)
246       Возвращает nv
251 Возвращает SelfValue
```

<a id="sym-127676"></a>

## MinMaxKernelGeneral

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 258 · function

```
float4 MinMaxKernelGeneral(float4 TexelColor,uint2 GroupThreadId)
```

AST с фрагментами · строки 258–300

```
261 Объявляет — float3 AlphaWinnerRGB = TexelColor.rgb;
262 Объявляет — float BestAlpha = TexelColor.a;
264 Объявляет — UNROLL for (int i = 0;
265 Операция — i < KERNEL_COUNT
265 Фрагмент с неоднозначным синтаксисом — i++)
267 Объявляет — float4 n = SampleCachedColors(GroupThreadId, kOffsets[i]);
268 Записывает в n.a значение InvertAlpha(n.a, bInvertedAlpha)
269 Ветка препроцессора — #if MORPHOLOGY_ERODE
270   Если ((ChannelMask & 0x1u) != 0u)
270     Записывает в TexelColor.r значение min(TexelColor.r, n.r)
271   Если ((ChannelMask & 0x2u) != 0u)
271     Записывает в TexelColor.g значение min(TexelColor.g, n.g)
272   Если ((ChannelMask & 0x4u) != 0u)
272     Записывает в TexelColor.b значение min(TexelColor.b, n.b)
273   Если ((ChannelMask & 0x8u) != 0u)
275     Если (n.a < BestAlpha)
275       Записывает в BestAlpha значение n.a
275       Записывает в AlphaWinnerRGB значение n.rgb
277   Ветка препроцессора — #else
278     Если ((ChannelMask & 0x1u) != 0u)
278       Записывает в TexelColor.r значение max(TexelColor.r, n.r)
279     Если ((ChannelMask & 0x2u) != 0u)
279       Записывает в TexelColor.g значение max(TexelColor.g, n.g)
280     Если ((ChannelMask & 0x4u) != 0u)
280       Записывает в TexelColor.b значение max(TexelColor.b, n.b)
281     Если ((ChannelMask & 0x8u) != 0u)
283       Если (n.a > BestAlpha)
283         Записывает в BestAlpha значение n.a
283         Записывает в AlphaWinnerRGB значение n.rgb
288 Если ((ChannelMask & 0x8u) != 0u)
290   Записывает в TexelColor.a значение BestAlpha
291   Если (bCarryRGBWithAlpha != 0u)
293     Если ((ChannelMask & 0x1u) == 0u)
293       Записывает в TexelColor.r значение AlphaWinnerRGB.r
294     Если ((ChannelMask & 0x2u) == 0u)
294       Записывает в TexelColor.g значение AlphaWinnerRGB.g
295     Если ((ChannelMask & 0x4u) == 0u)
295       Записывает в TexelColor.b значение AlphaWinnerRGB.b
299 Возвращает TexelColor
```

<a id="sym-127677"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDilate.usf, строка 346 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-127678"></a>

## Reinhard

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDisplayTransform.usf, строка 18 · function

```
float3 Reinhard(float3 ColorHDR,float K=R_K)
```

AST · строки 18–21

```
20 Возвращает ColorHDR / (ColorHDR + K)
```

<a id="sym-127679"></a>

## InvReinhard

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDisplayTransform.usf, строка 24 · function

```
float3 InvReinhard(float3 ColorSDR,float K=R_K)
```

AST · строки 24–27

```
26 Возвращает K * ColorSDR / saturate(1.0 - ColorSDR)
```

<a id="sym-127680"></a>

## GammaEncode

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDisplayTransform.usf, строка 30 · function

```
float3 GammaEncode(float3 Color)
```

Возвращает результат pow с аргументами Color, InvGamma. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает pow(Color, InvGamma)
```

<a id="sym-127681"></a>

## GammaDecode

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreDisplayTransform.usf, строка 36 · function

```
float3 GammaDecode(float3 Color)
```

Возвращает результат pow с аргументами Color, Gamma. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает pow(Color, Gamma)
```

<a id="sym-127682"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 42 · prototype

```
Input0 SCREEN_PASS_TEXTURE_VIEWPORT(Input1)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-127683"></a>

## INPUT_PASS_TEXTURE

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 57 · prototype

```
INPUT_PASS_TEXTURE(Tex1)
```

[Одноимённые определения макроса](macros.md#macro-687)

<a id="sym-127684"></a>

## Decode

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 71 · function

```
float3 Decode(float3 InColor,uint InEncoding)
```

AST с фрагментами · строки 71–87

```
74 Объявляет — BRANCH if(InEncoding == ESourceEncoding_Gamma)
77 Возвращает pow(InColor, DisplayGamma.x)
79 Объявляет — else if(InEncoding == ESourceEncoding_sRGB)
81 Возвращает sRGBToLinear(InColor)
83 Операция — else { return InColor; }
```

<a id="sym-127685"></a>

## Encode

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 89 · function

```
float3 Encode(float3 InColor,uint InEncoding)
```

AST с фрагментами · строки 89–104

```
91 Объявляет — BRANCH if(InEncoding == ESourceEncoding_Gamma)
94 Возвращает pow(InColor, DisplayGamma.y)
96 Объявляет — else if(InEncoding == ESourceEncoding_sRGB)
98 Возвращает LinearToSrgb(InColor)
100 Операция — else { return InColor; }
```

<a id="sym-127686"></a>

## CalcInputUVs

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 106 · function

```
float2 CalcInputUVs(float2 ViewportUV,float2 ViewportSize,float2 ViewportMin,float2 ExtentInverse,uint DistortionUVType)
```

AST с фрагментами · строки 106–121

```
108 Ветка препроцессора — #if USE_DISTORTION
109   Объявляет — BRANCH if(DistortionUVType == EDistortionUV_Distorted)
112   Записывает в ViewportUV значение ApplyLensDistortionOnViewportUV(DistortingDisplacementTexture, DistortingDisplacementSampler, ViewportUV)
114   Объявляет — else if(DistortionUVType == EDistortionUV_Undistorted)
116   Записывает в ViewportUV значение ApplyLensDistortionOnViewportUV(UndistortingDisplacementTexture, UndistortingDisplacementSampler, ViewportUV)
120 Возвращает (ViewportUV * ViewportSize + ViewportMin) * ExtentInverse
```

<a id="sym-127687"></a>

## GetOpacity

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 123 · function

```
float GetOpacity(float InAlpha,uint bInvertedAlpha)
```

Возвращает результат select с аргументами bInvertedAlpha > 0, 1.0 - InAlpha, InAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает select(bInvertedAlpha > 0, 1.0 - InAlpha, InAlpha)
```

<a id="sym-127688"></a>

## SafeDiv

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 128 · function

```
float SafeDiv(float A,float B)
```

AST · строки 128–131

```
130 Возвращает B == 0.0 ? 0.0 : A / B
```

<a id="sym-127689"></a>

## SafeDiv

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 133 · function

```
float4 SafeDiv(float4 A,float4 B)
```

AST · строки 133–141

```
135 Возвращает float4( SafeDiv(A[0], B[0]), SafeDiv(A[1], B[1]), SafeDiv(A[2], B[2]), SafeDiv(A[3], B[3]) )
```

<a id="sym-127690"></a>

## BiasedDiv

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 144 · function

```
float4 BiasedDiv(float4 A,float4 B,float Eps)
```

AST · строки 144–147

```
146 Возвращает max(0.0, (A + Eps) / (B + Eps))
```

<a id="sym-127691"></a>

## EncodeForDisplayBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 150 · function

```
float3 EncodeForDisplayBlend(float4 Color)
```

AST · строки 150–153

```
152 Возвращает LinearToSrgb(Unpremult(Color)) * Color.a
```

<a id="sym-127692"></a>

## DecodeFromDisplayBlend

Plugins/Compositing/CompositeCore/Shaders/Private/CompositeCoreMerge.usf, строка 156 · function

```
float3 DecodeFromDisplayBlend(float4 Color)
```

AST · строки 156–159

```
158 Возвращает sRGBToLinear(Unpremult(Color)) * Color.a
```

<a id="sym-127693"></a>

## DEFINE_LOG_CATEGORY

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogCompositeCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-127694"></a>

## FCompositeCoreModule::StartupModule

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreModule.cpp, строка 17 · function

```
void FCompositeCoreModule::StartupModule()
```

AST · строки 17–28

```
19 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/CompositeCore"), FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("CompositeCore"))->GetBaseDir(), TEXT("Shaders")))
22 Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/CompositeCore.CompositeCorePluginSettings"), *GEngineIni, ECVF_SetByProjectSetting)
24 Если (IsHDREnabled())
26   Вызывает UE_LOGF(LogCompositeCore, Warning, "Composite pipeline disabled: HDR mode is not currently supported.")
```

<a id="sym-127695"></a>

## FCompositeCoreModule::ShutdownModule

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreModule.cpp, строка 30 · function

```
void FCompositeCoreModule::ShutdownModule()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-127696"></a>

## FCompositeCoreCustomRenderPass::IMPLEMENT_CUSTOM_RENDER_PASS

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 37 · prototype

```
FCompositeCoreCustomRenderPass::IMPLEMENT_CUSTOM_RENDER_PASS(FCompositeCoreCustomRenderPass)
```

[Одноимённые определения макроса](macros.md#macro-634)

<a id="sym-127697"></a>

## FCompositeCoreCustomRenderPass::FCompositeCoreCustomRenderPass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 39 · function

```
FCompositeCoreCustomRenderPass::FCompositeCoreCustomRenderPass(const FIntPoint & InRenderTargetSize,FCompositeCoreSceneViewExtension * InParentExtension,const FSceneView & InView,const UE::CompositeCore::FBuiltInRenderPassOptions & InOptions)
```

AST · строки 39–47

```
40 Инициализирует — : FCustomRenderPassBase(TEXT("CompositeCoreCustomRenderPass"), ERenderMode::DepthAndBasePass, ERenderOutput::SceneColorAndAlpha, InRenderTargetSize) , ParentExtension(InParentExtension) , ViewId(InView.GetViewKey()) , ViewFeatureLevel(InView.GetFeatureLevel()) , Inputs({ InOptions.DilationSize, InOptions.bOpacifyOutput })
46 Записывает в bSceneColorWithTranslucent значение true
```

<a id="sym-127698"></a>

## FCompositeCoreCustomRenderPass::OnPreRender

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 49 · function

```
void FCompositeCoreCustomRenderPass::OnPreRender(FRDGBuilder & GraphBuilder)
```

AST · строки 49–54

```
51 Объявляет — const FRDGTextureDesc TextureDesc = FRDGTextureDesc::Create2D(RenderTargetSize, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
52 Записывает в RenderTargetTexture значение GraphBuilder.CreateTexture(TextureDesc, TEXT("CompositeCoreCustomTexture"))
53 Вызывает AddClearRenderTargetPass(GraphBuilder, RenderTargetTexture, FLinearColor::Black, FIntRect(FInt32Point(), RenderTargetSize))
```

<a id="sym-127699"></a>

## FCompositeCoreCustomRenderPass::OnPostRender

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 56 · function

```
void FCompositeCoreCustomRenderPass::OnPostRender(FRDGBuilder & GraphBuilder)
```

AST · строки 56–64

```
58 Объявляет — const FRDGTextureDesc TextureDesc = FRDGTextureDesc::Create2D(RenderTargetTexture->Desc.Extent, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_UAV | TexCreate_ShaderResource | TexCreate_RenderTargetable);
59 Объявляет — FRDGTextureRef Output = GraphBuilder.CreateTexture(TextureDesc, TEXT("CompositeCoreProcessedTexture"));
61 Вызывает UE::CompositeCore::Private::AddDilatePass(GraphBuilder, RenderTargetTexture, Output, ViewFeatureLevel, Inputs)
63 Вызывает ParentExtension->CollectCustomRenderTarget(ViewId, GraphBuilder.ConvertToExternalTexture(Output))
```

<a id="sym-127700"></a>

## FCompositeCoreSceneViewExtension::FCompositeCoreSceneViewExtension

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 74 · function

```
FCompositeCoreSceneViewExtension::FCompositeCoreSceneViewExtension(const FAutoRegister & AutoReg,UWorld * InWorld)
```

AST · строки 74–77

```
75 Инициализирует — : FWorldSceneViewExtension(AutoReg, InWorld)
76 Пустое тело функции.
```

<a id="sym-127701"></a>

## FCompositeCoreSceneViewExtension::~FCompositeCoreSceneViewExtension

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 79 · prototype

```
FCompositeCoreSceneViewExtension::~FCompositeCoreSceneViewExtension()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-127702"></a>

## FCompositeCoreSceneViewExtension::RegisterPrimitives_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 81 · function

```
void FCompositeCoreSceneViewExtension::RegisterPrimitives_GameThread(const TArray<UPrimitiveComponent * > & InPrimitiveComponents,ECompositeCoreHoldoutManagement HoldoutManagement)
```

AST · строки 81–103

```
83 Вызывает check(IsInGameThread())
85 Перебор — for (UPrimitiveComponent* InPrimitiveComponent : InPrimitiveComponents)
87   Если (!IsValid(InPrimitiveComponent))
89     Переходит к следующей итерации — continue;
92   Если (!CompositePrimitives.Contains(InPrimitiveComponent))
94     Вызывает CompositePrimitives.Add(InPrimitiveComponent)
97   Если (HoldoutManagement == ECompositeCoreHoldoutManagement::Automatic && !InPrimitiveComponent->bHoldout)
99     Вызывает InPrimitiveComponent->Modify()
100     Вызывает InPrimitiveComponent->SetHoldout(true)
```

<a id="sym-127703"></a>

## FCompositeCoreSceneViewExtension::UnregisterPrimitives_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 105 · function

```
void FCompositeCoreSceneViewExtension::UnregisterPrimitives_GameThread(const TArray<UPrimitiveComponent * > & InPrimitiveComponents,ECompositeCoreHoldoutManagement HoldoutManagement)
```

AST · строки 105–127

```
107 Вызывает check(IsInGameThread())
109 Перебор — for (UPrimitiveComponent* InPrimitiveComponent : InPrimitiveComponents)
111   Если (!IsValid(InPrimitiveComponent))
113     Переходит к следующей итерации — continue;
116   Если (CompositePrimitives.Contains(InPrimitiveComponent))
118     Вызывает CompositePrimitives.Remove(InPrimitiveComponent)
121   Если (HoldoutManagement == ECompositeCoreHoldoutManagement::Automatic && InPrimitiveComponent->bHoldout)
123     Вызывает InPrimitiveComponent->Modify()
124     Вызывает InPrimitiveComponent->SetHoldout(false)
```

<a id="sym-127704"></a>

## FCompositeCoreSceneViewExtension::SetRenderWork_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 129 · function

```
void FCompositeCoreSceneViewExtension::SetRenderWork_GameThread(UE::CompositeCore::FRenderWork && InWork)
```

AST · строки 129–151

```
131 Записывает в bHasCustomRenderWork значение !InWork.IsEmpty()
132 Записывает в MainRenderMode значение MoveTemp(InWork.MainRenderMode)
134 Записывает в AllowedViewModes значение InWork.AllowedViewModes
135 Записывает в ActiveViewportFilter значение InWork.ActiveViewportFilter
136 Записывает в SceneCapturesUpdateQueue значение MoveTemp(InWork.SceneCapturesUpdateQueue)
142 Вызывает ENQUEUE_RENDER_COMMAND(CopyCompositeCoreRenderWork)( [FrameWork = MoveTemp(InWork), WeakThis = AsWeak()](FRHICommandListImmediate& RHICmdList) mutable { TSharedPtr<FCompositeCoreSceneViewExtension> SVE = StaticCastSharedPtr<FCompositeCoreSceneViewExtension>(WeakThis.Pin()); if (SVE.IsValid()) { SVE->RenderWork_RenderThread = MoveTemp(FrameWork); } })
```

<a id="sym-127705"></a>

## FCompositeCoreSceneViewExtension::SetRenderWork_GameThread::__anonc3df06440102

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 144 · function

```
FCompositeCoreSceneViewExtension::SetRenderWork_GameThread::__anonc3df06440102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 144–150

```
143 Захват лямбды — [FrameWork = MoveTemp(InWork), WeakThis = AsWeak()]
145 Объявляет — TSharedPtr<FCompositeCoreSceneViewExtension> SVE = StaticCastSharedPtr<FCompositeCoreSceneViewExtension>(WeakThis.Pin());
146 Если (SVE.IsValid())
148   Записывает в SVE->RenderWork_RenderThread значение MoveTemp(FrameWork)
```

<a id="sym-127706"></a>

## FCompositeCoreSceneViewExtension::ResetRenderWork_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 153 · function

```
void FCompositeCoreSceneViewExtension::ResetRenderWork_GameThread()
```

AST · строки 153–170

```
155 Записывает в bHasCustomRenderWork значение false
156 Вызывает MainRenderMode.Reset()
157 Вызывает AllowedViewModes.Reset()
158 Вызывает ActiveViewportFilter.Reset()
159 Вызывает SceneCapturesUpdateQueue.Reset()
161 Вызывает ENQUEUE_RENDER_COMMAND(CopyCompositeCoreRenderWork)( [WeakThis = AsWeak()](FRHICommandListImmediate& RHICmdList) { TSharedPtr<FCompositeCoreSceneViewExtension> SVE = StaticCastSharedPtr<FCompositeCoreSceneViewExtension>(WeakThis.Pin()); if (SVE.IsValid()) { SVE->RenderWork_RenderThread.Reset(); } })
```

<a id="sym-127707"></a>

## FCompositeCoreSceneViewExtension::ResetRenderWork_GameThread::__anonc3df06440202

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 163 · function

```
FCompositeCoreSceneViewExtension::ResetRenderWork_GameThread::__anonc3df06440202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 163–169

```
162 Захват лямбды — [WeakThis = AsWeak()]
164 Объявляет — TSharedPtr<FCompositeCoreSceneViewExtension> SVE = StaticCastSharedPtr<FCompositeCoreSceneViewExtension>(WeakThis.Pin());
165 Если (SVE.IsValid())
167   Вызывает SVE->RenderWork_RenderThread.Reset()
```

<a id="sym-127708"></a>

## FCompositeCoreSceneViewExtension::SetBuiltInRenderPassOptions_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 172 · function

```
void FCompositeCoreSceneViewExtension::SetBuiltInRenderPassOptions_GameThread(const UE::CompositeCore::FBuiltInRenderPassOptions & InOptions)
```

Выполняет присваивание BuiltInRenderPassOptions из InOptions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в BuiltInRenderPassOptions значение InOptions
```

<a id="sym-127709"></a>

## FCompositeCoreSceneViewExtension::ResetBuiltInRenderPassOptions_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 177 · function

```
void FCompositeCoreSceneViewExtension::ResetBuiltInRenderPassOptions_GameThread()
```

Передаёт управление BuiltInRenderPassOptions.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает BuiltInRenderPassOptions.Reset()
```

<a id="sym-127710"></a>

## FCompositeCoreSceneViewExtension::CollectCustomRenderTarget

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 184 · function

```
void FCompositeCoreSceneViewExtension::CollectCustomRenderTarget(uint32 InViewId,const TRefCountPtr<IPooledRenderTarget> & InRenderTarget)
```

Передаёт управление CustomRenderTargetPerView_RenderThread.Add с аргументами InViewId, InRenderTarget. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает CustomRenderTargetPerView_RenderThread.Add(InViewId, InRenderTarget)
```

<a id="sym-127711"></a>

## FCompositeCoreSceneViewExtension::IsActiveThisFrame_Internal

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 189 · function

```
bool FCompositeCoreSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 189–196

```
191 Объявляет — bool bIsActive = FWorldSceneViewExtension::IsActiveThisFrame_Internal(Context);
192 Обновляет bIsActive операцией &= с bHasCustomRenderWork || !CompositePrimitives.IsEmpty()
193 Обновляет bIsActive операцией &= с !IsHDREnabled()
195 Возвращает bIsActive
```

<a id="sym-127712"></a>

## FCompositeCoreSceneViewExtension::GetPriority

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 201 · function

```
int32 FCompositeCoreSceneViewExtension::GetPriority() const
```

AST · строки 201–204

```
203 Возвращает GetDefault<UCompositeCorePluginSettings>()->SceneViewExtensionPriority
```

<a id="sym-127713"></a>

## FCompositeCoreSceneViewExtension::GetRenderWork

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 206 · function

```
const UE::CompositeCore::FRenderWork & FCompositeCoreSceneViewExtension::GetRenderWork() const
```

Границы Ctags · строки 206–216

```
208 Если (RenderWork_RenderThread.IsSet())
210   Возвращает RenderWork_RenderThread.GetValue()
212 Иначе
214   Возвращает UE::CompositeCore::FRenderWork::GetDefault()
```

<a id="sym-127714"></a>

## FCompositeCoreSceneViewExtension::SetupViewFamily

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 218 · function

```
void FCompositeCoreSceneViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 218–228

```
221 Цикл — for (auto Iter = CompositePrimitives.CreateIterator(); Iter; ++Iter)
223   Если (!Iter->IsValid())
225     Вызывает Iter.RemoveCurrent()
```

<a id="sym-127715"></a>

## FCompositeCoreSceneViewExtension::SetupView

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 230 · function

```
void FCompositeCoreSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 230–299

```
232 Объявляет — const bool bIsFirstView = (&InView == InViewFamily.Views[0]);
233 Если (!bIsFirstView)
235   Завершает вызов без значения
238 Объявляет — auto IsActiveViewportFilterMatchFn = [this, &InViewFamily]() -> bool { if (!ActiveViewportFilter.IsSet()) { return true; } #if WITH_EDITOR const UE::CompositeCore::FActiveViewportFilter& Filter = ActiveViewportFilter.GetValue(); // Active level viewport render target (pointer comparison only). if (Filter.TargetRenderTarget != nullptr && InViewFamily.RenderTarget == Filter.TargetRenderTarget) { return true; } // Target actor unique ID (stays correct under WITH_STATE_STREAM, where FSceneViewOwner hides its pointer). if (const AActor* TargetActor = Filter.TargetViewActor.Get()) { const uint32 TargetActorId = TargetActor->GetUniqueID(); for (const FSceneView* View : InViewFamily.Views) { if (View != nullptr && View->ViewActor.ActorUniqueId == TargetActorId) { return true; } } } return false; #else // No "active viewport" concept outside the editor; allow all eligible families. return true; #endif };
275 Объявляет — const bool bViewModeAllowed = AllowedViewModes.IsEmpty() || AllowedViewModes.Contains(InViewFamily.ViewMode);
276 Объявляет — const bool bViewportAllowed = IsActiveViewportFilterMatchFn();
278 Если (!bViewModeAllowed || !bViewportAllowed)
283   Вызывает InViewFamily.EngineShowFlags.SetAllowPrimitiveAlphaHoldout(false)
285 Иначе
285   Если (!InView.bIsSceneCapture)
288     Перебор — for (TWeakObjectPtr<USceneCaptureComponent2D>& SceneCapture : SceneCapturesUpdateQueue)
290       Если (SceneCapture.IsValid() && !SceneCapture->bCaptureEveryFrame)
292         Вызывает SceneCapture->CaptureSceneDeferred()
297     Вызывает SceneCapturesUpdateQueue.Reset()
```

<a id="sym-127716"></a>

## FCompositeCoreSceneViewExtension::SetupView::__anonc3df06440302

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 239 · function

```
bool FCompositeCoreSceneViewExtension::SetupView::__anonc3df06440302()
```

Лямбда AST · строки 239–272

```
238 Захват лямбды — [this, &InViewFamily]
240 Если (!ActiveViewportFilter.IsSet())
242   Возвращает true
245 Ветка препроцессора — #if WITH_EDITOR
246   Объявляет — const UE::CompositeCore::FActiveViewportFilter& Filter = ActiveViewportFilter.GetValue();
249   Если (Filter.TargetRenderTarget != nullptr && InViewFamily.RenderTarget == Filter.TargetRenderTarget)
251     Возвращает true
255   Если (const AActor* TargetActor = Filter.TargetViewActor.Get())
257     Объявляет — const uint32 TargetActorId = TargetActor->GetUniqueID();
258     Перебор — for (const FSceneView* View : InViewFamily.Views)
260       Если (View != nullptr && View->ViewActor.ActorUniqueId == TargetActorId)
262         Возвращает true
267   Возвращает false
268   Ветка препроцессора — #else
270     Возвращает true
```

<a id="sym-127717"></a>

## FCompositeCoreSceneViewExtension::BeginRenderViewFamily

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 301 · function

```
void FCompositeCoreSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 301–384

```
303 Если (!IsAllowedForViewFamily(InViewFamily))
305   Завершает вызов без значения
308 Если (MainRenderMode.IsSet())
310   Записывает в InViewFamily.SceneCaptureSource значение MainRenderMode.GetValue()
313 Объявляет — const TWeakObjectPtr<UWorld> WorldPtr = GetWorld();
314 Вызывает check(WorldPtr.IsValid())
316 Цикл — for (int32 ViewIndex = 0; ViewIndex < InViewFamily.Views.Num(); ++ViewIndex)
318   Объявляет — const FSceneView& InView = *InViewFamily.Views[ViewIndex];
320   Объявляет — TSet<FPrimitiveComponentId> CompositeCorePrimitiveIds;
321   Перебор — for (const TWeakObjectPtr<UPrimitiveComponent>& PrimitivePtr : CompositePrimitives)
323     Объявляет — TStrongObjectPtr<UPrimitiveComponent> Primitive = PrimitivePtr.Pin();
326     Если (Primitive.IsValid() && Primitive->bHoldout)
328       Объявляет — const FPrimitiveComponentId PrimId = Primitive->GetPrimitiveSceneId();
330       Если (InView.ShowOnlyPrimitives.IsSet())
332         Если (InView.ShowOnlyPrimitives.GetValue().Contains(PrimId))
334           Вызывает CompositeCorePrimitiveIds.Add(Primitive->GetPrimitiveSceneId())
337       Иначе
337         Если (!InView.HiddenPrimitives.Contains(PrimId))
339           Вызывает CompositeCorePrimitiveIds.Add(Primitive->GetPrimitiveSceneId())
344   Если (CompositeCorePrimitiveIds.IsEmpty())
346     Переходит к следующей итерации — continue;
349   Объявляет — UE::CompositeCore::FBuiltInRenderPassOptions RenderPassOptions = BuiltInRenderPassOptions.IsSet() ? *BuiltInRenderPassOptions : UE::CompositeCore::FBuiltInRenderPassOptions{};
352   Объявляет — FCompositeCoreCustomRenderPass* CustomRenderPass = new FCompositeCoreCustomRenderPass( InView.UnscaledViewRect.Size(), this, InView, RenderPassOptions );
359   Объявляет — FSceneInterface::FCustomRenderPassRendererInput PassInput{};
360   Записывает в PassInput.EngineShowFlags значение InViewFamily.EngineShowFlags
361   Вызывает PassInput.EngineShowFlags.DisableFeaturesForUnlit()
362   Вызывает PassInput.EngineShowFlags.SetTranslucency(true)
363   Вызывает PassInput.EngineShowFlags.SetUnlitViewmode(RenderPassOptions.bEnableUnlitViewmode)
364   Вызывает PassInput.EngineShowFlags.SetAllowPrimitiveAlphaHoldout(false)
365   Если (RenderPassOptions.ViewUserFlagsOverride.IsSet())
367     Записывает в PassInput.bOverridesPostVolumeUserFlags значение true
368     Записывает в PassInput.PostVolumeUserFlags значение RenderPassOptions.ViewUserFlagsOverride.GetValue()
371   Записывает в PassInput.ViewLocation значение InView.ViewMatrices.GetViewOrigin()
372   Записывает в PassInput.ViewRotationMatrix значение InView.ViewMatrices.GetWorldToView().RemoveTranslation()
373   Вызывает PassInput.ViewRotationMatrix.RemoveScaling()
376   Записывает в PassInput.ProjectionMatrix значение InView.ViewMatrices.GetViewToClip()
377   Записывает в PassInput.ViewActor значение InView.ViewActor
378   Записывает в PassInput.ShowOnlyPrimitives значение CompositeCorePrimitiveIds
379   Записывает в PassInput.CustomRenderPass значение CustomRenderPass
380   Записывает в PassInput.bIsSceneCapture значение true
382   Вызывает WorldPtr.Get()->Scene->AddCustomRenderPass(&InViewFamily, PassInput)
```

<a id="sym-127718"></a>

## FCompositeCoreSceneViewExtension::PreRenderViewFamily_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 386 · function

```
void FCompositeCoreSceneViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 386–403

```
389 Объявляет — constexpr int32 MaxNumCachedViews = 16;
391 Если (CachedOutputsPerView_RenderThread.Num() <= MaxNumCachedViews)
393   Перебор — for (auto& Pair : CachedOutputsPerView_RenderThread)
396     Вызывает Pair.Value.Reset()
399 Иначе
401   Вызывает CachedOutputsPerView_RenderThread.Reset()
```

<a id="sym-127719"></a>

## FCompositeCoreSceneViewExtension::PreRenderView_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 405 · function

```
void FCompositeCoreSceneViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 405–416

```
407 Объявляет — static uint64 LastFrameCounter = 0;
410 Если (LastFrameCounter != GFrameCounterRenderThread)
412   Вызывает ApplyPreprocessing(GraphBuilder, InView)
414   Записывает в LastFrameCounter значение GFrameCounterRenderThread
```

<a id="sym-127720"></a>

## FCompositeCoreSceneViewExtension::PrePostProcessPass_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 418 · function

```
void FCompositeCoreSceneViewExtension::PrePostProcessPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPostProcessingInputs & Inputs)
```

AST · строки 418–440

```
420 Объявляет — using namespace UE::CompositeCore;
422 Объявляет — TRefCountPtr<IPooledRenderTarget>* CompositeRenderPassPtr = CustomRenderTargetPerView_RenderThread.Find(InView.GetViewKey());
424 Если ((CompositeRenderPassPtr != nullptr) && CVarCompositeCoreApplyFXAA.GetValueOnRenderThread())
426   Объявляет — static FFXAAPassProxy FXAAPassProxy = FFXAAPassProxy(GetDefaultInputDeclArray());
429   Объявляет — FPassInputArray PassInputs;
430   Объявляет — FPassInput& PassInput = PassInputs.GetInputs().AddDefaulted_GetRef();
431   Записывает в PassInput.Texture значение FScreenPassTexture{ GraphBuilder.RegisterExternalTexture(*CompositeRenderPassPtr) }
434   Объявляет — const FPassTexture Output = FXAAPassProxy.Add(GraphBuilder, InView, PassInputs, {});
435   Объявляет — const FScreenPassTexture& ScreenTexOutput = Output.Texture;
438   Записывает в *CompositeRenderPassPtr значение GraphBuilder.ConvertToExternalTexture(ScreenTexOutput.Texture)
```

<a id="sym-127721"></a>

## FCompositeCoreSceneViewExtension::SubscribeToPostProcessingPass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 442 · function

```
void FCompositeCoreSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & InView,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

AST · строки 442–453

```
444 Если (!IsAllowedForViewFamily(*InView.Family))
446   Завершает вызов без значения
449 Если (GetRenderWork().FramePasses.Contains(PassId))
451   Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw(this, &FCompositeCoreSceneViewExtension::PostProcessWork_RenderThread, PassId))
```

<a id="sym-127722"></a>

## FCompositeCoreSceneViewExtension::IsAllowedForViewFamily

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 455 · function

```
bool FCompositeCoreSceneViewExtension::IsAllowedForViewFamily(const FSceneViewFamily & InViewFamily) const
```

AST · строки 455–477

```
457 Объявляет — auto IsViewModeAllowedFn = [&InViewFamily](const TSet<EViewModeIndex>& InAllowedViewModes) -> bool { // If the allowed view modes set is empty, we allow all types. return InAllowedViewModes.IsEmpty() ? true : InAllowedViewModes.Contains(InViewFamily.ViewMode); };
463 Объявляет — bool bIsAllowed = true;
465 Обновляет bIsAllowed операцией &= с static_cast<bool>(InViewFamily.EngineShowFlags.AllowPrimitiveAlphaHoldout)
467 Если (IsInRenderingThread())
469   Обновляет bIsAllowed операцией &= с IsViewModeAllowedFn(GetRenderWork().AllowedViewModes)
471 Иначе
471   Если (IsInGameThread())
473     Обновляет bIsAllowed операцией &= с IsViewModeAllowedFn(AllowedViewModes)
476 Возвращает bIsAllowed
```

<a id="sym-127723"></a>

## FCompositeCoreSceneViewExtension::IsAllowedForViewFamily::__anonc3df06440402

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 458 · function

```
bool FCompositeCoreSceneViewExtension::IsAllowedForViewFamily::__anonc3df06440402(const TSet<EViewModeIndex>& InAllowedViewModes)
```

Лямбда AST · строки 458–461

```
457 Захват лямбды — [&InViewFamily]
460 Возвращает InAllowedViewModes.IsEmpty() ? true : InAllowedViewModes.Contains(InViewFamily.ViewMode)
```

<a id="sym-127724"></a>

## FCompositeCoreSceneViewExtension::ApplyPreprocessing

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 479 · function

```
void FCompositeCoreSceneViewExtension::ApplyPreprocessing(FRDGBuilder & GraphBuilder,FSceneView & InView) const
```

AST · строки 479–521

```
481 Объявляет — using namespace UE::CompositeCore;
483 Объявляет — const TSortedMap<ResourceId, TArray<const FCompositeCorePassProxy*>>& PreprocessingPasses = GetRenderWork().PreprocessingPasses;
485 Если (PreprocessingPasses.IsEmpty())
487   Завершает вызов без значения
490 Объявляет — FPassContext PassContext = {};
491 Объявляет — const FScopedExternalTextureMap ExternalTextures{ *this, GraphBuilder, InView };
493 Перебор — for (const TPair<ResourceId, TArray<const FCompositeCorePassProxy*>>& Pair : PreprocessingPasses)
495   Объявляет — const ResourceId ExternalId = Pair.Key;
496   Объявляет — const TArray<const FCompositeCorePassProxy*>& Passes = Pair.Value;
497   Объявляет — const FPassInput* ExternalTexture = ExternalTextures.Get().Find(ExternalId);
499   Если (!ensureMsgf(ExternalTexture != nullptr, TEXT("Unexpected missing external texture.")))
501     Переходит к следующей итерации — continue;
505   Объявляет — FPassInputArray PassInputs;
506   Вызывает PassInputs.GetInputs().SetNum(kPostProcessMaterialInputCountMax)
507   Записывает в PassInputs[0] значение *ExternalTexture
509   Цикл — for (int32 Index = 1; Index < kPostProcessMaterialInputCountMax; ++Index)
511     Записывает в PassInputs[Index].Texture значение FScreenPassTexture{ GSystemTextures.GetBlackDummy(GraphBuilder) }
514   Объявляет — FPassTexture Output;
515   Записывает в PassContext.OutputViewRect значение ExternalTexture->Texture.ViewRect
516   Объявляет — constexpr int32 LastMergePassIndex = -1;
517   Объявляет — constexpr int32 RecursionLevel = 0;
519   Вызывает ApplyPassesRecursive(GraphBuilder, InView, PassInputs, PassInputs, PassContext, Passes, ExternalTextures, LastMergePassIndex, RecursionLevel, Output)
```

<a id="sym-127725"></a>

## UE::CompositeCore::FScopedExternalTextureMap::FScopedExternalTextureMap

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 523 · function

```
UE::CompositeCore::FScopedExternalTextureMap::FScopedExternalTextureMap(const FCompositeCoreSceneViewExtension & SVE,FRDGBuilder & InGraphBuilder,const FSceneView & InView)
```

Границы Ctags · строки 523–616

```
526 Объявляет — using namespace UE::CompositeCore;
528 Объявляет — const TArray<FExternalTexture>& ExternalInputs = SVE.GetRenderWork().ExternalInputs;
530 Вызывает Textures.Reserve(2 + ExternalInputs.Num())
533 Объявляет — FPassInput& Resource = Textures.Add(ResourceId::BuiltInEmpty);
534 Записывает в Resource.Texture значение FScreenPassTexture{ GSystemTextures.GetBlackDummy(GraphBuilder) }
538 Объявляет — FPassInput& Resource = Textures.Add(ResourceId::BuiltInCRP);
540 Объявляет — const TRefCountPtr<IPooledRenderTarget>* CompositeRenderPassPtr = SVE.CustomRenderTargetPerView_RenderThread.Find(InView.GetViewKey());
541 Если (CompositeRenderPassPtr != nullptr)
543   Записывает в Resource.Texture значение FScreenPassTexture{ GraphBuilder.RegisterExternalTexture(*CompositeRenderPassPtr) }
544   Записывает в Resource.Metadata.bInvertedAlpha значение true
546 Иначе
549   Записывает в Resource.Texture значение FScreenPassTexture{ GSystemTextures.GetBlackDummy(GraphBuilder) }
553 Вызывает RestoreToExternal.Reserve(ExternalInputs.Num())
556 Объявляет — auto SetTransparentDummy = [this](FPassInput& Resource, const FResourceMetadata& Metadata) { Resource.Texture = FScreenPassTexture{ GSystemTextures.GetBlackDummy(GraphBuilder) }; Resource.Metadata = Metadata; Resource.Metadata.bInvertedAlpha = false; };
563 Цикл — for (int32 Index = 0; Index < ExternalInputs.Num(); ++Index)
565   Объявляет — const FExternalTexture& ExternalInput = ExternalInputs[Index];
566   Объявляет — const ResourceId MapIndex = MakeExternalResourceId(Index);
567   Объявляет — FPassInput& Resource = Textures.Add(MapIndex);
571   Объявляет — TStrongObjectPtr<UTexture> ExternalTexture = ExternalInput.Texture.Pin();
572   Объявляет — FTextureResource* TexResource = ExternalTexture.IsValid() ? ExternalTexture->GetResource() : nullptr;
574   Объявляет — FRHITexture* RHITexture = nullptr;
575   Если (TexResource != nullptr)
577     Записывает в RHITexture значение TexResource->GetTextureRHI()
580   Если (RHITexture == nullptr)
582     Вызывает SetTransparentDummy(Resource, ExternalInput.Metadata)
583     Переходит к следующей итерации — continue;
586   Объявляет — TRefCountPtr<IPooledRenderTarget> PooledRenderTarget = CreateRenderTarget(RHITexture, ExternalInput.Metadata.DebugName);
587   Объявляет — FRDGTextureRef TextureResource = GraphBuilder.RegisterExternalTexture(PooledRenderTarget);
589   Если (ensureMsgf(TextureResource, TEXT("Failed external pooled render target registration.")))
591     Записывает в Resource.Texture значение FScreenPassTexture{ TextureResource }
592     Записывает в Resource.Metadata значение ExternalInput.Metadata
603     Объявляет — FRHITexture* FamilyRenderTargetRHI = InView.Family->RenderTarget ? InView.Family->RenderTarget->GetRenderTargetTexture().GetReference() : nullptr;
604     Если (PooledRenderTarget->GetRHI() != FamilyRenderTargetRHI)
606       Вызывает GraphBuilder.UseInternalAccessMode(TextureResource)
608       Вызывает RestoreToExternal.Add(TextureResource)
611   Иначе
613     Вызывает SetTransparentDummy(Resource, ExternalInput.Metadata)
```

<a id="sym-127726"></a>

## UE::CompositeCore::FScopedExternalTextureMap::FScopedExternalTextureMap::__anonc3df06440502

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 557 · function

```
UE::CompositeCore::FScopedExternalTextureMap::FScopedExternalTextureMap::__anonc3df06440502(FPassInput& Resource, const FResourceMetadata& Metadata)
```

Лямбда AST · строки 557–561

```
556 Захват лямбды — [this]
558 Записывает в Resource.Texture значение FScreenPassTexture{ GSystemTextures.GetBlackDummy(GraphBuilder) }
559 Записывает в Resource.Metadata значение Metadata
560 Записывает в Resource.Metadata.bInvertedAlpha значение false
```

<a id="sym-127727"></a>

## UE::CompositeCore::FScopedExternalTextureMap::~FScopedExternalTextureMap

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 618 · function

```
UE::CompositeCore::FScopedExternalTextureMap::~FScopedExternalTextureMap()
```

Границы Ctags · строки 618–624

```
620 Перебор — for (FRDGViewableResource* TextureResource : RestoreToExternal)
622   Вызывает GraphBuilder.UseExternalAccessMode(TextureResource, ERHIAccess::SRVMask)
```

<a id="sym-127728"></a>

## FCompositeCoreSceneViewExtension::ApplyPassesRecursive

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 626 · function

```
bool FCompositeCoreSceneViewExtension::ApplyPassesRecursive(FRDGBuilder & GraphBuilder,const FSceneView & InView,const UE::CompositeCore::FPassInputArray & Inputs,const UE::CompositeCore::FPassInputArray & OriginalInputs,UE::CompositeCore::FPassContext & PassContext,const TArray<const FCompositeCorePassProxy * > InPasses,const UE::CompositeCore::FScopedExternalTextureMap & InExternalTextures,const int32 LastMergePassIndex,const int32 RecursionLevel,UE::CompositeCore::FPassTexture & Output) const
```

AST с фрагментами · строки 626–773

```
638 Объявляет — using namespace UE::CompositeCore;
640 Если (InPasses.IsEmpty())
642   Возвращает false
646 Объявляет — FPassInputArray BasePassInputs = Inputs;
647 Объявляет — const TSortedMap<const FCompositeCorePassProxy*, const UE::CompositeCore::FPassTexture>& CachedOutputs = CachedOutputsPerView_RenderThread.FindOrAdd(InView.GetViewKey());
650 Цикл — for (int32 PassIndex = 0; PassIndex < InPasses.Num(); ++PassIndex)
652   Объявляет — const FCompositeCorePassProxy* Pass = InPasses[PassIndex];
655   Объявляет — bool bIsLastMergePass = false;
657   Объявляет — bool bIsLastPass = false;
659   Если (RecursionLevel == 0)
661     Записывает в bIsLastMergePass значение (PassIndex == LastMergePassIndex)
662     Записывает в bIsLastPass значение (PassIndex == InPasses.Num() - 1)
666   Объявляет — FPassInputArray PassInputs = BasePassInputs;
669   Цикл — for (int32 InputIndex = 0; InputIndex < Pass->GetNumDeclaredInputs(); ++InputIndex)
671     Объявляет — const FPassInputDecl& DeclaredInput = Pass->GetDeclaredInput(InputIndex);
674     Если (DeclaredInput.IsType<const FCompositeCorePassProxy*>())
676       Объявляет — const FCompositeCorePassProxy* ChildPassProxy = DeclaredInput.Get<const FCompositeCorePassProxy*>();
677       Объявляет — UE::CompositeCore::FPassTexture ChildPassOutput;
680       Если (const UE::CompositeCore::FPassTexture* PreProducedOutput = CachedOutputs.Find(ChildPassProxy))
682         Записывает в PassInputs[InputIndex] значение *PreProducedOutput
684       Иначе
684         Если (ApplyPassesRecursive(GraphBuilder, InView, PassInputs, OriginalInputs, PassContext, { ChildPassProxy }, InExternalTextures, INDEX_NONE, RecursionLevel + 1, ChildPassOutput))
686           Записывает в PassInputs[InputIndex] значение ChildPassOutput
690     Иначе
690       Если (DeclaredInput.IsType<FPassExternalResourceDesc>())
692         Объявляет — const FPassExternalResourceDesc& Desc = DeclaredInput.Get<FPassExternalResourceDesc>();
693         Объявляет — const ResourceId DeclaredExternalId = Desc.Id;
695         Объявляет — const FPassInput* SliceInput = InExternalTextures.Get().Find(DeclaredExternalId);
696         Если (ensureMsgf(SliceInput, TEXT("Invalid external input: %u"), UE::CompositeCore::ToIndex(DeclaredExternalId)))
698           Записывает в PassInputs[InputIndex] значение *SliceInput
700         Иначе
702           Вызывает UE_CALL_ONCE([]() { UE_LOGF(LogCompositeCore, Warning, "Compositing may be incorrectly running inside a scene capture render, and trying to use render targets which have not yet been updated. Consider disabling AllowPrimitiveAlphaHoldout on your scene capture(s).") })
709       Иначе
709         Если (DeclaredInput.IsType<FPassInternalResourceDesc>())
711           Объявляет — const FPassInternalResourceDesc& Desc = DeclaredInput.Get<FPassInternalResourceDesc>();
712           Объявляет — const int32 DeclaredInputIndex = Desc.Index;
714           Если (Desc.bOriginalCopyBeforePasses)
716             Если (ensureMsgf(OriginalInputs.IsValidIndex(DeclaredInputIndex), TEXT("Invalid internal input: %d"), DeclaredInputIndex))
718               Записывает в PassInputs[InputIndex] значение OriginalInputs[DeclaredInputIndex]
721           Иначе
723             Если (ensureMsgf(BasePassInputs.IsValidIndex(DeclaredInputIndex), TEXT("Invalid internal input: %d"), DeclaredInputIndex))
725               Записывает в PassInputs[InputIndex] значение BasePassInputs[DeclaredInputIndex]
729         Иначе
731           Вызывает checkNoEntry()
735   Объявляет — const TOptional<UE::CompositeCore::ResourceId>& OverrrideOutput = Pass->GetDeclaredPrimaryOutputOverride();
737   Если (OverrrideOutput.IsSet())
739     Объявляет — const FPassInput* ExternalOutputOverride = InExternalTextures.Get().Find(OverrrideOutput.GetValue());
740     Если (ensureMsgf(ExternalOutputOverride != nullptr, TEXT("Unexpected missing external render target override as output.")))
742       Записывает в PassInputs.OverrideOutput значение FScreenPassRenderTarget(ExternalOutputOverride->Texture, ERenderTargetLoadAction::ENoAction)
745       Записывает в PassContext.OutputViewRect значение ExternalOutputOverride->Texture.ViewRect
748   Иначе
750     Если (bIsLastMergePass)
753       Записывает в PassContext.bOutputSceneColor значение true
756     Если (!bIsLastPass)
759       Записывает в PassInputs.OverrideOutput значение FScreenPassRenderTarget{}
764   Записывает в Output значение Pass->Add(GraphBuilder, InView, PassInputs, PassContext)
767   Вызывает CachedOutputsPerView_RenderThread.FindOrAdd(InView.GetViewKey()).Add(Pass, Output)
769   Записывает в BasePassInputs[0] значение Output
772 Возвращает true
```

<a id="sym-127729"></a>

## FCompositeCoreSceneViewExtension::ApplyPassesRecursive::__anonc3df06440602

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 703 · function

```
FCompositeCoreSceneViewExtension::ApplyPassesRecursive::__anonc3df06440602()
```

Лямбда AST с фрагментами · строки 703–705

```
702 Захват лямбды — []
704 Вызывает UE_LOGF(LogCompositeCore, Warning, "Compositing may be incorrectly running inside a scene capture render, and trying to use render targets which have not yet been updated. Consider disabling AllowPrimitiveAlphaHoldout on your scene capture(s).")
```

<a id="sym-127730"></a>

## FCompositeCoreSceneViewExtension::PostProcessWork_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 775 · function

```
FScreenPassTexture FCompositeCoreSceneViewExtension::PostProcessWork_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPostProcessMaterialInputs & Inputs,ISceneViewExtension::EPostProcessingPass InLocation)
```

AST · строки 775–811

```
777 Объявляет — using namespace UE::CompositeCore;
779 Объявляет — const FScopedExternalTextureMap ExternalTextures{ *this, GraphBuilder, InView };
781 Объявляет — const TArray<const FCompositeCorePassProxy*>* PassesPtr = GetRenderWork().FramePasses.Find(InLocation);
782 Если ((PassesPtr == nullptr) || PassesPtr->IsEmpty())
784   Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
786 Объявляет — const TArray<const FCompositeCorePassProxy*>& Passes = *PassesPtr;
788 Объявляет — FPassContext PassContext;
789 Записывает в PassContext.SceneTextures значение Inputs.SceneTextures
790 Записывает в PassContext.OutputViewRect значение Inputs.GetInput(EPostProcessMaterialInput::SceneColor).ViewRect
791 Записывает в PassContext.Location значение InLocation
792 Записывает в PassContext.bOutputSceneColor значение false
794 Объявляет — FPassInputArray ResolvedInputs(GraphBuilder, InView, Inputs, InLocation);
795 Объявляет — FPassTexture Output;
797 Объявляет — const int32 LastMergePassIndex = Passes.FindLastByPredicate([](const FCompositeCorePassProxy* InPass) { return InPass ? (InPass->GetTypeName() == GetMergePassPassName()) : false; });
801 Объявляет — constexpr int32 RecursionLevel = 0;
803 Если (ApplyPassesRecursive(GraphBuilder, InView, ResolvedInputs, ResolvedInputs, PassContext, Passes, ExternalTextures, LastMergePassIndex, RecursionLevel, Output))
805   Возвращает MoveTemp(Output.Texture)
807 Иначе
809   Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-127731"></a>

## FCompositeCoreSceneViewExtension::PostProcessWork_RenderThread::__anonc3df06440702

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 798 · function

```
FCompositeCoreSceneViewExtension::PostProcessWork_RenderThread::__anonc3df06440702(const FCompositeCorePassProxy* InPass)
```

Лямбда AST · строки 798–800

```
797 Захват лямбды — []
799 Возвращает InPass ? (InPass->GetTypeName() == GetMergePassPassName()) : false
```

<a id="sym-127732"></a>

## FCompositeCoreSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 813 · function

```
void FCompositeCoreSceneViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 813–816

```
814 Пустое тело функции.
```

<a id="sym-127733"></a>

## FCompositeCoreSceneViewExtension::PostRenderView_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.cpp, строка 818 · function

```
void FCompositeCoreSceneViewExtension::PostRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 818–821

```
820 Вызывает CustomRenderTargetPerView_RenderThread.Remove(InView.GetViewKey())
```

<a id="sym-127734"></a>

## UE::CompositeCore::FScopedExternalTextureMap::UE_NONCOPYABLE

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 32 · prototype

```
UE::CompositeCore::FScopedExternalTextureMap::UE_NONCOPYABLE(FScopedExternalTextureMap)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-127735"></a>

## UE::CompositeCore::FScopedExternalTextureMap::FScopedExternalTextureMap

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 35 · prototype

```
UE::CompositeCore::FScopedExternalTextureMap::FScopedExternalTextureMap(const FCompositeCoreSceneViewExtension & SVE,FRDGBuilder & InGraphBuilder,const FSceneView & InView)
```

[Разбор связанной реализации](symbols-0128.md#sym-127725)

Комментарий исходника

```
Constructor
```

<a id="sym-127736"></a>

## UE::CompositeCore::FScopedExternalTextureMap::~FScopedExternalTextureMap

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 38 · prototype

```
UE::CompositeCore::FScopedExternalTextureMap::~FScopedExternalTextureMap()
```

[Разбор связанной реализации](symbols-0128.md#sym-127727)

Комментарий исходника

```
Destructor
```

<a id="sym-127737"></a>

## UE::CompositeCore::FScopedExternalTextureMap::Get

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 41 · function

```
const TSortedMap<UE::CompositeCore::ResourceId,UE::CompositeCore::FPassInput> & UE::CompositeCore::FScopedExternalTextureMap::Get() const
```

Границы Ctags · строки 41–44

```
43 Возвращает Textures
```

<a id="sym-127738"></a>

## FCompositeCoreSceneViewExtension::FCompositeCoreSceneViewExtension

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 60 · prototype

```
FCompositeCoreSceneViewExtension::FCompositeCoreSceneViewExtension(const FAutoRegister & AutoReg,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0128.md#sym-127700)

<a id="sym-127739"></a>

## FCompositeCoreSceneViewExtension::~FCompositeCoreSceneViewExtension

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 61 · prototype

```
FCompositeCoreSceneViewExtension::~FCompositeCoreSceneViewExtension()
```

[Разбор связанной реализации](symbols-0128.md#sym-127701)

<a id="sym-127740"></a>

## FCompositeCoreSceneViewExtension::RegisterPrimitives_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 64 · prototype

```
void FCompositeCoreSceneViewExtension::RegisterPrimitives_GameThread(const TArray<UPrimitiveComponent * > & InPrimitiveComponents,ECompositeCoreHoldoutManagement HoldoutManagement=ECompositeCoreHoldoutManagement::Automatic)
```

[Разбор связанной реализации](symbols-0128.md#sym-127702)

Комментарий исходника

```
Register primitives for compositing.
```

<a id="sym-127741"></a>

## FCompositeCoreSceneViewExtension::UnregisterPrimitives_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 67 · prototype

```
void FCompositeCoreSceneViewExtension::UnregisterPrimitives_GameThread(const TArray<UPrimitiveComponent * > & InPrimitiveComponents,ECompositeCoreHoldoutManagement HoldoutManagement=ECompositeCoreHoldoutManagement::Automatic)
```

[Разбор связанной реализации](symbols-0128.md#sym-127703)

Комментарий исходника

```
Unregister primitives for compositing.
```

<a id="sym-127742"></a>

## FCompositeCoreSceneViewExtension::SetRenderWork_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 70 · prototype

```
void FCompositeCoreSceneViewExtension::SetRenderWork_GameThread(UE::CompositeCore::FRenderWork && InWork)
```

[Разбор связанной реализации](symbols-0128.md#sym-127704)

Комментарий исходника

```
Set frame render work to be enqueued on the render thread.
```

<a id="sym-127743"></a>

## FCompositeCoreSceneViewExtension::ResetRenderWork_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 73 · prototype

```
void FCompositeCoreSceneViewExtension::ResetRenderWork_GameThread()
```

[Разбор связанной реализации](symbols-0128.md#sym-127706)

Комментарий исходника

```
Reset frame render work.
```

<a id="sym-127744"></a>

## FCompositeCoreSceneViewExtension::SetBuiltInRenderPassOptions_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 76 · prototype

```
void FCompositeCoreSceneViewExtension::SetBuiltInRenderPassOptions_GameThread(const UE::CompositeCore::FBuiltInRenderPassOptions & InOptions)
```

[Разбор связанной реализации](symbols-0128.md#sym-127708)

Комментарий исходника

```
Set options for built-in composite custom render pass.
```

<a id="sym-127745"></a>

## FCompositeCoreSceneViewExtension::ResetBuiltInRenderPassOptions_GameThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 79 · prototype

```
void FCompositeCoreSceneViewExtension::ResetBuiltInRenderPassOptions_GameThread()
```

[Разбор связанной реализации](symbols-0128.md#sym-127709)

Комментарий исходника

```
Reset default options for built-in composite custom render pass.
```

<a id="sym-127746"></a>

## FCompositeCoreSceneViewExtension::CollectCustomRenderTarget

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 82 · prototype

```
void FCompositeCoreSceneViewExtension::CollectCustomRenderTarget(uint32 InViewId,const TRefCountPtr<IPooledRenderTarget> & InRenderTarget)
```

[Разбор связанной реализации](symbols-0128.md#sym-127710)

Комментарий исходника

```
Called by the custom render pass to store its view render target for this frame.
```

<a id="sym-127747"></a>

## FCompositeCoreSceneViewExtension::GetPriority

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 85 · prototype

```
int32 FCompositeCoreSceneViewExtension::GetPriority() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127712)

Комментарий исходника

```
~ Begin ISceneViewExtension Interface
```

<a id="sym-127748"></a>

## FCompositeCoreSceneViewExtension::SetupViewFamily

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 86 · prototype

```
void FCompositeCoreSceneViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0128.md#sym-127714)

<a id="sym-127749"></a>

## FCompositeCoreSceneViewExtension::SetupView

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 87 · prototype

```
void FCompositeCoreSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0128.md#sym-127715)

<a id="sym-127750"></a>

## FCompositeCoreSceneViewExtension::BeginRenderViewFamily

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 88 · prototype

```
void FCompositeCoreSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0128.md#sym-127717)

<a id="sym-127751"></a>

## FCompositeCoreSceneViewExtension::PreRenderViewFamily_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 89 · prototype

```
void FCompositeCoreSceneViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0128.md#sym-127718)

<a id="sym-127752"></a>

## FCompositeCoreSceneViewExtension::PreRenderView_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 90 · prototype

```
void FCompositeCoreSceneViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0128.md#sym-127719)

<a id="sym-127753"></a>

## FCompositeCoreSceneViewExtension::PrePostProcessPass_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 91 · prototype

```
void FCompositeCoreSceneViewExtension::PrePostProcessPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPostProcessingInputs & Inputs)
```

[Разбор связанной реализации](symbols-0128.md#sym-127720)

<a id="sym-127754"></a>

## FCompositeCoreSceneViewExtension::SubscribeToPostProcessingPass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 92 · prototype

```
void FCompositeCoreSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & InView,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

[Разбор связанной реализации](symbols-0128.md#sym-127721)

<a id="sym-127755"></a>

## FCompositeCoreSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 93 · prototype

```
void FCompositeCoreSceneViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0128.md#sym-127732)

<a id="sym-127756"></a>

## FCompositeCoreSceneViewExtension::PostRenderView_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 94 · prototype

```
void FCompositeCoreSceneViewExtension::PostRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0128.md#sym-127733)

<a id="sym-127757"></a>

## FCompositeCoreSceneViewExtension::IsActiveThisFrame_Internal

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 99 · prototype

```
bool FCompositeCoreSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127711)

Комментарий исходника

```
~ Begin ISceneViewExtension Interface
```

<a id="sym-127758"></a>

## FCompositeCoreSceneViewExtension::GetRenderWork

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 104 · prototype

```
const UE::CompositeCore::FRenderWork & FCompositeCoreSceneViewExtension::GetRenderWork() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127713)

Комментарий исходника

```
Getter for the frame render work, either from the actor or default.
```

<a id="sym-127759"></a>

## FCompositeCoreSceneViewExtension::IsAllowedForViewFamily

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 107 · prototype

```
bool FCompositeCoreSceneViewExtension::IsAllowedForViewFamily(const FSceneViewFamily & InViewFamily) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127722)

Комментарий исходника

```
Check if render work is allowed on the view family.
```

<a id="sym-127760"></a>

## FCompositeCoreSceneViewExtension::ApplyPreprocessing

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 110 · prototype

```
void FCompositeCoreSceneViewExtension::ApplyPreprocessing(FRDGBuilder & GraphBuilder,FSceneView & InView) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127724)

Комментарий исходника

```
Once-per frame external resource processing passes.
```

<a id="sym-127761"></a>

## FCompositeCoreSceneViewExtension::ApplyPassesRecursive

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 113 · prototype

```
bool FCompositeCoreSceneViewExtension::ApplyPassesRecursive(FRDGBuilder & GraphBuilder,const FSceneView & InView,const UE::CompositeCore::FPassInputArray & Inputs,const UE::CompositeCore::FPassInputArray & OriginalInputs,UE::CompositeCore::FPassContext & PassContext,const TArray<const FCompositeCorePassProxy * > InPasses,const UE::CompositeCore::FScopedExternalTextureMap & InExternalTextures,const int32 LastMergePassIndex,const int32 RecursionLevel,UE::CompositeCore::FPassTexture & Output) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127728)

Комментарий исходника

```
Recursive pass application.
```

<a id="sym-127762"></a>

## FCompositeCoreSceneViewExtension::PostProcessWork_RenderThread

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSceneViewExtension.h, строка 127 · prototype

```
FScreenPassTexture FCompositeCoreSceneViewExtension::PostProcessWork_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPostProcessMaterialInputs & Inputs,ISceneViewExtension::EPostProcessingPass InLocation)
```

[Разбор связанной реализации](symbols-0128.md#sym-127730)

Комментарий исходника

```
Callback for processing passes.
```

<a id="sym-127763"></a>

## UE::CompositeCore::IsRegisterPrimitivesOnTickEnabled

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 15 · function

```
bool UE::CompositeCore::IsRegisterPrimitivesOnTickEnabled()
```

AST · строки 15–18

```
17 Возвращает GRegisterPrimitivesOnTick
```

<a id="sym-127764"></a>

## UCompositeCorePluginSettings::UCompositeCorePluginSettings

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 27 · function

```
UCompositeCorePluginSettings::UCompositeCorePluginSettings()
```

AST · строки 27–49

```
28 Инициализирует — : bApplyPreExposure(0) , DisabledPrimitiveClasses( { FSoftClassPath("/Script/Engine.CapsuleComponent"), FSoftClassPath("/Script/Engine.BillboardComponent"), FSoftClassPath("/Script/Engine.ArrowComponent"), FSoftClassPath("/Script/Engine.DrawFrustumComponent"), FSoftClassPath("/Script/Engine.LineBatchComponent"), FSoftClassPath("/Script/Engine.DrawSphereComponent") } ) , AllowedComponentClasses( { FSoftClassPath("/Script/Text3D.Text3DComponent"), } ) , SceneViewExtensionPriority(100 + 1 /* OPENCOLORIO_SCENE_VIEW_EXTENSION_PRIORITY + 1 */) , CachedDisabledPrimitiveClasses() , bIsPrimitiveCacheDirty(true) , CachedAllowedComponentClasses() , bIsComponentCacheDirty(true)
49 Пустое тело функции.
```

<a id="sym-127765"></a>

## UCompositeCorePluginSettings::GetCategoryName

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 52 · function

```
FName UCompositeCorePluginSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("Plugins")
```

<a id="sym-127766"></a>

## UCompositeCorePluginSettings::GetSectionText

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 58 · function

```
FText UCompositeCorePluginSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "CompositeCoreSettings", "CompositeCoreSettingsSection", "Composite Core". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает NSLOCTEXT("CompositeCoreSettings", "CompositeCoreSettingsSection", "Composite Core")
```

<a id="sym-127767"></a>

## UCompositeCorePluginSettings::GetSectionName

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 63 · function

```
FName UCompositeCorePluginSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Composite Core". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает TEXT("Composite Core")
```

<a id="sym-127768"></a>

## UCompositeCorePluginSettings::PostEditChangeProperty

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 68 · function

```
void UCompositeCorePluginSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 68–85

```
70 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
72 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, DisabledPrimitiveClasses))
74   Записывает в bIsPrimitiveCacheDirty значение true
76 Иначе
76   Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, AllowedComponentClasses))
78     Записывает в bIsComponentCacheDirty значение true
81 Если (PropertyChangedEvent.Property)
83   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-127769"></a>

## UCompositeCorePluginSettings::PostInitProperties

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 88 · function

```
void UCompositeCorePluginSettings::PostInitProperties()
```

AST · строки 88–98

```
90 Вызывает Super::PostInitProperties()
92 Ветка препроцессора — #if WITH_EDITOR
93   Если (IsTemplate())
95     Вызывает ImportConsoleVariableValues()
```

<a id="sym-127770"></a>

## UCompositeCorePluginSettings::IsAllowedPrimitiveClass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 100 · function

```
bool UCompositeCorePluginSettings::IsAllowedPrimitiveClass(const UPrimitiveComponent * InPrimitiveComponent) const
```

AST · строки 100–124

```
102 Если (!InPrimitiveComponent)
104   Возвращает false
108 Объявляет — FScopeLock Lock(&CriticalSection);
110 Если (bIsPrimitiveCacheDirty)
112   Вызывает CacheDisabledPrimitiveClasses()
115 Перебор — for (const UClass* ObjectClass : CachedDisabledPrimitiveClasses)
117   Если (InPrimitiveComponent->IsA(ObjectClass))
119     Возвращает false
123 Возвращает true
```

<a id="sym-127771"></a>

## UCompositeCorePluginSettings::IsAllowedComponentClass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 126 · function

```
bool UCompositeCorePluginSettings::IsAllowedComponentClass(const USceneComponent * InComponent) const
```

AST · строки 126–160

```
128 Если (!InComponent)
130   Возвращает false
135 Объявляет — FScopeLock Lock(&CriticalSection);
137 Если (bIsComponentCacheDirty)
139   Вызывает CacheAllowedComponentClasses()
142 Перебор — for (const FSoftClassPath& ObjectClass : AllowedComponentClasses)
144   Если (const UClass* AllowedClass = ObjectClass.TryLoadClass<UObject>())
146     Если (InComponent->IsA(AllowedClass))
148       Возвращает true
154 Если (const UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(InComponent))
156   Возвращает IsAllowedPrimitiveClass(PrimitiveComponent)
159 Возвращает false
```

<a id="sym-127772"></a>

## UCompositeCorePluginSettings::CacheDisabledPrimitiveClasses

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 162 · function

```
void UCompositeCorePluginSettings::CacheDisabledPrimitiveClasses() const
```

AST · строки 162–175

```
164 Вызывает CachedDisabledPrimitiveClasses.Reset(0)
166 Перебор — for (const FSoftClassPath& ObjectClass : DisabledPrimitiveClasses)
168   Если (const UClass* DisabledClass = ObjectClass.TryLoadClass<UObject>())
170     Вызывает CachedDisabledPrimitiveClasses.Add(DisabledClass)
174 Записывает в bIsPrimitiveCacheDirty значение false
```

<a id="sym-127773"></a>

## UCompositeCorePluginSettings::CacheAllowedComponentClasses

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSettings.cpp, строка 177 · function

```
void UCompositeCorePluginSettings::CacheAllowedComponentClasses() const
```

AST · строки 177–190

```
179 Вызывает CachedAllowedComponentClasses.Reset(0)
181 Перебор — for (const FSoftClassPath& ObjectClass : AllowedComponentClasses)
183   Если (const UClass* AllowedClass = ObjectClass.TryLoadClass<UObject>())
185     Вызывает CachedAllowedComponentClasses.Add(AllowedClass)
189 Записывает в bIsComponentCacheDirty значение false
```

<a id="sym-127774"></a>

## __anon7e4ea86d0111::UpdateDependentPropertyInConfigFile

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 29 · function

```
void __anon7e4ea86d0111::UpdateDependentPropertyInConfigFile(URendererSettings * RendererSettings,FProperty * RendererProperty)
```

AST · строки 29–65

```
31 Объявляет — const FString RelativePath = RendererSettings->GetDefaultConfigFilename();
32 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(RelativePath);
34 Объявляет — const bool bIsReadOnly = FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*FullPath);
35 Объявляет — bool bCheckedOutFromSourceControl = false;
37 Если (bIsReadOnly)
42   Если (ISourceControlModule::Get().IsEnabled())
44     Записывает в bCheckedOutFromSourceControl значение USourceControlHelpers::CheckOutOrAddFile(FullPath)
45     Если (!bCheckedOutFromSourceControl)
47       Вызывает UE_LOGF(LogCompositeCore, Warning, "Could not check out '%ls' via source control: %ls", *FullPath, *USourceControlHelpers::LastErrorMsg().ToString())
51   Если (!bCheckedOutFromSourceControl)
53     Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*FullPath, false)
57 Вызывает RendererSettings->UpdateSinglePropertyInConfigFile(RendererProperty, RendererSettings->GetDefaultConfigFilename())
61 Если (bIsReadOnly && !bCheckedOutFromSourceControl)
63   Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*FullPath, true)
```

<a id="sym-127775"></a>

## UCompositeCoreSubsystem::UCompositeCoreSubsystem

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 69 · function

```
UCompositeCoreSubsystem::UCompositeCoreSubsystem()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-127776"></a>

## UCompositeCoreSubsystem::Initialize

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 73 · function

```
void UCompositeCoreSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 73–83

```
75 Вызывает Super::Initialize(Collection)
77 Объявляет — UWorld* World = GetWorld();
79 Если (IsValid(World))
81   Записывает в CompositeCoreViewExtension значение FSceneViewExtensions::NewExtension<FCompositeCoreSceneViewExtension>(World)
```

<a id="sym-127777"></a>

## UCompositeCoreSubsystem::Deinitialize

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 85 · function

```
void UCompositeCoreSubsystem::Deinitialize()
```

AST · строки 85–90

```
87 Вызывает CompositeCoreViewExtension.Reset()
89 Вызывает Super::Deinitialize()
```

<a id="sym-127778"></a>

## UCompositeCoreSubsystem::Tick

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 92 · function

```
void UCompositeCoreSubsystem::Tick(float DeltaTime)
```

Передаёт управление Super::Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает Super::Tick(DeltaTime)
```

<a id="sym-127779"></a>

## UCompositeCoreSubsystem::RegisterPrimitive

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 97 · function

```
void UCompositeCoreSubsystem::RegisterPrimitive(UPrimitiveComponent * InPrimitiveComponent,ECompositeCoreHoldoutManagement HoldoutManagement)
```

AST · строки 97–102

```
99 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents = { InPrimitiveComponent };
101 Вызывает RegisterPrimitives(PrimitiveComponents, HoldoutManagement)
```

<a id="sym-127780"></a>

## UCompositeCoreSubsystem::RegisterPrimitives

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 104 · function

```
void UCompositeCoreSubsystem::RegisterPrimitives(const TArray<UPrimitiveComponent * > & InPrimitiveComponents,ECompositeCoreHoldoutManagement HoldoutManagement)
```

AST · строки 104–112

```
106 Объявляет — const bool bValidSettings = ValidateProjectSettings();
108 Если (bValidSettings && CompositeCoreViewExtension.IsValid())
110   Вызывает CompositeCoreViewExtension->RegisterPrimitives_GameThread(InPrimitiveComponents, HoldoutManagement)
```

<a id="sym-127781"></a>

## UCompositeCoreSubsystem::UnregisterPrimitive

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 114 · function

```
void UCompositeCoreSubsystem::UnregisterPrimitive(UPrimitiveComponent * InPrimitiveComponent,ECompositeCoreHoldoutManagement HoldoutManagement)
```

AST · строки 114–119

```
116 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents = { InPrimitiveComponent };
118 Вызывает UnregisterPrimitives(PrimitiveComponents, HoldoutManagement)
```

<a id="sym-127782"></a>

## UCompositeCoreSubsystem::UnregisterPrimitives

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 121 · function

```
void UCompositeCoreSubsystem::UnregisterPrimitives(const TArray<UPrimitiveComponent * > & InPrimitiveComponents,ECompositeCoreHoldoutManagement HoldoutManagement)
```

AST · строки 121–127

```
123 Если (CompositeCoreViewExtension.IsValid())
125   Вызывает CompositeCoreViewExtension->UnregisterPrimitives_GameThread(InPrimitiveComponents, HoldoutManagement)
```

<a id="sym-127783"></a>

## UCompositeCoreSubsystem::SetRenderWork

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 129 · function

```
void UCompositeCoreSubsystem::SetRenderWork(UE::CompositeCore::FRenderWork && InWork)
```

AST · строки 129–135

```
131 Если (CompositeCoreViewExtension.IsValid())
133   Вызывает CompositeCoreViewExtension->SetRenderWork_GameThread(MoveTemp(InWork))
```

<a id="sym-127784"></a>

## UCompositeCoreSubsystem::ResetRenderWork

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 137 · function

```
void UCompositeCoreSubsystem::ResetRenderWork()
```

AST · строки 137–143

```
139 Если (CompositeCoreViewExtension.IsValid())
141   Вызывает CompositeCoreViewExtension->ResetRenderWork_GameThread()
```

<a id="sym-127785"></a>

## UCompositeCoreSubsystem::SetBuiltInRenderPassOptions

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 145 · function

```
void UCompositeCoreSubsystem::SetBuiltInRenderPassOptions(const UE::CompositeCore::FBuiltInRenderPassOptions & InOptions)
```

AST · строки 145–151

```
147 Если (CompositeCoreViewExtension.IsValid())
149   Вызывает CompositeCoreViewExtension->SetBuiltInRenderPassOptions_GameThread(InOptions)
```

<a id="sym-127786"></a>

## UCompositeCoreSubsystem::ResetBuiltInRenderPassOptions

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 153 · function

```
void UCompositeCoreSubsystem::ResetBuiltInRenderPassOptions()
```

AST · строки 153–159

```
155 Если (CompositeCoreViewExtension.IsValid())
157   Вызывает CompositeCoreViewExtension->ResetBuiltInRenderPassOptions_GameThread()
```

<a id="sym-127787"></a>

## UCompositeCoreSubsystem::IsProjectSettingsValid

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 161 · function

```
bool UCompositeCoreSubsystem::IsProjectSettingsValid()
```

AST · строки 161–170

```
163 Объявляет — static const auto CVarAlphaOutput = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PostProcessing.PropagateAlpha"));
164 Объявляет — static const auto CVarSupportPrimitiveAlphaHoldout = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Deferred.SupportPrimitiveAlphaHoldout"));
166 Объявляет — const bool bAlphaOutput = CVarAlphaOutput ? CVarAlphaOutput->GetBool() : false;
167 Объявляет — const bool bSupportPrimitiveAlphaHoldout = CVarSupportPrimitiveAlphaHoldout ? CVarSupportPrimitiveAlphaHoldout->GetBool() : false;
169 Возвращает bAlphaOutput && bSupportPrimitiveAlphaHoldout
```

<a id="sym-127788"></a>

## UCompositeCoreSubsystem::ValidateProjectSettings

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 172 · function

```
bool UCompositeCoreSubsystem::ValidateProjectSettings()
```

AST · строки 172–187

```
174 Объявляет — const bool bValidSettings = IsProjectSettingsValid();
176 Если (!bValidSettings )
178   Ветка препроцессора — #if WITH_EDITOR
180     Вызывает UE_CALL_ONCE([&]{ PrimitiveHoldoutSettingsNotification(); })
181     Ветка препроцессора — #else
182       Вызывает UE_CALL_ONCE([&]{ UE_LOGF(LogCompositeCore, Warning, "Both \"Alpha Output\" and \"Support Primitive Alpha Holdout\" project settings must be enabled for holdout composite."); })
186 Возвращает bValidSettings
```

<a id="sym-127789"></a>

## UCompositeCoreSubsystem::ValidateProjectSettings::__anon7e4ea86d0202

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 180 · function

```
UCompositeCoreSubsystem::ValidateProjectSettings::__anon7e4ea86d0202
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [&]
180 Вызывает PrimitiveHoldoutSettingsNotification()
```

<a id="sym-127790"></a>

## UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 190 · function

```
void UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification()
```

AST · строки 190–330

```
192 Объявляет — URendererSettings* RendererSettings = GetMutableDefault<URendererSettings>();
193 Вызывает check(RendererSettings)
195 Объявляет — const bool bAlphaOutputMissing = !RendererSettings->bEnableAlphaChannelInPostProcessing;
196 Объявляет — const bool bPrimitiveHoldoutMissing = !RendererSettings->bDeferredSupportPrimitiveAlphaHoldout;
198 Если (!bAlphaOutputMissing && !bPrimitiveHoldoutMissing)
200   Вызывает UE_LOGF(LogCompositeCore, Warning, "\"Alpha Output\" and \"Support Primitive Alpha Holdout\" project settings are valid, but one or more console variables have been disabled.")
201   Завершает вызов без значения
204 Объявляет — const FText AlphaOutputSettingOption = LOCTEXT("HoldoutSetting_AlphaOutput", "\n- Alpha Output");
205 Объявляет — const FText PrimitiveHoldoutSettingOption = LOCTEXT("HoldoutSetting_PrimitiveHoldout", "\n- Support Primitive Alpha Holdout");
206 Объявляет — const FText HoldoutText = FText::Format(LOCTEXT("HoldoutSettingPrompt", "The following project setting(s) must be enabled for holdout composite:{0}{1}\n\nWarning: update can add renderer performance costs."), bAlphaOutputMissing ? AlphaOutputSettingOption : FText::GetEmpty(), bPrimitiveHoldoutMissing ? PrimitiveHoldoutSettingOption : FText::GetEmpty());
207 Объявляет — const FText HoldoutConfirmText = LOCTEXT("HoldoutSettingConfirm", "Enable (DefaultEngine.ini)");
208 Объявляет — const FText HoldoutCancelText = LOCTEXT("HoldoutSettingCancel", "Not Now");
211 Операция — struct FSuppressDialogOptions { static bool ShouldSuppressModal() { bool bSuppressNotification = false; GConfig->GetBool(TEXT("CompositeCore"), TEXT("SuppressCompositeCorePromptNotification"), bSuppressNotification, GEditorPerProjectIni); return bSuppressNotification; } static ECheckBoxState GetDontAskAgainCheckBoxState() { return ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } static void OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState) { // If the user selects to not show this again, set that in the config so we know about it in between sessions const bool bSuppressNotification = (NewState == ECheckBoxState::Checked); GConfig->SetBool(TEXT("CompositeCore"), TEXT("SuppressCompositeCorePromptNotification"), bSuppressNotification, GEditorPerProjectIni); } }
234 Если (FSuppressDialogOptions::ShouldSuppressModal())
236   Завершает вызов без значения
239 Объявляет — FSimpleDelegate OnConfirmDelegate = FSimpleDelegate::CreateLambda( [WeakThis = MakeWeakObjectPtr(this), RendererSettings]() { if (IsValid(RendererSettings)) { if (!RendererSettings->bDeferredSupportPrimitiveAlphaHoldout) { FProperty* Property = RendererSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, bDeferredSupportPrimitiveAlphaHoldout)); RendererSettings->PreEditChange(Property); RendererSettings->bDeferredSupportPrimitiveAlphaHoldout = true; FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet, { RendererSettings }); RendererSettings->PostEditChangeProperty(PropertyChangedEvent); UpdateDependentPropertyInConfigFile(RendererSettings, Property); // SupportPrimitiveAlphaHoldout requires shader recompilation, ask for a restart. FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor").OnApplicationRestartRequired(); } if (!RendererSettings->bEnableAlphaChannelInPostProcessing) { FProperty* Property = RendererSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableAlphaChannelInPostProcessing)); RendererSettings->PreEditChange(Property); RendererSettings->bEnableAlphaChannelInPostProcessing = true; FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet, { RendererSettings }); RendererSettings->PostEditChangeProperty(PropertyChangedEvent); UpdateDependentPropertyInConfigFile(RendererSettings, Property); } } TStrongObjectPtr<UCompositeCoreSubsystem> Subsystem = WeakThis.Pin(); if (Subsystem.IsValid()) { TSharedPtr<SNotificationItem> NotificationItem = Subsystem->HoldoutNotificationItem.Pin(); if (NotificationItem.IsValid()) { NotificationItem->SetCompletionState(SNotificationItem::CS_Success); NotificationItem->ExpireAndFadeout(); } Subsystem->HoldoutNotificationItem.Reset(); } } );
287 Объявляет — FSimpleDelegate OnCancelDelegate = FSimpleDelegate::CreateLambda( [WeakThis = MakeWeakObjectPtr(this)]() { TStrongObjectPtr<UCompositeCoreSubsystem> Subsystem = WeakThis.Pin(); if (Subsystem.IsValid()) { TSharedPtr<SNotificationItem> NotificationItem = Subsystem->HoldoutNotificationItem.Pin(); if (NotificationItem.IsValid()) { NotificationItem->SetCompletionState(SNotificationItem::CS_None); NotificationItem->ExpireAndFadeout(); } Subsystem->HoldoutNotificationItem.Reset(); } } );
305 Объявляет — FNotificationInfo Info(HoldoutText);
306 Записывает в Info.bFireAndForget значение false
307 Записывает в Info.bUseLargeFont значение false
308 Записывает в Info.bUseThrobber значение false
309 Записывает в Info.bUseSuccessFailIcons значение false
310 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(HoldoutConfirmText, FText(), OnConfirmDelegate))
311 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(HoldoutCancelText, FText(), OnCancelDelegate))
314 Записывает в Info.CheckBoxState значение TAttribute<ECheckBoxState>::Create(&FSuppressDialogOptions::GetDontAskAgainCheckBoxState)
315 Записывает в Info.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic(&FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged)
316 Записывает в Info.CheckBoxText значение LOCTEXT("DontShowThisAgainCheckBoxMessage", "Don't show this again")
318 Если (HoldoutNotificationItem.IsValid())
320   Вызывает HoldoutNotificationItem.Pin()->ExpireAndFadeout()
321   Вызывает HoldoutNotificationItem.Reset()
324 Записывает в HoldoutNotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
326 Если (HoldoutNotificationItem.IsValid())
328   Вызывает HoldoutNotificationItem.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-127791"></a>

## UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::FSuppressDialogOptions::ShouldSuppressModal

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 213 · function

```
bool UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::FSuppressDialogOptions::ShouldSuppressModal()
```

AST · строки 213–218

```
215 Объявляет — bool bSuppressNotification = false;
216 Вызывает GConfig->GetBool(TEXT("CompositeCore"), TEXT("SuppressCompositeCorePromptNotification"), bSuppressNotification, GEditorPerProjectIni)
217 Возвращает bSuppressNotification
```

<a id="sym-127792"></a>

## UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::FSuppressDialogOptions::GetDontAskAgainCheckBoxState

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 220 · function

```
ECheckBoxState UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::FSuppressDialogOptions::GetDontAskAgainCheckBoxState()
```

AST · строки 220–223

```
222 Возвращает ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-127793"></a>

## UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 225 · function

```
void UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState)
```

AST · строки 225–230

```
228 Объявляет — const bool bSuppressNotification = (NewState == ECheckBoxState::Checked);
229 Вызывает GConfig->SetBool(TEXT("CompositeCore"), TEXT("SuppressCompositeCorePromptNotification"), bSuppressNotification, GEditorPerProjectIni)
```

<a id="sym-127794"></a>

## UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::__anon7e4ea86d0302

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 241 · function

```
UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::__anon7e4ea86d0302()
```

Лямбда AST · строки 241–284

```
240 Захват лямбды — [WeakThis = MakeWeakObjectPtr(this), RendererSettings]
242 Если (IsValid(RendererSettings))
244   Если (!RendererSettings->bDeferredSupportPrimitiveAlphaHoldout)
246     Объявляет — FProperty* Property = RendererSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, bDeferredSupportPrimitiveAlphaHoldout));
247     Вызывает RendererSettings->PreEditChange(Property)
249     Записывает в RendererSettings->bDeferredSupportPrimitiveAlphaHoldout значение true
251     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet, { RendererSettings });
252     Вызывает RendererSettings->PostEditChangeProperty(PropertyChangedEvent)
253     Вызывает UpdateDependentPropertyInConfigFile(RendererSettings, Property)
256     Вызывает FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor").OnApplicationRestartRequired()
259   Если (!RendererSettings->bEnableAlphaChannelInPostProcessing)
261     Объявляет — FProperty* Property = RendererSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableAlphaChannelInPostProcessing));
262     Вызывает RendererSettings->PreEditChange(Property)
264     Записывает в RendererSettings->bEnableAlphaChannelInPostProcessing значение true
266     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet, { RendererSettings });
267     Вызывает RendererSettings->PostEditChangeProperty(PropertyChangedEvent)
268     Вызывает UpdateDependentPropertyInConfigFile(RendererSettings, Property)
272 Объявляет — TStrongObjectPtr<UCompositeCoreSubsystem> Subsystem = WeakThis.Pin();
273 Если (Subsystem.IsValid())
275   Объявляет — TSharedPtr<SNotificationItem> NotificationItem = Subsystem->HoldoutNotificationItem.Pin();
276   Если (NotificationItem.IsValid())
278     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
279     Вызывает NotificationItem->ExpireAndFadeout()
282   Вызывает Subsystem->HoldoutNotificationItem.Reset()
```

<a id="sym-127795"></a>

## UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::__anon7e4ea86d0402

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/CompositeCoreSubsystem.cpp, строка 289 · function

```
UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification::__anon7e4ea86d0402()
```

Лямбда AST · строки 289–302

```
288 Захват лямбды — [WeakThis = MakeWeakObjectPtr(this)]
290 Объявляет — TStrongObjectPtr<UCompositeCoreSubsystem> Subsystem = WeakThis.Pin();
291 Если (Subsystem.IsValid())
293   Объявляет — TSharedPtr<SNotificationItem> NotificationItem = Subsystem->HoldoutNotificationItem.Pin();
294   Если (NotificationItem.IsValid())
296     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_None)
297     Вызывает NotificationItem->ExpireAndFadeout()
300   Вызывает Subsystem->HoldoutNotificationItem.Reset()
```

<a id="sym-127796"></a>

## UE::CompositeCore::Private::FindPrimitiveComponents

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 29 · function

```
TArray<UPrimitiveComponent * > UE::CompositeCore::Private::FindPrimitiveComponents(USceneComponent * InParentComponent)
```

AST · строки 29–62

```
31 Объявляет — const UCompositeCorePluginSettings* PluginSettings = GetDefault<UCompositeCorePluginSettings>();
32 Вызывает check(PluginSettings)
34 Объявляет — TArray<UPrimitiveComponent*> OutPrimitiveComponents;
36 Если (IsValid(InParentComponent))
39   Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(InParentComponent);
41   Если (PluginSettings->IsAllowedPrimitiveClass(PrimitiveComponent))
43     Вызывает OutPrimitiveComponents.Add(PrimitiveComponent)
47   Объявляет — TArray<USceneComponent*> ParentChildComponents;
48   Вызывает InParentComponent->GetChildrenComponents(true /*bIncludeAllDescendants*/, ParentChildComponents)
50   Перебор — for (USceneComponent* ParentChild : ParentChildComponents)
52     Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(ParentChild);
54     Если (PluginSettings->IsAllowedPrimitiveClass(PrimitiveComponent))
56       Вызывает OutPrimitiveComponents.Add(PrimitiveComponent)
61 Возвращает OutPrimitiveComponents
```

<a id="sym-127797"></a>

## UHoldoutCompositeComponent::UHoldoutCompositeComponent

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 69 · function

```
UHoldoutCompositeComponent::UHoldoutCompositeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 69–81

```
70 Инициализирует — : Super(ObjectInitializer)
72 Если (UE::CompositeCore::IsRegisterPrimitivesOnTickEnabled())
74   Записывает в PrimaryComponentTick.TickGroup значение TG_PostUpdateWork
75   Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
76   Записывает в PrimaryComponentTick.bCanEverTick значение true
77   Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение true
78   Записывает в bTickInEditor значение true
79   Записывает в bAutoActivate значение true
```

<a id="sym-127798"></a>

## UHoldoutCompositeComponent::BeginDestroy

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 83 · function

```
void UHoldoutCompositeComponent::BeginDestroy()
```

AST · строки 83–89

```
85 Вызывает Super::BeginDestroy()
88 Вызывает UnregisterCompositeImpl()
```

<a id="sym-127799"></a>

## UHoldoutCompositeComponent::OnRegister

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 91 · function

```
void UHoldoutCompositeComponent::OnRegister()
```

AST · строки 91–99

```
93 Вызывает Super::OnRegister()
95 Если (!UE::CompositeCore::IsRegisterPrimitivesOnTickEnabled())
97   Вызывает RegisterCompositeImpl()
```

<a id="sym-127800"></a>

## UHoldoutCompositeComponent::OnUnregister

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 101 · function

```
void UHoldoutCompositeComponent::OnUnregister()
```

AST · строки 101–109

```
103 Если (!UE::CompositeCore::IsRegisterPrimitivesOnTickEnabled())
105   Вызывает UnregisterCompositeImpl()
108 Вызывает Super::OnUnregister()
```

<a id="sym-127801"></a>

## UHoldoutCompositeComponent::TickComponent

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 111 · function

```
void UHoldoutCompositeComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 111–119

```
113 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
115 Если (UE::CompositeCore::IsRegisterPrimitivesOnTickEnabled())
117   Вызывает RegisterCompositeImpl()
```

<a id="sym-127802"></a>

## UHoldoutCompositeComponent::DetachFromComponent

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 121 · function

```
void UHoldoutCompositeComponent::DetachFromComponent(const FDetachmentTransformRules & DetachmentRules)
```

AST · строки 121–127

```
124 Вызывает UnregisterCompositeImpl()
126 Вызывает Super::DetachFromComponent(DetachmentRules)
```

<a id="sym-127803"></a>

## UHoldoutCompositeComponent::PostEditChangeProperty

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 130 · function

```
void UHoldoutCompositeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 130–145

```
132 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
134 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, bIsEnabled))
136   Если (bIsEnabled)
138     Вызывает RegisterCompositeImpl()
140   Иначе
142     Вызывает UnregisterCompositeImpl()
```

<a id="sym-127804"></a>

## UHoldoutCompositeComponent::OnComponentCreated

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 148 · function

```
void UHoldoutCompositeComponent::OnComponentCreated()
```

AST · строки 148–153

```
150 Вызывает Super::OnComponentCreated()
152 Вызывает OnComponentCreatedDelegate.Broadcast(this)
```

<a id="sym-127805"></a>

## UHoldoutCompositeComponent::OnAttachmentChanged

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 155 · function

```
void UHoldoutCompositeComponent::OnAttachmentChanged()
```

AST · строки 155–217

```
157 Вызывает Super::OnAttachmentChanged()
159 Вызывает UnregisterCompositeImpl()
161 Объявляет — USceneComponent* SceneComponent = GetAttachParent();
162 Если (IsValid(SceneComponent))
164   Объявляет — TArray<UPrimitiveComponent*> ParentPrimitives = UE::CompositeCore::Private::FindPrimitiveComponents(SceneComponent);
165   Если (ParentPrimitives.IsEmpty())
167     Ветка препроцессора — #if WITH_EDITOR
168       Объявляет — const UCompositeCorePluginSettings* PluginSettings = GetDefault<UCompositeCorePluginSettings>();
170       Если (!PluginSettings->IsAllowedComponentClass(SceneComponent))
173         Операция — struct FSuppressDialogOptions { static bool ShouldSuppressModal() { bool bSuppressNotification = false; GConfig->GetBool(TEXT("CompositeCore"), TEXT("SuppressCompositeCorePrimitiveWarning"), bSuppressNotification, GEditorPerProjectIni); return bSuppressNotification; } static ECheckBoxState GetDontAskAgainCheckBoxState() { return ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } static void OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState) { // If the user selects to not show this again, set that in the config so we know about it in between sessions const bool bSuppressNotification = (NewState == ECheckBoxState::Checked); GConfig->SetBool(TEXT("CompositeCore"), TEXT("SuppressCompositeCorePrimitiveWarning"), bSuppressNotification, GEditorPerProjectIni); } }
196         Если (!FSuppressDialogOptions::ShouldSuppressModal())
198           Объявляет — FNotificationInfo Info(LOCTEXT("CompositeParentNotification", "The composite component must be parented to a primitive component (or one that has primitives)."));
200           Записывает в Info.ExpireDuration значение 5.0f
203           Записывает в Info.CheckBoxState значение TAttribute<ECheckBoxState>::Create(&FSuppressDialogOptions::GetDontAskAgainCheckBoxState)
204           Записывает в Info.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic(&FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged)
205           Записывает в Info.CheckBoxText значение LOCTEXT("DontShowThisAgainCheckBoxMessage", "Don't show this again")
207           Вызывает FSlateNotificationManager::Get().AddNotification(Info)
212   Иначе
214     Вызывает RegisterCompositeImpl()
```

<a id="sym-127806"></a>

## UHoldoutCompositeComponent::OnAttachmentChanged::FSuppressDialogOptions::ShouldSuppressModal

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 175 · function

```
bool UHoldoutCompositeComponent::OnAttachmentChanged::FSuppressDialogOptions::ShouldSuppressModal()
```

AST · строки 175–180

```
177 Объявляет — bool bSuppressNotification = false;
178 Вызывает GConfig->GetBool(TEXT("CompositeCore"), TEXT("SuppressCompositeCorePrimitiveWarning"), bSuppressNotification, GEditorPerProjectIni)
179 Возвращает bSuppressNotification
```

<a id="sym-127807"></a>

## UHoldoutCompositeComponent::OnAttachmentChanged::FSuppressDialogOptions::GetDontAskAgainCheckBoxState

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 182 · function

```
ECheckBoxState UHoldoutCompositeComponent::OnAttachmentChanged::FSuppressDialogOptions::GetDontAskAgainCheckBoxState()
```

AST · строки 182–185

```
184 Возвращает ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-127808"></a>

## UHoldoutCompositeComponent::OnAttachmentChanged::FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 187 · function

```
void UHoldoutCompositeComponent::OnAttachmentChanged::FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState)
```

AST · строки 187–192

```
190 Объявляет — const bool bSuppressNotification = (NewState == ECheckBoxState::Checked);
191 Вызывает GConfig->SetBool(TEXT("CompositeCore"), TEXT("SuppressCompositeCorePrimitiveWarning"), bSuppressNotification, GEditorPerProjectIni)
```

<a id="sym-127809"></a>

## UHoldoutCompositeComponent::IsEnabled

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 219 · function

```
bool UHoldoutCompositeComponent::IsEnabled() const
```

AST · строки 219–222

```
221 Возвращает bIsEnabled
```

<a id="sym-127810"></a>

## UHoldoutCompositeComponent::SetEnabled

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 224 · function

```
void UHoldoutCompositeComponent::SetEnabled(bool bInIsEnabled)
```

AST · строки 224–239

```
226 Если (bIsEnabled != bInIsEnabled)
228   Записывает в bIsEnabled значение bInIsEnabled
230   Если (bIsEnabled)
232     Вызывает RegisterCompositeImpl()
234   Иначе
236     Вызывает UnregisterCompositeImpl()
```

<a id="sym-127811"></a>

## UHoldoutCompositeComponent::RegisterCompositeImpl

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 241 · function

```
void UHoldoutCompositeComponent::RegisterCompositeImpl()
```

AST · строки 241–257

```
243 Объявляет — using namespace UE::CompositeCore;
245 Если (!bIsEnabled)
247   Завершает вызов без значения
250 Объявляет — UCompositeCoreSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeCoreSubsystem>(GetWorld());
251 Объявляет — TArray<UPrimitiveComponent*> ParentPrimitives = Private::FindPrimitiveComponents(GetAttachParent());
253 Если (IsValid(Subsystem) && !ParentPrimitives.IsEmpty())
255   Вызывает Subsystem->RegisterPrimitives(ParentPrimitives)
```

<a id="sym-127812"></a>

## UHoldoutCompositeComponent::UnregisterCompositeImpl

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/HoldoutCompositeComponent.cpp, строка 259 · function

```
void UHoldoutCompositeComponent::UnregisterCompositeImpl()
```

AST · строки 259–270

```
261 Объявляет — using namespace UE::CompositeCore::Private;
263 Объявляет — UCompositeCoreSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeCoreSubsystem>(GetWorld());
264 Объявляет — TArray<UPrimitiveComponent*> ParentPrimitives = FindPrimitiveComponents(GetAttachParent());
266 Если (IsValid(Subsystem) && !ParentPrimitives.IsEmpty())
268   Вызывает Subsystem->UnregisterPrimitives(ParentPrimitives)
```

<a id="sym-127813"></a>

## FCompositeCoreDilateShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassDilate.cpp, строка 16 · prototype

```
FCompositeCoreDilateShader::DECLARE_GLOBAL_SHADER(FCompositeCoreDilateShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-127814"></a>

## FCompositeCoreDilateShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassDilate.cpp, строка 17 · prototype

```
FCompositeCoreDilateShader::SHADER_USE_PARAMETER_STRUCT(FCompositeCoreDilateShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-127815"></a>

## FCompositeCoreDilateShader::SHADER_PARAMETER_STRUCT

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassDilate.cpp, строка 23 · function

```
FParameters, FCompositeCoreDilateShader::SHADER_PARAMETER_STRUCT(FScreenPassTextureInput,Input)
```

Границы Ctags · строки 23–36

```
33 Вызывает OutEnvironment.SetDefine(TEXT("TILE_SIZE"), ThreadGroupSize)
35 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-127816"></a>

## UE::CompositeCore::Private::AddDilatePass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassDilate.cpp, строка 48 · function

```
void UE::CompositeCore::Private::AddDilatePass(FRDGBuilder & GraphBuilder,FRDGTextureRef Input,FRDGTextureRef Output,ERHIFeatureLevel::Type FeatureLevel,const FDilateInputs & PassInputs)
```

AST · строки 48–85

```
50 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeCoreDilate, "CompositeCore.Dilate")
52 Вызывает checkf(Input->Desc.Extent == Output->Desc.Extent, TEXT("AddDilatePass: Input (%dx%d) and Output (%dx%d) must have matching extents"), Input->Desc.Extent.X, Input->Desc.Extent.Y, Output->Desc.Extent.X, Output->Desc.Extent.Y)
55 Вызывает checkf(EnumHasAnyFlags(Output->Desc.Flags, TexCreate_UAV), TEXT("AddDilatePass: Output texture '%s' must have TexCreate_UAV set."), Output->Name)
58 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(FeatureLevel);
59 Объявляет — const FIntPoint TextureSize = Input->Desc.Extent;
62 Объявляет — FScreenPassTexture InputScreenPass(Input, FIntRect(FIntPoint::ZeroValue, TextureSize));
64 Объявляет — FCompositeCoreDilateShader::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompositeCoreDilateShader::FParameters>();
65 Записывает в PassParameters->Input значение GetScreenPassTextureInput(InputScreenPass, TStaticSamplerState<SF_Point>::GetRHI())
66 Объявляет — FScreenPassTexture OutputScreenPass(Output, FIntRect(FIntPoint::ZeroValue, TextureSize));
67 Записывает в PassParameters->Output значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(OutputScreenPass))
68 Записывает в PassParameters->RWOutputTexture значение GraphBuilder.CreateUAV(Output)
69 Записывает в PassParameters->bInvertedAlpha значение 1
70 Записывает в PassParameters->bOpacifyOutput значение PassInputs.bOpacifyOutput
71 Записывает в PassParameters->AlphaThreshold значение PassInputs.AlphaThreshold
73 Объявляет — FCompositeCoreDilateShader::FPermutationDomain PermutationVector;
74 Вызывает PermutationVector.Set<FCompositeCoreDilateShader::FDilationSize>(FMath::Clamp(PassInputs.DilationSize, 0, 2))
76 Объявляет — TShaderMapRef<FCompositeCoreDilateShader> ComputeShader(GlobalShaderMap, PermutationVector);
77 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CompositeCore.Dilate (%dx%d)", TextureSize.X, TextureSize.Y), GSupportsEfficientAsyncCompute ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TextureSize, FCompositeCoreDilateShader::ThreadGroupSize) )
```

<a id="sym-127817"></a>

## UE::CompositeCore::Private::GetPostProcessingDesc

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassDilate.cpp, строка 87 · function

```
FRDGTextureDesc UE::CompositeCore::Private::GetPostProcessingDesc(FRDGTextureDesc InDesc,EPixelFormat InOutputFormat)
```

AST · строки 87–102

```
89 Объявляет — FRDGTextureDesc OutputDesc = InDesc;
90 Записывает в OutputDesc.Dimension значение ETextureDimension::Texture2D
91 Записывает в OutputDesc.ArraySize значение 1
93 Вызывает OutputDesc.Reset()
94 Если (InOutputFormat != PF_Unknown)
96   Записывает в OutputDesc.Format значение InOutputFormat
98 Записывает в OutputDesc.ClearValue значение FClearValueBinding(FLinearColor::Black)
99 Обновляет OutputDesc.Flags операцией &= с (~ETextureCreateFlags::FastVRAM)
101 Возвращает OutputDesc
```

<a id="sym-127818"></a>

## UE::CompositeCore::Private::AddDilatePass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassDilate.h, строка 31 · prototype

```
void UE::CompositeCore::Private::AddDilatePass(FRDGBuilder & GraphBuilder,FRDGTextureRef Input,FRDGTextureRef Output,ERHIFeatureLevel::Type FeatureLevel,const FDilateInputs & PassInputs={})
```

[Разбор связанной реализации](symbols-0128.md#sym-127816)

Комментарий исходника

```
Compute shader dilation pass of non-translucent color texels. This is done as preparation
for compositing to hide aliasing under the main render's anti-aliased edges, with an
optional opacification step.
```

<a id="sym-127819"></a>

## FCompositeCoreDisplayTransformShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassFXAAProxy.cpp, строка 19 · prototype

```
FCompositeCoreDisplayTransformShader::DECLARE_GLOBAL_SHADER(FCompositeCoreDisplayTransformShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-127820"></a>

## FCompositeCoreDisplayTransformShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassFXAAProxy.cpp, строка 20 · prototype

```
FCompositeCoreDisplayTransformShader::SHADER_USE_PARAMETER_STRUCT(FCompositeCoreDisplayTransformShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-127821"></a>

## UE::CompositeCore::Private::AddDisplayTransformPass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassFXAAProxy.cpp, строка 39 · function

```
FScreenPassTexture UE::CompositeCore::Private::AddDisplayTransformPass(FRDGBuilder & GraphBuilder,const FScreenPassViewInfo ViewInfo,const FScreenPassTexture & Input,const FScreenPassRenderTarget & OverrideOutput,bool bIsForward,float InGamma)
```

AST · строки 39–79

```
41 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeCoreDisplayTransform, "CompositeCore.DisplayTransform")
43 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(ViewInfo.FeatureLevel);
45 Объявляет — FScreenPassRenderTarget Output = OverrideOutput;
47 Если (!Output.IsValid())
49   Объявляет — FRDGTextureDesc OutputDesc = Input.Texture->Desc;
50   Обновляет OutputDesc.Flags операцией |= с TexCreate_RenderTargetable
51   Записывает в OutputDesc.Format значение FCompositeCorePassProxy::GetSceneColorFormatChecked()
52   Записывает в OutputDesc.Extent значение Input.ViewRect.Size()
54   Объявляет — const FIntRect ZeroBasedViewRect(FIntPoint::ZeroValue, Input.ViewRect.Size());
55   Записывает в Output значение FScreenPassRenderTarget(GraphBuilder.CreateTexture(OutputDesc, TEXT("FXAACompositePass")), ZeroBasedViewRect, ERenderTargetLoadAction::ENoAction)
58 Объявляет — FCompositeCoreDisplayTransformShader::FParameters* Parameters = GraphBuilder.AllocParameters<FCompositeCoreDisplayTransformShader::FParameters>();
59 Записывает в Parameters->Input значение GetScreenPassTextureInput(Input, TStaticSamplerState<>::GetRHI())
60 Записывает в Parameters->SvPositionToInputTextureUV значение ( FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Output), FScreenTransform::ETextureBasis::TexelPosition, FScreenTransform::ETextureBasis::ViewportUV) * FScreenTransform::ChangeTextureBasisFromTo(FScreenPassTextureViewport(Input), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TextureUV))
63 Записывает в Parameters->bIsForward значение bIsForward
64 Записывает в Parameters->Gamma значение InGamma
65 Записывает в Parameters->InvGamma значение FMath::SafeDivide(1.0f, InGamma)
66 Записывает в Parameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
68 Объявляет — TShaderMapRef<FCompositeCoreDisplayTransformShader> PixelShader(GlobalShaderMap);
69 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("Composite.DisplayTransform (%dx%d)", Output.ViewRect.Width(), Output.ViewRect.Height()), PixelShader, Parameters, Output.ViewRect )
78 Возвращает Output
```

<a id="sym-127822"></a>

## UE::CompositeCore::FFXAAPassProxy::Add

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassFXAAProxy.cpp, строка 82 · function

```
FPassTexture UE::CompositeCore::FFXAAPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 82–124

```
84 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeCoreFXAA, "CompositeCore.FXAA")
86 Вызывает check(ValidateInputs(Inputs))
88 Объявляет — FScreenPassTexture Input = Inputs[0].Texture;
89 Объявляет — FResourceMetadata Metadata = Inputs[0].Metadata;
90 Объявляет — const bool bLinearSourceColors = (Metadata.Encoding == EEncoding::Linear);
91 Объявляет — const bool bApplyDisplayTransform = bLinearSourceColors && bDisplayTransform;
93 Если (bApplyDisplayTransform)
96   Объявляет — constexpr bool bIsForward = true;
97   Записывает в Input значение Private::AddDisplayTransformPass(GraphBuilder, InView, Input, {}, bIsForward)
100 Объявляет — static IConsoleVariable* FXAAQualityCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.FXAA.Quality"));
101 Вызывает check(FXAAQualityCVar)
102 Объявляет — const int32 Quality = QualityOverride.IsSet() ? QualityOverride.GetValue() : FXAAQualityCVar->GetInt();
104 Объявляет — FFXAAInputs FXAAInputs{};
105 Записывает в FXAAInputs.SceneColor значение Input
106 Записывает в FXAAInputs.Quality значение static_cast<EFXAAQuality>(FMath::Clamp(Quality, 0, static_cast<int32>(EFXAAQuality::MAX) - 1))
107 Если (!bApplyDisplayTransform)
109   Записывает в FXAAInputs.OverrideOutput значение Inputs.OverrideOutput.IsValid() ? Inputs.OverrideOutput : CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, Input.Texture->Desc, TEXT("CompositeCorePassFXAA"))
114 Объявляет — FScreenPassTexture Output = AddFXAAPass(GraphBuilder, InView, FXAAInputs);
116 Если (bApplyDisplayTransform)
119   Объявляет — constexpr bool bIsForward = false;
120   Записывает в Output значение Private::AddDisplayTransformPass(GraphBuilder, InView, Output, Inputs.OverrideOutput, bIsForward)
123 Возвращает FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-127823"></a>

## FCompositeCoreMergeShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassMergeProxy.cpp, строка 31 · prototype

```
FCompositeCoreMergeShader::DECLARE_GLOBAL_SHADER(FCompositeCoreMergeShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-127824"></a>

## FCompositeCoreMergeShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassMergeProxy.cpp, строка 32 · prototype

```
FCompositeCoreMergeShader::SHADER_USE_PARAMETER_STRUCT(FCompositeCoreMergeShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-127825"></a>

## UE::CompositeCore::GetPassTextureParameters

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassMergeProxy.cpp, строка 79 · function

```
FCompositeCoreMergeShader::FInputPassTextureParameters UE::CompositeCore::GetPassTextureParameters(const UE::CompositeCore::FPassInput & Input,const FResourceMetadata & OutputMetadata,const FPassContext & PassContext,const FSceneViewFamily * Family,const bool bIsLensDistortionActive,const float InPreExposure)
```

AST · строки 79–120

```
87 Объявляет — FCompositeCoreMergeShader::FInputPassTextureParameters Parameters;
89 Записывает в Parameters.Texture значение Input.Texture.Texture
90 Записывает в Parameters.Sampler значение Input.Metadata.GetSamplerState()
91 Записывает в Parameters.bInvertedAlpha значение Input.Metadata.bInvertedAlpha
92 Записывает в Parameters.SourceEncoding значение static_cast<uint32>(Input.Metadata.Encoding)
93 Записывает в Parameters.Exposure значение 1.0f
95 Если (CVarCompositeCoreApplyPreExposure.GetValueOnRenderThread())
98   Если (PassContext.bOutputSceneColor && !Input.Metadata.bPreExposed)
100     Записывает в Parameters.Exposure значение InPreExposure
104 Записывает в Parameters.DistortionUV значение static_cast<uint32>(EDistortionUV::None)
106 Если (bIsLensDistortionActive)
108   Объявляет — const bool bDistortedInput = Input.Metadata.bDistorted;
109   Объявляет — const bool bDistortedOutput = OutputMetadata.bDistorted;
112   Если (bDistortedInput != bDistortedOutput)
115     Записывает в Parameters.DistortionUV значение static_cast<uint32>(bDistortedInput ? EDistortionUV::Distorted : EDistortionUV::Undistorted)
119 Возвращает Parameters
```

<a id="sym-127826"></a>

## UE::CompositeCore::FMergePassProxy::FMergePassProxy

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassMergeProxy.cpp, строка 122 · function

```
UE::CompositeCore::FMergePassProxy::FMergePassProxy(FPassInputDeclArray InPassDeclaredInputs,ECompositeCoreMergeOp InMergeOp,const TCHAR * InParentName,ELensDistortionHandling bInUseLensDistortion,bool bInUltimatteBlend)
```

AST · строки 122–129

```
123 Инициализирует — : FCompositeCorePassProxy(MoveTemp(InPassDeclaredInputs)) , MergeOp(InMergeOp) , ParentName(InParentName) , bUseLensDistortion(bInUseLensDistortion) , bUltimatteBlend(bInUltimatteBlend)
128 Пустое тело функции.
```

<a id="sym-127827"></a>

## UE::CompositeCore::FMergePassProxy::Add

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassMergeProxy.cpp, строка 131 · function

```
FPassTexture UE::CompositeCore::FMergePassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 131–237

```
133 Вызывает check(ValidateInputs(Inputs))
134 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositeCoreMerge, "CompositeCore.Merge (%s) %dx%d", ParentName, Inputs[0].Texture.ViewRect.Width(), Inputs[0].Texture.ViewRect.Height() )
140 Вызывает UE_LOGF(LogCompositeCore, VeryVerbose, "CompositeCore.Merge: %ls", ParentName)
142 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
143 Объявляет — const FSceneViewFamily* Family = InView.Family;
144 Объявляет — FResourceMetadata OutMetadata = {};
146 Объявляет — const FLensDistortionLUT& LensDistortionLUT = LensDistortion::GetLUTUnsafe(InView);
147 Объявляет — const bool bIsLensDistortionActive = static_cast<bool>(bUseLensDistortion) && LensDistortionLUT.IsEnabled() && PassContext.Location >= ISceneViewExtension::EPostProcessingPass::SSRInput;
150 Если (bIsLensDistortionActive && PassContext.bOutputSceneColor)
152   Объявляет — const LensDistortion::EPassLocation EngineLocation = LensDistortion::GetPassLocationUnsafe(InView);
155   Записывает в OutMetadata.bDistorted значение (PassContext.Location > ISceneViewExtension::EPostProcessingPass::SSRInput) && (EngineLocation == LensDistortion::EPassLocation::TSR)
158 Иначе
161   Записывает в OutMetadata.bDistorted значение Inputs[0].Metadata.bDistorted
165 Если (PassContext.bOutputSceneColor)
167   Записывает в OutMetadata.bInvertedAlpha значение true
169   Если (PassContext.Location >= ISceneViewExtension::EPostProcessingPass::Tonemap)
171     Если ((Family->EngineShowFlags.Tonemapper == 0) || (Family->EngineShowFlags.PostProcessing == 0))
173       Записывает в OutMetadata.Encoding значение EEncoding::Gamma
175     Иначе
175       Если (Family->SceneCaptureSource == SCS_FinalColorLDR)
177         Записывает в OutMetadata.Encoding значение EEncoding::sRGB
182 Объявляет — const float PreExposure = InView.State ? InView.State->GetPreExposure() : 1.0f;
184 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
185 Если (!Output.IsValid())
187   Объявляет — const FRDGTextureDesc Desc = Inputs[0].Texture.Texture->Desc;
189   Объявляет — FString& DynamicDebugName = *GraphBuilder.AllocObject<FString>();
190   Записывает в DynamicDebugName значение FString::Printf(TEXT("%sOutput"), ParentName)
192   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, Desc, *DynamicDebugName)
195 Объявляет — FCompositeCoreMergeShader::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompositeCoreMergeShader::FParameters>();
196 Записывает в PassParameters->View значение InView.ViewUniformBuffer
197 Записывает в PassParameters->Input0 значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(Inputs[0].Texture))
198 Записывает в PassParameters->Input1 значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(Inputs[1].Texture))
199 Записывает в PassParameters->Output значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(Output))
200 Записывает в PassParameters->Tex0 значение GetPassTextureParameters(Inputs[0], OutMetadata, PassContext, Family, bIsLensDistortionActive, PreExposure)
201 Записывает в PassParameters->Tex1 значение GetPassTextureParameters(Inputs[1], OutMetadata, PassContext, Family, bIsLensDistortionActive, PreExposure)
202 Если (bIsLensDistortionActive)
204   Записывает в PassParameters->DistortingDisplacementTexture значение LensDistortionLUT.DistortingDisplacementTexture
205   Записывает в PassParameters->UndistortingDisplacementTexture значение LensDistortionLUT.UndistortingDisplacementTexture
207 Иначе
209   Записывает в PassParameters->UndistortingDisplacementTexture значение GSystemTextures.GetBlackDummy(GraphBuilder)
210   Записывает в PassParameters->DistortingDisplacementTexture значение GSystemTextures.GetBlackDummy(GraphBuilder)
212 Записывает в PassParameters->UndistortingDisplacementSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
213 Записывает в PassParameters->DistortingDisplacementSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
214 Записывает в PassParameters->DisplayGamma значение FVector2f(Family->RenderTarget->GetDisplayGamma(), 1.0f / Family->RenderTarget->GetDisplayGamma())
215 Записывает в PassParameters->MergeOp значение static_cast<uint32>(MergeOp)
216 Записывает в PassParameters->OutputEncoding значение static_cast<uint32>(OutMetadata.Encoding)
217 Записывает в PassParameters->bFlags значение static_cast<uint32>(PassContext.bOutputSceneColor)
218 Записывает в PassParameters->bBlendInDisplaySpace значение static_cast<uint32>(bUltimatteBlend)
219 Записывает в PassParameters->bLuminanceOnly значение static_cast<uint32>(bLuminanceOnly)
220 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
222 Объявляет — FCompositeCoreMergeShader::FPermutationDomain PermutationVector;
223 Вызывает PermutationVector.Set<FCompositeCoreMergeShader::FUseDistortion>(bIsLensDistortionActive)
224 Объявляет — TShaderMapRef<FCompositeCoreMergeShader> PixelShader(GlobalShaderMap, PermutationVector);
226 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("CompositeCore.Merge (%dx%d) PS", Output.ViewRect.Width(), Output.ViewRect.Height()), PixelShader, PassParameters, Output.ViewRect )
236 Возвращает FPassTexture{ MoveTemp(Output), MoveTemp(OutMetadata) }
```

<a id="sym-127828"></a>

## UE::CompositeCore::GetMergePassPassName

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassMergeProxy.cpp, строка 239 · function

```
const FName & UE::CompositeCore::GetMergePassPassName()
```

Возвращает результат FMergePassProxy::GetTypeNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 239–242

```
241 Возвращает FMergePassProxy::GetTypeNameStatic()
```

<a id="sym-127829"></a>

## UE::CompositeCore::FBuiltInRenderPassOptions::FBuiltInRenderPassOptions

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 26 · function

```
UE::CompositeCore::FBuiltInRenderPassOptions::FBuiltInRenderPassOptions()
```

AST · строки 26–29

```
28 Записывает в DilationSize значение CVarCompositeCoreDebugDilationSize.GetValueOnGameThread()
```

<a id="sym-127830"></a>

## UE::CompositeCore::FRenderWork::GetDefault

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 31 · function

```
const FRenderWork & UE::CompositeCore::FRenderWork::GetDefault()
```

Границы Ctags · строки 31–51

```
33 Объявляет — static FRenderWork DefaultRenderWork = []() -> FRenderWork { FRenderWork RenderWork; TArray<const FCompositeCorePassProxy*>& SSRInputWork = RenderWork.FramePasses.Add(ISceneViewExtension::EPostProcessingPass::SSRInput); TArray<const FCompositeCorePassProxy*>& AfterTonemapWork = RenderWork.FramePasses.Add(ISceneViewExtension::EPostProcessingPass::Tonemap); const FPassInputDeclArray PassDeclaredInputs = { MakeInternalInput(), MakeExternalInput(ResourceId::BuiltInCRP), }; SSRInputWork.Add(RenderWork.FrameAllocator->Create<FMergePassProxy>(PassDeclaredInputs)); AfterTonemapWork.Add(RenderWork.FrameAllocator->Create<FMergePassProxy>(PassDeclaredInputs)); return RenderWork; }();
50 Возвращает DefaultRenderWork
```

<a id="sym-127831"></a>

## UE::CompositeCore::FRenderWork::GetDefault::__anonc69d39b50102

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 34 · function

```
FRenderWork UE::CompositeCore::FRenderWork::GetDefault::__anonc69d39b50102()
```

Лямбда AST · строки 34–48

```
33 Захват лямбды — []
35 Объявляет — FRenderWork RenderWork;
36 Объявляет — TArray<const FCompositeCorePassProxy*>& SSRInputWork = RenderWork.FramePasses.Add(ISceneViewExtension::EPostProcessingPass::SSRInput);
37 Объявляет — TArray<const FCompositeCorePassProxy*>& AfterTonemapWork = RenderWork.FramePasses.Add(ISceneViewExtension::EPostProcessingPass::Tonemap);
39 Объявляет — const FPassInputDeclArray PassDeclaredInputs = { MakeInternalInput(), MakeExternalInput(ResourceId::BuiltInCRP), };
44 Вызывает SSRInputWork.Add(RenderWork.FrameAllocator->Create<FMergePassProxy>(PassDeclaredInputs))
45 Вызывает AfterTonemapWork.Add(RenderWork.FrameAllocator->Create<FMergePassProxy>(PassDeclaredInputs))
47 Возвращает RenderWork
```

<a id="sym-127832"></a>

## UE::CompositeCore::FRenderWork::FRenderWork

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 53 · function

```
UE::CompositeCore::FRenderWork::FRenderWork()
```

AST · строки 53–59

```
54 Инициализирует — : ExternalInputs{} , PreprocessingPasses{} , FramePasses{} , FrameAllocator{new FSceneRenderingBulkObjectAllocator} , MainRenderMode{}
59 Пустое тело функции.
```

<a id="sym-127833"></a>

## UE::CompositeCore::FRenderWork::IsEmpty

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 61 · function

```
bool UE::CompositeCore::FRenderWork::IsEmpty() const
```

AST · строки 61–79

```
63 Объявляет — bool bIsEmpty = true;
65 Перебор — for (const TPair<ResourceId, TArray<const FCompositeCorePassProxy*>>& Pair : PreprocessingPasses)
67   Обновляет bIsEmpty операцией &= с Pair.Value.IsEmpty()
70 Перебор — for (const TPair<ISceneViewExtension::EPostProcessingPass, TArray<const FCompositeCorePassProxy*>>& Pair : FramePasses)
72   Обновляет bIsEmpty операцией &= с Pair.Value.IsEmpty()
75 Обновляет bIsEmpty операцией &= с !MainRenderMode.IsSet()
76 Обновляет bIsEmpty операцией &= с SceneCapturesUpdateQueue.IsEmpty()
78 Возвращает bIsEmpty
```

<a id="sym-127834"></a>

## UE::CompositeCore::GetDefaultInputDeclArray

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 81 · function

```
FPassInputDeclArray UE::CompositeCore::GetDefaultInputDeclArray()
```

AST · строки 81–84

```
83 Возвращает FPassInputDeclArray{ MakeInternalInput() }
```

<a id="sym-127835"></a>

## UE::CompositeCore::MakeInternalInput

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 86 · function

```
FPassInputDecl UE::CompositeCore::MakeInternalInput(int32 Index,bool bOriginalCopyBeforePasses)
```

AST · строки 86–91

```
88 Объявляет — FPassInputDecl Decl;
89 Вызывает Decl.Set<FPassInternalResourceDesc>({ Index, bOriginalCopyBeforePasses })
90 Возвращает Decl
```

<a id="sym-127836"></a>

## UE::CompositeCore::MakeExternalInput

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 93 · function

```
FPassInputDecl UE::CompositeCore::MakeExternalInput(ResourceId Id)
```

AST · строки 93–98

```
95 Объявляет — FPassInputDecl Decl;
96 Вызывает Decl.Set<FPassExternalResourceDesc>({ Id })
97 Возвращает Decl
```

<a id="sym-127837"></a>

## UE::CompositeCore::MakePassInput

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 100 · function

```
FPassInputDecl UE::CompositeCore::MakePassInput(const FCompositeCorePassProxy * Pass)
```

AST · строки 100–105

```
102 Объявляет — FPassInputDecl Decl;
103 Вызывает Decl.Set<const FCompositeCorePassProxy*>(Pass)
104 Возвращает Decl
```

<a id="sym-127838"></a>

## UE::CompositeCore::FResourceMetadata::GetSamplerState

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 109 · function

```
FRHISamplerState * UE::CompositeCore::FResourceMetadata::GetSamplerState() const
```

Границы Ctags · строки 109–114

```
111 Возвращает (Filter == SF_Point) ? TStaticSamplerState<SF_Point>::GetRHI() : TStaticSamplerState<SF_Bilinear>::GetRHI()
```

<a id="sym-127839"></a>

## FCompositeCorePassProxy::FCompositeCorePassProxy

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 116 · function

```
FCompositeCorePassProxy::FCompositeCorePassProxy(UE::CompositeCore::FPassInputDeclArray InPassDeclaredInputs)
```

AST · строки 116–119

```
117 Инициализирует — : PassDeclaredInputs(MoveTemp(InPassDeclaredInputs)) , PassDeclaredPrimaryOutputOverride()
119 Пустое тело функции.
```

<a id="sym-127840"></a>

## FCompositeCorePassProxy::GetTypeDescriptor

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 121 · function

```
UE::CompositeCore::FPassTypeDescriptor FCompositeCorePassProxy::GetTypeDescriptor() const
```

AST · строки 121–139

```
123 Объявляет — using namespace UE::CompositeCore;
127 Объявляет — FPassTypeDescriptor Descriptor;
128 Записывает в Descriptor.TypeName значение GetTypeName()
129 Записывает в Descriptor.bSupportsVariadicInputs значение true
131 Объявляет — const int32 NumInputs = PassDeclaredInputs.Num();
132 Вызывает Descriptor.InputSlotNames.Reserve(NumInputs)
133 Цикл — for (int32 SlotIndex = 0; SlotIndex < NumInputs; ++SlotIndex)
135   Вызывает Descriptor.InputSlotNames.Add(*FString::Printf(TEXT("Input%d"), SlotIndex))
138 Возвращает Descriptor
```

<a id="sym-127841"></a>

## FCompositeCorePassProxy::SetDeclaredInput

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 141 · function

```
void FCompositeCorePassProxy::SetDeclaredInput(int32 InputIndex,UE::CompositeCore::FPassInputDecl InInput)
```

AST · строки 141–148

```
143 Вызывает checkf(PassDeclaredInputs.IsValidIndex(InputIndex), TEXT("SetDeclaredInput index %d is out of range [0, %d). Arity is fixed at construction time."), InputIndex, PassDeclaredInputs.Num())
147 Записывает в PassDeclaredInputs[InputIndex] значение MoveTemp(InInput)
```

<a id="sym-127842"></a>

## FCompositeCorePassProxy::CreateOutputRenderTarget

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 150 · function

```
FScreenPassRenderTarget FCompositeCorePassProxy::CreateOutputRenderTarget(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FIntRect & OutputViewRect,FRDGTextureDesc OutputDesc,const TCHAR * InName)
```

AST · строки 150–161

```
153 Записывает в OutputDesc.Format значение GetSceneColorFormatChecked()
154 Записывает в OutputDesc.NumMips значение 1
155 Записывает в OutputDesc.Depth значение 1
156 Записывает в OutputDesc.Flags значение TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_UAV
157 Записывает в OutputDesc.Extent значение OutputViewRect.Size()
159 Объявляет — const FIntRect ZeroBasedViewRect(FIntPoint::ZeroValue, OutputViewRect.Size());
160 Возвращает FScreenPassRenderTarget(GraphBuilder.CreateTexture(OutputDesc, InName), ZeroBasedViewRect, InView.GetOverwriteLoadAction())
```

<a id="sym-127843"></a>

## FCompositeCorePassProxy::GetSceneColorFormatChecked

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 163 · function

```
EPixelFormat FCompositeCorePassProxy::GetSceneColorFormatChecked(EPixelFormat Fallback)
```

AST · строки 163–179

```
165 Объявляет — const EPixelFormat SceneColorFormat = FSceneTexturesConfig::Get().ColorFormat;
166 Если (SceneColorFormat != PF_Unknown)
168   Возвращает SceneColorFormat
171 Вызывает UE_CALL_ONCE([Fallback]() { UE_LOGF(LogCompositeCore, Warning, "FSceneTexturesConfig color format is PF_Unknown; falling back to %ls. " "Compositing should not be active on this view.", GetPixelFormatString(Fallback)); })
178 Возвращает Fallback
```

<a id="sym-127844"></a>

## FCompositeCorePassProxy::GetSceneColorFormatChecked::__anonc69d39b50202

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 172 · function

```
FCompositeCorePassProxy::GetSceneColorFormatChecked::__anonc69d39b50202()
```

Лямбда AST · строки 172–177

```
171 Захват лямбды — [Fallback]
173 Вызывает UE_LOGF(LogCompositeCore, Warning, "FSceneTexturesConfig color format is PF_Unknown; falling back to %ls. " "Compositing should not be active on this view.", GetPixelFormatString(Fallback))
```

<a id="sym-127845"></a>

## FCompositeCorePassProxy::ValidateInputs

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 181 · function

```
bool FCompositeCorePassProxy::ValidateInputs(const UE::CompositeCore::FPassInputArray & Inputs) const
```

AST · строки 181–193

```
183 Объявляет — const UE::CompositeCore::FPassTypeDescriptor Descriptor = GetTypeDescriptor();
186 Если (Descriptor.FixedInputCount.IsSet() && !Descriptor.bSupportsVariadicInputs)
188   Возвращает Inputs.Num() == Descriptor.FixedInputCount.GetValue()
192 Возвращает Inputs.Num() >= FMath::Max(1, PassDeclaredInputs.Num())
```

<a id="sym-127846"></a>

## UE::CompositeCore::FPassInputArray::FPassInputArray

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 195 · function

```
UE::CompositeCore::FPassInputArray::FPassInputArray(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPostProcessMaterialInputs & InPostInputs,const ISceneViewExtension::EPostProcessingPass & InLocation)
```

Границы Ctags · строки 195–255

```
201 Объявляет — using namespace UE::CompositeCore;
203 Вызывает Inputs.Reserve(kPostProcessMaterialInputCountMax)
206 Объявляет — FPassInput& Input = Inputs.AddDefaulted_GetRef();
207 Записывает в Input.Texture значение FScreenPassTexture::CopyFromSlice(GraphBuilder, InPostInputs.GetInput(EPostProcessMaterialInput::SceneColor))
208 Записывает в Input.Metadata.bInvertedAlpha значение true
209 Записывает в Input.Metadata.bPreExposed значение true
212 Объявляет — const FLensDistortionLUT& LensDistortionLUT = LensDistortion::GetLUTUnsafe(InView);
213 Записывает в Input.Metadata.bDistorted значение LensDistortionLUT.IsEnabled() && (LensDistortion::GetPassLocationUnsafe(InView) == LensDistortion::EPassLocation::TSR) && InLocation >= ISceneViewExtension::EPostProcessingPass::SSRInput
218 Если (InLocation >= ISceneViewExtension::EPostProcessingPass::Tonemap)
220   Если ((InView.Family->EngineShowFlags.Tonemapper == 0) || (InView.Family->EngineShowFlags.PostProcessing == 0))
222     Записывает в Input.Metadata.Encoding значение UE::CompositeCore::EEncoding::Gamma
224   Иначе
224     Если (InView.Family->SceneCaptureSource == SCS_FinalColorLDR)
226       Записывает в Input.Metadata.Encoding значение UE::CompositeCore::EEncoding::sRGB
232 Объявляет — FPassInput& Input = Inputs.AddDefaulted_GetRef();
233 Записывает в Input.Texture значение FScreenPassTexture::CopyFromSlice(GraphBuilder, InPostInputs.GetInput(EPostProcessMaterialInput::SeparateTranslucency))
234 Записывает в Input.Metadata.bInvertedAlpha значение true
238 Объявляет — FPassInput& Input = Inputs.AddDefaulted_GetRef();
239 Записывает в Input.Texture значение FScreenPassTexture::CopyFromSlice(GraphBuilder, InPostInputs.GetInput(EPostProcessMaterialInput::CombinedBloom))
240 Записывает в Input.Metadata.bInvertedAlpha значение true
244 Объявляет — FPassInput& Input = Inputs.AddDefaulted_GetRef();
245 Записывает в Input.Texture значение FScreenPassTexture::CopyFromSlice(GraphBuilder, InPostInputs.GetInput(EPostProcessMaterialInput::PostTonemapHDRColor))
246 Записывает в Input.Metadata.bInvertedAlpha значение true
250 Объявляет — FPassInput& Input = Inputs.AddDefaulted_GetRef();
251 Записывает в Input.Texture значение FScreenPassTexture::CopyFromSlice(GraphBuilder, InPostInputs.GetInput(EPostProcessMaterialInput::Velocity))
254 Записывает в OverrideOutput значение InPostInputs.OverrideOutput
```

<a id="sym-127847"></a>

## UE::CompositeCore::FPassInputArray::ToPostProcessInputs

Plugins/Compositing/CompositeCore/Source/CompositeCore/Private/Passes/CompositeCorePassProxy.cpp, строка 257 · function

```
FPostProcessMaterialInputs UE::CompositeCore::FPassInputArray::ToPostProcessInputs(FRDGBuilder & GraphBuilder,FSceneTextureShaderParameters SceneTextures) const
```

Границы Ctags · строки 257–270

```
259 Объявляет — using namespace UE::CompositeCore;
261 Объявляет — FPostProcessMaterialInputs Result;
262 Цикл — for (int32 Index = 0; Index < Inputs.Num(); ++Index)
264   Объявляет — const FPassInput& ResolvedInput = Inputs[Index];
265   Вызывает Result.SetInput(static_cast<EPostProcessMaterialInput>(Index), FScreenPassTextureSlice::CreateFromScreenPassTexture(GraphBuilder, ResolvedInput.Texture))
267 Записывает в Result.SceneTextures значение MoveTemp(SceneTextures)
269 Возвращает Result
```

<a id="sym-127848"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCompositeCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-127849"></a>

## FCompositeCoreModule::StartupModule

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreModule.h, строка 17 · prototype

```
void FCompositeCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0128.md#sym-127694)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-127850"></a>

## FCompositeCoreModule::ShutdownModule

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreModule.h, строка 18 · prototype

```
void FCompositeCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0128.md#sym-127695)

<a id="sym-127851"></a>

## UE::CompositeCore::IsRegisterPrimitivesOnTickEnabled

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 19 · prototype

```
bool UE::CompositeCore::IsRegisterPrimitivesOnTickEnabled()
```

[Разбор связанной реализации](symbols-0128.md#sym-127763)

<a id="sym-127852"></a>

## UCompositeCorePluginSettings::UCompositeCorePluginSettings

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 32 · prototype

```
UCompositeCorePluginSettings::UCompositeCorePluginSettings()
```

[Разбор связанной реализации](symbols-0128.md#sym-127764)

<a id="sym-127853"></a>

## UCompositeCorePluginSettings::GetCategoryName

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 35 · prototype

```
FName UCompositeCorePluginSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127765)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-127854"></a>

## UCompositeCorePluginSettings::GetSectionText

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 37 · prototype

```
FText UCompositeCorePluginSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127766)

<a id="sym-127855"></a>

## UCompositeCorePluginSettings::GetSectionName

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 38 · prototype

```
FName UCompositeCorePluginSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127767)

<a id="sym-127856"></a>

## UCompositeCorePluginSettings::PostEditChangeProperty

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 39 · prototype

```
void UCompositeCorePluginSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0128.md#sym-127768)

<a id="sym-127857"></a>

## UCompositeCorePluginSettings::PostInitProperties

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 44 · prototype

```
void UCompositeCorePluginSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0128.md#sym-127769)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-127858"></a>

## UCompositeCorePluginSettings::IsAllowedPrimitiveClass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 48 · prototype

```
bool UCompositeCorePluginSettings::IsAllowedPrimitiveClass(const UPrimitiveComponent * InPrimitiveComponent) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127770)

Комментарий исходника

```
Ensure that the primitive component class is allowed by checking against plugin settings.
```

<a id="sym-127859"></a>

## UCompositeCorePluginSettings::IsAllowedComponentClass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 51 · prototype

```
bool UCompositeCorePluginSettings::IsAllowedComponentClass(const USceneComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127771)

Комментарий исходника

```
Ensure that the scene component class is allowed by checking against plugin settings.
```

<a id="sym-127860"></a>

## UCompositeCorePluginSettings::CacheDisabledPrimitiveClasses

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 75 · prototype

```
void UCompositeCorePluginSettings::CacheDisabledPrimitiveClasses() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127772)

Комментарий исходника

```
Cache primitive class pointers to prevent load object calls during allowed class checks.
```

<a id="sym-127861"></a>

## UCompositeCorePluginSettings::CacheAllowedComponentClasses

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSettings.h, строка 78 · prototype

```
void UCompositeCorePluginSettings::CacheAllowedComponentClasses() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127773)

Комментарий исходника

```
Cache component class pointers to prevent load object calls during allowed class checks.
```

<a id="sym-127862"></a>

## UCompositeCoreSubsystem::UCompositeCoreSubsystem

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 33 · prototype

```
UE_API UCompositeCoreSubsystem::UCompositeCoreSubsystem()
```

[Разбор связанной реализации](symbols-0128.md#sym-127775)

<a id="sym-127863"></a>

## UCompositeCoreSubsystem::Initialize

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 36 · prototype

```
UE_API void UCompositeCoreSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0128.md#sym-127776)

Комментарий исходника

```
USubsystem implementation Begin
```

<a id="sym-127864"></a>

## UCompositeCoreSubsystem::Deinitialize

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 37 · prototype

```
UE_API void UCompositeCoreSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0128.md#sym-127777)

<a id="sym-127865"></a>

## UCompositeCoreSubsystem::IsTickableInEditor

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 41 · function

```
bool UCompositeCoreSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-127866"></a>

## UCompositeCoreSubsystem::Tick

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 42 · prototype

```
UE_API void UCompositeCoreSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0128.md#sym-127778)

<a id="sym-127867"></a>

## UCompositeCoreSubsystem::GetStatId

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 45 · function

```
TStatId UCompositeCoreSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UCompositeCoreSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UCompositeCoreSubsystem, STATGROUP_Tickables)
```

<a id="sym-127868"></a>

## UCompositeCoreSubsystem::RegisterPrimitive

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 49 · prototype

```
UE_API void UCompositeCoreSubsystem::RegisterPrimitive(UPrimitiveComponent * InPrimitiveComponent,ECompositeCoreHoldoutManagement HoldoutManagement=ECompositeCoreHoldoutManagement::Automatic)
```

[Разбор связанной реализации](symbols-0128.md#sym-127779)

Комментарий исходника

```
Register a single primitive for compositing.
```

<a id="sym-127869"></a>

## UCompositeCoreSubsystem::RegisterPrimitives

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 52 · prototype

```
UE_API void UCompositeCoreSubsystem::RegisterPrimitives(const TArray<UPrimitiveComponent * > & InPrimitiveComponents,ECompositeCoreHoldoutManagement HoldoutManagement=ECompositeCoreHoldoutManagement::Automatic)
```

[Разбор связанной реализации](symbols-0128.md#sym-127780)

Комментарий исходника

```
Register multiple primitives for compositing.
```

<a id="sym-127870"></a>

## UCompositeCoreSubsystem::UnregisterPrimitive

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 56 · prototype

```
UE_API void UCompositeCoreSubsystem::UnregisterPrimitive(UPrimitiveComponent * InPrimitiveComponent,ECompositeCoreHoldoutManagement HoldoutManagement=ECompositeCoreHoldoutManagement::Automatic)
```

[Разбор связанной реализации](symbols-0128.md#sym-127781)

Комментарий исходника

```
Unregister a single primitive from compositing.
```

<a id="sym-127871"></a>

## UCompositeCoreSubsystem::UnregisterPrimitives

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 59 · prototype

```
UE_API void UCompositeCoreSubsystem::UnregisterPrimitives(const TArray<UPrimitiveComponent * > & InPrimitiveComponents,ECompositeCoreHoldoutManagement HoldoutManagement=ECompositeCoreHoldoutManagement::Automatic)
```

[Разбор связанной реализации](symbols-0128.md#sym-127782)

Комментарий исходника

```
Unregister multiple primitives from compositing.
```

<a id="sym-127872"></a>

## UCompositeCoreSubsystem::SetRenderWork

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 62 · prototype

```
UE_API void UCompositeCoreSubsystem::SetRenderWork(UE::CompositeCore::FRenderWork && InWork)
```

[Разбор связанной реализации](symbols-0128.md#sym-127783)

Комментарий исходника

```
Set scene view extension frame render work.
```

<a id="sym-127873"></a>

## UCompositeCoreSubsystem::ResetRenderWork

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 65 · prototype

```
UE_API void UCompositeCoreSubsystem::ResetRenderWork()
```

[Разбор связанной реализации](symbols-0128.md#sym-127784)

Комментарий исходника

```
Reset scene view extension frame render work.
```

<a id="sym-127874"></a>

## UCompositeCoreSubsystem::SetBuiltInRenderPassOptions

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 68 · prototype

```
UE_API void UCompositeCoreSubsystem::SetBuiltInRenderPassOptions(const UE::CompositeCore::FBuiltInRenderPassOptions & InOptions)
```

[Разбор связанной реализации](symbols-0128.md#sym-127785)

Комментарий исходника

```
Set built-in composite render pass options.
```

<a id="sym-127875"></a>

## UCompositeCoreSubsystem::ResetBuiltInRenderPassOptions

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 71 · prototype

```
UE_API void UCompositeCoreSubsystem::ResetBuiltInRenderPassOptions()
```

[Разбор связанной реализации](symbols-0128.md#sym-127786)

Комментарий исходника

```
Reset built-in composite render pass options.
```

<a id="sym-127876"></a>

## UCompositeCoreSubsystem::IsProjectSettingsValid

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 74 · prototype

```
UE_API bool UCompositeCoreSubsystem::IsProjectSettingsValid()
```

[Разбор связанной реализации](symbols-0128.md#sym-127787)

Комментарий исходника

```
True if the project settings are valid for the CompositeCore plugin to work.
```

<a id="sym-127877"></a>

## UCompositeCoreSubsystem::ValidateProjectSettings

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 79 · prototype

```
UE_API bool UCompositeCoreSubsystem::ValidateProjectSettings()
```

[Разбор связанной реализации](symbols-0128.md#sym-127788)

Комментарий исходника

```
Returns true if the (renderer) project settings are correctly enabled for the composite to be active.
```

<a id="sym-127878"></a>

## UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/CompositeCoreSubsystem.h, строка 83 · prototype

```
UE_API void UCompositeCoreSubsystem::PrimitiveHoldoutSettingsNotification()
```

[Разбор связанной реализации](symbols-0128.md#sym-127790)

Комментарий исходника

```
Toast notification to ask users to enable the missing project settings.
```

<a id="sym-127879"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FHoldoutCompositeComponentDelegate,const UHoldoutCompositeComponent *)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FHoldoutCompositeComponentDelegate,const UHoldoutCompositeComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-127880"></a>

## UHoldoutCompositeComponent::BeginDestroy

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 21 · prototype

```
void UHoldoutCompositeComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0128.md#sym-127798)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-127881"></a>

## UHoldoutCompositeComponent::OnRegister

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 25 · prototype

```
void UHoldoutCompositeComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0128.md#sym-127799)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-127882"></a>

## UHoldoutCompositeComponent::OnUnregister

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 26 · prototype

```
void UHoldoutCompositeComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0128.md#sym-127800)

<a id="sym-127883"></a>

## UHoldoutCompositeComponent::TickComponent

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 27 · prototype

```
void UHoldoutCompositeComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0128.md#sym-127801)

<a id="sym-127884"></a>

## UHoldoutCompositeComponent::OnComponentCreated

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 31 · prototype

```
void UHoldoutCompositeComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0128.md#sym-127804)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-127885"></a>

## UHoldoutCompositeComponent::OnAttachmentChanged

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 32 · prototype

```
void UHoldoutCompositeComponent::OnAttachmentChanged()
```

[Разбор связанной реализации](symbols-0128.md#sym-127805)

<a id="sym-127886"></a>

## UHoldoutCompositeComponent::DetachFromComponent

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 33 · prototype

```
void UHoldoutCompositeComponent::DetachFromComponent(const FDetachmentTransformRules & DetachmentRules)
```

[Разбор связанной реализации](symbols-0128.md#sym-127802)

<a id="sym-127887"></a>

## UHoldoutCompositeComponent::PostEditChangeProperty

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 37 · prototype

```
void UHoldoutCompositeComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0128.md#sym-127803)

<a id="sym-127888"></a>

## UHoldoutCompositeComponent::IsEnabled

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 42 · prototype

```
bool UHoldoutCompositeComponent::IsEnabled() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127809)

Комментарий исходника

```
Get the enabled state of the component.
```

<a id="sym-127889"></a>

## UHoldoutCompositeComponent::SetEnabled

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 46 · prototype

```
void UHoldoutCompositeComponent::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0128.md#sym-127810)

Комментарий исходника

```
Set the enabled state of the component.
```

<a id="sym-127890"></a>

## UHoldoutCompositeComponent::RegisterCompositeImpl

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 54 · prototype

```
void UHoldoutCompositeComponent::RegisterCompositeImpl()
```

[Разбор связанной реализации](symbols-0128.md#sym-127811)

Комментарий исходника

```
Private implementation of the register method.
```

<a id="sym-127891"></a>

## UHoldoutCompositeComponent::UnregisterCompositeImpl

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/HoldoutCompositeComponent.h, строка 57 · prototype

```
void UHoldoutCompositeComponent::UnregisterCompositeImpl()
```

[Разбор связанной реализации](symbols-0128.md#sym-127812)

Комментарий исходника

```
Private implementation of the unregister method.
```

<a id="sym-127892"></a>

## UE::CompositeCore::Private::AddDisplayTransformPass

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassFXAAProxy.h, строка 16 · prototype

```
UE_API FScreenPassTexture UE::CompositeCore::Private::AddDisplayTransformPass(FRDGBuilder & GraphBuilder,const FScreenPassViewInfo ViewInfo,const FScreenPassTexture & Input,const FScreenPassRenderTarget & OverrideOutput,bool bIsForward,float InGamma=2.2f)
```

[Разбор связанной реализации](symbols-0128.md#sym-127821)

<a id="sym-127893"></a>

## UE::CompositeCore::FFXAAPassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassFXAAProxy.h, строка 22 · prototype

```
UE::CompositeCore::FFXAAPassProxy::IMPLEMENT_COMPOSITE_PASS(FFXAAPassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-127894"></a>

## UE::CompositeCore::FFXAAPassProxy::Add

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassFXAAProxy.h, строка 26 · prototype

```
UE_API FPassTexture UE::CompositeCore::FFXAAPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127822)

<a id="sym-127895"></a>

## UE::CompositeCore::FMergePassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassMergeProxy.h, строка 55 · prototype

```
UE::CompositeCore::FMergePassProxy::IMPLEMENT_COMPOSITE_PASS(FMergePassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-127896"></a>

## UE::CompositeCore::FMergePassProxy::FMergePassProxy

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassMergeProxy.h, строка 60 · prototype

```
UE_API UE::CompositeCore::FMergePassProxy::FMergePassProxy(FPassInputDeclArray InPassDeclaredInputs,ECompositeCoreMergeOp InMergeOp,const TCHAR * InParentName,ELensDistortionHandling bInUseLensDistortion=ELensDistortionHandling::Enabled,bool bInUltimatteBlend=false)
```

[Разбор связанной реализации](symbols-0128.md#sym-127826)

Комментарий исходника

```
Constructor
```

<a id="sym-127897"></a>

## UE::CompositeCore::FMergePassProxy::Add

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassMergeProxy.h, строка 62 · prototype

```
UE_API FPassTexture UE::CompositeCore::FMergePassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127827)

<a id="sym-127898"></a>

## UE::CompositeCore::GetMergePassPassName

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassMergeProxy.h, строка 84 · prototype

```
const FName & UE::CompositeCore::GetMergePassPassName()
```

[Разбор связанной реализации](symbols-0128.md#sym-127828)

<a id="sym-127899"></a>

## UE::CompositeCore::MakeExternalResourceId

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 72 · function

```
ResourceId UE::CompositeCore::MakeExternalResourceId(int32 ExternalIndex)
```

AST · строки 72–75

```
74 Возвращает static_cast<ResourceId>(static_cast<uint32>(ResourceId::ExternalRangeStart) + static_cast<uint32>(ExternalIndex))
```

<a id="sym-127900"></a>

## UE::CompositeCore::TryGetExternalIndex

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 82 · function

```
TOptional<int32> UE::CompositeCore::TryGetExternalIndex(ResourceId Id)
```

AST · строки 82–87

```
84 Объявляет — const uint32 Raw = static_cast<uint32>(Id);
85 Объявляет — const uint32 Start = static_cast<uint32>(ResourceId::ExternalRangeStart);
86 Возвращает (Raw >= Start) ? TOptional<int32>(static_cast<int32>(Raw - Start)) : TOptional<int32>()
```

<a id="sym-127901"></a>

## UE::CompositeCore::ToIndex

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 90 · function

```
uint32 UE::CompositeCore::ToIndex(ResourceId Id)
```

AST · строки 90–90

```
90 Возвращает static_cast<uint32>(Id)
```

<a id="sym-127902"></a>

## UE::CompositeCore::FResourceMetadata::GetSamplerState

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 111 · prototype

```
FRHISamplerState * UE::CompositeCore::FResourceMetadata::GetSamplerState() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127838)

Комментарий исходника

```
Returns the RHI sampler state matching the Filter setting.
```

<a id="sym-127903"></a>

## UE::CompositeCore::FResourceMetadata::operator ==

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 117 · function

```
bool UE::CompositeCore::FResourceMetadata::operator ==(const FResourceMetadata & Other) const
```

AST · строки 117–126

```
119 Возвращает bInvertedAlpha == Other.bInvertedAlpha && bDistorted == Other.bDistorted && bPreExposed == Other.bPreExposed && Encoding == Other.Encoding && Filter == Other.Filter
```

<a id="sym-127904"></a>

## UE::CompositeCore::GetDefaultInputDeclArray

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 153 · prototype

```
UE_API FPassInputDeclArray UE::CompositeCore::GetDefaultInputDeclArray()
```

[Разбор связанной реализации](symbols-0128.md#sym-127834)

Комментарий исходника

```
Returns a default input array declaring one internal texture resource.
```

<a id="sym-127905"></a>

## UE::CompositeCore::MakeInternalInput

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 163 · prototype

```
UE_API FPassInputDecl UE::CompositeCore::MakeInternalInput(int32 Index=0,bool bOriginalCopyBeforePasses=false)
```

[Разбор связанной реализации](symbols-0128.md#sym-127835)

Комментарий исходника

```
Build an input declaration referencing an internal post-processing texture by index.
```

<a id="sym-127906"></a>

## UE::CompositeCore::MakeExternalInput

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 166 · prototype

```
UE_API FPassInputDecl UE::CompositeCore::MakeExternalInput(ResourceId Id)
```

[Разбор связанной реализации](symbols-0128.md#sym-127836)

Комментарий исходника

```
Build an input declaration referencing an external texture by ResourceId.
```

<a id="sym-127907"></a>

## UE::CompositeCore::MakePassInput

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 169 · prototype

```
UE_API FPassInputDecl UE::CompositeCore::MakePassInput(const FCompositeCorePassProxy * Pass)
```

[Разбор связанной реализации](symbols-0128.md#sym-127837)

Комментарий исходника

```
Build an input declaration referencing the output of another pass proxy.
```

<a id="sym-127908"></a>

## UE::CompositeCore::FPassInputArray::FPassInputArray

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 203 · prototype

```
UE::CompositeCore::FPassInputArray::FPassInputArray()
```

Явное объявление · строки 203–203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-127909"></a>

## UE::CompositeCore::FPassInputArray::FPassInputArray

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 204 · prototype

```
UE::CompositeCore::FPassInputArray::FPassInputArray(FPassInputArray &&)
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-127910"></a>

## UE::CompositeCore::FPassInputArray::FPassInputArray

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 205 · prototype

```
UE::CompositeCore::FPassInputArray::FPassInputArray(const FPassInputArray &)
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-127911"></a>

## UE::CompositeCore::FPassInputArray::operator =

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 206 · prototype

```
FPassInputArray & UE::CompositeCore::FPassInputArray::operator =(FPassInputArray &&)
```

Явное объявление · строки 206–206

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-127912"></a>

## UE::CompositeCore::FPassInputArray::operator =

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 207 · prototype

```
FPassInputArray & UE::CompositeCore::FPassInputArray::operator =(const FPassInputArray &)
```

Явное объявление · строки 207–207

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-127913"></a>

## UE::CompositeCore::FPassInputArray::FPassInputArray

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 210 · prototype

```
UE_API UE::CompositeCore::FPassInputArray::FPassInputArray(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPostProcessMaterialInputs & InPostInputs,const ISceneViewExtension::EPostProcessingPass & InLocation)
```

[Разбор связанной реализации](symbols-0128.md#sym-127846)

Комментарий исходника

```
Constructor
```

<a id="sym-127914"></a>

## UE::CompositeCore::FPassInputArray::operator [] 

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 218 · function

```
const FPassInput & UE::CompositeCore::FPassInputArray::operator [] (int32 Index) const
```

Возвращает результат индексирования Inputs значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Inputs.

Границы Ctags · строки 218–221

```
220 Возвращает Inputs[Index]
```

<a id="sym-127915"></a>

## UE::CompositeCore::FPassInputArray::operator [] 

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 224 · function

```
FPassInput & UE::CompositeCore::FPassInputArray::operator [] (int32 Index)
```

Возвращает результат индексирования Inputs значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Inputs.

Границы Ctags · строки 224–227

```
226 Возвращает Inputs[Index]
```

<a id="sym-127916"></a>

## UE::CompositeCore::FPassInputArray::IsValidIndex

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 230 · function

```
bool UE::CompositeCore::FPassInputArray::IsValidIndex(int32 Index) const
```

Возвращает результат Inputs.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает Inputs.IsValidIndex(Index)
```

<a id="sym-127917"></a>

## UE::CompositeCore::FPassInputArray::Num

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 236 · function

```
int32 UE::CompositeCore::FPassInputArray::Num() const
```

Возвращает результат Inputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает Inputs.Num()
```

<a id="sym-127918"></a>

## UE::CompositeCore::FPassInputArray::GetInputs

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 239 · function

```
TArray<UE::CompositeCore::FPassInput> & UE::CompositeCore::FPassInputArray::GetInputs()
```

Границы Ctags · строки 239–239

```
239 Возвращает Inputs
```

<a id="sym-127919"></a>

## UE::CompositeCore::FPassInputArray::GetInputs

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 242 · function

```
TConstArrayView<UE::CompositeCore::FPassInput> UE::CompositeCore::FPassInputArray::GetInputs() const
```

AST · строки 242–242

```
242 Возвращает Inputs
```

<a id="sym-127920"></a>

## UE::CompositeCore::FPassInputArray::ToPostProcessInputs

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 245 · prototype

```
UE_API FPostProcessMaterialInputs UE::CompositeCore::FPassInputArray::ToPostProcessInputs(FRDGBuilder & GraphBuilder,FSceneTextureShaderParameters SceneTextures) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127847)

Комментарий исходника

```
Conversion function to engine post-process (material) inputs.
```

<a id="sym-127921"></a>

## UE::CompositeCore::FBuiltInRenderPassOptions::FBuiltInRenderPassOptions

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 279 · prototype

```
UE_API UE::CompositeCore::FBuiltInRenderPassOptions::FBuiltInRenderPassOptions()
```

[Разбор связанной реализации](symbols-0128.md#sym-127829)

Комментарий исходника

```
Constructor. DilationSize is initialized from the CompositeCore.Debug.DilationSize CVar.
```

<a id="sym-127922"></a>

## UE::CompositeCore::FRenderWork::GetDefault

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 324 · prototype

```
UE_API const FRenderWork & UE::CompositeCore::FRenderWork::GetDefault()
```

[Разбор связанной реализации](symbols-0128.md#sym-127830)

Комментарий исходника

```
Default frame work.
```

<a id="sym-127923"></a>

## UE::CompositeCore::FRenderWork::FRenderWork

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 327 · prototype

```
UE_API UE::CompositeCore::FRenderWork::FRenderWork()
```

[Разбор связанной реализации](symbols-0128.md#sym-127832)

Комментарий исходника

```
Constructor.
```

<a id="sym-127924"></a>

## UE::CompositeCore::FRenderWork::IsEmpty

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 330 · prototype

```
bool UE::CompositeCore::FRenderWork::IsEmpty() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127833)

Комментарий исходника

```
Returns true if there are no active work passes.
```

<a id="sym-127925"></a>

## FCompositeCorePassProxy::FCompositeCorePassProxy

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 398 · prototype

```
FCompositeCorePassProxy::FCompositeCorePassProxy()
```

Явное объявление · строки 398–398

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-127926"></a>

## FCompositeCorePassProxy::FCompositeCorePassProxy

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 401 · prototype

```
UE_API FCompositeCorePassProxy::FCompositeCorePassProxy(UE::CompositeCore::FPassInputDeclArray InPassDeclaredInputs)
```

[Разбор связанной реализации](symbols-0128.md#sym-127839)

Комментарий исходника

```
Constructor taking the pass's declared inputs.
```

<a id="sym-127927"></a>

## FCompositeCorePassProxy::~FCompositeCorePassProxy

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 404 · prototype

```
FCompositeCorePassProxy::~FCompositeCorePassProxy()
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-127928"></a>

## FCompositeCorePassProxy::GetTypeName

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 407 · prototype

```
const FName & FCompositeCorePassProxy::GetTypeName() const
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127929"></a>

## FCompositeCorePassProxy::GetTypeDescriptor

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 416 · prototype

```
UE_API UE::CompositeCore::FPassTypeDescriptor FCompositeCorePassProxy::GetTypeDescriptor() const
```

[Разбор связанной реализации](symbols-0128.md#sym-127840)

Комментарий исходника

```
Returns static metadata about this pass type.

The default implementation synthesizes a descriptor from GetTypeName() and the currently
declared inputs (with fallback slot names "Input0", "Input1", ...). Subclasses should
override this to provide meaningful slot names and arity hints that tooling can rely on.
```

<a id="sym-127930"></a>

## FCompositeCorePassProxy::Add

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 419 · prototype

```
UE::CompositeCore::FPassTexture FCompositeCorePassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const UE::CompositeCore::FPassInputArray & Inputs,const UE::CompositeCore::FPassContext & PassContext) const
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-127931"></a>

## FCompositeCorePassProxy::GetNumDeclaredInputs

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 427 · function

```
int32 FCompositeCorePassProxy::GetNumDeclaredInputs() const
```

Возвращает результат PassDeclaredInputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает PassDeclaredInputs.Num()
```

<a id="sym-127932"></a>

## FCompositeCorePassProxy::GetDeclaredInput

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 433 · function

```
const UE::CompositeCore::FPassInputDecl & FCompositeCorePassProxy::GetDeclaredInput(int32 InputIndex) const
```

Возвращает результат индексирования PassDeclaredInputs значением InputIndex. Проверка допустимости индекса внутри оператора [] зависит от типа PassDeclaredInputs.

Границы Ctags · строки 433–436

```
435 Возвращает PassDeclaredInputs[InputIndex]
```

<a id="sym-127933"></a>

## FCompositeCorePassProxy::SetDeclaredInput

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 445 · prototype

```
UE_API void FCompositeCorePassProxy::SetDeclaredInput(int32 InputIndex,UE::CompositeCore::FPassInputDecl InInput)
```

[Разбор связанной реализации](symbols-0128.md#sym-127841)

Комментарий исходника

```
Replaces the declared input at the specified index.

The index must be in range [0, GetNumDeclaredInputs()). This intentionally does not resize
the declared-input array — arity is fixed at construction time. Used by layer-traversal
code to back-patch a declared input after its source pass has been constructed.
```

<a id="sym-127934"></a>

## FCompositeCorePassProxy::GetDeclaredPrimaryOutputOverride

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 448 · function

```
const TOptional<UE::CompositeCore::ResourceId> & FCompositeCorePassProxy::GetDeclaredPrimaryOutputOverride() const
```

Границы Ctags · строки 448–451

```
450 Возвращает PassDeclaredPrimaryOutputOverride
```

<a id="sym-127935"></a>

## FCompositeCorePassProxy::DeclarePrimaryOutputOverride

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 459 · function

```
void FCompositeCorePassProxy::DeclarePrimaryOutputOverride(UE::CompositeCore::ResourceId InExternalId)
```

Выполняет присваивание PassDeclaredPrimaryOutputOverride из InExternalId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 459–462

```
461 Записывает в PassDeclaredPrimaryOutputOverride значение InExternalId
```

<a id="sym-127936"></a>

## FCompositeCorePassProxy::ResetPrimaryOutputOverride

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 465 · function

```
void FCompositeCorePassProxy::ResetPrimaryOutputOverride()
```

Передаёт управление PassDeclaredPrimaryOutputOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 465–468

```
467 Вызывает PassDeclaredPrimaryOutputOverride.Reset()
```

<a id="sym-127937"></a>

## FCompositeCorePassProxy::CreateOutputRenderTarget

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 471 · prototype

```
UE_API FScreenPassRenderTarget FCompositeCorePassProxy::CreateOutputRenderTarget(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FIntRect & OutputViewRect,FRDGTextureDesc OutputDesc,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0128.md#sym-127842)

Комментарий исходника

```
Convenience function to create an output render target with the specified resolution.
```

<a id="sym-127938"></a>

## FCompositeCorePassProxy::GetSceneColorFormatChecked

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 478 · prototype

```
UE_API EPixelFormat FCompositeCorePassProxy::GetSceneColorFormatChecked(EPixelFormat Fallback=PF_FloatRGBA)
```

[Разбор связанной реализации](symbols-0128.md#sym-127843)

Комментарий исходника

```
Returns FSceneTexturesConfig::Get().ColorFormat, or Fallback if the config has not been
initialized for the current view.
```

<a id="sym-127939"></a>

## FCompositeCorePassProxy::ValidateInputs

Plugins/Compositing/CompositeCore/Source/CompositeCore/Public/Passes/CompositeCorePassProxy.h, строка 488 · prototype

```
UE_API bool FCompositeCorePassProxy::ValidateInputs(const UE::CompositeCore::FPassInputArray & Inputs) const
```

[Разбор связанной реализации](symbols-0128.md#sym-127845)

Комментарий исходника

```
Ensures that the received inputs are compatible with the declared inputs and the type descriptor.

Returns false if the input count violates the descriptor's FixedInputCount (when set and
bSupportsVariadicInputs is false). Otherwise requires Inputs.Num() >= max(1, declared count).
```

<a id="sym-127940"></a>

## ACompositingCaptureBase::ACompositingCaptureBase

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingCaptureBase.h, строка 52 · prototype

```
ACompositingCaptureBase::ACompositingCaptureBase()
```

[Разбор связанной реализации](symbols-0129.md#sym-128188)

Комментарий исходника

```
Default constructor
```

<a id="sym-127941"></a>

## ACompositingCaptureBase::UpdateDistortion

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingCaptureBase.h, строка 56 · prototype

```
void ACompositingCaptureBase::UpdateDistortion()
```

[Разбор связанной реализации](symbols-0129.md#sym-128190)

Комментарий исходника

```
Update the state of the Lens Distortion Data Handler, and updates or removes the Distortion MID from the SceneCaptureComponent's post process materials, depending on whether distortion should be applied
```

<a id="sym-127942"></a>

## ACompositingCaptureBase::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingCaptureBase.h, строка 59 · prototype

```
void ACompositingCaptureBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0129.md#sym-128189)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-127943"></a>

## ACompositingCaptureBase::PostEditChangeProperty

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingCaptureBase.h, строка 61 · prototype

```
void ACompositingCaptureBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0129.md#sym-128191)

<a id="sym-127944"></a>

## ACompositingCaptureBase::SetApplyDistortion

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingCaptureBase.h, строка 67 · prototype

```
void ACompositingCaptureBase::SetApplyDistortion(bool bInApplyDistortion)
```

[Разбор связанной реализации](symbols-0129.md#sym-128192)

Комментарий исходника

```
Sets whether distortion should be applied or not
```

<a id="sym-127945"></a>

## ACompositingCaptureBase::SetLens

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingCaptureBase.h, строка 70 · prototype

```
void ACompositingCaptureBase::SetLens(ULensComponent * InLens)
```

[Разбор связанной реализации](symbols-0129.md#sym-128193)

Комментарий исходника

```
Set the Lens Component this CG layer will use to drive distortion on the scene capture
```

<a id="sym-127946"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 29 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FDynamicOnTransformPassRendered,class ACompositingElement *,CompElement,UTexture *,Texture,FName,PassName)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FDynamicOnTransformPassRendered,class ACompositingElement *,CompElement,UTexture *,Texture,FName,PassName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-127947"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 30 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FDynamicOnFinalPassRendered,class ACompositingElement *,CompElement,UTexture *,Texture)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FDynamicOnFinalPassRendered,class ACompositingElement *,CompElement,UTexture *,Texture). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-127948"></a>

## ENUM_CLASS_FLAGS

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 61 · prototype

```
ENUM_CLASS_FLAGS(ETargetUsageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-127949"></a>

## ACompositingElement::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 135 · prototype

```
ACompositingElement::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnTransformPassRendered,ACompositingElement *,UTexture *,FName)
```

Явное объявление · строки 135–135

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransformPassRendered,ACompositingElement *,UTexture *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-127950"></a>

## ACompositingElement::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 139 · prototype

```
ACompositingElement::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnFinalPassRendered,ACompositingElement *,UTexture *)
```

Явное объявление · строки 139–139

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFinalPassRendered,ACompositingElement *,UTexture *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-127951"></a>

## ACompositingElement::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 166 · prototype

```
ACompositingElement::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCompElementConstructed,ACompositingElement *)
```

Явное объявление · строки 166–166

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCompElementConstructed,ACompositingElement *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-127952"></a>

## ACompositingElement::SetElementName

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 178 · prototype

```
void ACompositingElement::SetElementName(const FName NewName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128208)

Комментарий исходника

```
Rename composure actor's name
@param NewName             New name for current composure element.
```

<a id="sym-127953"></a>

## ACompositingElement::AttachAsChildLayer

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 180 · prototype

```
bool ACompositingElement::AttachAsChildLayer(ACompositingElement * Child)
```

[Разбор связанной реализации](symbols-0129.md#sym-128209)

<a id="sym-127954"></a>

## ACompositingElement::DetatchAsChildLayer

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 182 · prototype

```
bool ACompositingElement::DetatchAsChildLayer(ACompositingElement * Child)
```

[Разбор связанной реализации](symbols-0129.md#sym-128210)

<a id="sym-127955"></a>

## ACompositingElement::IsSubElement

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 189 · prototype

```
bool ACompositingElement::IsSubElement() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128211)

Комментарий исходника

```
Determines whether current composure element is a child of another composure element or not.
@return bool                Whether current composure actor is a child actor or not.
```

<a id="sym-127956"></a>

## ACompositingElement::GetElementParent

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 196 · prototype

```
ACompositingElement * ACompositingElement::GetElementParent() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128212)

Комментарий исходника

```
Get the parent composure element of current element.
@return bool                Whether the function successfully finds the parent or not.
```

<a id="sym-127957"></a>

## ACompositingElement::GetChildElements

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 203 · prototype

```
const TArray<ACompositingElement * > ACompositingElement::GetChildElements() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128213)

Комментарий исходника

```
Get the first level of current element's child composure elements. 
@return TArray<ACompositingElement*>   The array containing all the first level children without any grandchildren.
```

<a id="sym-127958"></a>

## ACompositingElement::AddNewPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 206 · function

```
T * ACompositingElement::AddNewPass(FName PassName,ECompPassConstructionType ConstructedBy=ECompPassConstructionType::CodeConstructed)
```

AST · строки 206–209

```
208 Возвращает Cast<T>(AddNewPass(PassName, T::StaticClass(), ConstructedBy))
```

<a id="sym-127959"></a>

## ACompositingElement::AddNewPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 211 · prototype

```
UCompositingElementPass * ACompositingElement::AddNewPass(FName PassName,TSubclassOf<UCompositingElementPass> PassType,ECompPassConstructionType ConstructedBy=ECompPassConstructionType::CodeConstructed)
```

[Разбор связанной реализации](symbols-0129.md#sym-128216)

<a id="sym-127960"></a>

## ACompositingElement::RemovePass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 218 · prototype

```
bool ACompositingElement::RemovePass(UCompositingElementPass * ElementPass)
```

[Разбор связанной реализации](symbols-0129.md#sym-128221)

Комментарий исходника

```
Remove a pass from inner pass. This function will not deal with public list shown in the editor. Use DeletePass instead.
@param  ElementPass          The pass that is going to be removed. 
@return bool                 True if deletion operation is successful.
```

<a id="sym-127961"></a>

## ACompositingElement::RemovePassesOfType

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 220 · prototype

```
int32 ACompositingElement::RemovePassesOfType(TSubclassOf<UCompositingElementPass> PassType)
```

[Разбор связанной реализации](symbols-0129.md#sym-128222)

<a id="sym-127962"></a>

## ACompositingElement::GetOpacity

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 227 · function

```
float ACompositingElement::GetOpacity() const
```

AST · строки 227–227

```
227 Возвращает OutputOpacity
```

<a id="sym-127963"></a>

## ACompositingElement::SetOpacity

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 234 · prototype

```
void ACompositingElement::SetOpacity(const float NewOpacity)
```

[Разбор связанной реализации](symbols-0129.md#sym-128223)

Комментарий исходника

```
Set the rendering opacity of current composure actor.
@param NewOpacity            The new opacity value set to the composure element.
```

<a id="sym-127964"></a>

## ACompositingElement::SetAutoRunChildrenAndSelf

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 241 · prototype

```
void ACompositingElement::SetAutoRunChildrenAndSelf(bool bAutoRunChildAndSelf=true)
```

[Разбор связанной реализации](symbols-0129.md#sym-128270)

Комментарий исходника

```
When set to false, all children composure actor and current actor's auto-rendering behavior will be disabled. This option is
available in the detail panel of the composure element actor as well.
@param bAutoRunChildAndSelf    Enable/Disable all the children and itself's rendering. By default, all rendering is enabled.
```

<a id="sym-127965"></a>

## ACompositingElement::SetEditorColorPickingTarget

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 254 · prototype

```
void ACompositingElement::SetEditorColorPickingTarget(UTextureRenderTarget2D * PickingTarget)
```

[Разбор связанной реализации](symbols-0129.md#sym-128602)

Комментарий исходника

```
EDITOR ONLY - Specifies which intermediate target to pick colors from (if left unset, we default to the display image)
```

<a id="sym-127966"></a>

## ACompositingElement::SetEditorColorPickerDisplayImage

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 258 · prototype

```
void ACompositingElement::SetEditorColorPickerDisplayImage(UTexture * PickerDisplayImage)
```

[Разбор связанной реализации](symbols-0129.md#sym-128603)

Комментарий исходника

```
EDITOR ONLY - Specifies an intermediate image to display when picking (if left unset, we default to the final output image)
```

<a id="sym-127967"></a>

## ACompositingElement::OnBeginPreview

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 261 · prototype

```
void ACompositingElement::OnBeginPreview()
```

[Разбор связанной реализации](symbols-0129.md#sym-128604)

<a id="sym-127968"></a>

## ACompositingElement::GetEditorPreviewImage

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 262 · prototype

```
UTexture * ACompositingElement::GetEditorPreviewImage()
```

[Разбор связанной реализации](symbols-0129.md#sym-128605)

<a id="sym-127969"></a>

## ACompositingElement::OnEndPreview

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 263 · prototype

```
void ACompositingElement::OnEndPreview()
```

[Разбор связанной реализации](symbols-0129.md#sym-128606)

<a id="sym-127970"></a>

## ACompositingElement::UseImplicitGammaForPreview

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 264 · prototype

```
bool ACompositingElement::UseImplicitGammaForPreview() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128607)

<a id="sym-127971"></a>

## ACompositingElement::GetColorPickerDisplayImage

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 265 · prototype

```
UTexture * ACompositingElement::GetColorPickerDisplayImage()
```

[Разбор связанной реализации](symbols-0129.md#sym-128608)

<a id="sym-127972"></a>

## ACompositingElement::GetColorPickerTarget

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 266 · prototype

```
UTextureRenderTarget2D * ACompositingElement::GetColorPickerTarget()
```

[Разбор связанной реализации](symbols-0129.md#sym-128609)

<a id="sym-127973"></a>

## ACompositingElement::GetFreezeFrameController

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 267 · prototype

```
FCompFreezeFrameController * ACompositingElement::GetFreezeFrameController()
```

[Разбор связанной реализации](symbols-0129.md#sym-128610)

<a id="sym-127974"></a>

## ACompositingElement::RenderCompElement

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 272 · prototype

```
UTexture * ACompositingElement::RenderCompElement(bool bCameraCutThisFrame)
```

Явное объявление · строки 272–272

```
272 Событие ACompositingElement::RenderCompElement допускает переопределение в Blueprint. Нативная точка реализации — RenderCompElement_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128240)

<a id="sym-127975"></a>

## ACompositingElement::GetCompElementName

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 287 · function

```
FName ACompositingElement::GetCompElementName() const
```

AST · строки 287–287

```
287 Возвращает CompShotIdName
```

<a id="sym-127976"></a>

## ACompositingElement::RequestNamedRenderTarget

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 290 · prototype

```
UTextureRenderTarget2D * ACompositingElement::RequestNamedRenderTarget(const FName ReferenceName,const float RenderPercentage=1.f,ETargetUsageFlags UsageTag=ETargetUsageFlags::USAGE_None)
```

[Разбор связанной реализации](symbols-0129.md#sym-128224)

<a id="sym-127977"></a>

## ACompositingElement::ReleaseOwnedTarget

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 293 · prototype

```
bool ACompositingElement::ReleaseOwnedTarget(UTextureRenderTarget2D * OwnedTarget)
```

[Разбор связанной реализации](symbols-0129.md#sym-128225)

<a id="sym-127978"></a>

## ACompositingElement::RenderCompositingMaterial

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 296 · prototype

```
UTexture * ACompositingElement::RenderCompositingMaterial(FCompositingMaterial & CompMaterial,float RenderScale=1.f,FName ResultLookupName=NAME_None,ETargetUsageFlags UsageTag=ETargetUsageFlags::USAGE_None)
```

[Разбор связанной реализации](symbols-0129.md#sym-128226)

<a id="sym-127979"></a>

## ACompositingElement::RenderCompositingMaterialToTarget

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 299 · prototype

```
UTextureRenderTarget2D * ACompositingElement::RenderCompositingMaterialToTarget(FCompositingMaterial & CompMaterial,UTextureRenderTarget2D * RenderTarget,FName ResultLookupName=NAME_None)
```

[Разбор связанной реализации](symbols-0129.md#sym-128227)

<a id="sym-127980"></a>

## ACompositingElement::FindTargetCamera

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 302 · prototype

```
ACameraActor * ACompositingElement::FindTargetCamera() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128229)

<a id="sym-127981"></a>

## ACompositingElement::SetTargetCamera

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 305 · prototype

```
void ACompositingElement::SetTargetCamera(ACameraActor * NewCameraActor)
```

[Разбор связанной реализации](symbols-0129.md#sym-128230)

<a id="sym-127982"></a>

## ACompositingElement::RegisterPassResult

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 308 · prototype

```
void ACompositingElement::RegisterPassResult(FName ReferenceName,UTexture * PassResult,bool bSetAsLatestRenderResult=true)
```

[Разбор связанной реализации](symbols-0129.md#sym-128228)

<a id="sym-127983"></a>

## ACompositingElement::FindNamedRenderResult

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 310 · prototype

```
UTexture * ACompositingElement::FindNamedRenderResult(FName PassName,bool bSearchSubElements=true)
```

[Разбор связанной реализации](symbols-0129.md#sym-128239)

<a id="sym-127984"></a>

## ACompositingElement::GetLatestRenderResult

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 312 · prototype

```
UTexture * ACompositingElement::GetLatestRenderResult() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128237)

<a id="sym-127985"></a>

## ACompositingElement::GetRenderResolution

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 315 · prototype

```
FIntPoint ACompositingElement::GetRenderResolution() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128238)

<a id="sym-127986"></a>

## ACompositingElement::SetRenderResolution

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 318 · function

```
void ACompositingElement::SetRenderResolution(FIntPoint NewResolution)
```

Выполняет присваивание RenderResolution из NewResolution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 318–318

```
318 Записывает в RenderResolution значение NewResolution
```

<a id="sym-127987"></a>

## ACompositingElement::FindInputPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 324 · prototype

```
UCompositingElementInput * ACompositingElement::FindInputPass(TSubclassOf<UCompositingElementInput> InputType,UTexture * & PassResult,FName OptionalPassName=NAME_None)
```

[Разбор связанной реализации](symbols-0129.md#sym-128231)

<a id="sym-127988"></a>

## ACompositingElement::FindTransformPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 326 · prototype

```
UCompositingElementTransform * ACompositingElement::FindTransformPass(TSubclassOf<UCompositingElementTransform> TransformType,UTexture * & PassResult,FName OptionalPassName=NAME_None)
```

[Разбор связанной реализации](symbols-0129.md#sym-128232)

<a id="sym-127989"></a>

## ACompositingElement::FindOutputPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 328 · prototype

```
UCompositingElementOutput * ACompositingElement::FindOutputPass(TSubclassOf<UCompositingElementOutput> OutputType,FName OptionalPassName=NAME_None)
```

[Разбор связанной реализации](symbols-0129.md#sym-128233)

<a id="sym-127990"></a>

## ACompositingElement::GetInputsList

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 331 · function

```
TArray<UCompositingElementInput * > ACompositingElement::GetInputsList() const
```

AST · строки 331–331

```
331 Возвращает ToRawPtrTArrayUnsafe(GetInternalInputsList())
```

<a id="sym-127991"></a>

## ACompositingElement::GetTransformsList

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 333 · function

```
TArray<UCompositingElementTransform * > ACompositingElement::GetTransformsList() const
```

AST · строки 333–333

```
333 Возвращает ToRawPtrTArrayUnsafe(GetInternalTransformsList())
```

<a id="sym-127992"></a>

## ACompositingElement::GetOutputsList

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 335 · function

```
TArray<UCompositingElementOutput * > ACompositingElement::GetOutputsList() const
```

AST · строки 335–335

```
335 Возвращает ToRawPtrTArrayUnsafe(GetInternalOutputsList())
```

<a id="sym-127993"></a>

## ACompositingElement::DeletePass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 343 · prototype

```
bool ACompositingElement::DeletePass(UCompositingElementPass * PassToDelete)
```

[Разбор связанной реализации](symbols-0129.md#sym-128220)

Комментарий исходника

```
Delete a specific pass. This function deals with the public list where deletion is directly reflected in the editor.
@param  PassToDelete			  The pass that will be deleted.
@return bool                   Whether the delete operation is successful or not
```

<a id="sym-127994"></a>

## ACompositingElement::CreateNewInputPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 352 · prototype

```
UCompositingElementInput * ACompositingElement::CreateNewInputPass(FName PassName,TSubclassOf<UCompositingElementInput> InputType)
```

[Разбор связанной реализации](symbols-0129.md#sym-128217)

Комментарий исходника

```
Create a new input pass into the public list which directly shows in the editor. 
@param  PassName                       The name for the new pass.
@param  InputType                      The class type of the created pass.
@return CompositingElementInput        The newly created input pass object.
```

<a id="sym-127995"></a>

## ACompositingElement::CreateNewTransformPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 361 · prototype

```
UCompositingElementTransform * ACompositingElement::CreateNewTransformPass(FName PassName,TSubclassOf<UCompositingElementTransform> TransformType)
```

[Разбор связанной реализации](symbols-0129.md#sym-128218)

Комментарий исходника

```
Create a new Transform pass into the public list which directly shows in the editor.
@param  PassName                       The name for the new pass.
@param  TransformType                  The class type of the created pass.
@return CompositingElementTransform    The newly created transform pass object.
```

<a id="sym-127996"></a>

## ACompositingElement::CreateNewOutputPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 370 · prototype

```
UCompositingElementOutput * ACompositingElement::CreateNewOutputPass(FName PassName,TSubclassOf<UCompositingElementOutput> OutputType)
```

[Разбор связанной реализации](symbols-0129.md#sym-128219)

Комментарий исходника

```
Create a new Output pass into the public list which directly shows in the editor.
@param  PassName                       The name for the new pass.
@param  OutputType                     The class type of the created pass.
@return CompositingElementOutput       The newly created output pass object.
```

<a id="sym-127997"></a>

## ACompositingElement::AddNewInputPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 374 · prototype

```
UCompositingElementInput * ACompositingElement::AddNewInputPass(FName PassName,TSubclassOf<UCompositingElementInput> InputType)
```

[Разбор связанной реализации](symbols-0129.md#sym-128234)

<a id="sym-127998"></a>

## ACompositingElement::AddNewTransformPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 376 · prototype

```
UCompositingElementTransform * ACompositingElement::AddNewTransformPass(FName PassName,TSubclassOf<UCompositingElementTransform> TransformType)
```

[Разбор связанной реализации](symbols-0129.md#sym-128235)

<a id="sym-127999"></a>

## ACompositingElement::AddNewOutputPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 378 · prototype

```
UCompositingElementOutput * ACompositingElement::AddNewOutputPass(FName PassName,TSubclassOf<UCompositingElementOutput> OutputType)
```

[Разбор связанной реализации](symbols-0129.md#sym-128236)

<a id="sym-128000"></a>

## ACompositingElement::BeginPlay

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 382 · prototype

```
void ACompositingElement::BeginPlay()
```

[Разбор связанной реализации](symbols-0129.md#sym-128246)

Комментарий исходника

```
~ Begin UObject interface
```

