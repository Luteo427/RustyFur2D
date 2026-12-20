# Записи 1021001–1022000

[По модулям](README.md) · [Предыдущий том](symbols-1021.md) · [Следующий том](symbols-1023.md)

<a id="sym-1021001"></a>

## UE::CurveEditor::UpdateCommonCurveInfo

Source/Editor/CurveEditor/Private/Misc/Attributes/AttributeAccumulationUtils.cpp, строка 12 · function

```
void UE::CurveEditor::UpdateCommonCurveInfo(const FCurveEditor & InCurveEditor,bool & bOutSelectionSupportsWeightedTangents,FCurveAttributes & OutCachedCommonCurveAttributes,FKeyAttributes & OutCachedCommonKeyAttributes)
```

AST · строки 12–26

```
16 Вызывает SCOPED_CURVE_EDITOR_TRACE(UpdateCommonCurveInfo)
18 Объявляет — FAccumulatedCurveInfo AccumulatedCurveInfo = InCurveEditor.Selection.IsEmpty() ? AccumulateAllCurvesInfo(InCurveEditor) : AccumulateSelectedCurvesInfo(InCurveEditor);
23 Записывает в bOutSelectionSupportsWeightedTangents значение AccumulatedCurveInfo.bSelectionSupportsWeightedTangents
24 Записывает в OutCachedCommonCurveAttributes значение AccumulatedCurveInfo.CurveAttributes.Get(FCurveAttributes())
25 Записывает в OutCachedCommonKeyAttributes значение AccumulatedCurveInfo.KeyAttributes.Get(FKeyAttributes())
```

<a id="sym-1021002"></a>

## UE::CurveEditor::AccumulateSelectedCurvesInfo

Source/Editor/CurveEditor/Private/Misc/Attributes/AttributeAccumulationUtils.cpp, строка 28 · function

```
FAccumulatedCurveInfo UE::CurveEditor::AccumulateSelectedCurvesInfo(const FCurveEditor & InCurveEditor)
```

AST · строки 28–39

```
30 Объявляет — FAccumulatedCurveInfo AccumulatedAttributes;
31 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : InCurveEditor.Selection.GetAll())
33   Если (const FCurveModel* Curve = InCurveEditor.FindCurve(Pair.Key))
35     Вызывает AccumulateCurveInfo(Curve, Pair.Value.AsArray(), AccumulatedAttributes)
38 Возвращает AccumulatedAttributes
```

<a id="sym-1021003"></a>

## UE::CurveEditor::AccumulateAllCurvesInfo

Source/Editor/CurveEditor/Private/Misc/Attributes/AttributeAccumulationUtils.cpp, строка 41 · function

```
FAccumulatedCurveInfo UE::CurveEditor::AccumulateAllCurvesInfo(const FCurveEditor & InCurveEditor)
```

AST · строки 41–53

```
43 Объявляет — FAccumulatedCurveInfo AccumulatedAttributes;
44 Перебор — for (const FCurveModelID ID : InCurveEditor.GetEditedCurves())
46   Если (FCurveModel* Curve = InCurveEditor.FindCurve(ID))
48     Объявляет — const TArray<FKeyHandle> KeyHandles = Curve->GetAllKeys();
49     Вызывает AccumulateCurveInfo(Curve, KeyHandles, AccumulatedAttributes)
52 Возвращает AccumulatedAttributes
```

<a id="sym-1021004"></a>

## UE::CurveEditor::AccumulateCurveInfo

Source/Editor/CurveEditor/Private/Misc/Attributes/AttributeAccumulationUtils.cpp, строка 55 · function

```
void UE::CurveEditor::AccumulateCurveInfo(const FCurveModel * InCurve,TConstArrayView<const FKeyHandle> InKeys,FAccumulatedCurveInfo & InOutAccumulatedAttributes)
```

AST · строки 55–97

```
58 Объявляет — FCurveAttributes CurveAttributes;
59 Вызывает InCurve->GetCurveAttributes(CurveAttributes)
62 Объявляет — const bool bCurveHasNoExtrapolation = CurveAttributes.HasPreExtrapolation() && CurveAttributes.GetPreExtrapolation() == RCCE_None && CurveAttributes.HasPostExtrapolation() && CurveAttributes.GetPostExtrapolation() == RCCE_None;
64 Если (!bCurveHasNoExtrapolation && !InOutAccumulatedAttributes.CurveAttributes.IsSet())
66   Записывает в InOutAccumulatedAttributes.CurveAttributes значение CurveAttributes
68 Иначе
68   Если (!bCurveHasNoExtrapolation)
70     Записывает в InOutAccumulatedAttributes.CurveAttributes значение FCurveAttributes::MaskCommon( InOutAccumulatedAttributes.CurveAttributes.GetValue(), CurveAttributes )
75 Объявляет — TArray<FKeyAttributes> AllKeyAttributes;
76 Вызывает AllKeyAttributes.SetNum(InKeys.Num())
78 Вызывает InCurve->GetKeyAttributes(InKeys, AllKeyAttributes)
79 Перебор — for (const FKeyAttributes& Attributes : AllKeyAttributes)
81   Если (Attributes.HasTangentWeightMode())
83     Записывает в InOutAccumulatedAttributes.bSelectionSupportsWeightedTangents значение true
86   Если (!InOutAccumulatedAttributes.KeyAttributes.IsSet())
88     Записывает в InOutAccumulatedAttributes.KeyAttributes значение Attributes
90   Иначе
92     Записывает в InOutAccumulatedAttributes.KeyAttributes значение FKeyAttributes::MaskCommon( InOutAccumulatedAttributes.KeyAttributes.GetValue(), Attributes )
```

<a id="sym-1021005"></a>

## UE::CurveEditor::UpdateCommonCurveInfo

Source/Editor/CurveEditor/Private/Misc/Attributes/AttributeAccumulationUtils.h, строка 22 · prototype

```
void UE::CurveEditor::UpdateCommonCurveInfo(const FCurveEditor & InCurveEditor,bool & bOutSelectionSupportsWeightedTangents,FCurveAttributes & OutCachedCommonCurveAttributes,FKeyAttributes & OutCachedCommonKeyAttributes)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021001)

Комментарий исходника

```
Update current curve selection attributes, if no keys are selected, info of all curves currently contained in the Curve Editor is used.
```

<a id="sym-1021006"></a>

## UE::CurveEditor::AccumulateSelectedCurvesInfo

Source/Editor/CurveEditor/Private/Misc/Attributes/AttributeAccumulationUtils.h, строка 25 · prototype

```
FAccumulatedCurveInfo UE::CurveEditor::AccumulateSelectedCurvesInfo(const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021002)

Комментарий исходника

```
Gather curve and key attributes from all currently selected curves.
```

<a id="sym-1021007"></a>

## UE::CurveEditor::AccumulateAllCurvesInfo

Source/Editor/CurveEditor/Private/Misc/Attributes/AttributeAccumulationUtils.h, строка 27 · prototype

```
FAccumulatedCurveInfo UE::CurveEditor::AccumulateAllCurvesInfo(const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021003)

Комментарий исходника

```
Gather curve and key attributes from all curves currently contained in the Curve Editor regardless of visibility. .
```

<a id="sym-1021008"></a>

## UE::CurveEditor::AccumulateCurveInfo

Source/Editor/CurveEditor/Private/Misc/Attributes/AttributeAccumulationUtils.h, строка 30 · prototype

```
void UE::CurveEditor::AccumulateCurveInfo(const FCurveModel * InCurve,TConstArrayView<const FKeyHandle> InKeys,FAccumulatedCurveInfo & InOutAccumulatedAttributes)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021004)

Комментарий исходника

```
Add curve and key attributes from the given curve and the keys on it to the accumulated info.
```

<a id="sym-1021009"></a>

## UE::CurveEditor::FSharedCurveInfoModel::FSharedCurveInfoModel

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.cpp, строка 12 · function

```
UE::CurveEditor::FSharedCurveInfoModel::FSharedCurveInfoModel(const TSharedRef<FCurveEditor> & InCurveEditor,const TSharedRef<SCurveEditorViewContainer> & InViewContainer)
```

AST · строки 12–23

```
13 Инициализирует — : WeakCurveEditor(InCurveEditor.ToWeakPtr()) , ViewContainer(InViewContainer.ToWeakPtr()) , CurveModifiedListener(FCurveChangeListener::MakeForAllCurves(InCurveEditor))
17 Вызывает InCurveEditor->Selection.OnSelectionChanged().AddRaw(this, &FSharedCurveInfoModel::DeferToRefreshToEndOfFrame)
18 Вызывает InCurveEditor->OnCurveArrayChanged.AddRaw(this, &FSharedCurveInfoModel::OnCurveArrayChanged)
19 Вызывает CurveModifiedListener.OnCurveModified().AddRaw(this, &FSharedCurveInfoModel::DeferToRefreshToEndOfFrame)
20 Вызывает InViewContainer->OnCurveHasChangedExternally().AddRaw(this, &FSharedCurveInfoModel::OnCurveHasChanged)
22 Вызывает DeferToRefreshToEndOfFrame()
```

<a id="sym-1021010"></a>

## UE::CurveEditor::FSharedCurveInfoModel::~FSharedCurveInfoModel

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.cpp, строка 25 · function

```
UE::CurveEditor::FSharedCurveInfoModel::~FSharedCurveInfoModel()
```

AST · строки 25–39

```
27 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin())
29   Вызывает CurveEditorPin->Selection.OnSelectionChanged().RemoveAll(this)
30   Вызывает CurveEditorPin->OnCurveArrayChanged.RemoveAll(this)
33 Если (const TSharedPtr<SCurveEditorViewContainer> ViewContainerPin = ViewContainer.Pin())
35   Вызывает ViewContainerPin->OnCurveHasChangedExternally().RemoveAll(this)
38 Вызывает ClearPendingRefresh()
```

<a id="sym-1021011"></a>

## UE::CurveEditor::FSharedCurveInfoModel::Tick

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.cpp, строка 41 · function

```
void UE::CurveEditor::FSharedCurveInfoModel::Tick(float DeltaTime)
```

AST · строки 41–48

```
43 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
44 Если (CurveEditorPin && CurveEditorPin->GetActiveCurvesSerialNumber() != ActiveCurvesSerialNumber)
46   Вызывает DeferToRefreshToEndOfFrame()
```

<a id="sym-1021012"></a>

## UE::CurveEditor::FSharedCurveInfoModel::GetStatId

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.cpp, строка 50 · function

```
TStatId UE::CurveEditor::FSharedCurveInfoModel::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSharedCurveInfoModel, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSharedCurveInfoModel, STATGROUP_Tickables)
```

<a id="sym-1021013"></a>

## UE::CurveEditor::FSharedCurveInfoModel::DeferToRefreshToEndOfFrame

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.cpp, строка 55 · function

```
void UE::CurveEditor::FSharedCurveInfoModel::DeferToRefreshToEndOfFrame()
```

AST · строки 55–61

```
57 Если (!HasDeferredRefresh())
59   Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FSharedCurveInfoModel::Refresh)
```

<a id="sym-1021014"></a>

## UE::CurveEditor::FSharedCurveInfoModel::Refresh

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.cpp, строка 63 · function

```
void UE::CurveEditor::FSharedCurveInfoModel::Refresh()
```

AST · строки 63–80

```
65 Вызывает ClearPendingRefresh()
67 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
68 Если (!CurveEditorPin)
70   Завершает вызов без значения
73 Объявляет — TArray<FCurveModelID> Curves;
74 Вызывает CurveEditorPin->GetCurves().GenerateKeyArray(Curves)
75 Вызывает CurveModifiedListener.ResubscribeTo(MoveTemp(Curves))
77 Записывает в ActiveCurvesSerialNumber значение CurveEditorPin->GetActiveCurvesSerialNumber()
79 Вызывает UpdateCommonCurveInfo(*CurveEditorPin, bSelectionSupportsWeightedTangents, CachedCommonCurveAttributes, CachedCommonKeyAttributes)
```

<a id="sym-1021015"></a>

## UE::CurveEditor::FSharedCurveInfoModel::HasDeferredRefresh

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.cpp, строка 82 · function

```
bool UE::CurveEditor::FSharedCurveInfoModel::HasDeferredRefresh() const
```

Возвращает результат FCoreDelegates::OnEndFrame.IsBoundToObject с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FCoreDelegates::OnEndFrame.IsBoundToObject(this)
```

<a id="sym-1021016"></a>

## UE::CurveEditor::FSharedCurveInfoModel::ClearPendingRefresh

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.cpp, строка 87 · function

```
void UE::CurveEditor::FSharedCurveInfoModel::ClearPendingRefresh() const
```

Передаёт управление FCoreDelegates::OnEndFrame.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-1021017"></a>

## UE::CurveEditor::FSharedCurveInfoModel::FSharedCurveInfoModel

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 26 · prototype

```
UE::CurveEditor::FSharedCurveInfoModel::FSharedCurveInfoModel(const TSharedRef<FCurveEditor> & InCurveEditor,const TSharedRef<SCurveEditorViewContainer> & InViewContainer)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021009)

<a id="sym-1021018"></a>

## UE::CurveEditor::FSharedCurveInfoModel::~FSharedCurveInfoModel

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 27 · prototype

```
UE::CurveEditor::FSharedCurveInfoModel::~FSharedCurveInfoModel()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021010)

<a id="sym-1021019"></a>

## UE::CurveEditor::FSharedCurveInfoModel::DoesSelectionSupportWeightedTangents

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 29 · function

```
bool UE::CurveEditor::FSharedCurveInfoModel::DoesSelectionSupportWeightedTangents() const
```

AST · строки 29–29

```
29 Возвращает bSelectionSupportsWeightedTangents
```

<a id="sym-1021020"></a>

## UE::CurveEditor::FSharedCurveInfoModel::GetCachedCommonCurveAttributes

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 30 · function

```
const FCurveAttributes & UE::CurveEditor::FSharedCurveInfoModel::GetCachedCommonCurveAttributes() const
```

Границы Ctags · строки 30–30

```
30 Возвращает CachedCommonCurveAttributes
```

<a id="sym-1021021"></a>

## UE::CurveEditor::FSharedCurveInfoModel::GetCachedCommonKeyAttributes

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 31 · function

```
const FKeyAttributes & UE::CurveEditor::FSharedCurveInfoModel::GetCachedCommonKeyAttributes() const
```

Границы Ctags · строки 31–31

```
31 Возвращает CachedCommonKeyAttributes
```

<a id="sym-1021022"></a>

## UE::CurveEditor::FSharedCurveInfoModel::Tick

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 33 · prototype

```
void UE::CurveEditor::FSharedCurveInfoModel::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021011)

<a id="sym-1021023"></a>

## UE::CurveEditor::FSharedCurveInfoModel::GetStatId

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 34 · prototype

```
TStatId UE::CurveEditor::FSharedCurveInfoModel::GetStatId() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021012)

<a id="sym-1021024"></a>

## UE::CurveEditor::FSharedCurveInfoModel::DeferToRefreshToEndOfFrame

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 62 · prototype

```
void UE::CurveEditor::FSharedCurveInfoModel::DeferToRefreshToEndOfFrame()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021013)

Комментарий исходника

```
Enqueues a call to Refresh that will take place at the end of the current tick.
```

<a id="sym-1021025"></a>

## UE::CurveEditor::FSharedCurveInfoModel::Refresh

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 64 · prototype

```
void UE::CurveEditor::FSharedCurveInfoModel::Refresh()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021014)

Комментарий исходника

```
Updates the shared curve info
```

<a id="sym-1021026"></a>

## UE::CurveEditor::FSharedCurveInfoModel::HasDeferredRefresh

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 66 · prototype

```
bool UE::CurveEditor::FSharedCurveInfoModel::HasDeferredRefresh() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021015)

Комментарий исходника

```
@return Whether a call to Refresh is enqueued
```

<a id="sym-1021027"></a>

## UE::CurveEditor::FSharedCurveInfoModel::ClearPendingRefresh

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 68 · prototype

```
void UE::CurveEditor::FSharedCurveInfoModel::ClearPendingRefresh() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021016)

Комментарий исходника

```
Clears the subscription to FCoreDelegates.
```

<a id="sym-1021028"></a>

## UE::CurveEditor::FSharedCurveInfoModel::OnCurveArrayChanged

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 71 · function

```
void UE::CurveEditor::FSharedCurveInfoModel::OnCurveArrayChanged(FCurveModel *,bool,const FCurveEditor *)
```

Передаёт управление DeferToRefreshToEndOfFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает DeferToRefreshToEndOfFrame()
```

<a id="sym-1021029"></a>

## UE::CurveEditor::FSharedCurveInfoModel::OnCurveHasChanged

Source/Editor/CurveEditor/Private/Misc/Attributes/SharedCurveInfoModel.h, строка 73 · function

```
void UE::CurveEditor::FSharedCurveInfoModel::OnCurveHasChanged(const FCurveModelID &)
```

Передаёт управление DeferToRefreshToEndOfFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает DeferToRefreshToEndOfFrame()
```

<a id="sym-1021030"></a>

## UE::CurveEditor::FCurveChangeListener::FCurveChangeListener

Source/Editor/CurveEditor/Private/Misc/CurveChangeListener.cpp, строка 10 · function

```
UE::CurveEditor::FCurveChangeListener::FCurveChangeListener(const TSharedRef<FCurveEditor> & InCurveEditor,TArray<FCurveModelID> InCurvesToListenTo)
```

AST · строки 10–15

```
11 Инициализирует — : WeakCurveEditor(InCurveEditor) , SubscribedToCurves(MoveTemp(InCurvesToListenTo))
14 Вызывает SubscribeToCurves()
```

<a id="sym-1021031"></a>

## UE::CurveEditor::FCurveChangeListener::~FCurveChangeListener

Source/Editor/CurveEditor/Private/Misc/CurveChangeListener.cpp, строка 17 · function

```
UE::CurveEditor::FCurveChangeListener::~FCurveChangeListener()
```

Передаёт управление UnsubscribeFromCurves без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает UnsubscribeFromCurves()
```

<a id="sym-1021032"></a>

## UE::CurveEditor::FCurveChangeListener::ResubscribeTo

Source/Editor/CurveEditor/Private/Misc/CurveChangeListener.cpp, строка 22 · function

```
void UE::CurveEditor::FCurveChangeListener::ResubscribeTo(TArray<FCurveModelID> InNewCurvesToSubscribeTo)
```

AST · строки 22–27

```
24 Вызывает UnsubscribeFromCurves()
25 Записывает в SubscribedToCurves значение MoveTemp(InNewCurvesToSubscribeTo)
26 Вызывает SubscribeToCurves()
```

<a id="sym-1021033"></a>

## UE::CurveEditor::FCurveChangeListener::MakeForAllCurves

Source/Editor/CurveEditor/Private/Misc/CurveChangeListener.cpp, строка 29 · function

```
FCurveChangeListener UE::CurveEditor::FCurveChangeListener::MakeForAllCurves(const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 29–34

```
31 Объявляет — TArray<FCurveModelID> Curves;
32 Вызывает InCurveEditor->GetCurves().GenerateKeyArray(Curves)
33 Возвращает FCurveChangeListener(InCurveEditor, MoveTemp(Curves))
```

<a id="sym-1021034"></a>

## UE::CurveEditor::FCurveChangeListener::MakeForSelectedCurves

Source/Editor/CurveEditor/Private/Misc/CurveChangeListener.cpp, строка 36 · function

```
FCurveChangeListener UE::CurveEditor::FCurveChangeListener::MakeForSelectedCurves(const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 36–41

```
38 Объявляет — TArray<FCurveModelID> Curves;
39 Вызывает InCurveEditor->Selection.GetAll().GetKeys(Curves)
40 Возвращает FCurveChangeListener(InCurveEditor, MoveTemp(Curves))
```

<a id="sym-1021035"></a>

## UE::CurveEditor::FCurveChangeListener::SubscribeToCurves

Source/Editor/CurveEditor/Private/Misc/CurveChangeListener.cpp, строка 43 · function

```
void UE::CurveEditor::FCurveChangeListener::SubscribeToCurves()
```

AST · строки 43–58

```
45 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
46 Если (!CurveEditorPin)
48   Завершает вызов без значения
51 Перебор — for (const FCurveModelID& CurveId : SubscribedToCurves)
53   Если (FCurveModel* Model = CurveEditorPin->FindCurve(CurveId))
55     Вызывает Model->OnCurveModified().AddRaw(this, &FCurveChangeListener::HandleCurveModified)
```

<a id="sym-1021036"></a>

## UE::CurveEditor::FCurveChangeListener::UnsubscribeFromCurves

Source/Editor/CurveEditor/Private/Misc/CurveChangeListener.cpp, строка 60 · function

```
void UE::CurveEditor::FCurveChangeListener::UnsubscribeFromCurves()
```

AST · строки 60–72

```
62 Если (TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin())
64   Перебор — for (const FCurveModelID& CurveId : SubscribedToCurves)
66     Если (FCurveModel* Model = CurveEditorPin->FindCurve(CurveId))
68       Вызывает Model->OnCurveModified().RemoveAll(this)
```

<a id="sym-1021037"></a>

## UE::CurveEditor::InputState::ForEachActiveChord

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 13 · function

```
bool UE::CurveEditor::InputState::ForEachActiveChord(const TSharedPtr<FUICommandInfo> & InCommandInfo,const TFunctionRef<bool (const FInputChord &)> & InVisitor)
```

AST · строки 13–31

```
15 Если (!InCommandInfo.IsValid())
17   Возвращает false
20 Цикл — for (uint32 Index = 0; Index < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++Index)
22   Объявляет — const EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(Index);
23   Объявляет — const FInputChord& Chord = *InCommandInfo->GetActiveChord(ChordIndex);
24   Если (InVisitor(Chord))
26     Возвращает true
30 Возвращает false
```

<a id="sym-1021038"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::Initialize

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 42 · prototype

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::Initialize()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021055)

<a id="sym-1021039"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::Shutdown

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 43 · prototype

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::Shutdown()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021056)

<a id="sym-1021040"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::Get

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 45 · prototype

```
FInputChordStateProcessor * UE::CurveEditor::InputState::FInputChordStateProcessor::Get()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021057)

<a id="sym-1021041"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::DoModifierStatesMatchChord

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 47 · prototype

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::DoModifierStatesMatchChord(const FInputChord & InChord,const FModifierKeysState & InModifierKeys)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021067)

<a id="sym-1021042"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsChordPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 49 · prototype

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsChordPressed(const FInputChord & InChord,const FModifierKeysState & InModifierKeys) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021068)

<a id="sym-1021043"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsScrubChordPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 50 · prototype

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsScrubChordPressed(const FInputChord & InChord,const FModifierKeysState & InModifierKeys) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021069)

<a id="sym-1021044"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 51 · prototype

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021070)

<a id="sym-1021045"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 52 · prototype

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FModifierKeysState & InModifierKeys,const FKey InKey=FKey ()) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021072)

<a id="sym-1021046"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::SetChordPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 54 · prototype

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::SetChordPressed(const FInputChord & InChord,const bool bInPressed)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021063)

<a id="sym-1021047"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::SetKeyPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 55 · prototype

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::SetKeyPressed(const FKey & InKey,const bool bInPressed)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021064)

<a id="sym-1021048"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsScrubTimeActive

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 56 · prototype

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsScrubTimeActive() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021065)

<a id="sym-1021049"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::SetScrubTimeKeyPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 57 · prototype

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::SetScrubTimeKeyPressed(const FKey & InKey,const bool bInPressed)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021066)

<a id="sym-1021050"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::Tick

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 60 · prototype

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::Tick(const float InDeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> InCursor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021058)

Комментарий исходника

```
~ Begin IInputProcessor
```

<a id="sym-1021051"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::HandleKeyDownEvent

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 61 · prototype

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021061)

<a id="sym-1021052"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::HandleKeyUpEvent

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 62 · prototype

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021062)

<a id="sym-1021053"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::HandleApplicationActivationStateChanged

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 66 · prototype

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::HandleApplicationActivationStateChanged(const bool bInActive)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021060)

<a id="sym-1021054"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::ClearPressedKeys

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 68 · prototype

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::ClearPressedKeys()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021059)

<a id="sym-1021055"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::Initialize

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 81 · function

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::Initialize()
```

AST · строки 81–90

```
83 Объявляет — const FInputChordStateProcessor* const CurrentInstance = Get();
85 Если (CurrentInstance && !Instance->ApplicationActivationStateChangedHandle.IsValid())
87   Записывает в Instance->ApplicationActivationStateChangedHandle значение FSlateApplication::Get().OnApplicationActivationStateChanged() .AddSP(Instance.ToSharedRef(), &FInputChordStateProcessor::HandleApplicationActivationStateChanged)
```

<a id="sym-1021056"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::Shutdown

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 92 · function

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::Shutdown()
```

AST · строки 92–109

```
94 Если (!FSlateApplication::IsInitialized() || !Instance.IsValid())
96   Завершает вызов без значения
99 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
101 Если (Instance->ApplicationActivationStateChangedHandle.IsValid())
103   Вызывает SlateApp.OnApplicationActivationStateChanged().Remove(Instance->ApplicationActivationStateChangedHandle)
104   Вызывает Instance->ApplicationActivationStateChangedHandle.Reset()
107 Вызывает SlateApp.UnregisterInputPreProcessor(Instance)
108 Вызывает Instance.Reset()
```

<a id="sym-1021057"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::Get

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 111 · function

```
FInputChordStateProcessor * UE::CurveEditor::InputState::FInputChordStateProcessor::Get()
```

AST · строки 111–125

```
113 Если (!FSlateApplication::IsInitialized())
115   Возвращает nullptr
118 Если (!Instance.IsValid())
120   Записывает в Instance значение MakeShared<FInputChordStateProcessor>()
121   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(Instance)
124 Возвращает Instance.Get()
```

<a id="sym-1021058"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::Tick

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 127 · function

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::Tick(const float InDeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> InCursor)
```

AST · строки 127–133

```
129 Если (!SlateApp.IsActive() || SlateApp.GetActiveModalWindow().IsValid())
131   Вызывает ClearPressedKeys()
```

<a id="sym-1021059"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::ClearPressedKeys

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 135 · function

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::ClearPressedKeys()
```

AST · строки 135–140

```
137 Вызывает PressedKeys.Reset()
138 Вызывает ForcedPressedKeys.Reset()
139 Вызывает ScrubTimeKeys.Reset()
```

<a id="sym-1021060"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::HandleApplicationActivationStateChanged

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 142 · function

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::HandleApplicationActivationStateChanged(const bool bInActive)
```

AST · строки 142–148

```
144 Если (!bInActive)
146   Вызывает ClearPressedKeys()
```

<a id="sym-1021061"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::HandleKeyDownEvent

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 150 · function

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 150–155

```
152 Вызывает PressedKeys.Add(InKeyEvent.GetKey())
154 Возвращает false
```

<a id="sym-1021062"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::HandleKeyUpEvent

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 157 · function

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 157–164

```
159 Вызывает PressedKeys.Remove(InKeyEvent.GetKey())
160 Вызывает ForcedPressedKeys.Remove(InKeyEvent.GetKey())
161 Вызывает ScrubTimeKeys.Remove(InKeyEvent.GetKey())
163 Возвращает false
```

<a id="sym-1021063"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::SetChordPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 166 · function

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::SetChordPressed(const FInputChord & InChord,const bool bInPressed)
```

AST · строки 166–173

```
168 Если (InChord.IsValidChord())
170   Вызывает SetKeyPressed(InChord.Key, bInPressed)
171   Вызывает SetScrubTimeKeyPressed(InChord.Key, bInPressed)
```

<a id="sym-1021064"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::SetKeyPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 175 · function

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::SetKeyPressed(const FKey & InKey,const bool bInPressed)
```

AST · строки 175–190

```
177 Если (!InKey.IsValid())
179   Завершает вызов без значения
182 Если (bInPressed)
184   Вызывает ForcedPressedKeys.Add(InKey)
186 Иначе
188   Вызывает ForcedPressedKeys.Remove(InKey)
```

<a id="sym-1021065"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsScrubTimeActive

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 192 · function

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsScrubTimeActive() const
```

AST · строки 192–195

```
194 Возвращает !ScrubTimeKeys.IsEmpty()
```

<a id="sym-1021066"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::SetScrubTimeKeyPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 197 · function

```
void UE::CurveEditor::InputState::FInputChordStateProcessor::SetScrubTimeKeyPressed(const FKey & InKey,const bool bInPressed)
```

AST · строки 197–212

```
199 Если (!InKey.IsValid())
201   Завершает вызов без значения
204 Если (bInPressed)
206   Вызывает ScrubTimeKeys.Add(InKey)
208 Иначе
210   Вызывает ScrubTimeKeys.Remove(InKey)
```

<a id="sym-1021067"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::DoModifierStatesMatchChord

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 214 · function

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::DoModifierStatesMatchChord(const FInputChord & InChord,const FModifierKeysState & InModifierKeys)
```

AST · строки 214–220

```
216 Возвращает (InChord.NeedsAlt() ? InModifierKeys.IsAltDown() : !InModifierKeys.IsAltDown()) && (InChord.NeedsShift() ? InModifierKeys.IsShiftDown() : !InModifierKeys.IsShiftDown()) && (InChord.NeedsControl() ? InModifierKeys.IsControlDown() : !InModifierKeys.IsControlDown()) && (InChord.NeedsCommand() ? InModifierKeys.IsCommandDown() : !InModifierKeys.IsCommandDown())
```

<a id="sym-1021068"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsChordPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 222 · function

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsChordPressed(const FInputChord & InChord,const FModifierKeysState & InModifierKeys) const
```

AST · строки 222–227

```
224 Возвращает InChord.IsValidChord() && (PressedKeys.Contains(InChord.Key) || ForcedPressedKeys.Contains(InChord.Key)) && DoModifierStatesMatchChord(InChord, InModifierKeys)
```

<a id="sym-1021069"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsScrubChordPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 229 · function

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsScrubChordPressed(const FInputChord & InChord,const FModifierKeysState & InModifierKeys) const
```

AST · строки 229–234

```
231 Возвращает InChord.IsValidChord() && (PressedKeys.Contains(InChord.Key) || ForcedPressedKeys.Contains(InChord.Key) || ScrubTimeKeys.Contains(InChord.Key)) && DoModifierStatesMatchChord(InChord, InModifierKeys)
```

<a id="sym-1021070"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 236 · function

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo) const
```

AST · строки 236–243

```
238 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
239 Возвращает ForEachActiveChord(InCommandInfo, [this, &ModifierKeys](const FInputChord& InChord) { return IsChordPressed(InChord, ModifierKeys); })
```

<a id="sym-1021071"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed::__anon1734171d0102

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 240 · function

```
UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed::__anon1734171d0102(const FInputChord& InChord)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this, &ModifierKeys]
241 Возвращает IsChordPressed(InChord, ModifierKeys)
```

<a id="sym-1021072"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 245 · function

```
bool UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FModifierKeysState & InModifierKeys,const FKey InKey) const
```

AST · строки 245–254

```
248 Возвращает ForEachActiveChord(InCommandInfo, [this, &InModifierKeys, InKey](const FInputChord& Chord) { return Chord.IsValidChord() && Chord.Key == InKey && DoModifierStatesMatchChord(Chord, InModifierKeys); })
```

<a id="sym-1021073"></a>

## UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed::__anon1734171d0202

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 249 · function

```
UE::CurveEditor::InputState::FInputChordStateProcessor::IsCommandPressed::__anon1734171d0202(const FInputChord& Chord)
```

Лямбда AST · строки 249–253

```
248 Захват лямбды — [this, &InModifierKeys, InKey]
250 Возвращает Chord.IsValidChord() && Chord.Key == InKey && DoModifierStatesMatchChord(Chord, InModifierKeys)
```

<a id="sym-1021074"></a>

## UE::CurveEditor::InputState::Initialize

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 256 · function

```
void UE::CurveEditor::InputState::Initialize()
```

Передаёт управление FInputChordStateProcessor::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает FInputChordStateProcessor::Initialize()
```

<a id="sym-1021075"></a>

## UE::CurveEditor::InputState::Shutdown

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 261 · function

```
void UE::CurveEditor::InputState::Shutdown()
```

Передаёт управление FInputChordStateProcessor::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает FInputChordStateProcessor::Shutdown()
```

<a id="sym-1021076"></a>

## UE::CurveEditor::InputState::IsChordPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 266 · function

```
bool UE::CurveEditor::InputState::IsChordPressed(const FInputChord & InChord,const FModifierKeysState & InModifierKeys)
```

AST · строки 266–270

```
268 Объявляет — FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get();
269 Возвращает InputProcessor && InputProcessor->IsChordPressed(InChord, InModifierKeys)
```

<a id="sym-1021077"></a>

## UE::CurveEditor::InputState::IsCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 272 · function

```
bool UE::CurveEditor::InputState::IsCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo)
```

AST · строки 272–276

```
274 Объявляет — FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get();
275 Возвращает InputProcessor && InputProcessor->IsCommandPressed(InCommandInfo)
```

<a id="sym-1021078"></a>

## UE::CurveEditor::InputState::IsCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 278 · function

```
bool UE::CurveEditor::InputState::IsCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FKeyEvent & InKeyEvent)
```

AST · строки 278–282

```
280 Объявляет — FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get();
281 Возвращает InputProcessor && InputProcessor->IsCommandPressed(InCommandInfo, InKeyEvent.GetModifierKeys(), InKeyEvent.GetKey())
```

<a id="sym-1021079"></a>

## UE::CurveEditor::InputState::IsScrubTimeCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 284 · function

```
bool UE::CurveEditor::InputState::IsScrubTimeCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo)
```

AST · строки 284–303

```
286 Объявляет — FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get();
287 Если (!InputProcessor)
289   Возвращает false
292 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
293 Объявляет — const bool bHandled = ForEachActiveChord(InCommandInfo, [InputProcessor, &ModifierKeys](const FInputChord& Chord) { return InputProcessor->IsScrubChordPressed(Chord, ModifierKeys); });
297 Если (bHandled)
299   Возвращает true
302 Возвращает InputProcessor->IsCommandPressed(InCommandInfo)
```

<a id="sym-1021080"></a>

## UE::CurveEditor::InputState::IsScrubTimeCommandPressed::__anon1734171d0302

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 294 · function

```
UE::CurveEditor::InputState::IsScrubTimeCommandPressed::__anon1734171d0302(const FInputChord& Chord)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [InputProcessor, &ModifierKeys]
295 Возвращает InputProcessor->IsScrubChordPressed(Chord, ModifierKeys)
```

<a id="sym-1021081"></a>

## UE::CurveEditor::InputState::SetCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 305 · function

```
void UE::CurveEditor::InputState::SetCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FKey & InKey,const bool bInPressed)
```

AST · строки 305–322

```
308 Объявляет — FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get();
309 Если (!InputProcessor)
311   Завершает вызов без значения
314 Вызывает ForEachActiveChord(InCommandInfo, [InputProcessor, InKey, bInPressed](const FInputChord& Chord) { if (Chord.IsValidChord() && Chord.Key == InKey) { InputProcessor->SetChordPressed(Chord, bInPressed); } return false; })
```

<a id="sym-1021082"></a>

## UE::CurveEditor::InputState::SetCommandPressed::__anon1734171d0402

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 315 · function

```
UE::CurveEditor::InputState::SetCommandPressed::__anon1734171d0402(const FInputChord& Chord)
```

Лямбда AST · строки 315–321

```
314 Захват лямбды — [InputProcessor, InKey, bInPressed]
316 Если (Chord.IsValidChord() && Chord.Key == InKey)
318   Вызывает InputProcessor->SetChordPressed(Chord, bInPressed)
320 Возвращает false
```

<a id="sym-1021083"></a>

## UE::CurveEditor::InputState::SetCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 324 · function

```
void UE::CurveEditor::InputState::SetCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FModifierKeysState & InModifierKeys,const bool bInPressed)
```

AST · строки 324–341

```
327 Объявляет — FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get();
328 Если (!InputProcessor)
330   Завершает вызов без значения
333 Вызывает ForEachActiveChord(InCommandInfo, [InputProcessor, &InModifierKeys, bInPressed](const FInputChord& Chord) { if (InputProcessor->IsScrubChordPressed(Chord, InModifierKeys)) { InputProcessor->SetChordPressed(Chord, bInPressed); } return false; })
```

<a id="sym-1021084"></a>

## UE::CurveEditor::InputState::SetCommandPressed::__anon1734171d0502

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 334 · function

```
UE::CurveEditor::InputState::SetCommandPressed::__anon1734171d0502(const FInputChord& Chord)
```

Лямбда AST · строки 334–340

```
333 Захват лямбды — [InputProcessor, &InModifierKeys, bInPressed]
335 Если (InputProcessor->IsScrubChordPressed(Chord, InModifierKeys))
337   Вызывает InputProcessor->SetChordPressed(Chord, bInPressed)
339 Возвращает false
```

<a id="sym-1021085"></a>

## UE::CurveEditor::InputState::SetCommandPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 343 · function

```
void UE::CurveEditor::InputState::SetCommandPressed(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FViewport * InViewport,const bool bInPressed)
```

AST · строки 343–360

```
346 Объявляет — FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get();
347 Если (!InputProcessor || !InViewport)
349   Завершает вызов без значения
352 Вызывает ForEachActiveChord(InCommandInfo, [InputProcessor, InViewport, bInPressed](const FInputChord& Chord) { if (Chord.IsValidChord() && InViewport->KeyState(Chord.Key)) { InputProcessor->SetChordPressed(Chord, bInPressed); } return false; })
```

<a id="sym-1021086"></a>

## UE::CurveEditor::InputState::SetCommandPressed::__anon1734171d0602

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 353 · function

```
UE::CurveEditor::InputState::SetCommandPressed::__anon1734171d0602(const FInputChord& Chord)
```

Лямбда AST · строки 353–359

```
352 Захват лямбды — [InputProcessor, InViewport, bInPressed]
354 Если (Chord.IsValidChord() && InViewport->KeyState(Chord.Key))
356   Вызывает InputProcessor->SetChordPressed(Chord, bInPressed)
358 Возвращает false
```

<a id="sym-1021087"></a>

## UE::CurveEditor::InputState::SetKeyPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 362 · function

```
void UE::CurveEditor::InputState::SetKeyPressed(const FKey & InKey,const bool bInPressed)
```

AST · строки 362–368

```
364 Если (FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get())
366   Вызывает InputProcessor->SetKeyPressed(InKey, bInPressed)
```

<a id="sym-1021088"></a>

## UE::CurveEditor::InputState::SetScrubTimeKeyPressed

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 370 · function

```
void UE::CurveEditor::InputState::SetScrubTimeKeyPressed(const FKey & InKey,const bool bInPressed)
```

AST · строки 370–376

```
372 Если (FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get())
374   Вызывает InputProcessor->SetScrubTimeKeyPressed(InKey, bInPressed)
```

<a id="sym-1021089"></a>

## UE::CurveEditor::InputState::IsScrubTimeActive

Source/Editor/CurveEditor/Private/Misc/InputState.cpp, строка 378 · function

```
bool UE::CurveEditor::InputState::IsScrubTimeActive()
```

AST · строки 378–382

```
380 Объявляет — FInputChordStateProcessor* const InputProcessor = FInputChordStateProcessor::Get();
381 Возвращает InputProcessor && InputProcessor->IsScrubTimeActive()
```

<a id="sym-1021090"></a>

## UE::CurveEditor::FindMinMaxHeight

Source/Editor/CurveEditor/Private/Misc/Mirror/MirrorUtils.cpp, строка 12 · function

```
FCurveBounds UE::CurveEditor::FindMinMaxHeight(TConstArrayView<FKeyHandle> InKeys,const FCurveModel & InCurveModel)
```

AST · строки 12–32

```
14 Если (!ensure(!InKeys.IsEmpty()))
16   Возвращает { 0, 0 }
19 Объявляет — TArray<FKeyPosition> Positions;
20 Вызывает Positions.SetNumUninitialized(InKeys.Num())
21 Вызывает InCurveModel.GetKeyPositions(InKeys, Positions)
23 Объявляет — double Min = Positions[0].OutputValue;
24 Объявляет — double Max = Positions[0].OutputValue;
25 Цикл — for (int32 Index = 1; Index < InKeys.Num(); ++Index)
27   Записывает в Min значение FMath::Min(Positions[Index].OutputValue, Min)
28   Записывает в Max значение FMath::Max(Positions[Index].OutputValue, Max)
31 Возвращает FCurveBounds{ Min, Max }
```

<a id="sym-1021091"></a>

## UE::CurveEditor::MirrorKeyPositions

Source/Editor/CurveEditor/Private/Misc/Mirror/MirrorUtils.cpp, строка 34 · function

```
void UE::CurveEditor::MirrorKeyPositions(TConstArrayView<FKeyHandle> InKeysToMirror,const FCurveModelID & InCurveId,double InBottomHeight,double InTopHeight,double InMirrorHeight,FCurveEditor & InCurveEditor)
```

AST · строки 34–70

```
38 Объявляет — const FCurveModel* CurveModel = InCurveEditor.FindCurve(InCurveId);
39 Если (!ensure(CurveModel))
41   Завершает вызов без значения
45 Объявляет — TArray<FKeyHandle> OldAboveMirrorEdge, OldBelowMirrorEdge;
46 Перебор — for (const FKeyHandle& KeyHandle : InKeysToMirror)
48   Объявляет — FKeyPosition KeyPosition;
49   Вызывает CurveModel->GetKeyPositions(TConstArrayView<FKeyHandle>(&KeyHandle, 1), TArrayView<FKeyPosition>(&KeyPosition, 1))
50   Если (KeyPosition.OutputValue > InMirrorHeight)
52     Вызывает OldAboveMirrorEdge.Add(KeyHandle)
54   Иначе
56     Вызывает OldBelowMirrorEdge.Add(KeyHandle)
62 Объявляет — FPositionMirrorSolver TopToBottom(InCurveEditor, InTopHeight, InMirrorHeight);
63 Вызывает TopToBottom.AddKeyPositions(InCurveId, OldAboveMirrorEdge)
64 Вызывает TopToBottom.OnMoveEdge(InBottomHeight)
67 Объявляет — FPositionMirrorSolver BottomToTop(InCurveEditor, InBottomHeight, InMirrorHeight);
68 Вызывает BottomToTop.AddKeyPositions(InCurveId , OldBelowMirrorEdge)
69 Вызывает BottomToTop.OnMoveEdge(InTopHeight)
```

<a id="sym-1021092"></a>

## UE::CurveEditor::MirrorTangents

Source/Editor/CurveEditor/Private/Misc/Mirror/MirrorUtils.cpp, строка 72 · function

```
void UE::CurveEditor::MirrorTangents(TConstArrayView<FKeyHandle> InKeysToMirror,const FCurveModelID & InCurveId,double InBottomHeight,double InTopHeight,double InMirrorHeight,FCurveEditor & InCurveEditor)
```

AST · строки 72–109

```
77 Объявляет — const FCurveModel* CurveModel = InCurveEditor.FindCurve(InCurveId);
78 Если (!ensure(CurveModel))
80   Завершает вызов без значения
84 Объявляет — TArray<FKeyHandle> OldAboveMirrorEdge, OldBelowMirrorEdge;
85 Перебор — for (const FKeyHandle& KeyHandle : InKeysToMirror)
87   Объявляет — FKeyPosition KeyPosition;
88   Вызывает CurveModel->GetKeyPositions(TConstArrayView<FKeyHandle>(&KeyHandle, 1), TArrayView<FKeyPosition>(&KeyPosition, 1))
89   Если (KeyPosition.OutputValue > InMirrorHeight)
91     Вызывает OldAboveMirrorEdge.Add(KeyHandle)
93   Иначе
95     Вызывает OldBelowMirrorEdge.Add(KeyHandle)
101 Объявляет — FTangentMirrorSolver TopToBottom(InTopHeight, InMirrorHeight);
102 Вызывает TopToBottom.AddTangents(InCurveEditor, InCurveId, OldAboveMirrorEdge)
103 Вызывает TopToBottom.OnMoveEdge(InCurveEditor, InBottomHeight)
106 Объявляет — FTangentMirrorSolver BottomToTop(InBottomHeight, InMirrorHeight);
107 Вызывает BottomToTop.AddTangents(InCurveEditor, InCurveId , OldBelowMirrorEdge)
108 Вызывает BottomToTop.OnMoveEdge(InCurveEditor, InTopHeight)
```

<a id="sym-1021093"></a>

## UE::CurveEditor::FilterMirrorableTangents

Source/Editor/CurveEditor/Private/Misc/Mirror/MultiCurveMirrorUtils.cpp, строка 10 · function

```
FMirrorableTangentInfo UE::CurveEditor::FilterMirrorableTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

AST · строки 10–68

```
12 Объявляет — FMirrorableTangentInfo Result;
13 Объявляет — TArray<FKeyHandle>& OutMirroredKeys = Result.MirrorableKeys;
14 Объявляет — TArray<FKeyAttributes>& OutInitialAttributes = Result.InitialAttributes;
15 Объявляет — TArray<FVector2D>& OutTangents = Result.Tangents;
16 Объявляет — TArray<double>& OutHeights = Result.KeyHeights;
18 Объявляет — const FCurveModel* CurveModel = InCurveEditor.FindCurve(InCurveId);
19 Если (!ensure(CurveModel))
21   Возвращает Result
24 Объявляет — const int32 NumKeys = InKeys.Num();
25 Вызывает OutMirroredKeys.Reserve(NumKeys)
26 Вызывает OutTangents.Reserve(NumKeys)
27 Вызывает OutHeights.Reserve(NumKeys)
29 Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
31   Объявляет — const FKeyHandle& KeyHandle = InKeys[Index];
32   Если (!CurveModel)
34     Переходит к следующей итерации — continue;
37   Объявляет — FKeyAttributes KeyAttribute;
38   Вызывает CurveModel->GetKeyAttributesExcludingAutoComputed( TConstArrayView<FKeyHandle>(&KeyHandle, 1), TArrayView<FKeyAttributes>(&KeyAttribute, 1) )
42   Объявляет — const bool bHasValidMode = KeyAttribute.HasTangentMode() && (KeyAttribute.GetTangentMode() == RCTM_User || KeyAttribute.GetTangentMode() == RCTM_Break);
44   Если (!bHasValidMode)
46     Переходит к следующей итерации — continue;
49   Вызывает OutMirroredKeys.Add(KeyHandle)
50   Если (KeyAttribute.HasArriveTangent() && KeyAttribute.HasLeaveTangent())
52     Вызывает OutTangents.Add({ KeyAttribute.GetArriveTangent(), KeyAttribute.GetLeaveTangent() })
54   Иначе
54     Если (KeyAttribute.HasArriveTangent())
56       Вызывает OutTangents.Add({ KeyAttribute.GetArriveTangent(), 0.0 })
59   Объявляет — FKeyPosition KeyPosition;
60   Вызывает CurveModel->GetKeyPositions(TConstArrayView<FKeyHandle>(&KeyHandle, 1), TArrayView<FKeyPosition>(&KeyPosition, 1))
61   Вызывает OutHeights.Add(KeyPosition.OutputValue)
64 Вызывает OutInitialAttributes.SetNumUninitialized(OutMirroredKeys.Num())
65 Вызывает CurveModel->GetKeyAttributes(OutMirroredKeys, OutInitialAttributes)
67 Возвращает Result
```

<a id="sym-1021094"></a>

## UE::CurveEditor::FPositionMirrorSolver::FPositionMirrorSolver

Source/Editor/CurveEditor/Private/Misc/Mirror/PositionMirrorSolver.cpp, строка 11 · function

```
UE::CurveEditor::FPositionMirrorSolver::FPositionMirrorSolver(FCurveEditor & InCurveEditor,double InStartY,double InMiddlePointY)
```

AST · строки 11–15

```
12 Инициализирует — : CurveEditor(InCurveEditor) , StartY(InStartY) , MiddlePointY(InMiddlePointY)
15 Пустое тело функции.
```

<a id="sym-1021095"></a>

## UE::CurveEditor::FPositionMirrorSolver::AddKeyPositions

Source/Editor/CurveEditor/Private/Misc/Mirror/PositionMirrorSolver.cpp, строка 17 · function

```
bool UE::CurveEditor::FPositionMirrorSolver::AddKeyPositions(const FCurveModelID & InCurveId,TArray<FKeyHandle> InKeys,TArray<FKeyPosition> InPositions)
```

AST · строки 17–57

```
21 Объявляет — const bool bIsValid = !InKeys.IsEmpty() && (InKeys.Num() == InPositions.Num() || InPositions.IsEmpty());
22 Если (!bIsValid)
24   Возвращает false
27 Если (InPositions.IsEmpty())
29   Объявляет — const FCurveModel* CurveModel = CurveEditor.FindCurve(InCurveId);
30   Если (!CurveModel)
32     Возвращает false
34   Вызывает InPositions.SetNumUninitialized(InKeys.Num())
35   Вызывает CurveModel->GetKeyPositions(InKeys, InPositions)
38 Объявляет — TArray<double> Heights;
39 Вызывает Algo::Transform(InPositions, Heights, [](const FKeyPosition& InKeyPosition){ return InKeyPosition.OutputValue; })
41 Объявляет — TArray<double> HeightsRelativeToMiddlePoint = Heights;
42 Перебор — for (double& Height : HeightsRelativeToMiddlePoint)
46   Обновляет Height операцией -= с MiddlePointY
49 Вызывает AllCurveData.Add( InCurveId, FCachedCurveData( TUniformMirrorSolver<double>(StartY, MiddlePointY, MoveTemp(HeightsRelativeToMiddlePoint), MoveTemp(Heights), MiddlePointY), MoveTemp(InKeys), MoveTemp(InPositions) ) )
56 Возвращает true
```

<a id="sym-1021096"></a>

## UE::CurveEditor::FPositionMirrorSolver::AddKeyPositions::__anon3d5352210102

Source/Editor/CurveEditor/Private/Misc/Mirror/PositionMirrorSolver.cpp, строка 39 · function

```
UE::CurveEditor::FPositionMirrorSolver::AddKeyPositions::__anon3d5352210102(const FKeyPosition& InKeyPosition)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает InKeyPosition.OutputValue
```

<a id="sym-1021097"></a>

## UE::CurveEditor::FPositionMirrorSolver::OnMoveEdge

Source/Editor/CurveEditor/Private/Misc/Mirror/PositionMirrorSolver.cpp, строка 59 · function

```
void UE::CurveEditor::FPositionMirrorSolver::OnMoveEdge(double InDraggedEdgeHeight)
```

AST · строки 59–78

```
61 Перебор — for (TPair<FCurveModelID, FCachedCurveData>& TangentDataPair : AllCurveData)
63   Объявляет — FCurveModel* CurveModel = CurveEditor.FindCurve(TangentDataPair.Key);
64   Если (!CurveModel)
66     Переходит к следующей итерации — continue;
69   Объявляет — FCachedCurveData& CurveData = TangentDataPair.Value;
70   Вызывает CurveData.TangentSolver.ComputeMirroringParallel(InDraggedEdgeHeight, [this, &CurveData](int32 KeyIndex, double NewValue) { FKeyPosition& Position = CurveData.PositionsToSet[KeyIndex]; Position.OutputValue = NewValue; })
76   Вызывает CurveModel->SetKeyPositions(CurveData.KeyHandles, CurveData.PositionsToSet)
```

<a id="sym-1021098"></a>

## UE::CurveEditor::FPositionMirrorSolver::OnMoveEdge::__anon3d5352210202

Source/Editor/CurveEditor/Private/Misc/Mirror/PositionMirrorSolver.cpp, строка 71 · function

```
UE::CurveEditor::FPositionMirrorSolver::OnMoveEdge::__anon3d5352210202(int32 KeyIndex, double NewValue)
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [this, &CurveData]
72 Объявляет — FKeyPosition& Position = CurveData.PositionsToSet[KeyIndex];
73 Записывает в Position.OutputValue значение NewValue
```

<a id="sym-1021099"></a>

## UE::CurveEditor::TangentFlattenDetail::FilterByMirrorableTangents

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSelectionFlattener.cpp, строка 12 · function

```
void UE::CurveEditor::TangentFlattenDetail::FilterByMirrorableTangents(const TConstArrayView<FKeyHandle> KeysInCurves,const FCurveModelID & InCurveId,FCurveEditor & InCurveEditor,TArray<FKeyHandle> & OutMirroredKeys,TArray<FKeyAttributes> & OutInitialAttributes,TArray<FVector2D> & OutTangents,TArray<double> & OutHeights)
```

AST · строки 12–65

```
17 Объявляет — const FCurveModel* CurveModel = InCurveEditor.FindCurve(InCurveId);
18 Если (!ensure(CurveModel))
20   Завершает вызов без значения
23 Объявляет — const int32 NumKeys = KeysInCurves.Num();
24 Вызывает OutMirroredKeys.Reserve(NumKeys)
25 Вызывает OutTangents.Reserve(NumKeys)
26 Вызывает OutHeights.Reserve(NumKeys)
28 Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
30   Объявляет — const FKeyHandle& KeyHandle = KeysInCurves[Index];
31   Если (!CurveModel)
33     Переходит к следующей итерации — continue;
36   Объявляет — FKeyAttributes KeyAttribute;
37   Вызывает CurveModel->GetKeyAttributesExcludingAutoComputed( TConstArrayView<FKeyHandle>(&KeyHandle, 1), TArrayView<FKeyAttributes>(&KeyAttribute, 1) )
41   Объявляет — const bool bHasValidMode = KeyAttribute.HasTangentMode() && (KeyAttribute.GetTangentMode() == RCTM_User || KeyAttribute.GetTangentMode() == RCTM_Break);
43   Если (!bHasValidMode)
45     Переходит к следующей итерации — continue;
48   Вызывает OutMirroredKeys.Add(KeyHandle)
49   Если (KeyAttribute.HasArriveTangent() && KeyAttribute.HasLeaveTangent())
51     Вызывает OutTangents.Add({ KeyAttribute.GetArriveTangent(), KeyAttribute.GetLeaveTangent() })
53   Иначе
53     Если (KeyAttribute.HasArriveTangent())
55       Вызывает OutTangents.Add({ KeyAttribute.GetArriveTangent(), 0.0 })
58   Объявляет — FKeyPosition KeyPosition;
59   Вызывает CurveModel->GetKeyPositions(TConstArrayView<FKeyHandle>(&KeyHandle, 1), TArrayView<FKeyPosition>(&KeyPosition, 1))
60   Вызывает OutHeights.Add(KeyPosition.OutputValue)
63 Вызывает OutInitialAttributes.SetNumUninitialized(OutMirroredKeys.Num())
64 Вызывает CurveModel->GetKeyAttributes(OutMirroredKeys, OutInitialAttributes)
```

<a id="sym-1021100"></a>

## UE::CurveEditor::FTangentSelectionFlattener::ResetFromSelection

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSelectionFlattener.cpp, строка 68 · function

```
bool UE::CurveEditor::FTangentSelectionFlattener::ResetFromSelection(const FCurveEditor & InCurveEditor)
```

AST · строки 68–76

```
70 Вызывает CachedCurveData.Empty(CachedCurveData.Num())
71 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InCurveEditor.GetSelection().GetAll())
73   Вызывает AddTangents(InCurveEditor, Pair.Key, Pair.Value.AsArray())
75 Возвращает !CachedCurveData.IsEmpty()
```

<a id="sym-1021101"></a>

## UE::CurveEditor::FTangentSelectionFlattener::AddTangents

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSelectionFlattener.cpp, строка 78 · function

```
bool UE::CurveEditor::FTangentSelectionFlattener::AddTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

AST · строки 78–104

```
80 Объявляет — const FCurveModel* CurveModel = InCurveEditor.FindCurve(InCurveId);
81 Если (!CurveModel)
83   Возвращает false
86 Объявляет — FMirrorableTangentInfo TangentInfo = FilterMirrorableTangents(InCurveEditor, InCurveId, InKeys);
87 Если (!TangentInfo)
89   Возвращает false
92 Объявляет — const auto[Min, Max] = FindMinMaxHeight(TangentInfo.MirrorableKeys, *CurveModel);
93 Объявляет — const double SelectionHeight = Max - Min;
94 Если (FMath::IsNearlyZero(SelectionHeight))
96   Возвращает false
101 Объявляет — constexpr double MidpointEdgeHeight = 0;
102 Вызывает CachedCurveData.Add(InCurveId, FCurveTangentMirrorData(MoveTemp(TangentInfo), SelectionHeight, MidpointEdgeHeight))
103 Возвращает true
```

<a id="sym-1021102"></a>

## UE::CurveEditor::FTangentSelectionFlattener::ComputeMirroringParallel

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSelectionFlattener.cpp, строка 106 · function

```
void UE::CurveEditor::FTangentSelectionFlattener::ComputeMirroringParallel(const FCurveEditor & InCurveEditor,bool bTopHasCrossedBottomEdge)
```

AST · строки 106–125

```
109 Объявляет — const double Sign = bTopHasCrossedBottomEdge ? -1 : 1;
111 Перебор — for (TPair<FCurveModelID, FCurveTangentMirrorData>& Pair : CachedCurveData)
113   Объявляет — FCurveModel* CurveModel = InCurveEditor.FindCurve(Pair.Key);
114   Если (!CurveModel)
116     Переходит к следующей итерации — continue;
119   Объявляет — FCurveTangentMirrorData& CurveData = Pair.Value;
121   Объявляет — const auto[Min, Max] = FindMinMaxHeight(CurveData.KeyHandles, *CurveModel);
122   Объявляет — const double SelectionHeight = Max - Min;
123   Вызывает RecomputeMirroringParallel(InCurveEditor, Pair.Key, CurveData, SelectionHeight * Sign)
```

<a id="sym-1021103"></a>

## UE::CurveEditor::TangentFlattenDetail::AnalyzeKey

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 12 · function

```
FKeyNeighborData UE::CurveEditor::TangentFlattenDetail::AnalyzeKey(const FKeyHandle & InKey,const FCurveModel & InCurveModel)
```

AST · строки 12–40

```
14 Объявляет — TOptional<FKeyHandle> Before, After;
15 Вызывает InCurveModel.GetNeighboringKeys(InKey, Before, After)
17 Объявляет — TArray<FKeyHandle, TInlineAllocator<3>> Keys;
18 Объявляет — TArray<FKeyPosition, TInlineAllocator<3>> Positions;
19 Если (Before)
21   Вызывает Keys.Add(*Before)
23 Если (After)
25   Вызывает Keys.Add(*After)
27 Вызывает Keys.Add(InKey)
28 Вызывает Positions.SetNumUninitialized(Keys.Num())
29 Вызывает InCurveModel.GetKeyPositions(Keys, Positions)
31 Объявляет — const int32 BeforeIndex = Before ? 0 : INDEX_NONE;
32 Объявляет — const int32 AfterIndex = BeforeIndex + 1;
33 Объявляет — const int32 CurrentIndex = Keys.Num() - 1;
34 Возвращает FKeyNeighborData { Positions[CurrentIndex].OutputValue, Before ? Positions[BeforeIndex].OutputValue : TOptional<double>{}, After ? Positions[AfterIndex].OutputValue : TOptional<double>{}, }
```

<a id="sym-1021104"></a>

## UE::CurveEditor::TangentFlattenDetail::GetInitialAnchorSide

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 43 · function

```
TOptional<ESide> UE::CurveEditor::TangentFlattenDetail::GetInitialAnchorSide(const FKeyNeighborData & InData)
```

AST · строки 43–48

```
45 Возвращает InData.LeftKeyHeight ? ESide::Left : InData.RightKeyHeight ? ESide::Right : TOptional<ESide>{}
```

<a id="sym-1021105"></a>

## UE::CurveEditor::TangentFlattenDetail::Opposite

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 50 · function

```
ESide UE::CurveEditor::TangentFlattenDetail::Opposite(ESide InSide)
```

AST · строки 50–50

```
50 Возвращает InSide == ESide::Left ? ESide::Right : ESide::Left
```

<a id="sym-1021106"></a>

## UE::CurveEditor::TangentFlattenDetail::FindMinDistance

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 52 · function

```
TOptional<FCurveBounds> UE::CurveEditor::TangentFlattenDetail::FindMinDistance(const FKeyNeighborData & InData,ESide InSide,const FKeyHandle & InKey,const FCurveModel & InCurveModel)
```

AST · строки 52–67

```
56 Объявляет — const TOptional<double> HeightToUse = InData.Choose(InSide);
57 Если (!HeightToUse)
59   Возвращает {}
62 Объявляет — FKeyPosition CurrentKeyPosition{};
63 Вызывает InCurveModel.GetKeyPositions({ InKey } , MakeArrayView(&CurrentKeyPosition, 1))
65 Объявляет — const double CurrentY = CurrentKeyPosition.OutputValue;
66 Возвращает FCurveBounds{ FMath::Min(CurrentY, *HeightToUse), FMath::Max(CurrentY, *HeightToUse) }
```

<a id="sym-1021107"></a>

## UE::CurveEditor::TangentFlattenDetail::FindDistanceToPointButDefaultToOtherPoint

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 69 · function

```
FCurveBounds UE::CurveEditor::TangentFlattenDetail::FindDistanceToPointButDefaultToOtherPoint(const FKeyNeighborData & InData,ESide InPreferredSide,const FKeyHandle & InKey,const FCurveModel & InCurveModel)
```

AST · строки 69–82

```
73 Если (const TOptional<FCurveBounds> LeftBounds = FindMinDistance(InData, InPreferredSide, InKey, InCurveModel))
75   Возвращает *LeftBounds
77 Если (const TOptional<FCurveBounds> RightBounds = FindMinDistance(InData, Opposite(InPreferredSide), InKey, InCurveModel))
79   Возвращает *RightBounds
81 Возвращает {}
```

<a id="sym-1021108"></a>

## UE::CurveEditor::TangentFlattenDetail::HasCenterFlipped

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 85 · function

```
bool UE::CurveEditor::TangentFlattenDetail::HasCenterFlipped(const FKeyNeighborData & InData,ESide InSide,const FKeyHandle & InKey,const FCurveModel & InCurveModel)
```

AST · строки 85–101

```
87 Объявляет — const TOptional<double> HeightToUse = InData.Choose(InSide);
88 Если (!HeightToUse)
90   Возвращает false
93 Объявляет — FKeyPosition CurrentKeyPosition{};
94 Вызывает InCurveModel.GetKeyPositions({ InKey } , MakeArrayView(&CurrentKeyPosition, 1))
96 Объявляет — const double CurrentCenterHeight = CurrentKeyPosition.OutputValue;
97 Объявляет — const bool bCenterWasInitiallyAbove = InData.CenterInitialHeight >= *HeightToUse;
98 Объявляет — const bool bHasFlipped = (bCenterWasInitiallyAbove && CurrentCenterHeight < *HeightToUse) || (!bCenterWasInitiallyAbove && CurrentCenterHeight > *HeightToUse);
100 Возвращает bHasFlipped
```

<a id="sym-1021109"></a>

## UE::CurveEditor::TangentFlattenDetail::ComputeDistanceToNeighbor

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 103 · function

```
FCurveBounds UE::CurveEditor::TangentFlattenDetail::ComputeDistanceToNeighbor(const FKeyNeighborData & InNeighbourData,const FKeyHandle & InKey,const FCurveModel & InCurveModel,ESide InAnchorPoint)
```

AST · строки 103–120

```
107 Объявляет — TOptional<FKeyHandle> Before, After;
108 Вызывает InCurveModel.GetNeighboringKeys(InKey, Before, After)
109 Объявляет — const TOptional<double> NeighbourHeight = InNeighbourData.Choose(InAnchorPoint);
110 Если (!NeighbourHeight)
112   Возвращает FCurveBounds{}
115 Объявляет — FKeyPosition CurrentPosition;
116 Вызывает InCurveModel.GetKeyPositions({ InKey }, MakeArrayView(&CurrentPosition, 1))
118 Объявляет — const double CurrentY = CurrentPosition.OutputValue;
119 Возвращает FCurveBounds{ FMath::Min(CurrentY, *NeighbourHeight), FMath::Max(CurrentY, *NeighbourHeight) }
```

<a id="sym-1021110"></a>

## UE::CurveEditor::TangentFlattenDetail::ComputeDeltaEdgeMovementForSingleKey

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 122 · function

```
TOptional<double> UE::CurveEditor::TangentFlattenDetail::ComputeDeltaEdgeMovementForSingleKey(const FSingleKeyMirrorData & InMirrorData,const FCurveModel & InCurveModel,ESide InKeyToMirrorTo,ESide InAnchorPoint)
```

AST · строки 122–161

```
128 Объявляет — const TOptional<double> TargetHeight = InMirrorData.NeighborData.Choose(InKeyToMirrorTo);
129 Если (!TargetHeight)
131   Возвращает {}
134 Объявляет — const TOptional<FCurveBounds> CurveBounds = ComputeDistanceToNeighbor(InMirrorData.NeighborData, InMirrorData.GetKeyHandle(), InCurveModel, InAnchorPoint);
135 Если (!ensure(CurveBounds))
137   Возвращает {}
140 Объявляет — const double DeltaEdge = CurveBounds->Delta();
142 Если (InKeyToMirrorTo == InAnchorPoint)
145   Возвращает DeltaEdge
149 Объявляет — const double InitialEdgeDistance = InMirrorData.InitialDistanceToAnchorPoint;
150 Объявляет — const double AbsoluteMoved = FMath::Abs(DeltaEdge - InitialEdgeDistance);
152 Объявляет — const double DeltaHeight = FMath::Abs(InMirrorData.NeighborData.CenterInitialHeight - *TargetHeight);
153 Если (FMath::IsNearlyZero(DeltaHeight))
155   Возвращает {}
158 Объявляет — const double MovedRelativeToRight = AbsoluteMoved / DeltaHeight;
159 Объявляет — const double MovedAbsToLeft = InitialEdgeDistance - MovedRelativeToRight * InitialEdgeDistance;
160 Возвращает MovedAbsToLeft
```

<a id="sym-1021111"></a>

## UE::CurveEditor::FTangentSingleKeyFlattener::ResetFromSelection

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 164 · function

```
bool UE::CurveEditor::FTangentSingleKeyFlattener::ResetFromSelection(const FCurveEditor & InCurveEditor)
```

AST · строки 164–172

```
166 Вызывает CachedCurveData.Empty(CachedCurveData.Num())
167 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InCurveEditor.GetSelection().GetAll())
169   Вызывает AddTangents(InCurveEditor, Pair.Key, Pair.Value.AsArray())
171 Возвращает !CachedCurveData.IsEmpty()
```

<a id="sym-1021112"></a>

## UE::CurveEditor::FTangentSingleKeyFlattener::AddTangents

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 174 · function

```
bool UE::CurveEditor::FTangentSingleKeyFlattener::AddTangents(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

AST · строки 174–210

```
176 Объявляет — const FCurveModel* CurveModel = InCurveEditor.FindCurve(InCurveId);
177 Если (!CurveModel)
179   Возвращает false
182 Объявляет — FMirrorableTangentInfo TangentInfo = FilterMirrorableTangents(InCurveEditor, InCurveId, InKeys);
183 Если (TangentInfo.MirrorableKeys.Num() != 1)
185   Возвращает false
188 Объявляет — const FKeyNeighborData KeyData = TangentFlattenDetail::AnalyzeKey(TangentInfo.MirrorableKeys[0], *CurveModel);
189 Объявляет — const TOptional<ESide> InitialAnchorPoint = TangentFlattenDetail::GetInitialAnchorSide(KeyData);
190 Если (!InitialAnchorPoint)
192   Возвращает false
195 Объявляет — const FKeyHandle CenterKey = InKeys[0];
196 Объявляет — const auto[Min, Max] = TangentFlattenDetail::FindDistanceToPointButDefaultToOtherPoint(KeyData, *InitialAnchorPoint, CenterKey, *CurveModel);
197 Объявляет — const double DistanceToAnchorPoint = Max - Min;
198 Если (FMath::IsNearlyZero(DistanceToAnchorPoint))
200   Возвращает false
206 Объявляет — constexpr double MidpointEdgeHeight = 0;
207 Объявляет — FCurveTangentMirrorData MirrorData(MoveTemp(TangentInfo), DistanceToAnchorPoint, MidpointEdgeHeight);
208 Вызывает CachedCurveData.Add(InCurveId, FSingleKeyMirrorData(CenterKey, KeyData, MoveTemp(MirrorData), *InitialAnchorPoint, DistanceToAnchorPoint))
209 Возвращает true
```

<a id="sym-1021113"></a>

## UE::CurveEditor::FTangentSingleKeyFlattener::ComputeMirroringParallel

Source/Editor/CurveEditor/Private/Misc/Mirror/TangentSingleKeyFlattener.cpp, строка 212 · function

```
void UE::CurveEditor::FTangentSingleKeyFlattener::ComputeMirroringParallel(const FCurveEditor & InCurveEditor,ESide InKeyToMirrorTo)
```

AST · строки 212–238

```
214 Перебор — for (TPair<FCurveModelID, FSingleKeyMirrorData>& Pair : CachedCurveData)
216   Объявляет — FCurveModel* CurveModel = InCurveEditor.FindCurve(Pair.Key);
217   Если (!CurveModel)
219     Переходит к следующей итерации — continue;
222   Объявляет — FSingleKeyMirrorData& MirrorData = Pair.Value;
225   Объявляет — const bool bFlip = TangentFlattenDetail::HasCenterFlipped(MirrorData.NeighborData, InKeyToMirrorTo, MirrorData.GetKeyHandle(), *CurveModel);
226   Объявляет — const double Sign = InKeyToMirrorTo == ESide::Right // Not quite sure why this is needed... need to investigate. Probably correct but cannot derive it right now. ? 1 : bFlip ? -1 : 1;
230   Объявляет — const TOptional<double> BlendHeight = TangentFlattenDetail::ComputeDeltaEdgeMovementForSingleKey( MirrorData, *CurveModel, InKeyToMirrorTo, MirrorData.AnchorKeySide );
233   Если (BlendHeight)
235     Вызывает RecomputeMirroringParallel(InCurveEditor, Pair.Key, MirrorData.TangentMirrorData, *BlendHeight * Sign)
```

<a id="sym-1021114"></a>

## UE::CurveEditor::CanSmartSnapSelection

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 13 · function

```
bool UE::CurveEditor::CanSmartSnapSelection(const FCurveEditorSelection & InSelection)
```

AST · строки 13–23

```
15 Возвращает Algo::AnyOf(InSelection.GetAll(), [](const TPair<FCurveModelID, FKeyHandleSet>& Pair) { const FKeyHandleSet& KeySelection = Pair.Value; return Algo::AnyOf(KeySelection.AsArray(), [&KeySelection](const FKeyHandle& InHandle) { return KeySelection.PointType(InHandle) == ECurvePointType::Key; }); })
```

<a id="sym-1021115"></a>

## UE::CurveEditor::CanSmartSnapSelection::__anon847710450102

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 16 · function

```
UE::CurveEditor::CanSmartSnapSelection::__anon847710450102(const TPair<FCurveModelID, FKeyHandleSet>& Pair)
```

Лямбда AST · строки 16–22

```
15 Захват лямбды — []
17 Объявляет — const FKeyHandleSet& KeySelection = Pair.Value;
18 Возвращает Algo::AnyOf(KeySelection.AsArray(), [&KeySelection](const FKeyHandle& InHandle) { return KeySelection.PointType(InHandle) == ECurvePointType::Key; })
```

<a id="sym-1021116"></a>

## UE::CurveEditor::CanSmartSnapSelection::__anon847710450102::__anon847710450202

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 19 · function

```
UE::CurveEditor::CanSmartSnapSelection::__anon847710450102::__anon847710450202(const FKeyHandle& InHandle)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [&KeySelection]
20 Возвращает KeySelection.PointType(InHandle) == ECurvePointType::Key
```

<a id="sym-1021117"></a>

## UE::CurveEditor::SmartSnapDetail::ReturnOnlyKeys

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 27 · function

```
TArray<FKeyHandle> UE::CurveEditor::SmartSnapDetail::ReturnOnlyKeys(const FKeyHandleSet & InSelection)
```

AST · строки 27–39

```
29 Объявляет — TArray<FKeyHandle> Result;
30 Вызывает Result.Reserve(InSelection.Num())
31 Перебор — for (const FKeyHandle& KeyHandle : InSelection.AsArray())
33   Если (InSelection.PointType(KeyHandle) == ECurvePointType::Key)
35     Вызывает Result.Add(KeyHandle)
38 Возвращает Result
```

<a id="sym-1021118"></a>

## UE::CurveEditor::SmartSnapDetail::GetCurveEditorFrameRate

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 41 · function

```
FFrameRate UE::CurveEditor::SmartSnapDetail::GetCurveEditorFrameRate(const FCurveEditor & InCurveEditor)
```

AST · строки 41–45

```
43 Объявляет — const TSharedPtr<ITimeSliderController> Controller = InCurveEditor.GetTimeSliderController();
44 Возвращает Controller ? Controller->GetDisplayRate() : FFrameRate{}
```

<a id="sym-1021119"></a>

## UE::CurveEditor::EnumerateSmartSnappableKeys

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 48 · function

```
void UE::CurveEditor::EnumerateSmartSnappableKeys(const FCurveEditor & InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect,const TFunctionRef<void (const FCurveModelID & CurveModelId,FCurveModel & CurveModel,const FSmartSnapResult & SnapResult)> & InProcessSmartSnapping)
```

AST · строки 48–90

```
55 Объявляет — const FFrameRate FrameRate = SmartSnapDetail::GetCurveEditorFrameRate(InCurveEditor);
56 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InKeysToOperateOn)
58   Объявляет — FCurveModel* CurveModel = InCurveEditor.FindCurve(Pair.Key);
59   Если (!CurveModel)
61     Переходит к следующей итерации — continue;
65   Объявляет — const FKeyHandleSet& KeySelection = Pair.Value;
66   Объявляет — const bool bSelectionContainsOnlyKeys = Algo::AllOf(KeySelection.AsArray(), [&KeySelection](const FKeyHandle& InHandle) { return KeySelection.PointType(InHandle) == ECurvePointType::Key; });
71   Объявляет — const TArray<FKeyHandle> FilteredKeys = bSelectionContainsOnlyKeys ? TArray<FKeyHandle>{} : SmartSnapDetail::ReturnOnlyKeys(KeySelection);
72   Объявляет — const TConstArrayView<FKeyHandle> Keys = bSelectionContainsOnlyKeys ? KeySelection.AsArray() : FilteredKeys;
73   Объявляет — const int32 NumKeys = Keys.Num();
74   Если (NumKeys == 0)
76     Переходит к следующей итерации — continue;
79   Объявляет — TArray<FKeyPosition> Positions;
80   Вызывает Positions.SetNumUninitialized(NumKeys)
81   Вызывает CurveModel->GetKeyPositions(Keys, Positions)
83   Объявляет — const FSmartSnapResult SnappingResult = ComputeSmartSnap(*CurveModel, Keys, Positions, FrameRate);
84   Перебор — for (const FKeyHandle& InHandle : SnappingResult.UpdatedKeys)
86     Вызывает OutKeysToSelect.FindOrAdd(Pair.Key).Add(InHandle, ECurvePointType::Key)
88   Вызывает InProcessSmartSnapping(Pair.Key, *CurveModel, SnappingResult)
```

<a id="sym-1021120"></a>

## UE::CurveEditor::EnumerateSmartSnappableKeys::__anon847710450302

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 67 · function

```
UE::CurveEditor::EnumerateSmartSnappableKeys::__anon847710450302(const FKeyHandle& InHandle)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&KeySelection]
68 Возвращает KeySelection.PointType(InHandle) == ECurvePointType::Key
```

<a id="sym-1021121"></a>

## UE::CurveEditor::SmartSnapDetail::ComputeClosestFrames

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 100 · function

```
TMap<FFrameNumber,FFrameData> UE::CurveEditor::SmartSnapDetail::ComputeClosestFrames(TConstArrayView<FKeyHandle> InHandles,TConstArrayView<FKeyPosition> InPositions,const FFrameRate & InFrameRate)
```

AST · строки 100–127

```
104 Объявляет — TMap<FFrameNumber, FFrameData> FrameToData;
105 Цикл — for (int32 Index = 0; Index < InHandles.Num(); ++Index)
107   Объявляет — const FKeyHandle& KeyHandle = InHandles[Index];
108   Объявляет — const FFrameTime SubFrame = InFrameRate.AsFrameTime(InPositions[Index].InputValue);
109   Объявляет — const FFrameTime FrameNumber = SubFrame.RoundToFrame();
111   Объявляет — const FFrameTime AbsDistToFrame = FMath::Max(SubFrame, FrameNumber) - FMath::Min(SubFrame, FrameNumber);
112   Объявляет — FFrameData& FrameData = FrameToData.FindOrAdd(FrameNumber.FrameNumber, FFrameData{ KeyHandle, AbsDistToFrame });
113   Объявляет — const bool bIsFirstKeyOnFrame = FrameData.ClosestHandle == KeyHandle;
114   Если (bIsFirstKeyOnFrame)
116     Переходит к следующей итерации — continue;
119   Объявляет — const bool bIsCloserToFrame = AbsDistToFrame < FrameData.AbsDistToFrame;
120   Если (bIsCloserToFrame)
122     Записывает в FrameData.ClosestHandle значение KeyHandle
123     Записывает в FrameData.AbsDistToFrame значение AbsDistToFrame
126 Возвращает FrameToData
```

<a id="sym-1021122"></a>

## UE::CurveEditor::SmartSnapDetail::MoveKeysOntoFrames

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 128 · function

```
FSmartSnapResult UE::CurveEditor::SmartSnapDetail::MoveKeysOntoFrames(const FCurveModel & InModel,const TMap<FFrameNumber,FFrameData> & FrameToData,const FFrameRate & InFrameRate)
```

AST · строки 128–145

```
132 Объявляет — FSmartSnapResult Result;
133 Перебор — for (const TPair<FFrameNumber, FFrameData>& Frame : FrameToData)
135   Объявляет — const FKeyHandle& KeyHandle = Frame.Value.ClosestHandle;
136   Объявляет — const FFrameTime FrameNumber = Frame.Key;
138   Объявляет — FKeyPosition Position;
139   Записывает в Position.InputValue значение InFrameRate.AsSeconds(FrameNumber)
140   Вызывает InModel.Evaluate(Position.InputValue, Position.OutputValue)
141   Вызывает Result.NewPositions.Add(Position)
142   Вызывает Result.UpdatedKeys.Add(KeyHandle)
144 Возвращает Result
```

<a id="sym-1021123"></a>

## UE::CurveEditor::ComputeSmartSnap

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 148 · function

```
FSmartSnapResult UE::CurveEditor::ComputeSmartSnap(const FCurveModel & InModel,TConstArrayView<FKeyHandle> InHandles,TConstArrayView<FKeyPosition> InPositions,const FFrameRate & InFrameRate)
```

AST · строки 148–178

```
152 Вызывает check(InHandles.Num() == InPositions.Num())
157 Объявляет — const TMap<FFrameNumber, SmartSnapDetail::FFrameData> FrameToData = SmartSnapDetail::ComputeClosestFrames(InHandles, InPositions, InFrameRate);
159 Объявляет — FSmartSnapResult Result = MoveKeysOntoFrames(InModel, FrameToData, InFrameRate);
162 Объявляет — const int32 NumToRemove = InHandles.Num() - Result.NewPositions.Num();
163 Если (!NumToRemove)
165   Возвращает Result
168 Вызывает Result.RemovedKeys.Reserve(NumToRemove)
169 Перебор — for (const FKeyHandle& Handle : InHandles)
171   Если (!Result.UpdatedKeys.Contains(Handle))
173     Вызывает Result.RemovedKeys.Add(Handle)
177 Возвращает Result
```

<a id="sym-1021124"></a>

## UE::CurveEditor::ApplySmartSnap

Source/Editor/CurveEditor/Private/Misc/SmartSnap.cpp, строка 180 · function

```
void UE::CurveEditor::ApplySmartSnap(FCurveModel & InModel,const FSmartSnapResult & InSmartSnap,double InCurrentTime)
```

AST · строки 180–184

```
182 Вызывает InModel.RemoveKeys(InSmartSnap.RemovedKeys, InCurrentTime)
183 Вызывает InModel.SetKeyPositions(InSmartSnap.UpdatedKeys, InSmartSnap.NewPositions)
```

<a id="sym-1021125"></a>

## UE::CurveEditor::CanSmartSnapSelection

Source/Editor/CurveEditor/Private/Misc/SmartSnap.h, строка 20 · prototype

```
bool UE::CurveEditor::CanSmartSnapSelection(const FCurveEditorSelection & InSelection)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021114)

Комментарий исходника

```
@return Whether the selection contains keys that can be snapped.
```

<a id="sym-1021126"></a>

## UE::CurveEditor::EnumerateSmartSnappableKeys

Source/Editor/CurveEditor/Private/Misc/SmartSnap.h, строка 30 · prototype

```
void UE::CurveEditor::EnumerateSmartSnappableKeys(const FCurveEditor & InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect,const TFunctionRef<void (const FCurveModelID & CurveModelId,FCurveModel & CurveModel,const FSmartSnapResult & SnapResult)> & InProcessSmartSnapping)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021119)

Комментарий исходника

```
Calls InProcessSmartSnapping for each curve on which smart snapping can be performed.
```

<a id="sym-1021127"></a>

## UE::CurveEditor::ComputeSmartSnap

Source/Editor/CurveEditor/Private/Misc/SmartSnap.h, строка 38 · prototype

```
FSmartSnapResult UE::CurveEditor::ComputeSmartSnap(const FCurveModel & InModel,TConstArrayView<FKeyHandle> InHandles,TConstArrayView<FKeyPosition> InPositions,const FFrameRate & InFrameRate)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021123)

Комментарий исходника

```
Computes how to modify the curve model: Tries to snap keys to the closest whole frame placing the key on the intersection of curve and an imaginary vertical frame.
```

<a id="sym-1021128"></a>

## UE::CurveEditor::ApplySmartSnap

Source/Editor/CurveEditor/Private/Misc/SmartSnap.h, строка 43 · prototype

```
void UE::CurveEditor::ApplySmartSnap(FCurveModel & InModel,const FSmartSnapResult & InSmartSnap,double CurrentTime=0.0)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021124)

Комментарий исходника

```
Applies the computed smart snapping to InModel.
```

<a id="sym-1021129"></a>

## UE::CurveEditor::FCurveEditorCommandChange::HasExpired

Source/Editor/CurveEditor/Private/Modification/CurveEditorCommandChange.cpp, строка 10 · function

```
bool UE::CurveEditor::FCurveEditorCommandChange::HasExpired(UObject * InObject) const
```

AST · строки 10–13

```
12 Возвращает !GetCurveEditor().IsValid()
```

<a id="sym-1021130"></a>

## UE::CurveEditor::FCurveEditorCommandChange::ToString

Source/Editor/CurveEditor/Private/Modification/CurveEditorCommandChange.cpp, строка 15 · function

```
FString UE::CurveEditor::FCurveEditorCommandChange::ToString() const
```

Возвращает результат TEXT с аргументами "FCurveEditorCommandChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TEXT("FCurveEditorCommandChange")
```

<a id="sym-1021131"></a>

## UE::CurveEditor::FCurveEditorCommandChange::GetCurveEditor

Source/Editor/CurveEditor/Private/Modification/CurveEditorCommandChange.cpp, строка 20 · function

```
TSharedPtr<FCurveEditor> UE::CurveEditor::FCurveEditorCommandChange::GetCurveEditor() const
```

Возвращает результат WeakCurveEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает WeakCurveEditor.Pin()
```

<a id="sym-1021132"></a>

## UE::CurveEditor::CurveAttributes::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/CurveAttributeChangeUtils.cpp, строка 10 · function

```
FCurveAttributeChangeData_PerCurve UE::CurveEditor::CurveAttributes::Diff(const FCurveAttributes & InOriginal,const FCurveAttributes & InTarget)
```

AST · строки 10–13

```
12 Возвращает FCurveAttributeChangeData_PerCurve{ InOriginal, InTarget }
```

<a id="sym-1021133"></a>

## UE::CurveEditor::CurveAttributes::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/CurveAttributeChangeUtils.cpp, строка 15 · function

```
void UE::CurveEditor::CurveAttributes::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FCurveAttributeChangeData & InDeltaChange)
```

AST · строки 15–24

```
17 Перебор — for (const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& Pair : InCurves)
19   Если (const FCurveAttributeChangeData_PerCurve* Change = InDeltaChange.ChangeData.Find(Pair.Key))
21     Вызывает Pair.Value->SetCurveAttributes(Change->AfterChange)
```

<a id="sym-1021134"></a>

## UE::CurveEditor::CurveAttributes::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/CurveAttributeChangeUtils.cpp, строка 26 · function

```
void UE::CurveEditor::CurveAttributes::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FCurveAttributeChangeData & InDeltaChange)
```

AST · строки 26–35

```
28 Перебор — for (const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& Pair : InCurves)
30   Если (const FCurveAttributeChangeData_PerCurve* Change = InDeltaChange.ChangeData.Find(Pair.Key))
32     Вызывает Pair.Value->SetCurveAttributes(Change->BeforeChange)
```

<a id="sym-1021135"></a>

## UE::CurveEditor::CurveAttributes::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/CurveAttributeChangeUtils.h, строка 22 · prototype

```
FCurveAttributeChangeData_PerCurve UE::CurveEditor::CurveAttributes::Diff(const FCurveAttributes & InOriginal,const FCurveAttributes & InTarget)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021132)

Комментарий исходника

```
Computes the delta change to get from InOriginal to InTarget.

@param InOriginal The original curve attributes.
@param InTarget The new curve attributes.
```

<a id="sym-1021136"></a>

## UE::CurveEditor::CurveAttributes::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/CurveAttributeChangeUtils.h, строка 25 · prototype

```
void UE::CurveEditor::CurveAttributes::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FCurveAttributeChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021133)

Комментарий исходника

```
Applies InDeltaChange to InCurves (redo).
```

<a id="sym-1021137"></a>

## UE::CurveEditor::CurveAttributes::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/CurveAttributeChangeUtils.h, строка 27 · prototype

```
void UE::CurveEditor::CurveAttributes::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FCurveAttributeChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021134)

Комментарий исходника

```
Reverts InDeltaChange from InCurves (undo).
```

<a id="sym-1021138"></a>

## UE::CurveEditor::Private::HandleOp_MoveKeys

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 25 · function

```
void UE::CurveEditor::Private::HandleOp_MoveKeys(const ECurveChangeFlags Operations,const FCurveModel & CurveModel,const FCurveKeyData & SavedState,ISingleCurveChangeVisitor & InCurveChangeVisitor)
```

AST · строки 25–43

```
30 Если (!EnumHasAnyFlags(Operations, ECurveChangeFlags::MoveKeys) || !SavedState || !ensureAlways(SavedState.HasKeyPositions()))
32   Завершает вызов без значения
35 Объявляет — TArray<FKeyPosition> CurrentPositions;
36 Вызывает CurrentPositions.SetNum(SavedState.KeyHandles.Num())
37 Вызывает CurveModel.GetKeyPositions(SavedState.KeyHandles, CurrentPositions)
39 Если (FMoveKeysChangeData_PerCurve PerCurveData = MoveKeys::Diff(SavedState.KeyHandles, SavedState.KeyPositions, CurrentPositions))
41   Вызывает InCurveChangeVisitor.ProcessMoveKeys(MoveTemp(PerCurveData))
```

<a id="sym-1021139"></a>

## UE::CurveEditor::Private::HandleOp_AddedKeys

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 45 · function

```
void UE::CurveEditor::Private::HandleOp_AddedKeys(const ECurveChangeFlags Operations,const FCurveModel & CurveModel,const FCurveKeyData & SavedState,ISingleCurveChangeVisitor & InCurveChangeVisitor)
```

AST · строки 45–59

```
50 Если (!EnumHasAnyFlags(Operations, ECurveChangeFlags::AddKeys))
52   Завершает вызов без значения
55 Если (FCurveKeyData AddedKeys = KeyInsertion::Diff(SavedState.KeyHandles, CurveModel))
57   Вызывает InCurveChangeVisitor.ProcessAddKeys(MoveTemp(AddedKeys))
```

<a id="sym-1021140"></a>

## UE::CurveEditor::Private::ComputeRemovedKeys

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 61 · function

```
TOptional<FCurveKeyData> UE::CurveEditor::Private::ComputeRemovedKeys(const ECurveChangeFlags Operations,const FCurveModel & CurveModel,const FCurveKeyData & SavedState)
```

AST · строки 61–71

```
63 Если (!EnumHasAnyFlags(Operations, ECurveChangeFlags::RemoveKeys) || !SavedState || !ensureAlways(SavedState.HasKeyPositions()) || !ensureAlways(SavedState.HasKeyAttributes()))
66   Возвращает {}
69 Объявляет — FCurveKeyData Removed = KeyRemoval::Diff(SavedState.KeyHandles, SavedState.KeyPositions, SavedState.KeyAttributes, CurveModel);
70 Возвращает Removed ? Removed : TOptional<FCurveKeyData>()
```

<a id="sym-1021141"></a>

## UE::CurveEditor::Private::HandleOp_KeyAttributes

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 73 · function

```
void UE::CurveEditor::Private::HandleOp_KeyAttributes(const ECurveChangeFlags Operations,const FCurveModel & CurveModel,const FCurveKeyData & SavedState,ISingleCurveChangeVisitor & InCurveChangeVisitor)
```

AST · строки 73–91

```
78 Если (!EnumHasAnyFlags(Operations, ECurveChangeFlags::KeyAttributes) || !SavedState || !ensureAlways(SavedState.HasKeyAttributes()))
80   Завершает вызов без значения
83 Объявляет — TArray<FKeyAttributes> CurrentAttributes;
84 Вызывает CurrentAttributes.SetNum(SavedState.KeyHandles.Num())
85 Вызывает CurveModel.GetKeyAttributesExcludingAutoComputed(SavedState.KeyHandles, CurrentAttributes)
87 Если (FKeyAttributeChangeData_PerCurve PerCurveData = KeyAttributes::Diff(SavedState.KeyHandles, SavedState.KeyAttributes, CurrentAttributes))
89   Вызывает InCurveChangeVisitor.ProcessKeyAttributesChange(MoveTemp(PerCurveData))
```

<a id="sym-1021142"></a>

## UE::CurveEditor::Private::HandleOp_CurveAttributes

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 93 · function

```
void UE::CurveEditor::Private::HandleOp_CurveAttributes(const ECurveChangeFlags Operations,const FCurveModel & CurveModel,const FCurveDiffingData & SavedState,ISingleCurveChangeVisitor & InCurveChangeVisitor)
```

AST · строки 93–110

```
98 Если (!EnumHasAnyFlags(Operations, ECurveChangeFlags::CurveAttributes) || !SavedState || !ensureAlways(SavedState.HasCurveAttributes()))
100   Завершает вызов без значения
103 Объявляет — FCurveAttributes CurrentAttributes;
104 Вызывает CurveModel.GetCurveAttributes(CurrentAttributes)
106 Если (FCurveAttributeChangeData_PerCurve PerCurveData = CurveAttributes::Diff(*SavedState.CurveAttributes, CurrentAttributes))
108   Вызывает InCurveChangeVisitor.ProcessCurveAttributesChange(MoveTemp(PerCurveData))
```

<a id="sym-1021143"></a>

## UE::CurveEditor::Private::CleanseOfRemovedKeys

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 113 · function

```
FCurveKeyData UE::CurveEditor::Private::CleanseOfRemovedKeys(TConstArrayView<FKeyHandle> InRemovedKeys,const FCurveKeyData & InSavedState)
```

AST · строки 113–156

```
117 Вызывает SCOPED_CURVE_EDITOR_TRACE(CleanseRemovedKeys)
118 Объявляет — const int32 TargetNum = InSavedState.KeyHandles.Num() - InRemovedKeys.Num();
119 Если (TargetNum <= 0)
121   Возвращает {}
124 Объявляет — FCurveKeyData Result;
125 Вызывает Result.KeyHandles.Reserve(TargetNum)
126 Объявляет — const bool bDoAttributes = InSavedState.HasKeyAttributes();
127 Если (bDoAttributes)
129   Вызывает Result.KeyAttributes.Reserve(TargetNum)
131 Объявляет — const bool bDoPositions = InSavedState.HasKeyPositions();
132 Если (bDoPositions)
134   Вызывает Result.KeyPositions.Reserve(TargetNum)
137 Цикл — for (int32 Index = 0; Index < InSavedState.KeyHandles.Num() && Result.KeyHandles.Num() < TargetNum; ++Index)
139   Объявляет — const FKeyHandle KeyHandle = InSavedState.KeyHandles[Index];
140   Если (InRemovedKeys.Contains(KeyHandle))
142     Переходит к следующей итерации — continue;
145   Вызывает Result.KeyHandles.Add(KeyHandle)
146   Если (bDoAttributes)
148     Вызывает Result.KeyAttributes.Add(InSavedState.KeyAttributes[Index])
150   Если (bDoPositions)
152     Вызывает Result.KeyPositions.Add(InSavedState.KeyPositions[Index])
155 Возвращает Result
```

<a id="sym-1021144"></a>

## UE::CurveEditor::Private::CleanseStateIfKeysWereRemoved

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 159 · function

```
TOptional<FCurveKeyData> UE::CurveEditor::Private::CleanseStateIfKeysWereRemoved(const FCurveKeyData & InSavedState,const ECurveChangeFlags Operations,const TOptional<FCurveKeyData> & InComputedKeyRemovalData,const FCurveModel & CurveModel)
```

AST · строки 159–178

```
164 Если (InComputedKeyRemovalData)
166   Возвращает CleanseOfRemovedKeys(InComputedKeyRemovalData->KeyHandles, InSavedState)
171 Если (!EnumHasAnyFlags(Operations, ECurveChangeFlags::RemoveKeys))
173   Объявляет — const TArray<FKeyHandle> RemovedKeys = KeyRemoval::Diff(InSavedState.KeyHandles, CurveModel);
174   Возвращает CleanseOfRemovedKeys(RemovedKeys, InSavedState)
177 Возвращает {}
```

<a id="sym-1021145"></a>

## UE::CurveEditor::ComputeDiff

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 181 · function

```
FGenericCurveChangeData UE::CurveEditor::ComputeDiff(const FCurveEditor & InCurveEditor,const ECurveChangeFlags InOperations,const FCurvesSnapshot & InSnapshot)
```

AST · строки 181–186

```
183 Объявляет — FAllCurvesGenericChangeBuilder Builder(InCurveEditor);
184 Вызывает ProcessChanges(InCurveEditor, InOperations, InSnapshot, Builder)
185 Возвращает Builder.CurveChangeData
```

<a id="sym-1021146"></a>

## UE::CurveEditor::ProcessChanges

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 188 · function

```
void UE::CurveEditor::ProcessChanges(const FCurveEditor & InCurveEditor,const ECurveChangeFlags InOperations,const FCurvesSnapshot & InSnapshot,IMultiCurveChangeVisitor & InChangeVisitor)
```

AST с фрагментами · строки 188–246

```
193 Вызывает SCOPED_CURVE_EDITOR_TRACE(ComputeDiff)
195 Вызывает InChangeVisitor.PreProcessChanges()
196 Операция — ON_SCOPE_EXIT{ InChangeVisitor.PostProcessChanges(); }
198 Объявляет — FGenericCurveChangeData Change;
199 Перебор — for (const TPair<FCurveModelID, FCurveDiffingData>& StatePair : InSnapshot.CurveData)
201   Объявляет — const FCurveModelID& CurveId = StatePair.Key;
202   Объявляет — const FCurveDiffingData& SavedState = StatePair.Value;
203   Вызывает InChangeVisitor.ProcessChange(CurveId, [&InCurveEditor, InOperations, &CurveId, &SavedState] (ISingleCurveChangeVisitor& InSingleCurveChangeVisitor) { const FCurveModel* CurveModel = InCurveEditor.FindCurve(CurveId); if (!CurveModel) { return; } Private::HandleOp_CurveAttributes(InOperations, *CurveModel, SavedState, InSingleCurveChangeVisitor); Private::HandleOp_AddedKeys(InOperations, *CurveModel, SavedState, InSingleCurveChangeVisitor); // Compute removed keys before MoveKeys and KeyAttributes... TOptional<FCurveKeyData> RemovedKeys = Private::ComputeRemovedKeys(InOperations, *CurveModel, SavedState); // ... so we can reuse that info to tell MoveKeys and KeyAttributes to skip analyzing the keys that were removed. const TOptional<FCurveKeyData> StateMinusRemovedKeys = Private::CleanseStateIfKeysWereRemoved( SavedState, InOperations, RemovedKeys, *CurveModel ); if (RemovedKeys) { // Now that CleanseStateIfKeysWereRemoved has used RemovedKeys, we can MoveTemp it and pass it to the visitor. InSingleCurveChangeVisitor.ProcessRemoveKeys(MoveTemp(*RemovedKeys)); } if (StateMinusRemovedKeys) { // The operations should ignore the keys that were removed since that data is now irrelevant. // Not ignoring would cause them to report a change when there is none. // Example: If we didn't cleanse keys removed by the operation, HandleOp_MoveKeys would try to call GetKeyPositions on FKeyHandles // that were removed by the operation. // GetKeyPositions would return default-initialized FKeyPositions. It would then proceed to compare the default-initialized state // against the key value from before the change, and conclude that the keys removed by the operation were "moved" (false change). Private::HandleOp_MoveKeys(InOperations, *CurveModel, *StateMinusRemovedKeys, InSingleCurveChangeVisitor); Private::HandleOp_KeyAttributes(InOperations, *CurveModel, *StateMinusRemovedKeys, InSingleCurveChangeVisitor); } else { // Nothing was removed, so just pass in the same state Private::HandleOp_MoveKeys(InOperations, *CurveModel, SavedState, InSingleCurveChangeVisitor); Private::HandleOp_KeyAttributes(InOperations, *CurveModel, SavedState, InSingleCurveChangeVisitor); } })
```

<a id="sym-1021147"></a>

## UE::CurveEditor::ProcessChanges::__anonecaa78050102

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 205 · function

```
UE::CurveEditor::ProcessChanges::__anonecaa78050102(ISingleCurveChangeVisitor& InSingleCurveChangeVisitor)
```

Лямбда AST · строки 205–244

```
203 Захват лямбды — [&InCurveEditor, InOperations, &CurveId, &SavedState]
206 Объявляет — const FCurveModel* CurveModel = InCurveEditor.FindCurve(CurveId);
207 Если (!CurveModel)
209   Завершает вызов без значения
212 Вызывает Private::HandleOp_CurveAttributes(InOperations, *CurveModel, SavedState, InSingleCurveChangeVisitor)
213 Вызывает Private::HandleOp_AddedKeys(InOperations, *CurveModel, SavedState, InSingleCurveChangeVisitor)
216 Объявляет — TOptional<FCurveKeyData> RemovedKeys = Private::ComputeRemovedKeys(InOperations, *CurveModel, SavedState);
218 Объявляет — const TOptional<FCurveKeyData> StateMinusRemovedKeys = Private::CleanseStateIfKeysWereRemoved( SavedState, InOperations, RemovedKeys, *CurveModel );
221 Если (RemovedKeys)
224   Вызывает InSingleCurveChangeVisitor.ProcessRemoveKeys(MoveTemp(*RemovedKeys))
227 Если (StateMinusRemovedKeys)
235   Вызывает Private::HandleOp_MoveKeys(InOperations, *CurveModel, *StateMinusRemovedKeys, InSingleCurveChangeVisitor)
236   Вызывает Private::HandleOp_KeyAttributes(InOperations, *CurveModel, *StateMinusRemovedKeys, InSingleCurveChangeVisitor)
238 Иначе
241   Вызывает Private::HandleOp_MoveKeys(InOperations, *CurveModel, SavedState, InSingleCurveChangeVisitor)
242   Вызывает Private::HandleOp_KeyAttributes(InOperations, *CurveModel, SavedState, InSingleCurveChangeVisitor)
```

<a id="sym-1021148"></a>

## UE::CurveEditor::FCurveChangeDiff::ComputeDiff

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 248 · function

```
FGenericCurveChangeData UE::CurveEditor::FCurveChangeDiff::ComputeDiff() const
```

AST · строки 248–253

```
250 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
251 Возвращает CurveEditorPin ? CurveEditor::ComputeDiff(*CurveEditorPin, Operations, Snapshot) : FGenericCurveChangeData()
```

<a id="sym-1021149"></a>

## UE::CurveEditor::FCurveChangeDiff::ProcessDiffs

Source/Editor/CurveEditor/Private/Modification/Keys/CurveChangeDiff.cpp, строка 255 · function

```
void UE::CurveEditor::FCurveChangeDiff::ProcessDiffs(IMultiCurveChangeVisitor & InChangeBuilder) const
```

AST · строки 255–261

```
257 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin())
259   Вызывает ProcessChanges(*CurveEditorPin, Operations, Snapshot, InChangeBuilder)
```

<a id="sym-1021150"></a>

## UE::CurveEditor::Private::CanTrackCurve

Source/Editor/CurveEditor/Private/Modification/Keys/CurvesSnapshotBuilder.cpp, строка 12 · function

```
bool UE::CurveEditor::Private::CanTrackCurve(const FCurveModel & Model)
```

AST · строки 12–16

```
15 Возвращает !Model.IsReadOnly()
```

<a id="sym-1021151"></a>

## UE::CurveEditor::Private::AddPositionsAndAttributes

Source/Editor/CurveEditor/Private/Modification/Keys/CurvesSnapshotBuilder.cpp, строка 18 · function

```
void UE::CurveEditor::Private::AddPositionsAndAttributes(const FCurveModel & InCurveModel,FCurveDiffingData & InSavedState,ECurveChangeFlags InOperations)
```

AST · строки 18–37

```
20 Если (EnumHasAnyFlags(InOperations, ECurveChangeFlags::MoveKeys | ECurveChangeFlags::RemoveKeys))
22   Вызывает InSavedState.KeyPositions.SetNum(InSavedState.KeyHandles.Num())
23   Вызывает InCurveModel.GetKeyPositions(InSavedState.KeyHandles, InSavedState.KeyPositions)
26 Если (EnumHasAnyFlags(InOperations, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::RemoveKeys))
28   Вызывает InSavedState.KeyAttributes.SetNum(InSavedState.KeyHandles.Num())
29   Вызывает InCurveModel.GetKeyAttributesExcludingAutoComputed(InSavedState.KeyHandles, InSavedState.KeyAttributes)
32 Если (EnumHasAnyFlags(InOperations, ECurveChangeFlags::CurveAttributes))
34   Вызывает InSavedState.CurveAttributes.Emplace()
35   Вызывает InCurveModel.GetCurveAttributes(*InSavedState.CurveAttributes)
```

<a id="sym-1021152"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurve

Source/Editor/CurveEditor/Private/Modification/Keys/CurvesSnapshotBuilder.cpp, строка 40 · function

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurve(const FCurveModelID & InCurveId)
```

Границы Ctags · строки 40–54

```
42 Вызывает SCOPED_CURVE_EDITOR_TRACE(FCurvesSnapshotBuilder::TrackCurve)
44 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
45 Объявляет — const FCurveModel* CurveModel = CurveEditorPin ? CurveEditorPin->FindCurve(InCurveId) : nullptr;
46 Если (CurveModel && Private::CanTrackCurve(*CurveModel))
49   Объявляет — FCurveDiffingData& SavedState = Snapshot.CurveData.Add(InCurveId);
50   Вызывает CurveModel->GetAllKeys(SavedState.KeyHandles)
51   Вызывает Private::AddPositionsAndAttributes(*CurveModel, SavedState, CapturedDataFlags)
53 Возвращает *this
```

<a id="sym-1021153"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves

Source/Editor/CurveEditor/Private/Modification/Keys/CurvesSnapshotBuilder.cpp, строка 56 · function

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves(TConstArrayView<FCurveModelID> InCurves)
```

Границы Ctags · строки 56–64

```
58 Вызывает SCOPED_CURVE_EDITOR_TRACE(FCurvesSnapshotBuilder::TrackCurves)
59 Перебор — for (const FCurveModelID& CurveId : InCurves)
61   Вызывает TrackCurve(CurveId)
63 Возвращает *this
```

<a id="sym-1021154"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves

Source/Editor/CurveEditor/Private/Modification/Keys/CurvesSnapshotBuilder.cpp, строка 66 · function

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurves(const TSet<FCurveModelID> & InCurves)
```

Границы Ctags · строки 66–74

```
68 Вызывает SCOPED_CURVE_EDITOR_TRACE(FCurvesSnapshotBuilder::TrackCurves)
69 Перебор — for (const FCurveModelID& CurveId : InCurves)
71   Вызывает TrackCurve(CurveId)
73 Возвращает *this
```

<a id="sym-1021155"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurve

Source/Editor/CurveEditor/Private/Modification/Keys/CurvesSnapshotBuilder.cpp, строка 76 · function

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackCurve(const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> Keys)
```

Границы Ctags · строки 76–97

```
78 Вызывает SCOPED_CURVE_EDITOR_TRACE(FCurvesSnapshotBuilder::TrackCurve)
80 Если (!ensure(!EnumHasAnyFlags(CapturedDataFlags, ECurveChangeFlags::AddKeys)))
82   Возвращает *this
85 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
86 Объявляет — const FCurveModel* CurveModel = CurveEditorPin ? CurveEditorPin->FindCurve(InCurveId) : nullptr;
87 Если (CurveModel && Private::CanTrackCurve(*CurveModel))
90   Объявляет — FCurveDiffingData& SavedState = Snapshot.CurveData.Add(InCurveId);
92   Записывает в SavedState.KeyHandles значение TArray<FKeyHandle>(Keys)
93   Вызывает Private::AddPositionsAndAttributes(*CurveModel, SavedState, CapturedDataFlags)
96 Возвращает *this
```

<a id="sym-1021156"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackSelectedKeys

Source/Editor/CurveEditor/Private/Modification/Keys/CurvesSnapshotBuilder.cpp, строка 99 · function

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackSelectedKeys()
```

Границы Ctags · строки 99–121

```
101 Вызывает SCOPED_CURVE_EDITOR_TRACE(FCurvesSnapshotBuilder::TrackSelectedKeys)
103 Если (!ensure(!EnumHasAnyFlags(CapturedDataFlags, ECurveChangeFlags::AddKeys)))
105   Возвращает *this
108 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
109 Если (!ensure(CurveEditorPin))
111   Возвращает *this
114 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectionMap = CurveEditorPin->GetSelection().GetAll();
115 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : SelectionMap)
117   Вызывает TrackCurve(Pair.Key, Pair.Value.AsArray())
120 Возвращает *this
```

<a id="sym-1021157"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackSelectedCurves

Source/Editor/CurveEditor/Private/Modification/Keys/CurvesSnapshotBuilder.cpp, строка 123 · function

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackSelectedCurves()
```

Границы Ctags · строки 123–139

```
125 Вызывает SCOPED_CURVE_EDITOR_TRACE(FCurvesSnapshotBuilder::TrackSelectedCurves)
126 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
127 Если (!ensure(CurveEditorPin))
129   Возвращает *this
132 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectionMap = CurveEditorPin->GetSelection().GetAll();
133 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : SelectionMap)
135   Вызывает TrackCurve(Pair.Key)
138 Возвращает *this
```

<a id="sym-1021158"></a>

## UE::CurveEditor::FCurvesSnapshotBuilder::TrackAllCurves

Source/Editor/CurveEditor/Private/Modification/Keys/CurvesSnapshotBuilder.cpp, строка 141 · function

```
FCurvesSnapshotBuilder & UE::CurveEditor::FCurvesSnapshotBuilder::TrackAllCurves()
```

Границы Ctags · строки 141–149

```
143 Вызывает SCOPED_CURVE_EDITOR_TRACE(FCurvesSnapshotBuilder::TrackAllCurves)
144 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin())
146   Вызывает TrackCurves(CurveEditorPin->GetCurves())
148 Возвращает *this
```

<a id="sym-1021159"></a>

## UE::CurveEditor::FAllCurvesGenericChangeBuilder::ProcessChange

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/AllCurvesGenericChangeBuilder.cpp, строка 10 · function

```
void UE::CurveEditor::FAllCurvesGenericChangeBuilder::ProcessChange(const FCurveModelID & InCurveModel,TFunctionRef<void (ISingleCurveChangeVisitor & InVisitor)> InProcessCallback)
```

AST · строки 10–16

```
14 Объявляет — FAppendPerCurveGenericChangeVisitor Visitor(InCurveModel, CurveChangeData);
15 Вызывает InProcessCallback(Visitor)
```

<a id="sym-1021160"></a>

## UE::CurveEditor::FAllCurvesGenericChangeBuilder::FAllCurvesGenericChangeBuilder

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/AllCurvesGenericChangeBuilder.h, строка 19 · function

```
UE::CurveEditor::FAllCurvesGenericChangeBuilder::FAllCurvesGenericChangeBuilder(const FCurveEditor & InCurveEditor UE_LIFETIMEBOUND)
```

AST · строки 19–19

```
19 Инициализирует — : CurveEditor(InCurveEditor)
19 Пустое тело функции.
```

<a id="sym-1021161"></a>

## UE::CurveEditor::FAllCurvesGenericChangeBuilder::ProcessChange

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/AllCurvesGenericChangeBuilder.h, строка 22 · prototype

```
void UE::CurveEditor::FAllCurvesGenericChangeBuilder::ProcessChange(const FCurveModelID & InCurveModel,TFunctionRef<void (ISingleCurveChangeVisitor &)> InProcessCallback)
```

Комментарий исходника

```
~ Begin ICurvesDiffer Interface
```

<a id="sym-1021162"></a>

## UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::FAppendPerCurveGenericChangeVisitor

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/AppendPerCurveGenericChangeVisitor.h, строка 17 · function

```
UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::FAppendPerCurveGenericChangeVisitor(const FCurveModelID InCurveId,FGenericCurveChangeData & InCurveChangeData UE_LIFETIMEBOUND)
```

AST · строки 17–20

```
18 Инициализирует — : CurveId(InCurveId) , CurveChangeData(InCurveChangeData)
20 Пустое тело функции.
```

<a id="sym-1021163"></a>

## UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessMoveKeys

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/AppendPerCurveGenericChangeVisitor.h, строка 22 · function

```
void UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessMoveKeys(FMoveKeysChangeData_PerCurve && InData)
```

AST · строки 22–25

```
24 Вызывает CurveChangeData.MoveKeysData.ChangedCurves.Add(CurveId, MoveTemp(InData))
```

<a id="sym-1021164"></a>

## UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessAddKeys

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/AppendPerCurveGenericChangeVisitor.h, строка 27 · function

```
void UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessAddKeys(FCurveKeyData && InData)
```

AST · строки 27–30

```
29 Вызывает CurveChangeData.AddKeysData.SavedCurveState.Add(CurveId, MoveTemp(InData))
```

<a id="sym-1021165"></a>

## UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessRemoveKeys

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/AppendPerCurveGenericChangeVisitor.h, строка 32 · function

```
void UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessRemoveKeys(FCurveKeyData && InData)
```

AST · строки 32–35

```
34 Вызывает CurveChangeData.RemoveKeysData.SavedCurveState.Add(CurveId, MoveTemp(InData))
```

<a id="sym-1021166"></a>

## UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessKeyAttributesChange

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/AppendPerCurveGenericChangeVisitor.h, строка 37 · function

```
void UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessKeyAttributesChange(FKeyAttributeChangeData_PerCurve && InData)
```

AST · строки 37–40

```
39 Вызывает CurveChangeData.KeyAttributeData.ChangedCurves.Add(CurveId, MoveTemp(InData))
```

<a id="sym-1021167"></a>

## UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessCurveAttributesChange

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/AppendPerCurveGenericChangeVisitor.h, строка 42 · function

```
void UE::CurveEditor::FAppendPerCurveGenericChangeVisitor::ProcessCurveAttributesChange(FCurveAttributeChangeData_PerCurve && InData)
```

AST · строки 42–45

```
44 Вызывает CurveChangeData.CurveAttributeData.ChangeData.Add(CurveId, MoveTemp(InData))
```

<a id="sym-1021168"></a>

## UE::CurveEditor::Private::AppendChanges

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/MultiGenericCommandAppender.cpp, строка 13 · function

```
void UE::CurveEditor::Private::AppendChanges(const FCurveModelID & InCurveId,FGenericCurveChangeData & InOutTarget,FGenericCurveChangeData && InAppendedChanges)
```

AST · строки 13–35

```
15 Если (FMoveKeysChangeData_PerCurve* Change_Move = InAppendedChanges.MoveKeysData.ChangedCurves.Find(InCurveId))
17   Вызывает InOutTarget.MoveKeysData.ChangedCurves.Add(InCurveId, MoveTemp(*Change_Move))
19 Если (FCurveKeyData* Change_Add = InAppendedChanges.AddKeysData.SavedCurveState.Find(InCurveId))
21   Вызывает InOutTarget.AddKeysData.SavedCurveState.Add(InCurveId, MoveTemp(*Change_Add))
23 Если (FCurveKeyData* Change_Remove = InAppendedChanges.RemoveKeysData.SavedCurveState.Find(InCurveId))
25   Вызывает InOutTarget.RemoveKeysData.SavedCurveState.Add(InCurveId, MoveTemp(*Change_Remove))
27 Если (FKeyAttributeChangeData_PerCurve* Change_Move = InAppendedChanges.KeyAttributeData.ChangedCurves.Find(InCurveId))
29   Вызывает InOutTarget.KeyAttributeData.ChangedCurves.Add(InCurveId, MoveTemp(*Change_Move))
31 Если (FCurveAttributeChangeData_PerCurve* Change_Move = InAppendedChanges.CurveAttributeData.ChangeData.Find(InCurveId))
33   Вызывает InOutTarget.CurveAttributeData.ChangeData.Add(InCurveId, MoveTemp(*Change_Move))
```

<a id="sym-1021169"></a>

## UE::CurveEditor::FMultiGenericCommandAppender::ProcessChange

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/MultiGenericCommandAppender.cpp, строка 38 · function

```
void UE::CurveEditor::FMultiGenericCommandAppender::ProcessChange(const FCurveModelID & InCurveModel,TFunctionRef<void (ISingleCurveChangeVisitor &)> InProcessCallback)
```

AST · строки 38–48

```
40 Объявляет — FGenericCurveChangeData CurveChanges;
41 Объявляет — FAppendPerCurveGenericChangeVisitor Visitor(InCurveModel, CurveChanges);
42 Вызывает InProcessCallback(Visitor)
44 Если (CurveChanges)
46   Вызывает ProcessDiff(InCurveModel, MoveTemp(CurveChanges))
```

<a id="sym-1021170"></a>

## UE::CurveEditor::FMultiGenericCommandAppender::PostProcessChanges

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/MultiGenericCommandAppender.cpp, строка 50 · function

```
void UE::CurveEditor::FMultiGenericCommandAppender::PostProcessChanges()
```

AST · строки 50–59

```
54 Если (ChangesToCurvesWithoutUObject)
56   Обновляет AllocationSize операцией += с ChangesToCurvesWithoutUObject.GetAllocatedSize() + sizeof(FGenericCurveChangeCommand)
57   Вызывает CurveEditor->GetTransactionManager()->AppendCurveChange(MoveTemp(ChangesToCurvesWithoutUObject))
```

<a id="sym-1021171"></a>

## UE::CurveEditor::FMultiGenericCommandAppender::ProcessDiff

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/MultiGenericCommandAppender.cpp, строка 61 · function

```
void UE::CurveEditor::FMultiGenericCommandAppender::ProcessDiff(const FCurveModelID & InCurveId,FGenericCurveChangeData && InData)
```

AST · строки 61–82

```
63 Вызывает check(InData.HasChanges())
65 Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(InCurveId);
66 Если (!CurveModel)
68   Завершает вызов без значения
71 Вызывает InData.Shrink()
73 Если (UObject* OwningObject = CurveModel->GetOwningObject())
75   Обновляет AllocationSize операцией += с InData.GetAllocatedSize() + sizeof(FGenericCurveChangeCommand)
76   Вызывает CurveEditor->GetTransactionManager()->AppendCurveChange(OwningObject, MoveTemp(InData))
78 Иначе
80   Вызывает Private::AppendChanges(InCurveId, ChangesToCurvesWithoutUObject, MoveTemp(InData))
```

<a id="sym-1021172"></a>

## UE::CurveEditor::FMultiGenericCommandAppender::FMultiGenericCommandAppender

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/MultiGenericCommandAppender.h, строка 25 · function

```
UE::CurveEditor::FMultiGenericCommandAppender::FMultiGenericCommandAppender(TSharedPtr<FCurveEditor> InCurveEditor)
```

AST · строки 25–27

```
26 Инициализирует — : CurveEditor(MoveTemp(InCurveEditor))
27 Пустое тело функции.
```

<a id="sym-1021173"></a>

## UE::CurveEditor::FMultiGenericCommandAppender::GetAllocationSize

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/MultiGenericCommandAppender.h, строка 29 · function

```
SIZE_T UE::CurveEditor::FMultiGenericCommandAppender::GetAllocationSize() const
```

AST · строки 29–29

```
29 Возвращает AllocationSize
```

<a id="sym-1021174"></a>

## UE::CurveEditor::FMultiGenericCommandAppender::ProcessChange

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/MultiGenericCommandAppender.h, строка 32 · prototype

```
void UE::CurveEditor::FMultiGenericCommandAppender::ProcessChange(const FCurveModelID & InCurveModel,TFunctionRef<void (ISingleCurveChangeVisitor &)> InProcessCallback)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021169)

Комментарий исходника

```
~ Begin ICurvesDiffer Interface
```

<a id="sym-1021175"></a>

## UE::CurveEditor::FMultiGenericCommandAppender::PostProcessChanges

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/MultiGenericCommandAppender.h, строка 33 · prototype

```
void UE::CurveEditor::FMultiGenericCommandAppender::PostProcessChanges()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021170)

<a id="sym-1021176"></a>

## UE::CurveEditor::FMultiGenericCommandAppender::ProcessDiff

Source/Editor/CurveEditor/Private/Modification/Keys/Diff/MultiGenericCommandAppender.h, строка 47 · prototype

```
void UE::CurveEditor::FMultiGenericCommandAppender::ProcessDiff(const FCurveModelID & InCurveId,FGenericCurveChangeData && InData)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021171)

<a id="sym-1021177"></a>

## UE::CurveEditor::Private::AllCurvesExist

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 27 · function

```
bool UE::CurveEditor::Private::AllCurvesExist(const TMap<FCurveModelID,TValue> & InDataMap,Predicate && InPredicate)
```

AST · строки 27–33

```
29 Возвращает Algo::AllOf(InDataMap, [&InPredicate](const TPair<FCurveModelID, TValue>& Pair) { return InPredicate(Pair.Key); })
```

<a id="sym-1021178"></a>

## UE::CurveEditor::Private::AllCurvesExist::__anon611e76480102

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 30 · function

```
UE::CurveEditor::Private::AllCurvesExist::__anon611e76480102(const TPair<FCurveModelID, TValue>& Pair)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [&InPredicate]
31 Возвращает InPredicate(Pair.Key)
```

<a id="sym-1021179"></a>

## UE::CurveEditor::Private::ValidateCurveExistence

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 37 · function

```
void UE::CurveEditor::Private::ValidateCurveExistence(const FGenericCurveChangeData & InDeltaChange,Predicate && InPredicate)
```

AST · строки 37–54

```
39 Если (!CVarValidateCurveExistenceOnUndoRedo.GetValueOnAnyThread())
41   Завершает вызов без значения
44 Объявляет — const bool bAllExist = AllCurvesExist(InDeltaChange.MoveKeysData.ChangedCurves, InPredicate) && AllCurvesExist(InDeltaChange.AddKeysData.SavedCurveState, InPredicate) && AllCurvesExist(InDeltaChange.RemoveKeysData.SavedCurveState, InPredicate) && AllCurvesExist(InDeltaChange.KeyAttributeData.ChangedCurves, InPredicate) && AllCurvesExist(InDeltaChange.CurveAttributeData.ChangeData, InPredicate);
52 Вызывает ensureMsgf(bAllExist, TEXT("The curve change references some curves that do not exist in FCurveEditor. Investigate."))
53 Вызывает UE_CLOGF(!bAllExist, LogCurveEditor, Warning, "The curve change references some curves that do not exist in FCurveEditor. Investigate.")
```

<a id="sym-1021180"></a>

## UE::CurveEditor::Private::InstantiateMissingCurves

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 61 · function

```
void UE::CurveEditor::Private::InstantiateMissingCurves(const FCurveEditor & InCurveEditor,const TMap<FCurveModelID,TValue> & InReferencingData,TMap<FCurveModelID,TUniquePtr<FCurveModel>> & OutInstantiatedCurves)
```

AST · строки 61–79

```
66 Перебор — for (const TPair<FCurveModelID, TValue>& DataPair : InReferencingData)
68   Объявляет — const FCurveModelID& CurveId = DataPair.Key;
69   Если (InCurveEditor.GetCurves().Contains(CurveId))
71     Переходит к следующей итерации — continue;
74   Если (TUniquePtr<FCurveModel> InstantiatedCurveModel = ResolveCurveModel(InCurveEditor, CurveId))
76     Вызывает OutInstantiatedCurves.Emplace(CurveId, MoveTemp(InstantiatedCurveModel))
```

<a id="sym-1021181"></a>

## UE::CurveEditor::Private::ProcessExistingAndMissingCurves

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 87 · function

```
requires std::is_invocable_v<TProcessCurves,TMap<FCurveModelID,TUniquePtr<FCurveModel>>> void UE::CurveEditor::Private::ProcessExistingAndMissingCurves(const FCurveEditor & InCurveEditor,const FGenericCurveChangeData & InDeltaChange,TProcessCurves && InProcessCurves)
```

AST · строки 87–109

```
89 Объявляет — const TMap<FCurveModelID, TUniquePtr<FCurveModel>>& RegisteredCurves = InCurveEditor.GetCurves();
90 Объявляет — TMap<FCurveModelID, TUniquePtr<FCurveModel>> TemporaryCurves;
92 Вызывает InstantiateMissingCurves(InCurveEditor, InDeltaChange.MoveKeysData.ChangedCurves, TemporaryCurves)
93 Вызывает InstantiateMissingCurves(InCurveEditor, InDeltaChange.AddKeysData.SavedCurveState, TemporaryCurves)
94 Вызывает InstantiateMissingCurves(InCurveEditor, InDeltaChange.RemoveKeysData.SavedCurveState, TemporaryCurves)
95 Вызывает InstantiateMissingCurves(InCurveEditor, InDeltaChange.KeyAttributeData.ChangedCurves, TemporaryCurves)
96 Вызывает InstantiateMissingCurves(InCurveEditor, InDeltaChange.CurveAttributeData.ChangeData, TemporaryCurves)
100 Вызывает Private::ValidateCurveExistence(InDeltaChange, [&RegisteredCurves, &TemporaryCurves](const FCurveModelID& InCurveId) { return RegisteredCurves.Contains(InCurveId) || TemporaryCurves.Contains(InCurveId); })
107 Вызывает InProcessCurves(RegisteredCurves)
108 Вызывает InProcessCurves(TemporaryCurves)
```

<a id="sym-1021182"></a>

## UE::CurveEditor::Private::ProcessExistingAndMissingCurves::__anon611e76480202

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 101 · function

```
UE::CurveEditor::Private::ProcessExistingAndMissingCurves::__anon611e76480202(const FCurveModelID& InCurveId)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [&RegisteredCurves, &TemporaryCurves]
102 Возвращает RegisteredCurves.Contains(InCurveId) || TemporaryCurves.Contains(InCurveId)
```

<a id="sym-1021183"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::Apply

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 112 · function

```
void UE::CurveEditor::FGenericCurveChangeCommand::Apply(UObject * Object)
```

AST · строки 112–121

```
114 Если (const TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor())
116   Вызывает Private::ProcessExistingAndMissingCurves(*CurveEditor, DeltaChange, [this](const TMap<FCurveModelID, TUniquePtr<FCurveModel>>& InCurves) { GenericCurveChange::ApplyChange(InCurves, DeltaChange); })
```

<a id="sym-1021184"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::Apply::__anon611e76480302

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 117 · function

```
UE::CurveEditor::FGenericCurveChangeCommand::Apply::__anon611e76480302(const TMap<FCurveModelID, TUniquePtr<FCurveModel>>& InCurves)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this]
118 Вызывает GenericCurveChange::ApplyChange(InCurves, DeltaChange)
```

<a id="sym-1021185"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::Revert

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 123 · function

```
void UE::CurveEditor::FGenericCurveChangeCommand::Revert(UObject * Object)
```

AST · строки 123–132

```
125 Если (const TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor())
127   Вызывает Private::ProcessExistingAndMissingCurves(*CurveEditor, DeltaChange, [this](const TMap<FCurveModelID, TUniquePtr<FCurveModel>>& InCurves) { GenericCurveChange::RevertChange(InCurves, DeltaChange); })
```

<a id="sym-1021186"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::Revert::__anon611e76480402

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 128 · function

```
UE::CurveEditor::FGenericCurveChangeCommand::Revert::__anon611e76480402(const TMap<FCurveModelID, TUniquePtr<FCurveModel>>& InCurves)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Вызывает GenericCurveChange::RevertChange(InCurves, DeltaChange)
```

<a id="sym-1021187"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::GetSize

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 134 · function

```
SIZE_T UE::CurveEditor::FGenericCurveChangeCommand::GetSize() const
```

AST · строки 134–137

```
136 Возвращает DeltaChange.GetAllocatedSize() + sizeof(FGenericCurveChangeCommand)
```

<a id="sym-1021188"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::ToString

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.cpp, строка 139 · function

```
FString UE::CurveEditor::FGenericCurveChangeCommand::ToString() const
```

Возвращает результат TEXT с аргументами "FGenericCurveChangeCommand". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает TEXT("FGenericCurveChangeCommand")
```

<a id="sym-1021189"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::__anon280d6d6d0102

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.h, строка 25 · function

```
UE::CurveEditor::FGenericCurveChangeCommand::__anon280d6d6d0102()
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — [InDeltaChange = MoveTemp(InDeltaChange)]
25 Вызывает InDeltaChange.Shrink()
25 Возвращает InDeltaChange
```

<a id="sym-1021190"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::FGenericCurveChangeCommand

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.h, строка 22 · function

```
UE::CurveEditor::FGenericCurveChangeCommand::FGenericCurveChangeCommand(TSharedPtr<FCurveEditor> InCurveEditor,FGenericCurveChangeData InDeltaChange)
```

AST · строки 22–26

```
23 Инициализирует — : FCurveEditorCommandChange(MoveTemp(InCurveEditor)) // Make sure to Shrink() whatever is passed to us so it takes up as little memory as possible. , DeltaChange([InDeltaChange = MoveTemp(InDeltaChange)]() mutable { InDeltaChange.Shrink(); return InDeltaChange; }())
26 Пустое тело функции.
```

<a id="sym-1021191"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::Apply

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.h, строка 29 · prototype

```
void UE::CurveEditor::FGenericCurveChangeCommand::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021183)

Комментарий исходника

```
~ Begin FChange Interface
```

<a id="sym-1021192"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::Revert

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.h, строка 30 · prototype

```
void UE::CurveEditor::FGenericCurveChangeCommand::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021185)

<a id="sym-1021193"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::GetSize

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.h, строка 31 · prototype

```
SIZE_T UE::CurveEditor::FGenericCurveChangeCommand::GetSize() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021187)

<a id="sym-1021194"></a>

## UE::CurveEditor::FGenericCurveChangeCommand::ToString

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeCommand.h, строка 32 · prototype

```
FString UE::CurveEditor::FGenericCurveChangeCommand::ToString() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021188)

<a id="sym-1021195"></a>

## UE::CurveEditor::GenericCurveChange::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeUtils.cpp, строка 15 · function

```
void UE::CurveEditor::GenericCurveChange::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FGenericCurveChangeData & InDeltaChange,const double InCurrentSliderPos)
```

AST · строки 15–35

```
19 Вызывает SCOPED_CURVE_EDITOR_TRACE(ApplyGenericChange)
29 Вызывает MoveKeys::ApplyChange(InCurves, InDeltaChange.MoveKeysData)
31 Вызывает KeyRemoval::ApplyChange(InCurves, InDeltaChange.RemoveKeysData, InCurrentSliderPos)
32 Вызывает KeyInsertion::ApplyChange(InCurves, InDeltaChange.AddKeysData)
33 Вызывает KeyAttributes::ApplyChange(InCurves, InDeltaChange.KeyAttributeData)
34 Вызывает CurveAttributes::ApplyChange(InCurves, InDeltaChange.CurveAttributeData)
```

<a id="sym-1021196"></a>

## UE::CurveEditor::GenericCurveChange::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeUtils.cpp, строка 37 · function

```
void UE::CurveEditor::GenericCurveChange::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FGenericCurveChangeData & InDeltaChange,const double InCurrentSliderPos)
```

AST · строки 37–59

```
41 Вызывает SCOPED_CURVE_EDITOR_TRACE(RevertGenericChange)
53 Вызывает MoveKeys::RevertChange(InCurves, InDeltaChange.MoveKeysData)
55 Вызывает KeyInsertion::RevertChange(InCurves, InDeltaChange.AddKeysData, InCurrentSliderPos)
56 Вызывает KeyRemoval::RevertChange(InCurves, InDeltaChange.RemoveKeysData)
57 Вызывает KeyAttributes::RevertChange(InCurves, InDeltaChange.KeyAttributeData)
58 Вызывает CurveAttributes::RevertChange(InCurves, InDeltaChange.CurveAttributeData)
```

<a id="sym-1021197"></a>

## UE::CurveEditor::GenericCurveChange::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeUtils.cpp, строка 61 · function

```
void UE::CurveEditor::GenericCurveChange::ApplyChange(const FCurveEditor & InCurveEditor,const FGenericCurveChangeData & InDeltaChange)
```

AST · строки 61–68

```
63 Объявляет — const TSharedPtr<ITimeSliderController> TimeController = InCurveEditor.GetTimeSliderController();
64 Объявляет — const double CurrentTime = TimeController ? TimeController->GetTickResolution().AsSeconds(TimeController->GetScrubPosition()) : 0.0;
67 Вызывает ApplyChange(InCurveEditor.GetCurves(), InDeltaChange, CurrentTime)
```

<a id="sym-1021198"></a>

## UE::CurveEditor::GenericCurveChange::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/GenericCurveChangeUtils.cpp, строка 70 · function

```
void UE::CurveEditor::GenericCurveChange::RevertChange(const FCurveEditor & InCurveEditor,const FGenericCurveChangeData & InDeltaChange)
```

AST · строки 70–77

```
72 Объявляет — const TSharedPtr<ITimeSliderController> TimeController = InCurveEditor.GetTimeSliderController();
73 Объявляет — const double CurrentTime = TimeController ? TimeController->GetTickResolution().AsSeconds(TimeController->GetScrubPosition()) : 0.0;
76 Вызывает RevertChange(InCurveEditor.GetCurves(), InDeltaChange, CurrentTime)
```

<a id="sym-1021199"></a>

## UE::CurveEditor::KeyAttributes::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/KeyAttributeChangeUtils.cpp, строка 13 · function

```
FKeyAttributeChangeData_PerCurve UE::CurveEditor::KeyAttributes::Diff(const TConstArrayView<FKeyHandle> InKeysBeforeChange,const TConstArrayView<FKeyAttributes> InOriginal,const TConstArrayView<FKeyAttributes> InTarget)
```

AST · строки 13–42

```
18 Вызывает SCOPED_CURVE_EDITOR_TRACE(Diff_KeyAttributes)
20 Объявляет — FKeyAttributeChangeData_PerCurve ChangeData;
21 Объявляет — const int32 Num = InKeysBeforeChange.Num();
22 Если (!ensure(InOriginal.Num() == Num && InTarget.Num() == Num))
24   Возвращает ChangeData
27 Вызывает ChangeData.Handles.Reserve(Num)
28 Вызывает ChangeData.BeforeChange.Reserve(Num)
29 Вызывает ChangeData.AfterChange.Reserve(Num)
31 Цикл — for (int32 Index = 0; Index < Num; ++Index)
33   Если (InOriginal[Index] != InTarget[Index])
35     Вызывает ChangeData.Handles.Add(InKeysBeforeChange[Index])
36     Вызывает ChangeData.BeforeChange.Add(InOriginal[Index])
37     Вызывает ChangeData.AfterChange.Add(InTarget[Index])
41 Возвращает ChangeData
```

<a id="sym-1021200"></a>

## UE::CurveEditor::KeyAttributes::Private::SetKeyAttributes

Source/Editor/CurveEditor/Private/Modification/Keys/KeyAttributeChangeUtils.cpp, строка 47 · function

```
requires std::is_invocable_r_v<TConstArrayView<FKeyAttributes>,TGetChange,const FKeyAttributeChangeData_PerCurve &> void UE::CurveEditor::KeyAttributes::Private::SetKeyAttributes(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FKeyAttributeChangeData & InDeltaChange,TGetChange && InGetChange)
```

AST · строки 47–60

```
49 Перебор — for (const TPair<FCurveModelID, FKeyAttributeChangeData_PerCurve>& Pair : InDeltaChange.ChangedCurves)
51   Объявляет — const TUniquePtr<FCurveModel>* FoundCurveModel = InCurves.Find(Pair.Key);
52   Если (!FoundCurveModel || !FoundCurveModel->Get())
54     Переходит к следующей итерации — continue;
56   Объявляет — FCurveModel& CurveModel = *FoundCurveModel->Get();
57   Объявляет — const FKeyAttributeChangeData_PerCurve& PerCurveData = Pair.Value;
58   Вызывает CurveModel.SetKeyAttributes(PerCurveData.Handles, InGetChange(PerCurveData))
```

<a id="sym-1021201"></a>

## UE::CurveEditor::KeyAttributes::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyAttributeChangeUtils.cpp, строка 63 · function

```
void UE::CurveEditor::KeyAttributes::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FKeyAttributeChangeData & InDeltaChange)
```

AST · строки 63–68

```
65 Вызывает Private::SetKeyAttributes(InCurves, InDeltaChange, [](const FKeyAttributeChangeData_PerCurve& Change) { return Change.AfterChange; })
```

<a id="sym-1021202"></a>

## UE::CurveEditor::KeyAttributes::ApplyChange::__anon6ad555b50102

Source/Editor/CurveEditor/Private/Modification/Keys/KeyAttributeChangeUtils.cpp, строка 66 · function

```
UE::CurveEditor::KeyAttributes::ApplyChange::__anon6ad555b50102(const FKeyAttributeChangeData_PerCurve& Change)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает Change.AfterChange
```

<a id="sym-1021203"></a>

## UE::CurveEditor::KeyAttributes::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyAttributeChangeUtils.cpp, строка 70 · function

```
void UE::CurveEditor::KeyAttributes::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FKeyAttributeChangeData & InDeltaChange)
```

AST · строки 70–76

```
72 Вызывает Private::SetKeyAttributes(InCurves, InDeltaChange, [](const FKeyAttributeChangeData_PerCurve& Change) { return Change.BeforeChange; })
```

<a id="sym-1021204"></a>

## UE::CurveEditor::KeyAttributes::RevertChange::__anon6ad555b50202

Source/Editor/CurveEditor/Private/Modification/Keys/KeyAttributeChangeUtils.cpp, строка 73 · function

```
UE::CurveEditor::KeyAttributes::RevertChange::__anon6ad555b50202(const FKeyAttributeChangeData_PerCurve& Change)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Возвращает Change.BeforeChange
```

<a id="sym-1021205"></a>

## UE::CurveEditor::KeyAttributes::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/KeyAttributeChangeUtils.h, строка 28 · prototype

```
FKeyAttributeChangeData_PerCurve UE::CurveEditor::KeyAttributes::Diff(const TConstArrayView<FKeyHandle> InKeysBeforeChange,const TConstArrayView<FKeyAttributes> InOriginal,const TConstArrayView<FKeyAttributes> InTarget)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021199)

Комментарий исходника

```
Computes the delta change to get from InOriginal to InTarget.

@param InKeysBeforeChange The keys for which to check whether they have changed.
@param InOriginal The original positions of the keys.
@param InTarget The new positions of the keys.
```

<a id="sym-1021206"></a>

## UE::CurveEditor::KeyAttributes::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyAttributeChangeUtils.h, строка 35 · prototype

```
void UE::CurveEditor::KeyAttributes::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FKeyAttributeChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021201)

Комментарий исходника

```
Applies InDeltaChange to InCurves (redo).
```

<a id="sym-1021207"></a>

## UE::CurveEditor::KeyAttributes::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyAttributeChangeUtils.h, строка 37 · prototype

```
void UE::CurveEditor::KeyAttributes::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FKeyAttributeChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021203)

Комментарий исходника

```
Reverts InDeltaChange from InCurves (undo).
```

<a id="sym-1021208"></a>

## UE::CurveEditor::AddKeys

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 13 · function

```
void UE::CurveEditor::AddKeys(FCurveModel & InCurveModel,const FCurveKeyData & InKeyChange)
```

Передаёт управление InCurveModel.PutKeys с аргументами InKeyChange.KeyHandles, InKeyChange.KeyPositions, InKeyChange.KeyAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает InCurveModel.PutKeys(InKeyChange.KeyHandles, InKeyChange.KeyPositions, InKeyChange.KeyAttributes)
```

<a id="sym-1021209"></a>

## UE::CurveEditor::RemoveKeys

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 18 · function

```
void UE::CurveEditor::RemoveKeys(FCurveModel & InCurveModel,const FCurveKeyData & InKeyChange,const double InCurrentSliderTime)
```

Передаёт управление InCurveModel.RemoveKeys с аргументами InKeyChange.KeyHandles, InCurrentSliderTime. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает InCurveModel.RemoveKeys(InKeyChange.KeyHandles, InCurrentSliderTime)
```

<a id="sym-1021210"></a>

## UE::CurveEditor::KeyExistenceDetail::FindCurveChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 25 · function

```
const FCurveKeyData * UE::CurveEditor::KeyExistenceDetail::FindCurveChange(const FCurveModelID & InCurveId,const FAddKeysChangeData & InChange)
```

Возвращает результат InChange.SavedCurveState.Find с аргументами InCurveId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает InChange.SavedCurveState.Find(InCurveId)
```

<a id="sym-1021211"></a>

## UE::CurveEditor::KeyExistenceDetail::FindCurveChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 29 · function

```
const FCurveKeyData * UE::CurveEditor::KeyExistenceDetail::FindCurveChange(const FCurveModelID & InCurveId,const FRemoveKeysChangeData & InChange)
```

Возвращает результат InChange.SavedCurveState.Find с аргументами InCurveId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает InChange.SavedCurveState.Find(InCurveId)
```

<a id="sym-1021212"></a>

## UE::CurveEditor::KeyExistenceDetail::ApplyKeyData

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 36 · function

```
requires std::is_invocable_v<TApply,FCurveModel &,const FCurveKeyData &> void UE::CurveEditor::KeyExistenceDetail::ApplyKeyData(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const TChangeData & InChangeData,TApply && InApplyFunctor)
```

AST · строки 36–47

```
38 Перебор — for (const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : InCurves)
40   Объявляет — const TUniquePtr<FCurveModel>& CurveModel = CurvePair.Value;
41   Объявляет — const FCurveKeyData* PerCurveChange = FindCurveChange(CurvePair.Key, InChangeData);
42   Если (ensure(CurveModel) && PerCurveChange)
44     Вызывает InApplyFunctor(*CurveModel, *PerCurveChange)
```

<a id="sym-1021213"></a>

## UE::CurveEditor::KeyExistenceDetail::ForEachRemovedKeyIndex

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 50 · function

```
requires std::is_invocable_v<TCallback,int32> void UE::CurveEditor::KeyExistenceDetail::ForEachRemovedKeyIndex(TConstArrayView<FKeyHandle> InOriginalKeys,const FCurveModel & InCurveModel,TCallback && InCallback)
```

AST · строки 50–76

```
52 Вызывает SCOPED_CURVE_EDITOR_TRACE(Diff_RemovedKeys)
54 Объявляет — TArray<FKeyHandle> NewAllKeys;
56 Вызывает SCOPED_CURVE_EDITOR_TRACE(Diff_RemovedKeys_GetAndSortKeys)
57 Вызывает InCurveModel.GetAllKeys(NewAllKeys)
58 Вызывает NewAllKeys.Sort()
61 Вызывает SCOPED_CURVE_EDITOR_TRACE(Diff_RemovedKeys_DoDiff)
62 Объявляет — TArray<FKeyHandle> Result;
63 Цикл — for (int32 Index = 0; Index < InOriginalKeys.Num(); ++Index)
65   Объявляет — const FKeyHandle KeyHandle = InOriginalKeys[Index];
69   Объявляет — const int32 FoundIndex = Algo::BinarySearch(NewAllKeys, KeyHandle);
70   Объявляет — const bool bIsStillContained = FoundIndex != INDEX_NONE;
71   Если (!bIsStillContained)
73     Вызывает InCallback(Index)
```

<a id="sym-1021214"></a>

## UE::CurveEditor::KeyInsertion::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 81 · function

```
FCurveKeyData UE::CurveEditor::KeyInsertion::Diff(TConstArrayView<FKeyHandle> InOriginalKeys,const FCurveModel & InCurveModel)
```

AST · строки 81–110

```
83 Вызывает SCOPED_CURVE_EDITOR_TRACE(Diff_AddedKeys)
85 Объявляет — const TArray<FKeyHandle> NewAllKeys = InCurveModel.GetAllKeys();
87 Объявляет — FCurveKeyData Snapshot;
88 Объявляет — TArray<FKeyHandle>& Keys = Snapshot.KeyHandles;
89 Цикл — for (int32 Index = 0; Index < NewAllKeys.Num(); ++Index)
91   Объявляет — const FKeyHandle KeyHandle = NewAllKeys[Index];
95   Если (!InOriginalKeys.Contains(KeyHandle))
97     Вызывает Keys.Add(KeyHandle)
101 Если (!Keys.IsEmpty())
103   Вызывает Snapshot.KeyPositions.SetNum(Keys.Num())
104   Вызывает Snapshot.KeyAttributes.SetNum(Keys.Num())
106   Вызывает InCurveModel.GetKeyPositions(Keys, Snapshot.KeyPositions)
107   Вызывает InCurveModel.GetKeyAttributesExcludingAutoComputed(Keys, Snapshot.KeyAttributes)
109 Возвращает Snapshot
```

<a id="sym-1021215"></a>

## UE::CurveEditor::KeyInsertion::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 112 · function

```
void UE::CurveEditor::KeyInsertion::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FAddKeysChangeData & InDeltaChange)
```

AST · строки 112–118

```
114 Вызывает KeyExistenceDetail::ApplyKeyData(InCurves, InDeltaChange, [](FCurveModel& Curve, const FCurveKeyData& PerCurveData) { AddKeys(Curve, PerCurveData); })
```

<a id="sym-1021216"></a>

## UE::CurveEditor::KeyInsertion::ApplyChange::__anon3c1f31630102

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 115 · function

```
UE::CurveEditor::KeyInsertion::ApplyChange::__anon3c1f31630102(FCurveModel& Curve, const FCurveKeyData& PerCurveData)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — []
116 Вызывает AddKeys(Curve, PerCurveData)
```

<a id="sym-1021217"></a>

## UE::CurveEditor::KeyInsertion::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 119 · function

```
void UE::CurveEditor::KeyInsertion::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FAddKeysChangeData & InDeltaChange,const double InCurrentSliderTime)
```

AST · строки 119–127

```
123 Вызывает KeyExistenceDetail::ApplyKeyData(InCurves, InDeltaChange, [InCurrentSliderTime](FCurveModel& Curve, const FCurveKeyData& PerCurveData) { RemoveKeys(Curve, PerCurveData, InCurrentSliderTime); })
```

<a id="sym-1021218"></a>

## UE::CurveEditor::KeyInsertion::RevertChange::__anon3c1f31630202

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 124 · function

```
UE::CurveEditor::KeyInsertion::RevertChange::__anon3c1f31630202(FCurveModel& Curve, const FCurveKeyData& PerCurveData)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [InCurrentSliderTime]
125 Вызывает RemoveKeys(Curve, PerCurveData, InCurrentSliderTime)
```

<a id="sym-1021219"></a>

## UE::CurveEditor::KeyRemoval::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 132 · function

```
FCurveKeyData UE::CurveEditor::KeyRemoval::Diff(TConstArrayView<FKeyHandle> InOriginalKeys,TConstArrayView<FKeyPosition> InOriginalPositions,TConstArrayView<FKeyAttributes> InOriginalAttrs,const FCurveModel & InCurveModel)
```

AST · строки 132–146

```
137 Объявляет — FCurveKeyData Snapshot;
138 Вызывает KeyExistenceDetail::ForEachRemovedKeyIndex(InOriginalKeys, InCurveModel, [&InOriginalKeys, &InOriginalPositions, &InOriginalAttrs, &Snapshot](int32 Index) { Snapshot.KeyHandles.Add(InOriginalKeys[Index]); Snapshot.KeyPositions.Add(InOriginalPositions[Index]); Snapshot.KeyAttributes.Add(InOriginalAttrs[Index]); })
145 Возвращает Snapshot
```

<a id="sym-1021220"></a>

## UE::CurveEditor::KeyRemoval::Diff::__anon3c1f31630302

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 140 · function

```
UE::CurveEditor::KeyRemoval::Diff::__anon3c1f31630302(int32 Index)
```

Лямбда AST · строки 140–144

```
139 Захват лямбды — [&InOriginalKeys, &InOriginalPositions, &InOriginalAttrs, &Snapshot]
141 Вызывает Snapshot.KeyHandles.Add(InOriginalKeys[Index])
142 Вызывает Snapshot.KeyPositions.Add(InOriginalPositions[Index])
143 Вызывает Snapshot.KeyAttributes.Add(InOriginalAttrs[Index])
```

<a id="sym-1021221"></a>

## UE::CurveEditor::KeyRemoval::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 148 · function

```
TArray<FKeyHandle> UE::CurveEditor::KeyRemoval::Diff(TConstArrayView<FKeyHandle> InOriginalKeys,const FCurveModel & InCurveModel)
```

AST · строки 148–156

```
150 Объявляет — TArray<FKeyHandle> Result;
151 Вызывает KeyExistenceDetail::ForEachRemovedKeyIndex(InOriginalKeys, InCurveModel, [&InOriginalKeys, &Result](int32 Index) { Result.Add(InOriginalKeys[Index]); })
155 Возвращает Result
```

<a id="sym-1021222"></a>

## UE::CurveEditor::KeyRemoval::Diff::__anon3c1f31630402

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 152 · function

```
UE::CurveEditor::KeyRemoval::Diff::__anon3c1f31630402(int32 Index)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [&InOriginalKeys, &Result]
153 Вызывает Result.Add(InOriginalKeys[Index])
```

<a id="sym-1021223"></a>

## UE::CurveEditor::KeyRemoval::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 158 · function

```
void UE::CurveEditor::KeyRemoval::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FRemoveKeysChangeData & InDeltaChange,const double InCurrentSliderTime)
```

AST · строки 158–166

```
162 Вызывает KeyExistenceDetail::ApplyKeyData(InCurves, InDeltaChange, [InCurrentSliderTime](FCurveModel& Curve, const FCurveKeyData& PerCurveData) { RemoveKeys(Curve, PerCurveData, InCurrentSliderTime); })
```

<a id="sym-1021224"></a>

## UE::CurveEditor::KeyRemoval::ApplyChange::__anon3c1f31630502

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 163 · function

```
UE::CurveEditor::KeyRemoval::ApplyChange::__anon3c1f31630502(FCurveModel& Curve, const FCurveKeyData& PerCurveData)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [InCurrentSliderTime]
164 Вызывает RemoveKeys(Curve, PerCurveData, InCurrentSliderTime)
```

<a id="sym-1021225"></a>

## UE::CurveEditor::KeyRemoval::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 168 · function

```
void UE::CurveEditor::KeyRemoval::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FRemoveKeysChangeData & InDeltaChange)
```

AST · строки 168–174

```
170 Вызывает KeyExistenceDetail::ApplyKeyData(InCurves, InDeltaChange, [](FCurveModel& Curve, const FCurveKeyData& PerCurveData) { AddKeys(Curve, PerCurveData); })
```

<a id="sym-1021226"></a>

## UE::CurveEditor::KeyRemoval::RevertChange::__anon3c1f31630602

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.cpp, строка 171 · function

```
UE::CurveEditor::KeyRemoval::RevertChange::__anon3c1f31630602(FCurveModel& Curve, const FCurveKeyData& PerCurveData)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — []
172 Вызывает AddKeys(Curve, PerCurveData)
```

<a id="sym-1021227"></a>

## UE::CurveEditor::AddKeys

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.h, строка 20 · prototype

```
void UE::CurveEditor::AddKeys(FCurveModel & InCurveModel,const FCurveKeyData & InKeyChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021208)

Комментарий исходника

```
Adds the keys saved in InKeyChange to InCurveModel.
```

<a id="sym-1021228"></a>

## UE::CurveEditor::RemoveKeys

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.h, строка 22 · prototype

```
void UE::CurveEditor::RemoveKeys(FCurveModel & InCurveModel,const FCurveKeyData & InKeyChange,const double InCurrentSliderTime=0)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021209)

Комментарий исходника

```
Removes the keys saved in InKeyChange from InCurveModel.
```

<a id="sym-1021229"></a>

## UE::CurveEditor::KeyInsertion::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.h, строка 29 · prototype

```
FCurveKeyData UE::CurveEditor::KeyInsertion::Diff(TConstArrayView<FKeyHandle> InOriginalKeys,const FCurveModel & InCurveModel)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021214)

Комментарий исходника

```
Returns the keys that are new - comparing InOriginalKeys to the current state of InCurveModel.
@return The keys that have been added to InCurveModel.
```

<a id="sym-1021230"></a>

## UE::CurveEditor::KeyInsertion::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.h, строка 32 · prototype

```
void UE::CurveEditor::KeyInsertion::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FAddKeysChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021215)

Комментарий исходника

```
Adds the keys in InDeltaChange to the curves.
```

<a id="sym-1021231"></a>

## UE::CurveEditor::KeyInsertion::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.h, строка 34 · prototype

```
void UE::CurveEditor::KeyInsertion::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FAddKeysChangeData & InDeltaChange,const double InCurrentSliderTime=0)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021217)

Комментарий исходника

```
Removes the keys in InDeltaChange from the curves.
```

<a id="sym-1021232"></a>

## UE::CurveEditor::KeyRemoval::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.h, строка 45 · prototype

```
FCurveKeyData UE::CurveEditor::KeyRemoval::Diff(TConstArrayView<FKeyHandle> InOriginalKeys,TConstArrayView<FKeyPosition> InOriginalPositions,TConstArrayView<FKeyAttributes> InOriginalAttrs,const FCurveModel & InCurveModel)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021219)

Комментарий исходника

```
Returns the keys that have been removed - comparing InOriginalKeys to the current state of InCurveModel.
@return The keys that have been removed from InCurveModel
```

<a id="sym-1021233"></a>

## UE::CurveEditor::KeyRemoval::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.h, строка 51 · prototype

```
TArray<FKeyHandle> UE::CurveEditor::KeyRemoval::Diff(TConstArrayView<FKeyHandle> InOriginalKeys,const FCurveModel & InCurveModel)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021221)

Комментарий исходника

```
@return The keys that have been removed from InCurveModel.
```

<a id="sym-1021234"></a>

## UE::CurveEditor::KeyRemoval::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.h, строка 54 · prototype

```
void UE::CurveEditor::KeyRemoval::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FRemoveKeysChangeData & InDeltaChange,const double InCurrentSliderTime=0)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021223)

Комментарий исходника

```
Removes the keys in InDeltaChange from the curves.
```

<a id="sym-1021235"></a>

## UE::CurveEditor::KeyRemoval::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/KeyExistenceUtils.h, строка 58 · prototype

```
void UE::CurveEditor::KeyRemoval::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FRemoveKeysChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021225)

Комментарий исходника

```
Adds the keys in InDeltaChange to the curves.
```

<a id="sym-1021236"></a>

## UE::CurveEditor::MoveKeys::Private::CombineData

Source/Editor/CurveEditor/Private/Modification/Keys/MoveKeysChangeUtils.cpp, строка 14 · function

```
requires std::is_invocable_r_v<FKeyPosition,TTranslateOp,const FKeyPosition &,const FVector2f &> void UE::CurveEditor::MoveKeys::Private::CombineData(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FMoveKeysChangeData & InDeltaChange,TTranslateOp && InTranslateFunc)
```

AST · строки 14–44

```
20 Перебор — for (const TPair<FCurveModelID, FMoveKeysChangeData_PerCurve>& Pair : InDeltaChange.ChangedCurves)
22   Объявляет — const TUniquePtr<FCurveModel>* FoundCurveModel = InCurves.Find(Pair.Key);
23   Если (!FoundCurveModel || !FoundCurveModel->Get())
25     Переходит к следующей итерации — continue;
27   Объявляет — FCurveModel& CurveModel = *FoundCurveModel->Get();
29   Объявляет — const FMoveKeysChangeData_PerCurve& Data = Pair.Value;
30   Объявляет — const int32 Num = Data.Handles.Num();
31   Вызывает check(Data.Translations.Num() == Num)
33   Объявляет — TArray<FKeyPosition> CurrentPositions;
34   Вызывает CurrentPositions.SetNumUninitialized(Num)
35   Вызывает CurveModel.GetKeyPositions(Data.Handles, CurrentPositions)
37   Цикл — for (int32 Index = 0; Index < Data.Handles.Num(); ++Index)
39     Записывает в CurrentPositions[Index] значение InTranslateFunc(CurrentPositions[Index], Data.Translations[Index])
42   Вызывает CurveModel.SetKeyPositions(Data.Handles, CurrentPositions, EPropertyChangeType::ValueSet)
```

<a id="sym-1021237"></a>

## UE::CurveEditor::MoveKeys::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/MoveKeysChangeUtils.cpp, строка 46 · function

```
FMoveKeysChangeData_PerCurve UE::CurveEditor::MoveKeys::Diff(const TConstArrayView<FKeyHandle> InKeys,const TConstArrayView<FKeyPosition> InOriginal,const TConstArrayView<FKeyPosition> InTarget)
```

AST · строки 46–76

```
51 Вызывает SCOPED_CURVE_EDITOR_TRACE(Diff_MovedKeys)
53 Объявляет — const int32 Num = InKeys.Num();
54 Если (!ensure(InOriginal.Num() == Num && InTarget.Num() == Num))
56   Возвращает {}
59 Объявляет — FMoveKeysChangeData_PerCurve Result;
60 Вызывает Result.Handles.Reserve(Num)
61 Вызывает Result.Translations.Reserve(Num)
62 Цикл — for (int32 Index = 0; Index < Num; ++Index)
64   Объявляет — const FKeyPosition& Original = InOriginal[Index];
65   Объявляет — const FKeyPosition& Target = InTarget[Index];
66   Объявляет — const FVector2f Delta = FVector2f(Target.InputValue - Original.InputValue, Target.OutputValue - Original.OutputValue);
68   Если (!Delta.IsNearlyZero())
70     Вызывает Result.Handles.Add(InKeys[Index])
71     Вызывает Result.Translations.Add(Delta)
75 Возвращает Result
```

<a id="sym-1021238"></a>

## UE::CurveEditor::MoveKeys::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/MoveKeysChangeUtils.cpp, строка 78 · function

```
void UE::CurveEditor::MoveKeys::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FMoveKeysChangeData & InDeltaChange)
```

AST · строки 78–84

```
80 Вызывает Private::CombineData(InCurves, InDeltaChange, [](const FKeyPosition& Position, const FVector2f Delta) { return FKeyPosition(Position.InputValue + Delta.X, Position.OutputValue + Delta.Y); })
```

<a id="sym-1021239"></a>

## UE::CurveEditor::MoveKeys::ApplyChange::__anonf6a4bd6b0102

Source/Editor/CurveEditor/Private/Modification/Keys/MoveKeysChangeUtils.cpp, строка 81 · function

```
UE::CurveEditor::MoveKeys::ApplyChange::__anonf6a4bd6b0102(const FKeyPosition& Position, const FVector2f Delta)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — []
82 Возвращает FKeyPosition(Position.InputValue + Delta.X, Position.OutputValue + Delta.Y)
```

<a id="sym-1021240"></a>

## UE::CurveEditor::MoveKeys::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/MoveKeysChangeUtils.cpp, строка 86 · function

```
void UE::CurveEditor::MoveKeys::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FMoveKeysChangeData & InDeltaChange)
```

AST · строки 86–92

```
88 Вызывает Private::CombineData(InCurves, InDeltaChange, [](const FKeyPosition& Position, const FVector2f Delta) { return FKeyPosition(Position.InputValue - Delta.X, Position.OutputValue - Delta.Y); })
```

<a id="sym-1021241"></a>

## UE::CurveEditor::MoveKeys::RevertChange::__anonf6a4bd6b0202

Source/Editor/CurveEditor/Private/Modification/Keys/MoveKeysChangeUtils.cpp, строка 89 · function

```
UE::CurveEditor::MoveKeys::RevertChange::__anonf6a4bd6b0202(const FKeyPosition& Position, const FVector2f Delta)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает FKeyPosition(Position.InputValue - Delta.X, Position.OutputValue - Delta.Y)
```

<a id="sym-1021242"></a>

## UE::CurveEditor::MoveKeys::Diff

Source/Editor/CurveEditor/Private/Modification/Keys/MoveKeysChangeUtils.h, строка 27 · prototype

```
FMoveKeysChangeData_PerCurve UE::CurveEditor::MoveKeys::Diff(const TConstArrayView<FKeyHandle> InKeysBeforeChange,const TConstArrayView<FKeyPosition> InOriginal,const TConstArrayView<FKeyPosition> InTarget)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021237)

Комментарий исходника

```
Computes the delta change to get from InOriginal to InTarget.

@param InKeysBeforeChange The keys for which to check whether they have moved.
@param InOriginal The original positions of the keys.
@param InTarget The new positions of the keys.
```

<a id="sym-1021243"></a>

## UE::CurveEditor::MoveKeys::ApplyChange

Source/Editor/CurveEditor/Private/Modification/Keys/MoveKeysChangeUtils.h, строка 34 · prototype

```
void UE::CurveEditor::MoveKeys::ApplyChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FMoveKeysChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021238)

Комментарий исходника

```
Applies InDeltaChange to InCurves (redo).
```

<a id="sym-1021244"></a>

## UE::CurveEditor::MoveKeys::RevertChange

Source/Editor/CurveEditor/Private/Modification/Keys/MoveKeysChangeUtils.h, строка 37 · prototype

```
void UE::CurveEditor::MoveKeys::RevertChange(const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InCurves,const FMoveKeysChangeData & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021240)

Комментарий исходника

```
Reverts InDeltaChange from InCurves (undo).
```

<a id="sym-1021245"></a>

## UE::CurveEditor::IdCacheDetail::FindByOwner

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.cpp, строка 12 · function

```
TOptional<FCurveModelID> UE::CurveEditor::IdCacheDetail::FindByOwner(const FCurveModelIdCache & InCache,const FCurveMetaDataIdentifiers & InMetaData)
```

AST · строки 12–31

```
14 Объявляет — UObject* Owner = InMetaData.Owner.Get();
15 Объявляет — const TArray<FCurveModelID>* CurveIndices = InCache.OwnerToCurvesCache.Find(Owner);
16 Если (!CurveIndices)
18   Возвращает {}
21 Перебор — for (const FCurveModelID& CurveId : *CurveIndices)
23   Объявляет — const FCurveMetaDataIdentifiers* MetaData = FindMetaData(InCache, CurveId);
24   Если (MetaData && InMetaData == *MetaData)
26     Возвращает CurveId
30 Возвращает {}
```

<a id="sym-1021246"></a>

## UE::CurveEditor::IdCacheDetail::FindByLinearSearch

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.cpp, строка 33 · function

```
TOptional<FCurveModelID> UE::CurveEditor::IdCacheDetail::FindByLinearSearch(const FCurveModelIdCache & InCache,const FCurveMetaDataIdentifiers & InMetaData)
```

AST · строки 33–45

```
35 Цикл — for (int32 Index = 0; Index < InCache.CurveMetaData.Num(); ++Index)
37   Объявляет — const FCurveModelIdCache::FCurveData& Data = InCache.CurveMetaData[Index];
38   Если (Data.MetaData == InMetaData)
40     Возвращает Data.CurveId
44 Возвращает {}
```

<a id="sym-1021247"></a>

## UE::CurveEditor::IdCacheDetail::FindCurveId

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.cpp, строка 47 · function

```
TOptional<FCurveModelID> UE::CurveEditor::IdCacheDetail::FindCurveId(const FCurveModelIdCache & InCache,const FCurveMetaDataIdentifiers & InMetaData)
```

AST · строки 47–60

```
49 Если (const TOptional<FCurveModelID> OwnerSeachResult = FindByOwner(InCache, InMetaData))
51   Возвращает OwnerSeachResult
54 Если (const TOptional<FCurveModelID> SearchAllResult = FindByLinearSearch(InCache, InMetaData))
56   Возвращает SearchAllResult
59 Возвращает {}
```

<a id="sym-1021248"></a>

## UE::CurveEditor::IdCacheDetail::AddCurveModelId

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.cpp, строка 63 · function

```
int32 UE::CurveEditor::IdCacheDetail::AddCurveModelId(FCurveModelIdCache & InCache,FCurveModelIdCache::FCurveData InData)
```

AST · строки 63–72

```
65 Объявляет — const int32 InsertIndex = Algo::LowerBound(InCache.CurveMetaData, InData, [](const FCurveModelIdCache::FCurveData& Left, const FCurveModelIdCache::FCurveData& Right) { return Left.CurveId < Right.CurveId; });
70 Вызывает InCache.CurveMetaData.Insert(MoveTemp(InData), InsertIndex)
71 Возвращает InsertIndex
```

<a id="sym-1021249"></a>

## UE::CurveEditor::IdCacheDetail::AddCurveModelId::__anond9c5d1700102

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.cpp, строка 67 · function

```
UE::CurveEditor::IdCacheDetail::AddCurveModelId::__anond9c5d1700102(const FCurveModelIdCache::FCurveData& Left, const FCurveModelIdCache::FCurveData& Right)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — []
68 Возвращает Left.CurveId < Right.CurveId
```

<a id="sym-1021250"></a>

## UE::CurveEditor::InitCurveModelIdWithReusedOrNewId

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.cpp, строка 75 · function

```
FCurveModelID UE::CurveEditor::InitCurveModelIdWithReusedOrNewId(FCurveModelIdCache & InCache,FCurveModel & InCurveModel,const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InExistingCurves)
```

AST · строки 75–105

```
79 Вызывает SCOPED_CURVE_EDITOR_TRACE(GetOrInitCurveModelId)
80 Если (InCurveModel.GetId().IsSet())
82   Возвращает *InCurveModel.GetId()
85 Объявляет — FCurveMetaDataIdentifiers MetaData(InCurveModel);
86 Объявляет — const TOptional<FCurveModelID> ReusedId = IdCacheDetail::FindCurveId(InCache, MetaData);
87 Если (ReusedId // If this fails, adjust your curves to have unique identifier permutations (intention name, etc.), or call FCurveModel::InitCurveId before // FCurveEditor::AddCurve. Undo / redo operations may not work properly until you fix it. See CL description. && ensure(!InExistingCurves.Contains(*ReusedId)))
92   Вызывает InCurveModel.InitCurveId(*ReusedId)
93   Возвращает *ReusedId
96 Объявляет — UObject* Owner = MetaData.Owner.Get();
97 Объявляет — const FCurveModelID NewId = InCurveModel.GetOrInitId();
98 Вызывает IdCacheDetail::AddCurveModelId(InCache, { NewId, MoveTemp(MetaData)})
99 Если (Owner)
101   Объявляет — TArray<FCurveModelID>& Indices = InCache.OwnerToCurvesCache.FindOrAdd(Owner);
102   Вызывает Indices.Add(NewId)
104 Возвращает NewId
```

<a id="sym-1021251"></a>

## UE::CurveEditor::FindMetaData

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.cpp, строка 107 · function

```
const FCurveMetaDataIdentifiers * UE::CurveEditor::FindMetaData(const FCurveModelIdCache & InCache,const FCurveModelID & InCurveId)
```

AST · строки 107–114

```
109 Объявляет — const TArray<FCurveModelIdCache::FCurveData>& Data = InCache.CurveMetaData;
110 Объявляет — const int32 Index = Algo::BinarySearchBy(Data, InCurveId, [](const FCurveModelIdCache::FCurveData& InData){ return InData.CurveId; } );
113 Возвращает Data.IsValidIndex(Index) ? &Data[Index].MetaData : nullptr
```

<a id="sym-1021252"></a>

## UE::CurveEditor::FindMetaData::__anond9c5d1700202

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.cpp, строка 111 · function

```
UE::CurveEditor::FindMetaData::__anond9c5d1700202(const FCurveModelIdCache::FCurveData& InData)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает InData.CurveId
```

<a id="sym-1021253"></a>

## UE::CurveEditor::InitCurveModelIdWithReusedOrNewId

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.h, строка 64 · prototype

```
FCurveModelID UE::CurveEditor::InitCurveModelIdWithReusedOrNewId(FCurveModelIdCache & InCache,FCurveModel & InCurveModel,const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & InExistingCurves)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021250)

Комментарий исходника

```
Called by FCurveEditor::AddCurve to init the FCurveModelID for the new curve.
Tries to reuse an old FCurveModelID if matches the metadata of an old curve.
Priority order:
- Use InCurveModel's FCurveModel::CurveId, if set. 
- Search whether InCurveModel's metadata matches that of CurveMetaData in FCurveEditor in the past, then use the cached FCurveModelID.
- Generate a new ID and cache.

@param InCache Cache holding the metadata
@param InCurveModel The curve about to be added
@param InExistingCurves Curves that already exist. Used to handle clashing metadata (i.e. when InCurveModel's metadata already is in use)
```

<a id="sym-1021254"></a>

## UE::CurveEditor::FindMetaData

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelIdCache.h, строка 73 · prototype

```
const FCurveMetaDataIdentifiers * UE::CurveEditor::FindMetaData(const FCurveModelIdCache & InCache,const FCurveModelID & InCurveId)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021251)

Комментарий исходника

```
Performs binary search to metadata associated with InCurveId.
@return Metadata associated with InCurveId
```

<a id="sym-1021255"></a>

## UE::CurveEditor::FCurveModelLookUpArgs::GetCurveMetaData

Source/Editor/CurveEditor/Private/Modification/Resolution/CurveModelLookUpInfo.cpp, строка 10 · function

```
const FCurveMetaDataIdentifiers * UE::CurveEditor::FCurveModelLookUpArgs::GetCurveMetaData() const
```

AST · строки 10–15

```
12 Объявляет — FCurveModelIdCache* Cache = CurveEditor.GetCurveMetaDataCache();
13 Вызывает checkSlow(Cache)
14 Возвращает Cache ? FindMetaData(*Cache, CurveID) : nullptr
```

<a id="sym-1021256"></a>

## UE::CurveEditor::ResolveCurveModel

Source/Editor/CurveEditor/Private/Modification/Resolution/ResolveCurveModelPasskey.h, строка 10 · prototype

```
TUniquePtr<FCurveModel> UE::CurveEditor::ResolveCurveModel(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021258)

Комментарий исходника

```
Tries to re-create a FCurveModel that was in this FCurveEditor previously but has since been removed.
```

<a id="sym-1021257"></a>

## UE::CurveEditor::FResolveCurveModelPasskey::ResolveCurveModel

Source/Editor/CurveEditor/Private/Modification/Resolution/ResolveCurveModelPasskey.h, строка 19 · function

```
TUniquePtr<FCurveModel> UE::CurveEditor::FResolveCurveModelPasskey::ResolveCurveModel(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId)
```

Возвращает результат InCurveEditor.ResolveCurve с аргументами InCurveId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает InCurveEditor.ResolveCurve(InCurveId)
```

<a id="sym-1021258"></a>

## UE::CurveEditor::ResolveCurveModel

Source/Editor/CurveEditor/Private/Modification/Resolution/ResolveCurveModelPasskey.h, строка 25 · function

```
TUniquePtr<FCurveModel> UE::CurveEditor::ResolveCurveModel(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId)
```

Возвращает результат FResolveCurveModelPasskey::ResolveCurveModel с аргументами InCurveEditor, InCurveId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FResolveCurveModelPasskey::ResolveCurveModel(InCurveEditor, InCurveId)
```

<a id="sym-1021259"></a>

## UE::CurveEditor::FSelectionChangeCommand::Apply

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.cpp, строка 11 · function

```
void UE::CurveEditor::FSelectionChangeCommand::Apply(UObject * Object)
```

AST · строки 11–18

```
13 Если (const TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor())
15   Объявляет — const FScopedSelectionChangeEventSuppression SelectionChangedSuppressor(CurveEditor.ToSharedRef());
16   Вызывает ApplySelectionChange(CurveEditor->Selection, DeltaChange)
```

<a id="sym-1021260"></a>

## UE::CurveEditor::FSelectionChangeCommand::Revert

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.cpp, строка 20 · function

```
void UE::CurveEditor::FSelectionChangeCommand::Revert(UObject * Object)
```

AST · строки 20–27

```
22 Если (const TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor())
24   Объявляет — const FScopedSelectionChangeEventSuppression SelectionChangedSuppressor(CurveEditor.ToSharedRef());
25   Вызывает RevertSelectionChange(CurveEditor->Selection, DeltaChange)
```

<a id="sym-1021261"></a>

## UE::CurveEditor::FSelectionChangeCommand::GetSize

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.cpp, строка 29 · function

```
SIZE_T UE::CurveEditor::FSelectionChangeCommand::GetSize() const
```

AST · строки 29–32

```
31 Возвращает sizeof(FSelectionChangeCommand) + DeltaChange.GetAllocatedSize()
```

<a id="sym-1021262"></a>

## UE::CurveEditor::FSelectionChangeCommand::ToString

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.cpp, строка 34 · function

```
FString UE::CurveEditor::FSelectionChangeCommand::ToString() const
```

Возвращает результат TEXT с аргументами "FSelectionChangeCommand". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает TEXT("FSelectionChangeCommand")
```

<a id="sym-1021263"></a>

## UE::CurveEditor::FSelectionChangeCommand::__anon9c8c155b0102

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.h, строка 17 · function

```
UE::CurveEditor::FSelectionChangeCommand::__anon9c8c155b0102()
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — [InDeltaChange = MoveTemp(InDeltaChange)]
17 Вызывает InDeltaChange.Shrink()
17 Возвращает InDeltaChange
```

<a id="sym-1021264"></a>

## UE::CurveEditor::FSelectionChangeCommand::FSelectionChangeCommand

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.h, строка 15 · function

```
UE::CurveEditor::FSelectionChangeCommand::FSelectionChangeCommand(TSharedPtr<FCurveEditor> InCurveEditor,FSelectionDeltaChange InDeltaChange)
```

AST · строки 15–18

```
16 Инициализирует — : FCurveEditorCommandChange(MoveTemp(InCurveEditor)) , DeltaChange([InDeltaChange = MoveTemp(InDeltaChange)]() mutable { InDeltaChange.Shrink(); return InDeltaChange; }())
18 Пустое тело функции.
```

<a id="sym-1021265"></a>

## UE::CurveEditor::FSelectionChangeCommand::Apply

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.h, строка 21 · prototype

```
void UE::CurveEditor::FSelectionChangeCommand::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021259)

Комментарий исходника

```
~ Begin FChange Interface
```

<a id="sym-1021266"></a>

## UE::CurveEditor::FSelectionChangeCommand::Revert

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.h, строка 22 · prototype

```
void UE::CurveEditor::FSelectionChangeCommand::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021260)

<a id="sym-1021267"></a>

## UE::CurveEditor::FSelectionChangeCommand::GetSize

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.h, строка 23 · prototype

```
SIZE_T UE::CurveEditor::FSelectionChangeCommand::GetSize() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021261)

<a id="sym-1021268"></a>

## UE::CurveEditor::FSelectionChangeCommand::ToString

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeCommand.h, строка 24 · prototype

```
FString UE::CurveEditor::FSelectionChangeCommand::ToString() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021262)

<a id="sym-1021269"></a>

## UE::CurveEditor::SelectionDiffDetail::DetectMissingKeys

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 18 · function

```
requires std::is_invocable_r_v<TArray<TPair<FKeyHandle,ECurvePointType>> &,TGetKeyArray,FCurveSelectionDeltaChange &> void UE::CurveEditor::SelectionDiffDetail::DetectMissingKeys(const TMap<FCurveModelID,FKeyHandleSet> & InOriginalSelection,const FCurveEditorSelection & InTarget,FSelectionDeltaChange & OutDeltaChange,TGetKeyArray && InGetKeys)
```

AST · строки 18–62

```
23 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& OriginalCurvePair : InOriginalSelection)
25   Объявляет — const FCurveModelID& CurveId = OriginalCurvePair.Key;
26   Объявляет — const FKeyHandleSet& OriginalKeySet = OriginalCurvePair.Value;
27   Объявляет — const FKeyHandleSet* TargetKeySet = InTarget.FindForCurve(CurveId);
30   Если (OriginalKeySet.Num() == 0 && (!TargetKeySet || TargetKeySet->Num() == 0))
32     Переходит к следующей итерации — continue;
36   Если (!TargetKeySet // We'd expect that FindForCurve would have returned nullptr if Num() == 0 but we'll handle the case anyway. || TargetKeySet->Num() == 0)
40     Объявляет — FCurveSelectionDeltaChange& CurveChange = OutDeltaChange.ChangedCurves.Add(CurveId);
41     Объявляет — TArray<TPair<FKeyHandle, ECurvePointType>>& Keys = InGetKeys(CurveChange);
42     Вызывает Keys.Reserve(OriginalKeySet.Num())
43     Перебор — for (const FKeyHandle& RemovedKey : OriginalKeySet.AsArray())
45       Вызывает Keys.Emplace(RemovedKey, OriginalKeySet.PointType(RemovedKey))
47     Переходит к следующей итерации — continue;
51   Перебор — for (const FKeyHandle& OriginalKey : OriginalKeySet.AsArray())
54     Объявляет — const ECurvePointType PointType = OriginalKeySet.PointType(OriginalKey);
55     Если (!TargetKeySet->Contains(OriginalKey, PointType))
57       Объявляет — TArray<TPair<FKeyHandle, ECurvePointType>>& Keys = InGetKeys(OutDeltaChange.ChangedCurves.FindOrAdd(CurveId));
58       Вызывает Keys.Emplace(OriginalKey, PointType)
```

<a id="sym-1021270"></a>

## UE::CurveEditor::SelectionDiffDetail::AddKeysInternal

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 67 · function

```
void UE::CurveEditor::SelectionDiffDetail::AddKeysInternal(FCurveEditorSelection & Selection,FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys)
```

Передаёт управление KeySelection::FAddInternal с аргументами Selection, CurveID, PointType, Keys. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает KeySelection::FAddInternal(Selection, CurveID, PointType, Keys)
```

<a id="sym-1021271"></a>

## UE::CurveEditor::SelectionDiffDetail::SetSerialNumberInternal

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 72 · function

```
void UE::CurveEditor::SelectionDiffDetail::SetSerialNumberInternal(FCurveEditorSelection & Selection,uint32 NewSerialNumber)
```

Передаёт управление KeySelection::FSetSerialNumber с аргументами Selection, NewSerialNumber. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает KeySelection::FSetSerialNumber(Selection, NewSerialNumber)
```

<a id="sym-1021272"></a>

## UE::CurveEditor::SelectionDiffDetail::ModifySelection

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 79 · function

```
void UE::CurveEditor::SelectionDiffDetail::ModifySelection(FCurveEditorSelection & InOutChange,const FSelectionDeltaChange & InDeltaChange,TGetAddedKeys && InGetAddedKeys,TGetRemovedKeys && InGetRemovedKeys)
```

AST · строки 79–99

```
83 Перебор — for (const TPair<FCurveModelID, FCurveSelectionDeltaChange>& ChangePair : InDeltaChange.ChangedCurves)
85   Объявляет — const FCurveModelID& CurveId = ChangePair.Key;
86   Объявляет — const TArray<TPair<FKeyHandle, ECurvePointType>>& AddedKeys = InGetAddedKeys(ChangePair.Value);
87   Объявляет — const TArray<TPair<FKeyHandle, ECurvePointType>>& RemovedKeys = InGetRemovedKeys(ChangePair.Value);
89   Перебор — for (const TPair<FKeyHandle, ECurvePointType>& RemovedPair : RemovedKeys)
91     Вызывает InOutChange.Remove(CurveId, RemovedPair.Value, RemovedPair.Key)
93   Перебор — for (const TPair<FKeyHandle, ECurvePointType>& AddedPair : AddedKeys)
95     Объявляет — const TConstArrayView<FKeyHandle> Keys(&AddedPair.Key, 1);
96     Вызывает AddKeysInternal(InOutChange, CurveId, AddedPair.Value, Keys)
```

<a id="sym-1021273"></a>

## UE::CurveEditor::DiffSelection

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 102 · function

```
FSelectionDeltaChange UE::CurveEditor::DiffSelection(const FCurveEditorSelection & InOriginal,const FCurveEditorSelection & InTarget)
```

AST · строки 102–123

```
104 Объявляет — FSelectionDeltaChange DeltaChange;
105 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& OriginalSelection = InOriginal.GetAll();
106 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& TargetSelection = InTarget.GetAll();
109 Вызывает SelectionDiffDetail::DetectMissingKeys(OriginalSelection, InTarget, DeltaChange, [](FCurveSelectionDeltaChange& CurveChanges) -> TArray<TPair<FKeyHandle, ECurvePointType>>& { return CurveChanges.RemovedKeys; } )
114 Вызывает SelectionDiffDetail::DetectMissingKeys(TargetSelection, InOriginal, DeltaChange, [](FCurveSelectionDeltaChange& CurveChanges) -> TArray<TPair<FKeyHandle, ECurvePointType>>& { return CurveChanges.AddedKeys; } )
119 Записывает в DeltaChange.OldSerialNumber значение InOriginal.GetSerialNumber()
120 Записывает в DeltaChange.NewSerialNumber значение InTarget.GetSerialNumber()
122 Возвращает DeltaChange
```

<a id="sym-1021274"></a>

## UE::CurveEditor::DiffSelection::__anon3579b9480102

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 111 · function

```
TArray<TPair<FKeyHandle,ECurvePointType>> & UE::CurveEditor::DiffSelection::__anon3579b9480102(FCurveSelectionDeltaChange& CurveChanges)
```

Лямбда AST · строки 111–111

```
110 Захват лямбды — []
111 Возвращает CurveChanges.RemovedKeys
```

<a id="sym-1021275"></a>

## UE::CurveEditor::DiffSelection::__anon3579b9480202

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 116 · function

```
TArray<TPair<FKeyHandle,ECurvePointType>> & UE::CurveEditor::DiffSelection::__anon3579b9480202(FCurveSelectionDeltaChange& CurveChanges)
```

Лямбда AST · строки 116–116

```
115 Захват лямбды — []
116 Возвращает CurveChanges.AddedKeys
```

<a id="sym-1021276"></a>

## UE::CurveEditor::ApplySelectionChange

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 125 · function

```
void UE::CurveEditor::ApplySelectionChange(FCurveEditorSelection & InOutChange,const FSelectionDeltaChange & InDeltaChange)
```

AST · строки 125–133

```
127 Вызывает SelectionDiffDetail::ModifySelection(InOutChange, InDeltaChange, [](const FCurveSelectionDeltaChange& CurveChange){ return CurveChange.AddedKeys; }, [](const FCurveSelectionDeltaChange& CurveChange){ return CurveChange.RemovedKeys; } )
132 Вызывает SelectionDiffDetail::SetSerialNumberInternal(InOutChange, InDeltaChange.NewSerialNumber)
```

<a id="sym-1021277"></a>

## UE::CurveEditor::ApplySelectionChange::__anon3579b9480302

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 128 · function

```
UE::CurveEditor::ApplySelectionChange::__anon3579b9480302(const FCurveSelectionDeltaChange& CurveChange)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — []
128 Возвращает CurveChange.AddedKeys
```

<a id="sym-1021278"></a>

## UE::CurveEditor::ApplySelectionChange::__anon3579b9480402

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 129 · function

```
UE::CurveEditor::ApplySelectionChange::__anon3579b9480402(const FCurveSelectionDeltaChange& CurveChange)
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — []
129 Возвращает CurveChange.RemovedKeys
```

<a id="sym-1021279"></a>

## UE::CurveEditor::RevertSelectionChange

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 135 · function

```
void UE::CurveEditor::RevertSelectionChange(FCurveEditorSelection & InOutChange,const FSelectionDeltaChange & InDeltaChange)
```

AST · строки 135–144

```
137 Вызывает SelectionDiffDetail::ModifySelection(InOutChange, InDeltaChange, // Swapping added and removed keys here effectively reverts the change. [](const FCurveSelectionDeltaChange& CurveChange){ return CurveChange.RemovedKeys; }, [](const FCurveSelectionDeltaChange& CurveChange){ return CurveChange.AddedKeys; } )
143 Вызывает SelectionDiffDetail::SetSerialNumberInternal(InOutChange, InDeltaChange.OldSerialNumber)
```

<a id="sym-1021280"></a>

## UE::CurveEditor::RevertSelectionChange::__anon3579b9480502

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 139 · function

```
UE::CurveEditor::RevertSelectionChange::__anon3579b9480502(const FCurveSelectionDeltaChange& CurveChange)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — []
139 Возвращает CurveChange.RemovedKeys
```

<a id="sym-1021281"></a>

## UE::CurveEditor::RevertSelectionChange::__anon3579b9480602

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.cpp, строка 140 · function

```
UE::CurveEditor::RevertSelectionChange::__anon3579b9480602(const FCurveSelectionDeltaChange& CurveChange)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — []
140 Возвращает CurveChange.AddedKeys
```

<a id="sym-1021282"></a>

## UE::CurveEditor::DiffSelection

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.h, строка 17 · prototype

```
FSelectionDeltaChange UE::CurveEditor::DiffSelection(const FCurveEditorSelection & InOriginal,const FCurveEditorSelection & InTarget)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021273)

Комментарий исходника

```
Computes the delta change to get from InOriginal to InTarget.
```

<a id="sym-1021283"></a>

## UE::CurveEditor::ApplySelectionChange

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.h, строка 20 · prototype

```
void UE::CurveEditor::ApplySelectionChange(FCurveEditorSelection & InOutChange,const FSelectionDeltaChange & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021276)

Комментарий исходника

```
Applies InDeltaChange to InOutSelection (redo operation).
```

<a id="sym-1021284"></a>

## UE::CurveEditor::RevertSelectionChange

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.h, строка 22 · prototype

```
void UE::CurveEditor::RevertSelectionChange(FCurveEditorSelection & InOutChange,const FSelectionDeltaChange & InDeltaChange)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021279)

Комментарий исходника

```
Reverts InDeltaChange from InOutSelection (undo operation).
```

<a id="sym-1021285"></a>

## UE::CurveEditor::SelectionDiffDetail::AddKeysInternal

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.h, строка 25 · prototype

```
void UE::CurveEditor::SelectionDiffDetail::AddKeysInternal(FCurveEditorSelection &,FCurveModelID,ECurvePointType,TArrayView<const FKeyHandle>)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021270)

Комментарий исходника

```
Private - needed for FAddInternal.
```

<a id="sym-1021286"></a>

## UE::CurveEditor::SelectionDiffDetail::SetSerialNumberInternal

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionChangeUtils.h, строка 26 · prototype

```
void UE::CurveEditor::SelectionDiffDetail::SetSerialNumberInternal(FCurveEditorSelection & Selection,uint32 NewSerialNumber)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021271)

<a id="sym-1021287"></a>

## UE::CurveEditor::FCurveSelectionDeltaChange::GetAllocatedSize

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionDeltaChange.h, строка 26 · function

```
SIZE_T UE::CurveEditor::FCurveSelectionDeltaChange::GetAllocatedSize() const
```

AST · строки 26–29

```
28 Возвращает AddedKeys.GetAllocatedSize() + RemovedKeys.GetAllocatedSize()
```

<a id="sym-1021288"></a>

## UE::CurveEditor::FCurveSelectionDeltaChange::Shrink

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionDeltaChange.h, строка 32 · function

```
void UE::CurveEditor::FCurveSelectionDeltaChange::Shrink()
```

AST · строки 32–36

```
34 Вызывает AddedKeys.Shrink()
35 Вызывает RemovedKeys.Shrink()
```

<a id="sym-1021289"></a>

## UE::CurveEditor::FSelectionDeltaChange::HasChanges

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionDeltaChange.h, строка 50 · function

```
bool UE::CurveEditor::FSelectionDeltaChange::HasChanges() const
```

AST · строки 50–50

```
50 Возвращает !ChangedCurves.IsEmpty() || OldSerialNumber != NewSerialNumber
```

<a id="sym-1021290"></a>

## UE::CurveEditor::FSelectionDeltaChange::operator bool

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionDeltaChange.h, строка 51 · function

```
UE::CurveEditor::FSelectionDeltaChange::operator bool() const
```

Возвращает результат HasChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–51

```
51 Возвращает HasChanges()
```

<a id="sym-1021291"></a>

## UE::CurveEditor::FSelectionDeltaChange::GetAllocatedSize

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionDeltaChange.h, строка 53 · function

```
SIZE_T UE::CurveEditor::FSelectionDeltaChange::GetAllocatedSize() const
```

AST · строки 53–60

```
55 Возвращает ChangedCurves.GetAllocatedSize() + Algo::TransformAccumulate(ChangedCurves, [](const TPair<FCurveModelID, FCurveSelectionDeltaChange>& Pair) { return Pair.Value.GetAllocatedSize(); }, 0)
```

<a id="sym-1021292"></a>

## UE::CurveEditor::FSelectionDeltaChange::GetAllocatedSize::__anon956b25e60102

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionDeltaChange.h, строка 57 · function

```
UE::CurveEditor::FSelectionDeltaChange::GetAllocatedSize::__anon956b25e60102(const TPair<FCurveModelID, FCurveSelectionDeltaChange>& Pair)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — []
58 Возвращает Pair.Value.GetAllocatedSize()
```

<a id="sym-1021293"></a>

## UE::CurveEditor::FSelectionDeltaChange::Shrink

Source/Editor/CurveEditor/Private/Modification/Selection/SelectionDeltaChange.h, строка 63 · function

```
void UE::CurveEditor::FSelectionDeltaChange::Shrink()
```

AST · строки 63–70

```
65 Вызывает ChangedCurves.Shrink()
66 Перебор — for (TPair<FCurveModelID, FCurveSelectionDeltaChange>& Pair : ChangedCurves)
68   Вызывает Pair.Value.Shrink()
```

<a id="sym-1021294"></a>

## UE::CurveEditor::FTransactionManager::FTransactionManager

Source/Editor/CurveEditor/Private/Modification/TransactionManager.cpp, строка 15 · function

```
UE::CurveEditor::FTransactionManager::FTransactionManager(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 15–19

```
16 Инициализирует — : DummyTransactionObject(NewObject<UCurveEditorTransactionObject>(GetTransientPackage(), UCurveEditorTransactionObject::StaticClass(), NAME_None, RF_Transient | RF_Transactional))
18 Записывает в DummyTransactionObject->OwningCurveEditor значение MoveTemp(InCurveEditor)
```

<a id="sym-1021295"></a>

## UE::CurveEditor::FTransactionManager::AppendCurveChange

Source/Editor/CurveEditor/Private/Modification/TransactionManager.cpp, строка 21 · function

```
void UE::CurveEditor::FTransactionManager::AppendCurveChange(UObject * InObject,FGenericCurveChangeData InChange,const FText & InDescription) const
```

AST · строки 21–41

```
23 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = DummyTransactionObject->OwningCurveEditor.Pin())
29   Объявляет — const FGenericCurveChangeData CopiedChange = OnCurvesChangedDelegate.IsBound() ? InChange : FGenericCurveChangeData();
32   Объявляет — const FScopedTransaction Transaction(InDescription);
33   Вызывает AppendChange( InObject, MakeUnique<FGenericCurveChangeCommand>(CurveEditorPin.ToSharedRef(), MoveTemp(InChange)), InDescription )
39   Вызывает OnCurvesChangedDelegate.Broadcast(CopiedChange)
```

<a id="sym-1021296"></a>

## UE::CurveEditor::FTransactionManager::AppendCurveChange

Source/Editor/CurveEditor/Private/Modification/TransactionManager.cpp, строка 43 · function

```
void UE::CurveEditor::FTransactionManager::AppendCurveChange(FGenericCurveChangeData InChange,const FText & InDescription) const
```

AST · строки 43–46

```
45 Вызывает AppendCurveChange(DummyTransactionObject, MoveTemp(InChange), InDescription)
```

<a id="sym-1021297"></a>

## UE::CurveEditor::FTransactionManager::AppendChange

Source/Editor/CurveEditor/Private/Modification/TransactionManager.cpp, строка 48 · function

```
void UE::CurveEditor::FTransactionManager::AppendChange(UObject * InObject,TUniquePtr<FCurveEditorCommandChange> InChange,const FText & InDescription) const
```

AST · строки 48–58

```
50 Объявляет — const FScopedTransaction Transaction(InDescription);
51 Если (GUndo // GUndo can be reset by external systems, e.g. during world tear down. && ensure(InChange))
54   Вызывает GUndo->StoreUndo(InObject, MoveTemp(InChange))
56   Вызывает OnCommandAppendedDelegate.Broadcast()
```

<a id="sym-1021298"></a>

## UE::CurveEditor::FTransactionManager::AppendChange

Source/Editor/CurveEditor/Private/Modification/TransactionManager.cpp, строка 60 · function

```
void UE::CurveEditor::FTransactionManager::AppendChange(TUniquePtr<FCurveEditorCommandChange> InChange,const FText & InDescription) const
```

AST · строки 60–63

```
62 Вызывает AppendChange(DummyTransactionObject, MoveTemp(InChange), InDescription)
```

<a id="sym-1021299"></a>

## UE::CurveEditor::FTransactionManager::AddReferencedObjects

Source/Editor/CurveEditor/Private/Modification/TransactionManager.cpp, строка 65 · function

```
void UE::CurveEditor::FTransactionManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами DummyTransactionObject. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Collector.AddReferencedObject(DummyTransactionObject)
```

<a id="sym-1021300"></a>

## UE::CurveEditor::FTransactionManager::GetReferencerName

Source/Editor/CurveEditor/Private/Modification/TransactionManager.cpp, строка 70 · function

```
FString UE::CurveEditor::FTransactionManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTransactionManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TEXT("FTransactionManager")
```

<a id="sym-1021301"></a>

## UE::CurveEditor::FModifyCurveObjectDetector::FModifyCurveObjectDetector

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.cpp, строка 12 · function

```
UE::CurveEditor::FModifyCurveObjectDetector::FModifyCurveObjectDetector(TWeakPtr<FCurveEditor> InCurveEditor,EModifyDetectionLevel InLevel,FString InWarningMessage,TArray<FCurveModelID> InTrackedCurves)
```

AST · строки 12–21

```
15 Инициализирует — : WeakCurveEditor(MoveTemp(InCurveEditor)) , TrackedCurves(MoveTemp(InTrackedCurves)) , DetectionLevel(InLevel) , WarningMessage(MoveTemp(InWarningMessage))
20 Вызывает FCoreUObjectDelegates::OnObjectModified.AddRaw(this, &FModifyCurveObjectDetector::OnObjectModified)
```

<a id="sym-1021302"></a>

## UE::CurveEditor::__anon352feed40102

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.cpp, строка 31 · function

```
UE::CurveEditor::__anon352feed40102
```

Лямбда AST · строки 31–35

```
30 Захват лямбды — [&InSnapshot]
32 Объявляет — TArray<FCurveModelID> Curves;
33 Вызывает InSnapshot.CurveData.GenerateKeyArray(Curves)
34 Возвращает Curves
```

<a id="sym-1021303"></a>

## UE::CurveEditor::FModifyCurveObjectDetector::FModifyCurveObjectDetector

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.cpp, строка 23 · function

```
UE::CurveEditor::FModifyCurveObjectDetector::FModifyCurveObjectDetector(TWeakPtr<FCurveEditor> InCurveEditor,EModifyDetectionLevel InLevel,FString InWarningMessage,const FCurvesSnapshot & InSnapshot)
```

AST · строки 23–36

```
26 Инициализирует — : FModifyCurveObjectDetector( MoveTemp(InCurveEditor), InLevel, MoveTemp(InWarningMessage), [&InSnapshot] { TArray<FCurveModelID> Curves; InSnapshot.CurveData.GenerateKeyArray(Curves); return Curves; }())
36 Пустое тело функции.
```

<a id="sym-1021304"></a>

## UE::CurveEditor::FModifyCurveObjectDetector::~FModifyCurveObjectDetector

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.cpp, строка 38 · function

```
UE::CurveEditor::FModifyCurveObjectDetector::~FModifyCurveObjectDetector()
```

Передаёт управление FCoreUObjectDelegates::OnObjectModified.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FCoreUObjectDelegates::OnObjectModified.RemoveAll(this)
```

<a id="sym-1021305"></a>

## UE::CurveEditor::FModifyCurveObjectDetector::OnObjectModified

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.cpp, строка 43 · function

```
void UE::CurveEditor::FModifyCurveObjectDetector::OnObjectModified(UObject * Object) const
```

AST с фрагментами · строки 43–64

```
45 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
46 Если (!Object || !CurveEditorPin || DetectionLevel == EModifyDetectionLevel::None)
48   Завершает вызов без значения
51 Объявляет — const int32 bWasModified = Algo::AnyOf(CurveEditorPin->GetCurves(), [Object](const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& Pair) { return Pair.Value && Pair.Value->GetOwningObject() == Object; });
55 Выбор ветви — switch (DetectionLevel)
57   Ветка EnsureAlways
57     Вызывает ensureAlways(!bWasModified)
57     Операция — [[fallthrough]];
58   Ветка Ensure
58     Вызывает ensure(!bWasModified)
59   Ветка Warn
59     Вызывает UE_CLOGF(bWasModified, LogCurveEditor, Warning, "%ls", *WarningMessage)
61   Ветка None
61     Операция — [[fallthrough]];
62   Ветка default
62     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1021306"></a>

## UE::CurveEditor::FModifyCurveObjectDetector::OnObjectModified::__anon352feed40202

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.cpp, строка 52 · function

```
UE::CurveEditor::FModifyCurveObjectDetector::OnObjectModified::__anon352feed40202(const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& Pair)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [Object]
53 Возвращает Pair.Value && Pair.Value->GetOwningObject() == Object
```

<a id="sym-1021307"></a>

## UE::CurveEditor::FModifyCurveObjectDetector::FModifyCurveObjectDetector

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.h, строка 25 · prototype

```
UE::CurveEditor::FModifyCurveObjectDetector::FModifyCurveObjectDetector(TWeakPtr<FCurveEditor> InCurveEditor,EModifyDetectionLevel InLevel,FString InWarningMessage,TArray<FCurveModelID> InTrackedCurves)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021301)

<a id="sym-1021308"></a>

## UE::CurveEditor::FModifyCurveObjectDetector::FModifyCurveObjectDetector

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.h, строка 29 · prototype

```
UE::CurveEditor::FModifyCurveObjectDetector::FModifyCurveObjectDetector(TWeakPtr<FCurveEditor> InCurveEditor,EModifyDetectionLevel InLevel,FString InWarningMessage,const FCurvesSnapshot & InSnapshot)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021303)

<a id="sym-1021309"></a>

## UE::CurveEditor::FModifyCurveObjectDetector::~FModifyCurveObjectDetector

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.h, строка 34 · prototype

```
UE::CurveEditor::FModifyCurveObjectDetector::~FModifyCurveObjectDetector()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021304)

<a id="sym-1021310"></a>

## UE::CurveEditor::FModifyCurveObjectDetector::OnObjectModified

Source/Editor/CurveEditor/Private/Modification/Utils/ModifyCurveObjectDetector.h, строка 49 · prototype

```
void UE::CurveEditor::FModifyCurveObjectDetector::OnObjectModified(UObject * Object) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021305)

<a id="sym-1021311"></a>

## UE::CurveEditor::FScopedChangeBase::FScopedChangeBase

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedChangeBase.cpp, строка 10 · function

```
UE::CurveEditor::FScopedChangeBase::FScopedChangeBase(TWeakPtr<FCurveEditor> InCurveEditor,const FText & InDescription)
```

AST · строки 10–14

```
11 Инициализирует — : WeakCurveEditor(MoveTemp(InCurveEditor)) , Description(InDescription) , bWasStartedInTransaction(GUndo != nullptr)
14 Пустое тело функции.
```

<a id="sym-1021312"></a>

## UE::CurveEditor::FScopedChangeBase::IsCancelled

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedChangeBase.cpp, строка 16 · function

```
bool UE::CurveEditor::FScopedChangeBase::IsCancelled() const
```

AST · строки 16–19

```
18 Возвращает bIsCancelled || (GUndo == nullptr && bWasStartedInTransaction)
```

<a id="sym-1021313"></a>

## UE::CurveEditor::FScopedChangeBase::TryAppendCommand

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedChangeBase.cpp, строка 21 · function

```
void UE::CurveEditor::FScopedChangeBase::TryAppendCommand(TUniquePtr<FCurveEditorCommandChange> InCommand) const
```

AST · строки 21–28

```
23 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
24 Если (CurveEditorPin && !IsCancelled())
26   Вызывает CurveEditorPin->GetTransactionManager()->AppendChange(MoveTemp(InCommand), Description)
```

<a id="sym-1021314"></a>

## UE::CurveEditor::ForEachCurve

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedCurveChange.cpp, строка 43 · function

```
requires std::is_invocable_v<TCallback,FCurveModel &> void UE::CurveEditor::ForEachCurve(FCurveEditor & InCurveEditorPin,const FCurveChangeDiff & InChangeDiff,TCallback && InCallback)
```

AST · строки 43–52

```
45 Перебор — for (const TPair<FCurveModelID, FCurveDiffingData>& Pair : InChangeDiff.GetSnapshot().CurveData)
47   Если (FCurveModel* CurveModel = InCurveEditorPin.FindCurve(Pair.Key))
49     Вызывает InCallback(*CurveModel)
```

<a id="sym-1021315"></a>

## UE::CurveEditor::FScopedCurveChange::FScopedCurveChange

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedCurveChange.cpp, строка 54 · function

```
UE::CurveEditor::FScopedCurveChange::FScopedCurveChange(TWeakPtr<FCurveEditor> InCurveEditor,FCurveChangeDiff InKeyChangeDiff,const FText & InDescription,EScopedKeyChangeFlags InFlags)
```

AST · строки 54–88

```
57 Инициализирует — : FScopedChangeBase(MoveTemp(InCurveEditor), InDescription.IsEmpty() ? NSLOCTEXT("CurveEditor", "ChangeKeys", "Change Keys") : InDescription) , Transaction(Description) , ChangeDiff(MoveTemp(InKeyChangeDiff)) , Flags(InFlags) // Calling Modify() on the FCurveModel's owning objects during FScopedCurveChange can cause subtle undo bugs. // The intention here is to alert developers of that happening and fix it. // @see class doc string , CurveModificationDetector(CVarUseNewUndoSystem.GetValueOnAnyThread() ? MakePimpl<FModifyCurveObjectDetector>( WeakCurveEditor, static_cast<EModifyDetectionLevel>(CVarModifyDetectionLevel.GetValueOnAnyThread()), ModifyDetectionWarning, ChangeDiff.GetSnapshot()) : nullptr )
70 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
71 Если (!ensure(CurveEditorPin))
73   Завершает вызов без значения
76 Если (CVarUseNewUndoSystem.GetValueOnAnyThread())
81   Вызывает ForEachCurve(*CurveEditorPin, ChangeDiff, [](FCurveModel& CurveModel){ CurveModel.OpenChangeScope(); })
83 Иначе
86   Вызывает ForEachCurve(*CurveEditorPin, ChangeDiff, [](FCurveModel& CurveModel){ CurveModel.Modify(); })
```

<a id="sym-1021316"></a>

## UE::CurveEditor::FScopedCurveChange::FScopedCurveChange::__anon859cc65f0102

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedCurveChange.cpp, строка 81 · function

```
UE::CurveEditor::FScopedCurveChange::FScopedCurveChange::__anon859cc65f0102(FCurveModel& CurveModel)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — []
81 Вызывает CurveModel.OpenChangeScope()
```

<a id="sym-1021317"></a>

## UE::CurveEditor::FScopedCurveChange::FScopedCurveChange::__anon859cc65f0202

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedCurveChange.cpp, строка 86 · function

```
UE::CurveEditor::FScopedCurveChange::FScopedCurveChange::__anon859cc65f0202(FCurveModel& CurveModel)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — []
86 Вызывает CurveModel.Modify()
```

<a id="sym-1021318"></a>

## UE::CurveEditor::FScopedCurveChange::FScopedCurveChange

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedCurveChange.cpp, строка 90 · function

```
UE::CurveEditor::FScopedCurveChange::FScopedCurveChange(FCurvesSnapshotBuilder InDataToDiff,const FText & InDescription,EScopedKeyChangeFlags InFlags)
```

AST · строки 90–98

```
93 Инициализирует — : FScopedCurveChange( InDataToDiff.WeakCurveEditor, FCurveChangeDiff(InDataToDiff.WeakCurveEditor, MoveTemp(InDataToDiff.Snapshot), InDataToDiff.CapturedDataFlags), InDescription, InFlags )
98 Пустое тело функции.
```

<a id="sym-1021319"></a>

## UE::CurveEditor::FScopedCurveChange::~FScopedCurveChange

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedCurveChange.cpp, строка 100 · function

```
UE::CurveEditor::FScopedCurveChange::~FScopedCurveChange()
```

AST · строки 100–106

```
102 Если (CVarUseNewUndoSystem.GetValueOnAnyThread())
104   Вызывает FinalizeChangesForNewUndoSystem()
```

<a id="sym-1021320"></a>

## UE::CurveEditor::FScopedCurveChange::FinalizeChangesForNewUndoSystem

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedCurveChange.cpp, строка 108 · function

```
void UE::CurveEditor::FScopedCurveChange::FinalizeChangesForNewUndoSystem()
```

AST с фрагментами · строки 108–160

```
110 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
111 Если (!CurveEditorPin)
113   Завершает вызов без значения
119 Операция — ON_SCOPE_EXIT { CurveModificationDetector.Reset()
122 Вызывает ForEachCurve(*CurveEditorPin, ChangeDiff, [](FCurveModel& CurveModel){ CurveModel.CloseChangeScope(); })
```

<a id="sym-1021321"></a>

## UE::CurveEditor::FScopedCurveChange::FinalizeChangesForNewUndoSystem::__anon859cc65f0302

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedCurveChange.cpp, строка 122 · function

```
UE::CurveEditor::FScopedCurveChange::FinalizeChangesForNewUndoSystem::__anon859cc65f0302()
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Вызывает CurveModel.CloseChangeScope()
```

<a id="sym-1021322"></a>

## UE::CurveEditor::FScopedCurveChange::FinalizeChangesForNewUndoSystem::__anon859cc65f0402

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedCurveChange.cpp, строка 139 · function

```
UE::CurveEditor::FScopedCurveChange::FinalizeChangesForNewUndoSystem::__anon859cc65f0402(SIZE_T InAllocationSize)
```

Лямбда AST · строки 139–146

```
138 Захват лямбды — [this, &TimeMeasurement]
140 Вызывает UE_CLOGF(CVarLogUndoKeyChangeSize.GetValueOnAnyThread(), LogCurveEditor, Log, "Change'%ls' --- Undo size: %ls ---\t Diff: Time %f ms, %ls", GUndo ? *GUndo->GetContext().Title.ToString() : *Description.ToString(), *FText::AsMemory(InAllocationSize).ToString(), FTimespan::FromSeconds(TimeMeasurement.GetTime()).GetTotalMilliseconds(), *DumpSnapshotPerfData(ChangeDiff.GetSnapshot(), ECurvesSnapshotPerfFlags::All) )
```

<a id="sym-1021323"></a>

## UE::CurveEditor::FScopedSelectionChange::FScopedSelectionChange

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedSelectionChange.cpp, строка 14 · function

```
UE::CurveEditor::FScopedSelectionChange::FScopedSelectionChange(TWeakPtr<FCurveEditor> InCurveEditor,EScopedSelectionChangeFlags InFlags)
```

AST · строки 14–16

```
15 Инициализирует — : FScopedSelectionChange(MoveTemp(InCurveEditor), LOCTEXT("ChangeSelection", "Change selection"), InFlags)
16 Пустое тело функции.
```

<a id="sym-1021324"></a>

## UE::CurveEditor::FScopedSelectionChange::FScopedSelectionChange

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedSelectionChange.cpp, строка 18 · function

```
UE::CurveEditor::FScopedSelectionChange::FScopedSelectionChange(TWeakPtr<FCurveEditor> InCurveEditor,const FText & InDescription,EScopedSelectionChangeFlags InFlags)
```

AST · строки 18–35

```
19 Инициализирует — : FScopedChangeBase(MoveTemp(InCurveEditor), InDescription) , Flags(InFlags)
23 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
24 Если (!CurveEditorPin)
26   Завершает вызов без значения
29 Записывает в OriginalSelection значение CurveEditorPin->Selection
31 Если (EnumHasAnyFlags(Flags, EScopedSelectionChangeFlags::SuppressOnSelectionChangedEvent))
33   Вызывает SelectionChangedSuppressor.Emplace(CurveEditorPin.ToSharedRef())
```

<a id="sym-1021325"></a>

## UE::CurveEditor::FScopedSelectionChange::~FScopedSelectionChange

Source/Editor/CurveEditor/Private/Modification/Utils/ScopedSelectionChange.cpp, строка 37 · function

```
UE::CurveEditor::FScopedSelectionChange::~FScopedSelectionChange()
```

AST · строки 37–74

```
39 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
40 Если (IsCancelled() || !CurveEditorPin)
42   Завершает вызов без значения
46 Объявляет — const bool bRevertOnCancelled = EnumHasAnyFlags(Flags, EScopedSelectionChangeFlags::RevertOnCancel);
47 Объявляет — const bool bHasBeenCancelled = IsCancelled();
48 Если (bHasBeenCancelled && !bRevertOnCancelled)
50   Завершает вызов без значения
53 Объявляет — FSelectionDeltaChange DeltaChange = DiffSelection(OriginalSelection, CurveEditorPin->Selection);
54 Если (!DeltaChange)
56   Завершает вызов без значения
59 Если (!bHasBeenCancelled)
62   Объявляет — const FScopedTransaction Transaction(Description);
64   Вызывает TryAppendCommand(MakeUnique<FSelectionChangeCommand>(CurveEditorPin, MoveTemp(DeltaChange)))
68   Вызывает SelectionChangedSuppressor.Reset()
70 Иначе
72   Вызывает RevertSelectionChange(CurveEditorPin->Selection, DeltaChange)
```

<a id="sym-1021326"></a>

## UE::CurveEditor::RichModelDetail::IsAuto

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 36 · function

```
bool UE::CurveEditor::RichModelDetail::IsAuto(ERichCurveTangentMode TangentMode)
```

AST · строки 36–39

```
38 Возвращает (TangentMode == RCTM_Auto || TangentMode == RCTM_SmartAuto)
```

<a id="sym-1021327"></a>

## UE::CurveEditor::RichModelDetail::GetKeyAttributes

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 54 · function

```
void UE::CurveEditor::RichModelDetail::GetKeyAttributes(const FRichCurve & InRichCurve,TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes)
```

AST · строки 54–111

```
60 Объявляет — const TArray<FRichCurveKey>& AllKeys = InRichCurve.GetConstRefOfKeys();
61 Если (AllKeys.Num() == 0)
63   Завершает вызов без значения
66 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
68   Если (InRichCurve.IsKeyHandleValid(InKeys[Index]))
70     Объявляет — const FRichCurveKey& ThisKey = InRichCurve.GetKeyRef(InKeys[Index]);
71     Объявляет — FKeyAttributes& Attributes = OutAttributes[Index];
73     Вызывает Attributes.SetInterpMode(ThisKey.InterpMode)
76     Объявляет — const FKeyHandle PreviousKeyHandle = InRichCurve.GetPreviousKey(InKeys[Index]);
77     Объявляет — const bool bGetArriveTangent = bAllAttributes && InRichCurve.IsKeyHandleValid(PreviousKeyHandle) && InRichCurve.GetKeyRef(PreviousKeyHandle).InterpMode == RCIM_Cubic;
79     Если (bGetArriveTangent)
81       Вызывает Attributes.SetArriveTangent(ThisKey.ArriveTangent)
84     Если (ThisKey.InterpMode != RCIM_Constant && ThisKey.InterpMode != RCIM_Linear)
86       Вызывает Attributes.SetTangentMode(ThisKey.TangentMode)
90       Если (!bAllAttributes && IsAuto(ThisKey.TangentMode))
92         Переходит к следующей итерации — continue;
95       Вызывает Attributes.SetArriveTangent(ThisKey.ArriveTangent)
96       Вызывает Attributes.SetLeaveTangent(ThisKey.LeaveTangent)
98       Если (ThisKey.InterpMode == RCIM_Cubic)
100         Вызывает Attributes.SetTangentWeightMode(ThisKey.TangentWeightMode)
101         Если (ThisKey.TangentWeightMode != RCTWM_WeightedNone)
103           Вызывает Attributes.SetArriveTangentWeight(ThisKey.ArriveTangentWeight)
104           Вызывает Attributes.SetLeaveTangentWeight(ThisKey.LeaveTangentWeight)
```

<a id="sym-1021328"></a>

## RefineCurvePoints

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 115 · function

```
void RefineCurvePoints(const FRichCurve & RichCurve,double TimeThreshold,float ValueThreshold,TArray<TTuple<double,double>> & InOutPoints)
```

AST · строки 115–155

```
117 Объявляет — const float InterpTimes[] = { 0.25f, 0.5f, 0.6f };
119 Цикл — for (int32 Index = 0; Index < InOutPoints.Num() - 1; ++Index)
121   Объявляет — TTuple<double, double> Lower = InOutPoints[Index];
122   Объявляет — TTuple<double, double> Upper = InOutPoints[Index + 1];
124   Если ((Upper.Get<0>() - Lower.Get<0>()) >= TimeThreshold)
126     Объявляет — bool bSegmentIsLinear = true;
128     Объявляет — TTuple<double, double> Evaluated[UE_ARRAY_COUNT(InterpTimes)] = { TTuple<double, double>(0, 0) };
130     Цикл — for (int32 InterpIndex = 0; InterpIndex < UE_ARRAY_COUNT(InterpTimes); ++InterpIndex)
132       Объявляет — double& EvalTime = Evaluated[InterpIndex].Get<0>();
134       Записывает в EvalTime значение FMath::Lerp(Lower.Get<0>(), Upper.Get<0>(), InterpTimes[InterpIndex])
136       Объявляет — float Value = RichCurve.Eval(EvalTime);
138       Объявляет — const float LinearValue = FMath::Lerp(Lower.Get<1>(), Upper.Get<1>(), InterpTimes[InterpIndex]);
139       Если (bSegmentIsLinear)
141         Записывает в bSegmentIsLinear значение FMath::IsNearlyEqual(Value, LinearValue, ValueThreshold)
144       Записывает в Evaluated[InterpIndex].Get<1>() значение Value
147     Если (!bSegmentIsLinear)
150       Вызывает InOutPoints.Insert(Evaluated, UE_ARRAY_COUNT(Evaluated), Index + 1)
151       Операция — --Index
```

<a id="sym-1021329"></a>

## FRichBufferedCurveModel::FRichBufferedCurveModel

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 163 · function

```
FRichBufferedCurveModel::FRichBufferedCurveModel(const FRichCurve & InRichCurve,TArray<FKeyPosition> && InKeyPositions,TArray<FKeyAttributes> && InKeyAttributes,const FString & InLongDisplayName,const double InValueMin,const double InValueMax)
```

AST · строки 163–167

```
165 Инициализирует — : IBufferedCurveModel(MoveTemp(InKeyPositions), MoveTemp(InKeyAttributes), InLongDisplayName, InValueMin, InValueMax) , RichCurve(InRichCurve)
167 Пустое тело функции.
```

<a id="sym-1021330"></a>

## FRichBufferedCurveModel::DrawCurve

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 169 · function

```
void FRichBufferedCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

AST · строки 169–194

```
171 Объявляет — const double StartTimeSeconds = ScreenSpace.GetInputMin();
172 Объявляет — const double EndTimeSeconds = ScreenSpace.GetInputMax();
173 Объявляет — const double TimeThreshold = FMath::Max(0.0001, 1.0 / ScreenSpace.PixelsPerInput());
174 Объявляет — const double ValueThreshold = FMath::Max(0.0001, 1.0 / ScreenSpace.PixelsPerOutput());
176 Вызывает InterpolatingPoints.Add(MakeTuple(StartTimeSeconds, double(RichCurve.Eval(StartTimeSeconds))))
178 Перебор — for (const FRichCurveKey& Key : RichCurve.GetConstRefOfKeys())
180   Если (Key.Time > StartTimeSeconds && Key.Time < EndTimeSeconds)
182     Вызывает InterpolatingPoints.Add(MakeTuple(double(Key.Time), double(Key.Value)))
186 Вызывает InterpolatingPoints.Add(MakeTuple(EndTimeSeconds, double(RichCurve.Eval(EndTimeSeconds))))
188 Объявляет — int32 OldSize = InterpolatingPoints.Num();
189 Тело цикла — do
191   Записывает в OldSize значение InterpolatingPoints.Num()
192   Вызывает RefineCurvePoints(RichCurve, TimeThreshold, ValueThreshold, InterpolatingPoints)
189 Условие продолжения — (OldSize != InterpolatingPoints.Num())
```

<a id="sym-1021331"></a>

## FRichBufferedCurveModel::Evaluate

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 196 · function

```
bool FRichBufferedCurveModel::Evaluate(double InTime,double & OutValue) const
```

AST · строки 196–200

```
198 Записывает в OutValue значение RichCurve.Eval(InTime)
199 Возвращает true
```

<a id="sym-1021332"></a>

## FRichCurveEditorModel::FRichCurveEditorModel

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 206 · function

```
FRichCurveEditorModel::FRichCurveEditorModel(UObject * InOwner)
```

AST · строки 206–209

```
207 Инициализирует — : WeakOwner(InOwner), ClampInputRange(TRange<double>(TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max()))
208 Пустое тело функции.
```

<a id="sym-1021333"></a>

## FRichCurveEditorModel::GetCurve

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 211 · function

```
const void * FRichCurveEditorModel::GetCurve() const
```

AST · строки 211–218

```
213 Если (IsValid())
215   Возвращает &GetReadOnlyRichCurve()
217 Возвращает nullptr
```

<a id="sym-1021334"></a>

## FRichCurveEditorModel::Modify

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 220 · function

```
void FRichCurveEditorModel::Modify()
```

AST · строки 220–230

```
222 Если (UObject* Owner = WeakOwner.Get())
224   Если (IsValid())
226     Вызывает Owner->SetFlags(RF_Transactional)
227     Вызывает Owner->Modify()
```

<a id="sym-1021335"></a>

## FRichCurveEditorModel::AddKeys

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 232 · function

```
void FRichCurveEditorModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InKeyAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

AST · строки 232–274

```
234 Вызывает check(InKeyPositions.Num() == InKeyAttributes.Num() && (!OutKeyHandles || OutKeyHandles->Num() == InKeyPositions.Num()))
236 Если (UObject* Owner = WeakOwner.Get())
238   Если (IsValid())
240     Вызывает Owner->Modify()
242     Объявляет — TArray<FKeyHandle> NewKeyHandles;
243     Вызывает NewKeyHandles.SetNumUninitialized(InKeyPositions.Num())
245     Объявляет — FRichCurve& RichCurve = GetRichCurve();
247     Цикл — for (int32 Index = 0; Index < InKeyPositions.Num(); ++Index)
249       Объявляет — FKeyPosition Position = InKeyPositions[Index];
250       Объявляет — FKeyAttributes Attributes = InKeyAttributes[Index];
252       Объявляет — const TRange<double> InputRange = ClampInputRange.Get();
254       Объявляет — constexpr bool bUnwindRotation = false;
255       Объявляет — constexpr float Tolearance = 0.0f;
256       Объявляет — const FKeyHandle NewHandle = RichCurve.UpdateOrAddKey(FMath::Clamp(Position.InputValue, InputRange.GetLowerBoundValue(), InputRange.GetUpperBoundValue()), Position.OutputValue, bUnwindRotation, Tolearance);
257       Если (NewHandle != FKeyHandle::Invalid())
259         Записывает в NewKeyHandles[Index] значение NewHandle
260         Если (OutKeyHandles)
262           Записывает в (*OutKeyHandles)[Index] значение NewHandle
269     Вызывает SetKeyAttributes(NewKeyHandles, InKeyAttributes)
271     Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1021336"></a>

## FRichCurveEditorModel::Evaluate

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 276 · function

```
bool FRichCurveEditorModel::Evaluate(double Time,double & OutValue) const
```

AST · строки 276–288

```
278 Если (UObject* Owner = WeakOwner.Get())
280   Если (IsValid())
282     Записывает в OutValue значение GetReadOnlyRichCurve().Eval(Time)
283     Возвращает true
287 Возвращает false
```

<a id="sym-1021337"></a>

## FRichCurveEditorModel::RemoveKeys

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 290 · function

```
void FRichCurveEditorModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

AST · строки 290–317

```
292 Если (UObject* Owner = WeakOwner.Get())
294   Если (IsValid())
296     Вызывает Owner->Modify()
297     Объявляет — FRichCurve& RichCurve = GetRichCurve();
299     Объявляет — double CurrentValue = 0.0;
300     Вызывает Evaluate(InCurrentTime, CurrentValue)
302     Перебор — for (FKeyHandle Handle : InKeys)
304       Если (RichCurve.IsKeyHandleValid(Handle))
306         Вызывает RichCurve.DeleteKey(Handle)
309     Если (RichCurve.GetNumKeys() == 0)
311       Записывает в RichCurve.DefaultValue значение CurrentValue
314     Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1021338"></a>

## FRichCurveEditorModel::DrawCurve

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 319 · function

```
void FRichCurveEditorModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InOutPoints) const
```

AST · строки 319–353

```
321 Если (UObject* Owner = WeakOwner.Get())
323   Если (IsValid())
325     Объявляет — const double StartTimeSeconds = ScreenSpace.GetInputMin();
326     Объявляет — const double EndTimeSeconds = ScreenSpace.GetInputMax();
327     Объявляет — const double TimeThreshold = FMath::Max(0.0001, 1.0 / ScreenSpace.PixelsPerInput());
328     Объявляет — const double ValueThreshold = FMath::Max(0.0001, 1.0 / ScreenSpace.PixelsPerOutput());
330     Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
332     Вызывает InOutPoints.Add(MakeTuple(StartTimeSeconds, double(RichCurve.Eval(StartTimeSeconds))))
334     Перебор — for (const FRichCurveKey& Key : RichCurve.GetConstRefOfKeys())
336       Если (Key.Time > StartTimeSeconds && Key.Time < EndTimeSeconds)
338         Вызывает InOutPoints.Add(MakeTuple(double(Key.Time), double(Key.Value)))
342     Вызывает InOutPoints.Add(MakeTuple(EndTimeSeconds, double(RichCurve.Eval(EndTimeSeconds))))
344     Объявляет — int32 OldSize = InOutPoints.Num();
345     Тело цикла — do
347       Записывает в OldSize значение InOutPoints.Num()
348       Вызывает RefineCurvePoints(RichCurve, TimeThreshold, ValueThreshold, InOutPoints)
345     Условие продолжения — (OldSize != InOutPoints.Num())
```

<a id="sym-1021339"></a>

## FRichCurveEditorModel::GetKeys

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 355 · function

```
void FRichCurveEditorModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 355–375

```
357 Если (UObject* Owner = WeakOwner.Get())
359   Если (IsValid())
361     Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
362     Цикл — for (auto It = RichCurve.GetKeyHandleIterator(); It; ++It)
364       Если (RichCurve.IsKeyHandleValid(*It))
366         Объявляет — const FRichCurveKey& Key = RichCurve.GetKeyRef(*It);
367         Если (Key.Time >= MinTime && Key.Time <= MaxTime && Key.Value >= MinValue && Key.Value <= MaxValue)
369           Вызывает OutKeyHandles.Add(*It)
```

<a id="sym-1021340"></a>

## FRichCurveEditorModel::GetKeyDrawInfo

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 377 · function

```
void FRichCurveEditorModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

AST · строки 377–406

```
379 Если (PointType == ECurvePointType::ArriveTangent || PointType == ECurvePointType::LeaveTangent)
381   Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.TangentHandle")
382   Записывает в OutDrawInfo.ScreenSize значение FVector2D(9, 9)
384 Иначе
387   Записывает в OutDrawInfo.ScreenSize значение FVector2D(11, 11)
389   Объявляет — ERichCurveInterpMode KeyType = (IsValid() && GetReadOnlyRichCurve().IsKeyHandleValid(InKeyHandle)) ? GetReadOnlyRichCurve().GetKeyRef(InKeyHandle).InterpMode.GetValue() : RCIM_None;
390   Выбор ветви — switch (KeyType)
392     Ветка ERichCurveInterpMode::RCIM_Constant
393       Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.ConstantKey")
394       Выходит из ближайшего цикла или switch — break;
395     Ветка ERichCurveInterpMode::RCIM_Linear
396       Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.LinearKey")
397       Выходит из ближайшего цикла или switch — break;
398     Ветка ERichCurveInterpMode::RCIM_Cubic
399       Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.CubicKey")
400       Выходит из ближайшего цикла или switch — break;
401     Ветка default
402       Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.Key")
403       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1021341"></a>

## FRichCurveEditorModel::GetKeyPositions

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 408 · function

```
void FRichCurveEditorModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

AST · строки 408–427

```
410 Если (UObject* Owner = WeakOwner.Get())
412   Если (IsValid())
414     Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
415     Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
417       Если (RichCurve.IsKeyHandleValid(InKeys[Index]))
419         Объявляет — const FRichCurveKey& Key = RichCurve.GetKeyRef(InKeys[Index]);
421         Записывает в OutKeyPositions[Index].InputValue значение Key.Time
422         Записывает в OutKeyPositions[Index].OutputValue значение Key.Value
```

<a id="sym-1021342"></a>

## FRichCurveEditorModel::SetKeyPositions

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 429 · function

```
void FRichCurveEditorModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 429–461

```
431 Если (IsReadOnly())
433   Завершает вызов без значения
436 Если (UObject* Owner = WeakOwner.Get())
438   Если (IsValid())
440     Вызывает Owner->Modify()
442     Объявляет — FRichCurve& RichCurve = GetRichCurve();
443     Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
445       Объявляет — FKeyHandle Handle = InKeys[Index];
446       Если (RichCurve.IsKeyHandleValid(Handle))
449         Записывает в RichCurve.GetKey(Handle).Value значение InKeyPositions[Index].OutputValue
450         Объявляет — const TRange<double> InputRange = ClampInputRange.Get();
451         Вызывает RichCurve.SetKeyTime(Handle, FMath::Clamp(InKeyPositions[Index].InputValue, InputRange.GetLowerBoundValue(), InputRange.GetUpperBoundValue()))
454     Вызывает RichCurve.AutoSetTangents()
455     Объявляет — FPropertyChangedEvent PropertyChangeStruct(nullptr, ChangeType);
456     Вызывает Owner->PostEditChangeProperty(PropertyChangeStruct)
458     Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1021343"></a>

## FRichCurveEditorModel::GetKeyAttributes

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 463 · function

```
void FRichCurveEditorModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 463–470

```
465 Если (UObject* Owner = WeakOwner.Get(); Owner && IsValid())
467   Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
468   Вызывает UE::CurveEditor::RichModelDetail::GetKeyAttributes<true>(RichCurve, InKeys, OutAttributes)
```

<a id="sym-1021344"></a>

## FRichCurveEditorModel::GetKeyAttributesExcludingAutoComputed

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 472 · function

```
void FRichCurveEditorModel::GetKeyAttributesExcludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 472–479

```
474 Если (UObject* Owner = WeakOwner.Get(); Owner && IsValid())
476   Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
477   Вызывает UE::CurveEditor::RichModelDetail::GetKeyAttributes<false>(RichCurve, InKeys, OutAttributes)
```

<a id="sym-1021345"></a>

## FRichCurveEditorModel::SetKeyAttributes

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 481 · function

```
void FRichCurveEditorModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

AST · строки 481–630

```
483 Если (IsReadOnly())
485   Завершает вызов без значения
488 Если (UObject* Owner = WeakOwner.Get())
490   Если (IsValid())
492     Объявляет — FRichCurve& RichCurve = GetRichCurve();
493     Объявляет — const TArray<FRichCurveKey>& AllKeys = RichCurve.GetConstRefOfKeys();
494     Если (AllKeys.Num() == 0)
496       Завершает вызов без значения
499     Вызывает Owner->Modify()
501     Объявляет — const FRichCurveKey* FirstKey = &AllKeys[0];
502     Объявляет — const FRichCurveKey* LastKey = &AllKeys.Last();
504     Объявляет — bool bAutoSetTangents = false;
506     Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
508       Объявляет — FKeyHandle KeyHandle = InKeys[Index];
509       Если (RichCurve.IsKeyHandleValid(KeyHandle))
511         Объявляет — FRichCurveKey* ThisKey = &RichCurve.GetKey(KeyHandle);
512         Объявляет — const FKeyAttributes& Attributes = InAttributes[Index];
514         Если (Attributes.HasInterpMode())
514           Записывает в ThisKey->InterpMode значение Attributes.GetInterpMode()
514           Записывает в bAutoSetTangents значение true
515         Если (Attributes.HasTangentMode())
517           Записывает в ThisKey->TangentMode значение Attributes.GetTangentMode()
518           Если (ThisKey->TangentMode == RCTM_Auto)
520             Записывает в ThisKey->TangentWeightMode значение RCTWM_WeightedNone
522           Записывает в bAutoSetTangents значение true
524         Если (Attributes.HasTangentWeightMode())
526           Если (ThisKey->TangentWeightMode == RCTWM_WeightedNone)
528             Объявляет — const float OneThird = 1.0f / 3.0f;
532             Если (ThisKey != FirstKey)
534               Объявляет — const float X = ThisKey->Time - RichCurve.GetKey(RichCurve.GetPreviousKey(KeyHandle)).Time;
535               Объявляет — const float Y = ThisKey->ArriveTangent *X;
536               Записывает в ThisKey->ArriveTangentWeight значение FMath::Sqrt(X*X + Y*Y) * OneThird
539             Если (ThisKey != LastKey)
541               Объявляет — const float X = RichCurve.GetKey(RichCurve.GetNextKey(KeyHandle)).Time - ThisKey->Time;
542               Объявляет — const float Y = ThisKey->LeaveTangent *X;
543               Записывает в ThisKey->LeaveTangentWeight значение FMath::Sqrt(X*X + Y*Y) * OneThird
546           Записывает в ThisKey->TangentWeightMode значение Attributes.GetTangentWeightMode()
548           Если ( ThisKey->TangentWeightMode != RCTWM_WeightedNone )
550             Если (ThisKey->TangentMode != RCTM_User && ThisKey->TangentMode != RCTM_Break)
552               Записывает в ThisKey->TangentMode значение RCTM_User
557         Если (Attributes.HasArriveTangent())
559           Если (ThisKey->TangentMode == RCTM_Auto)
561             Записывает в ThisKey->TangentMode значение RCTM_User
562             Записывает в ThisKey->TangentWeightMode значение RCTWM_WeightedNone
565           Записывает в ThisKey->ArriveTangent значение Attributes.GetArriveTangent()
566           Если (ThisKey->InterpMode == RCIM_Cubic && ThisKey->TangentMode != RCTM_Break)
568             Записывает в ThisKey->LeaveTangent значение ThisKey->ArriveTangent
572         Если (Attributes.HasLeaveTangent())
574           Если (ThisKey->TangentMode == RCTM_Auto)
576             Записывает в ThisKey->TangentMode значение RCTM_User
577             Записывает в ThisKey->TangentWeightMode значение RCTWM_WeightedNone
580           Записывает в ThisKey->LeaveTangent значение Attributes.GetLeaveTangent()
581           Если (ThisKey->InterpMode == RCIM_Cubic && ThisKey->TangentMode != RCTM_Break)
583             Записывает в ThisKey->ArriveTangent значение ThisKey->LeaveTangent
587         Если (Attributes.HasArriveTangentWeight())
589           Если (ThisKey->TangentMode == RCTM_Auto)
591             Записывает в ThisKey->TangentMode значение RCTM_User
592             Записывает в ThisKey->TangentWeightMode значение RCTWM_WeightedNone
595           Записывает в ThisKey->ArriveTangentWeight значение Attributes.GetArriveTangentWeight()
596           Если (ThisKey->InterpMode == RCIM_Cubic && ThisKey->TangentMode != RCTM_Break)
598             Записывает в ThisKey->LeaveTangentWeight значение ThisKey->ArriveTangentWeight
602         Если (Attributes.HasLeaveTangentWeight())
605           Если (ThisKey->TangentMode == RCTM_Auto)
607             Записывает в ThisKey->TangentMode значение RCTM_User
608             Записывает в ThisKey->TangentWeightMode значение RCTWM_WeightedNone
611           Записывает в ThisKey->LeaveTangentWeight значение Attributes.GetLeaveTangentWeight()
612           Если (ThisKey->InterpMode == RCIM_Cubic && ThisKey->TangentMode != RCTM_Break)
614             Записывает в ThisKey->ArriveTangentWeight значение ThisKey->LeaveTangentWeight
620     Если (bAutoSetTangents)
622       Вызывает RichCurve.AutoSetTangents()
625     Объявляет — FPropertyChangedEvent PropertyChangeStruct(nullptr, ChangeType);
626     Вызывает Owner->PostEditChangeProperty(PropertyChangeStruct)
627     Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1021346"></a>

## FRichCurveEditorModel::GetCurveAttributes

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 632 · function

```
void FRichCurveEditorModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

AST · строки 632–643

```
634 Если (UObject* Owner = WeakOwner.Get())
636   Если (IsValid())
638     Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
639     Вызывает OutCurveAttributes.SetPreExtrapolation(RichCurve.PreInfinityExtrap)
640     Вызывает OutCurveAttributes.SetPostExtrapolation(RichCurve.PostInfinityExtrap)
```

<a id="sym-1021347"></a>

## FRichCurveEditorModel::SetCurveAttributes

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 645 · function

```
void FRichCurveEditorModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 645–670

```
647 Если (UObject* Owner = WeakOwner.Get())
649   Если (IsValid())
651     Вызывает Owner->Modify()
653     Объявляет — FRichCurve& RichCurve = GetRichCurve();
655     Если (InCurveAttributes.HasPreExtrapolation())
657       Записывает в RichCurve.PreInfinityExtrap значение InCurveAttributes.GetPreExtrapolation()
660     Если (InCurveAttributes.HasPostExtrapolation())
662       Записывает в RichCurve.PostInfinityExtrap значение InCurveAttributes.GetPostExtrapolation()
665     Объявляет — FPropertyChangedEvent PropertyChangeStruct(nullptr, EPropertyChangeType::ValueSet);
666     Вызывает Owner->PostEditChangeProperty(PropertyChangeStruct)
667     Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1021348"></a>

## FRichCurveEditorModel::CreateKeyProxies

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 672 · function

```
void FRichCurveEditorModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 672–687

```
674 Если (UObject* Owner = WeakOwner.Get())
676   Если (IsValid())
678     Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
680       Объявляет — URichCurveKeyProxy* NewProxy = NewObject<URichCurveKeyProxy>(GetTransientPackage(), NAME_None);
682       Вызывает NewProxy->Initialize(InWeakCurveEditor, InCurveModelID, InKeyHandles[Index], WeakOwner)
683       Записывает в OutObjects[Index] значение NewProxy
```

<a id="sym-1021349"></a>

## FRichCurveEditorModel::CreateBufferedCurveCopy

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 690 · function

```
TUniquePtr<IBufferedCurveModel> FRichCurveEditorModel::CreateBufferedCurveCopy() const
```

AST · строки 690–722

```
692 Если (UObject* Owner = WeakOwner.Get())
694   Если (IsValid())
696     Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
698     Объявляет — TArray<FKeyHandle> TargetKeyHandles;
699     Цикл — for (auto It = RichCurve.GetKeyHandleIterator(); It; ++It)
701       Если (RichCurve.IsKeyHandleValid(*It))
703         Вызывает TargetKeyHandles.Add(*It)
707     Объявляет — TArray<FKeyPosition> KeyPositions;
708     Вызывает KeyPositions.SetNumUninitialized(TargetKeyHandles.Num())
709     Объявляет — TArray<FKeyAttributes> KeyAttributes;
710     Вызывает KeyAttributes.SetNumUninitialized(TargetKeyHandles.Num())
711     Вызывает GetKeyPositions(TargetKeyHandles, KeyPositions)
712     Вызывает GetKeyAttributes(TargetKeyHandles, KeyAttributes)
714     Объявляет — double ValueMin = 0.f, ValueMax = 1.f;
715     Вызывает GetValueRange(ValueMin, ValueMax)
717     Возвращает MakeUnique<FRichBufferedCurveModel>(RichCurve, MoveTemp(KeyPositions), MoveTemp(KeyAttributes), GetLongDisplayName().ToString(), ValueMin, ValueMax)
721 Возвращает nullptr
```

<a id="sym-1021350"></a>

## FRichCurveEditorModel::GetTimeRange

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 724 · function

```
void FRichCurveEditorModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

AST · строки 724–738

```
726 Если (UObject* Owner = WeakOwner.Get())
728   Если (IsValid())
730     Объявляет — float MinTimeFloat = 0.f, MaxTimeFloat = 0.f;
731     Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
732     Вызывает RichCurve.GetTimeRange(MinTimeFloat, MaxTimeFloat)
734     Записывает в MinTime значение MinTimeFloat
735     Записывает в MaxTime значение MaxTimeFloat
```

<a id="sym-1021351"></a>

## FRichCurveEditorModel::GetValueRange

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 740 · function

```
void FRichCurveEditorModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 740–754

```
742 Если (UObject* Owner = WeakOwner.Get())
744   Если (IsValid())
746     Объявляет — float MinValueFloat = 0.f, MaxValueFloat = 0.f;
747     Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
748     Вызывает RichCurve.GetValueRange(MinValueFloat, MaxValueFloat)
750     Записывает в MinValue значение MinValueFloat
751     Записывает в MaxValue значение MaxValueFloat
```

<a id="sym-1021352"></a>

## FRichCurveEditorModel::GetNumKeys

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 756 · function

```
int32 FRichCurveEditorModel::GetNumKeys() const
```

AST · строки 756–766

```
758 Если (UObject* Owner = WeakOwner.Get())
760   Если (IsValid())
762     Возвращает GetReadOnlyRichCurve().GetNumKeys()
765 Возвращает 0
```

<a id="sym-1021353"></a>

## FRichCurveEditorModel::GetNeighboringKeys

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 768 · function

```
void FRichCurveEditorModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

AST · строки 768–793

```
770 Если (UObject* Owner = WeakOwner.Get())
772   Если (IsValid())
774     Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
775     Если (RichCurve.IsKeyHandleValid(InKeyHandle))
777       Объявляет — FKeyHandle NextKeyHandle = RichCurve.GetNextKey(InKeyHandle);
779       Если (RichCurve.IsKeyHandleValid(NextKeyHandle))
781         Записывает в OutNextKeyHandle значение NextKeyHandle
784       Объявляет — FKeyHandle PreviousKeyHandle = RichCurve.GetPreviousKey(InKeyHandle);
786       Если (RichCurve.IsKeyHandleValid(PreviousKeyHandle))
788         Записывает в OutPreviousKeyHandle значение PreviousKeyHandle
```

<a id="sym-1021354"></a>

## FRichCurveEditorModel::GetInterpolationMode

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 795 · function

```
TPair<ERichCurveInterpMode,ERichCurveTangentMode> FRichCurveEditorModel::GetInterpolationMode(const double & InTime,ERichCurveInterpMode DefaultInterpolationMode,ERichCurveTangentMode DefaultTangentMode) const
```

AST · строки 795–847

```
797 Если (IsValid())
799   Объявляет — const FRichCurve& RichCurve = GetReadOnlyRichCurve();
801   Если (!RichCurve.Keys.IsEmpty())
803     Объявляет — FKeyHandle ReferenceKeyHandle = FKeyHandle::Invalid();
804     Цикл — for (auto It = RichCurve.GetKeyHandleIterator(); It; ++It)
806       Если (RichCurve.IsKeyHandleValid(*It))
808         Объявляет — const FRichCurveKey& Key = RichCurve.GetKeyRef(*It);
809         Если (Key.Time < InTime)
811           Записывает в ReferenceKeyHandle значение *It
813         Иначе
816           Если (!RichCurve.IsKeyHandleValid(ReferenceKeyHandle))
818             Записывает в ReferenceKeyHandle значение *It
820           Выходит из ближайшего цикла или switch — break;
825     Если (RichCurve.IsKeyHandleValid(ReferenceKeyHandle))
827       Объявляет — TArray<FKeyAttributes> KeyAttributes;
828       Вызывает KeyAttributes.SetNum(1)
829       Вызывает GetKeyAttributes({ ReferenceKeyHandle }, KeyAttributes)
831       Объявляет — ERichCurveInterpMode InterpMode = KeyAttributes[0].GetInterpMode();
832       Объявляет — ERichCurveTangentMode TangentMode = KeyAttributes[0].HasTangentMode() ? KeyAttributes[0].GetTangentMode() : DefaultTangentMode;
835       Если (InterpMode == ERichCurveInterpMode::RCIM_Cubic && (TangentMode != ERichCurveTangentMode::RCTM_Auto && TangentMode != ERichCurveTangentMode::RCTM_SmartAuto))
838         Записывает в TangentMode значение DefaultTangentMode
841       Возвращает TPair<ERichCurveInterpMode, ERichCurveTangentMode>(InterpMode, TangentMode)
846 Возвращает TPair<ERichCurveInterpMode, ERichCurveTangentMode>(DefaultInterpolationMode, DefaultTangentMode)
```

<a id="sym-1021355"></a>

## FRichCurveEditorModelRaw::FRichCurveEditorModelRaw

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 849 · function

```
FRichCurveEditorModelRaw::FRichCurveEditorModelRaw(FRichCurve * InRichCurve,UObject * InOwner)
```

AST · строки 849–854

```
850 Инициализирует — : FRichCurveEditorModel(InOwner) , RichCurve(InRichCurve)
853 Вызывает checkf(RichCurve, TEXT("If is not valid to provide a null rich curve to this class"))
```

<a id="sym-1021356"></a>

## FRichCurveEditorModelRaw::IsReadOnly

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 856 · function

```
bool FRichCurveEditorModelRaw::IsReadOnly() const
```

Возвращает результат ReadOnlyAttribute.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–859

```
858 Возвращает ReadOnlyAttribute.Get(false)
```

<a id="sym-1021357"></a>

## FRichCurveEditorModelRaw::SetIsReadOnly

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 861 · function

```
void FRichCurveEditorModelRaw::SetIsReadOnly(TAttribute<bool> InReadOnlyAttribute)
```

Выполняет присваивание ReadOnlyAttribute из InReadOnlyAttribute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 861–864

```
863 Записывает в ReadOnlyAttribute значение InReadOnlyAttribute
```

<a id="sym-1021358"></a>

## FRichCurveEditorModelRaw::GetRichCurve

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 866 · function

```
FRichCurve & FRichCurveEditorModelRaw::GetRichCurve()
```

Границы Ctags · строки 866–869

```
868 Возвращает *RichCurve
```

<a id="sym-1021359"></a>

## FRichCurveEditorModelRaw::GetReadOnlyRichCurve

Source/Editor/CurveEditor/Private/RichCurveEditorModel.cpp, строка 871 · function

```
const FRichCurve & FRichCurveEditorModelRaw::GetReadOnlyRichCurve() const
```

Границы Ctags · строки 871–874

```
873 Возвращает *RichCurve
```

<a id="sym-1021360"></a>

## URichCurveKeyProxy::Initialize

Source/Editor/CurveEditor/Private/RichCurveKeyProxy.h, строка 24 · function

```
void URichCurveKeyProxy::Initialize(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,FKeyHandle InKeyHandle,TWeakObjectPtr<UObject> InWeakOwner)
```

AST · строки 24–46

```
26 Записывает в WeakCurveEditor значение InWeakCurveEditor
27 Записывает в CurveModelID значение InCurveModelID
28 Записывает в KeyHandle значение InKeyHandle
29 Записывает в WeakOwner значение InWeakOwner
31 Если (UObject* Owner = WeakOwner.Get())
33   Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
34   Если (CurveEditor)
36     Если (FRichCurveEditorModel* Model = static_cast<FRichCurveEditorModel*>(CurveEditor->FindCurve(CurveModelID)))
38       Объявляет — const FRichCurve& RichCurve = Model->GetReadOnlyRichCurve();
39       Если (RichCurve.IsKeyHandleValid(KeyHandle))
41         Записывает в Value значение RichCurve.GetKey(KeyHandle)
```

<a id="sym-1021361"></a>

## URichCurveKeyProxy::PostEditChangeProperty

Source/Editor/CurveEditor/Private/RichCurveKeyProxy.h, строка 50 · function

```
void URichCurveKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 50–76

```
52 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
54 Если (UObject* Owner = WeakOwner.Get())
56   Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
57   Если (CurveEditor)
59     Если (FRichCurveEditorModel* Model = static_cast<FRichCurveEditorModel*>(CurveEditor->FindCurve(CurveModelID)))
61       Объявляет — FRichCurve& RichCurve = Model->GetRichCurve();
62       Если (RichCurve.IsKeyHandleValid(KeyHandle))
64         Вызывает Owner->Modify()
66         Объявляет — FRichCurveKey& ActualKey = RichCurve.GetKey(KeyHandle);
67         Объявляет — const FKeyPosition KeyPosition(Value.Time, Value.Value);
68         Вызывает Model->SetKeyPositions({KeyHandle}, {KeyPosition}, PropertyChangedEvent.ChangeType)
70         Вызывает Owner->PostEditChangeProperty(PropertyChangedEvent)
71         Вызывает Model->OnCurveModified().Broadcast()
```

<a id="sym-1021362"></a>

## URichCurveKeyProxy::UpdateValuesFromRawData

Source/Editor/CurveEditor/Private/RichCurveKeyProxy.h, строка 78 · function

```
void URichCurveKeyProxy::UpdateValuesFromRawData()
```

AST · строки 78–95

```
80 Если (UObject* Owner = WeakOwner.Get())
82   Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
83   Если (CurveEditor)
85     Если (FRichCurveEditorModel* Model = static_cast<FRichCurveEditorModel*>(CurveEditor->FindCurve(CurveModelID)))
87       Объявляет — const FRichCurve& RichCurve = Model->GetReadOnlyRichCurve();
88       Если (RichCurve.IsKeyHandleValid(KeyHandle))
90         Записывает в Value значение RichCurve.GetKey(KeyHandle)
```

<a id="sym-1021363"></a>

## FCurveEditorPanelViewTracker::AddCurveToView

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 125 · function

```
void FCurveEditorPanelViewTracker::AddCurveToView(SCurveEditorView * View,FCurveModelID InCurveID)
```

Передаёт управление View->AddCurve с аргументами InCurveID. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает View->AddCurve(InCurveID)
```

<a id="sym-1021364"></a>

## FCurveEditorPanelViewTracker::RemoveCurveFromView

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 129 · function

```
void FCurveEditorPanelViewTracker::RemoveCurveFromView(SCurveEditorView * View,FCurveModelID InCurveID)
```

Передаёт управление View->RemoveCurve с аргументами InCurveID. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает View->RemoveCurve(InCurveID)
```

<a id="sym-1021365"></a>

## SCurveEditorPanel::SCurveEditorPanel

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 135 · function

```
SCurveEditorPanel::SCurveEditorPanel()
```

AST · строки 135–141

```
136 Инициализирует — : PendingFocus(FPendingWidgetFocus::MakeNoTextEdit()) , bNeedsRefresh(true) , CachedActiveCurvesSerialNumber(-1)
140 Записывает в EditObjects значение MakeUnique<FCurveEditorEditObjectContainer>()
```

<a id="sym-1021366"></a>

## SCurveEditorPanel::~SCurveEditorPanel

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 143 · function

```
SCurveEditorPanel::~SCurveEditorPanel()
```

Передаёт управление SCurveEditorFilterPanel::CloseDialog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–147

```
146 Вызывает SCurveEditorFilterPanel::CloseDialog()
```

<a id="sym-1021367"></a>

## SCurveEditorPanel::Construct

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 149 · function

```
void SCurveEditorPanel::Construct(const FArguments & InArgs,TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 149–337

```
151 Записывает в GridLineTintAttribute значение InArgs._GridLineTint
152 Записывает в DisabledTimeSnapTooltipAttribute значение InArgs._DisabledTimeSnapTooltip
153 Записывает в WeakTabManager значение InArgs._TabManager
155 Записывает в CachedSelectionSerialNumber значение 0
157 Записывает в CurveEditor значение InCurveEditor
159 Вызывает CurveEditor->SetPanel(SharedThis(this))
161 Вызывает CurveEditor->BindCommands()
162 Вызывает CurveEditor->SetTimeSliderController(InArgs._ExternalTimeSliderController)
164 Вызывает CurveEditor->OnActiveToolChangedDelegate.AddSP(this, &SCurveEditorPanel::OnCurveEditorToolChanged)
166 Записывает в CommandList значение MakeShared<FUICommandList>()
167 Вызывает CommandList->Append(InCurveEditor->GetCommands().ToSharedRef())
169 Записывает в ToolbarPromotedFilterBinder значение MakeUnique<UE::CurveEditor::FPromotedFilterCommandBinder>( GetCurveEditor()->GetToolbarPromotedFilters().ToSharedRef(), CommandList.ToSharedRef(), CurveEditor.ToSharedRef() )
173 Вызывает BindCommands()
175 Записывает в ColumnFillCoefficients[0] значение 0.3f
176 Записывает в ColumnFillCoefficients[1] значение 0.7f
178 Если (CurveEditor->GetSettings())
180   Записывает в ColumnFillCoefficients[0] значение CurveEditor->GetSettings()->GetTreeViewWidth()
181   Записывает в ColumnFillCoefficients[1] значение 1.f - CurveEditor->GetSettings()->GetTreeViewWidth()
184 Объявляет — TAttribute<float> FillCoefficient_0, FillCoefficient_1;
186 Вызывает FillCoefficient_0.Bind(TAttribute<float>::FGetter::CreateSP(this, &SCurveEditorPanel::GetColumnFillCoefficient, 0))
187 Вызывает FillCoefficient_1.Bind(TAttribute<float>::FGetter::CreateSP(this, &SCurveEditorPanel::GetColumnFillCoefficient, 1))
191 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>("SequencerWidgets");
192 Объявляет — TSharedPtr<SWidget> TopTimeSlider = SNullWidget::NullWidget;
193 Если (InArgs._ExternalTimeSliderController)
195   Записывает в TopTimeSlider значение SequencerWidgets.CreateTimeSlider(InArgs._ExternalTimeSliderController.ToSharedRef(), false /*bMirrorLabels*/)
198 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar).Thickness(FVector2D(5.f, 5.f));
200 Объявляет — TSharedRef<SWidget> MainContent = SNew(SOverlay) // The main editing area + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // Top Time Slider SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(.50f, .50f, .50f, 1.0f)) .Padding(0) .Clipping(EWidgetClipping::ClipToBounds) [ TopTimeSlider.ToSharedRef() ] ] + SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ScrollBox, SScrollBox) .ExternalScrollbar(ScrollBar) + SScrollBox::Slot() [ // Main Curve View Area. The contents of this are dynamically filled based // on your current views. SAssignNew(CurveViewsContainer, SCurveEditorViewContainer, InCurveEditor) .ExternalTimeSliderController(InArgs._ExternalTimeSliderController) .MinimumPanelHeight(InArgs._MinimumViewPanelHeight) ] ] + SOverlay::Slot() .HAlign(HAlign_Right) [ ScrollBar ] + SOverlay::Slot() .Padding(10.0f, 10.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SAssignNew(ToolPropertiesPanel, SCurveEditorToolProperties, InCurveEditor, FCurveEditorToolID::Unset()) ] ] ] // An overlay for the main area which lets us put system-wide overlays + SOverlay::Slot() [ SNew(SOverlay) .Visibility(this, &SCurveEditorPanel::ShouldInstructionOverlayBeVisible) // Darker background + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor::Black.CopyWithNewOpacity(0.35f)) ] // Text + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CurveEditorTutorialOverlay", "Select a curve on the left to begin editing.")) .Font(FCoreStyle::Get().GetFontStyle("FontAwesome.13")) .ColorAndOpacity(FLinearColor::White) ] ] ];
289 Записывает в SharedCurveInfo значение MakePimpl<UE::CurveEditor::FSharedCurveInfoModel>(InCurveEditor, CurveViewsContainer.ToSharedRef())
291 Если (InArgs._TreeContent.Widget != SNullWidget::NullWidget)
293   Операция — ChildSlot [ SAssignNew(TreeViewSplitter, SSplitter) .Orientation(Orient_Horizontal) .Style(FAppStyle::Get(), "SplitterDark") .PhysicalSplitterHandleSize(3.0f) .OnSplitterFinishedResizing(this, &SCurveEditorPanel::OnSplitterFinishedResizing) + SSplitter::Slot() .Value(FillCoefficient_0) .MinSize(1.f) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SCurveEditorPanel::OnColumnFillCoefficientChanged, 0)) [ InArgs._TreeContent.Widget ] + SSplitter::Slot() .MinSize(1.f) .Value(FillCoefficient_1) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SCurveEditorPanel::OnColumnFillCoefficientChanged, 1)) [ MainContent ] ]
318 Иначе
320   Операция — ChildSlot [ MainContent ]
328 Записывает в KeyDetailsView значение SNew(SCurveKeyDetailPanel, CurveEditor.ToSharedRef()) .IsEnabled(this, &SCurveEditorPanel::IsInlineEditPanelEditable)
331 Вызывает UpdateEditBox()
333 Вызывает UpdateAxisSnapping()
336 Вызывает SetViewMode(ECurveEditorViewID::Absolute)
```

<a id="sym-1021368"></a>

## SCurveEditorPanel::GetViews

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 339 · function

```
TArrayView<const TSharedPtr<SCurveEditorView>> SCurveEditorPanel::GetViews() const
```

Возвращает результат CurveViewsContainer->GetViews без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает CurveViewsContainer->GetViews()
```

<a id="sym-1021369"></a>

## SCurveEditorPanel::ScrollBy

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 344 · function

```
void SCurveEditorPanel::ScrollBy(float Amount)
```

AST · строки 344–347

```
346 Вызывает ScrollBox->SetScrollOffset(ScrollBox->GetScrollOffset() + Amount)
```

<a id="sym-1021370"></a>

## SCurveEditorPanel::BindCommands

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 349 · function

```
void SCurveEditorPanel::BindCommands()
```

AST · строки 349–493

```
353 Объявляет — FExecuteAction SetConstant = FExecuteAction::CreateSP(this, &SCurveEditorPanel::HandleSetKeyAttributesCommand, FKeyAttributes().SetInterpMode(RCIM_Constant).SetTangentMode(RCTM_Auto), LOCTEXT("SetInterpConstant", "Set Interp Constant"));
354 Объявляет — FExecuteAction SetLinear = FExecuteAction::CreateSP(this, &SCurveEditorPanel::HandleSetKeyAttributesCommand, FKeyAttributes().SetInterpMode(RCIM_Linear).SetTangentMode(RCTM_Auto), LOCTEXT("SetInterpLinear", "Set Interp Linear"));
355 Объявляет — FExecuteAction SetCubicAuto = FExecuteAction::CreateSP(this, &SCurveEditorPanel::HandleSetKeyAttributesCommand, FKeyAttributes().SetInterpMode(RCIM_Cubic).SetTangentMode(RCTM_Auto), LOCTEXT("SetInterpCubic", "Set Interp Auto"));
356 Объявляет — FExecuteAction SetCubicSmartAuto = FExecuteAction::CreateSP(this, &SCurveEditorPanel::HandleSetKeyAttributesCommand, FKeyAttributes().SetInterpMode(RCIM_Cubic).SetTangentMode(RCTM_SmartAuto), LOCTEXT("SetInterpSmartAuto", "Set Interp Smart Auto"));
357 Объявляет — FExecuteAction SetCubicUser = FExecuteAction::CreateSP(this, &SCurveEditorPanel::HandleSetKeyAttributesCommand, FKeyAttributes().SetInterpMode(RCIM_Cubic).SetTangentMode(RCTM_User), LOCTEXT("SetInterpUser", "Set Interp User"));
358 Объявляет — FExecuteAction SetCubicBreak = FExecuteAction::CreateSP(this, &SCurveEditorPanel::HandleSetKeyAttributesCommand, FKeyAttributes().SetInterpMode(RCIM_Cubic).SetTangentMode(RCTM_Break), LOCTEXT("SetInterpBreak", "Set Interp Break"));
360 Объявляет — FExecuteAction ToggleWeighted = FExecuteAction::CreateSP(this, &SCurveEditorPanel::ToggleWeightedTangents);
361 Объявляет — FCanExecuteAction CanToggleWeighted = FCanExecuteAction::CreateSP(this, &SCurveEditorPanel::CanToggleWeightedTangents);
363 Объявляет — FIsActionChecked IsConstantCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonInterpolationMode, RCIM_Constant);
364 Объявляет — FIsActionChecked IsLinearCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonInterpolationMode, RCIM_Linear);
365 Объявляет — FIsActionChecked IsCubicAutoCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonTangentMode, RCIM_Cubic, RCTM_Auto);
366 Объявляет — FIsActionChecked IsCubicSmartAutoCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonTangentMode, RCIM_Cubic, RCTM_SmartAuto);
367 Объявляет — FIsActionChecked IsCubicUserCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonTangentMode, RCIM_Cubic, RCTM_User);
368 Объявляет — FIsActionChecked IsCubicBreakCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonTangentMode, RCIM_Cubic, RCTM_Break);
369 Объявляет — FIsActionChecked IsCubicWeightCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonTangentWeightMode, RCIM_Cubic, RCTWM_WeightedBoth);
371 Объявляет — FCanExecuteAction CanSetKeyTangent = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CanSetKeyInterpolation);
373 Объявляет — int32 SupportedTangentTypes = CurveEditor->GetSupportedTangentTypes();
374 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicSmartAuto)
376   Вызывает CommandList->MapAction(FCurveEditorCommands::Get().InterpolationCubicSmartAuto, SetCubicSmartAuto, CanSetKeyTangent, IsCubicSmartAutoCommon)
377 Операция — ;
378 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicAuto)
380   Вызывает CommandList->MapAction(FCurveEditorCommands::Get().InterpolationCubicAuto, SetCubicAuto, CanSetKeyTangent, IsCubicAutoCommon)
381 Операция — ;
382 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicUser)
384   Вызывает CommandList->MapAction(FCurveEditorCommands::Get().InterpolationCubicUser, SetCubicUser, CanSetKeyTangent, IsCubicUserCommon)
386 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicBreak)
388   Вызывает CommandList->MapAction(FCurveEditorCommands::Get().InterpolationCubicBreak, SetCubicBreak, CanSetKeyTangent, IsCubicBreakCommon)
390 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationLinear)
392   Вызывает CommandList->MapAction(FCurveEditorCommands::Get().InterpolationLinear, SetLinear, CanSetKeyTangent, IsLinearCommon)
394 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationConstant)
396   Вызывает CommandList->MapAction(FCurveEditorCommands::Get().InterpolationConstant, SetConstant, CanSetKeyTangent, IsConstantCommon)
398 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicWeighted)
400   Вызывает CommandList->MapAction(FCurveEditorCommands::Get().InterpolationToggleWeighted, ToggleWeighted, CanToggleWeighted, IsCubicWeightCommon)
404 Объявляет — const FCanExecuteAction CanExtrapolate = FCanExecuteAction::CreateLambda([this](){ return CanSetKeyInterpolation(); });
407 Объявляет — FExecuteAction SetCycle = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPreExtrapolation(RCCE_Cycle), LOCTEXT("SetPreExtrapCycle", "Set Pre Extrapolation (Cycle)"));
408 Объявляет — FExecuteAction SetCycleWithOffset = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPreExtrapolation(RCCE_CycleWithOffset), LOCTEXT("SetPreExtrapCycleWithOffset", "Set Pre Extrapolation (Cycle With Offset)"));
409 Объявляет — FExecuteAction SetOscillate = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPreExtrapolation(RCCE_Oscillate), LOCTEXT("SetPreExtrapOscillate", "Set Pre Extrapolation (Oscillate)"));
410 Объявляет — FExecuteAction SetLinear = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPreExtrapolation(RCCE_Linear), LOCTEXT("SetPreExtrapLinear", "Set Pre Extrapolation (Linear)"));
411 Объявляет — FExecuteAction SetConstant = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPreExtrapolation(RCCE_Constant), LOCTEXT("SetPreExtrapConstant", "Set Pre Extrapolation (Constant)"));
413 Объявляет — FIsActionChecked IsCycleCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPreExtrapolationMode, RCCE_Cycle);
414 Объявляет — FIsActionChecked IsCycleWithOffsetCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPreExtrapolationMode, RCCE_CycleWithOffset);
415 Объявляет — FIsActionChecked IsOscillateCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPreExtrapolationMode, RCCE_Oscillate);
416 Объявляет — FIsActionChecked IsLinearCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPreExtrapolationMode, RCCE_Linear);
417 Объявляет — FIsActionChecked IsConstantCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPreExtrapolationMode, RCCE_Constant);
419 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapCycle, SetCycle, CanExtrapolate, IsCycleCommon)
420 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapCycleWithOffset, SetCycleWithOffset, CanExtrapolate, IsCycleWithOffsetCommon)
421 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapOscillate, SetOscillate, CanExtrapolate, IsOscillateCommon)
422 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapLinear, SetLinear, CanExtrapolate, IsLinearCommon)
423 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapConstant, SetConstant, CanExtrapolate, IsConstantCommon)
428 Объявляет — FExecuteAction SetCycle = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPostExtrapolation(RCCE_Cycle), LOCTEXT("SetPostExtrapCycle", "Set Post Extrapolation (Cycle)"));
429 Объявляет — FExecuteAction SetCycleWithOffset = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPostExtrapolation(RCCE_CycleWithOffset), LOCTEXT("SetPostExtrapCycleWithOffset", "Set Post Extrapolation (Cycle With Offset)"));
430 Объявляет — FExecuteAction SetOscillate = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPostExtrapolation(RCCE_Oscillate), LOCTEXT("SetPostExtrapOscillate", "Set Post Extrapolation (Oscillate)"));
431 Объявляет — FExecuteAction SetLinear = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPostExtrapolation(RCCE_Linear), LOCTEXT("SetPostExtrapLinear", "Set Post Extrapolation (Linear)"));
432 Объявляет — FExecuteAction SetConstant = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetCurveAttributes, FCurveAttributes().SetPostExtrapolation(RCCE_Constant), LOCTEXT("SetPostExtrapConstant", "Set Post Extrapolation (Constant)"));
434 Объявляет — FIsActionChecked IsCycleCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPostExtrapolationMode, RCCE_Cycle);
435 Объявляет — FIsActionChecked IsCycleWithOffsetCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPostExtrapolationMode, RCCE_CycleWithOffset);
436 Объявляет — FIsActionChecked IsOscillateCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPostExtrapolationMode, RCCE_Oscillate);
437 Объявляет — FIsActionChecked IsLinearCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPostExtrapolationMode, RCCE_Linear);
438 Объявляет — FIsActionChecked IsConstantCommon = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareCommonPostExtrapolationMode, RCCE_Constant);
440 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapCycle, SetCycle, CanExtrapolate, IsCycleCommon)
441 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapCycleWithOffset, SetCycleWithOffset, CanExtrapolate, IsCycleWithOffsetCommon)
442 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapOscillate, SetOscillate, CanExtrapolate, IsOscillateCommon)
443 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapLinear, SetLinear, CanExtrapolate, IsLinearCommon)
444 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapConstant, SetConstant, CanExtrapolate, IsConstantCommon)
449 Объявляет — FExecuteAction SetViewAbsolute = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetViewMode, ECurveEditorViewID::Absolute);
450 Объявляет — FIsActionChecked IsViewModeAbsolute = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareViewMode, ECurveEditorViewID::Absolute);
452 Объявляет — FExecuteAction SetViewStacked = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetViewMode, ECurveEditorViewID::Stacked);
453 Объявляет — FIsActionChecked IsViewModeStacked = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareViewMode, ECurveEditorViewID::Stacked);
455 Объявляет — FExecuteAction SetViewNormalized = FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetViewMode, ECurveEditorViewID::Normalized);
456 Объявляет — FIsActionChecked IsViewModeNormalized = FIsActionChecked::CreateSP(this, &SCurveEditorPanel::CompareViewMode, ECurveEditorViewID::Normalized);
458 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetViewModeAbsolute, SetViewAbsolute, FCanExecuteAction(), IsViewModeAbsolute)
459 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetViewModeStacked, SetViewStacked, FCanExecuteAction(), IsViewModeStacked)
460 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetViewModeNormalized, SetViewNormalized, FCanExecuteAction(), IsViewModeNormalized)
465 Объявляет — TSharedPtr<FCurveEditor> LocalCurveEditor = CurveEditor;
466 Объявляет — FExecuteAction DeselectAllAction = FExecuteAction::CreateLambda([LocalCurveEditor] { if (LocalCurveEditor.IsValid()) { const UE::CurveEditor::FScopedSelectionChange Transaction(LocalCurveEditor, LOCTEXT("DeselectAllKeys", "Deselect all keys")); LocalCurveEditor->GetSelection().Clear(); } });
472 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().DeselectAllKeys, DeselectAllAction)
476 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().BakeCurve, FExecuteAction::CreateSP(this, &SCurveEditorPanel::ShowCurveFilterUI, TSubclassOf<UCurveEditorFilterBase>(UCurveEditorBakeFilter::StaticClass())))
477 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ReduceCurve, FExecuteAction::CreateSP(this, &SCurveEditorPanel::ShowCurveFilterUI, TSubclassOf<UCurveEditorFilterBase>(UCurveEditorReduceFilter::StaticClass())))
480 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().OpenUserImplementableFilterWindow, FExecuteAction::CreateSP(this, &SCurveEditorPanel::ShowCurveFilterUI, TSubclassOf<UCurveEditorFilterBase>(UCurveEditorBakeFilter::StaticClass())))
484 Объявляет — FUIAction SetSnappingNoneAction(FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetAxisSnapping, ECurveEditorSnapAxis::CESA_None));
485 Объявляет — FUIAction SetSnappingHorizontalAction(FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetAxisSnapping, ECurveEditorSnapAxis::CESA_X));
486 Объявляет — FUIAction SetSnappingVerticalAction(FExecuteAction::CreateSP(this, &SCurveEditorPanel::SetAxisSnapping, ECurveEditorSnapAxis::CESA_Y));
488 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetAxisSnappingNone, SetSnappingNoneAction)
489 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetAxisSnappingHorizontal, SetSnappingHorizontalAction)
490 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetAxisSnappingVertical, SetSnappingVerticalAction)
```

<a id="sym-1021371"></a>

## SCurveEditorPanel::BindCommands::__anon8ae8f8600102

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 404 · function

```
SCurveEditorPanel::BindCommands::__anon8ae8f8600102()
```

Лямбда AST · строки 404–404

```
404 Захват лямбды — [this]
404 Возвращает CanSetKeyInterpolation()
```

<a id="sym-1021372"></a>

## SCurveEditorPanel::BindCommands::__anon8ae8f8600202

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 466 · function

```
SCurveEditorPanel::BindCommands::__anon8ae8f8600202
```

Лямбда AST · строки 466–471

```
466 Захват лямбды — [LocalCurveEditor]
466 Если (LocalCurveEditor.IsValid())
468   Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(LocalCurveEditor, LOCTEXT("DeselectAllKeys", "Deselect all keys"));
469   Вызывает LocalCurveEditor->GetSelection().Clear()
```

<a id="sym-1021373"></a>

## SCurveEditorPanel::SetViewMode

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 495 · function

```
void SCurveEditorPanel::SetViewMode(const ECurveEditorViewID NewViewMode)
```

AST · строки 495–499

```
497 Записывает в DefaultViewID значение NewViewMode
498 Записывает в bNeedsRefresh значение true
```

<a id="sym-1021374"></a>

## SCurveEditorPanel::CompareViewMode

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 501 · function

```
bool SCurveEditorPanel::CompareViewMode(const ECurveEditorViewID InViewMode) const
```

Результат определяет оператор == для левого операнда DefaultViewID и правого операнда InViewMode.

AST · строки 501–504

```
503 Возвращает DefaultViewID == InViewMode
```

<a id="sym-1021375"></a>

## SCurveEditorPanel::SetAxisSnapping

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 506 · function

```
void SCurveEditorPanel::SetAxisSnapping(ECurveEditorSnapAxis InAxis)
```

AST · строки 506–510

```
508 Вызывает CurveEditor->GetSettings()->SetSnapAxis(InAxis)
509 Вызывает UpdateAxisSnapping()
```

<a id="sym-1021376"></a>

## SCurveEditorPanel::UpdateAxisSnapping

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 512 · function

```
void SCurveEditorPanel::UpdateAxisSnapping()
```

AST · строки 512–517

```
514 Объявляет — FCurveEditorAxisSnap Snap = CurveEditor->GetAxisSnap();
515 Записывает в Snap.RestrictedAxisList значение CurveEditor->GetSettings()->GetSnapAxis()
516 Вызывает CurveEditor->SetAxisSnap(Snap)
```

<a id="sym-1021377"></a>

## SCurveEditorPanel::Tick

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 519 · function

```
void SCurveEditorPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 519–537

```
521 Если (bNeedsRefresh || CachedActiveCurvesSerialNumber != CurveEditor->GetActiveCurvesSerialNumber())
523   Вызывает RebuildCurveViews()
525   Если (CurveEditor->ShouldAutoFrame())
527     Вызывает CurveEditor->ZoomToFitCurves(CurveEditor->GetEditedCurves().Array())
529   Записывает в bNeedsRefresh значение false
530   Записывает в CachedActiveCurvesSerialNumber значение CurveEditor->GetActiveCurvesSerialNumber()
533 Вызывает UpdateEditBox()
534 Вызывает UpdateTime()
536 Записывает в CachedSelectionSerialNumber значение CurveEditor->Selection.GetSerialNumber()
```

<a id="sym-1021378"></a>

## SCurveEditorPanel::ResetMinMaxes

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 539 · function

```
void SCurveEditorPanel::ResetMinMaxes()
```

AST · строки 539–548

```
543 Если (CurveViews.IsEmpty() == false)
545   Записывает в LastOutputMin значение DBL_MAX
546   Записывает в LastOutputMax значение DBL_MIN
```

<a id="sym-1021379"></a>

## SCurveEditorPanel::RemoveCurveFromViews

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 550 · function

```
void SCurveEditorPanel::RemoveCurveFromViews(FCurveModelID InCurveID)
```

AST · строки 550–570

```
552 Цикл — for (auto It = CurveViews.CreateKeyIterator(InCurveID); It; ++It)
554   Объявляет — SCurveEditorView* View = &It.Value().Get();
556   Если (View)
558     Если (View->GetOutputMin() < LastOutputMin)
560       Записывает в LastOutputMin значение View->GetOutputMin()
562     Если (View->GetOutputMax() > LastOutputMax)
564       Записывает в LastOutputMax значение View->GetOutputMax()
567   Вызывает FCurveEditorPanelViewTracker::RemoveCurveFromView(View, InCurveID)
568   Вызывает It.RemoveCurrent()
```

<a id="sym-1021380"></a>

## SCurveEditorPanel::PostUndo

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 572 · function

```
void SCurveEditorPanel::PostUndo()
```

AST · строки 572–582

```
574 Вызывает EditObjects->CurveIDToKeyProxies.Empty()
577 Записывает в CachedSelectionSerialNumber значение 0
578 Вызывает UpdateEditBox()
581 Записывает в CachedSelectionSerialNumber значение CurveEditor->Selection.GetSerialNumber()
```

<a id="sym-1021381"></a>

## SCurveEditorPanel::AddView

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 584 · function

```
void SCurveEditorPanel::AddView(TSharedRef<SCurveEditorView> ViewToAdd)
```

AST · строки 584–588

```
586 Вызывает ExternalViews.Add(ViewToAdd)
587 Записывает в bNeedsRefresh значение true
```

<a id="sym-1021382"></a>

## SCurveEditorPanel::RemoveView

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 590 · function

```
void SCurveEditorPanel::RemoveView(TSharedRef<SCurveEditorView> ViewToRemove)
```

AST · строки 590–594

```
592 Вызывает ExternalViews.Remove(ViewToRemove)
593 Записывает в bNeedsRefresh значение true
```

<a id="sym-1021383"></a>

## SCurveEditorPanel::CreateViewOfType

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 596 · function

```
TSharedPtr<SCurveEditorView> SCurveEditorPanel::CreateViewOfType(FCurveModelID CurveModelID,ECurveEditorViewID ViewTypeID,bool bPinned)
```

AST · строки 596–644

```
598 Цикл — for (auto It = FreeViewsByType.CreateKeyIterator(ViewTypeID); It; ++It)
600   Объявляет — TSharedRef<SCurveEditorView> View = It.Value();
602   Если (!GCurveEditorPinnedViews || View->bPinned == bPinned)
604     Вызывает FCurveEditorPanelViewTracker::AddCurveToView(&View.Get(), CurveModelID)
605     Вызывает CurveViews.Add(CurveModelID, View)
607     Если (!View->HasCapacity())
609       Вызывает It.RemoveCurrent()
611     Если (LastOutputMin != DBL_MAX && LastOutputMax != DBL_MIN)
613       Вызывает View->SetOutputBounds(LastOutputMin, LastOutputMax)
616     Возвращает View
620 Объявляет — TSharedPtr<SCurveEditorView> View = FCurveEditorViewRegistry::Get().ConstructView(ViewTypeID, CurveEditor);
621 Если (View)
623   Если (GCurveEditorPinnedViews && bPinned)
626     Записывает в View->bPinned значение true
627     Записывает в View->MaximumCapacity значение View->MaximumCapacity == 0 ? GCurveEditorMaxCurvesPerPinnedView : FMath::Min(View->MaximumCapacity, GCurveEditorMaxCurvesPerPinnedView)
628     Если (!View->FixedHeight.IsSet())
630       Записывает в View->FixedHeight значение 100.f
633   Записывает в View->ViewTypeID значение ViewTypeID
634   Вызывает FCurveEditorPanelViewTracker::AddCurveToView(View.Get(), CurveModelID)
635   Вызывает CurveViews.Add(CurveModelID, View.ToSharedRef())
637   Если (View->HasCapacity())
639     Вызывает FreeViewsByType.Add(ViewTypeID, View.ToSharedRef())
643 Возвращает View
```

<a id="sym-1021384"></a>

## SCurveEditorPanel::RebuildCurveViews

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 646 · function

```
void SCurveEditorPanel::RebuildCurveViews()
```

AST · строки 646–749

```
648 Объявляет — TSet<TSharedRef<SCurveEditorView>> Views = ExternalViews;
650 Перебор — for (const TTuple<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : CurveEditor->GetCurves())
652   Объявляет — FCurveModel* Curve = CurvePair.Value.Get();
653   Объявляет — FCurveModelID CurveID = CurvePair.Key;
655   Объявляет — const bool bIsPinned = CurveEditor->IsCurvePinned(CurveID);
657   Объявляет — bool bNeedsView = true;
659   Цикл — for (auto ViewIt = CurveViews.CreateKeyIterator(CurveID); ViewIt; ++ViewIt)
661     Объявляет — TSharedRef<SCurveEditorView> View = ViewIt.Value();
663     Если (GCurveEditorPinnedViews && View->bPinned != bIsPinned)
666       Вызывает FCurveEditorPanelViewTracker::RemoveCurveFromView(&View.Get(), CurveID)
667       Вызывает ViewIt.RemoveCurrent()
669     Иначе
669       Если (View->ViewTypeID == DefaultViewID || !EnumHasAnyFlags(View->ViewTypeID, ECurveEditorViewID::ANY_BUILT_IN))
672         Вызывает Views.Add(View)
673         Записывает в bNeedsView значение false
675       Иначе
678         Вызывает FCurveEditorPanelViewTracker::RemoveCurveFromView(&View.Get(), CurveID)
679         Вызывает ViewIt.RemoveCurrent()
683   Если (bNeedsView)
685     Объявляет — ECurveEditorViewID SupportedViews = Curve->GetSupportedViews();
689     Если (EnumHasAnyFlags(SupportedViews, DefaultViewID))
691       Объявляет — TSharedPtr<SCurveEditorView> NewView = CreateViewOfType(CurveID, DefaultViewID, bIsPinned);
692       Если (NewView)
694         Вызывает Views.Add(NewView.ToSharedRef())
696       Переходит к следующей итерации — continue;
699     Объявляет — ECurveEditorViewID CustomView = ECurveEditorViewID::CUSTOM_START;
700     Цикл с условием — while (CustomView >= ECurveEditorViewID::CUSTOM_START)
702       Если (EnumHasAnyFlags(SupportedViews, ECurveEditorViewID(CustomView)))
704         Объявляет — TSharedPtr<SCurveEditorView> NewView = CreateViewOfType(CurveID, CustomView, bIsPinned);
705         Если (NewView)
707           Вызывает Views.Add(NewView.ToSharedRef())
710       Записывает в CustomView значение ECurveEditorViewID((__underlying_type(ECurveEditorViewID))(CustomView) << 1)
716 Цикл — for (auto It = FreeViewsByType.CreateIterator(); It; ++It)
718   Если (!It.Value()->bAllowEmpty && It.Value()->NumCurves() == 0)
720     Вызывает It.RemoveCurrent()
725 Объявляет — TArray<TSharedRef<SCurveEditorView>> SortedViews = Views.Array();
726 Вызывает Algo::Sort(SortedViews, [](const TSharedPtr<SCurveEditorView>& A, const TSharedPtr<SCurveEditorView>& B) { if (A->SortBias == B->SortBias) { if (A->bPinned == B->bPinned) { return A->RelativeOrder < B->RelativeOrder; } return A->bPinned != 0; } return A->SortBias > B->SortBias; } )
742 Вызывает CurveViewsContainer->Clear()
743 Перебор — for (TSharedPtr<SCurveEditorView> View : SortedViews)
745   Вызывает CurveViewsContainer->AddView(View.ToSharedRef())
748 Вызывает OnPostRebuildCurveViewsDelegate.Broadcast()
```

<a id="sym-1021385"></a>

## SCurveEditorPanel::RebuildCurveViews::__anon8ae8f8600302

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 727 · function

```
SCurveEditorPanel::RebuildCurveViews::__anon8ae8f8600302(const TSharedPtr<SCurveEditorView>& A, const TSharedPtr<SCurveEditorView>& B)
```

Лямбда AST · строки 727–739

```
726 Захват лямбды — []
728 Если (A->SortBias == B->SortBias)
730   Если (A->bPinned == B->bPinned)
732     Возвращает A->RelativeOrder < B->RelativeOrder
735   Возвращает A->bPinned != 0
738 Возвращает A->SortBias > B->SortBias
```

<a id="sym-1021386"></a>

## SCurveEditorPanel::OnCurveEditorToolChanged

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 751 · function

```
void SCurveEditorPanel::OnCurveEditorToolChanged(FCurveEditorToolID InToolId)
```

Передаёт управление ToolPropertiesPanel->OnToolChanged с аргументами InToolId. Сам вызов записан как отдельная инструкция.

AST · строки 751–754

```
753 Вызывает ToolPropertiesPanel->OnToolChanged(InToolId)
```

<a id="sym-1021387"></a>

## SCurveEditorPanel::UpdateTime

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 756 · function

```
void SCurveEditorPanel::UpdateTime()
```

AST · строки 756–768

```
758 Объявляет — const FCurveEditorSelection& Selection = CurveEditor->Selection;
759 Если (CachedSelectionSerialNumber == Selection.GetSerialNumber())
761   Завершает вызов без значения
764 Если (CurveEditor->GetSettings()->GetSnapTimeToSelection())
766   Вызывает CurveEditor->SnapToSelectedKey()
```

<a id="sym-1021388"></a>

## SCurveEditorPanel::UpdateEditBox

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 770 · function

```
void SCurveEditorPanel::UpdateEditBox()
```

AST · строки 770–844

```
772 Объявляет — const FCurveEditorSelection& Selection = CurveEditor->Selection;
773 Перебор — for (auto& OuterPair : EditObjects->CurveIDToKeyProxies)
775   Объявляет — const FKeyHandleSet* SelectedKeys = Selection.FindForCurve(OuterPair.Key);
776   Если (SelectedKeys)
778     Перебор — for (auto& InnerPair : OuterPair.Value)
780       Если (ICurveEditorKeyProxy* Proxy = Cast<ICurveEditorKeyProxy>(InnerPair.Value))
782         Вызывает Proxy->UpdateValuesFromRawData()
788 Если (CachedSelectionSerialNumber == Selection.GetSerialNumber())
790   Завершает вызов без значения
793 Объявляет — TArray<FKeyHandle> KeyHandleScratch;
794 Объявляет — TArray<UObject*> NewProxiesScratch;
796 Объявляет — TArray<UObject*> AllEditObjects;
797 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection.GetAll())
799   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(Pair.Key);
800   Если (!Curve)
802     Переходит к следующей итерации — continue;
805   Вызывает KeyHandleScratch.Reset()
806   Вызывает NewProxiesScratch.Reset()
808   Объявляет — auto& KeyHandleToEditObject = EditObjects->CurveIDToKeyProxies.FindOrAdd(Pair.Key);
809   Перебор — for (FKeyHandle Handle : Pair.Value.AsArray())
811     Если (UObject* Existing = KeyHandleToEditObject.FindRef(Handle))
813       Вызывает AllEditObjects.Add(Existing)
815     Иначе
817       Вызывает KeyHandleScratch.Add(Handle)
821   Если (KeyHandleScratch.Num() > 0)
823     Вызывает NewProxiesScratch.SetNum(KeyHandleScratch.Num())
824     Вызывает Curve->CreateKeyProxies(CurveEditor, Pair.Key, KeyHandleScratch, NewProxiesScratch)
826     Цикл — for (int32 Index = 0; Index < KeyHandleScratch.Num(); ++Index)
828       Если (UObject* NewObject = NewProxiesScratch[Index])
830         Вызывает KeyHandleToEditObject.Add(KeyHandleScratch[Index], NewObject)
831         Вызывает AllEditObjects.Add(NewObject)
834         Если (ICurveEditorKeyProxy* Proxy = Cast<ICurveEditorKeyProxy>(NewObject))
836           Вызывает Proxy->UpdateValuesFromRawData()
843 Вызывает KeyDetailsView->GetPropertyRowGenerator()->SetObjects(AllEditObjects)
```

<a id="sym-1021389"></a>

## SCurveEditorPanel::MakeTangentModeMenu

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 846 · function

```
TSharedRef<SWidget> SCurveEditorPanel::MakeTangentModeMenu()
```

AST · строки 846–877

```
848 Объявляет — FMenuBuilder MenuBuilder(true, GetCommands());
850 Объявляет — const int32 SupportedTangentTypes = CurveEditor->GetSupportedTangentTypes();
851 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicSmartAuto)
853   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicSmartAuto)
854 Операция — ;
855 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicAuto)
857   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicAuto)
858 Операция — ;
859 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicUser)
861   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicUser)
863 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicBreak)
865   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicBreak)
867 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationLinear)
869   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationLinear)
871 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationConstant)
873   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationConstant)
876 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1021390"></a>

## SCurveEditorPanel::GetTangentModeLabel

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 879 · function

```
FText SCurveEditorPanel::GetTangentModeLabel() const
```

AST · строки 879–893

```
881 Выбор ветви — switch (DetermineTangentMode())
883   Ветка ETangentModeComboState::Constant
883     Возвращает LOCTEXT("TangentMode.Constant.Label", "Constant")
884   Ветка ETangentModeComboState::Linear
884     Возвращает LOCTEXT("TangentMode.Linear.Label", "Linear")
885   Ветка ETangentModeComboState::CubicAuto
885     Возвращает LOCTEXT("TangentMode.CubicAuto.Label", "Cubic (auto)")
886   Ветка ETangentModeComboState::CubicSmartAuto
886     Возвращает LOCTEXT("TangentMode.CubicSmartAuto.Label", "Cubic (smart)")
887   Ветка ETangentModeComboState::CubicUser
887     Возвращает LOCTEXT("TangentMode.CubicUser.Label", "Cubic (flat)")
888   Ветка ETangentModeComboState::CubicBreak
888     Возвращает LOCTEXT("TangentMode.CubicBreak.Label", "Cubic (broken)")
889   Ветка ETangentModeComboState::Mixed
889     Возвращает LOCTEXT("TangentMode.Mixed.Label", "Mixed")
890   Ветка ETangentModeComboState::NoKeys
890     Возвращает LOCTEXT("TangentMode.NoKeys.Label", "No keys")
891   Ветка default
891     Вызывает checkNoEntry()
891     Возвращает FText::GetEmpty()
```

<a id="sym-1021391"></a>

## SCurveEditorPanel::GetTangentModeTooltip

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 895 · function

```
FText SCurveEditorPanel::GetTangentModeTooltip() const
```

AST · строки 895–909

```
897 Выбор ветви — switch (DetermineTangentMode())
899   Ветка ETangentModeComboState::Constant
899     Возвращает FCurveEditorCommands::Get().InterpolationConstant->GetDescription()
900   Ветка ETangentModeComboState::Linear
900     Возвращает FCurveEditorCommands::Get().InterpolationLinear->GetDescription()
901   Ветка ETangentModeComboState::CubicAuto
901     Возвращает FCurveEditorCommands::Get().InterpolationCubicAuto->GetDescription()
902   Ветка ETangentModeComboState::CubicSmartAuto
902     Возвращает FCurveEditorCommands::Get().InterpolationCubicSmartAuto->GetDescription()
903   Ветка ETangentModeComboState::CubicUser
903     Возвращает FCurveEditorCommands::Get().InterpolationCubicUser->GetDescription()
904   Ветка ETangentModeComboState::CubicBreak
904     Возвращает FCurveEditorCommands::Get().InterpolationCubicBreak->GetDescription()
905   Ветка ETangentModeComboState::Mixed
905     Возвращает LOCTEXT("TangentMode.Mixed.Tooltip", "The selected keys have different tangent modes.")
906   Ветка ETangentModeComboState::NoKeys
906     Возвращает LOCTEXT("TangentMode.NoKeys.Tooltip", "Add some keys to the curve to set their tangent modes.")
907   Ветка default
907     Вызывает checkNoEntry()
907     Возвращает FText::GetEmpty()
```

<a id="sym-1021392"></a>

## SCurveEditorPanel::GetTangentModeIcon

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 911 · function

```
FSlateIcon SCurveEditorPanel::GetTangentModeIcon() const
```

AST · строки 911–925

```
913 Выбор ветви — switch (DetermineTangentMode())
915   Ветка ETangentModeComboState::Constant
915     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.InterpolationConstant")
916   Ветка ETangentModeComboState::Linear
916     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.InterpolationLinear")
917   Ветка ETangentModeComboState::CubicAuto
917     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.InterpolationCubicAuto")
918   Ветка ETangentModeComboState::CubicSmartAuto
918     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.InterpolationCubicSmartAuto")
919   Ветка ETangentModeComboState::CubicUser
919     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.InterpolationCubicUser")
920   Ветка ETangentModeComboState::CubicBreak
920     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.InterpolationCubicBreak")
921   Ветка ETangentModeComboState::Mixed
921     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.InterpolationMixed")
922   Ветка ETangentModeComboState::NoKeys
922     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.InterpolationMixed")
923   Ветка default
923     Вызывает checkNoEntry()
923     Возвращает FSlateIcon()
```

<a id="sym-1021393"></a>

## SCurveEditorPanel::DetermineTangentMode

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 927 · function

```
SCurveEditorPanel::ETangentModeComboState SCurveEditorPanel::DetermineTangentMode() const
```

AST · строки 927–967

```
929 Если (!CanSetKeyInterpolation())
931   Возвращает ETangentModeComboState::NoKeys
934 Объявляет — const bool bIsConstantCommon = CompareCommonInterpolationMode(RCIM_Constant);
935 Объявляет — const bool bIsLinearCommon = CompareCommonInterpolationMode(RCIM_Linear);
936 Объявляет — const bool bIsCubicAutoCommon = CompareCommonTangentMode(RCIM_Cubic, RCTM_Auto);
937 Объявляет — const bool bIsCubicSmartAutoCommon = CompareCommonTangentMode(RCIM_Cubic, RCTM_SmartAuto);
938 Объявляет — const bool bIsCubicUserCommon = CompareCommonTangentMode(RCIM_Cubic, RCTM_User);
939 Объявляет — const bool bIsCubicBreakCommon = CompareCommonTangentMode(RCIM_Cubic, RCTM_Break);
941 Если (bIsConstantCommon)
943   Возвращает ETangentModeComboState::Constant
945 Если (bIsLinearCommon)
947   Возвращает ETangentModeComboState::Linear
949 Если (bIsCubicAutoCommon)
951   Возвращает ETangentModeComboState::CubicAuto
953 Если (bIsCubicSmartAutoCommon)
955   Возвращает ETangentModeComboState::CubicSmartAuto
957 Если (bIsCubicUserCommon)
959   Возвращает ETangentModeComboState::CubicUser
961 Если (bIsCubicBreakCommon)
963   Возвращает ETangentModeComboState::CubicBreak
966 Возвращает ETangentModeComboState::Mixed
```

<a id="sym-1021394"></a>

## SCurveEditorPanel::GetSplitterVisibility

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 969 · function

```
EVisibility SCurveEditorPanel::GetSplitterVisibility() const
```

AST · строки 969–972

```
971 Возвращает EVisibility::Visible
```

<a id="sym-1021395"></a>

## SCurveEditorPanel::HandleSetKeyAttributesCommand

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 974 · function

```
void SCurveEditorPanel::HandleSetKeyAttributesCommand(FKeyAttributes InKeyAttributes,FText InDescription)
```

AST · строки 974–984

```
976 Если (CurveEditor->Selection.IsEmpty())
978   Вызывает SetKeyAttributesOnAllCurves(InKeyAttributes, InDescription)
980 Иначе
982   Вызывает SetKeyAttributesOnSelection(InKeyAttributes, InDescription)
```

<a id="sym-1021396"></a>

## SCurveEditorPanel::SetKeyAttributesOnSelection

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 986 · function

```
void SCurveEditorPanel::SetKeyAttributesOnSelection(const FKeyAttributes & InKeyAttributes,const FText & InDescription) const
```

AST · строки 986–1000

```
988 Объявляет — using namespace UE::CurveEditor;
989 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(GetCurveEditor(), ECurveChangeFlags::KeyAttributes).TrackSelectedCurves(), InDescription );
993 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->Selection.GetAll())
995   Если (FCurveModel* Curve = CurveEditor->FindCurve(Pair.Key))
997     Вызывает Curve->SetKeyAttributes(Pair.Value.AsArray(), InKeyAttributes)
```

<a id="sym-1021397"></a>

## SCurveEditorPanel::SetKeyAttributesOnAllCurves

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1002 · function

```
void SCurveEditorPanel::SetKeyAttributesOnAllCurves(const FKeyAttributes & InKeyAttributes,const FText & InDescription) const
```

AST · строки 1002–1017

```
1004 Объявляет — using namespace UE::CurveEditor;
1005 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(GetCurveEditor(), ECurveChangeFlags::KeyAttributes).TrackAllCurves(), InDescription );
1009 Перебор — for (const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& Pair : CurveEditor->GetCurves())
1011   Если (FCurveModel* Curve = Pair.Value.Get())
1013     Объявляет — const TArray<FKeyHandle> KeyHandles = Curve->GetAllKeys();
1014     Вызывает Curve->SetKeyAttributes(KeyHandles, InKeyAttributes)
```

<a id="sym-1021398"></a>

## SCurveEditorPanel::SetCurveAttributes

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1019 · function

```
void SCurveEditorPanel::SetCurveAttributes(FCurveAttributes CurveAttributes,FText Description)
```

AST · строки 1019–1034

```
1021 Объявляет — using namespace UE::CurveEditor;
1022 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(CurveEditor, ECurveChangeFlags::CurveAttributes).TrackSelectedCurves(), Description );
1027 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->Selection.GetAll())
1029   Если (FCurveModel* Curve = CurveEditor->FindCurve(Pair.Key))
1031     Вызывает Curve->SetCurveAttributes(CurveAttributes)
```

<a id="sym-1021399"></a>

## SCurveEditorPanel::CompareCommonInterpolationMode

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1036 · function

```
bool SCurveEditorPanel::CompareCommonInterpolationMode(ERichCurveInterpMode InterpMode) const
```

AST · строки 1036–1040

```
1038 Объявляет — const FKeyAttributes& CachedCommonKeyAttributes = SharedCurveInfo->GetCachedCommonKeyAttributes();
1039 Возвращает CachedCommonKeyAttributes.HasInterpMode() && CachedCommonKeyAttributes.GetInterpMode() == InterpMode
```

<a id="sym-1021400"></a>

## SCurveEditorPanel::CompareCommonTangentMode

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1042 · function

```
bool SCurveEditorPanel::CompareCommonTangentMode(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode) const
```

AST · строки 1042–1046

```
1044 Объявляет — const FKeyAttributes& CachedCommonKeyAttributes = SharedCurveInfo->GetCachedCommonKeyAttributes();
1045 Возвращает CompareCommonInterpolationMode(InterpMode) && CachedCommonKeyAttributes.HasTangentMode() && CachedCommonKeyAttributes.GetTangentMode() == TangentMode
```

<a id="sym-1021401"></a>

## SCurveEditorPanel::CompareCommonTangentWeightMode

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1048 · function

```
bool SCurveEditorPanel::CompareCommonTangentWeightMode(ERichCurveInterpMode InterpMode,ERichCurveTangentWeightMode TangentWeightMode) const
```

AST · строки 1048–1052

```
1050 Объявляет — const FKeyAttributes& CachedCommonKeyAttributes = SharedCurveInfo->GetCachedCommonKeyAttributes();
1051 Возвращает CompareCommonInterpolationMode(InterpMode) && CachedCommonKeyAttributes.HasTangentWeightMode() && CachedCommonKeyAttributes.GetTangentWeightMode() == TangentWeightMode
```

<a id="sym-1021402"></a>

## SCurveEditorPanel::CompareCommonPreExtrapolationMode

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1054 · function

```
bool SCurveEditorPanel::CompareCommonPreExtrapolationMode(ERichCurveExtrapolation PreExtrapolationMode) const
```

AST · строки 1054–1058

```
1056 Объявляет — const FCurveAttributes& CachedCommonCurveAttributes = SharedCurveInfo->GetCachedCommonCurveAttributes();
1057 Возвращает CachedCommonCurveAttributes.HasPreExtrapolation() && CachedCommonCurveAttributes.GetPreExtrapolation() == PreExtrapolationMode
```

<a id="sym-1021403"></a>

## SCurveEditorPanel::CompareCommonPostExtrapolationMode

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1060 · function

```
bool SCurveEditorPanel::CompareCommonPostExtrapolationMode(ERichCurveExtrapolation PostExtrapolationMode) const
```

AST · строки 1060–1064

```
1062 Объявляет — const FCurveAttributes& CachedCommonCurveAttributes = SharedCurveInfo->GetCachedCommonCurveAttributes();
1063 Возвращает CachedCommonCurveAttributes.HasPostExtrapolation() && CachedCommonCurveAttributes.GetPostExtrapolation() == PostExtrapolationMode
```

<a id="sym-1021404"></a>

## SCurveEditorPanel::ToggleWeightedTangents

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1066 · function

```
void SCurveEditorPanel::ToggleWeightedTangents()
```

AST · строки 1066–1118

```
1068 Объявляет — using namespace UE::CurveEditor;
1069 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& Selection = CurveEditor->GetSelection().GetAll();
1070 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(CurveEditor, Selection, ECurveChangeFlags::KeyAttributes), LOCTEXT("ToggleWeightedTangents_Transaction", "Toggle Weighted Tangents") );
1076 Объявляет — FKeyAttributes KeyAttributesToAssign = FKeyAttributes().SetTangentWeightMode(RCTWM_WeightedNone);
1078 Объявляет — TMap<FCurveModelID, TArray<FKeyAttributes>> KeyAttributesPerCurve;
1079 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection)
1081   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(Pair.Key);
1082   Если (Curve)
1084     Объявляет — TArray<FKeyAttributes>& KeyAttributes = KeyAttributesPerCurve.Add(Pair.Key);
1085     Вызывает KeyAttributes.SetNum(Pair.Value.Num())
1086     Вызывает Curve->GetKeyAttributes(Pair.Value.AsArray(), KeyAttributes)
1089     Если (KeyAttributesToAssign.GetTangentWeightMode() == RCTWM_WeightedNone)
1091       Перебор — for (const FKeyAttributes& Attributes : KeyAttributes)
1093         Если (Attributes.HasTangentWeightMode() && !(Attributes.HasArriveTangentWeight() || Attributes.HasLeaveTangentWeight()))
1095           Вызывает KeyAttributesToAssign.SetTangentWeightMode(RCTWM_WeightedBoth)
1096           Выходит из ближайшего цикла или switch — break;
1104 Перебор — for (TTuple<FCurveModelID, TArray<FKeyAttributes>>& Pair : KeyAttributesPerCurve)
1106   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(Pair.Key);
1107   Если (Curve)
1109     Перебор — for (FKeyAttributes& Attributes : Pair.Value)
1111       Записывает в Attributes значение KeyAttributesToAssign
1114     Объявляет — TArrayView<const FKeyHandle> KeyHandles = Selection.FindChecked(Pair.Key).AsArray();
1115     Вызывает Curve->SetKeyAttributes(KeyHandles, Pair.Value)
```

<a id="sym-1021405"></a>

## SCurveEditorPanel::CanToggleWeightedTangents

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1120 · function

```
bool SCurveEditorPanel::CanToggleWeightedTangents() const
```

AST · строки 1120–1123

```
1122 Возвращает SharedCurveInfo->DoesSelectionSupportWeightedTangents() && CanSetKeyInterpolation()
```

<a id="sym-1021406"></a>

## SCurveEditorPanel::CanSetKeyInterpolation

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1125 · function

```
bool SCurveEditorPanel::CanSetKeyInterpolation() const
```

AST · строки 1125–1133

```
1129 Возвращает Algo::AnyOf(CurveEditor->GetCurves(), [](const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& Pair) { return Pair.Value && Pair.Value->GetNumKeys() > 0; })
```

<a id="sym-1021407"></a>

## SCurveEditorPanel::CanSetKeyInterpolation::__anon8ae8f8600402

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1130 · function

```
SCurveEditorPanel::CanSetKeyInterpolation::__anon8ae8f8600402(const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& Pair)
```

Лямбда AST · строки 1130–1132

```
1129 Захват лямбды — []
1131 Возвращает Pair.Value && Pair.Value->GetNumKeys() > 0
```

<a id="sym-1021408"></a>

## SCurveEditorPanel::OnKeyDown

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1135 · function

```
FReply SCurveEditorPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1135–1148

```
1137 Если (InKeyEvent.GetKey() == EKeys::Escape)
1139   Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(GetCurveEditor(), LOCTEXT("EscapeKeys", "Press escape"));
1140   Вызывает CurveEditor->Selection.Clear()
1141   Возвращает FReply::Handled()
1143 Иначе
1143   Если (CommandList->ProcessCommandBindings(InKeyEvent))
1145     Возвращает FReply::Handled()
1147 Возвращает FReply::Unhandled()
```

<a id="sym-1021409"></a>

## SCurveEditorPanel::OnMouseEnter

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1150 · function

```
void SCurveEditorPanel::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1150–1154

```
1152 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
1153 Вызывает PendingFocus.SetPendingFocusIfNeeded(AsWeak())
```

<a id="sym-1021410"></a>

## SCurveEditorPanel::OnMouseLeave

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1156 · function

```
void SCurveEditorPanel::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1156–1160

```
1158 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
1159 Вызывает PendingFocus.ResetPendingFocus()
```

<a id="sym-1021411"></a>

## SCurveEditorPanel::EnablePendingFocusOnHovering

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1162 · function

```
void SCurveEditorPanel::EnablePendingFocusOnHovering(const bool InEnabled)
```

Передаёт управление PendingFocus.Enable с аргументами InEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 1162–1165

```
1164 Вызывает PendingFocus.Enable(InEnabled)
```

<a id="sym-1021412"></a>

## SCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1167 · function

```
TSharedRef<SWidget> SCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu(TSharedPtr<FExtender> InExtender)
```

AST · строки 1167–1213

```
1169 Объявляет — FMenuBuilder MenuBuilder(true, CurveEditor->GetCommands(), InExtender);
1172 Вызывает MenuBuilder.BeginSection("Framing", LOCTEXT("FrameHeader", "Frame"))
1174 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ZoomToFit)
1176 Вызывает MenuBuilder.EndSection()
1179 Вызывает MenuBuilder.BeginSection("CurveViewMode", LOCTEXT("CurveViewModeHeader", "Curve View Mode"))
1181 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetViewModeAbsolute)
1182 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetViewModeStacked)
1183 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetViewModeNormalized)
1185 Вызывает MenuBuilder.EndSection()
1187 Вызывает MenuBuilder.BeginSection("TangentVisibility", LOCTEXT("CurveEditorMenuTangentVisibilityHeader", "Tangent Visibility"))
1189 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetAllTangentsVisibility)
1190 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetUserTangentsVisibility)
1191 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetSelectedKeysTangentVisibility)
1192 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetNoTangentsVisibility)
1194 Вызывает MenuBuilder.EndSection()
1196 Вызывает MenuBuilder.AddMenuSeparator()
1197 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleAutoFrameCurveEditor)
1198 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleSnapTimeToSelection)
1199 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleShowBufferedCurves)
1200 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleShowTransportControls)
1201 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleShowBars)
1202 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleShowCurveEditorCurveToolTips)
1203 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ToggleShowValueIndicatorLines)
1205 Вызывает MenuBuilder.BeginSection("CurveColors", LOCTEXT("CurveColorsHeader", "Curve Colors"))
1207 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetRandomCurveColorsForSelected)
1208 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetCurveColorsForSelected)
1210 Вызывает MenuBuilder.EndSection()
1212 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1021413"></a>

## SCurveEditorPanel::MakeCurvesMenu

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1215 · function

```
TSharedRef<SWidget> SCurveEditorPanel::MakeCurvesMenu(TSharedPtr<FExtender> InExtender)
```

AST · строки 1215–1221

```
1217 Объявляет — FMenuBuilder MenuBuilder(true, CurveEditor->GetCommands(), InExtender);
1218 Вызывает AddPreInfinityToMenu(MenuBuilder)
1219 Вызывает AddPostInfinityToMenu(MenuBuilder)
1220 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1021414"></a>

## SCurveEditorPanel::AddPreInfinityToMenu

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1223 · function

```
void SCurveEditorPanel::AddPreInfinityToMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 1223–1234

```
1225 Вызывает InMenuBuilder.BeginSection("PreInfinity", LOCTEXT("CurveEditorMenuPreInfinityHeader", "Pre-Infinity"))
1227 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapConstant)
1228 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapCycle)
1229 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapCycleWithOffset)
1230 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapLinear)
1231 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapOscillate)
1233 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1021415"></a>

## SCurveEditorPanel::AddPostInfinityToMenu

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1236 · function

```
void SCurveEditorPanel::AddPostInfinityToMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 1236–1247

```
1238 Вызывает InMenuBuilder.BeginSection("PostInfinity", LOCTEXT("CurveEditorMenuPostInfinityHeader", "Post-Infinity"))
1240 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapConstant)
1241 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapCycle)
1242 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapCycleWithOffset)
1243 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapLinear)
1244 Вызывает InMenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapOscillate)
1246 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1021416"></a>

## SCurveEditorPanel::GetCurveExtrapolationPreIcon

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1249 · function

```
FSlateIcon SCurveEditorPanel::GetCurveExtrapolationPreIcon() const
```

AST · строки 1249–1276

```
1252 Если (CompareCommonPreExtrapolationMode(RCCE_Constant))
1254   Возвращает FCurveEditorCommands::Get().SetPreInfinityExtrapConstant->GetIcon()
1256 Иначе
1256   Если (CompareCommonPreExtrapolationMode(RCCE_Cycle))
1258     Возвращает FCurveEditorCommands::Get().SetPreInfinityExtrapCycle->GetIcon()
1260   Иначе
1260     Если (CompareCommonPreExtrapolationMode(RCCE_CycleWithOffset))
1262       Возвращает FCurveEditorCommands::Get().SetPreInfinityExtrapCycleWithOffset->GetIcon()
1264     Иначе
1264       Если (CompareCommonPreExtrapolationMode(RCCE_Linear))
1266         Возвращает FCurveEditorCommands::Get().SetPreInfinityExtrapLinear->GetIcon()
1268       Иначе
1268         Если (CompareCommonPreExtrapolationMode(RCCE_Oscillate))
1270           Возвращает FCurveEditorCommands::Get().SetPreInfinityExtrapOscillate->GetIcon()
1272         Иначе
1274           Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCurveEditor.PreInfinityMixed")
```

<a id="sym-1021417"></a>

## SCurveEditorPanel::GetCurveExtrapolationPostIcon

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1278 · function

```
FSlateIcon SCurveEditorPanel::GetCurveExtrapolationPostIcon() const
```

AST · строки 1278–1305

```
1281 Если (CompareCommonPostExtrapolationMode(RCCE_Constant))
1283   Возвращает FCurveEditorCommands::Get().SetPostInfinityExtrapConstant->GetIcon()
1285 Иначе
1285   Если (CompareCommonPostExtrapolationMode(RCCE_Cycle))
1287     Возвращает FCurveEditorCommands::Get().SetPostInfinityExtrapCycle->GetIcon()
1289   Иначе
1289     Если (CompareCommonPostExtrapolationMode(RCCE_CycleWithOffset))
1291       Возвращает FCurveEditorCommands::Get().SetPostInfinityExtrapCycleWithOffset->GetIcon()
1293     Иначе
1293       Если (CompareCommonPostExtrapolationMode(RCCE_Linear))
1295         Возвращает FCurveEditorCommands::Get().SetPostInfinityExtrapLinear->GetIcon()
1297       Иначе
1297         Если (CompareCommonPostExtrapolationMode(RCCE_Oscillate))
1299           Возвращает FCurveEditorCommands::Get().SetPostInfinityExtrapOscillate->GetIcon()
1301         Иначе
1303           Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCurveEditor.PostInfinityMixed")
```

<a id="sym-1021418"></a>

## SCurveEditorPanel::ShowCurveFilterUI

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1308 · function

```
void SCurveEditorPanel::ShowCurveFilterUI(TSubclassOf<UCurveEditorFilterBase> FilterClass)
```

AST · строки 1308–1318

```
1310 Объявляет — TSharedPtr<FTabManager> TabManager = WeakTabManager.Pin();
1311 Объявляет — TSharedPtr<SDockTab> OwnerTab = TabManager.IsValid() ? TabManager->GetOwnerTab() : TSharedPtr<SDockTab>();
1312 Объявляет — TSharedPtr<SWindow> RootWindow = OwnerTab.IsValid() ? OwnerTab->GetParentWindow() : TSharedPtr<SWindow>();
1314 Записывает в FilterPanel значение SCurveEditorFilterPanel::OpenDialog(RootWindow, CurveEditor.ToSharedRef(), FilterClass)
1315 Вызывает FilterPanel->OnFilterClassChanged.BindRaw(this, &SCurveEditorPanel::FilterClassChanged)
1317 Вызывает FilterClassChanged()
```

<a id="sym-1021419"></a>

## SCurveEditorPanel::FilterClassChanged

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1320 · function

```
void SCurveEditorPanel::FilterClassChanged()
```

Передаёт управление OnFilterClassChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1320–1323

```
1322 Вызывает OnFilterClassChanged.ExecuteIfBound()
```

<a id="sym-1021420"></a>

## SCurveEditorPanel::GetScrollPanelGeometry

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1326 · function

```
const FGeometry & SCurveEditorPanel::GetScrollPanelGeometry() const
```

Возвращает результат ScrollBox->GetCachedGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1326–1329

```
1328 Возвращает ScrollBox->GetCachedGeometry()
```

<a id="sym-1021421"></a>

## SCurveEditorPanel::GetViewContainerGeometry

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1331 · function

```
const FGeometry & SCurveEditorPanel::GetViewContainerGeometry() const
```

Возвращает результат CurveViewsContainer->GetCachedGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1331–1334

```
1333 Возвращает CurveViewsContainer->GetCachedGeometry()
```

<a id="sym-1021422"></a>

## UE::CurveEditor::PanelDetail::FillToolbar

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1339 · function

```
void UE::CurveEditor::PanelDetail::FillToolbar(FToolBarBuilder & ToolBarBuilder,TSharedRef<SCurveKeyDetailPanel> InKeyDetailsPanel,TSharedRef<SCurveEditorPanel> InEditorPanel,TSharedRef<FPromotedFilterContainer> InToolbarPromotedFilters,TSharedPtr<FExtender> InExtender)
```

AST · строки 1339–1348

```
1346 Пустое тело функции.
```

<a id="sym-1021423"></a>

## SCurveEditorPanel::GetToolbarExtender

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1351 · function

```
TSharedPtr<FExtender> SCurveEditorPanel::GetToolbarExtender()
```

AST · строки 1351–1365

```
1353 Объявляет — using namespace UE::CurveEditor::PanelDetail;
1357 Объявляет — TSharedPtr<FExtender> Extender = CombineEditorExtensions();
1359 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, GetCommands(), FToolBarExtensionDelegate::CreateSP(this, &SCurveEditorPanel::BuildToolbar, Extender) )
1364 Возвращает Extender
```

<a id="sym-1021424"></a>

## SCurveEditorPanel::CombineEditorExtensions

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1367 · function

```
TSharedPtr<FExtender> SCurveEditorPanel::CombineEditorExtensions() const
```

AST · строки 1367–1385

```
1369 Объявляет — const TSharedRef<FUICommandList>& CommandListRef = GetCommands().ToSharedRef();
1371 Объявляет — ICurveEditorModule& CurveEditorModule = FModuleManager::Get().LoadModuleChecked<ICurveEditorModule>("CurveEditor");
1372 Объявляет — TArray<TSharedPtr<FExtender>> ToolbarExtenders;
1373 Перебор — for (ICurveEditorModule::FCurveEditorMenuExtender& ExtenderCallback : CurveEditorModule.GetAllToolBarMenuExtenders())
1375   Вызывает ToolbarExtenders.Add(ExtenderCallback.Execute(CommandListRef))
1377 Перебор — for (const TSharedRef<ICurveEditorExtension>& Extension : CurveEditor->GetEditorExtensions())
1379   Если (const TSharedPtr<FExtender> OptionalExtender = Extension->MakeToolbarExtender(CommandListRef))
1381     Вызывает ToolbarExtenders.Add(OptionalExtender)
1384 Возвращает FExtender::Combine(ToolbarExtenders)
```

<a id="sym-1021425"></a>

## SCurveEditorPanel::BuildToolbar

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1387 · function

```
void SCurveEditorPanel::BuildToolbar(FToolBarBuilder & InToolBarBuilder,TSharedPtr<FExtender> InBaseExtender)
```

AST · строки 1387–1556

```
1389 Объявляет — using namespace UE::CurveEditor;
1391 Вызывает InToolBarBuilder.BeginSection("View")
1392 Вызывает InToolBarBuilder.BeginStyleOverride("CurveEditorToolbar")
1394 Вызывает InToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SCurveEditorPanel::MakeCurveEditorCurveViewOptionsMenu, InBaseExtender), LOCTEXT("CurveEditor.ViewOptions.Label", "View"), LOCTEXT("CurveEditor.ViewOptions.ToolTip", "View Options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visibility"), false, NAME_None, {}, {}, {}, EUserInterfaceActionType::Button, MakeResizeParams(TEXT("View")) )
1403 Вызывает InToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
1405 Вызывает InToolBarBuilder.EndSection()
1407 Вызывает InToolBarBuilder.BeginSection("Tools")
1409 Вызывает InToolBarBuilder.BeginStyleOverride("CurveEditorToolBar.ToolsCombo")
1410 Вызывает InToolBarBuilder.SetLabelVisibility(EVisibility::Visible)
1411 Вызывает InToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SCurveEditorPanel::MakeToolsComboMenu, InBaseExtender), TAttribute<FText>(this, &SCurveEditorPanel::GetCurrentToolLabel), FText::GetEmpty(), TAttribute<FSlateIcon>(this, &SCurveEditorPanel::GetCurrentToolIcon), false, NAME_None, {}, {}, {}, EUserInterfaceActionType::Button, MakeResizeParams(TEXT("Tools")) )
1420 Вызывает InToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
1421 Вызывает InToolBarBuilder.EndStyleOverride()
1423 Вызывает InToolBarBuilder.EndSection()
1425 Вызывает InToolBarBuilder.BeginSection("Key Details")
1427 Объявляет — FMenuEntryStyleParams StyleParams;
1428 Записывает в StyleParams.VerticalAlignment значение VAlign_Fill
1430 Вызывает InToolBarBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ KeyDetailsView.ToSharedRef() ] , StyleParams, NAME_None, true, {}, {}, MakeResizeParams(TEXT("KeyDetails")))
1439 Вызывает InToolBarBuilder.EndSection()
1441 Вызывает InToolBarBuilder.BeginSection("Adjustment")
1444 Объявляет — TAttribute<FSlateIcon> AxisSnappingModeIcon;
1445 Вызывает AxisSnappingModeIcon.Bind(TAttribute<FSlateIcon>::FGetter::CreateLambda([this] { switch (this->GetCurveEditor()->GetAxisSnap().RestrictedAxisList) { case ECurveEditorSnapAxis::CESA_X: return FCurveEditorCommands::Get().SetAxisSnappingHorizontal->GetIcon(); case ECurveEditorSnapAxis::CESA_Y: return FCurveEditorCommands::Get().SetAxisSnappingVertical->GetIcon(); default: // ECurveEditorSnapAxis::CESA_None return FCurveEditorCommands::Get().SetAxisSnappingNone->GetIcon(); } }))
1456 Вызывает InToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SCurveEditorPanel::MakeAxisSnapMenu), LOCTEXT("AxisSnappingOptions", "Axis Snapping"), LOCTEXT("AxisSnappingOptionsToolTip", "Choose which axes movement tools are locked to."), AxisSnappingModeIcon, false, NAME_None, {}, {}, {}, EUserInterfaceActionType::Button, MakeResizeParams(TEXT("AxisSnapping")) )
1467 Вызывает InToolBarBuilder.AddToolBarButton( FCurveEditorCommands::Get().ToggleInputSnapping, NAME_None, {}, {}, {}, NAME_None, {}, {}, {}, MakeResizeParams(TEXT("ToggleInputSnapping")) )
1474 Объявляет — FUIAction TimeSnapMenuAction(FExecuteAction(), FCanExecuteAction::CreateLambda([this] { return !this->DisabledTimeSnapTooltipAttribute.IsSet(); }));
1475 Вызывает InToolBarBuilder.AddComboButton( TimeSnapMenuAction, FOnGetContent::CreateSP(this, &SCurveEditorPanel::MakeTimeSnapMenu), LOCTEXT("TimeSnappingOptions", "Time Snapping"), TAttribute<FText>(this, &SCurveEditorPanel::GetTimeSnapMenuTooltip), TAttribute<FSlateIcon>(), true, NAME_None, {}, {}, {}, EUserInterfaceActionType::Button, MakeResizeParams(TEXT("TimeSnapping")) )
1487 Вызывает InToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().ToggleOutputSnapping, NAME_None, {}, {}, {}, NAME_None, {}, {}, {}, MakeResizeParams(TEXT("ToggleOutputSnapping")) )
1493 Вызывает InToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SCurveEditorPanel::MakeGridSpacingMenu), LOCTEXT("GridSnappingOptions", "Grid Snapping"), LOCTEXT("GridSnappingOptionsToolTip", "Choose the spacing between horizontal grid lines."), TAttribute<FSlateIcon>(), true, NAME_None, {}, {}, {}, EUserInterfaceActionType::Button, MakeResizeParams(TEXT("GridSnapping")) )
1504 Вызывает InToolBarBuilder.EndSection()
1506 Вызывает InToolBarBuilder.BeginSection("Tangents")
1508 Вызывает InToolBarBuilder.BeginStyleOverride("CurveEditorToolBar.TangentMode")
1509 Вызывает InToolBarBuilder.SetLabelVisibility(EVisibility::Visible)
1510 Вызывает InToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SCurveEditorPanel::MakeTangentModeMenu), TAttribute<FText>::CreateSP(this, &SCurveEditorPanel::GetTangentModeLabel), TAttribute<FText>::CreateSP(this, &SCurveEditorPanel::GetTangentModeTooltip), TAttribute<FSlateIcon>::CreateSP(this, &SCurveEditorPanel::GetTangentModeIcon), false, NAME_None, {}, {}, {}, EUserInterfaceActionType::Button, MakeResizeParams(TEXT("TangentMenu")) )
1519 Вызывает InToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
1520 Вызывает InToolBarBuilder.EndStyleOverride()
1522 Объявляет — const int32 SupportedTangentTypes = this->CurveEditor->GetSupportedTangentTypes();
1523 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicWeighted)
1525   Вызывает InToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().InterpolationToggleWeighted, NAME_None, {}, {}, {}, NAME_None, {}, {}, {}, MakeResizeParams(TEXT("InterpolationToggleWeighted")) )
1530 Вызывает InToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().FlattenTangents, NAME_None, {}, {}, {}, NAME_None, {}, {}, {}, MakeResizeParams(TEXT("FlattenTangents")) )
1534 Вызывает InToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().StraightenTangents, NAME_None, {}, {}, {}, NAME_None, {}, {}, {}, MakeResizeParams(TEXT("StraightenTangents")) )
1539 Вызывает InToolBarBuilder.EndSection()
1541 Вызывает InToolBarBuilder.BeginSection("Curves")
1543 Вызывает InToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SCurveEditorPanel::MakeCurvesMenu, InBaseExtender), LOCTEXT("CurveEditor.CurvesCombo.Label", "Curves"), LOCTEXT("CurveEditor.CurvesCombo.ToolTip", "Curves"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.Curves") )
1550 Вызывает InToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
1552 Вызывает GetCurveEditor()->GetToolbarPromotedFilters()->AppendToBuilder(InToolBarBuilder)
1553 Вызывает InToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().OpenUserImplementableFilterWindow)
1555 Вызывает InToolBarBuilder.EndStyleOverride()
```

<a id="sym-1021426"></a>

## SCurveEditorPanel::BuildToolbar::__anon8ae8f8600502

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1445 · function

```
SCurveEditorPanel::BuildToolbar::__anon8ae8f8600502
```

Лямбда AST · строки 1445–1455

```
1445 Захват лямбды — [this]
1446 Выбор ветви — switch (this->GetCurveEditor()->GetAxisSnap().RestrictedAxisList)
1448   Ветка ECurveEditorSnapAxis::CESA_X
1449     Возвращает FCurveEditorCommands::Get().SetAxisSnappingHorizontal->GetIcon()
1450   Ветка ECurveEditorSnapAxis::CESA_Y
1451     Возвращает FCurveEditorCommands::Get().SetAxisSnappingVertical->GetIcon()
1452   Ветка default
1453     Возвращает FCurveEditorCommands::Get().SetAxisSnappingNone->GetIcon()
```

<a id="sym-1021427"></a>

## SCurveEditorPanel::BuildToolbar::__anon8ae8f8600602

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1474 · function

```
SCurveEditorPanel::BuildToolbar::__anon8ae8f8600602
```

Лямбда AST · строки 1474–1474

```
1474 Захват лямбды — [this]
1474 Возвращает !this->DisabledTimeSnapTooltipAttribute.IsSet()
```

<a id="sym-1021428"></a>

## SCurveEditorPanel::MakeTimeSnapMenu

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1558 · function

```
TSharedRef<SWidget> SCurveEditorPanel::MakeTimeSnapMenu()
```

AST · строки 1558–1580

```
1560 Объявляет — TSharedRef<SWidget> InputSnapWidget = SNew(SFrameRatePicker) .Value_Lambda([this] { return this->CurveEditor->InputSnapRateAttribute.Get(); }) .OnValueChanged_Lambda([this](FFrameRate InFrameRate) { this->CurveEditor->InputSnapRateAttribute = InFrameRate; }) .PresetValues({ // We re-use the common frame rates but omit some of them. FCommonFrameRateInfo{ FCommonFrameRates::FPS_12(), LOCTEXT("Snap_Input_Twelve", "82ms (1/12s)"), LOCTEXT("Snap_Input_Description_Twelve", "Snap time values to one twelfth of a second (ie: 12fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_15(), LOCTEXT("Snap_Input_Fifteen", "66ms (1/15s)"), LOCTEXT("Snap_Input_Description_Fifteen", "Snap time values to one fifteenth of a second (ie: 15fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_24(), LOCTEXT("Snap_Input_TwentyFour", "42ms (1/24s)"), LOCTEXT("Snap_Input_Description_TwentyFour", "Snap time values to one twenty-fourth of a second (ie: 24fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_25(), LOCTEXT("Snap_Input_TwentyFive", "40ms (1/25s)"), LOCTEXT("Snap_Input_Description_TwentyFive", "Snap time values to one twenty-fifth of a second (ie: 25fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_30(), LOCTEXT("Snap_Input_Thirty", "33ms (1/30s)"), LOCTEXT("Snap_Input_Description_Thirty", "Snap time values to one thirtieth of a second (ie: 30fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_48(), LOCTEXT("Snap_Input_FourtyEight", "21ms (1/48s)"), LOCTEXT("Snap_Input_Description_FourtyEight", "Snap time values to one fourth-eight of a second (ie: 48fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_50(), LOCTEXT("Snap_Input_Fifty", "20ms (1/50s)"), LOCTEXT("Snap_Input_Description_Fifty", "Snap time values to one fiftieth of a second (ie: 50fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_60(), LOCTEXT("Snap_Input_Sixty", "16ms (1/60s)"), LOCTEXT("Snap_Input_Description_Sixty", "Snap time values to one sixtieth of a second (ie: 60fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_100(), LOCTEXT("Snap_Input_OneHundred", "10ms (1/100s)"), LOCTEXT("Snap_Input_Description_OneHundred", "Snap time values to one one-hundredth of a second (ie: 100fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_120(), LOCTEXT("Snap_Input_OneHundredTwenty", "8ms (1/120s)"), LOCTEXT("Snap_Input_Description_OneHundredTwenty", "Snap time values to one one-hundred-twentieth of a second (ie: 120fps)") }, FCommonFrameRateInfo{ FCommonFrameRates::FPS_240(), LOCTEXT("Snap_Input_TwoHundredFourty", "4ms (1/240s)"), LOCTEXT("Snap_Input_Description_TwoHundredFourty", "Snap time values to one two-hundred-fourtieth of a second (ie: 240fps)") } });
1579 Возвращает InputSnapWidget
```

<a id="sym-1021429"></a>

## SCurveEditorPanel::MakeTimeSnapMenu::__anon8ae8f8600702

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1562 · function

```
SCurveEditorPanel::MakeTimeSnapMenu::__anon8ae8f8600702
```

Лямбда AST · строки 1562–1562

```
1562 Захват лямбды — [this]
1562 Возвращает this->CurveEditor->InputSnapRateAttribute.Get()
```

<a id="sym-1021430"></a>

## SCurveEditorPanel::MakeTimeSnapMenu::__anon8ae8f8600802

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1563 · function

```
SCurveEditorPanel::MakeTimeSnapMenu::__anon8ae8f8600802(FFrameRate InFrameRate)
```

Лямбда AST · строки 1563–1563

```
1563 Захват лямбды — [this]
1563 Записывает в this->CurveEditor->InputSnapRateAttribute значение InFrameRate
```

<a id="sym-1021431"></a>

## SCurveEditorPanel::GetTimeSnapMenuTooltip

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1582 · function

```
FText SCurveEditorPanel::GetTimeSnapMenuTooltip() const
```

AST · строки 1582–1591

```
1585 Если (DisabledTimeSnapTooltipAttribute.IsSet())
1587   Возвращает DisabledTimeSnapTooltipAttribute.Get()
1590 Возвращает LOCTEXT("TimeSnappingOptionsToolTip", "Choose what precision the Time axis is snapped to while moving keys.")
```

<a id="sym-1021432"></a>

## SCurveEditorPanel::MakeGridSpacingMenu

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1593 · function

```
TSharedRef<SWidget> SCurveEditorPanel::MakeGridSpacingMenu()
```

AST · строки 1593–1617

```
1595 Объявляет — TArray<SGridLineSpacingList::FNamedValue> SpacingAmounts;
1598 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(0.1f, LOCTEXT("OneTenth", "0.1"), LOCTEXT("Description_OneTenth", "Set grid spacing to 1/10th")))
1599 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(0.5f, LOCTEXT("OneHalf", "0.5"), LOCTEXT("Description_OneHalf", "Set grid spacing to 1/2")))
1600 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(1.0f, LOCTEXT("One", "1"), LOCTEXT("Description_One", "Set grid spacing to 1")))
1601 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(2.0f, LOCTEXT("Two", "2"), LOCTEXT("Description_Two", "Set grid spacing to 2")))
1602 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(5.0f, LOCTEXT("Five", "5"), LOCTEXT("Description_Five", "Set grid spacing to 5")))
1603 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(10.0f, LOCTEXT("Ten", "10"), LOCTEXT("Description_Ten", "Set grid spacing to 10")))
1604 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(50.0f, LOCTEXT("Fifty", "50"), LOCTEXT("Description_50", "Set grid spacing to 50")))
1605 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(100.0f, LOCTEXT("OneHundred", "100"), LOCTEXT("Description_OneHundred", "Set grid spacing to 100")))
1606 Вызывает SpacingAmounts.Add(SGridLineSpacingList::FNamedValue(TOptional<float>(), LOCTEXT("Automatic", "Automatic"), LOCTEXT("Description_Automatic", "Set grid spacing to automatic")))
1608 Объявляет — TSharedRef<SWidget> OutputSnapWidget = SNew(SGridLineSpacingList) .DropDownValues(SpacingAmounts) .MinDesiredValueWidth(60) .Value_Lambda([this]() -> TOptional<float> { return this->CurveEditor->FixedGridSpacingAttribute.Get(); }) .OnValueChanged_Lambda([this](TOptional<float> InNewOutputSnap) { this->CurveEditor->FixedGridSpacingAttribute = InNewOutputSnap; }) .HeaderText(LOCTEXT("CurveEditorMenuGridSpacingHeader", "Grid Spacing"));
1616 Возвращает OutputSnapWidget
```

<a id="sym-1021433"></a>

## SCurveEditorPanel::MakeGridSpacingMenu::__anon8ae8f8600902

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1612 · function

```
TOptional<float> SCurveEditorPanel::MakeGridSpacingMenu::__anon8ae8f8600902()
```

Лямбда AST · строки 1612–1612

```
1612 Захват лямбды — [this]
1612 Возвращает this->CurveEditor->FixedGridSpacingAttribute.Get()
```

<a id="sym-1021434"></a>

## SCurveEditorPanel::MakeGridSpacingMenu::__anon8ae8f8600a02

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1613 · function

```
SCurveEditorPanel::MakeGridSpacingMenu::__anon8ae8f8600a02(TOptional<float> InNewOutputSnap)
```

Лямбда AST · строки 1613–1613

```
1613 Захват лямбды — [this]
1613 Записывает в this->CurveEditor->FixedGridSpacingAttribute значение InNewOutputSnap
```

<a id="sym-1021435"></a>

## SCurveEditorPanel::MakeAxisSnapMenu

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1619 · function

```
TSharedRef<SWidget> SCurveEditorPanel::MakeAxisSnapMenu()
```

AST · строки 1619–1628

```
1621 Объявляет — FMenuBuilder MenuBuilder(true, GetCommands());
1623 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetAxisSnappingNone)
1624 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetAxisSnappingHorizontal)
1625 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SetAxisSnappingVertical)
1627 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1021436"></a>

## SCurveEditorPanel::IsInlineEditPanelEditable

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1630 · function

```
bool SCurveEditorPanel::IsInlineEditPanelEditable() const
```

AST · строки 1630–1633

```
1632 Возвращает CurveEditor->GetSelection().Count() > 0
```

<a id="sym-1021437"></a>

## SCurveEditorPanel::ShouldInstructionOverlayBeVisible

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1635 · function

```
EVisibility SCurveEditorPanel::ShouldInstructionOverlayBeVisible() const
```

AST · строки 1635–1640

```
1638 Объявляет — const bool bCurvesAreVisible = CurveEditor->GetTreeSelection().Num() > 0 || CurveEditor->GetPinnedCurves().Num() > 0;
1639 Возвращает bCurvesAreVisible ? EVisibility::Hidden : EVisibility::HitTestInvisible
```

<a id="sym-1021438"></a>

## SCurveEditorPanel::MakeToolsComboMenu

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1642 · function

```
TSharedRef<SWidget> SCurveEditorPanel::MakeToolsComboMenu(TSharedPtr<FExtender> InExtender)
```

AST · строки 1642–1651

```
1644 Объявляет — FMenuBuilder MenuBuilder(true, CurveEditor->GetCommands(), InExtender);
1646 Вызывает MenuBuilder.BeginSection(TEXT("Tools"))
1647 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().DeactivateCurrentTool)
1648 Вызывает MenuBuilder.EndSection()
1650 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1021439"></a>

## SCurveEditorPanel::GetCurrentToolLabel

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1653 · function

```
FText SCurveEditorPanel::GetCurrentToolLabel() const
```

AST · строки 1653–1657

```
1655 Объявляет — const ICurveEditorToolExtension* CurrentTool = GetCurveEditor()->GetCurrentTool();
1656 Возвращает CurrentTool ? CurrentTool->GetLabel() : FCurveEditorCommands::Get().DeactivateCurrentTool->GetLabel()
```

<a id="sym-1021440"></a>

## SCurveEditorPanel::GetCurrentToolDescription

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1659 · function

```
FText SCurveEditorPanel::GetCurrentToolDescription() const
```

AST · строки 1659–1663

```
1661 Объявляет — const ICurveEditorToolExtension* CurrentTool = GetCurveEditor()->GetCurrentTool();
1662 Возвращает CurrentTool ? CurrentTool->GetDescription() : FCurveEditorCommands::Get().DeactivateCurrentTool->GetDescription()
```

<a id="sym-1021441"></a>

## SCurveEditorPanel::GetCurrentToolIcon

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1665 · function

```
FSlateIcon SCurveEditorPanel::GetCurrentToolIcon() const
```

AST · строки 1665–1669

```
1667 Объявляет — const ICurveEditorToolExtension* CurrentTool = GetCurveEditor()->GetCurrentTool();
1668 Возвращает CurrentTool ? CurrentTool->GetIcon() : FCurveEditorCommands::Get().DeactivateCurrentTool->GetIcon()
```

<a id="sym-1021442"></a>

## SCurveEditorPanel::OnSplitterFinishedResizing

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1671 · function

```
void SCurveEditorPanel::OnSplitterFinishedResizing()
```

AST · строки 1671–1680

```
1673 Объявляет — SSplitter::FSlot const& LeftSplitterSlot = TreeViewSplitter->SlotAt(0);
1674 Объявляет — SSplitter::FSlot const& RightSplitterSlot = TreeViewSplitter->SlotAt(1);
1676 Вызывает OnColumnFillCoefficientChanged(LeftSplitterSlot.GetSizeValue(), 0)
1677 Вызывает OnColumnFillCoefficientChanged(RightSplitterSlot.GetSizeValue(), 1)
1679 Вызывает CurveEditor->GetSettings()->SetTreeViewWidth(LeftSplitterSlot.GetSizeValue())
```

<a id="sym-1021443"></a>

## SCurveEditorPanel::OnColumnFillCoefficientChanged

Source/Editor/CurveEditor/Private/SCurveEditorPanel.cpp, строка 1682 · function

```
void SCurveEditorPanel::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

AST · строки 1682–1685

```
1684 Записывает в ColumnFillCoefficients[ColumnIndex] значение FillCoefficient
```

<a id="sym-1021444"></a>

## SCurveEditorToolProperties::Construct

Source/Editor/CurveEditor/Private/SCurveEditorToolProperties.cpp, строка 19 · function

```
void SCurveEditorToolProperties::Construct(const FArguments & InArgs,TSharedRef<FCurveEditor> InCurveEditor,FCurveEditorToolID InToolId)
```

AST · строки 19–46

```
21 Записывает в WeakCurveEditor значение InCurveEditor
22 Записывает в ToolId значение InToolId
24 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Объявляет — FDetailsViewArgs DetailsViewArgs;
26 Записывает в DetailsViewArgs.bAllowSearch значение false
27 Записывает в DetailsViewArgs.bShowScrollBar значение false
28 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
30 Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
31 Записывает в StructureDetailsViewArgs.bShowObjects значение true
32 Записывает в StructureDetailsViewArgs.bShowAssets значение true
33 Записывает в StructureDetailsViewArgs.bShowClasses значение true
34 Записывает в StructureDetailsViewArgs.bShowInterfaces значение true
36 Записывает в DetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, nullptr)
38 Вызывает DetailsView->GetOnFinishedChangingPropertiesDelegate().AddSP(this, &SCurveEditorToolProperties::OnFinishedChangingProperties)
40 Вызывает OnToolChanged(ToolId)
42 Операция — ChildSlot [ DetailsView->GetWidget().ToSharedRef() ]
```

<a id="sym-1021445"></a>

## SCurveEditorToolProperties::OnToolChanged

Source/Editor/CurveEditor/Private/SCurveEditorToolProperties.cpp, строка 48 · function

```
void SCurveEditorToolProperties::OnToolChanged(FCurveEditorToolID NewToolId)
```

AST · строки 48–63

```
50 Записывает в ToolId значение NewToolId
52 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
54 Если (CurveEditor)
56   Объявляет — TSharedPtr<FOnOptionsRefresh> OnOptionsRefreshDelegate;
57   Если (CurveEditor->GetToolExtensions().Contains(ToolId))
59     Вызывает CurveEditor->GetToolExtensions()[ToolId]->OnOptionsRefreshDelegate.AddSP(this, &SCurveEditorToolProperties::RebuildProperties)
62 Вызывает RebuildProperties()
```

<a id="sym-1021446"></a>

## SCurveEditorToolProperties::RebuildProperties

Source/Editor/CurveEditor/Private/SCurveEditorToolProperties.cpp, строка 65 · function

```
void SCurveEditorToolProperties::RebuildProperties()
```

AST · строки 65–82

```
67 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
68 Если (CurveEditor)
70   Объявляет — TSharedPtr<FStructOnScope> ToolOptions;
71   Если (CurveEditor->GetToolExtensions().Contains(ToolId))
73     Записывает в ToolOptions значение CurveEditor->GetToolExtensions()[ToolId]->GetToolOptions()
74     Вызывает DetailsView->SetStructureData(ToolOptions)
76   Иначе
78     Записывает в ToolOptions значение nullptr
79     Вызывает DetailsView->SetStructureData(nullptr)
```

<a id="sym-1021447"></a>

## SCurveEditorToolProperties::OnFinishedChangingProperties

Source/Editor/CurveEditor/Private/SCurveEditorToolProperties.cpp, строка 84 · function

```
void SCurveEditorToolProperties::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 84–94

```
86 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
87 Если (CurveEditor)
89   Если (CurveEditor->GetCurrentTool())
91     Вызывает CurveEditor->GetCurrentTool()->OnToolOptionsUpdated(PropertyChangedEvent)
```

<a id="sym-1021448"></a>

## SCurveEditorView::SCurveEditorView

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 35 · function

```
SCurveEditorView::SCurveEditorView()
```

AST · строки 35–55

```
36 Инициализирует — : bPinned(0) , bInteractive(1) , bFixedOutputBounds(0) , bAutoSize(1) , bAllowEmpty(0) , bAllowModelViewTransforms(1) , bUpdateModelViewTransforms(0) , bNeedsDefaultGridLinesH(1) , bNeedsDefaultGridLinesV(1)
46 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CurveCacheFlags = ECurveCacheFlags::All;
48 Записывает в CachedValues.CachedActiveCurvesSerialNumber значение 0xFFFFFFFF
49 Записывает в CachedValues.CachedSelectionSerialNumber значение 0xFFFFFFFF
50 Записывает в CachedValues.CachedGeometrySize.X значение -1
51 Записывает в CachedValues.CachedGeometrySize.Y значение -1
52 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CurveDrawParamsCache = MakeShared<UE::CurveEditor::FCurveDrawParamsCache>();
```

<a id="sym-1021449"></a>

## SCurveEditorView::~SCurveEditorView

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 58 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SCurveEditorView::~SCurveEditorView()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1021450"></a>

## SCurveEditorView::ComputeDesiredSize

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 63 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FVector2D SCurveEditorView::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 63–67

```
65 Объявляет — FVector2D ContentDesiredSize = SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier);
66 Возвращает FVector2D(ContentDesiredSize.X, FixedHeight.Get(ContentDesiredSize.Y))
```

<a id="sym-1021451"></a>

## SCurveEditorView::Tick

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 69 · function

```
void SCurveEditorView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 69–77

```
71 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
73 Если (bAllowModelViewTransforms)
75   Вызывает UpdateCurveViewTransformsFromModels()
```

<a id="sym-1021452"></a>

## SCurveEditorView::UpdateCurveViewTransformsFromModels

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 79 · function

```
void SCurveEditorView::UpdateCurveViewTransformsFromModels()
```

AST с фрагментами · строки 79–110

```
81 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
83 Если (!CurveEditor)
85   Завершает вызов без значения
88 Объявляет — bool bTransformChanged = false;
89 Перебор — for (TPair<FCurveModelID, FCurveInfo>& CurveInfo : CurveInfoByID)
91   Объявляет — const FCurveModel* CurveModel = CurveEditor->FindCurve(CurveInfo.Key);
92   Если (CurveModel)
94     Объявляет — FTransform2d PreviousTransform = CurveInfo.Value.ViewToCurveTransform;
96     Записывает в CurveInfo.Value.ViewToCurveTransform значение CurveModel->GetCurveTransform()
98     Обновляет bTransformChanged операцией |= с (CurveInfo.Value.ViewToCurveTransform != PreviousTransform)
102 Если (bTransformChanged)
104   Вызывает CurveDrawParamsCache->Invalidate(SharedThis(this))
106   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CurveCacheFlags = ECurveCacheFlags::All;
108   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1021453"></a>

## SCurveEditorView::GetInputBounds

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 112 · function

```
void SCurveEditorView::GetInputBounds(double & OutInputMin,double & OutInputMax) const
```

AST · строки 112–138

```
114 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
115 Если (CurveEditor)
117   Вызывает CurveEditor->GetBounds().GetInputBounds(OutInputMin, OutInputMax)
120   Объявляет — const FGeometry& ViewGeometry = GetCachedGeometry();
121   Объявляет — const FGeometry ContainerGeometry = CurveEditor->GetPanel().IsValid() ? CurveEditor->GetPanel()->GetViewContainerGeometry() : ViewGeometry;
123   Объявляет — const float ContainerWidth = ContainerGeometry.GetLocalSize().X;
124   Объявляет — const float ViewWidth = ViewGeometry.GetLocalSize().X;
126   Если (ViewWidth > 0.f)
128     Объявляет — const float LeftPixelCrop = ViewGeometry.LocalToAbsolute(FVector2D(0.f, 0.f)).X - ContainerGeometry.LocalToAbsolute(FVector2D(0.f, 0.f)).X;
129     Объявляет — const float RightPixelCrop = ContainerGeometry.LocalToAbsolute(FVector2D(ContainerWidth, 0.f)).X - ViewGeometry.LocalToAbsolute(FVector2D(ViewWidth, 0.f)).X;
131     Объявляет — const double ContainerInputPerPixel = (OutInputMax - OutInputMin) / ContainerWidth;
134     Обновляет OutInputMin операцией += с ContainerInputPerPixel * LeftPixelCrop
135     Обновляет OutInputMax операцией -= с ContainerInputPerPixel * RightPixelCrop
```

<a id="sym-1021454"></a>

## SCurveEditorView::GetViewSpace

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 140 · function

```
FCurveEditorScreenSpace SCurveEditorView::GetViewSpace() const
```

AST · строки 140–146

```
142 Объявляет — double InputMin = 0.0, InputMax = 1.0;
143 Вызывает GetInputBounds(InputMin, InputMax)
145 Возвращает FCurveEditorScreenSpace(GetCachedGeometry().GetLocalSize(), InputMin, InputMax, OutputMin, OutputMax)
```

<a id="sym-1021455"></a>

## SCurveEditorView::GetCurveSpace

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 148 · function

```
FCurveEditorScreenSpace SCurveEditorView::GetCurveSpace(FCurveModelID CurveID) const
```

AST · строки 148–173

```
150 Вызывает const_cast<SCurveEditorView*>(this)->UpdateCustomAxes()
152 Объявляет — FCurveInfo CurveInfo = CurveInfoByID.FindRef(CurveID);
154 Объявляет — FTransform2d CurveTransform = CurveInfo.ViewToCurveTransform;
156 Объявляет — double InputMin = 0.0, InputMax = 1.0;
157 Вызывает GetInputBounds(InputMin, InputMax)
159 Объявляет — double AxisOutputMin = OutputMin;
160 Объявляет — double AxisOutputMax = OutputMax;
161 Если (CurveInfo.HorizontalAxis)
163   Записывает в InputMin значение CustomHorizontalAxes[CurveInfo.HorizontalAxis.Index].Min
164   Записывает в InputMax значение CustomHorizontalAxes[CurveInfo.HorizontalAxis.Index].Max
166 Если (CurveInfo.VerticalAxis)
168   Записывает в AxisOutputMin значение CustomVerticalAxes[CurveInfo.VerticalAxis.Index].Min
169   Записывает в AxisOutputMax значение CustomVerticalAxes[CurveInfo.VerticalAxis.Index].Max
172 Возвращает FCurveEditorScreenSpace(GetCachedGeometry().GetLocalSize(), InputMin, InputMax, AxisOutputMin, AxisOutputMax).ToCurveSpace(CurveTransform)
```

<a id="sym-1021456"></a>

## SCurveEditorView::GetViewToCurveTransform

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 175 · function

```
FTransform2d SCurveEditorView::GetViewToCurveTransform(FCurveModelID CurveID) const
```

AST · строки 175–180

```
177 Объявляет — FCurveInfo CurveInfo = CurveInfoByID.FindRef(CurveID);
178 Объявляет — FTransform2d CurveTransform = CurveInfo.ViewToCurveTransform;
179 Возвращает CurveTransform
```

<a id="sym-1021457"></a>

## SCurveEditorView::GetHorizontalAxisSpace

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 182 · function

```
FCurveEditorScreenSpaceH SCurveEditorView::GetHorizontalAxisSpace(FCurveEditorViewAxisID ID) const
```

AST · строки 182–198

```
184 Объявляет — double Min = 0.0;
185 Объявляет — double Max = 1.0;
187 Если (ID)
189   Записывает в Min значение CustomHorizontalAxes[ID].Min
190   Записывает в Max значение CustomHorizontalAxes[ID].Max
192 Иначе
194   Вызывает GetInputBounds(Min, Max)
197 Возвращает FCurveEditorScreenSpaceH(GetCachedGeometry().GetLocalSize().X, Min, Max)
```

<a id="sym-1021458"></a>

## SCurveEditorView::GetVerticalAxisSpace

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 200 · function

```
FCurveEditorScreenSpaceV SCurveEditorView::GetVerticalAxisSpace(FCurveEditorViewAxisID ID) const
```

AST · строки 200–211

```
202 Объявляет — double Min = OutputMin;
203 Объявляет — double Max = OutputMax;
205 Если (ID)
207   Записывает в Min значение CustomVerticalAxes[ID].Min
208   Записывает в Max значение CustomVerticalAxes[ID].Max
210 Возвращает FCurveEditorScreenSpaceV(GetCachedGeometry().GetLocalSize().X, Min, Max)
```

<a id="sym-1021459"></a>

## SCurveEditorView::GetAxisForCurve

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 213 · function

```
FCurveEditorViewAxisID SCurveEditorView::GetAxisForCurve(FCurveModelID CurveID,ECurveEditorAxisOrientation Axis) const
```

AST · строки 213–222

```
215 Вызывает const_cast<SCurveEditorView*>(this)->UpdateCustomAxes()
217 Объявляет — FCurveInfo CurveInfo = CurveInfoByID.FindRef(CurveID);
219 Возвращает (Axis == ECurveEditorAxisOrientation::Horizontal) ? CurveInfo.HorizontalAxis : CurveInfo.VerticalAxis
```

<a id="sym-1021460"></a>

## SCurveEditorView::GetAxis

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 224 · function

```
TSharedPtr<FCurveEditorAxis> SCurveEditorView::GetAxis(FCurveEditorViewAxisID ID,ECurveEditorAxisOrientation Axis) const
```

AST · строки 224–234

```
226 Если (!ID)
228   Возвращает nullptr
231 Возвращает (Axis == ECurveEditorAxisOrientation::Horizontal) ? CustomHorizontalAxes[ID.Index].Axis : CustomVerticalAxes[ID.Index].Axis
```

<a id="sym-1021461"></a>

## SCurveEditorView::AddCurve

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 236 · function

```
void SCurveEditorView::AddCurve(FCurveModelID CurveID)
```

AST · строки 236–244

```
238 Вызывает CurveInfoByID.Add(CurveID, FCurveInfo{CurveInfoByID.Num()})
239 Вызывает OnCurveListChanged()
240 Если (bAllowModelViewTransforms)
242   Записывает в bUpdateModelViewTransforms значение true
```

<a id="sym-1021462"></a>

## SCurveEditorView::RemoveCurve

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 246 · function

```
void SCurveEditorView::RemoveCurve(FCurveModelID CurveID)
```

AST · строки 246–269

```
248 Если (FCurveInfo* InfoToRemove = CurveInfoByID.Find(CurveID))
250   Объявляет — const int32 CurveIndex = InfoToRemove->CurveIndex;
251   Записывает в InfoToRemove значение nullptr
253   Вызывает CurveInfoByID.Remove(CurveID)
255   Перебор — for (TTuple<FCurveModelID, FCurveInfo>& Info : CurveInfoByID)
257     Если (Info.Value.CurveIndex > CurveIndex)
259       Операция — --Info.Value.CurveIndex
263   Вызывает OnCurveListChanged()
264   Если (bAllowModelViewTransforms)
266     Записывает в bUpdateModelViewTransforms значение true
```

<a id="sym-1021463"></a>

## SCurveEditorView::UpdateCustomAxes

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 271 · function

```
void SCurveEditorView::UpdateCustomAxes()
```

AST · строки 271–418

```
273 Если (!bUpdateModelViewTransforms)
275   Завершает вызов без значения
278 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
279 Вызывает check(CurveEditor.IsValid())
281 Записывает в bUpdateModelViewTransforms значение false
283 Объявляет — bool bHasAnyCustomAxesH = false;
284 Объявляет — bool bHasAnyCustomAxesV = false;
286 Объявляет — bool bHasAnyDefaultAxesH = false;
287 Объявляет — bool bHasAnyDefaultAxesV = false;
289 Объявляет — TSortedMap<int32, int32> OldHorizontalToNew;
291 Операция — struct FWorkingAxisInfo { FAxisInfo Info; FCurveEditorViewAxisID ID; }
296 Объявляет — TMap<TSharedPtr<FCurveEditorAxis>, FCurveEditorViewAxisID> NewCustomHorizontalAxes;
297 Объявляет — TMap<TSharedPtr<FCurveEditorAxis>, FCurveEditorViewAxisID> NewCustomVerticalAxes;
299 Объявляет — TArray<FWorkingAxisInfo> HorizontalAxisIdMap, VerticalAxisIdMap;
303 Перебор — for (const FAxisInfo& Info : CustomHorizontalAxes)
305   Объявляет — FWorkingAxisInfo WorkingInfo;
306   Записывает в WorkingInfo.Info значение Info
307   Записывает в WorkingInfo.ID значение HorizontalAxisIdMap.Num()
308   Вызывает NewCustomHorizontalAxes.Add(Info.Axis, WorkingInfo.ID)
309   Вызывает HorizontalAxisIdMap.Add(WorkingInfo)
311 Перебор — for (const FAxisInfo& Info : CustomVerticalAxes)
313   Объявляет — FWorkingAxisInfo WorkingInfo;
314   Записывает в WorkingInfo.Info значение Info
315   Записывает в WorkingInfo.ID значение VerticalAxisIdMap.Num()
316   Вызывает NewCustomVerticalAxes.Add(Info.Axis, WorkingInfo.ID)
317   Вызывает VerticalAxisIdMap.Add(WorkingInfo)
322 Перебор — for (TTuple<FCurveModelID, FCurveInfo>& Pair : CurveInfoByID)
324   Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(Pair.Key);
325   Объявляет — FCurveEditorViewAxisID HorizontalAxisID, VerticalAxisID;
327   Если (ensureAlways(CurveModel))
329     Объявляет — TSharedPtr<FCurveEditorAxis> HorizontalAxis = nullptr;
330     Объявляет — TSharedPtr<FCurveEditorAxis> VerticalAxis = nullptr;
332     Вызывает CurveModel->AllocateAxes(CurveEditor.Get(), HorizontalAxis, VerticalAxis)
335     Если (HorizontalAxis)
337       Записывает в HorizontalAxisID значение NewCustomHorizontalAxes.FindRef(HorizontalAxis)
338       Если (!HorizontalAxisID)
340         Записывает в HorizontalAxisID значение HorizontalAxisIdMap.Num()
341         Вызывает HorizontalAxisIdMap.Add(FWorkingAxisInfo{ FAxisInfo{HorizontalAxis}, HorizontalAxisID })
342         Вызывает NewCustomHorizontalAxes.Add(HorizontalAxis, HorizontalAxisID)
345       Обновляет HorizontalAxisIdMap[HorizontalAxisID.Index].Info.UseCount операцией += с 1
346       Записывает в bHasAnyCustomAxesH значение true
348     Иначе
350       Записывает в bHasAnyDefaultAxesH значение true
354     Если (VerticalAxis)
356       Записывает в VerticalAxisID значение NewCustomVerticalAxes.FindRef(VerticalAxis)
357       Если (!VerticalAxisID)
359         Записывает в VerticalAxisID значение VerticalAxisIdMap.Num()
360         Вызывает VerticalAxisIdMap.Add(FWorkingAxisInfo{ FAxisInfo{VerticalAxis}, VerticalAxisID })
361         Вызывает NewCustomVerticalAxes.Add(VerticalAxis, VerticalAxisID)
364       Обновляет VerticalAxisIdMap[VerticalAxisID.Index].Info.UseCount операцией += с 1
365       Записывает в bHasAnyCustomAxesV значение true
367     Иначе
369       Записывает в bHasAnyDefaultAxesV значение true
373   Записывает в Pair.Value.HorizontalAxis значение HorizontalAxisID
374   Записывает в Pair.Value.VerticalAxis значение VerticalAxisID
377 Вызывает CustomHorizontalAxes.SetNum(HorizontalAxisIdMap.Num())
378 Вызывает CustomVerticalAxes.SetNum(VerticalAxisIdMap.Num())
381 Вызывает Algo::SortBy(HorizontalAxisIdMap, [](const FWorkingAxisInfo& In){ return In.Info.UseCount; }, TGreater<>())
382 Вызывает Algo::SortBy(VerticalAxisIdMap, [](const FWorkingAxisInfo& In){ return In.Info.UseCount; }, TGreater<>())
385 Объявляет — TArray<FCurveEditorViewAxisID> ReverseHorizontalLookup, ReverseVerticalLookup;
387 Вызывает ReverseHorizontalLookup.SetNum(HorizontalAxisIdMap.Num())
388 Цикл — for (int32 Index = 0; Index < HorizontalAxisIdMap.Num(); ++Index)
390   Объявляет — FCurveEditorViewAxisID OldId = HorizontalAxisIdMap[Index].ID;
391   Записывает в ReverseHorizontalLookup[OldId.Index] значение Index
392   Записывает в CustomHorizontalAxes[Index] значение HorizontalAxisIdMap[Index].Info
395 Вызывает ReverseVerticalLookup.SetNum(VerticalAxisIdMap.Num())
396 Цикл — for (int32 Index = 0; Index < VerticalAxisIdMap.Num(); ++Index)
398   Объявляет — FCurveEditorViewAxisID OldId = VerticalAxisIdMap[Index].ID;
399   Записывает в ReverseVerticalLookup[OldId.Index] значение Index
400   Записывает в CustomVerticalAxes[Index] значение VerticalAxisIdMap[Index].Info
403 Перебор — for (TTuple<FCurveModelID, FCurveInfo>& Pair : CurveInfoByID)
405   Если (Pair.Value.HorizontalAxis)
407     Записывает в Pair.Value.HorizontalAxis значение ReverseHorizontalLookup[Pair.Value.HorizontalAxis.Index]
409   Если (Pair.Value.VerticalAxis)
411     Записывает в Pair.Value.VerticalAxis значение ReverseVerticalLookup[Pair.Value.VerticalAxis.Index]
416 Записывает в bNeedsDefaultGridLinesH значение bHasAnyDefaultAxesH
417 Записывает в bNeedsDefaultGridLinesV значение bHasAnyDefaultAxesV
```

<a id="sym-1021464"></a>

## SCurveEditorView::UpdateCustomAxes::__anond234cc4b0102

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 381 · function

```
SCurveEditorView::UpdateCustomAxes::__anond234cc4b0102(const FWorkingAxisInfo& In)
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — []
381 Возвращает In.Info.UseCount
```

<a id="sym-1021465"></a>

## SCurveEditorView::UpdateCustomAxes::__anond234cc4b0202

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 382 · function

```
SCurveEditorView::UpdateCustomAxes::__anond234cc4b0202(const FWorkingAxisInfo& In)
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — []
382 Возвращает In.Info.UseCount
```

<a id="sym-1021466"></a>

## SCurveEditorView::InitCurveEditorReference

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 420 · function

```
void SCurveEditorView::InitCurveEditorReference(const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 420–431

```
422 Записывает в WeakCurveEditor значение InCurveEditor
425 Вызывает InCurveEditor->OnCurveColorsChangedDelegate.AddSPLambda(this, [this](TConstArrayView<FCurveModelID> Curves) { // The cache does not save any info about colors so it cannot detect them changing... we'll just set the dirty flag and trigger a refresh. CurveDrawParamsCache->CurveCacheFlags = UE::CurveEditor::FCurveDrawParamsCache::ECurveCacheFlags::UpdateAll; RefreshRetainer(); })
```

<a id="sym-1021467"></a>

## SCurveEditorView::InitCurveEditorReference::__anond234cc4b0302

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 426 · function

```
SCurveEditorView::InitCurveEditorReference::__anond234cc4b0302(TConstArrayView<FCurveModelID> Curves)
```

Лямбда AST · строки 426–430

```
425 Захват лямбды — [this]
428 Записывает в CurveDrawParamsCache->CurveCacheFlags значение UE::CurveEditor::FCurveDrawParamsCache::ECurveCacheFlags::UpdateAll
429 Вызывает RefreshRetainer()
```

<a id="sym-1021468"></a>

## SCurveEditorView::FrameVertical

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 433 · function

```
void SCurveEditorView::FrameVertical(double InOutputMin,double InOutputMax,FCurveEditorViewAxisID AxisID)
```

AST · строки 433–449

```
435 Если (!bFixedOutputBounds && InOutputMin < InOutputMax)
437   Если (AxisID)
439     Объявляет — FAxisInfo& AxisInfo = CustomVerticalAxes[AxisID];
440     Записывает в AxisInfo.Min значение InOutputMin
441     Записывает в AxisInfo.Max значение InOutputMax
443   Иначе
443     Если (TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin())
445       Записывает в OutputMin значение InOutputMin
446       Записывает в OutputMax значение InOutputMax
```

<a id="sym-1021469"></a>

## SCurveEditorView::FrameHorizontal

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 451 · function

```
void SCurveEditorView::FrameHorizontal(double InInputMin,double InInputMax,FCurveEditorViewAxisID AxisID)
```

AST · строки 451–466

```
453 Если (InInputMin < InInputMax)
455   Если (AxisID)
457     Объявляет — FAxisInfo& AxisInfo = CustomHorizontalAxes[AxisID];
458     Записывает в AxisInfo.Min значение InInputMin
459     Записывает в AxisInfo.Max значение InInputMax
461   Иначе
461     Если (TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin())
463       Вызывает CurveEditor->GetBounds().SetInputBounds(InInputMin, InInputMax)
```

<a id="sym-1021470"></a>

## SCurveEditorView::GetCurveEditor

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 468 · function

```
TSharedPtr<FCurveEditor> SCurveEditorView::GetCurveEditor() const
```

AST · строки 468–471

```
470 Возвращает WeakCurveEditor.IsValid() ? WeakCurveEditor.Pin() : nullptr
```

<a id="sym-1021471"></a>

## SCurveEditorView::OnCurveHasChangedExternally

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 473 · function

```
UE::CurveEditor::FOnCurveHasChangedExternally & SCurveEditorView::OnCurveHasChangedExternally()
```

Границы Ctags · строки 473–476

```
475 Возвращает CurveDrawParamsCache->OnCurveHasChangedExternallyDelegate
```

<a id="sym-1021472"></a>

## SCurveEditorView::SetOutputBounds

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 478 · function

```
void SCurveEditorView::SetOutputBounds(double InOutputMin,double InOutputMax,FCurveEditorViewAxisID AxisID)
```

AST · строки 478–509

```
480 Если (!bFixedOutputBounds && InOutputMin < InOutputMax)
482   Если (AxisID)
484     Объявляет — FAxisInfo& AxisInfo = CustomVerticalAxes[AxisID];
485     Записывает в AxisInfo.Min значение InOutputMin
486     Записывает в AxisInfo.Max значение InOutputMax
490   Иначе
490     Если (TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin())
492       Объявляет — double CurrentRange = (OutputMax - OutputMin);
493       Объявляет — double OffsetFactor = (InOutputMin - OutputMin) / CurrentRange;
494       Объявляет — double Scale = (InOutputMax - InOutputMin) / CurrentRange;
496       Записывает в OutputMin значение InOutputMin
497       Записывает в OutputMax значение InOutputMax
500       Перебор — for (FAxisInfo& AxisInfo : CustomVerticalAxes)
502         Объявляет — double AxisRange = (AxisInfo.Max - AxisInfo.Min);
504         Обновляет AxisInfo.Min операцией += с AxisRange * OffsetFactor
505         Записывает в AxisInfo.Max значение AxisInfo.Min + AxisRange * Scale
```

<a id="sym-1021473"></a>

## SCurveEditorView::SetInputBounds

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 511 · function

```
void SCurveEditorView::SetInputBounds(double InInputMin,double InInputMax,FCurveEditorViewAxisID AxisID)
```

AST · строки 511–544

```
513 Если (InInputMin < InInputMax)
515   Если (AxisID)
517     Объявляет — FAxisInfo& AxisInfo = CustomHorizontalAxes[AxisID];
518     Записывает в AxisInfo.Min значение InInputMin
519     Записывает в AxisInfo.Max значение InInputMax
522   Иначе
522     Если (TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin())
524       Объявляет — double CurrentInputMin = 0.0, CurrentInputMax = 1.0;
525       Вызывает CurveEditor->GetBounds().GetInputBounds(CurrentInputMin, CurrentInputMax)
527       Объявляет — double CurrentRange = (CurrentInputMax - CurrentInputMin);
528       Объявляет — double OffsetFactor = (InInputMin - CurrentInputMin) / CurrentRange;
529       Объявляет — double Scale = (InInputMax - InInputMin) / CurrentRange;
532       Вызывает CurveEditor->GetBounds().SetInputBounds(InInputMin, InInputMax)
535       Перебор — for (FAxisInfo& AxisInfo : CustomHorizontalAxes)
537         Объявляет — double AxisRange = (AxisInfo.Max - AxisInfo.Min);
539         Обновляет AxisInfo.Min операцией += с AxisRange * OffsetFactor
540         Записывает в AxisInfo.Max значение AxisInfo.Min + AxisRange * Scale
```

<a id="sym-1021474"></a>

## SCurveEditorView::Zoom

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 546 · function

```
void SCurveEditorView::Zoom(const FVector2D & Amount)
```

AST · строки 546–554

```
548 Объявляет — FCurveEditorScreenSpace ViewSpace = GetViewSpace();
550 Объявляет — const double InputOrigin = (ViewSpace.GetInputMax() - ViewSpace.GetInputMin()) * 0.5;
551 Объявляет — const double OutputOrigin = (ViewSpace.GetOutputMax() - ViewSpace.GetOutputMin()) * 0.5;
553 Вызывает ZoomAround(Amount, InputOrigin, OutputOrigin)
```

<a id="sym-1021475"></a>

## SCurveEditorView::ZoomAround

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 556 · function

```
void SCurveEditorView::ZoomAround(const FVector2D & Amount,double InputOrigin,double OutputOrigin)
```

AST · строки 556–597

```
558 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
559 Вызывает check(CurveEditor.IsValid())
561 Если (Amount.X != 0.f && CurveEditor.IsValid())
563   Объявляет — double InputMin = 0.0, InputMax = 1.0;
564   Вызывает CurveEditor->GetBounds().GetInputBounds(InputMin, InputMax)
566   Объявляет — const double OriginAlpha = (InputOrigin - InputMin) / (InputMax - InputMin);
568   Записывает в InputMin значение InputOrigin - (InputOrigin - InputMin) * Amount.X
569   Записывает в InputMax значение InputOrigin + (InputMax - InputOrigin) * Amount.X
571   Вызывает CurveEditor->GetBounds().SetInputBounds(InputMin, InputMax)
573   Перебор — for (FAxisInfo& AxisInfo : CustomHorizontalAxes)
575     Объявляет — const double AxisInputOrigin = AxisInfo.Min + (AxisInfo.Max - AxisInfo.Min)*OriginAlpha;
577     Записывает в AxisInfo.Min значение AxisInputOrigin - (AxisInputOrigin - AxisInfo.Min) * Amount.Y
578     Записывает в AxisInfo.Max значение AxisInputOrigin + (AxisInfo.Max - AxisInputOrigin) * Amount.Y
582 Если (Amount.Y != 0.f)
584   Объявляет — const double OriginAlpha = (OutputOrigin - OutputMin) / (OutputMax - OutputMin);
586   Записывает в OutputMin значение OutputOrigin - (OutputOrigin - OutputMin) * Amount.Y
587   Записывает в OutputMax значение OutputOrigin + (OutputMax - OutputOrigin) * Amount.Y
589   Перебор — for (FAxisInfo& AxisInfo : CustomVerticalAxes)
591     Объявляет — const double AxisOutputOrigin = AxisInfo.Min + (AxisInfo.Max - AxisInfo.Min)*OriginAlpha;
593     Записывает в AxisInfo.Min значение AxisOutputOrigin - (AxisOutputOrigin - AxisInfo.Min) * Amount.Y
594     Записывает в AxisInfo.Max значение AxisOutputOrigin + (AxisInfo.Max - AxisOutputOrigin) * Amount.Y
```

<a id="sym-1021476"></a>

## SCurveEditorView::GetCurveDrawParams

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 599 · function

```
void SCurveEditorView::GetCurveDrawParams(TArray<FCurveDrawParams> & OutDrawParams)
```

AST с фрагментами · строки 599–634

```
603 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
604 Если (!CurveEditor)
606   Завершает вызов без значения
610 Объявляет — double InputMin = 0, InputMax = 1;
611 Вызывает GetInputBounds(InputMin, InputMax)
614 Вызывает UpdateViewToTransformCurves(InputMin, InputMax)
616 Вызывает OutDrawParams.Reset(CurveInfoByID.Num())
618 Перебор — for (const TTuple<FCurveModelID, FCurveInfo>& Pair : CurveInfoByID)
620   Объявляет — FCurveDrawParams Params(Pair.Key);
622   Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(Pair.Key);
623   Если (!ensureAlways(CurveModel))
625     Переходит к следующей итерации — continue;
628   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GetCurveDrawParam(CurveEditor, Pair.Key, CurveModel, Params);
630   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutDrawParams.Add(MoveTemp(Params));
```

<a id="sym-1021477"></a>

## SCurveEditorView::GetCurveDrawParam

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 636 · function

```
void SCurveEditorView::GetCurveDrawParam(TSharedPtr<FCurveEditor> & CurveEditor,const FCurveModelID & ModelID,FCurveModel * CurveModel,FCurveDrawParams & Params) const
```

AST · строки 636–781

```
640 Объявляет — FCurveEditorScreenSpace CurveSpace = GetCurveSpace(ModelID);
642 Объявляет — const double InputMin = CurveSpace.GetInputMin();
643 Объявляет — const double InputMax = CurveSpace.GetInputMax();
645 Объявляет — const double DisplayRatio = (CurveSpace.PixelsPerOutput() / CurveSpace.PixelsPerInput());
647 Объявляет — const FKeyHandleSet* SelectedKeys = CurveEditor->GetSelection().GetAll().Find(ModelID);
650 Записывает в Params.Color значение CurveModel->GetColor()
651 Записывает в Params.Thickness значение CurveModel->GetThickness()
652 Записывает в Params.DashLengthPx значение CurveModel->GetDashLength()
653 Записывает в Params.bKeyDrawEnabled значение CurveModel->IsKeyDrawEnabled()
658 Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::ArriveTangent, FKeyHandle::Invalid(), Params.ArriveTangentDrawInfo)
659 Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::LeaveTangent, FKeyHandle::Invalid(), Params.LeaveTangentDrawInfo)
662 Объявляет — TArray<TTuple<double, double>> InterpolatingPoints;
664 Вызывает CurveModel->DrawCurve(*CurveEditor, CurveSpace, InterpolatingPoints)
665 Вызывает Params.InterpolatingPoints.Reset(InterpolatingPoints.Num())
668 Объявляет — double InputOffset = CurveModel->GetInputDisplayOffset();
671 Перебор — for (TTuple<double, double> Point : InterpolatingPoints)
673   Вызывает Params.InterpolatingPoints.Add( FVector2D( CurveSpace.SecondsToScreen(Point.Get<0>() + InputOffset), CurveSpace.ValueToScreen(Point.Get<1>()) ) )
681 Объявляет — TArray<FKeyHandle> VisibleKeys;
682 Вызывает CurveModel->GetKeys(InputMin, InputMax, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), VisibleKeys)
685 Вызывает Params.Points.Reset(VisibleKeys.Num())
687 Если (VisibleKeys.Num())
689   Объявляет — ECurveEditorTangentVisibility TangentVisibility = CurveEditor->GetSettings()->GetTangentVisibility();
691   Объявляет — TArray<FKeyPosition> AllKeyPositions;
692   Объявляет — TArray<FKeyAttributes> AllKeyAttributes;
694   Вызывает AllKeyPositions.SetNum(VisibleKeys.Num())
695   Вызывает AllKeyAttributes.SetNum(VisibleKeys.Num())
697   Вызывает CurveModel->GetKeyPositions(VisibleKeys, AllKeyPositions)
698   Вызывает CurveModel->GetKeyAttributes(VisibleKeys, AllKeyAttributes)
699   Цикл — for (int32 Index = 0; Index < VisibleKeys.Num(); ++Index)
701     Объявляет — const FKeyHandle KeyHandle = VisibleKeys[Index];
702     Объявляет — const FKeyPosition& KeyPosition = AllKeyPositions[Index];
703     Объявляет — const FKeyAttributes& Attributes = AllKeyAttributes[Index];
705     Объявляет — bool bShowTangents = TangentVisibility == ECurveEditorTangentVisibility::AllTangents || (TangentVisibility == ECurveEditorTangentVisibility::SelectedKeys && SelectedKeys && (SelectedKeys->Contains(VisibleKeys[Index], ECurvePointType::Any)));
709     Объявляет — double TimeScreenPos = CurveSpace.SecondsToScreen(KeyPosition.InputValue + InputOffset);
710     Объявляет — double ValueScreenPos = CurveSpace.ValueToScreen(KeyPosition.OutputValue);
713     Объявляет — FCurvePointInfo Key(KeyHandle);
714     Записывает в Key.ScreenPosition значение FVector2D(TimeScreenPos, ValueScreenPos)
715     Записывает в Key.LayerBias значение 2
718     Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::Key, KeyHandle, /*Out*/ Key.DrawInfo)
719     Вызывает Params.Points.Add(Key)
721     Если (bShowTangents && Attributes.HasArriveTangent())
723       Объявляет — float ArriveTangent = Attributes.GetArriveTangent();
725       Объявляет — FCurvePointInfo ArriveTangentPoint(KeyHandle);
726       Записывает в ArriveTangentPoint.Type значение ECurvePointType::ArriveTangent
729       Если (Attributes.HasTangentWeightMode() && Attributes.HasArriveTangentWeight() && (Attributes.GetTangentWeightMode() == RCTWM_WeightedBoth || Attributes.GetTangentWeightMode() == RCTWM_WeightedArrive))
732         Объявляет — FVector2D TangentOffset = CurveEditor::ComputeScreenSpaceTangentOffset(CurveSpace, ArriveTangent, -Attributes.GetArriveTangentWeight());
733         Записывает в ArriveTangentPoint.ScreenPosition значение Key.ScreenPosition + TangentOffset
735       Иначе
737         Объявляет — float PixelLength = 60.0f;
738         Записывает в ArriveTangentPoint.ScreenPosition значение Key.ScreenPosition + CurveEditor::GetVectorFromSlopeAndLength(ArriveTangent * -DisplayRatio, -PixelLength)
740       Записывает в ArriveTangentPoint.LineDelta значение Key.ScreenPosition - ArriveTangentPoint.ScreenPosition
741       Записывает в ArriveTangentPoint.LayerBias значение 1
744       Объявляет — FKeyDrawInfo TangentDrawInfo;
745       Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::ArriveTangent, KeyHandle, /*Out*/ ArriveTangentPoint.DrawInfo)
747       Вызывает Params.Points.Add(ArriveTangentPoint)
750     Если (bShowTangents && Attributes.HasLeaveTangent())
752       Объявляет — float LeaveTangent = Attributes.GetLeaveTangent();
754       Объявляет — FCurvePointInfo LeaveTangentPoint(KeyHandle);
755       Записывает в LeaveTangentPoint.Type значение ECurvePointType::LeaveTangent
757       Если (Attributes.HasTangentWeightMode() && Attributes.HasLeaveTangentWeight() && (Attributes.GetTangentWeightMode() == RCTWM_WeightedBoth || Attributes.GetTangentWeightMode() == RCTWM_WeightedLeave))
760         Объявляет — FVector2D TangentOffset = CurveEditor::ComputeScreenSpaceTangentOffset(CurveSpace, LeaveTangent, Attributes.GetLeaveTangentWeight());
762         Записывает в LeaveTangentPoint.ScreenPosition значение Key.ScreenPosition + TangentOffset
764       Иначе
766         Объявляет — float PixelLength = 60.0f;
767         Записывает в LeaveTangentPoint.ScreenPosition значение Key.ScreenPosition + CurveEditor::GetVectorFromSlopeAndLength(LeaveTangent * -DisplayRatio, PixelLength)
770       Записывает в LeaveTangentPoint.LineDelta значение Key.ScreenPosition - LeaveTangentPoint.ScreenPosition
771       Записывает в LeaveTangentPoint.LayerBias значение 1
774       Объявляет — FKeyDrawInfo TangentDrawInfo;
775       Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::LeaveTangent, KeyHandle, /*Out*/ LeaveTangentPoint.DrawInfo)
777       Вызывает Params.Points.Add(LeaveTangentPoint)
```

<a id="sym-1021478"></a>

## SCurveEditorView::RefreshRetainer

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 783 · function

```
void SCurveEditorView::RefreshRetainer()
```

AST · строки 783–789

```
785 Если (RetainerWidget)
787   Вызывает RetainerWidget->RequestRender()
```

<a id="sym-1021479"></a>

## SCurveEditorView::CheckCacheAndInvalidateIfNeeded

Source/Editor/CurveEditor/Private/SCurveEditorView.cpp, строка 791 · function

```
void SCurveEditorView::CheckCacheAndInvalidateIfNeeded()
```

AST с фрагментами · строки 791–824

```
793 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
794 Если (CurveEditor.IsValid() == false)
796   Завершает вызов без значения
799 Объявляет — const bool bUseCurveCache = GCurveEditorUseCurveCache > 0;
800 Если (bUseCurveCache)
802   Объявляет — TArray<FCurveModelID> ModelIDs;
803   Вызывает CurveInfoByID.GetKeys(ModelIDs)
805   Вызывает CurveDrawParamsCache->Invalidate(SharedThis(this), ModelIDs)
807 Иначе
811   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CachedValues.CachedOutputMin = OutputMin;
813   Записывает в CachedValues.CachedOutputMax значение OutputMax
814   Вызывает GetInputBounds(CachedValues.CachedInputMin, CachedValues.CachedInputMax)
815   Записывает в CachedValues.CachedGeometrySize значение GetCachedGeometry().GetLocalSize()
817   Вызывает CurveDrawParamsCache->CachedDrawParams.Reset()
819   Вызывает GetCurveDrawParams(CurveDrawParamsCache->CachedDrawParams)
820   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS RefreshRetainer();
```

<a id="sym-1021480"></a>

## SCurveEditorViewContainer::Construct

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 56 · function

```
void SCurveEditorViewContainer::Construct(const FArguments & InArgs,TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 56–67

```
58 Вызывает SetCanTick(true)
59 Записывает в CurveEditor значение InCurveEditor
61 Записывает в TimeSliderController значение InArgs._ExternalTimeSliderController
62 Записывает в MinimumPanelHeight значение InArgs._MinimumPanelHeight
64 Вызывает CurveEditor->OnActiveToolChangedDelegate.AddSP(this, &SCurveEditorViewContainer::OnCurveEditorToolChanged)
66 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
```

<a id="sym-1021481"></a>

## SCurveEditorViewContainer::ComputeVolatility

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 69 · function

```
bool SCurveEditorViewContainer::ComputeVolatility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–72

```
71 Возвращает true
```

<a id="sym-1021482"></a>

## SCurveEditorViewContainer::ComputeDesiredSize

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 74 · function

```
FVector2D SCurveEditorViewContainer::ComputeDesiredSize(float) const
```

AST · строки 74–113

```
76 Объявляет — FVector2D MyDesiredSize(0,0);
78 Объявляет — int32 NumStretchPanels = 0;
79 Цикл — for (int32 Index = 0; Index < Children.Num(); ++Index)
81   Объявляет — const SBoxPanel::FSlot& Child = Children[Index];
82   Если (Child.GetWidget()->GetVisibility() != EVisibility::Collapsed)
84     Объявляет — const FVector2D& ChildDesiredSize = Child.GetWidget()->GetDesiredSize();
86     Объявляет — FMargin SlotPadding = Child.GetPadding();
87     Обновляет MyDesiredSize.Y операцией += с SlotPadding.GetTotalSpaceAlong<Orient_Vertical>()
91     Записывает в MyDesiredSize.X значение FMath::Max(MyDesiredSize.X, ChildDesiredSize.X + SlotPadding.GetTotalSpaceAlong<Orient_Horizontal>())
93     Если (Child.GetSizeRule() == FSizeParam::SizeRule_Stretch)
95       Операция — ++NumStretchPanels
97     Иначе
99       Обновляет MyDesiredSize.Y операцией += с ChildDesiredSize.Y
104 Объявляет — const float PanelHeight = CurveEditor->GetPanel()->GetScrollPanelGeometry().GetLocalSize().Y - 1.f;
106 Если (NumStretchPanels > 0)
108   Обновляет MyDesiredSize.Y операцией += с FMath::Max(MinimumPanelHeight, (PanelHeight - MyDesiredSize.Y) / NumStretchPanels) * NumStretchPanels
111 Записывает в MyDesiredSize.Y значение FMath::Max(MyDesiredSize.Y, PanelHeight)
112 Возвращает MyDesiredSize
```

<a id="sym-1021483"></a>

## SCurveEditorViewContainer::Tick

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 115 · function

```
void SCurveEditorViewContainer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 115–132

```
117 Вызывает ExpandInputBounds(AllottedGeometry.GetLocalSize().X)
120 Перебор — for (TSharedPtr<SCurveEditorView>& View : Views)
122   Если (View)
124     Вызывает View->CheckCacheAndInvalidateIfNeeded()
128 Если (CurveEditor->GetCurrentTool())
130   Вызывает CurveEditor->GetCurrentTool()->Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1021484"></a>

## SCurveEditorViewContainer::OnPaint

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 134 · function

```
int32 SCurveEditorViewContainer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 134–170

```
136 Объявляет — const ESlateDrawEffect DrawEffects = ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
138 Объявляет — static const FName BackgroundBrushName("Brushes.Panel");
139 Объявляет — const FSlateBrush* Background = FAppStyle::GetBrush(BackgroundBrushName);
140 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), Background, DrawEffects, Background->GetTint(InWidgetStyle))
142 Вызывает SVerticalBox::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
144 Если (CurveEditor->GetCurrentTool())
146   Вызывает CurveEditor->GetCurrentTool()->OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId + CurveViewConstants::ELayerOffset::Tools, InWidgetStyle, bParentEnabled)
149 Если (DragOperation.IsSet() && DragOperation->IsDragging())
152   Вызывает DragOperation->DragImpl->Paint(AllottedGeometry, OutDrawElements, LayerId + CurveViewConstants::ELayerOffset::DragOperations)
155 Если (TimeSliderController)
157   Объявляет — FPaintViewAreaArgs PaintArgs;
158   Записывает в PaintArgs.bDisplayTickLines значение false
159   Записывает в PaintArgs.bDisplayScrubPosition значение true
160   Записывает в PaintArgs.bDisplayMarkedFrames значение false
161   Записывает в PaintArgs.PlaybackRangeArgs значение FPaintPlaybackRangeArgs( FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_L"), FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_R"), 6.f)
166   Вызывает TimeSliderController->OnPaintViewArea(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId + CurveViewConstants::ELayerOffset::GridOverlays, bParentEnabled, PaintArgs)
169 Возвращает LayerId + CurveViewConstants::ELayerOffset::Last
```

<a id="sym-1021485"></a>

## SCurveEditorViewContainer::IsScrubTimeKeyEvent

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 172 · function

```
bool SCurveEditorViewContainer::IsScrubTimeKeyEvent(const FKeyEvent & InKeyEvent)
```

AST · строки 172–191

```
174 Объявляет — const FCurveEditorCommands& Commands = FCurveEditorCommands::Get();
176 Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
178   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
179   Объявляет — const FInputChord& Chord = *Commands.ScrubTime->GetActiveChord(ChordIndex);
180   Объявляет — const bool bIsMovingTimeSlider = Chord.IsValidChord() && InKeyEvent.GetKey() == Chord.Key && (Chord.NeedsAlt() ? InKeyEvent.IsAltDown() : !InKeyEvent.IsAltDown()) && (Chord.NeedsShift() ? InKeyEvent.IsShiftDown() : !InKeyEvent.IsShiftDown()) && (Chord.NeedsControl() ? InKeyEvent.IsControlDown() : !InKeyEvent.IsControlDown());
185   Если (bIsMovingTimeSlider)
187     Возвращает true
190 Возвращает false
```

<a id="sym-1021486"></a>

## SCurveEditorViewContainer::BroadcastOnCurveHasChangedExternally

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 193 · function

```
void SCurveEditorViewContainer::BroadcastOnCurveHasChangedExternally(const FCurveModelID & InCurveModelId) const
```

Передаёт управление OnCurveHasChangedExternallyDelegate.Broadcast с аргументами InCurveModelId. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает OnCurveHasChangedExternallyDelegate.Broadcast(InCurveModelId)
```

<a id="sym-1021487"></a>

## SCurveEditorViewContainer::OnKeyDown

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 198 · function

```
FReply SCurveEditorViewContainer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 198–224

```
200 Объявляет — FReply ToolReply = FReply::Unhandled();
201 Если (CurveEditor->GetCurrentTool())
203   Записывает в ToolReply значение CurveEditor->GetCurrentTool()->OnKeyDown(AsShared(), MyGeometry, InKeyEvent)
206 Если (!ToolReply.IsEventHandled() && InKeyEvent.GetKey() == EKeys::Escape && DragOperation.IsSet())
209   Вызывает DragOperation->Cancel()
210   Вызывает DragOperation.Reset()
211   Возвращает FReply::Handled()
214 Если (!ToolReply.IsEventHandled() && IsScrubTimeKeyEvent(InKeyEvent))
217   Вызывает UE::CurveEditor::InputState::SetKeyPressed(InKeyEvent.GetKey(), true)
218   Вызывает UE::CurveEditor::InputState::SetScrubTimeKeyPressed(InKeyEvent.GetKey(), true)
219   Записывает в bIsScrubbingTime значение true
220   Возвращает FReply::Handled()
223 Возвращает ToolReply
```

<a id="sym-1021488"></a>

## SCurveEditorViewContainer::OnKeyUp

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 226 · function

```
FReply SCurveEditorViewContainer::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 226–249

```
228 Объявляет — FReply ToolReply = FReply::Unhandled();
229 Если (CurveEditor->GetCurrentTool())
231   Записывает в ToolReply значение CurveEditor->GetCurrentTool()->OnKeyUp(AsShared(), MyGeometry, InKeyEvent)
234 Если (!ToolReply.IsEventHandled() && IsScrubTimeKeyEvent(InKeyEvent) && bIsScrubbingTime )
237   Вызывает UE::CurveEditor::InputState::SetKeyPressed(InKeyEvent.GetKey(), false)
238   Вызывает UE::CurveEditor::InputState::SetScrubTimeKeyPressed(InKeyEvent.GetKey(), false)
239   Записывает в bIsScrubbingTime значение false
240   Если (DragOperation.IsSet())
242     Вызывает DragOperation->Cancel()
243     Вызывает DragOperation.Reset()
244     Возвращает FReply::Handled()
248 Возвращает ToolReply
```

<a id="sym-1021489"></a>

## SCurveEditorViewContainer::OnPreviewMouseButtonDown

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 251 · function

```
FReply SCurveEditorViewContainer::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 251–268

```
253 Записывает в bCaughtMouseDown значение true
255 Записывает в bIsScrubbingTime значение UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FCurveEditorCommands::Get().ScrubTime)
257 Если (bIsScrubbingTime && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
259   Возвращает OnMouseButtonDown(MyGeometry, MouseEvent)
262 Если (CurveEditor->GetCurrentTool())
264   Возвращает CurveEditor->GetCurrentTool()->OnMouseButtonDown(AsShared(), MyGeometry, MouseEvent)
267 Возвращает FReply::Unhandled()
```

<a id="sym-1021490"></a>

## SCurveEditorViewContainer::OnMouseButtonDown

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 270 · function

```
FReply SCurveEditorViewContainer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 270–315

```
272 Записывает в bIsScrubbingTime значение UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FCurveEditorCommands::Get().ScrubTime)
274 Объявляет — FVector2D MousePixel = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
277 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
279   Если (bIsScrubbingTime)
281     Вызывает UE::CurveEditor::InputState::SetCommandPressed(FCurveEditorCommands::Get().ScrubTime, MouseEvent.GetModifierKeys(), true)
283     Записывает в DragOperation значение FCurveEditorDelayedDrag(MousePixel, MouseEvent.GetEffectingButton())
284     Записывает в DragOperation->DragImpl значение MakeUnique<FCurveEditorDragOperation_ScrubTime>(CurveEditor.Get())
286   Иначе
288     Записывает в DragOperation значение FCurveEditorDelayedDrag(MousePixel, MouseEvent.GetEffectingButton())
289     Записывает в DragOperation->DragImpl значение MakeUnique<FCurveEditorDragOperation_Marquee>(CurveEditor.Get())
291   Объявляет — const FVector2D InitialPosition = DragOperation->GetInitialPosition();
292   Вызывает DragOperation->DragImpl->MouseButtonDown(InitialPosition, MyGeometry, MouseEvent)
293   Возвращает FReply::Handled()
296 Иначе
296   Если (MouseEvent.IsAltDown() && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
298     Записывает в DragOperation значение FCurveEditorDelayedDrag(MousePixel, MouseEvent.GetEffectingButton())
299     Записывает в DragOperation->DragImpl значение MakeUnique<FCurveEditorDragOperation_Zoom>(CurveEditor.Get(), nullptr)
300     Объявляет — const FVector2D InitialPosition = DragOperation->GetInitialPosition();
301     Вызывает DragOperation->DragImpl->MouseButtonDown(InitialPosition, MyGeometry, MouseEvent)
302     Возвращает FReply::Handled()
305   Иначе
305     Если (CurveEditor->GetSettings()->AllowMousePan(MouseEvent))
307       Записывает в DragOperation значение FCurveEditorDelayedDrag(MousePixel, MouseEvent.GetEffectingButton())
308       Записывает в DragOperation->DragImpl значение MakeUnique<FCurveEditorDragOperation_PanInput>(CurveEditor.Get())
309       Объявляет — const FVector2D InitialPosition = DragOperation->GetInitialPosition();
310       Вызывает DragOperation->DragImpl->MouseButtonDown(InitialPosition, MyGeometry, MouseEvent)
311       Возвращает FReply::Handled()
314 Возвращает FReply::Unhandled()
```

<a id="sym-1021491"></a>

## SCurveEditorViewContainer::OnMouseButtonDoubleClick

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 317 · function

```
FReply SCurveEditorViewContainer::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 317–325

```
319 Если (CurveEditor->GetCurrentTool())
321   Возвращает CurveEditor->GetCurrentTool()->OnMouseButtonDoubleClick(AsShared(), InMyGeometry, InMouseEvent)
324 Возвращает FReply::Unhandled()
```

<a id="sym-1021492"></a>

## SCurveEditorViewContainer::OnMouseMove

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 327 · function

```
FReply SCurveEditorViewContainer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 327–355

```
329 Объявляет — FVector2D MousePixel = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
330 Объявляет — FReply ToolReply = FReply::Unhandled();
331 Записывает в bHadMouseMovesThisTick значение true
333 Если (CurveEditor->GetCurrentTool())
335   Записывает в ToolReply значение CurveEditor->GetCurrentTool()->OnMouseMove(AsShared(), MyGeometry, MouseEvent)
338 Если (!ToolReply.IsEventHandled() && DragOperation.IsSet())
340   Объявляет — FVector2D InitialPosition = DragOperation->GetInitialPosition();
342   Если (!DragOperation->IsDragging() && DragOperation->AttemptDragStart(MouseEvent))
344     Вызывает DragOperation->DragImpl->BeginDrag(InitialPosition, MousePixel, MouseEvent)
345     Возвращает FReply::Handled().CaptureMouse(AsShared())
347   Иначе
347     Если (DragOperation->IsDragging())
349       Вызывает DragOperation->DragImpl->Drag(InitialPosition, MousePixel, MouseEvent)
350       Возвращает FReply::Handled()
354 Возвращает ToolReply
```

<a id="sym-1021493"></a>

## SCurveEditorViewContainer::OnFinishedPointerInput

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 357 · function

```
void SCurveEditorViewContainer::OnFinishedPointerInput()
```

AST · строки 357–375

```
359 Если (!bHadMouseMovesThisTick)
361   Завершает вызов без значения
365 Если (CurveEditor->GetCurrentTool())
367   Вызывает CurveEditor->GetCurrentTool()->OnFinishedPointerInput()
369 Если (DragOperation && DragOperation->IsDragging())
371   Вызывает DragOperation->DragImpl->FinishedPointerInput()
374 Записывает в bHadMouseMovesThisTick значение false
```

<a id="sym-1021494"></a>

## SCurveEditorViewContainer::OnMouseButtonUp

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 377 · function

```
FReply SCurveEditorViewContainer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 377–414

```
379 Объявляет — FVector2D MousePosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
381 Объявляет — FReply Reply = FReply::Unhandled();
382 Если (DragOperation.IsSet())
384   Вызывает DragOperation->DragImpl->MouseButtonUp(MyGeometry, MouseEvent)
386 Если (!Reply.IsEventHandled() && bIsScrubbingTime && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
388   Записывает в Reply значение FReply::Handled()
390 Если (DragOperation.IsSet() && DragOperation->IsDragging())
392   Объявляет — FVector2D InitialPosition = DragOperation->GetInitialPosition();
393   Вызывает DragOperation->DragImpl->EndDrag(InitialPosition, MousePosition, MouseEvent)
394   Записывает в Reply значение FReply::Handled()
396 Иначе
396   Если (CurveEditor->GetCurrentTool())
398     Записывает в Reply значение CurveEditor->GetCurrentTool()->OnMouseButtonUp(AsShared(), MyGeometry, MouseEvent)
401 Если (!Reply.IsEventHandled() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bCaughtMouseDown)
403   Если (!MouseEvent.IsShiftDown() && !MouseEvent.IsAltDown() && !MouseEvent.IsControlDown())
405     Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(CurveEditor, LOCTEXT("ClearSelection", "Clear selection"));
406     Вызывает CurveEditor->GetSelection().Clear()
407     Записывает в Reply значение FReply::Handled()
411 Записывает в bCaughtMouseDown значение false
412 Вызывает DragOperation.Reset()
413 Возвращает Reply.ReleaseMouseCapture()
```

<a id="sym-1021495"></a>

## SCurveEditorViewContainer::OnMouseWheel

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 416 · function

```
FReply SCurveEditorViewContainer::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 416–427

```
418 Если (TimeSliderController)
420   Объявляет — const FReply Reply = TimeSliderController->OnTimeSliderMouseWheel(*this, MyGeometry, MouseEvent);
421   Если (Reply.IsEventHandled())
423     Возвращает Reply
426 Возвращает FReply::Unhandled()
```

<a id="sym-1021496"></a>

## SCurveEditorViewContainer::OnMouseCaptureLost

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 429 · function

```
void SCurveEditorViewContainer::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 429–451

```
431 Ветка препроцессора — #if WITH_EDITOR
432   Если (!DragOperation.IsSet())
434     Завершает вызов без значения
439   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([WeakThis = StaticCastWeakPtr<SCurveEditorViewContainer>(AsWeak())]() { if (TSharedPtr<SCurveEditorViewContainer> This = WeakThis.Pin()) { if (!This->HasMouseCapture() && This->DragOperation.IsSet()) { This->DragOperation->Cancel(); This->DragOperation.Reset(); } } })
```

<a id="sym-1021497"></a>

## SCurveEditorViewContainer::OnMouseCaptureLost::__anon0c87edce0102

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 440 · function

```
SCurveEditorViewContainer::OnMouseCaptureLost::__anon0c87edce0102()
```

Лямбда AST · строки 440–449

```
439 Захват лямбды — [WeakThis = StaticCastWeakPtr<SCurveEditorViewContainer>(AsWeak())]
441 Если (TSharedPtr<SCurveEditorViewContainer> This = WeakThis.Pin())
443   Если (!This->HasMouseCapture() && This->DragOperation.IsSet())
445     Вызывает This->DragOperation->Cancel()
446     Вызывает This->DragOperation.Reset()
```

<a id="sym-1021498"></a>

## SCurveEditorViewContainer::OnCursorQuery

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 452 · function

```
FCursorReply SCurveEditorViewContainer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 452–468

```
454 Объявляет — const bool bIsScrubCommand = UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FCurveEditorCommands::Get().ScrubTime);
455 Если (bIsScrubCommand)
457   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
462 Если (DragOperation.IsSet() && DragOperation->IsDragging())
464   Возвращает FCursorReply::Cursor(EMouseCursor::Crosshairs)
467 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1021499"></a>

## SCurveEditorViewContainer::OnFocusLost

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 471 · function

```
void SCurveEditorViewContainer::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 471–487

```
473 Записывает в bIsScrubbingTime значение false
475 Если (DragOperation.IsSet())
477   Вызывает DragOperation->Cancel()
478   Вызывает DragOperation.Reset()
481 Если (CurveEditor->GetCurrentTool())
483   Вызывает CurveEditor->GetCurrentTool()->OnFocusLost(InFocusEvent)
486 Вызывает SVerticalBox::OnFocusLost(InFocusEvent)
```

<a id="sym-1021500"></a>

## SCurveEditorViewContainer::OnCurveEditorToolChanged

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 489 · function

```
void SCurveEditorViewContainer::OnCurveEditorToolChanged(FCurveEditorToolID InToolId)
```

AST · строки 489–500

```
494 Если (DragOperation.IsSet())
497   Вызывает DragOperation->Cancel()
498   Вызывает DragOperation.Reset()
```

<a id="sym-1021501"></a>

## SCurveEditorViewContainer::ExpandInputBounds

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 502 · function

```
void SCurveEditorViewContainer::ExpandInputBounds(float NewWidth)
```

AST · строки 502–517

```
504 Объявляет — const float OldWidth = GetCachedGeometry().GetLocalSize().X;
505 Если (NewWidth != OldWidth && OldWidth > 0)
508   Объявляет — double InputMin = 0.0, InputMax = 1.0;
509   Вызывает CurveEditor->GetBounds().GetInputBounds(InputMin, InputMax)
512   Объявляет — const double PixelToInputRatio = (InputMax - InputMin) / OldWidth;
513   Обновляет InputMax операцией += с PixelToInputRatio * (NewWidth - OldWidth)
515   Вызывает CurveEditor->GetBounds().SetInputBounds(InputMin, InputMax)
```

<a id="sym-1021502"></a>

## SCurveEditorViewContainer::GetSlotPadding

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 519 · function

```
FMargin SCurveEditorViewContainer::GetSlotPadding(int32 SlotIndex) const
```

AST · строки 519–525

```
521 Объявляет — const bool bIsFirstView = SlotIndex == 0;
522 Объявляет — const bool bIsLastView = SlotIndex == Views.Num()-1;
524 Возвращает FMargin(0.f, bIsFirstView ? 0.f : 5.f, 0.f, bIsLastView ? 0.f : 5.f)
```

<a id="sym-1021503"></a>

## SCurveEditorViewContainer::AddView

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 527 · function

```
void SCurveEditorViewContainer::AddView(TSharedRef<SCurveEditorView> ViewToAdd)
```

AST · строки 527–559

```
529 Объявляет — const int32 InsertIndex = Views.Num();
530 Записывает в ViewToAdd->RelativeOrder значение Views.Num()
532 Вызывает Views.Add(ViewToAdd)
533 Объявляет — SVerticalBox::FSlot* SlotPointer = nullptr;
534 Операция — AddSlot() .Expose(SlotPointer) [ SAssignNew(RetainerWidget, SRetainerWidget) .RenderOnPhase(false) .RenderOnInvalidation(false) .bWarnOnInvalidSize(false) [ SNew(SBox) .Padding(MakeAttributeSP(this, &SCurveEditorViewContainer::GetSlotPadding, InsertIndex)) .Clipping(EWidgetClipping::ClipToBounds) [ ViewToAdd ] ] ]
551 Если (ViewToAdd->ShouldAutoSize())
553   Вызывает SlotPointer->SetAutoHeight()
556 Вызывает ViewToAdd->SetRetainerWidget(RetainerWidget)
558 Вызывает ViewToAdd->OnCurveHasChangedExternally().AddRaw(this, &SCurveEditorViewContainer::BroadcastOnCurveHasChangedExternally)
```

<a id="sym-1021504"></a>

## SCurveEditorViewContainer::Clear

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.cpp, строка 561 · function

```
void SCurveEditorViewContainer::Clear()
```

AST · строки 561–570

```
563 Перебор — for (const TSharedPtr<SCurveEditorView>& View : Views)
565   Вызывает View->OnCurveHasChangedExternally().RemoveAll(this)
568 Вызывает Views.Reset()
569 Вызывает ClearChildren()
```

<a id="sym-1021505"></a>

## SCurveEditorViewContainer::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 40 · function

```
SCurveEditorViewContainer::SLATE_BEGIN_ARGS(SCurveEditorViewContainer)
```

AST · строки 40–42

```
41 Инициализирует — : _MinimumPanelHeight(300.0f)
42 Пустое тело функции.
```

<a id="sym-1021506"></a>

## SCurveEditorViewContainer::SLATE_ARGUMENT

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 45 · prototype

```
SCurveEditorViewContainer::SLATE_ARGUMENT(TSharedPtr<ITimeSliderController>,ExternalTimeSliderController)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Optional Time Slider Controller which allows us to synchronize with an externally controlled Time Slider
```

<a id="sym-1021507"></a>

## SCurveEditorViewContainer::GetViews

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 56 · function

```
TArrayView<const TSharedPtr<SCurveEditorView>> SCurveEditorViewContainer::GetViews() const
```

AST · строки 56–56

```
56 Возвращает Views
```

<a id="sym-1021508"></a>

## SCurveEditorViewContainer::AddView

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 58 · prototype

```
UE_API void SCurveEditorViewContainer::AddView(TSharedRef<SCurveEditorView> ViewToAdd)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021503)

<a id="sym-1021509"></a>

## SCurveEditorViewContainer::Clear

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 60 · prototype

```
UE_API void SCurveEditorViewContainer::Clear()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021504)

<a id="sym-1021510"></a>

## SCurveEditorViewContainer::OnCurveHasChangedExternally

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 63 · function

```
UE::CurveEditor::FOnCurveHasChangedExternally & SCurveEditorViewContainer::OnCurveHasChangedExternally()
```

Границы Ctags · строки 63–63

```
63 Возвращает OnCurveHasChangedExternallyDelegate
```

<a id="sym-1021511"></a>

## SCurveEditorViewContainer::OnPaint

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 68 · prototype

```
UE_API int32 SCurveEditorViewContainer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021484)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1021512"></a>

## SCurveEditorViewContainer::Tick

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 69 · prototype

```
UE_API void SCurveEditorViewContainer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021483)

<a id="sym-1021513"></a>

## SCurveEditorViewContainer::ComputeDesiredSize

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 70 · prototype

```
UE_API FVector2D SCurveEditorViewContainer::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021482)

<a id="sym-1021514"></a>

## SCurveEditorViewContainer::ComputeVolatility

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 71 · prototype

```
UE_API bool SCurveEditorViewContainer::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021481)

<a id="sym-1021515"></a>

## SCurveEditorViewContainer::OnPreviewMouseButtonDown

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 75 · prototype

```
UE_API FReply SCurveEditorViewContainer::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021489)

Комментарий исходника

```
~ Mouse interaction
```

<a id="sym-1021516"></a>

## SCurveEditorViewContainer::OnMouseButtonDown

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 76 · prototype

```
UE_API FReply SCurveEditorViewContainer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021490)

<a id="sym-1021517"></a>

## SCurveEditorViewContainer::OnMouseButtonUp

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 77 · prototype

```
UE_API FReply SCurveEditorViewContainer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021494)

<a id="sym-1021518"></a>

## SCurveEditorViewContainer::OnMouseMove

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 78 · prototype

```
UE_API FReply SCurveEditorViewContainer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021492)

<a id="sym-1021519"></a>

## SCurveEditorViewContainer::OnMouseWheel

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 79 · prototype

```
UE_API FReply SCurveEditorViewContainer::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021495)

<a id="sym-1021520"></a>

## SCurveEditorViewContainer::OnFinishedPointerInput

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 80 · prototype

```
UE_API void SCurveEditorViewContainer::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021493)

<a id="sym-1021521"></a>

## SCurveEditorViewContainer::OnMouseButtonDoubleClick

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 81 · prototype

```
UE_API FReply SCurveEditorViewContainer::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021491)

<a id="sym-1021522"></a>

## SCurveEditorViewContainer::OnFocusLost

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 82 · prototype

```
UE_API void SCurveEditorViewContainer::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021499)

<a id="sym-1021523"></a>

## SCurveEditorViewContainer::OnCursorQuery

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 83 · prototype

```
UE_API FCursorReply SCurveEditorViewContainer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021498)

<a id="sym-1021524"></a>

## SCurveEditorViewContainer::OnMouseCaptureLost

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 84 · prototype

```
UE_API void SCurveEditorViewContainer::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021496)

<a id="sym-1021525"></a>

## SCurveEditorViewContainer::SupportsKeyboardFocus

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 86 · function

```
bool SCurveEditorViewContainer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1021526"></a>

## SCurveEditorViewContainer::OnKeyDown

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 87 · prototype

```
UE_API FReply SCurveEditorViewContainer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021487)

<a id="sym-1021527"></a>

## SCurveEditorViewContainer::OnKeyUp

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 88 · prototype

```
UE_API FReply SCurveEditorViewContainer::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021488)

<a id="sym-1021528"></a>

## SCurveEditorViewContainer::GetSlotPadding

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 92 · prototype

```
UE_API FMargin SCurveEditorViewContainer::GetSlotPadding(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021502)

<a id="sym-1021529"></a>

## SCurveEditorViewContainer::OnCurveEditorToolChanged

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 94 · prototype

```
UE_API void SCurveEditorViewContainer::OnCurveEditorToolChanged(FCurveEditorToolID InToolId)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021500)

<a id="sym-1021530"></a>

## SCurveEditorViewContainer::ExpandInputBounds

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 96 · prototype

```
UE_API void SCurveEditorViewContainer::ExpandInputBounds(float NewWidth)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021501)

<a id="sym-1021531"></a>

## SCurveEditorViewContainer::IsScrubTimeKeyEvent

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 98 · prototype

```
UE_API bool SCurveEditorViewContainer::IsScrubTimeKeyEvent(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021485)

<a id="sym-1021532"></a>

## SCurveEditorViewContainer::BroadcastOnCurveHasChangedExternally

Source/Editor/CurveEditor/Private/SCurveEditorViewContainer.h, строка 100 · prototype

```
void SCurveEditorViewContainer::BroadcastOnCurveHasChangedExternally(const FCurveModelID & InCurveModelId) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021486)

<a id="sym-1021533"></a>

## SCurveKeyDetailPanel::Construct

Source/Editor/CurveEditor/Private/SCurveKeyDetailPanel.cpp, строка 30 · function

```
void SCurveKeyDetailPanel::Construct(const FArguments & InArgs,TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 30–42

```
33 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
34 Объявляет — FPropertyRowGeneratorArgs Args;
35 Записывает в Args.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
38 Записывает в PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(Args)
39 Вызывает PropertyRowGenerator->OnRowsRefreshed().AddSP(this, &SCurveKeyDetailPanel::PropertyRowsRefreshed)
41 Вызывает PropertyRowsRefreshed()
```

<a id="sym-1021534"></a>

## STempConstrainedBox::SLATE_BEGIN_ARGS

Source/Editor/CurveEditor/Private/SCurveKeyDetailPanel.cpp, строка 48 · function

```
STempConstrainedBox::SLATE_BEGIN_ARGS(STempConstrainedBox)
```

AST · строки 48–51

```
49 Инициализирует — : _MinWidth(125.f) , _MaxWidth(125.f)
51 Пустое тело функции.
```

<a id="sym-1021535"></a>

## STempConstrainedBox::SLATE_DEFAULT_SLOT

Source/Editor/CurveEditor/Private/SCurveKeyDetailPanel.cpp, строка 52 · function

```
STempConstrainedBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 52–66

```
59 Записывает в MinWidth значение InArgs._MinWidth
60 Записывает в MaxWidth значение InArgs._MaxWidth
62 Операция — ChildSlot [ SNew(SEditableTextBox) ]
```

<a id="sym-1021536"></a>

## STempConstrainedBox::ComputeDesiredSize

Source/Editor/CurveEditor/Private/SCurveKeyDetailPanel.cpp, строка 68 · function

```
FVector2D STempConstrainedBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 68–89

```
70 Объявляет — const float MinWidthVal = MinWidth.Get().Get(0.0f);
71 Объявляет — const float MaxWidthVal = MaxWidth.Get().Get(0.0f);
73 Если (MinWidthVal == 0.0f && MaxWidthVal == 0.0f)
75   Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier)
77 Иначе
79   Объявляет — FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
81   Объявляет — float XVal = FMath::Max(MinWidthVal, ChildSize.X);
82   Если (MaxWidthVal >= MinWidthVal)
84     Записывает в XVal значение FMath::Min(MaxWidthVal, XVal)
87   Возвращает FVector2D(XVal, ChildSize.Y)
```

<a id="sym-1021537"></a>

## SCurveKeyDetailPanel::PropertyRowsRefreshed

Source/Editor/CurveEditor/Private/SCurveKeyDetailPanel.cpp, строка 97 · function

```
void SCurveKeyDetailPanel::PropertyRowsRefreshed()
```

AST · строки 97–177

```
99 Объявляет — TSharedPtr<SWidget> TimeWidget = nullptr;
100 Объявляет — TSharedPtr<SWidget> ValueWidget = nullptr;
102 Перебор — for (TSharedRef<IDetailTreeNode> RootNode : PropertyRowGenerator->GetRootTreeNodes())
104   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
105   Вызывает RootNode->GetChildren(Children)
107   Перебор — for (TSharedRef<IDetailTreeNode> Child : Children)
109     Объявляет — TArray<TSharedRef<IDetailTreeNode>> SubChildren;
110     Вызывает Child->GetChildren(SubChildren)
112     Если (!TimeWidget.IsValid() && Child->GetNodeName() == TEXT("Time"))
114       Объявляет — FNodeWidgets NodeWidgets = Child->CreateNodeWidgets();
115       Записывает в TimeWidget значение NodeWidgets.ValueWidget
117     Иначе
117       Если (!ValueWidget.IsValid() && Child->GetNodeName() == TEXT("Value"))
119         Объявляет — FNodeWidgets NodeWidgets = Child->CreateNodeWidgets();
120         Записывает в ValueWidget значение NodeWidgets.ValueWidget
127 Если (!TimeWidget || !ValueWidget)
129   Записывает в TimeWidget значение nullptr
130   Записывает в ValueWidget значение nullptr
132   Перебор — for (TSharedRef<IDetailTreeNode> RootNode : PropertyRowGenerator->GetRootTreeNodes())
134     Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
135     Вызывает RootNode->GetChildren(Children)
137     Перебор — for (TSharedRef<IDetailTreeNode> Child : Children)
139       Если (!TimeWidget.IsValid())
141         Объявляет — FNodeWidgets NodeWidgets = Child->CreateNodeWidgets();
142         Записывает в TimeWidget значение NodeWidgets.ValueWidget
144       Иначе
144         Если (!ValueWidget.IsValid())
146           Объявляет — FNodeWidgets NodeWidgets = Child->CreateNodeWidgets();
147           Записывает в ValueWidget значение NodeWidgets.ValueWidget
153 Если (!TimeWidget)
155   Если (!TempTimeWidget.IsValid())
157     Записывает в TempTimeWidget значение SNew(STempConstrainedBox)
160   Записывает в TimeWidget значение TempTimeWidget
163 Если (!ValueWidget)
165   Если (!TempValueWidget.IsValid())
167     Записывает в TempValueWidget значение SNew(STempConstrainedBox)
170   Записывает в ValueWidget значение TempValueWidget
173 Если (TimeWidget && ValueWidget)
175   Вызывает ConstructChildLayout(TimeWidget, ValueWidget)
```

<a id="sym-1021538"></a>

## SCurveKeyDetailPanel::ConstructChildLayout

Source/Editor/CurveEditor/Private/SCurveKeyDetailPanel.cpp, строка 179 · function

```
void SCurveKeyDetailPanel::ConstructChildLayout(TSharedPtr<SWidget> TimeWidget,TSharedPtr<SWidget> ValueWidget)
```

AST · строки 179–213

```
181 Вызывает check(TimeWidget && ValueWidget)
182 Вызывает TimeWidget->SetToolTipText(LOCTEXT("TimeEditBoxTooltip", "The time of the selected key(s)"))
183 Вызывает ValueWidget->SetToolTipText(LOCTEXT("ValueEditBoxTooltip", "The value of the selected key(s)"))
185 Операция — ChildSlot [ SNew(SBox) .VAlign(VAlign_Fill) .MaxDesiredWidth(FAppStyle::Get().GetFloat("CurveEditor.KeyDetailWidth")) [ SNew(SHorizontalBox) // "Time" Edit box + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(4.f, 0.f, 0.f, 0.f) .FillWidth(0.5f) [ TimeWidget.ToSharedRef() ] // "Value" Edit box + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(4.f, 0.f, 0.f, 0.f) .FillWidth(0.5f) [ ValueWidget.ToSharedRef() ] ] ]
```

<a id="sym-1021539"></a>

## SCurveViewerPanel::Construct

Source/Editor/CurveEditor/Private/SCurveViewerPanel.cpp, строка 36 · function

```
void SCurveViewerPanel::Construct(const FArguments & InArgs,TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 36–51

```
38 Вызывает InitCurveEditorReference(InCurveEditor)
39 Записывает в CurveThickness значение InArgs._CurveThickness
41 Вызывает InCurveEditor->SetView(SharedThis(this))
43 Вызывает CurveDrawParamsCache->Invalidate(SharedThis(this))
45 Перебор — for (const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : InCurveEditor->GetCurves())
47   Вызывает CurveInfoByID.Add(CurvePair.Key)
50 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
```

<a id="sym-1021540"></a>

## SCurveViewerPanel::Tick

Source/Editor/CurveEditor/Private/SCurveViewerPanel.cpp, строка 53 · function

```
void SCurveViewerPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление CheckCacheAndInvalidateIfNeeded без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает CheckCacheAndInvalidateIfNeeded()
```

<a id="sym-1021541"></a>

## SCurveViewerPanel::OnPaint

Source/Editor/CurveEditor/Private/SCurveViewerPanel.cpp, строка 58 · function

```
int32 SCurveViewerPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 58–65

```
60 Объявляет — const ESlateDrawEffect DrawEffects = ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
62 Вызывает DrawCurves(AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, DrawEffects)
64 Возвращает LayerId + CurveViewConstants::ELayerOffset::Last
```

<a id="sym-1021542"></a>

## SCurveViewerPanel::DrawCurves

Source/Editor/CurveEditor/Private/SCurveViewerPanel.cpp, строка 67 · function

```
void SCurveViewerPanel::DrawCurves(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,ESlateDrawEffect DrawEffects) const
```

AST · строки 67–135

```
69 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
71 Объявляет — float DashOffset = static_cast<float>(GetViewSpace().PixelsPerInput() * GetViewSpace().GetInputMin());
73 Перебор — for (const FCurveDrawParams& Params : CurveDrawParamsCache->GetCurveDrawParams())
75   Если (Params.DashLengthPx > 0.f)
77     Объявляет — TArray<FVector2f> NewVector;
78     Вызывает NewVector.Reserve(Params.InterpolatingPoints.Num())
79     Перебор — for (const FVector2d& Vect : Params.InterpolatingPoints)
81       Вызывает NewVector.Add(UE::Slate::CastToVector2f(Vect))
84     Вызывает FSlateDrawElement::MakeDashedLines( OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::Curves, PaintGeometry, MoveTemp(NewVector), DrawEffects, Params.Color, CurveThickness.Get(), Params.DashLengthPx, DashOffset )
96   Иначе
98     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::Curves, PaintGeometry, Params.InterpolatingPoints, DrawEffects, Params.Color, CurveViewerConstants::bAntiAliasCurves, CurveThickness.Get() )
110   Если (Params.bKeyDrawEnabled)
112     Цикл — for (int32 PointIndex = 0; PointIndex < Params.Points.Num(); PointIndex++)
114       Объявляет — const FCurvePointInfo& Point = Params.Points[PointIndex];
115       Объявляет — const FKeyDrawInfo& PointDrawInfo = Params.GetKeyDrawInfo(Point.Type, PointIndex);
117       Объявляет — const int32 KeyLayerId = BaseLayerId + Point.LayerBias + CurveViewConstants::ELayerOffset::Keys;
118       Объявляет — FLinearColor PointTint = PointDrawInfo.Tint.IsSet() ? PointDrawInfo.Tint.GetValue() : Params.Color;
121       Объявляет — FLinearColor HSV = PointTint.LinearRGBToHSV();
122       Записывает в HSV.G значение FMath::Clamp(HSV.G * 1.1f, 0.f, 255.f)
123       Записывает в HSV.B значение FMath::Clamp(HSV.B * 2.f, 0.f, 255.f)
124       Записывает в PointTint значение HSV.HSVToLinearRGB()
126       Объявляет — FPaintGeometry PointGeometry = AllottedGeometry.ToPaintGeometry( PointDrawInfo.ScreenSize, FSlateLayoutTransform(Point.ScreenPosition - (PointDrawInfo.ScreenSize * 0.5f)) );
131       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, KeyLayerId, PointGeometry, PointDrawInfo.Brush, DrawEffects, PointTint )
```

<a id="sym-1021543"></a>

## UE::CurveEditor::FScopedSelectionChangeEventSuppression::FScopedSelectionChangeEventSuppression

Source/Editor/CurveEditor/Private/Selection/ScopedSelectionChangeEventSuppression.cpp, строка 10 · function

```
UE::CurveEditor::FScopedSelectionChangeEventSuppression::FScopedSelectionChangeEventSuppression(const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 10–14

```
11 Инициализирует — : WeakCurveEditor(InCurveEditor)
13 Вызывает KeySelection::FIncrementOnSelectionChangedSuppressionCount(InCurveEditor->Selection)
```

<a id="sym-1021544"></a>

## UE::CurveEditor::FScopedSelectionChangeEventSuppression::~FScopedSelectionChangeEventSuppression

Source/Editor/CurveEditor/Private/Selection/ScopedSelectionChangeEventSuppression.cpp, строка 16 · function

```
UE::CurveEditor::FScopedSelectionChangeEventSuppression::~FScopedSelectionChangeEventSuppression()
```

AST · строки 16–22

```
18 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin())
20   Вызывает KeySelection::FDecrementOnSelectionChangedSuppressionCount(CurveEditorPin->Selection)
```

<a id="sym-1021545"></a>

## UE::CurveEditor::FSelectionCleanser::FSelectionCleanser

Source/Editor/CurveEditor/Private/Selection/SelectionCleanser.cpp, строка 13 · function

```
UE::CurveEditor::FSelectionCleanser::FSelectionCleanser(const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 13–25

```
14 Инициализирует — : WeakCurveEditor(InCurveEditor)
16 Если (FTransactionManager* TransactionManager = InCurveEditor->GetTransactionManager(); ensure(TransactionManager))
18   Вызывает TransactionManager->OnCurvesChanged().AddRaw(this, &FSelectionCleanser::OnCurvesChanged)
21 Если (GEditor)
23   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1021546"></a>

## UE::CurveEditor::FSelectionCleanser::~FSelectionCleanser

Source/Editor/CurveEditor/Private/Selection/SelectionCleanser.cpp, строка 27 · function

```
UE::CurveEditor::FSelectionCleanser::~FSelectionCleanser()
```

AST · строки 27–44

```
29 Если (GEditor)
31   Вызывает GEditor->UnregisterForUndo(this)
34 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
35 Если (!CurveEditorPin)
37   Завершает вызов без значения
40 Если (FTransactionManager* TransactionManager = CurveEditorPin->GetTransactionManager())
42   Вызывает TransactionManager->OnCurvesChanged().RemoveAll(this)
```

<a id="sym-1021547"></a>

## UE::CurveEditor::FSelectionCleanser::PostUndo

Source/Editor/CurveEditor/Private/Selection/SelectionCleanser.cpp, строка 46 · function

```
void UE::CurveEditor::FSelectionCleanser::PostUndo(bool bSuccess)
```

AST · строки 46–59

```
48 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin())
56   Объявляет — const bool bHadStaleKeys = CleanseSelection(CurveEditorPin.ToSharedRef(), CurveEditorPin->Selection) == ECleanseResult::HadStaleKeys;
57   Вызывает UE_CLOGF(bHadStaleKeys, LogCurveEditor, Warning, "Curve Editor had stale keys after undo & redo. Investigate.")
```

<a id="sym-1021548"></a>

## UE::CurveEditor::FSelectionCleanser::OnCurvesChanged

Source/Editor/CurveEditor/Private/Selection/SelectionCleanser.cpp, строка 61 · function

```
void UE::CurveEditor::FSelectionCleanser::OnCurvesChanged(const FGenericCurveChangeData & InChange) const
```

AST · строки 61–74

```
63 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
64 Если (!CurveEditorPin || !InChange.RemoveKeysData.HasChanges())
66   Завершает вызов без значения
69 Объявляет — const FScopedSelectionChange SelectionChange(CurveEditorPin);
70 Перебор — for (const TPair<FCurveModelID, FCurveKeyData>& Pair : InChange.RemoveKeysData.SavedCurveState)
72   Вызывает CleanseSelection(CurveEditorPin.ToSharedRef(), CurveEditorPin->Selection, MakeConstArrayView({ Pair.Key }))
```

<a id="sym-1021549"></a>

## UE::CurveEditor::FSelectionCleanser::FSelectionCleanser

Source/Editor/CurveEditor/Private/Selection/SelectionCleanser.h, строка 30 · prototype

```
UE::CurveEditor::FSelectionCleanser::FSelectionCleanser(const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021545)

<a id="sym-1021550"></a>

## UE::CurveEditor::FSelectionCleanser::~FSelectionCleanser

Source/Editor/CurveEditor/Private/Selection/SelectionCleanser.h, строка 31 · prototype

```
UE::CurveEditor::FSelectionCleanser::~FSelectionCleanser()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021546)

<a id="sym-1021551"></a>

## UE::CurveEditor::FSelectionCleanser::PostUndo

Source/Editor/CurveEditor/Private/Selection/SelectionCleanser.h, строка 34 · prototype

```
void UE::CurveEditor::FSelectionCleanser::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021547)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1021552"></a>

## UE::CurveEditor::FSelectionCleanser::PostRedo

Source/Editor/CurveEditor/Private/Selection/SelectionCleanser.h, строка 35 · function

```
void UE::CurveEditor::FSelectionCleanser::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает PostUndo(bSuccess)
```

<a id="sym-1021553"></a>

## UE::CurveEditor::FSelectionCleanser::OnCurvesChanged

Source/Editor/CurveEditor/Private/Selection/SelectionCleanser.h, строка 44 · prototype

```
void UE::CurveEditor::FSelectionCleanser::OnCurvesChanged(const FGenericCurveChangeData & InChange) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021548)

Комментарий исходника

```
Invoked when a (transactional) change happens to curves.
```

<a id="sym-1021554"></a>

## UE::CurveEditor::SelectionUtilsPrivate::CleanseSingle

Source/Editor/CurveEditor/Private/Selection/SelectionUtils.cpp, строка 15 · function

```
bool UE::CurveEditor::SelectionUtilsPrivate::CleanseSingle(const TSharedRef<FCurveEditor> & InCurveEditor,FCurveEditorSelection & InSelection,const FCurveModelID & InModelId,const FKeyHandleSet & InSet)
```

AST · строки 15–48

```
20 Вызывает SCOPED_CURVE_EDITOR_TRACE(CleanseSingle)
22 Объявляет — FCurveModel* CurveModel = InCurveEditor->FindCurve(InModelId);
25 Если (!CurveModel)
27   Вызывает InSelection.Remove(InModelId)
28   Возвращает true
31 Объявляет — const TArray<FKeyHandle> KeyHandles = CurveModel->GetAllKeys();
34 Объявляет — const TConstArrayView<FKeyHandle> SelectedHandles = InSet.AsArray();
35 Объявляет — const TArray<FKeyHandle> NonMutableArray(SelectedHandles.GetData(), SelectedHandles.Num());
37 Объявляет — bool bContainedStaleKeys = false;
38 Перебор — for (const FKeyHandle& Handle : NonMutableArray)
41   Если (!KeyHandles.Contains(Handle))
43     Вызывает InSelection.Remove(InModelId, ECurvePointType::Key, Handle)
44     Записывает в bContainedStaleKeys значение true
47 Возвращает bContainedStaleKeys
```

<a id="sym-1021555"></a>

## UE::CurveEditor::CleanseSelection

Source/Editor/CurveEditor/Private/Selection/SelectionUtils.cpp, строка 51 · function

```
ECleanseResult UE::CurveEditor::CleanseSelection(const TSharedRef<FCurveEditor> & InCurveEditor,FCurveEditorSelection & InSelection)
```

AST · строки 51–67

```
55 Вызывает SCOPED_CURVE_EDITOR_TRACE(CleanseSelection)
57 Объявляет — const FScopedSelectionChangeEventSuppression SuppressSelectionEvents(InCurveEditor);
59 Объявляет — bool bHadStaleCurvesOrKeys = false;
60 Объявляет — TMap<FCurveModelID, FKeyHandleSet> SelectionSet = InSelection.GetAll();
61 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Set : SelectionSet)
63   Обновляет bHadStaleCurvesOrKeys операцией |= с SelectionUtilsPrivate::CleanseSingle(InCurveEditor, InSelection, Set.Key, Set.Value)
66 Возвращает bHadStaleCurvesOrKeys ? ECleanseResult::HadStaleKeys : ECleanseResult::NoStaleKeys
```

<a id="sym-1021556"></a>

## UE::CurveEditor::CleanseSelection

Source/Editor/CurveEditor/Private/Selection/SelectionUtils.cpp, строка 69 · function

```
ECleanseResult UE::CurveEditor::CleanseSelection(const TSharedRef<FCurveEditor> & InCurveEditor,FCurveEditorSelection & InSelection,TConstArrayView<FCurveModelID> InOnlyTheseCurves)
```

AST · строки 69–87

```
73 Вызывает SCOPED_CURVE_EDITOR_TRACE(CleanseSelection)
75 Объявляет — const FScopedSelectionChangeEventSuppression SuppressSelectionEvents(InCurveEditor);
77 Объявляет — bool bHadStaleCurvesOrKeys = false;
78 Перебор — for (const FCurveModelID& CurveId : InOnlyTheseCurves)
80   Если (const FKeyHandleSet* Set = InSelection.FindForCurve(CurveId))
82     Обновляет bHadStaleCurvesOrKeys операцией |= с SelectionUtilsPrivate::CleanseSingle(InCurveEditor, InSelection, CurveId, *Set)
86 Возвращает bHadStaleCurvesOrKeys ? ECleanseResult::HadStaleKeys : ECleanseResult::NoStaleKeys
```

<a id="sym-1021557"></a>

## UE::CurveEditor::ResolveSelectedOrRelativeKeys

Source/Editor/CurveEditor/Private/Selection/SelectionUtils.cpp, строка 89 · function

```
TMap<FCurveModelID,FKeyHandleSet> UE::CurveEditor::ResolveSelectedOrRelativeKeys(const FCurveEditor & InCurveEditor)
```

AST · строки 89–142

```
91 Объявляет — TMap<FCurveModelID, FKeyHandleSet> CurvesToKeys = InCurveEditor.GetSelection().GetAll();
92 Если (!CurvesToKeys.IsEmpty())
94   Возвращает CurvesToKeys
97 Объявляет — const TSharedPtr<ITimeSliderController> TimeSliderController = InCurveEditor.GetTimeSliderController();
98 Если (!TimeSliderController.IsValid())
100   Возвращает CurvesToKeys
103 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
104 Объявляет — const double CurrentTime = TickResolution.AsSeconds(TimeSliderController->GetScrubPosition());
106 Перебор — for (const FCurveModelID CurveID : InCurveEditor.GetEditedCurves())
108   Объявляет — const FCurveModel* const Curve = InCurveEditor.FindCurve(CurveID);
109   Если (!Curve)
111     Переходит к следующей итерации — continue;
114   Объявляет — const TArray<FKeyHandle> AllKeyHandles = Curve->GetAllKeys();
115   Если (AllKeyHandles.IsEmpty())
117     Переходит к следующей итерации — continue;
120   Объявляет — TArray<FKeyPosition> KeyPositions;
121   Вызывает KeyPositions.SetNum(AllKeyHandles.Num())
122   Вызывает Curve->GetKeyPositions(AllKeyHandles, KeyPositions)
124   Объявляет — TArray<FKeyHandle> RelativeKeyHandles;
126   Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyPositions.Num(); ++KeyIndex)
128     Если (KeyPositions[KeyIndex].InputValue > CurrentTime)
130       Вызывает RelativeKeyHandles.Add(AllKeyHandles[KeyIndex])
134   Если (!RelativeKeyHandles.IsEmpty())
136     Объявляет — FKeyHandleSet& KeyHandleSet = CurvesToKeys.Add(CurveID);
137     Вызывает KeyHandleSet.Replace(RelativeKeyHandles, ECurvePointType::Key)
141 Возвращает CurvesToKeys
```

<a id="sym-1021558"></a>

## UE::CurveEditor::CleanseSelection

Source/Editor/CurveEditor/Private/Selection/SelectionUtils.h, строка 19 · prototype

```
ECleanseResult UE::CurveEditor::CleanseSelection(const TSharedRef<FCurveEditor> & InCurveEditor,FCurveEditorSelection & InSelection)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021555)

Комментарий исходника

```
Removes all curve models and keys from InSelection that do not exist in InCurveEditor.
```

<a id="sym-1021559"></a>

## UE::CurveEditor::CleanseSelection

Source/Editor/CurveEditor/Private/Selection/SelectionUtils.h, строка 22 · prototype

```
ECleanseResult UE::CurveEditor::CleanseSelection(const TSharedRef<FCurveEditor> & InCurveEditor,FCurveEditorSelection & InSelection,TConstArrayView<FCurveModelID> InOnlyTheseCurves)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021556)

Комментарий исходника

```
Overload that will only remove 1. those FKeyHandles belonging to curves in InOnlyTheseCurves, 2. the curves in InOnlyTheseCurves.
```

<a id="sym-1021560"></a>

## UE::CurveEditor::ResolveSelectedOrRelativeKeys

Source/Editor/CurveEditor/Private/Selection/SelectionUtils.h, строка 27 · prototype

```
TMap<FCurveModelID,FKeyHandleSet> UE::CurveEditor::ResolveSelectedOrRelativeKeys(const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021557)

Комментарий исходника

```
Returns the explicit key selection, or keys after the current scrub time if nothing is selected.
```

<a id="sym-1021561"></a>

## FCurveEditorTreeItem::GetOrCreateCurves

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 17 · function

```
TArrayView<const FCurveModelID> FCurveEditorTreeItem::GetOrCreateCurves(FCurveEditor * CurveEditor)
```

AST · строки 17–46

```
19 Если (Curves.Num() == 0)
21   Объявляет — TSharedPtr<ICurveEditorTreeItem> ItemPtr = GetItem();
22   Если (ItemPtr.IsValid())
24     Объявляет — TArray<TUniquePtr<FCurveModel>> NewCurveModels;
25     Вызывает ItemPtr->CreateCurveModels(NewCurveModels)
27     Перебор — for (TUniquePtr<FCurveModel>& NewCurve : NewCurveModels)
29       Объявляет — FCurveModelID NewModelID = CurveEditor->AddCurveForTreeItem(MoveTemp(NewCurve), ThisID);
30       Вызывает Curves.Add(NewModelID)
34 Иначе
36   Перебор — for (const FCurveModelID& ID : Curves)
38     Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(ID);
39     Если (CurveModel)
41       Вызывает CurveEditor->BroadcastCurveChanged(CurveModel)
45 Возвращает Curves
```

<a id="sym-1021562"></a>

## FCurveEditorTreeItem::DestroyCurves

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 48 · function

```
void FCurveEditorTreeItem::DestroyCurves(FCurveEditor * CurveEditor)
```

AST · строки 48–56

```
50 Перебор — for (FCurveModelID CurveID : Curves)
53   Вызывает CurveEditor->RemoveCurve(CurveID)
55 Вызывает Curves.Empty()
```

<a id="sym-1021563"></a>

## FCurveEditorTreeItem::DestroyUnpinnedCurves

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 58 · function

```
void FCurveEditorTreeItem::DestroyUnpinnedCurves(FCurveEditor * CurveEditor)
```

AST · строки 58–69

```
60 Цикл — for (int32 Index = Curves.Num()-1; Index >= 0; --Index)
63   Если (!CurveEditor->IsCurvePinned(Curves[Index]))
65     Вызывает CurveEditor->RemoveCurve(Curves[Index])
66     Вызывает Curves.RemoveAtSwap(Index, EAllowShrinking::No)
```

<a id="sym-1021564"></a>

## FCurveEditorTreeDelegate::Broadcast

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 71 · function

```
void FCurveEditorTreeDelegate::Broadcast()
```

AST · строки 71–78

```
73 Если (ensureAlwaysMsgf(!bBroadcasting, TEXT("Attempting to broadcast changes while already broadcasting changes. This may be an infinite loop and is not allowed. Do not attempt to mutate the tree in response to it being mutated")))
75   Объявляет — TGuardValue<bool> ScopeGuard(bBroadcasting, true);
76   Вызывает FSimpleMulticastDelegate::Broadcast()
```

<a id="sym-1021565"></a>

## FScopedCurveEditorTreeEventGuard::FScopedCurveEditorTreeEventGuard

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 80 · function

```
FScopedCurveEditorTreeEventGuard::FScopedCurveEditorTreeEventGuard(FCurveEditorTree * InTree)
```

AST · строки 80–87

```
81 Инициализирует — : Tree(InTree)
83 Записывает в CachedItemSerialNumber значение Tree->Events.OnItemsChanged.SerialNumber
84 Записывает в CachedSelectionSerialNumber значение Tree->Events.OnSelectionChanged.SerialNumber
85 Записывает в CachedFiltersSerialNumber значение Tree->Events.OnFiltersChanged.SerialNumber
86 Обновляет Tree->Events.UpdateGuardCounter операцией += с 1
```

<a id="sym-1021566"></a>

## FScopedCurveEditorTreeEventGuard::FScopedCurveEditorTreeEventGuard

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 89 · function

```
FScopedCurveEditorTreeEventGuard::FScopedCurveEditorTreeEventGuard(FScopedCurveEditorTreeEventGuard && RHS)
```

AST · строки 89–93

```
90 Инициализирует — : Tree(RHS.Tree)
92 Обновляет Tree->Events.UpdateGuardCounter операцией += с 1
```

<a id="sym-1021567"></a>

## FScopedCurveEditorTreeEventGuard::operator =

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 95 · function

```
FScopedCurveEditorTreeEventGuard & FScopedCurveEditorTreeEventGuard::operator =(FScopedCurveEditorTreeEventGuard && RHS)
```

Границы Ctags · строки 95–103

```
97 Если (&RHS != this)
99   Записывает в Tree значение RHS.Tree
100   Обновляет Tree->Events.UpdateGuardCounter операцией += с 1
102 Возвращает *this
```

<a id="sym-1021568"></a>

## FScopedCurveEditorTreeEventGuard::~FScopedCurveEditorTreeEventGuard

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 105 · function

```
FScopedCurveEditorTreeEventGuard::~FScopedCurveEditorTreeEventGuard()
```

AST · строки 105–134

```
109 Объявляет — const bool bRequiresFilter = (Tree->Events.OnItemsChanged.SerialNumber != CachedItemSerialNumber) || (Tree->Events.OnFiltersChanged.SerialNumber != CachedFiltersSerialNumber);
110 Если (bRequiresFilter && Tree->Events.UpdateGuardCounter == 1)
112   Вызывает Tree->RunFilters()
115 Если (--Tree->Events.UpdateGuardCounter == 0)
117   Если (Tree->Events.OnItemsChanged.SerialNumber != CachedItemSerialNumber)
119     Вызывает Tree->SortTreeItems()
120     Вызывает Tree->Compact()
121     Вызывает Tree->Events.OnItemsChanged.Broadcast()
124   Если (Tree->Events.OnSelectionChanged.SerialNumber != CachedSelectionSerialNumber)
126     Вызывает Tree->Events.OnSelectionChanged.Broadcast()
129   Если (Tree->Events.OnFiltersChanged.SerialNumber != CachedFiltersSerialNumber)
131     Вызывает Tree->Events.OnFiltersChanged.Broadcast()
```

<a id="sym-1021569"></a>

## FCurveEditorTree::FCurveEditorTree

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 136 · function

```
FCurveEditorTree::FCurveEditorTree()
```

AST · строки 136–140

```
138 Записывает в NextTreeItemID.Value значение 1
139 Записывает в bIsDoingDirectSelection значение false
```

<a id="sym-1021570"></a>

## FCurveEditorTree::GetItem

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 142 · function

```
FCurveEditorTreeItem & FCurveEditorTree::GetItem(FCurveEditorTreeItemID ItemID)
```

Возвращает результат Items.FindChecked с аргументами ItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142–145

```
144 Возвращает Items.FindChecked(ItemID)
```

<a id="sym-1021571"></a>

## FCurveEditorTree::GetItem

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 147 · function

```
const FCurveEditorTreeItem & FCurveEditorTree::GetItem(FCurveEditorTreeItemID ItemID) const
```

Возвращает результат Items.FindChecked с аргументами ItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 147–150

```
149 Возвращает Items.FindChecked(ItemID)
```

<a id="sym-1021572"></a>

## FCurveEditorTree::FindItem

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 152 · function

```
FCurveEditorTreeItem * FCurveEditorTree::FindItem(FCurveEditorTreeItemID ItemID)
```

Возвращает результат Items.Find с аргументами ItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает Items.Find(ItemID)
```

<a id="sym-1021573"></a>

## FCurveEditorTree::FindItem

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 157 · function

```
const FCurveEditorTreeItem * FCurveEditorTree::FindItem(FCurveEditorTreeItemID ItemID) const
```

Возвращает результат Items.Find с аргументами ItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает Items.Find(ItemID)
```

<a id="sym-1021574"></a>

## FCurveEditorTree::GetRootItems

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 162 · function

```
const TArray<FCurveEditorTreeItemID> & FCurveEditorTree::GetRootItems() const
```

Границы Ctags · строки 162–165

```
164 Возвращает RootItems.ChildIDs
```

<a id="sym-1021575"></a>

## FCurveEditorTree::GetAllItems

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 167 · function

```
const TMap<FCurveEditorTreeItemID,FCurveEditorTreeItem> & FCurveEditorTree::GetAllItems() const
```

Границы Ctags · строки 167–170

```
169 Возвращает Items
```

<a id="sym-1021576"></a>

## FCurveEditorTree::AddItem

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 172 · function

```
FCurveEditorTreeItem * FCurveEditorTree::AddItem(FCurveEditorTreeItemID ParentID)
```

AST · строки 172–194

```
174 Объявляет — const FCurveEditorTreeItemID NewItemID = NextTreeItemID;
176 Объявляет — const FScopedCurveEditorTreeEventGuard EventGuard(this);
178 Объявляет — FCurveEditorTreeItem& NewItem = Items.Add(NewItemID);
179 Записывает в NewItem.ThisID значение NewItemID
180 Записывает в NewItem.ParentID значение ParentID
182 Объявляет — FSortedCurveEditorTreeItems& ParentContainer = ParentID.IsValid() ? Items.FindChecked(ParentID).Children : RootItems;
183 Вызывает ParentContainer.ChildIDs.Add(NewItemID)
184 Записывает в ParentContainer.bRequiresSort значение true
186 Операция — ++NextTreeItemID.Value
187 Операция — ++Events.OnItemsChanged.SerialNumber
191 Объявляет — FCurveEditorTreeItem* Result = Items.Find(NewItemID);
192 Вызывает ensure(Result)
193 Возвращает Result
```

<a id="sym-1021577"></a>

## FCurveEditorTree::RemoveItem

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 196 · function

```
void FCurveEditorTree::RemoveItem(FCurveEditorTreeItemID ItemID,FCurveEditor * CurveEditor)
```

AST · строки 196–225

```
198 Объявляет — FScopedCurveEditorTreeEventGuard EventGuard(this);
200 Объявляет — FCurveEditorTreeItem* Item = Items.Find(ItemID);
201 Если (!Item)
203   Завершает вызов без значения
207 Объявляет — FSortedCurveEditorTreeItems& ParentContainer = Item->ParentID.IsValid() ? Items.FindChecked(Item->ParentID).Children : RootItems;
208 Вызывает ParentContainer.ChildIDs.Remove(ItemID)
210 Вызывает Item->DestroyCurves(CurveEditor)
213 Вызывает RemoveChildrenRecursive(MoveTemp(Item->Children.ChildIDs), CurveEditor)
217 Если (Items.Remove(ItemID) != 0)
219   Операция — ++Events.OnItemsChanged.SerialNumber
221 Если (Selection.Remove(ItemID) != 0)
223   Операция — ++Events.OnSelectionChanged.SerialNumber
```

<a id="sym-1021578"></a>

## FCurveEditorTree::RemoveChildrenRecursive

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 227 · function

```
void FCurveEditorTree::RemoveChildrenRecursive(TArray<FCurveEditorTreeItemID> && LocalChildren,FCurveEditor * CurveEditor)
```

AST · строки 227–248

```
229 Перебор — for (FCurveEditorTreeItemID ChildID : LocalChildren)
231   Если (FCurveEditorTreeItem* ChildItem = Items.Find(ChildID))
234     Вызывает ChildItem->DestroyCurves(CurveEditor)
236     Вызывает RemoveChildrenRecursive(MoveTemp(ChildItem->Children.ChildIDs), CurveEditor)
238     Если (Items.Remove(ChildID) != 0)
240       Операция — ++Events.OnItemsChanged.SerialNumber
242     Если (Selection.Remove(ChildID) != 0)
244       Операция — ++Events.OnSelectionChanged.SerialNumber
```

<a id="sym-1021579"></a>

## FCurveEditorTree::Compact

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 250 · function

```
void FCurveEditorTree::Compact()
```

AST · строки 250–254

```
252 Вызывает Items.Compact()
253 Вызывает ChildItemIDs.Compact()
```

<a id="sym-1021580"></a>

## FCurveEditorTree::ToggleExpansionState

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 256 · function

```
void FCurveEditorTree::ToggleExpansionState(bool bRecursive)
```

Передаёт управление ToggleExpansionStateDelegate.Broadcast с аргументами bRecursive. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает ToggleExpansionStateDelegate.Broadcast(bRecursive)
```

<a id="sym-1021581"></a>

## FCurveEditorTree::ExpandAllNodes

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 261 · function

```
void FCurveEditorTree::ExpandAllNodes()
```

Передаёт управление ExpandAllNodesDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает ExpandAllNodesDelegate.Broadcast()
```

<a id="sym-1021582"></a>

## FCurveEditorTree::CollapseAllNodes

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 266 · function

```
void FCurveEditorTree::CollapseAllNodes()
```

Передаёт управление CollapseAllNodesDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает CollapseAllNodesDelegate.Broadcast()
```

<a id="sym-1021583"></a>

## FCurveEditorTree::PerformFilterPass

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 271 · function

```
ECurveEditorTreeFilterState FCurveEditorTree::PerformFilterPass(TArrayView<const FCurveEditorTreeFilter * const> FilterPtrs,TArrayView<const FCurveEditorTreeItemID> ItemsToFilter,ECurveEditorTreeFilterState InheritedState)
```

AST · строки 271–324

```
273 Объявляет — ECurveEditorTreeFilterState ReturnedParentState = ECurveEditorTreeFilterState::NoMatch;
275 Перебор — for (FCurveEditorTreeItemID ItemID : ItemsToFilter)
278   Если (FilterStates.Get(ItemID) == ECurveEditorTreeFilterState::NoMatch)
280     Переходит к следующей итерации — continue;
283   Объявляет — const FCurveEditorTreeItem& TreeItem = GetItem(ItemID);
285   Объявляет — ECurveEditorTreeFilterState FilterState = InheritedState;
286   Объявляет — ECurveEditorTreeFilterState ChildInheritedState = InheritedState;
288   Объявляет — TSharedPtr<ICurveEditorTreeItem> TreeItemImpl = TreeItem.GetItem();
289   Если (TreeItemImpl)
291     Перебор — for (const FCurveEditorTreeFilter* Filter : FilterPtrs)
293       Объявляет — const bool bMatchesFilter = TreeItemImpl->PassesFilter(Filter);
294       Если (bMatchesFilter)
296         Обновляет ReturnedParentState операцией |= с ECurveEditorTreeFilterState::ImplicitParent
297         Обновляет FilterState операцией |= с ECurveEditorTreeFilterState::Match
298         Обновляет ChildInheritedState операцией |= с ECurveEditorTreeFilterState::ImplicitChild
300         Если (Filter->ShouldExpandOnMatch())
302           Обновляет ReturnedParentState операцией |= с ECurveEditorTreeFilterState::Expand
306           Выходит из ближайшего цикла или switch — break;
314   Объявляет — ECurveEditorTreeFilterState AppliedStateFromChild = PerformFilterPass(FilterPtrs, TreeItem.GetChildren(), ChildInheritedState);
315   Обновляет ReturnedParentState операцией |= с AppliedStateFromChild
318   Обновляет FilterState операцией |= с AppliedStateFromChild
320   Вызывает FilterStates.SetFilterState(ItemID, FilterState)
323 Возвращает ReturnedParentState
```

<a id="sym-1021584"></a>

## FCurveEditorTree::RunFilters

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 326 · function

```
void FCurveEditorTree::RunFilters()
```

AST · строки 326–371

```
328 Объявляет — FScopedCurveEditorTreeEventGuard EventGuard(this);
331 Вызывает FilterStates.Reset()
333 Если (WeakFilters.Num() != 0)
336   Объявляет — TSortedMap<int32, TArray<const FCurveEditorTreeFilter*>> FiltersByPass;
338   Цикл — for (int32 Index = WeakFilters.Num() - 1; Index >= 0; --Index)
340     Объявляет — TSharedPtr<FCurveEditorTreeFilter> Filter = WeakFilters[Index].Pin();
341     Если (!Filter)
344       Вызывает WeakFilters.RemoveAtSwap(Index, EAllowShrinking::No)
346     Иначе
348       Вызывает FiltersByPass.FindOrAdd(Filter->GetFilterPass()).Add(Filter.Get())
353   Вызывает FilterStates.Deactivate()
355   Перебор — for (const TTuple<int32, TArray<const FCurveEditorTreeFilter*>>& Pair : FiltersByPass)
357     Вызывает PerformFilterPass(Pair.Value, RootItems.ChildIDs, ECurveEditorTreeFilterState::NoMatch)
361     Вызывает FilterStates.Activate()
364 Иначе
366   Вызывает FilterStates.Deactivate()
369 Операция — ++Events.OnItemsChanged.SerialNumber
370 Операция — ++Events.OnFiltersChanged.SerialNumber
```

<a id="sym-1021585"></a>

## FCurveEditorTree::AddFilter

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 373 · function

```
void FCurveEditorTree::AddFilter(TWeakPtr<FCurveEditorTreeFilter> NewFilter)
```

AST · строки 373–381

```
375 Объявляет — FScopedCurveEditorTreeEventGuard EventGuard(this);
377 Вызывает WeakFilters.AddUnique(NewFilter)
380 Операция — ++Events.OnFiltersChanged.SerialNumber
```

<a id="sym-1021586"></a>

## FCurveEditorTree::RemoveFilter

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 383 · function

```
void FCurveEditorTree::RemoveFilter(TWeakPtr<FCurveEditorTreeFilter> FilterToRemove)
```

AST · строки 383–390

```
385 Объявляет — FScopedCurveEditorTreeEventGuard EventGuard(this);
387 Вызывает WeakFilters.Remove(FilterToRemove)
389 Операция — ++Events.OnFiltersChanged.SerialNumber
```

<a id="sym-1021587"></a>

## FCurveEditorTree::FindFilterByType

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 392 · function

```
const FCurveEditorTreeFilter * FCurveEditorTree::FindFilterByType(ECurveEditorTreeFilterType Type) const
```

AST · строки 392–404

```
394 Перебор — for (const TWeakPtr<FCurveEditorTreeFilter>& WeakFilter : WeakFilters)
396   Объявляет — TSharedPtr<FCurveEditorTreeFilter> Pinned = WeakFilter.Pin();
397   Если (Pinned && Pinned->GetType() == Type)
399     Возвращает Pinned.Get()
403 Возвращает nullptr
```

<a id="sym-1021588"></a>

## FCurveEditorTree::GetFilters

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 406 · function

```
TArrayView<const TWeakPtr<FCurveEditorTreeFilter>> FCurveEditorTree::GetFilters() const
```

AST · строки 406–409

```
408 Возвращает WeakFilters
```

<a id="sym-1021589"></a>

## FCurveEditorTree::ClearFilters

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 411 · function

```
void FCurveEditorTree::ClearFilters()
```

AST · строки 411–417

```
413 Объявляет — FScopedCurveEditorTreeEventGuard EventGuard(this);
415 Вызывает WeakFilters.Empty()
416 Операция — ++Events.OnFiltersChanged.SerialNumber
```

<a id="sym-1021590"></a>

## FCurveEditorTree::GetFilterStates

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 419 · function

```
const FCurveEditorFilterStates & FCurveEditorTree::GetFilterStates() const
```

Границы Ctags · строки 419–422

```
421 Возвращает FilterStates
```

<a id="sym-1021591"></a>

## FCurveEditorTree::GetFilterState

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 424 · function

```
ECurveEditorTreeFilterState FCurveEditorTree::GetFilterState(FCurveEditorTreeItemID InTreeItemID) const
```

Возвращает результат FilterStates.Get с аргументами InTreeItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает FilterStates.Get(InTreeItemID)
```

<a id="sym-1021592"></a>

## FCurveEditorTree::SetSortPredicate

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 430 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FCurveEditorTree::SetSortPredicate(FTreeItemSortPredicate InSortPredicate)
```

AST · строки 430–437

```
432 Записывает в SortPredicate значение FCurveTreeItemSortPredicate::CreateLambda( [InSortPredicate = MoveTemp(InSortPredicate)](const FCurveEditorTreeItem& ItemA, const FCurveEditorTreeItem& ItemB) { return InSortPredicate.Execute(ItemA.GetItem().Get(), ItemB.GetItem().Get()); })
```

<a id="sym-1021593"></a>

## FCurveEditorTree::SetSortPredicate::__anoncc7680cc0102

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 434 · function

```
FCurveEditorTree::SetSortPredicate::__anoncc7680cc0102(const FCurveEditorTreeItem& ItemA, const FCurveEditorTreeItem& ItemB)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [InSortPredicate = MoveTemp(InSortPredicate)]
435 Возвращает InSortPredicate.Execute(ItemA.GetItem().Get(), ItemB.GetItem().Get())
```

<a id="sym-1021594"></a>

## FCurveEditorTree::SetSortPredicate

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 440 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FCurveEditorTree::SetSortPredicate(FCurveTreeItemSortPredicate InSortPredicate)
```

AST · строки 440–443

```
442 Записывает в SortPredicate значение MoveTemp(InSortPredicate)
```

<a id="sym-1021595"></a>

## FCurveEditorTree::SortTreeItems

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 445 · function

```
void FCurveEditorTree::SortTreeItems()
```

AST · строки 445–451

```
447 Если (RootItems.ChildIDs.Num() > 0 && SortPredicate.IsBound())
449   Вызывает SortTreeItems(RootItems)
```

<a id="sym-1021596"></a>

## FCurveEditorTree::SortTreeItems

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 453 · function

```
void FCurveEditorTree::SortTreeItems(FSortedCurveEditorTreeItems & TreeItemIDsToSort)
```

AST · строки 453–484

```
456 Объявляет — TArray<FCurveEditorTreeItem*> TreeItemsToSort;
457 Перебор — for (const FCurveEditorTreeItemID& TreeItemID : TreeItemIDsToSort.ChildIDs)
459   Вызывает TreeItemsToSort.Add(&Items[TreeItemID])
463 Если (TreeItemIDsToSort.bRequiresSort && TreeItemsToSort.Num() > 1)
465   Вызывает TreeItemsToSort.Sort([this](const FCurveEditorTreeItem& ItemA, const FCurveEditorTreeItem& ItemB) { return SortPredicate.Execute(ItemA, ItemB); })
469   Цикл — for (int32 i = 0; i < TreeItemsToSort.Num(); ++i)
471     Записывает в TreeItemIDsToSort.ChildIDs[i] значение TreeItemsToSort[i]->GetID()
474 Записывает в TreeItemIDsToSort.bRequiresSort значение false
477 Перебор — for (FCurveEditorTreeItem* TreeItemToSort : TreeItemsToSort)
479   Если (TreeItemToSort != nullptr && TreeItemToSort->Children.ChildIDs.Num() != 0)
481     Вызывает SortTreeItems(TreeItemToSort->Children)
```

<a id="sym-1021597"></a>

## FCurveEditorTree::SortTreeItems::__anoncc7680cc0202

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 466 · function

```
FCurveEditorTree::SortTreeItems::__anoncc7680cc0202(const FCurveEditorTreeItem& ItemA, const FCurveEditorTreeItem& ItemB)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [this]
467 Возвращает SortPredicate.Execute(ItemA, ItemB)
```

<a id="sym-1021598"></a>

## FCurveEditorTree::SetDirectSelection

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 486 · function

```
void FCurveEditorTree::SetDirectSelection(TArray<FCurveEditorTreeItemID> && TreeItems,FCurveEditor * InCurveEditor)
```

AST · строки 486–547

```
488 Объявляет — FScopedCurveEditorTreeEventGuard EventGuard(this);
489 Объявляет — TGuardValue<bool> Guard(bIsDoingDirectSelection, true);
491 Объявляет — TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState> PreviousSelection = MoveTemp(Selection);
492 Вызывает Selection.Reset()
495 Объявляет — int32 LastDirectlySelected = TreeItems.Num();
496 Цикл — for (int32 Index = 0; Index < TreeItems.Num(); ++Index)
498   Объявляет — FCurveEditorTreeItemID ItemID = TreeItems[Index];
500   Объявляет — const FCurveEditorTreeItem* TreeItem = Items.Find(ItemID);
501   Если (!ensureAlwaysMsgf(TreeItem, TEXT("Selected tree item does not exist. This must have bee applied externally.")))
503     Переходит к следующей итерации — continue;
506   Если (Index < LastDirectlySelected)
508     Вызывает Selection.Add(ItemID, ECurveEditorTreeSelectionState::Explicit)
510   Иначе
512     Вызывает Selection.Add(ItemID, ECurveEditorTreeSelectionState::ImplicitChild)
515   Перебор — for (FCurveEditorTreeItemID ChildID : TreeItem->GetChildren())
517     Если ((FilterStates.Get(ChildID) & ECurveEditorTreeFilterState::MatchBitMask) != ECurveEditorTreeFilterState::NoMatch)
519       Вызывает TreeItems.Add(ChildID)
523 Вызывает InCurveEditor->ResetMinMaxes()
524 Перебор — for (TTuple<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState> OldItem : PreviousSelection)
526   Объявляет — const ECurveEditorTreeSelectionState* NewState = Selection.Find(OldItem.Key);
527   Если (!NewState || *NewState == ECurveEditorTreeSelectionState::None)
529     Вызывает GetItem(OldItem.Key).DestroyUnpinnedCurves(InCurveEditor)
534 Перебор — for (TTuple<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState> NewItem : Selection)
536   Если (NewItem.Value != ECurveEditorTreeSelectionState::None)
538     Вызывает GetItem(NewItem.Key).GetOrCreateCurves(InCurveEditor)
543 Если (!PreviousSelection.OrderIndependentCompareEqual(Selection))
545   Операция — ++Events.OnSelectionChanged.SerialNumber
```

<a id="sym-1021599"></a>

## FCurveEditorTree::RemoveFromSelection

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 549 · function

```
void FCurveEditorTree::RemoveFromSelection(TArrayView<const FCurveEditorTreeItemID> TreeItems,FCurveEditor * InCurveEditor)
```

AST · строки 549–573

```
551 Объявляет — FScopedCurveEditorTreeEventGuard EventGuard(this);
553 Объявляет — bool bAnyRemoved = false;
554 Перебор — for (const FCurveEditorTreeItemID& ItemID : TreeItems)
556   Объявляет — FCurveEditorTreeItem* TreeItem = Items.Find(ItemID);
557   Если (!ensureAlwaysMsgf(TreeItem, TEXT("Selected tree item does not exist. This must have bee applied externally.")))
559     Переходит к следующей итерации — continue;
562   Если (Selection.Remove(ItemID) > 0)
564     Записывает в bAnyRemoved значение true
565     Вызывает TreeItem->DestroyUnpinnedCurves(InCurveEditor)
569 Если (bAnyRemoved)
571   Операция — ++Events.OnSelectionChanged.SerialNumber
```

<a id="sym-1021600"></a>

## FCurveEditorTree::RecreateModelsFromExistingSelection

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 575 · function

```
void FCurveEditorTree::RecreateModelsFromExistingSelection(FCurveEditor * CurveEditor)
```

AST · строки 575–586

```
578 Перебор — for (TTuple<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState> NewItem : Selection)
580   Если (NewItem.Value != ECurveEditorTreeSelectionState::None)
582     Вызывает GetItem(NewItem.Key).DestroyCurves(CurveEditor)
583     Вызывает GetItem(NewItem.Key).GetOrCreateCurves(CurveEditor)
```

<a id="sym-1021601"></a>

## FCurveEditorTree::GetCachedExpandedItems

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 588 · function

```
TArray<FCurveEditorTreeItemID> FCurveEditorTree::GetCachedExpandedItems() const
```

AST · строки 588–617

```
590 Объявляет — TArray<FCurveEditorTreeItemID> ExpandedItems;
592 Объявляет — const int32 NumCachedExpandedItems = CachedExpandedItems.Num();
593 Если (NumCachedExpandedItems > 0)
595   Вызывает ExpandedItems.Reserve(NumCachedExpandedItems)
596   Перебор — for (const TPair<FCurveEditorTreeItemID, FCurveEditorTreeItem>& Item : Items)
598     Объявляет — const TOptional<FString>& PathName = Item.Value.GetUniquePathName();
599     Если (PathName.IsSet())
601       Объявляет — int32 Hash = GetTypeHash(PathName.GetValue());
602       Если (CachedExpandedItems.Contains(Hash))
604         Вызывает ExpandedItems.Add(Item.Key)
607         Если (ExpandedItems.Num() == NumCachedExpandedItems)
609           Возвращает ExpandedItems
616 Возвращает ExpandedItems
```

<a id="sym-1021602"></a>

## FCurveEditorTree::SetItemExpansion

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 619 · function

```
void FCurveEditorTree::SetItemExpansion(FCurveEditorTreeItemID InTreeItemID,bool bInExpansion)
```

AST · строки 619–637

```
621 Если (FCurveEditorTreeItem* TreeItem = FindItem(InTreeItemID))
623   Объявляет — const TOptional<FString>& OptString = TreeItem->GetUniquePathName();
624   Если (OptString.IsSet())
626     Объявляет — int32 Hash = GetTypeHash(OptString.GetValue());
627     Если (bInExpansion)
629       Вызывает CachedExpandedItems.Add(Hash)
631     Иначе
633       Вызывает CachedExpandedItems.Remove(Hash)
```

<a id="sym-1021603"></a>

## FCurveEditorTree::GetSelection

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 639 · function

```
const TMap<FCurveEditorTreeItemID,ECurveEditorTreeSelectionState> & FCurveEditorTree::GetSelection() const
```

Границы Ctags · строки 639–642

```
641 Возвращает Selection
```

<a id="sym-1021604"></a>

## FCurveEditorTree::GetSelectionState

Source/Editor/CurveEditor/Private/Tree/CurveEditorTree.cpp, строка 644 · function

```
ECurveEditorTreeSelectionState FCurveEditorTree::GetSelectionState(FCurveEditorTreeItemID InTreeItemID) const
```

AST · строки 644–648

```
646 Объявляет — const ECurveEditorTreeSelectionState* State = Selection.Find(InTreeItemID);
647 Возвращает State ? *State : ECurveEditorTreeSelectionState::None
```

<a id="sym-1021605"></a>

## FCurveEditorTreeTextFilterTerm::FMatchResult::Match

Source/Editor/CurveEditor/Private/Tree/CurveEditorTreeFilter.cpp, строка 10 · function

```
FCurveEditorTreeTextFilterTerm::FMatchResult FCurveEditorTreeTextFilterTerm::FMatchResult::Match(FStringView CandidateString) const
```

Границы Ctags · строки 10–51

```
13 Если (RemainingTokens.Num() == 0)
15   Возвращает FMatchResult(RemainingTokens)
18 Объявляет — FStringView MatchString = RemainingTokens[0].Token;
19 Объявляет — const int32 MatchStartIndex = CandidateString.Find(MatchString, 0, ESearchCase::IgnoreCase);
21 Если (MatchStartIndex == INDEX_NONE)
23   Возвращает FMatchResult()
26 Объявляет — FMatchResult Result(RemainingTokens.RightChop(1));
30 Записывает в CandidateString значение CandidateString.Left(MatchStartIndex)
32 Цикл с условием — while (Result.RemainingTokens.Num() > 0 && CandidateString.EndsWith('.'))
34   Записывает в MatchString значение Result.RemainingTokens[0].Token
37   Записывает в CandidateString значение CandidateString.LeftChop(1)
40   Если (CandidateString.Right(MatchString.Len()).Compare(MatchString, ESearchCase::IgnoreCase) != 0)
42     Выходит из ближайшего цикла или switch — break;
46   Записывает в Result.RemainingTokens значение Result.RemainingTokens.RightChop(1)
50 Возвращает Result
```

<a id="sym-1021606"></a>

## FCurveEditorTreeTextFilterTerm::Match

Source/Editor/CurveEditor/Private/Tree/CurveEditorTreeFilter.cpp, строка 53 · function

```
FCurveEditorTreeTextFilterTerm::FMatchResult FCurveEditorTreeTextFilterTerm::Match(FStringView InString) const
```

AST · строки 53–56

```
55 Возвращает FMatchResult(ChildToParentTokens).Match(InString)
```

<a id="sym-1021607"></a>

## FCurveEditorTreeFilter::RegisterFilterType

Source/Editor/CurveEditor/Private/Tree/CurveEditorTreeFilter.cpp, строка 59 · function

```
ECurveEditorTreeFilterType FCurveEditorTreeFilter::RegisterFilterType()
```

AST · строки 59–74

```
61 Объявляет — static ECurveEditorTreeFilterType NextFilterType = ECurveEditorTreeFilterType::CUSTOM_START;
62 Вызывает ensureMsgf(NextFilterType != ECurveEditorTreeFilterType::First, TEXT("Maximum limit for registered curve tree filters (64) reached."))
63 Если (NextFilterType == ECurveEditorTreeFilterType::First)
65   Возвращает NextFilterType
68 Объявляет — ECurveEditorTreeFilterType ThisFilterType = NextFilterType;
71 Записывает в NextFilterType значение ECurveEditorTreeFilterType( ((__underlying_type(ECurveEditorTreeFilterType))NextFilterType) + 1 )
73 Возвращает NextFilterType
```

<a id="sym-1021608"></a>

## FCurveEditorTreeTextFilter::AssignFromText

Source/Editor/CurveEditor/Private/Tree/CurveEditorTreeFilter.cpp, строка 76 · function

```
void FCurveEditorTreeTextFilter::AssignFromText(const FString & FilterString)
```

AST · строки 76–99

```
78 Вызывает ChildToParentFilterTerms.Reset()
80 Объявляет — static const bool bCullEmpty = true;
82 Объявляет — TArray<FString> FilterTerms;
83 Вызывает FilterString.ParseIntoArray(FilterTerms, TEXT(" "), bCullEmpty)
85 Объявляет — TArray<FString> ParentToChildTerms;
86 Перебор — for (const FString& Term : FilterTerms)
88   Вызывает ParentToChildTerms.Reset()
89   Вызывает Term.ParseIntoArray(ParentToChildTerms, TEXT("."), bCullEmpty)
92   Объявляет — FCurveEditorTreeTextFilterTerm NewTerm;
93   Цикл — for (int32 Index = ParentToChildTerms.Num()-1; Index >= 0; --Index)
95     Вызывает NewTerm.ChildToParentTokens.Emplace(FCurveEditorTreeTextFilterToken{ MoveTemp(ParentToChildTerms[Index]) })
97   Вызывает ChildToParentFilterTerms.Emplace(MoveTemp(NewTerm))
```

<a id="sym-1021609"></a>

## ICurveEditorTreeItem::FColumnNames::FColumnNames

Source/Editor/CurveEditor/Private/Tree/ICurveEditorTreeItem.cpp, строка 7 · function

```
ICurveEditorTreeItem::FColumnNames::FColumnNames()
```

Границы Ctags · строки 7–11

```
11 Пустое тело функции.
```

<a id="sym-1021610"></a>

## SCurveEditorTableRow::Construct

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 37 · function

```
void SCurveEditorTableRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID)
```

AST · строки 37–45

```
39 Записывает в TreeItemID значение InTreeItemID
40 Записывает в WeakCurveEditor значение InCurveEditor
42 Вызывает SMultiColumnTableRow::Construct(InArgs, OwnerTableView)
44 Вызывает SetForegroundColor(MakeAttributeSP(this, &SCurveEditorTableRow::GetForegroundColorByFilterState))
```

<a id="sym-1021611"></a>

## SCurveEditorTableRow::GetForegroundColorByFilterState

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 47 · function

```
FSlateColor SCurveEditorTableRow::GetForegroundColorByFilterState() const
```

AST · строки 47–53

```
49 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
51 Объявляет — const bool bIsMatch = CurveEditor.IsValid() && ((CurveEditor->GetTree()->GetFilterState(TreeItemID) & ECurveEditorTreeFilterState::Match) != ECurveEditorTreeFilterState::NoMatch);
52 Возвращает bIsMatch ? GetForegroundBasedOnSelection() : FSlateColor::UseSubduedForeground()
```

<a id="sym-1021612"></a>

## SCurveEditorTableRow::GenerateWidgetForColumn

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 55 · function

```
TSharedRef<SWidget> SCurveEditorTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 55–91

```
57 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
58 Объявляет — TSharedPtr<ICurveEditorTreeItem> TreeItem = CurveEditor ? CurveEditor->GetTreeItem(TreeItemID).GetItem() : nullptr;
60 Объявляет — TSharedRef<ITableRow> TableRow = SharedThis(this);
62 Объявляет — TSharedPtr<SWidget> Widget;
63 Если (TreeItem.IsValid())
65   Записывает в Widget значение TreeItem->GenerateCurveEditorTreeWidget(InColumnName, WeakCurveEditor, TreeItemID, TableRow)
68 Если (!Widget.IsValid())
70   Записывает в Widget значение SNullWidget::NullWidget
73 Если (InColumnName == ICurveEditorTreeItem::ColumnNames.Label)
75   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .Padding(FMargin(3.f, 0.f, 0.f, 0.f)) .VAlign(VAlign_Center) [ Widget.ToSharedRef() ]
90 Возвращает Widget.ToSharedRef()
```

<a id="sym-1021613"></a>

## SCurveEditorTree::Construct

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 95 · function

```
void SCurveEditorTree::Construct(const FArguments & InArgs,TSharedPtr<FCurveEditor> InCurveEditor)
```

AST · строки 95–141

```
97 Записывает в bFilterWasActive значение false
98 Записывает в bUpdatingTreeWidgetSelection значение false
99 Записывает в bUpdatingCurveEditorTreeSelection значение false
100 Записывает в HeaderRow значение SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(ICurveEditorTreeItem::ColumnNames.Label) + SHeaderRow::Column(ICurveEditorTreeItem::ColumnNames.SelectHeader) .FixedWidth(InArgs._SelectColumnWidth) + SHeaderRow::Column(ICurveEditorTreeItem::ColumnNames.PinHeader) .FixedWidth(24.f)
111 Записывает в CurveEditor значение InCurveEditor
113 Вызывает STreeView<FCurveEditorTreeItemID>::Construct( STreeView<FCurveEditorTreeItemID>::FArguments() .SelectionMode(ESelectionMode::Multi) .HeaderRow(HeaderRow) .HighlightParentNodesForSelection(true) .TreeItemsSource(&RootItems) .OnGetChildren(this, &SCurveEditorTree::GetTreeItemChildren) .OnGenerateRow(this, &SCurveEditorTree::GenerateRow) .OnSetExpansionRecursive(this, &SCurveEditorTree::SetItemExpansionRecursive) .OnExpansionChanged(this, &SCurveEditorTree::OnExpansionChanged) .OnMouseButtonDoubleClick(InArgs._OnMouseButtonDoubleClick) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .OnTreeViewScrolled(InArgs._OnTreeViewScrolled) .OnSelectionChanged_Lambda( [this](TListTypeTraits<FCurveEditorTreeItemID>::NullableType InItemID, ESelectInfo::Type Type) { this->OnTreeSelectionChanged(InItemID, Type); } ) .AllowInvisibleItemSelection(true) )
135 Вызывает CurveEditor->GetTree()->Events.OnItemsChanged.AddSP(this, &SCurveEditorTree::RefreshTree)
136 Вызывает CurveEditor->GetTree()->Events.OnSelectionChanged.AddSP(this, &SCurveEditorTree::RefreshTreeWidgetSelection)
138 Вызывает CurveEditor->GetTree()->GetToggleExpansionState().AddSP(this, &SCurveEditorTree::ToggleExpansionState)
139 Вызывает CurveEditor->GetTree()->GetOnExpandAllNodes().AddSP(this, &SCurveEditorTree::ExpandAllNodes)
140 Вызывает CurveEditor->GetTree()->GetOnCollapseAllNodes().AddSP(this, &SCurveEditorTree::CollapseAllNodes)
```

<a id="sym-1021614"></a>

## SCurveEditorTree::Construct::__anone853aa1f0102

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 128 · function

```
SCurveEditorTree::Construct::__anone853aa1f0102(TListTypeTraits<FCurveEditorTreeItemID>::NullableType InItemID, ESelectInfo::Type Type)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Вызывает this->OnTreeSelectionChanged(InItemID, Type)
```

<a id="sym-1021615"></a>

## SCurveEditorTree::RefreshTree

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 143 · function

```
void SCurveEditorTree::RefreshTree()
```

AST · строки 143–240

```
145 Вызывает RootItems.Reset()
147 Объявляет — const FCurveEditorTree* CurveEditorTree = CurveEditor->GetTree();
148 Объявляет — const FCurveEditorFilterStates& FilterStates = CurveEditorTree->GetFilterStates();
149 Объявляет — bool bExpansionWasCleared = false;
150 Объявляет — const TArray<FCurveEditorTreeItemID>& CachedExpandedItems = CurveEditor->GetTree()->GetCachedExpandedItems();
153 Если (FilterStates.IsActive() && !bFilterWasActive)
156   Вызывает PreFilterExpandedItems.Reset()
157   Вызывает GetExpandedItems(PreFilterExpandedItems)
159 Иначе
159   Если (!FilterStates.IsActive() && bFilterWasActive)
163     Перебор — for (FCurveEditorTreeItemID SelectedItemID : GetSelectedItems())
166       Объявляет — const FCurveEditorTreeItem* ParentItem = CurveEditorTree->FindItem(SelectedItemID);
167       Если (ParentItem)
169         Записывает в ParentItem значение CurveEditorTree->FindItem(ParentItem->GetParentID())
172       Цикл с условием — while (ParentItem)
174         Объявляет — const FCurveEditorTreeItemID ParentID = ParentItem->GetID();
175         Если (IsItemExpanded(ParentID))
177           Вызывает PreFilterExpandedItems.Add(ParentID)
179         Записывает в ParentItem значение CurveEditorTree->FindItem(ParentItem->GetParentID())
184     Записывает в bExpansionWasCleared значение true
185     Вызывает ClearExpandedItems()
186     Перебор — for (FCurveEditorTreeItemID ExpandedItem : PreFilterExpandedItems)
188       Вызывает SetItemExpansion(ExpandedItem, true)
190     Вызывает PreFilterExpandedItems.Reset()
194 Перебор — for (FCurveEditorTreeItemID RootItemID : CurveEditor->GetRootTreeItems())
196   Если ((FilterStates.Get(RootItemID) & ECurveEditorTreeFilterState::MatchBitMask) != ECurveEditorTreeFilterState::NoMatch)
198     Вызывает RootItems.Add(RootItemID)
202 Вызывает RootItems.Shrink()
203 Вызывает RequestTreeRefresh()
204 Если (FilterStates.IsActive())
206   Объявляет — TArray<FCurveEditorTreeItemID> ExpandedItems;
207   Вызывает ExpandedItems.Reserve(FilterStates.GetNumMatchedImplicitly())
209   Вызывает FilterStates.ForEachItemState([&ExpandedItems](const TTuple<FCurveEditorTreeItemID, ECurveEditorTreeFilterState>& FilterState) { if ((FilterState.Value & ECurveEditorTreeFilterState::Expand) != ECurveEditorTreeFilterState::NoMatch) { ExpandedItems.Add(FilterState.Key); } } )
218   Если (ExpandedItems.Num() > 0)
220     Записывает в bExpansionWasCleared значение true
221     Вызывает ClearExpandedItems()
222     Перебор — for (const FCurveEditorTreeItemID& ItemID : ExpandedItems)
224       Вызывает SetItemExpansion(ItemID, true)
230 Если (bExpansionWasCleared == false)
232   Вызывает ClearExpandedItems()
234 Перебор — for (const FCurveEditorTreeItemID& ItemID : CachedExpandedItems)
236   Вызывает SetItemExpansion(ItemID, true)
239 Записывает в bFilterWasActive значение FilterStates.IsActive()
```

<a id="sym-1021616"></a>

## SCurveEditorTree::RefreshTree::__anone853aa1f0202

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 210 · function

```
SCurveEditorTree::RefreshTree::__anone853aa1f0202(const TTuple<FCurveEditorTreeItemID, ECurveEditorTreeFilterState>& FilterState)
```

Лямбда AST · строки 210–215

```
209 Захват лямбды — [&ExpandedItems]
211 Если ((FilterState.Value & ECurveEditorTreeFilterState::Expand) != ECurveEditorTreeFilterState::NoMatch)
213   Вызывает ExpandedItems.Add(FilterState.Key)
```

<a id="sym-1021617"></a>

## SCurveEditorTree::RefreshTreeWidgetSelection

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 242 · function

```
void SCurveEditorTree::RefreshTreeWidgetSelection()
```

AST · строки 242–265

```
244 Если (bUpdatingCurveEditorTreeSelection == false)
246   Объявляет — TGuardValue<bool> SelectionGuard(bUpdatingTreeWidgetSelection, true);
248   Объявляет — TArray<FCurveEditorTreeItemID> CurrentTreeWidgetSelection;
249   Вызывает GetSelectedItems(CurrentTreeWidgetSelection)
250   Объявляет — const TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& CurrentCurveEditorTreeSelection = CurveEditor->GetTreeSelection();
252   Объявляет — TArray<FCurveEditorTreeItemID> NewTreeWidgetSelection;
253   Перебор — for (const TPair<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& CurveEditorTreeSelectionEntry : CurrentCurveEditorTreeSelection)
255     Если (CurveEditorTreeSelectionEntry.Value != ECurveEditorTreeSelectionState::None)
257       Вызывает NewTreeWidgetSelection.Add(CurveEditorTreeSelectionEntry.Key)
258       Вызывает CurrentTreeWidgetSelection.RemoveSwap(CurveEditorTreeSelectionEntry.Key)
262   Вызывает SetItemSelection(CurrentTreeWidgetSelection, false, ESelectInfo::Direct)
263   Вызывает SetItemSelection(NewTreeWidgetSelection, true, ESelectInfo::Direct)
```

<a id="sym-1021618"></a>

## SCurveEditorTree::ToggleExpansionState

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 267 · function

```
void SCurveEditorTree::ToggleExpansionState(bool bRecursive)
```

AST · строки 267–301

```
269 Если (GetSelectedItems().Num() > 0)
271   Объявляет — const bool bExpand = !IsItemExpanded(GetSelectedItems()[0]);
273   Перебор — for (const FCurveEditorTreeItemID& SelectedItemID : GetSelectedItems())
275     Если (bRecursive)
277       Вызывает SetItemExpansionRecursive(SelectedItemID, bExpand)
279     Иначе
281       Вызывает SetItemExpansion(SelectedItemID, bExpand)
285 Иначе
285   Если (CurveEditor->GetRootTreeItems().Num() > 0)
287     Объявляет — const bool bExpand = !IsItemExpanded(CurveEditor->GetRootTreeItems()[0]);
289     Перебор — for (const FCurveEditorTreeItemID& RootItemID : CurveEditor->GetRootTreeItems())
291       Если (bRecursive)
293         Вызывает SetItemExpansionRecursive(RootItemID, bExpand)
295       Иначе
297         Вызывает SetItemExpansion(RootItemID, bExpand)
```

<a id="sym-1021619"></a>

## SCurveEditorTree::ExpandAllNodes

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 303 · function

```
void SCurveEditorTree::ExpandAllNodes()
```

AST · строки 303–309

```
305 Перебор — for (const FCurveEditorTreeItemID& RootItemID : CurveEditor->GetRootTreeItems())
307   Вызывает SetItemExpansionRecursive(RootItemID, true)
```

<a id="sym-1021620"></a>

## SCurveEditorTree::CollapseAllNodes

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 311 · function

```
void SCurveEditorTree::CollapseAllNodes()
```

AST · строки 311–317

```
313 Перебор — for (const FCurveEditorTreeItemID& RootItemID : CurveEditor->GetRootTreeItems())
315   Вызывает SetItemExpansionRecursive(RootItemID, false)
```

<a id="sym-1021621"></a>

## SCurveEditorTree::OnKeyDown

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 319 · function

```
FReply SCurveEditorTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 319–328

```
321 Если (InKeyEvent.GetKey() == EKeys::Escape)
323   Вызывает ClearSelection()
324   Возвращает FReply::Handled()
327 Возвращает FReply::Unhandled()
```

<a id="sym-1021622"></a>

## SCurveEditorTree::GenerateRow

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 330 · function

```
TSharedRef<ITableRow> SCurveEditorTree::GenerateRow(FCurveEditorTreeItemID ItemID,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SCurveEditorTableRow, OwnerTable, CurveEditor, ItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает SNew(SCurveEditorTableRow, OwnerTable, CurveEditor, ItemID)
```

<a id="sym-1021623"></a>

## SCurveEditorTree::GetTreeItemChildren

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 335 · function

```
void SCurveEditorTree::GetTreeItemChildren(FCurveEditorTreeItemID Parent,TArray<FCurveEditorTreeItemID> & OutChildren)
```

AST · строки 335–346

```
337 Объявляет — const FCurveEditorFilterStates& FilterStates = CurveEditor->GetTree()->GetFilterStates();
339 Перебор — for (FCurveEditorTreeItemID ChildID : CurveEditor->GetTreeItem(Parent).GetChildren())
341   Если ((FilterStates.Get(ChildID) & ECurveEditorTreeFilterState::MatchBitMask) != ECurveEditorTreeFilterState::NoMatch)
343     Вызывает OutChildren.Add(ChildID)
```

<a id="sym-1021624"></a>

## SCurveEditorTree::OnTreeSelectionChanged

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 348 · function

```
void SCurveEditorTree::OnTreeSelectionChanged(FCurveEditorTreeItemID,ESelectInfo::Type)
```

AST · строки 348–355

```
350 Если (bUpdatingTreeWidgetSelection == false)
352   Объявляет — TGuardValue<bool> SelecitonGuard(bUpdatingCurveEditorTreeSelection, true);
353   Вызывает CurveEditor->GetTree()->SetDirectSelection(GetSelectedItems(), CurveEditor.Get())
```

<a id="sym-1021625"></a>

## SCurveEditorTree::OnExpansionChanged

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 357 · function

```
void SCurveEditorTree::OnExpansionChanged(FCurveEditorTreeItemID Model,bool bInExpansionState)
```

AST · строки 357–363

```
359 Если (Model.IsValid())
361   Вызывает CurveEditor->GetTree()->SetItemExpansion(Model, bInExpansionState)
```

<a id="sym-1021626"></a>

## SCurveEditorTree::SetItemExpansionRecursive

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 365 · function

```
void SCurveEditorTree::SetItemExpansionRecursive(FCurveEditorTreeItemID Model,bool bInExpansionState)
```

AST · строки 365–382

```
367 Если (Model.IsValid())
369   Вызывает SetItemExpansion(Model, bInExpansionState)
371   Объявляет — TArray<FCurveEditorTreeItemID> Children;
372   Вызывает GetTreeItemChildren(Model, Children)
374   Перебор — for (FCurveEditorTreeItemID Child : Children)
376     Если (Child.IsValid())
378       Вызывает SetItemExpansionRecursive(Child, bInExpansionState)
```

<a id="sym-1021627"></a>

## SCurveEditorTree::FindVisibleSelectionProxy

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTree.cpp, строка 384 · function

```
FCurveEditorTreeItemID SCurveEditorTree::FindVisibleSelectionProxy(const FCurveEditorTreeItemID InItemID) const
```

AST · строки 384–400

```
386 Объявляет — const FCurveEditorTree& CurveEditorTree = *CurveEditor->GetTree();
388 Объявляет — const FCurveEditorTreeItem* TreeItem = CurveEditorTree.FindItem(InItemID);
389 Цикл с условием — while (TreeItem)
391   Если (IsItemVisible(TreeItem->GetID()))
393     Возвращает TreeItem->GetID()
396   Записывает в TreeItem значение CurveEditorTree.FindItem(TreeItem->GetParentID())
399 Возвращает FCurveEditorTreeItemID::Invalid()
```

<a id="sym-1021628"></a>

## SCurveEditorTreeFilterStatusBar::Construct

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeFilterStatusBar.cpp, строка 27 · function

```
void SCurveEditorTreeFilterStatusBar::Construct(const FArguments & InArgs,TSharedPtr<FCurveEditor> InCurveEditor)
```

AST · строки 27–65

```
29 Записывает в WeakCurveEditor значение InCurveEditor
31 Операция — ChildSlot .Padding(FMargin(5.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3.f, 0.f, 0.f, 0.f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(3.0f, 3.0f)) [ SNew(SHyperlink) .Visibility(this, &SCurveEditorTreeFilterStatusBar::GetVisibilityFromFilter) .Text(LOCTEXT("ClearFilters", "clear")) .OnNavigate(this, &SCurveEditorTreeFilterStatusBar::ClearFilters) ] ] + SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(3.0f, 3.0f)) .Visibility(EVisibility::HitTestInvisible) [ SAssignNew(TextBlock, STextBlock) ] ] ]
63 Вызывает InCurveEditor->GetTree()->Events.OnItemsChanged.AddSP(this, &SCurveEditorTreeFilterStatusBar::UpdateText)
64 Вызывает InCurveEditor->GetTree()->Events.OnSelectionChanged.AddSP(this, &SCurveEditorTreeFilterStatusBar::UpdateText)
```

<a id="sym-1021629"></a>

## SCurveEditorTreeFilterStatusBar::ClearFilters

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeFilterStatusBar.cpp, строка 67 · function

```
void SCurveEditorTreeFilterStatusBar::ClearFilters()
```

AST · строки 67–74

```
69 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
70 Если (CurveEditor)
72   Вызывает CurveEditor->GetTree()->ClearFilters()
```

<a id="sym-1021630"></a>

## SCurveEditorTreeFilterStatusBar::GetVisibilityFromFilter

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeFilterStatusBar.cpp, строка 76 · function

```
EVisibility SCurveEditorTreeFilterStatusBar::GetVisibilityFromFilter() const
```

AST · строки 76–80

```
78 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
79 Возвращает (CurveEditor && CurveEditor->GetTree()->GetFilterStates().IsActive()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1021631"></a>

## SCurveEditorTreeFilterStatusBar::UpdateText

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeFilterStatusBar.cpp, строка 82 · function

```
void SCurveEditorTreeFilterStatusBar::UpdateText()
```

AST · строки 82–148

```
84 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
85 Если (!ensureAlways(CurveEditor))
87   Завершает вызов без значения
90 Объявляет — FText NewText;
91 Объявляет — FLinearColor NewColor = FLinearColor::White;
93 Объявляет — const FCurveEditorTree* Tree = CurveEditor->GetTree();
94 Объявляет — const FCurveEditorFilterStates& FilterStates = Tree->GetFilterStates();
95 Объявляет — const TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& Selection = Tree->GetSelection();
97 Объявляет — FFormatNamedArguments NamedArgs;
98 Вызывает NamedArgs.Add("Total", Tree->GetAllItems().Num())
100 Объявляет — const bool bHasSelection = Selection.Num() != 0;
101 Объявляет — const bool bHasFilter = FilterStates.IsActive();
103 Если (bHasSelection)
105   Объявляет — const int32 NumExplicitlySelected = Algo::CountIf(Selection, [](TTuple<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState> Pair){ return Pair.Value == ECurveEditorTreeSelectionState::Explicit; });
106   Вызывает NamedArgs.Add("NumSelected", NumExplicitlySelected)
109 Если (bHasFilter)
111   Вызывает NamedArgs.Add("NumMatched", FilterStates.GetNumMatched() + FilterStates.GetNumMatchedImplicitly())
115 Если (bHasFilter)
117   Если (FilterStates.GetNumMatched() == 0)
120     Записывает в NewColor значение FLinearColor( 1.0f, 0.4f, 0.4f )
122   Иначе
125     Записывает в NewColor значение FLinearColor( 0.4f, 1.0f, 0.4f )
128   Если (bHasSelection)
130     Записывает в NewText значение FText::Format(LOCTEXT("FilteredStatus_WithSelection", "Showing {NumMatched} of {Total} items ({NumSelected} selected)"), NamedArgs)
132   Иначе
134     Записывает в NewText значение FText::Format(LOCTEXT("FilteredStatus_NoSelection", "Showing {NumMatched} of {Total} items"), NamedArgs)
137 Иначе
137   Если (bHasSelection)
139     Записывает в NewText значение FText::Format(LOCTEXT("UnfilteredStatus_WithSelection", "{Total} items ({NumSelected} selected)"), NamedArgs)
141   Иначе
143     Записывает в NewText значение FText::Format(LOCTEXT("UnfilteredStatus_NoSelection", "{Total} items"), NamedArgs)
146 Вызывает TextBlock->SetColorAndOpacity(NewColor)
147 Вызывает TextBlock->SetText(NewText)
```

<a id="sym-1021632"></a>

## SCurveEditorTreeFilterStatusBar::UpdateText::__anon3a226afe0102

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeFilterStatusBar.cpp, строка 105 · function

```
SCurveEditorTreeFilterStatusBar::UpdateText::__anon3a226afe0102(TTuple<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState> Pair)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает Pair.Value == ECurveEditorTreeSelectionState::Explicit
```

<a id="sym-1021633"></a>

## SCurveEditorTreeFilterStatusBar::Tick

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeFilterStatusBar.cpp, строка 152 · function

```
void SCurveEditorTreeFilterStatusBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 152–187

```
154 Если (GetVisibility() == EVisibility::Visible && OpacityThrobEndTime != FLT_MAX)
156   Если (IsHovered())
159     Вызывает ShowStatusBar()
160     Вызывает FadeOutStatusBar()
162   Иначе
164     Объявляет — double CurrentTime = FPlatformTime::Seconds();
166     Объявляет — float Opacity = 0.f;
167     Если (OpacityThrobEndTime > CurrentTime)
169       Объявляет — double Difference = OpacityThrobEndTime - CurrentTime;
170       Записывает в Opacity значение Difference / CurveEditorOpacityDurationSeconds
173     Если (Opacity > 0.f)
175       Объявляет — FLinearColor BorderColor = GetColorAndOpacity();
176       Записывает в BorderColor.A значение Opacity
177       Вызывает SetColorAndOpacity(BorderColor)
179     Иначе
181       Вызывает SetVisibility(EVisibility::Hidden)
186 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1021634"></a>

## SCurveEditorTreeFilterStatusBar::ShowStatusBar

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeFilterStatusBar.cpp, строка 189 · function

```
void SCurveEditorTreeFilterStatusBar::ShowStatusBar()
```

AST · строки 189–196

```
191 Записывает в OpacityThrobEndTime значение FLT_MAX
192 Объявляет — FLinearColor BorderColor = GetColorAndOpacity();
193 Записывает в BorderColor.A значение 1.f
194 Вызывает SetColorAndOpacity(BorderColor)
195 Вызывает SetVisibility(EVisibility::Visible)
```

<a id="sym-1021635"></a>

## SCurveEditorTreeFilterStatusBar::HideStatusBar

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeFilterStatusBar.cpp, строка 198 · function

```
void SCurveEditorTreeFilterStatusBar::HideStatusBar()
```

Передаёт управление SetVisibility с аргументами EVisibility::Hidden. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает SetVisibility(EVisibility::Hidden)
```

<a id="sym-1021636"></a>

## SCurveEditorTreeFilterStatusBar::FadeOutStatusBar

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeFilterStatusBar.cpp, строка 203 · function

```
void SCurveEditorTreeFilterStatusBar::FadeOutStatusBar()
```

AST · строки 203–207

```
206 Записывает в OpacityThrobEndTime значение FPlatformTime::Seconds() + CurveEditorOpacityDurationSeconds
```

<a id="sym-1021637"></a>

## SCurveEditorTreePin::Construct

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreePin.cpp, строка 23 · function

```
void SCurveEditorTreePin::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & InTableRow)
```

AST · строки 23–40

```
25 Записывает в WeakCurveEditor значение InCurveEditor
26 Записывает в WeakTableRow значение InTableRow
27 Записывает в TreeItemID значение InTreeItemID
29 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .Visibility(this, &SCurveEditorTreePin::GetPinVisibility) .OnClicked(this, &SCurveEditorTreePin::TogglePinned) [ SNew(SImage) .Image(this, &SCurveEditorTreePin::GetPinBrush) ] ]
```

<a id="sym-1021638"></a>

## SCurveEditorTreePin::TogglePinned

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreePin.cpp, строка 42 · function

```
FReply SCurveEditorTreePin::TogglePinned()
```

AST · строки 42–62

```
44 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
45 Если (CurveEditor)
47   Если (IsPinnedRecursive(TreeItemID, CurveEditor.Get()))
49     Объявляет — TArray<FCurveEditorTreeItemID> UnpinnedItems;
50     Вызывает UnpinRecursive(TreeItemID, CurveEditor.Get(), UnpinnedItems)
51     Если (UnpinnedItems.Num() > 0)
53       Вызывает CurveEditor->RemoveFromTreeSelection(UnpinnedItems)
56   Иначе
58     Вызывает PinRecursive(TreeItemID, CurveEditor.Get())
61 Возвращает FReply::Handled()
```

<a id="sym-1021639"></a>

## SCurveEditorTreePin::PinRecursive

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreePin.cpp, строка 64 · function

```
void SCurveEditorTreePin::PinRecursive(FCurveEditorTreeItemID InTreeItem,FCurveEditor * CurveEditor) const
```

AST · строки 64–79

```
66 Объявляет — FCurveEditorTreeItem* Item = CurveEditor->FindTreeItem(InTreeItem);
67 Если (ensureMsgf(Item != nullptr, TEXT("Can't find curve editor tree item. Ignoring pinning request.")))
69   Перебор — for (FCurveModelID CurveID : Item->GetOrCreateCurves(CurveEditor))
71     Вызывает CurveEditor->PinCurve(CurveID)
74   Перебор — for (FCurveEditorTreeItemID Child : Item->GetChildren())
76     Вызывает PinRecursive(Child, CurveEditor)
```

<a id="sym-1021640"></a>

## SCurveEditorTreePin::UnpinRecursive

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreePin.cpp, строка 81 · function

```
void SCurveEditorTreePin::UnpinRecursive(FCurveEditorTreeItemID InTreeItem,FCurveEditor * CurveEditor,TArray<FCurveEditorTreeItemID> & OutUnpinnedItems) const
```

AST · строки 81–106

```
83 Объявляет — const bool bIsSelected = CurveEditor->GetTreeSelectionState(InTreeItem) == ECurveEditorTreeSelectionState::Explicit;
85 Объявляет — FCurveEditorTreeItem* Item = CurveEditor->FindTreeItem(InTreeItem);
86 Если (ensureMsgf(Item != nullptr, TEXT("Can't find curve editor tree item. Ignoring unpinning request.")))
88   Перебор — for (FCurveModelID CurveID : Item->GetCurves())
90     Если (bIsSelected)
92       Вызывает CurveEditor->UnpinCurve(CurveID)
94     Иначе
96       Вызывает Item->DestroyCurves(CurveEditor)
100   Вызывает OutUnpinnedItems.Add(InTreeItem)
101   Перебор — for (FCurveEditorTreeItemID Child : Item->GetChildren())
103     Вызывает UnpinRecursive(Child, CurveEditor, OutUnpinnedItems)
```

<a id="sym-1021641"></a>

## SCurveEditorTreePin::IsPinnedRecursive

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreePin.cpp, строка 108 · function

```
bool SCurveEditorTreePin::IsPinnedRecursive(FCurveEditorTreeItemID InTreeItem,FCurveEditor * CurveEditor) const
```

AST · строки 108–128

```
110 Объявляет — const FCurveEditorTreeItem* Item = CurveEditor->FindTreeItem(InTreeItem);
111 Если (!Item)
113   Возвращает false
116 Объявляет — TArrayView<const FCurveModelID> Curves = Item->GetCurves();
117 Объявляет — TArrayView<const FCurveEditorTreeItemID> Children = Item->GetChildren();
119 Объявляет — const bool bAllChildren = Algo::AllOf(Children, [this, CurveEditor](FCurveEditorTreeItemID In){ return this->IsPinnedRecursive(In, CurveEditor); });
121 Если (Curves.Num() == 0)
123   Возвращает Children.Num() > 0 && bAllChildren
126 Объявляет — const bool bAllCurves = Algo::AllOf(Curves, [CurveEditor](FCurveModelID In) { return CurveEditor->IsCurvePinned(In); });
127 Возвращает bAllCurves && bAllChildren
```

<a id="sym-1021642"></a>

## SCurveEditorTreePin::IsPinnedRecursive::__anon0fb0c1260102

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreePin.cpp, строка 119 · function

```
SCurveEditorTreePin::IsPinnedRecursive::__anon0fb0c1260102(FCurveEditorTreeItemID In)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this, CurveEditor]
119 Возвращает this->IsPinnedRecursive(In, CurveEditor)
```

<a id="sym-1021643"></a>

## SCurveEditorTreePin::IsPinnedRecursive::__anon0fb0c1260202

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreePin.cpp, строка 126 · function

```
SCurveEditorTreePin::IsPinnedRecursive::__anon0fb0c1260202(FCurveModelID In)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [CurveEditor]
126 Возвращает CurveEditor->IsCurvePinned(In)
```

<a id="sym-1021644"></a>

## SCurveEditorTreePin::GetPinVisibility

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreePin.cpp, строка 130 · function

```
EVisibility SCurveEditorTreePin::GetPinVisibility() const
```

AST · строки 130–145

```
132 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
133 Объявляет — TSharedPtr<ITableRow> Row = WeakTableRow.Pin();
134 Объявляет — TSharedPtr<SWidget> RowWidget = Row ? TSharedPtr<SWidget>(Row->AsWidget()) : nullptr;
136 Если (RowWidget && RowWidget->IsHovered())
138   Возвращает EVisibility::Visible
140 Иначе
140   Если (CurveEditor && IsPinnedRecursive(TreeItemID, CurveEditor.Get()))
142     Возвращает EVisibility::Visible
144 Возвращает EVisibility::Collapsed
```

<a id="sym-1021645"></a>

## SCurveEditorTreePin::GetPinBrush

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreePin.cpp, строка 147 · function

```
const FSlateBrush * SCurveEditorTreePin::GetPinBrush() const
```

AST · строки 147–159

```
149 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
150 Если (CurveEditor)
152   Если (IsPinnedRecursive(TreeItemID, CurveEditor.Get()))
154     Возвращает FAppStyle::GetBrush("GenericCurveEditor.Pin_Active")
158 Возвращает FAppStyle::GetBrush("GenericCurveEditor.Pin_Inactive")
```

<a id="sym-1021646"></a>

## SCurveEditorTreeSelect::Construct

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeSelect.cpp, строка 27 · function

```
void SCurveEditorTreeSelect::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & InTableRow)
```

AST · строки 27–45

```
29 Записывает в WeakCurveEditor значение InCurveEditor
30 Записывает в WeakTableRow значение InTableRow
31 Записывает в TreeItemID значение InTreeItemID
33 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("SelectAll", "Select all keys")) .Visibility(this, &SCurveEditorTreeSelect::GetSelectVisibility) .OnClicked(this, &SCurveEditorTreeSelect::SelectAll) [ SNew(SImage) .Image(this, &SCurveEditorTreeSelect::GetSelectBrush) ] ]
```

<a id="sym-1021647"></a>

## SCurveEditorTreeSelect::SelectAll

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeSelect.cpp, строка 47 · function

```
FReply SCurveEditorTreeSelect::SelectAll()
```

AST · строки 47–89

```
49 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
50 Если (!CurveEditor)
52   Возвращает FReply::Handled()
55 Объявляет — FCurveEditorTreeItem* Item = CurveEditor->FindTreeItem(TreeItemID);
56 Если (!Item)
58   Возвращает FReply::Handled()
61 Объявляет — const bool bIsShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
62 Объявляет — const bool bIsControlDown = FSlateApplication::Get().GetModifierKeys().IsControlDown();
64 Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(CurveEditor, LOCTEXT("Tree.SelectAll", "Select all"));
65 Если (!bIsShiftDown && !bIsControlDown)
67   Вызывает CurveEditor->GetSelection().Clear()
70 Перебор — for (FCurveModelID CurveID : Item->GetCurves())
72   Объявляет — FCurveModel* CurveModel = CurveEditor.Get()->FindCurve(CurveID);
73   Если (CurveModel)
75     Объявляет — const TArray<FKeyHandle> KeyHandles = CurveModel->GetAllKeys();
77     Если (bIsControlDown)
79       Вызывает CurveEditor.Get()->GetSelection().Toggle(CurveID, ECurvePointType::Key, KeyHandles)
81     Иначе
83       Вызывает CurveEditor.Get()->GetSelection().Add(CurveID, ECurvePointType::Key, KeyHandles)
88 Возвращает FReply::Handled()
```

<a id="sym-1021648"></a>

## SCurveEditorTreeSelect::GetSelectVisibility

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeSelect.cpp, строка 92 · function

```
EVisibility SCurveEditorTreeSelect::GetSelectVisibility() const
```

AST · строки 92–115

```
94 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
95 Если (!CurveEditor)
97   Возвращает EVisibility::Collapsed
100 Объявляет — FCurveEditorTreeItem* Item = CurveEditor->FindTreeItem(TreeItemID);
101 Если (!Item)
103   Возвращает EVisibility::Collapsed
106 Перебор — for (FCurveModelID CurveID : Item->GetCurves())
108   Если (CurveEditor.Get()->GetSelection().GetAll().Contains(CurveID))
110     Возвращает EVisibility::Visible
114 Возвращает EVisibility::Collapsed
```

<a id="sym-1021649"></a>

## SCurveEditorTreeSelect::GetSelectBrush

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeSelect.cpp, строка 117 · function

```
const FSlateBrush * SCurveEditorTreeSelect::GetSelectBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "GenericCurveEditor.Select". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает FAppStyle::GetBrush("GenericCurveEditor.Select")
```

<a id="sym-1021650"></a>

## SCurveEditorTreeTextFilter::Construct

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeTextFilter.cpp, строка 19 · function

```
void SCurveEditorTreeTextFilter::Construct(const FArguments & InArgs,TSharedPtr<FCurveEditor> CurveEditor)
```

AST · строки 19–25

```
21 Записывает в WeakCurveEditor значение CurveEditor
23 Вызывает CreateSearchBox()
24 Вызывает CurveEditor->GetTree()->Events.OnFiltersChanged.AddSP(this, &SCurveEditorTreeTextFilter::OnTreeFilterListChanged)
```

<a id="sym-1021651"></a>

## SCurveEditorTreeTextFilter::CreateSearchBox

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeTextFilter.cpp, строка 27 · function

```
void SCurveEditorTreeTextFilter::CreateSearchBox()
```

AST · строки 27–35

```
29 Операция — ChildSlot [ SAssignNew(SearchBox, SSearchBox) .HintText(NSLOCTEXT("CurveEditor", "TextFilterHint", "Filter")) .OnTextChanged(this, &SCurveEditorTreeTextFilter::OnFilterTextChanged) ]
```

<a id="sym-1021652"></a>

## SCurveEditorTreeTextFilter::OnTreeFilterListChanged

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeTextFilter.cpp, строка 37 · function

```
void SCurveEditorTreeTextFilter::OnTreeFilterListChanged()
```

AST · строки 37–47

```
39 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
40 Если (CurveEditor && CurveEditor->GetTree()->FindFilterByType(ECurveEditorTreeFilterType::Text) == nullptr)
44   Записывает в Filter значение nullptr
45   Вызывает CreateSearchBox()
```

<a id="sym-1021653"></a>

## SCurveEditorTreeTextFilter::OnFilterTextChanged

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeTextFilter.cpp, строка 49 · function

```
void SCurveEditorTreeTextFilter::OnFilterTextChanged(const FText & FilterText)
```

AST · строки 49–77

```
51 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
52 Если (CurveEditor)
55   Вызывает CurveEditor->GetTree()->Events.OnFiltersChanged.RemoveAll(this)
57   Если (!Filter)
59     Записывает в Filter значение MakeShared<FCurveEditorTreeTextFilter>()
62   Вызывает Filter->AssignFromText(FilterText.ToString())
64   Если (!Filter->IsEmpty())
66     Записывает в Filter->InputText значение FilterText
67     Вызывает CurveEditor->GetTree()->AddFilter(Filter)
69   Иначе
71     Вызывает CurveEditor->GetTree()->RemoveFilter(Filter)
75   Вызывает CurveEditor->GetTree()->Events.OnFiltersChanged.AddSP(this, &SCurveEditorTreeTextFilter::OnTreeFilterListChanged)
```

<a id="sym-1021654"></a>

## SCurveEditorTreeTextFilter::OnFocusReceived

Source/Editor/CurveEditor/Private/Tree/SCurveEditorTreeTextFilter.cpp, строка 79 · function

```
FReply SCurveEditorTreeTextFilter::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 79–87

```
81 Если (SearchBox)
83   Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, InFocusEvent.GetCause())
86 Возвращает FReply::Handled()
```

<a id="sym-1021655"></a>

## SCurveEditorViewAbsolute::Construct

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewAbsolute.cpp, строка 19 · function

```
void SCurveEditorViewAbsolute::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 19–33

```
21 Вызывает SInteractiveCurveEditorView::Construct(InArgs, InCurveEditor)
23 Операция — ChildSlot .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(FMargin(0.f, CurveViewConstants::CurveLabelOffsetY, CurveViewConstants::CurveLabelOffsetX, 0.f)) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(this, &SCurveEditorViewAbsolute::GetCurveCaptionColor) .Text(this, &SCurveEditorViewAbsolute::GetCurveCaption) ]
```

<a id="sym-1021656"></a>

## SCurveEditorViewNormalized::Construct

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 41 · function

```
void SCurveEditorViewNormalized::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 41–59

```
43 Записывает в bAllowModelViewTransforms значение false
44 Записывает в OutputMin значение -0.1
45 Записывает в OutputMax значение 1.1
47 Вызывает SInteractiveCurveEditorView::Construct(InArgs, InCurveEditor)
49 Операция — ChildSlot .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(FMargin(0.f, CurveViewConstants::CurveLabelOffsetY, CurveViewConstants::CurveLabelOffsetX, 0.f)) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(this, &SCurveEditorViewNormalized::GetCurveCaptionColor) .Text(this, &SCurveEditorViewNormalized::GetCurveCaption) ]
```

<a id="sym-1021657"></a>

## CalculateViewToCurveTransform

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 61 · function

```
FTransform2d CalculateViewToCurveTransform(const double InCurveOutputMin,const double InCurveOutputMax)
```

AST · строки 61–72

```
63 Объявляет — const double Scale = (InCurveOutputMax - InCurveOutputMin);
64 Если (Scale > KINDA_SMALL_NUMBER)
66   Возвращает FTransform2d(FScale2d(1.0, Scale), FVector2d(0.0, InCurveOutputMin))
68 Иначе
70   Возвращает FTransform2d(FVector2d(0.f, InCurveOutputMin - 0.5))
```

<a id="sym-1021658"></a>

## SCurveEditorViewNormalized::DrawBufferedCurves

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 74 · function

```
void SCurveEditorViewNormalized::DrawBufferedCurves(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

AST · строки 74–134

```
76 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
77 Если (!CurveEditor)
79   Завершает вызов без значения
82 Если (!CurveEditor->GetSettings()->GetShowBufferedCurves())
84   Завершает вызов без значения
87 Объявляет — const float BufferedCurveThickness = 1.f;
88 Объявляет — const bool bAntiAliasCurves = true;
89 Объявляет — const FLinearColor CurveColor = CurveViewConstants::BufferedCurveColor;
90 Объявляет — const int32 CurveLayerId = BaseLayerId + CurveViewConstants::ELayerOffset::Curves;
92 Объявляет — const double ValuePerPixel = 1.0 / AllottedGeometry.GetLocalSize().Y;
93 Объявляет — const double ValueSpacePadding = NormalizedPadding * ValuePerPixel;
96 Объявляет — const TArray<TUniquePtr<IBufferedCurveModel>>& BufferedCurves = CurveEditor->GetBufferedCurves();
97 Перебор — for (const TUniquePtr<IBufferedCurveModel>& BufferedCurve : BufferedCurves)
99   Если (!CurveEditor->IsActiveBufferedCurve(BufferedCurve))
101     Переходит к следующей итерации — continue;
104   Объявляет — FTransform2d ViewToBufferedCurveTransform;
105   Объявляет — double CurveOutputMin = BufferedCurve->GetValueMin(), CurveOutputMax = BufferedCurve->GetValueMax();
107   Записывает в ViewToBufferedCurveTransform значение CalculateViewToCurveTransform(CurveOutputMin, CurveOutputMax)
109   Объявляет — TArray<TTuple<double, double>> CurveSpaceInterpolatingPoints;
110   Объявляет — FCurveEditorScreenSpace CurveSpace = GetViewSpace().ToCurveSpace(ViewToBufferedCurveTransform);
112   Вызывает BufferedCurve->DrawCurve(*CurveEditor, CurveSpace, CurveSpaceInterpolatingPoints)
114   Объявляет — TArray<FVector2D> ScreenSpaceInterpolatingPoints;
115   Перебор — for (TTuple<double, double> Point : CurveSpaceInterpolatingPoints)
117     Вызывает ScreenSpaceInterpolatingPoints.Add(FVector2D( CurveSpace.SecondsToScreen(Point.Get<0>()), CurveSpace.ValueToScreen(Point.Get<1>()) ))
123   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, CurveLayerId, AllottedGeometry.ToPaintGeometry(), ScreenSpaceInterpolatingPoints, DrawEffects, CurveColor, bAntiAliasCurves, BufferedCurveThickness )
```

<a id="sym-1021659"></a>

## SCurveEditorViewNormalized::PaintView

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 136 · function

```
void SCurveEditorViewNormalized::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 136–149

```
138 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
139 Если (CurveEditor)
141   Объявляет — const ESlateDrawEffect DrawEffects = ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
143   Вызывает DrawBackground(AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
144   Вызывает DrawGridLines(CurveEditor.ToSharedRef(), AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
145   Вызывает DrawBufferedCurves(AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, DrawEffects)
146   Вызывает DrawCurves(CurveEditor.ToSharedRef(), AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, InWidgetStyle, DrawEffects)
147   Вызывает DrawValueIndicatorLines(CurveEditor.ToSharedRef(), AllottedGeometry, OutDrawElements, BaseLayerId)
```

<a id="sym-1021660"></a>

## SCurveEditorViewNormalized::FrameVertical

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 151 · function

```
void SCurveEditorViewNormalized::FrameVertical(double InOutputMin,double InOutputMax,FCurveEditorViewAxisID AxisID)
```

AST · строки 151–177

```
153 Если (!bFixedOutputBounds && InOutputMin < InOutputMax)
155   Объявляет — double OutputPadding = 0.1;
156   Если (TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor())
158     Объявляет — const double PanelHeight = GetViewSpace().GetPhysicalHeight();
159     Записывает в OutputPadding значение PanelHeight != 0.0 ? FMath::Min((double)CurveEditor->GetSettings()->GetFrameOutputPadding() / PanelHeight, 0.5) : 0.1
162   Объявляет — const double NormalizedMin = -OutputPadding;
163   Объявляет — const double NormalizedMax = 1.0 + OutputPadding;
165   Если (AxisID)
167     Объявляет — FAxisInfo& AxisInfo = GetVerticalAxisInfo(AxisID);
168     Записывает в AxisInfo.Min значение NormalizedMin
169     Записывает в AxisInfo.Max значение NormalizedMax
171   Иначе
173     Записывает в OutputMin значение NormalizedMin
174     Записывает в OutputMax значение NormalizedMax
```

<a id="sym-1021661"></a>

## SCurveEditorViewNormalized::OnCurveListChanged

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 179 · function

```
void SCurveEditorViewNormalized::OnCurveListChanged()
```

AST · строки 179–203

```
182 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
183 Если (CurveEditor.IsValid())
185   Объявляет — const TSharedRef<FCurveEditor> CurveEditorRef = CurveEditor.ToSharedRef();
186   Перебор — for (TPair<FCurveModelID, FCurveInfo>& Entry : CurveInfoByID)
188     Если (!InitializedCurves.Contains(Entry.Key))
190       Вызывает RecomputeViewToCurveTransform(CurveEditorRef, Entry.Key, Entry.Value)
191       Вызывает InitializedCurves.Add(Entry.Key)
196 Цикл — for (auto It = InitializedCurves.CreateIterator(); It; ++It)
198   Если (!CurveInfoByID.Contains(*It))
200     Вызывает It.RemoveCurrent()
```

<a id="sym-1021662"></a>

## SCurveEditorViewNormalized::PostUndo

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 205 · function

```
void SCurveEditorViewNormalized::PostUndo(bool bSuccess)
```

Передаёт управление OnCurveListChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает OnCurveListChanged()
```

<a id="sym-1021663"></a>

## SCurveEditorViewNormalized::PostRedo

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 210 · function

```
void SCurveEditorViewNormalized::PostRedo(bool bSuccess)
```

Передаёт управление OnCurveListChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает OnCurveListChanged()
```

<a id="sym-1021664"></a>

## SCurveEditorViewNormalized::UpdateViewToTransformCurves

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 215 · function

```
void SCurveEditorViewNormalized::UpdateViewToTransformCurves(double InputMin,double InputMax)
```

AST · строки 215–228

```
217 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
218 Если (!CurveEditor)
220   Завершает вызов без значения
223 Объявляет — const TSharedRef<FCurveEditor> CurveEditorRef = CurveEditor.ToSharedRef();
224 Перебор — for (TPair<FCurveModelID, FCurveInfo>& Entry : CurveInfoByID)
226   Вызывает RecomputeViewToCurveTransform(CurveEditorRef, Entry.Key, Entry.Value)
```

<a id="sym-1021665"></a>

## SCurveEditorViewNormalized::RecomputeViewToCurveTransform

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 230 · function

```
void SCurveEditorViewNormalized::RecomputeViewToCurveTransform(const TSharedRef<FCurveEditor> & CurveEditor,FCurveModelID CurveID,FCurveInfo & CurveInfo)
```

AST · строки 230–248

```
232 Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(CurveID);
233 Если (!ensureAlways(Curve))
235   Завершает вызов без значения
239 Объявляет — double MinTime, MaxTime;
240 Вызывает Curve->GetTimeRange(MinTime, MaxTime)
242 Вызывает ClampToTimeController(MinTime, MaxTime)
244 Объявляет — double CurveOutputMin = 0, CurveOutputMax = 1;
245 Вызывает Curve->GetValueRange(MinTime, MaxTime, CurveOutputMin, CurveOutputMax)
247 Записывает в CurveInfo.ViewToCurveTransform значение CalculateViewToCurveTransform(CurveOutputMin, CurveOutputMax)
```

<a id="sym-1021666"></a>

## SCurveEditorViewNormalized::Tick

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 251 · function

```
void SCurveEditorViewNormalized::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 251–260

```
253 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
254 Если (CurveEditor.IsValid() && !CurveEditor->AreBoundTransformUpdatesSuppressed())
256   Вызывает InternalUpdateViewToTransformCurves()
259 Вызывает SInteractiveCurveEditorView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1021667"></a>

## SCurveEditorViewNormalized::OnMouseButtonUp

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 262 · function

```
FReply SCurveEditorViewNormalized::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 262–267

```
264 Вызывает InternalUpdateViewToTransformCurves()
266 Возвращает SInteractiveCurveEditorView::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1021668"></a>

## SCurveEditorViewNormalized::InternalUpdateViewToTransformCurves

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 269 · function

```
void SCurveEditorViewNormalized::InternalUpdateViewToTransformCurves()
```

AST · строки 269–279

```
271 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
272 Если (CurveEditor.IsValid())
274   Объявляет — double InputMin = 0.0;
275   Объявляет — double InputMax = 1.0;
276   Вызывает GetInputBounds(InputMin, InputMax)
277   Вызывает UpdateViewToTransformCurves(InputMin, InputMax)
```

<a id="sym-1021669"></a>

## SCurveEditorViewNormalized::ClampToTimeController

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewNormalized.cpp, строка 281 · function

```
void SCurveEditorViewNormalized::ClampToTimeController(double & OutMin,double & OutMax) const
```

AST · строки 281–301

```
283 Объявляет — const TSharedPtr<ITimeSliderController> TimeController = GetCurveEditor()->GetTimeSliderController();
284 Если (!TimeController)
286   Завершает вызов без значения
289 Объявляет — const FFrameRate TickResolution = TimeController->GetTickResolution();
290 Объявляет — const TRange<FFrameNumber> Range = TimeController->GetPlayRange();
291 Если (Range.HasLowerBound())
293   Объявляет — const double Seconds = TickResolution.AsSeconds(Range.GetLowerBoundValue().Value);
294   Записывает в OutMin значение FMath::Max(OutMin, Seconds)
296 Если (Range.HasUpperBound())
298   Объявляет — const double Seconds = TickResolution.AsSeconds(Range.GetUpperBoundValue().Value);
299   Записывает в OutMax значение FMath::Min(OutMax, Seconds)
```

<a id="sym-1021670"></a>

## SCurveEditorViewStacked::Construct

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 40 · function

```
void SCurveEditorViewStacked::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 40–51

```
42 Записывает в bFixedOutputBounds значение true
43 Записывает в bAllowModelViewTransforms значение false
44 Записывает в OutputMin значение 0.0
45 Записывает в OutputMax значение 1.0
47 Записывает в StackedHeight значение 150.0f
48 Записывает в StackedPadding значение 10.0f
50 Вызывает SInteractiveCurveEditorView::Construct(InArgs, InCurveEditor)
```

<a id="sym-1021671"></a>

## SCurveEditorViewStacked::ComputeDesiredSize

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 53 · function

```
FVector2D SCurveEditorViewStacked::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 53–56

```
55 Возвращает FVector2D(100.f, StackedHeight*CurveInfoByID.Num() + StackedPadding*(CurveInfoByID.Num()+1))
```

<a id="sym-1021672"></a>

## SCurveEditorViewStacked::GetGridLinesY

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 58 · function

```
void SCurveEditorViewStacked::GetGridLinesY(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

AST · строки 58–105

```
60 Объявляет — FCurveEditorScreenSpace ViewSpace = GetViewSpace();
62 Объявляет — const double ValuePerPixel = 1.0 / StackedHeight;
63 Объявляет — const double ValueSpacePadding = StackedPadding * ValuePerPixel;
65 Объявляет — const TOptional<float> GridLineSpacing = CurveEditor->GetGridSpacing();
67 Если (!GridLineSpacing)
69   Цикл — for (int32 Index = 0; Index < CurveInfoByID.Num(); ++Index)
71     Объявляет — double Padding = (Index + 1)*ValueSpacePadding;
72     Объявляет — double LowerValue = Index + Padding;
75     Вызывает MajorGridLines.Add(ViewSpace.ValueToScreen(LowerValue))
77     Вызывает MajorGridLines.Add(ViewSpace.ValueToScreen(LowerValue + 0.5))
79     Вызывает MajorGridLines.Add(ViewSpace.ValueToScreen(LowerValue + 1.0))
81     Вызывает MinorGridLines.Add(ViewSpace.ValueToScreen(LowerValue + 0.25))
82     Вызывает MinorGridLines.Add(ViewSpace.ValueToScreen(LowerValue + 0.75))
85 Иначе
87   Объявляет — TArray<FCurveModelID> CurveIDs;
88   Вызывает CurveInfoByID.GetKeys(CurveIDs)
89   Цикл — for (auto It = CurveInfoByID.CreateConstIterator(); It; ++It)
91     Объявляет — const int32 Index = CurveInfoByID.Num() - It->Value.CurveIndex - 1;
93     Объявляет — double Padding = (Index + 1)*ValueSpacePadding;
94     Объявляет — double LowerValue = Index + Padding;
96     Объявляет — double ViewSpaceMax = GetViewSpace().ValueToScreen(LowerValue);
97     Объявляет — double ViewSpaceMin = GetViewSpace().ValueToScreen(LowerValue + 1.0);
99     Объявляет — FCurveEditorScreenSpace CurveSpace = GetCurveSpace(CurveIDs[Index]);
100     Объявляет — TArray<float> TempMajorGridLines, TempMinorGridLines;
101     Вызывает CurveEditor::ConstructFixedYGridLines(CurveSpace, 4, GridLineSpacing.GetValue(), MajorGridLines, MinorGridLines, CurveEditor->GetGridLineLabelFormatYAttribute().Get(), MajorGridLabels, CurveSpace.ScreenToValue(ViewSpaceMax), CurveSpace.ScreenToValue(ViewSpaceMin))
```

<a id="sym-1021673"></a>

## SCurveEditorViewStacked::PaintView

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 107 · function

```
void SCurveEditorViewStacked::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 107–121

```
109 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
110 Если (CurveEditor)
112   Объявляет — const ESlateDrawEffect DrawEffects = ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
114   Вызывает DrawBackground(AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
115   Вызывает DrawViewGrids(AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, DrawEffects)
116   Вызывает DrawLabels(AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, DrawEffects)
117   Вызывает DrawBufferedCurves(AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, DrawEffects)
118   Вызывает DrawCurves(CurveEditor.ToSharedRef(), AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, InWidgetStyle, DrawEffects)
119   Вызывает DrawValueIndicatorLines(CurveEditor.ToSharedRef(), AllottedGeometry, OutDrawElements, BaseLayerId)
```

<a id="sym-1021674"></a>

## SCurveEditorViewStacked::DrawViewGrids

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 123 · function

```
void SCurveEditorViewStacked::DrawViewGrids(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

AST · строки 123–239

```
125 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
126 Если (!CurveEditor)
128   Завершает вызов без значения
131 Объявляет — const int32 GridLineLayerId = BaseLayerId + CurveViewConstants::ELayerOffset::GridLines;
134 Объявляет — const float Width = AllottedGeometry.GetLocalSize().X;
135 Объявляет — const float Height = AllottedGeometry.GetLocalSize().Y;
136 Объявляет — const FLinearColor MajorGridColor = CurveEditor->GetPanel()->GetGridLineTint();
137 Объявляет — const FLinearColor MinorGridColor = MajorGridColor.CopyWithNewOpacity(MajorGridColor.A * .5f);
138 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
139 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
141 Объявляет — TArray<float> MajorGridLines, MinorGridLines;
142 Объявляет — TArray<FText> MajorGridLabels;
144 Вызывает GetGridLinesX(CurveEditor.ToSharedRef(), MajorGridLines, MinorGridLines, &MajorGridLabels)
148 Объявляет — TArray<FVector2D> LinePoints;
149 Вызывает LinePoints.Add(FVector2D(0.f, 0.f))
150 Вызывает LinePoints.Add(FVector2D(0.f, 0.f))
152 Объявляет — const double ValuePerPixel = 1.0 / StackedHeight;
153 Объявляет — const double ValueSpacePadding = StackedPadding * ValuePerPixel;
155 Объявляет — FCurveEditorScreenSpace ViewSpace = GetViewSpace();
156 Цикл — for (auto It = CurveInfoByID.CreateConstIterator(); It; ++It)
158   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(It.Key());
159   Если (!ensureAlways(Curve))
161     Переходит к следующей итерации — continue;
164   Объявляет — const int32 Index = CurveInfoByID.Num() - It->Value.CurveIndex - 1;
165   Объявляет — double Padding = (Index + 1)*ValueSpacePadding;
166   Объявляет — double LowerValue = Index + Padding;
168   Объявляет — double PixelBottom = ViewSpace.ValueToScreen(LowerValue);
169   Объявляет — double PixelTop = ViewSpace.ValueToScreen(LowerValue + 1.0);
170   Если (!FSlateRect::DoRectanglesIntersect(MyCullingRect, TransformRect(AllottedGeometry.GetAccumulatedLayoutTransform(), FSlateRect(0, PixelTop, Width, PixelBottom))))
172     Переходит к следующей итерации — continue;
177   Объявляет — FLinearColor CurveColorTint = Curve->GetColor().CopyWithNewOpacity(0.05f);
178   Объявляет — const FPaintGeometry BoxGeometry = AllottedGeometry.ToPaintGeometry( FVector2D(Width, StackedHeight), FSlateLayoutTransform(FVector2D(0.f, PixelTop)) );
183   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, GridLineLayerId + 1, BoxGeometry, WhiteBrush, DrawEffects, CurveColorTint)
188   Объявляет — TArray<float> MajorGridLinesH, MinorGridLinesH;
189   Вызывает GetGridLinesY(CurveEditor.ToSharedRef(), MajorGridLinesH, MinorGridLinesH)
191   Записывает в LinePoints[0].X значение 0.0
192   Записывает в LinePoints[1].X значение Width
195   Перебор — for (float GridLineVal : MajorGridLinesH)
197     Записывает в LinePoints[0].Y значение LinePoints[1].Y = GridLineVal
198     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, GridLineLayerId, PaintGeometry, LinePoints, DrawEffects, MajorGridColor, false)
202   Перебор — for (float GridLineVal : MinorGridLinesH)
204     Записывает в LinePoints[0].Y значение LinePoints[1].Y = GridLineVal
205     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, GridLineLayerId, PaintGeometry, LinePoints, DrawEffects, MinorGridColor, false)
211   Объявляет — const float RoundedWidth = FMath::RoundToFloat(Width);
213   Записывает в LinePoints[0].Y значение PixelTop
214   Записывает в LinePoints[1].Y значение PixelBottom
217   Перебор — for (float VerticalLine : MajorGridLines)
219     Записывает в VerticalLine значение FMath::RoundToFloat(VerticalLine)
220     Если (VerticalLine >= 0 || VerticalLine <= RoundedWidth)
222       Записывает в LinePoints[0].X значение LinePoints[1].X = VerticalLine
223       Вызывает FSlateDrawElement::MakeLines(OutDrawElements, GridLineLayerId, PaintGeometry, LinePoints, DrawEffects, MajorGridColor, false)
228   Перебор — for (float VerticalLine : MinorGridLines)
230     Записывает в VerticalLine значение FMath::RoundToFloat(VerticalLine)
231     Если (VerticalLine >= 0 || VerticalLine <= RoundedWidth)
233       Записывает в LinePoints[0].X значение LinePoints[1].X = VerticalLine
234       Вызывает FSlateDrawElement::MakeLines(OutDrawElements, GridLineLayerId, PaintGeometry, LinePoints, DrawEffects, MinorGridColor, false)
```

<a id="sym-1021675"></a>

## SCurveEditorViewStacked::DrawLabels

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 241 · function

```
void SCurveEditorViewStacked::DrawLabels(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

AST · строки 241–289

```
243 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
244 Если (!CurveEditor)
246   Завершает вызов без значения
249 Объявляет — const int32 LabelLayerId = BaseLayerId + CurveViewConstants::ELayerOffset::Labels;
251 Объявляет — const double ValuePerPixel = 1.0 / StackedHeight;
252 Объявляет — const double ValueSpacePadding = StackedPadding * ValuePerPixel;
254 Объявляет — const FSlateFontInfo FontInfo = FAppStyle::Get().GetFontStyle("NormalFont");
255 Объявляет — const FVector2D LocalSize = AllottedGeometry.GetLocalSize();
256 Объявляет — const FCurveEditorScreenSpaceV ViewSpace = GetViewSpace();
259 Цикл — for (auto It = CurveInfoByID.CreateConstIterator(); It; ++It)
261   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(It.Key());
262   Если (!ensureAlways(Curve))
264     Переходит к следующей итерации — continue;
267   Объявляет — const int32 CurveIndexFromBottom = CurveInfoByID.Num() - It->Value.CurveIndex - 1;
268   Объявляет — const double PaddingToBottomOfView = (CurveIndexFromBottom + 1)*ValueSpacePadding;
270   Объявляет — const double PixelBottom = ViewSpace.ValueToScreen(CurveIndexFromBottom + PaddingToBottomOfView);
271   Объявляет — const double PixelTop = ViewSpace.ValueToScreen(CurveIndexFromBottom + PaddingToBottomOfView + 1.0);
273   Если (!FSlateRect::DoRectanglesIntersect(MyCullingRect, TransformRect(AllottedGeometry.GetAccumulatedLayoutTransform(), FSlateRect(0, PixelTop, LocalSize.X, PixelBottom))))
275     Переходит к следующей итерации — continue;
278   Объявляет — const FText Label = Curve->GetLongDisplayName();
280   Объявляет — const FVector2D Position(CurveViewConstants::CurveLabelOffsetX, PixelTop + CurveViewConstants::CurveLabelOffsetY);
282   Объявляет — const FPaintGeometry LabelGeometry = AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(Position));
283   Объявляет — const FPaintGeometry LabelDropshadowGeometry = AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(Position + FVector2D(2, 2)));
286   Вызывает FSlateDrawElement::MakeText(OutDrawElements, LabelLayerId, LabelDropshadowGeometry, Label, FontInfo, DrawEffects, FLinearColor::Black.CopyWithNewOpacity(0.80f))
287   Вызывает FSlateDrawElement::MakeText(OutDrawElements, LabelLayerId+1, LabelGeometry, Label, FontInfo, DrawEffects, Curve->GetColor())
```

<a id="sym-1021676"></a>

## CalculateViewToCurveTransform

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 291 · function

```
FTransform2d CalculateViewToCurveTransform(const double InCurveOutputMin,double const InCurveOutputMax,const double InValueOffset)
```

AST · строки 291–301

```
293 Если ((InCurveOutputMax - InCurveOutputMin) > KINDA_SMALL_NUMBER)
295   Возвращает Concatenate(FVector2d(0.f, InValueOffset), Concatenate(FScale2d(1.f, (InCurveOutputMax - InCurveOutputMin)), FVector2d(0.f, InCurveOutputMin)))
297 Иначе
299   Возвращает Concatenate(FVector2d(0.f, InValueOffset - 0.5), FVector2d(0.f, InCurveOutputMin))
```

<a id="sym-1021677"></a>

## SCurveEditorViewStacked::DrawBufferedCurves

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 303 · function

```
void SCurveEditorViewStacked::DrawBufferedCurves(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

AST · строки 303–381

```
305 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
306 Если (!CurveEditor)
308   Завершает вызов без значения
311 Если (!CurveEditor->GetSettings()->GetShowBufferedCurves())
313   Завершает вызов без значения
316 Объявляет — const TArray<TUniquePtr<IBufferedCurveModel>>& BufferedCurves = CurveEditor->GetBufferedCurves();
318 Объявляет — const float BufferedCurveThickness = 1.f;
319 Объявляет — const bool bAntiAliasCurves = true;
320 Объявляет — const FLinearColor CurveColor = CurveViewConstants::BufferedCurveColor;
321 Объявляет — const int32 CurveLayerId = BaseLayerId + CurveViewConstants::ELayerOffset::Curves;
323 Объявляет — const double ValuePerPixel = 1.0 / StackedHeight;
324 Объявляет — const double ValueSpacePadding = StackedPadding * ValuePerPixel;
328 Цикл — for (auto It = CurveInfoByID.CreateConstIterator(); It; ++It)
330   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(It.Key());
331   Если (!ensureAlways(Curve))
333     Переходит к следующей итерации — continue;
336   Объявляет — FTransform2d ViewToBufferedCurveTransform;
338   Объявляет — const int32 CurveIndexFromBottom = CurveInfoByID.Num() - It->Value.CurveIndex - 1;
339   Объявляет — const double PaddingToBottomOfView = (CurveIndexFromBottom + 1)*ValueSpacePadding;
340   Объявляет — const double ValueOffset = -CurveIndexFromBottom - PaddingToBottomOfView;
343   Перебор — for (const TUniquePtr<IBufferedCurveModel>& BufferedCurve : BufferedCurves)
345     Если (!CurveEditor->IsActiveBufferedCurve(BufferedCurve))
347       Переходит к следующей итерации — continue;
350     Объявляет — double CurveOutputMin = BufferedCurve->GetValueMin(), CurveOutputMax = BufferedCurve->GetValueMax();
352     Записывает в ViewToBufferedCurveTransform значение CalculateViewToCurveTransform(CurveOutputMin, CurveOutputMax, ValueOffset)
354     Объявляет — TArray<TTuple<double, double>> CurveSpaceInterpolatingPoints;
355     Объявляет — FCurveEditorScreenSpace CurveSpace = GetViewSpace().ToCurveSpace(ViewToBufferedCurveTransform);
357     Вызывает BufferedCurve->DrawCurve(*CurveEditor, CurveSpace, CurveSpaceInterpolatingPoints)
359     Объявляет — TArray<FVector2D> ScreenSpaceInterpolatingPoints;
360     Перебор — for (TTuple<double, double> Point : CurveSpaceInterpolatingPoints)
362       Вызывает ScreenSpaceInterpolatingPoints.Add(FVector2D( CurveSpace.SecondsToScreen(Point.Get<0>()), CurveSpace.ValueToScreen(Point.Get<1>()) ))
368     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, CurveLayerId, AllottedGeometry.ToPaintGeometry(), ScreenSpaceInterpolatingPoints, DrawEffects, CurveColor, bAntiAliasCurves, BufferedCurveThickness )
```

<a id="sym-1021678"></a>

## SCurveEditorViewStacked::UpdateViewToTransformCurves

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 383 · function

```
void SCurveEditorViewStacked::UpdateViewToTransformCurves(double InputMin,double InputMax)
```

AST · строки 383–412

```
385 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
386 Если (!CurveEditor)
388   Завершает вызов без значения
390 Объявляет — double ValuePerPixel = 1.0 / StackedHeight;
391 Объявляет — double ValueSpacePadding = StackedPadding * ValuePerPixel;
393 Цикл — for (auto It = CurveInfoByID.CreateIterator(); It; ++It)
395   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(It.Key());
396   Если (!ensureAlways(Curve))
398     Переходит к следующей итерации — continue;
401   Объявляет — const int32 CurveIndexFromBottom = CurveInfoByID.Num() - It->Value.CurveIndex - 1;
402   Объявляет — const double PaddingToBottomOfView = (CurveIndexFromBottom + 1) * ValueSpacePadding;
403   Объявляет — const double ValueOffset = -CurveIndexFromBottom - PaddingToBottomOfView;
405   Объявляет — double CurveOutputMin = 0, CurveOutputMax = 1;
406   Вызывает Curve->GetValueRange(InputMin, InputMax, CurveOutputMin, CurveOutputMax)
408   Записывает в It->Value.ViewToCurveTransform значение CalculateViewToCurveTransform(CurveOutputMin, CurveOutputMax, ValueOffset)
411 Записывает в OutputMax значение FMath::Max(OutputMin + CurveInfoByID.Num() + ValueSpacePadding * (CurveInfoByID.Num() + 1), 1.0)
```

<a id="sym-1021679"></a>

## SCurveEditorViewStacked::Tick

Source/Editor/CurveEditor/Private/Views/SCurveEditorViewStacked.cpp, строка 415 · function

```
void SCurveEditorViewStacked::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 415–432

```
417 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
418 Если (!CurveEditor)
420   Завершает вызов без значения
423 Если (!CurveEditor->AreBoundTransformUpdatesSuppressed())
426   Объявляет — double InputMin = 0, InputMax = 1;
427   Вызывает GetInputBounds(InputMin, InputMax)
428   Вызывает UpdateViewToTransformCurves(InputMin, InputMax)
431 Вызывает SInteractiveCurveEditorView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1021680"></a>

## SDynamicToolTip::IsEmpty

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 109 · function

```
bool SDynamicToolTip::IsEmpty() const
```

AST · строки 109–109

```
109 Возвращает !bIsEnabled.Get()
```

<a id="sym-1021681"></a>

## SInteractiveCurveEditorView::Construct

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 112 · function

```
void SInteractiveCurveEditorView::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 112–159

```
114 Записывает в FixedHeight значение InArgs._FixedHeight
115 Записывает в BackgroundTint значение InArgs._BackgroundTint
116 Записывает в MaximumCapacity значение InArgs._MaximumCapacity
117 Записывает в bAutoSize значение InArgs._AutoSize
119 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = InCurveEditor.Pin();
120 Вызывает check(CurveEditorPin)
121 Вызывает InitCurveEditorReference(CurveEditorPin.ToSharedRef())
123 Вызывает CurveDrawParamsCache->Invalidate(SharedThis(this))
125 Вызывает CurveEditorPin->OnActiveToolChangedDelegate.AddSP(this, &SInteractiveCurveEditorView::OnCurveEditorToolChanged)
126 Вызывает CurveEditorPin->GetSettings()->OnShowValueIndicatorsChanged().AddSP(this, &SInteractiveCurveEditorView::OnShowValueIndicatorsChanged)
129 Объявляет — TSharedRef<SDynamicToolTip> ToolTipWidget = SNew(SDynamicToolTip) .BorderImage(FCoreStyle::Get().GetBrush("ToolTip.BrightBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SInteractiveCurveEditorView::GetToolTipCurveName) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SInteractiveCurveEditorView::GetToolTipTimeText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SInteractiveCurveEditorView::GetToolTipValueText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] ];
157 Записывает в ToolTipWidget->bIsEnabled значение MakeAttributeSP(this, &SInteractiveCurveEditorView::IsToolTipEnabled)
158 Вызывает SetToolTip(ToolTipWidget)
```

<a id="sym-1021682"></a>

## SInteractiveCurveEditorView::GetCurveCaption

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 161 · function

```
FText SInteractiveCurveEditorView::GetCurveCaption() const
```

AST · строки 161–185

```
163 Объявляет — FText CurveCaption;
165 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
166 Если (CurveEditor && CurveInfoByID.Num() == 1)
168   Перебор — for (const TTuple<FCurveModelID, FCurveInfo>& Pair : CurveInfoByID)
170     Если (const FCurveModel* Curve = CurveEditor->FindCurve(Pair.Key))
172       Записывает в CurveCaption значение Curve->GetLongDisplayName()
173       Выходит из ближайшего цикла или switch — break;
178 Если (!CurveCaption.IdenticalTo(CachedCurveCaption))
180   Записывает в CachedCurveCaption значение CurveCaption
181   Записывает в bNeedsRefresh значение true
184 Возвращает CurveCaption
```

<a id="sym-1021683"></a>

## SInteractiveCurveEditorView::GetCurveCaptionColor

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 187 · function

```
FSlateColor SInteractiveCurveEditorView::GetCurveCaptionColor() const
```

AST · строки 187–211

```
189 Объявляет — FSlateColor CurveCaptionColor = BackgroundTint.CopyWithNewOpacity(1.f);
191 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
192 Если (CurveEditor && CurveInfoByID.Num() == 1)
194   Перебор — for (const TTuple<FCurveModelID, FCurveInfo>& Pair : CurveInfoByID)
196     Если (const FCurveModel* Curve = CurveEditor->FindCurve(Pair.Key))
198       Записывает в CurveCaptionColor значение Curve->GetColor()
199       Выходит из ближайшего цикла или switch — break;
204 Если (CurveCaptionColor != CachedCurveCaptionColor)
206   Записывает в CachedCurveCaptionColor значение CurveCaptionColor
207   Записывает в bNeedsRefresh значение true
210 Возвращает CurveCaptionColor
```

<a id="sym-1021684"></a>

## SInteractiveCurveEditorView::GetGridLinesX

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 213 · function

```
void SInteractiveCurveEditorView::GetGridLinesX(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

AST · строки 213–233

```
215 Вызывает CurveEditor->GetGridLinesX(MajorGridLines, MinorGridLines, MajorGridLabels)
217 Объявляет — FCurveEditorScreenSpaceH PanelSpace = CurveEditor->GetPanelInputSpace();
218 Объявляет — FCurveEditorScreenSpaceH ViewSpace = GetViewSpace();
220 Объявляет — double InputOffset = ViewSpace.GetInputMin() - PanelSpace.GetInputMin();
221 Если (InputOffset != 0.0)
223   Объявляет — const float PixelDifference = InputOffset * PanelSpace.PixelsPerInput();
224   Перебор — for (float& Line : MajorGridLines)
226     Обновляет Line операцией -= с PixelDifference
228   Перебор — for (float& Line : MinorGridLines)
230     Обновляет Line операцией -= с PixelDifference
```

<a id="sym-1021685"></a>

## SInteractiveCurveEditorView::GetGridLinesY

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 235 · function

```
void SInteractiveCurveEditorView::GetGridLinesY(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

AST · строки 235–246

```
237 Объявляет — const TOptional<float> GridLineSpacing = CurveEditor->GetGridSpacing();
238 Если (!GridLineSpacing)
240   Вызывает CurveEditor::ConstructYGridLines(GetViewSpace(), 4, MajorGridLines, MinorGridLines, CurveEditor->GetGridLineLabelFormatYAttribute().Get(), MajorGridLabels)
242 Иначе
244   Вызывает CurveEditor::ConstructFixedYGridLines(GetViewSpace(), 4, GridLineSpacing.GetValue(), MajorGridLines, MinorGridLines, CurveEditor->GetGridLineLabelFormatYAttribute().Get(), MajorGridLabels, TOptional<double>(), TOptional<double>())
```

<a id="sym-1021686"></a>

## SInteractiveCurveEditorView::Tick

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 249 · function

```
void SInteractiveCurveEditorView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 249–258

```
251 Если (bNeedsRefresh)
253   Записывает в bNeedsRefresh значение false
254   Вызывает RefreshRetainer()
257 Вызывает SCurveEditorView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1021687"></a>

## SInteractiveCurveEditorView::OnPaint

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 260 · function

```
int32 SInteractiveCurveEditorView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 260–266

```
262 Вызывает PaintView(Args, AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, InWidgetStyle, bParentEnabled)
263 Вызывает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::WidgetContent, InWidgetStyle, bParentEnabled)
265 Возвращает BaseLayerId
```

<a id="sym-1021688"></a>

## SInteractiveCurveEditorView::PaintView

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 268 · function

```
void SInteractiveCurveEditorView::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 268–282

```
270 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
271 Если (CurveEditor)
273   Объявляет — const ESlateDrawEffect DrawEffects = ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
274   Объявляет — const TSharedRef<FCurveEditor> CurveEditorRef = CurveEditor.ToSharedRef();
276   Вызывает DrawBackground(AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
277   Вызывает DrawGridLines(CurveEditorRef, AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
278   Вызывает DrawBufferedCurves(CurveEditorRef, AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, InWidgetStyle, DrawEffects)
279   Вызывает DrawCurves(CurveEditorRef, AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, InWidgetStyle, DrawEffects)
280   Вызывает DrawValueIndicatorLines(CurveEditorRef, AllottedGeometry, OutDrawElements, BaseLayerId)
```

<a id="sym-1021689"></a>

## SInteractiveCurveEditorView::DrawBackground

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 284 · function

```
void SInteractiveCurveEditorView::DrawBackground(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

AST · строки 284–291

```
286 Если (BackgroundTint != FLinearColor::White)
288   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::Background, AllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush("ToolPanel.GroupBorder"), DrawEffects, BackgroundTint)
```

<a id="sym-1021690"></a>

## SInteractiveCurveEditorView::DrawGridLines

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 293 · function

```
void SInteractiveCurveEditorView::DrawGridLines(TSharedRef<FCurveEditor> CurveEditor,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

AST · строки 293–784

```
296 Объявляет — const float Width = AllottedGeometry.GetLocalSize().X;
297 Объявляет — const float Height = AllottedGeometry.GetLocalSize().Y;
298 Объявляет — const float RoundedWidth = FMath::RoundToFloat(Width);
299 Объявляет — const float RoundedHeight = FMath::RoundToFloat(Height);
300 Объявляет — const FLinearColor MajorGridColor = CurveEditor->GetPanel()->GetGridLineTint();
301 Объявляет — const FLinearColor MinorGridColor = MajorGridColor.CopyWithNewOpacity(MajorGridColor.A * .5f);
302 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
303 Объявляет — const FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont");
305 Объявляет — FCurveEditorScreenSpace ViewSpace = GetViewSpace();
307 Объявляет — FCurveEditorScreenSpaceH HorizontalGridSpace = ViewSpace;
308 Объявляет — FCurveEditorScreenSpaceV VerticalGridSpace = ViewSpace;
310 Объявляет — TArray<double> MajorGridLines, MinorGridLines;
312 Операция — struct FGridLine { double Value; FText Label; }
318 Операция — struct FGridLineLabels { FGridLineLabels(FCurveEditorViewAxisID AxisID, TSet<FCurveEditorViewAxisID>& HighlightedAxes) { // Show default color if this axis is not highlighted, or its the only one if (HighlightedAxes.Num() == 0) { // Default Color = FLinearColor::White.CopyWithNewOpacity(0.65f); } else if (HighlightedAxes.Contains(AxisID)) { // Highlighted Color = FLinearColor::White.CopyWithNewOpacity(0.95f); } else { // Subdued Color = FLinearColor::White.CopyWithNewOpacity(0.15f); } } TArray<FText> Labels; TArray<FVector2f> Sizes; FVector2f MaxSize; FLinearColor Color; }
344 Объявляет — TArray<FGridLineLabels> MajorGridLabels;
346 Объявляет — FCurveEditorSelection& Selection = CurveEditor->GetSelection();
347 Объявляет — TSet<FCurveEditorViewAxisID> HighlightedHorizontalAxes, HighlightedVerticalAxes;
349 Объявляет — TOptional<FCurveModelID> HoveredCurve = GetHoveredCurve();
350 Если (HoveredCurve)
352   Если (const FCurveInfo* CurveInfo = CurveInfoByID.Find(HoveredCurve.GetValue()))
354     Вызывает HighlightedHorizontalAxes.Add(CurveInfo->HorizontalAxis)
355     Вызывает HighlightedVerticalAxes.Add(CurveInfo->VerticalAxis)
358 Иначе
358   Перебор — for (const TTuple<FCurveModelID, FCurveInfo>& Pair : CurveInfoByID)
360     Если (const FKeyHandleSet* SelectionSet = Selection.FindForCurve(Pair.Key))
362       Вызывает HighlightedHorizontalAxes.Add(Pair.Value.HorizontalAxis)
363       Вызывает HighlightedVerticalAxes.Add(Pair.Value.VerticalAxis)
368 Цикл — for (int32 Index = 0; Index < CustomHorizontalAxes.Num(); ++Index)
370   Объявляет — const FAxisInfo& AxisInfo = CustomHorizontalAxes[Index];
371   Вызывает AxisInfo.Axis->GetGridLines(*CurveEditor, *this, FCurveEditorViewAxisID(Index), MajorGridLines, MinorGridLines, ECurveEditorAxisOrientation::Horizontal)
372   Если (MajorGridLines.Num() || MinorGridLines.Num())
374     Записывает в HorizontalGridSpace значение FCurveEditorScreenSpaceH(HorizontalGridSpace.GetPhysicalWidth(), AxisInfo.Min, AxisInfo.Max)
375     Выходит из ближайшего цикла или switch — break;
379 Если (MajorGridLines.Num() == 0)
381   Объявляет — TArray<float> MajorGridLinesFloat, MinorGridLinesFloat;
382   Если (bNeedsDefaultGridLinesH)
385     Объявляет — FGridLineLabels& Labels = MajorGridLabels.Emplace_GetRef(FCurveEditorViewAxisID(), HighlightedHorizontalAxes);
386     Вызывает GetGridLinesX(CurveEditor, MajorGridLinesFloat, MinorGridLinesFloat, &Labels.Labels)
388   Иначе
390     Вызывает GetGridLinesX(CurveEditor, MajorGridLinesFloat, MinorGridLinesFloat, nullptr)
394   Если (MajorGridLinesFloat.Num())
396     Вызывает MajorGridLines.SetNum(MajorGridLinesFloat.Num())
397     Цикл — for (int32 Index = 0; Index < MajorGridLines.Num(); ++Index)
399       Записывает в MajorGridLines[Index] значение ViewSpace.ScreenToSeconds(MajorGridLinesFloat[Index])
402   Если (MinorGridLinesFloat.Num())
404     Вызывает MinorGridLines.SetNum(MinorGridLinesFloat.Num())
405     Цикл — for (int32 Index = 0; Index < MinorGridLines.Num(); ++Index)
407       Записывает в MinorGridLines[Index] значение ViewSpace.ScreenToSeconds(MinorGridLinesFloat[Index])
411 Иначе
411   Если (bNeedsDefaultGridLinesH)
413     Объявляет — FText DefaultFormat = CurveEditor->GetGridLineLabelFormatXAttribute().Get();
415     Если (!DefaultFormat.IsEmpty())
417       Объявляет — FGridLineLabels& DefaultGridLabels = MajorGridLabels.Emplace_GetRef(FCurveEditorViewAxisID(), HighlightedHorizontalAxes);
419       Объявляет — const int32 Num = MajorGridLines.Num();
420       Вызывает DefaultGridLabels.Labels.SetNum(Num)
421       Цикл — for (int32 GridLineIndex = 0; GridLineIndex < Num; ++GridLineIndex)
424         Объявляет — double GridLine = HorizontalGridSpace.SecondsToScreen(MajorGridLines[GridLineIndex]);
425         Записывает в GridLine значение ViewSpace.ScreenToSeconds(GridLine)
427         Записывает в DefaultGridLabels.Labels[GridLineIndex] значение FText::Format(DefaultFormat, GridLine)
433 Если (MajorGridLines.Num() > 0)
435   Объявляет — const int32 NumLabels = MajorGridLines.Num();
437   Цикл — for (int32 Index = 0; Index < CustomHorizontalAxes.Num(); ++Index)
439     Объявляет — const FAxisInfo& AxisInfo = CustomHorizontalAxes[Index];
440     Если (!AxisInfo.Axis->HasLabels())
442       Переходит к следующей итерации — continue;
445     Объявляет — FGridLineLabels& Entry = MajorGridLabels.Emplace_GetRef(FCurveEditorViewAxisID(Index), HighlightedHorizontalAxes);
447     Вызывает Entry.Labels.SetNum(NumLabels)
448     Цикл — for (int32 GridLineIndex = 0; GridLineIndex < NumLabels; ++GridLineIndex)
450       Записывает в Entry.Labels[GridLineIndex] значение AxisInfo.Axis->MakeLabel(MajorGridLines[GridLineIndex])
455 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
458 Перебор — for (FGridLineLabels& Entry : MajorGridLabels)
460   Вызывает Entry.Sizes.SetNum(Entry.Labels.Num())
462   Объявляет — FVector2f MaxSize(0.f, 0.f);
463   Цикл — for (int32 Index = 0; Index < Entry.Labels.Num(); ++Index)
465     Объявляет — const FVector2f LabelSize = FontMeasure->Measure(Entry.Labels[Index], FontInfo);
467     Записывает в Entry.Sizes[Index] значение LabelSize
468     Записывает в MaxSize.X значение FMath::Max(MaxSize.X, LabelSize.X)
469     Записывает в MaxSize.Y значение FMath::Max(MaxSize.Y, LabelSize.Y)
471   Записывает в Entry.MaxSize значение MaxSize
476 Объявляет — TArray<FVector2D> LinePoints;
477 Вызывает LinePoints.Add(FVector2D(0.f, 0.f))
478 Вызывает LinePoints.Add(FVector2D(0.f, Height))
481 Цикл — for (int32 i = 0; i < MajorGridLines.Num(); i++)
483   Объявляет — const float RoundedLine = FMath::RoundToFloat(HorizontalGridSpace.SecondsToScreen(MajorGridLines[i]));
484   Если (RoundedLine < 0 || RoundedLine > RoundedWidth)
486     Переходит к следующей итерации — continue;
490   Записывает в LinePoints[0].X значение LinePoints[1].X = RoundedLine
493   Если (MajorGridLabels[0].Labels.Num() > 0)
495     Объявляет — FVector2f LabelOffset(0.f, 0.f);
498     Перебор — for (FGridLineLabels& Entry : MajorGridLabels)
500       Обновляет LabelOffset.Y операцией += с CurveViewConstants::LabelOffsetPixels
502       Объявляет — FVector2f LabelSize = Entry.Sizes[i];
503       Объявляет — const FPaintGeometry LabelGeometry = AllottedGeometry.ToPaintGeometry( FSlateLayoutTransform( FVector2f( LinePoints[0].X - LabelSize.X*.5f, // Center horizontally on the grid line LabelOffset.Y + (Entry.MaxSize.Y-LabelSize.Y)*.5f // Center vertically within the axis ) ) );
512       Вызывает FSlateDrawElement::MakeText( OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::GridLabels, LabelGeometry, Entry.Labels[i], FontInfo, DrawEffects, Entry.Color )
522       Обновляет LabelOffset.Y операцией += с Entry.MaxSize.Y + CurveViewConstants::LabelOffsetPixels
525     Записывает в LinePoints[0].Y значение LabelOffset.Y
527   Иначе
529     Записывает в LinePoints[0].Y значение 0.f
532   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::GridLines, PaintGeometry, LinePoints, DrawEffects, MajorGridColor, false )
543 Записывает в LinePoints[0].Y значение 0.f
546 Перебор — for (float PosX : MinorGridLines)
548   Записывает в PosX значение HorizontalGridSpace.SecondsToScreen(PosX)
549   Если (PosX < 0 || PosX > Width)
551     Переходит к следующей итерации — continue;
554   Записывает в LinePoints[0].X значение LinePoints[1].X = PosX
556   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::GridLines, PaintGeometry, LinePoints, DrawEffects, MinorGridColor, false )
573 Вызывает MajorGridLines.Reset()
574 Вызывает MinorGridLines.Reset()
575 Вызывает MajorGridLabels.Reset()
578 Цикл — for (int32 Index = 0; Index < CustomVerticalAxes.Num(); ++Index)
580   Объявляет — const FAxisInfo& AxisInfo = CustomVerticalAxes[Index];
581   Вызывает AxisInfo.Axis->GetGridLines(*CurveEditor, *this, FCurveEditorViewAxisID(Index), MajorGridLines, MinorGridLines, ECurveEditorAxisOrientation::Vertical)
582   Если (MajorGridLines.Num() || MinorGridLines.Num())
584     Записывает в VerticalGridSpace значение FCurveEditorScreenSpaceV(ViewSpace.GetPhysicalHeight(), AxisInfo.Min, AxisInfo.Max)
585     Выходит из ближайшего цикла или switch — break;
589 Если (MajorGridLines.Num() == 0)
592   Объявляет — TArray<float> MajorGridLinesFloat, MinorGridLinesFloat;
593   Если (bNeedsDefaultGridLinesV)
596     Объявляет — FGridLineLabels& Labels = MajorGridLabels.Emplace_GetRef(FCurveEditorViewAxisID(), HighlightedVerticalAxes);
597     Вызывает GetGridLinesY(CurveEditor, MajorGridLinesFloat, MinorGridLinesFloat, &Labels.Labels)
599   Иначе
601     Вызывает GetGridLinesY(CurveEditor, MajorGridLinesFloat, MinorGridLinesFloat, nullptr)
605   Если (MajorGridLinesFloat.Num())
607     Вызывает MajorGridLines.SetNum(MajorGridLinesFloat.Num())
608     Цикл — for (int32 Index = 0; Index < MajorGridLines.Num(); ++Index)
610       Записывает в MajorGridLines[Index] значение ViewSpace.ScreenToValue(MajorGridLinesFloat[Index])
613   Если (MinorGridLinesFloat.Num())
615     Вызывает MinorGridLines.SetNum(MinorGridLinesFloat.Num())
616     Цикл — for (int32 Index = 0; Index < MinorGridLines.Num(); ++Index)
618       Записывает в MinorGridLines[Index] значение ViewSpace.ScreenToValue(MinorGridLinesFloat[Index])
622 Иначе
622   Если (bNeedsDefaultGridLinesV)
624     Объявляет — FText DefaultFormat = CurveEditor->GetGridLineLabelFormatYAttribute().Get();
625     Если (!DefaultFormat.IsEmpty())
627       Объявляет — FGridLineLabels& DefaultGridLabels = MajorGridLabels.Emplace_GetRef(FCurveEditorViewAxisID(), HighlightedVerticalAxes);
629       Объявляет — const int32 Num = MajorGridLines.Num();
630       Вызывает DefaultGridLabels.Labels.SetNum(Num)
631       Цикл — for (int32 GridLineIndex = 0; GridLineIndex < Num; ++GridLineIndex)
633         Объявляет — double GridLine = VerticalGridSpace.ValueToScreen(MajorGridLines[GridLineIndex]);
634         Записывает в GridLine значение ViewSpace.ScreenToValue(GridLine)
636         Записывает в DefaultGridLabels.Labels[GridLineIndex] значение FText::Format(DefaultFormat, GridLine)
642 Если (MajorGridLines.Num() > 0)
644   Объявляет — const int32 NumLabels = MajorGridLines.Num();
646   Цикл — for (int32 Index = 0; Index < CustomVerticalAxes.Num(); ++Index)
648     Объявляет — const FAxisInfo& AxisInfo = CustomVerticalAxes[Index];
649     Если (!AxisInfo.Axis->HasLabels())
651       Переходит к следующей итерации — continue;
654     Объявляет — FGridLineLabels& Entry = MajorGridLabels.Emplace_GetRef(FCurveEditorViewAxisID(Index), HighlightedVerticalAxes);
656     Вызывает Entry.Labels.SetNum(NumLabels)
657     Цикл — for (int32 GridLineIndex = 0; GridLineIndex < NumLabels; ++GridLineIndex)
659       Записывает в Entry.Labels[GridLineIndex] значение AxisInfo.Axis->MakeLabel(MajorGridLines[GridLineIndex])
675 Перебор — for (FGridLineLabels& Entry : MajorGridLabels)
677   Вызывает Entry.Sizes.SetNum(Entry.Labels.Num())
679   Объявляет — FVector2f MaxSize(0.f, 0.f);
680   Цикл — for (int32 Index = 0; Index < Entry.Labels.Num(); ++Index)
682     Объявляет — const FVector2f LabelSize = FontMeasure->Measure(Entry.Labels[Index], FontInfo);
684     Записывает в Entry.Sizes[Index] значение LabelSize
685     Записывает в MaxSize.X значение FMath::Max(MaxSize.X, LabelSize.X)
686     Записывает в MaxSize.Y значение FMath::Max(MaxSize.Y, LabelSize.Y)
688   Записывает в Entry.MaxSize значение MaxSize
693 Записывает в LinePoints[0].X значение 0.f
694 Записывает в LinePoints[1].X значение Width
697 Цикл — for (int32 i = 0; i < MajorGridLines.Num(); i++)
699   Объявляет — const float RoundedLine = FMath::RoundToFloat(VerticalGridSpace.ValueToScreen(MajorGridLines[i]));
700   Если (RoundedLine < 0 || RoundedLine > RoundedHeight)
702     Переходит к следующей итерации — continue;
706   Записывает в LinePoints[0].Y значение LinePoints[1].Y = RoundedLine
709   Если (MajorGridLabels[0].Labels.Num() > 0)
711     Объявляет — FVector2f LabelOffset(0.f, 0.f);
714     Перебор — for (FGridLineLabels& Entry : MajorGridLabels)
716       Обновляет LabelOffset.X операцией += с CurveViewConstants::LabelOffsetPixels
718       Объявляет — FVector2f LabelSize = Entry.Sizes[i];
719       Объявляет — const FPaintGeometry LabelGeometry = AllottedGeometry.ToPaintGeometry( FSlateLayoutTransform( FVector2D( LabelOffset.X + (Entry.MaxSize.X-LabelSize.X)*.5f, // Center horizontally within the axis LinePoints[0].Y - LabelSize.Y*.5f // Center vertically on the grid line ) ) );
728       Вызывает FSlateDrawElement::MakeText( OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::GridLabels, LabelGeometry, Entry.Labels[i], FontInfo, DrawEffects, Entry.Color )
738       Обновляет LabelOffset.X операцией += с Entry.MaxSize.X + CurveViewConstants::LabelOffsetPixels
741     Записывает в LinePoints[0].X значение LabelOffset.X
743   Иначе
745     Записывает в LinePoints[0].X значение 0.f
749   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::GridLines, PaintGeometry, LinePoints, DrawEffects, MajorGridColor, false )
760 Записывает в LinePoints[0].X значение 0.f
763 Перебор — for (float PosY : MinorGridLines)
765   Записывает в PosY значение VerticalGridSpace.ValueToScreen(PosY)
766   Если (PosY < 0 || PosY > Height)
768     Переходит к следующей итерации — continue;
771   Записывает в LinePoints[0].Y значение LinePoints[1].Y = PosY
774   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::GridLines, PaintGeometry, LinePoints, DrawEffects, MinorGridColor, false )
```

<a id="sym-1021691"></a>

## SInteractiveCurveEditorView::DrawGridLines::FGridLineLabels::FGridLineLabels

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 320 · function

```
SInteractiveCurveEditorView::DrawGridLines::FGridLineLabels::FGridLineLabels(FCurveEditorViewAxisID AxisID,TSet<FCurveEditorViewAxisID> & HighlightedAxes)
```

AST · строки 320–338

```
323 Если (HighlightedAxes.Num() == 0)
326   Записывает в Color значение FLinearColor::White.CopyWithNewOpacity(0.65f)
328 Иначе
328   Если (HighlightedAxes.Contains(AxisID))
331     Записывает в Color значение FLinearColor::White.CopyWithNewOpacity(0.95f)
333   Иначе
336     Записывает в Color значение FLinearColor::White.CopyWithNewOpacity(0.15f)
```

<a id="sym-1021692"></a>

## SInteractiveCurveEditorView::DrawCurves

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 786 · function

```
void SInteractiveCurveEditorView::DrawCurves(TSharedRef<FCurveEditor> CurveEditor,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,ESlateDrawEffect DrawEffects) const
```

AST · строки 786–901

```
788 Объявляет — FLinearColor SelectionColor = CurveEditor->GetSettings()->GetSelectionColor();
790 Объявляет — const FVector2D VisibleSize = AllottedGeometry.GetLocalSize();
791 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
793 Объявляет — const float HoverThicknessOffset = 1.5f;
794 Объявляет — const bool bAntiAliasCurves = true;
796 Объявляет — const bool bDrawLines = CVarDrawCurveLines.GetValueOnGameThread();
797 Объявляет — const bool bDrawKeys = CVarDrawCurveKeys.GetValueOnGameThread();
799 Объявляет — const TArray<FCurveDrawParams>& DrawParamsArray = CurveDrawParamsCache->GetCurveDrawParams();
801 Объявляет — TOptional<FCurveModelID> HoveredCurve = GetHoveredCurve();
802 Перебор — for (const FCurveDrawParams& DrawParams : DrawParamsArray)
804   Объявляет — const FCurveModelID& ModelID = DrawParams.GetID();
806   Объявляет — const bool bIsCurveHovered = HoveredCurve.IsSet() && HoveredCurve.GetValue() == ModelID;
807   Объявляет — const float Thickness = bIsCurveHovered ? DrawParams.Thickness+HoverThicknessOffset : DrawParams.Thickness;
808   Объявляет — const int32 CurveLayerId = bIsCurveHovered ? BaseLayerId + CurveViewConstants::ELayerOffset::Curves : BaseLayerId + CurveViewConstants::ELayerOffset::HoveredCurves;
810   Если (bDrawLines && DrawParams.bDrawInterpolatingPoints)
812     Если (DrawParams.DashLengthPx > 0.f)
814       Объявляет — float DashOffset = static_cast<float>(GetViewSpace().PixelsPerInput() * GetViewSpace().GetInputMin());
816       Объявляет — TArray<FVector2f> NewVector;
817       Вызывает NewVector.Reserve(DrawParams.InterpolatingPoints.Num())
818       Перебор — for (const FVector2d& Vect : DrawParams.InterpolatingPoints)
820         Вызывает NewVector.Add(UE::Slate::CastToVector2f(Vect))
823       Вызывает FSlateDrawElement::MakeDashedLines( OutDrawElements, CurveLayerId, PaintGeometry, MoveTemp(NewVector), DrawEffects, DrawParams.Color, Thickness, DrawParams.DashLengthPx, DashOffset )
835     Иначе
837       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, CurveLayerId, PaintGeometry, DrawParams.InterpolatingPoints, DrawEffects, DrawParams.Color, bAntiAliasCurves, Thickness )
850   Объявляет — TArray<FVector2D> LinePoints;
851   Вызывает LinePoints.SetNum(2)
854   Если (bDrawKeys && DrawParams.bKeyDrawEnabled)
856     Цикл — for (int32 PointIndex = 0; PointIndex < DrawParams.Points.Num(); PointIndex++)
858       Объявляет — const FCurvePointInfo& Point = DrawParams.Points[PointIndex];
859       Если (!Point.bDraw)
861         Переходит к следующей итерации — continue;
864       Объявляет — const FKeyDrawInfo& PointDrawInfo = DrawParams.GetKeyDrawInfo(Point.Type, PointIndex);
865       Объявляет — const bool bSelected = CurveEditor->GetSelection().IsSelected(FCurvePointHandle(DrawParams.GetID(), Point.Type, Point.KeyHandle));
866       Объявляет — FLinearColor PointTint = PointDrawInfo.Tint.IsSet() ? PointDrawInfo.Tint.GetValue() : DrawParams.Color;
868       Если (bSelected)
870         Записывает в PointTint значение SelectionColor
872       Иначе
875         Объявляет — FLinearColor HSV = PointTint.LinearRGBToHSV();
876         Записывает в HSV.G значение FMath::Clamp(HSV.G * 1.1f, 0.f, 255.f)
877         Записывает в HSV.B значение FMath::Clamp(HSV.B * 2.f, 0.f, 255.f)
878         Записывает в PointTint значение HSV.HSVToLinearRGB()
881       Объявляет — const int32 KeyLayerId = BaseLayerId + Point.LayerBias + (bSelected ? CurveViewConstants::ELayerOffset::SelectedKeys : CurveViewConstants::ELayerOffset::Keys);
883       Если (Point.LineDelta.X != 0.f || Point.LineDelta.Y != 0.f)
885         Записывает в LinePoints[0] значение Point.ScreenPosition + Point.LineDelta.GetSafeNormal() * (PointDrawInfo.ScreenSize.X*.5f)
886         Записывает в LinePoints[1] значение Point.ScreenPosition + Point.LineDelta
889         Вызывает FSlateDrawElement::MakeLines(OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::Keys - 1, PaintGeometry, LinePoints, DrawEffects, PointTint, true)
892       Объявляет — FPaintGeometry PointGeometry = AllottedGeometry.ToPaintGeometry( PointDrawInfo.ScreenSize, FSlateLayoutTransform(Point.ScreenPosition - (PointDrawInfo.ScreenSize * 0.5f)) );
897       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, KeyLayerId, PointGeometry, PointDrawInfo.Brush, DrawEffects, PointTint)
```

<a id="sym-1021693"></a>

## SInteractiveCurveEditorView::DrawBufferedCurves

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 903 · function

```
void SInteractiveCurveEditorView::DrawBufferedCurves(TSharedRef<FCurveEditor> CurveEditor,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,ESlateDrawEffect DrawEffects) const
```

AST · строки 903–950

```
905 Если (!CurveEditor->GetSettings()->GetShowBufferedCurves())
907   Завершает вызов без значения
910 Объявляет — const float BufferedCurveThickness = 1.f;
911 Объявляет — const bool bAntiAliasCurves = true;
912 Объявляет — const FLinearColor CurveColor = CurveViewConstants::BufferedCurveColor;
913 Объявляет — const TArray<TUniquePtr<IBufferedCurveModel>>& BufferedCurves = CurveEditor->GetBufferedCurves();
915 Объявляет — const int32 CurveLayerId = BaseLayerId + CurveViewConstants::ELayerOffset::Curves;
918 Перебор — for (const TUniquePtr<IBufferedCurveModel>& BufferedCurve : BufferedCurves)
920   Если (!CurveEditor->IsActiveBufferedCurve(BufferedCurve))
922     Переходит к следующей итерации — continue;
925   Объявляет — TArray<TTuple<double, double>> CurveSpaceInterpolatingPoints;
926   Объявляет — FCurveEditorScreenSpace CurveSpace = GetViewSpace();
928   Вызывает BufferedCurve->DrawCurve(*CurveEditor, CurveSpace, CurveSpaceInterpolatingPoints)
930   Объявляет — TArray<FVector2D> ScreenSpaceInterpolatingPoints;
931   Перебор — for (TTuple<double, double> Point : CurveSpaceInterpolatingPoints)
933     Вызывает ScreenSpaceInterpolatingPoints.Add(FVector2D( CurveSpace.SecondsToScreen(Point.Get<0>()), CurveSpace.ValueToScreen(Point.Get<1>()) ))
939   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, CurveLayerId, AllottedGeometry.ToPaintGeometry(), ScreenSpaceInterpolatingPoints, DrawEffects, CurveColor, bAntiAliasCurves, BufferedCurveThickness )
```

<a id="sym-1021694"></a>

## SInteractiveCurveEditorView::DrawValueIndicatorLines

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 952 · function

```
void SInteractiveCurveEditorView::DrawValueIndicatorLines(TSharedRef<FCurveEditor> InCurveEditor,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,const int32 InBaseLayerId) const
```

AST · строки 952–989

```
956 Вызывает UpdatedKeysWithValueIndicatorLines(*InCurveEditor)
958 Объявляет — const FCurveModel* CurveModel = ValueIndicatorLineDrawData ? InCurveEditor->FindCurve(ValueIndicatorLineDrawData->HighlightedCurve) : nullptr;
959 Если (!CurveModel)
961   Завершает вызов без значения
964 Объявляет — const FCurveEditorScreenSpace ViewSpace = GetCurveSpace(ValueIndicatorLineDrawData->HighlightedCurve);
965 Объявляет — const auto DrawLine = [&](const FKeyHandle& Handle) { FKeyPosition Position; CurveModel->GetKeyPositions({ Handle }, TArrayView<FKeyPosition>(&Position, 1)); const float PosY = ViewSpace.ValueToScreen(Position.OutputValue); FSlateDrawElement::MakeDashedLines( OutDrawElements, InBaseLayerId + CurveViewConstants::ELayerOffset::GridOverlays, InAllottedGeometry.ToPaintGeometry(), { FVector2f{ 0, PosY }, FVector2f{ InAllottedGeometry.GetLocalSize().X, PosY } }, ESlateDrawEffect::None, FLinearColor::White * 0.6f ); };
981 Вызывает checkf(ValueIndicatorLineDrawData->MinKey, TEXT("ValueIndicatorLineDrawData should be unset."))
982 Вызывает DrawLine(ValueIndicatorLineDrawData->MinKey)
985 Если (ValueIndicatorLineDrawData->MaxKey)
987   Вызывает DrawLine(ValueIndicatorLineDrawData->MaxKey)
```

<a id="sym-1021695"></a>

## SInteractiveCurveEditorView::DrawValueIndicatorLines::__anonae702c860102

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 966 · function

```
SInteractiveCurveEditorView::DrawValueIndicatorLines::__anonae702c860102(const FKeyHandle& Handle)
```

Лямбда AST · строки 966–979

```
965 Захват лямбды — [&]
967 Объявляет — FKeyPosition Position;
968 Вызывает CurveModel->GetKeyPositions({ Handle }, TArrayView<FKeyPosition>(&Position, 1))
970 Объявляет — const float PosY = ViewSpace.ValueToScreen(Position.OutputValue);
971 Вызывает FSlateDrawElement::MakeDashedLines( OutDrawElements, InBaseLayerId + CurveViewConstants::ELayerOffset::GridOverlays, InAllottedGeometry.ToPaintGeometry(), { FVector2f{ 0, PosY }, FVector2f{ InAllottedGeometry.GetLocalSize().X, PosY } }, ESlateDrawEffect::None, FLinearColor::White * 0.6f )
```

<a id="sym-1021696"></a>

## SInteractiveCurveEditorView::UpdatedKeysWithValueIndicatorLines

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 991 · function

```
void SInteractiveCurveEditorView::UpdatedKeysWithValueIndicatorLines(const FCurveEditor & InCurveEditor) const
```

AST · строки 991–1045

```
993 Если (!InCurveEditor.GetSettings()->GetShowValueIndicators())
995   Вызывает ValueIndicatorLineDrawData.Reset()
996   Завершает вызов без значения
999 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& Selection = InCurveEditor.Selection.GetAll();
1000 Объявляет — const FCurveModel* Line_CurveModel = ValueIndicatorLineDrawData ? InCurveEditor.FindCurve(ValueIndicatorLineDrawData->HighlightedCurve) : nullptr;
1002 Объявляет — const FKeyHandleSet* Line_CurveSelectedKeys = ValueIndicatorLineDrawData ? Selection.Find(ValueIndicatorLineDrawData->HighlightedCurve) : nullptr;
1006 Объявляет — const bool bClearData = !Line_CurveModel || !Line_CurveSelectedKeys || Selection.Num() > 1;
1007 Если (ValueIndicatorLineDrawData && bClearData)
1009   Вызывает ValueIndicatorLineDrawData.Reset()
1012 Если (ValueIndicatorLineDrawData && !bClearData)
1015   Объявляет — const bool bIsValid = PickPointsToPlaceValueIndicatorLinesOn( *Line_CurveModel, *Line_CurveSelectedKeys, ValueIndicatorLineDrawData->MinKey, ValueIndicatorLineDrawData->MaxKey );
1018   Если (!bIsValid)
1020     Вызывает ValueIndicatorLineDrawData.Reset()
1024 Иначе
1024   Если (Selection.Num() == 1)
1027     Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : Selection)
1029       Объявляет — const FCurveModelID& CurveId = Pair.Key;
1030       Объявляет — const FCurveModel* CurveModel = InCurveEditor.FindCurve(CurveId);
1031       Если (!CurveModel)
1033         Переходит к следующей итерации — continue;
1036       Объявляет — FKeyHandle Min = FKeyHandle::Invalid();
1037       Объявляет — FKeyHandle Max = FKeyHandle::Invalid();
1038       Если (PickPointsToPlaceValueIndicatorLinesOn(*CurveModel, Pair.Value, Min, Max))
1040         Вызывает ValueIndicatorLineDrawData.Emplace(CurveId, Min, Max)
1041         Завершает вызов без значения
```

<a id="sym-1021697"></a>

## SInteractiveCurveEditorView::PickPointsToPlaceValueIndicatorLinesOn

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1047 · function

```
bool SInteractiveCurveEditorView::PickPointsToPlaceValueIndicatorLinesOn(const FCurveModel & InCurveModel,const FKeyHandleSet & InUserSelectedKeys,FKeyHandle & OutMinKey,FKeyHandle & OutMaxKey) const
```

AST · строки 1047–1083

```
1054 Объявляет — const TConstArrayView<FKeyHandle> Handles = InUserSelectedKeys.AsArray();
1055 Объявляет — const bool bContainsNonKeys = Algo::AnyOf(Handles, [&InUserSelectedKeys](const FKeyHandle& Handle) { return InUserSelectedKeys.PointType(Handle) != ECurvePointType::Key; });
1060 Если (bContainsNonKeys || Handles.Num() == 0)
1062   Возвращает false
1065 Если (Handles.Num() == 1)
1067   Записывает в OutMinKey значение Handles[0]
1068   Записывает в OutMaxKey значение FKeyHandle::Invalid()
1069   Возвращает true
1072 Объявляет — const auto GetKeyValue = [&InCurveModel](const FKeyHandle& Handle) { FKeyPosition Position; InCurveModel.GetKeyPositions({ Handle }, TArrayView<FKeyPosition>(&Position, 1)); return Position.OutputValue; };
1078 Объявляет — const FKeyHandle* MinPoint = Algo::MinElementBy(Handles, GetKeyValue);
1079 Объявляет — const FKeyHandle* MaxPoint = Algo::MaxElementBy(Handles, GetKeyValue);
1080 Записывает в OutMinKey значение *MinPoint
1081 Записывает в OutMaxKey значение OutMinKey == *MaxPoint ? FKeyHandle::Invalid() : *MaxPoint
1082 Возвращает true
```

<a id="sym-1021698"></a>

## SInteractiveCurveEditorView::PickPointsToPlaceValueIndicatorLinesOn::__anonae702c860202

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1056 · function

```
SInteractiveCurveEditorView::PickPointsToPlaceValueIndicatorLinesOn::__anonae702c860202(const FKeyHandle& Handle)
```

Лямбда AST · строки 1056–1058

```
1055 Захват лямбды — [&InUserSelectedKeys]
1057 Возвращает InUserSelectedKeys.PointType(Handle) != ECurvePointType::Key
```

<a id="sym-1021699"></a>

## SInteractiveCurveEditorView::PickPointsToPlaceValueIndicatorLinesOn::__anonae702c860302

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1073 · function

```
SInteractiveCurveEditorView::PickPointsToPlaceValueIndicatorLinesOn::__anonae702c860302(const FKeyHandle& Handle)
```

Лямбда AST · строки 1073–1077

```
1072 Захват лямбды — [&InCurveModel]
1074 Объявляет — FKeyPosition Position;
1075 Вызывает InCurveModel.GetKeyPositions({ Handle }, TArrayView<FKeyPosition>(&Position, 1))
1076 Возвращает Position.OutputValue
```

<a id="sym-1021700"></a>

## SInteractiveCurveEditorView::GetPointsWithinWidgetRange

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1085 · function

```
bool SInteractiveCurveEditorView::GetPointsWithinWidgetRange(const FSlateRect & WidgetRectangle,TArray<FCurvePointHandle> * OutPoints) const
```

AST · строки 1085–1138

```
1087 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1088 Если (!CurveEditor)
1090   Возвращает false
1093 Объявляет — FVector2D LinePoints[2];
1094 Объявляет — FVector Start, End, StartToEnd;
1095 Объявляет — FBox WidgetRectangleBox(FVector(WidgetRectangle.Left, WidgetRectangle.Top, 0), FVector(WidgetRectangle.Right, WidgetRectangle.Bottom, 0));
1097 Объявляет — const float PointOverlapSensitivity = CurveEditor->GetSettings()->GetMarqueePointSensitivity();
1099 Объявляет — const TArray<FCurveDrawParams>& DrawParamsArray = CurveDrawParamsCache->GetCurveDrawParams();
1103 Объявляет — bool bFound = false;
1104 Перебор — for (const FCurveDrawParams& DrawParams : DrawParamsArray)
1106   Цикл — for (int32 PointIndex = 0; PointIndex < DrawParams.Points.Num(); PointIndex++)
1108     Объявляет — const FCurvePointInfo& Point = DrawParams.Points[PointIndex];
1110     Объявляет — const FKeyDrawInfo& DrawInfo = DrawParams.GetKeyDrawInfo(Point.Type, PointIndex);
1111     Объявляет — const FVector2d CollisionScreenSize = DrawInfo.ScreenSize * PointOverlapSensitivity;
1112     Объявляет — const FSlateRect PointRect = FSlateRect::FromPointAndExtent(Point.ScreenPosition - CollisionScreenSize/2, CollisionScreenSize);
1114     Если (FSlateRect::DoRectanglesIntersect(PointRect, WidgetRectangle))
1116       Вызывает OutPoints->Add(FCurvePointHandle(DrawParams.GetID(), Point.Type, Point.KeyHandle))
1117       Записывает в bFound значение true
1119     Иначе
1119       Если (Point.LineDelta.X != 0.f || Point.LineDelta.Y != 0.f)
1121         Записывает в LinePoints[0] значение Point.ScreenPosition + Point.LineDelta.GetSafeNormal() * (DrawInfo.ScreenSize.X * .5f)
1122         Записывает в LinePoints[1] значение Point.ScreenPosition + Point.LineDelta
1124         Записывает в Start значение FVector(LinePoints[0].X, LinePoints[0].Y, 0)
1125         Записывает в End значение FVector(LinePoints[1].X, LinePoints[1].Y, 0)
1126         Записывает в StartToEnd значение End - Start
1128         Если (FMath::LineBoxIntersection(WidgetRectangleBox, Start, End, StartToEnd))
1130           Вызывает OutPoints->Add(FCurvePointHandle(DrawParams.GetID(), Point.Type, Point.KeyHandle))
1131           Записывает в bFound значение true
1137 Возвращает bFound
```

<a id="sym-1021701"></a>

## SInteractiveCurveEditorView::GetCurveWithinWidgetRange

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1140 · function

```
bool SInteractiveCurveEditorView::GetCurveWithinWidgetRange(const FSlateRect & WidgetRectangle,TArray<FCurvePointHandle> * OutPoints) const
```

AST · строки 1140–1186

```
1142 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1143 Если (!CurveEditor)
1145   Возвращает false
1148 Объявляет — FBox WidgetRectangleBox(FVector(WidgetRectangle.Left, WidgetRectangle.Top, 0), FVector(WidgetRectangle.Right, WidgetRectangle.Bottom, 0));
1150 Объявляет — const TArray<FCurveDrawParams>& DrawParamsArray = CurveDrawParamsCache->GetCurveDrawParams();
1154 Объявляет — TSet<FCurveModelID> CurveIDs;
1155 Перебор — for (const FCurveDrawParams& DrawParams : DrawParamsArray)
1157   Цикл — for (int32 InterpolatingPointIndex = 1; InterpolatingPointIndex < DrawParams.InterpolatingPoints.Num(); InterpolatingPointIndex++)
1159     Объявляет — FVector2D InterpolatingPointPrev = DrawParams.InterpolatingPoints[InterpolatingPointIndex-1];
1160     Объявляет — FVector2D InterpolatingPointNext = DrawParams.InterpolatingPoints[InterpolatingPointIndex];
1161     Объявляет — FVector Start(InterpolatingPointPrev.X, InterpolatingPointPrev.Y, 0);
1162     Объявляет — FVector End(InterpolatingPointNext.X, InterpolatingPointNext.Y, 0);
1163     Объявляет — FVector StartToEnd = End - Start;
1165     Если (FMath::LineBoxIntersection(WidgetRectangleBox, Start, End, StartToEnd))
1167       Вызывает CurveIDs.Add(DrawParams.GetID())
1172 Объявляет — bool bPointsAdded = false;
1173 Перебор — for (const FCurveModelID& CurveID : CurveIDs)
1175   Если (const FCurveModel* Curve = CurveEditor->FindCurve(CurveID))
1177     Перебор — for (const FKeyHandle& KeyHandle : Curve->GetAllKeys())
1179       Вызывает OutPoints->Add(FCurvePointHandle(CurveID, ECurvePointType::Key, KeyHandle))
1180       Записывает в bPointsAdded значение true
1185 Возвращает bPointsAdded
```

<a id="sym-1021702"></a>

## SInteractiveCurveEditorView::UpdateCurveProximities

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1188 · function

```
void SInteractiveCurveEditorView::UpdateCurveProximities(FVector2D MousePixel)
```

AST · строки 1188–1293

```
1190 Объявляет — TOptional<FCurveModelID> PreviouslyHovered = GetHoveredCurve();
1192 Если (UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FCurveEditorCommands::Get().ScrubTime))
1194   Вызывает CurveProximities.Reset()
1195   Вызывает CachedToolTipData.Reset()
1197   Если (PreviouslyHovered.IsSet())
1199     Вызывает RefreshRetainer()
1201   Завершает вызов без значения
1204 Если (DragOperation.IsSet())
1207   Завершает вызов без значения
1210 Вызывает CurveProximities.Reset()
1211 Вызывает CachedToolTipData.Reset()
1213 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1214 Если (!CurveEditor)
1216   Завершает вызов без значения
1219 Объявляет — TOptional<FCurvePointHandle> MousePoint = HitPoint(MousePixel);
1220 Если (MousePoint.IsSet())
1224   Вызывает CurveProximities.Add(MakeTuple(MousePoint->CurveID, 0.f))
1226 Иначе
1226   Перебор — for (const TTuple<FCurveModelID, FCurveInfo>& Pair : CurveInfoByID)
1228     Объявляет — const FCurveModel* CurveModel = CurveEditor->FindCurve(Pair.Key);
1229     Если (!ensureAlways(CurveModel))
1231       Переходит к следующей итерации — continue;
1234     Объявляет — FCurveEditorScreenSpace CurveSpace = GetCurveSpace(Pair.Key);
1236     Объявляет — double MinMouseTime = CurveSpace.ScreenToSeconds(MousePixel.X - CurveViewConstants::HoverProximityThresholdPx);
1237     Объявляет — double MaxMouseTime = CurveSpace.ScreenToSeconds(MousePixel.X + CurveViewConstants::HoverProximityThresholdPx);
1238     Объявляет — double MouseValue = CurveSpace.ScreenToValue(MousePixel.Y);
1239     Объявляет — float PixelsPerOutput = CurveSpace.PixelsPerOutput();
1241     Объявляет — FVector2D MinPos(MousePixel.X - CurveViewConstants::HoverProximityThresholdPx, 0.0f);
1242     Объявляет — FVector2D MaxPos(MousePixel.X + CurveViewConstants::HoverProximityThresholdPx, 0.0f);
1244     Объявляет — double InputOffset = CurveModel->GetInputDisplayOffset();
1245     Объявляет — double MinEvalTime = MinMouseTime - InputOffset;
1246     Объявляет — double MaxEvalTime = MaxMouseTime - InputOffset;
1248     Объявляет — double MinValue = 0.0, MaxValue = 0.0;
1249     Если (CurveModel->Evaluate(MinEvalTime, MinValue) && CurveModel->Evaluate(MaxEvalTime, MaxValue))
1251       Записывает в MinPos.Y значение CurveSpace.ValueToScreen(MinValue)
1252       Записывает в MaxPos.Y значение CurveSpace.ValueToScreen(MaxValue)
1254       Объявляет — const float Distance = (FMath::ClosestPointOnSegment2D(MousePixel, MinPos, MaxPos) - MousePixel).Size();
1255       Если (Distance < CurveViewConstants::HoverProximityThresholdPx)
1257         Вызывает CurveProximities.Add(MakeTuple(Pair.Key, Distance))
1262 Вызывает Algo::SortBy(CurveProximities, [](TTuple<FCurveModelID, float> In) { return In.Get<1>(); })
1264 Объявляет — TOptional<FCurveModelID> NewHovered;
1265 Если (CurveProximities.Num() > 0)
1267   Записывает в NewHovered значение CurveProximities[0].Get<0>()
1270   Объявляет — const FCurveModel* HoveredCurve = CurveEditor->FindCurve(CurveProximities[0].Get<0>());
1271   Если (HoveredCurve)
1273     Объявляет — FCurveEditorScreenSpace CurveSpace = GetCurveSpace(CurveProximities[0].Get<0>());
1274     Объявляет — double MouseTime = CurveSpace.ScreenToSeconds(MousePixel.X) - HoveredCurve->GetInputDisplayOffset();
1275     Объявляет — double EvaluatedTime = CurveEditor->GetCurveSnapMetrics(CurveProximities[0].Get<0>()).SnapInputSeconds(MouseTime);
1277     Объявляет — double EvaluatedValue = 0.0;
1278     Вызывает HoveredCurve->Evaluate(EvaluatedTime, EvaluatedValue)
1280     Объявляет — FCachedToolTipData ToolTipData;
1281     Записывает в ToolTipData.Text значение FormatToolTipCurveName(*HoveredCurve)
1282     Записывает в ToolTipData.EvaluatedTime значение FormatToolTipTime(*HoveredCurve, EvaluatedTime)
1283     Записывает в ToolTipData.EvaluatedValue значение FormatToolTipValue(*HoveredCurve, EvaluatedValue)
1285     Записывает в CachedToolTipData значение ToolTipData
1289 Если (PreviouslyHovered != NewHovered)
1291   Вызывает RefreshRetainer()
```

<a id="sym-1021703"></a>

## SInteractiveCurveEditorView::UpdateCurveProximities::__anonae702c860402

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1262 · function

```
SInteractiveCurveEditorView::UpdateCurveProximities::__anonae702c860402(TTuple<FCurveModelID, float> In)
```

Лямбда AST · строки 1262–1262

```
1262 Захват лямбды — []
1262 Возвращает In.Get<1>()
```

<a id="sym-1021704"></a>

## SInteractiveCurveEditorView::FormatToolTipCurveName

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1295 · function

```
FText SInteractiveCurveEditorView::FormatToolTipCurveName(const FCurveModel & CurveModel) const
```

AST · строки 1295–1298

```
1297 Возвращает FText::Format(LOCTEXT("CurveEditorTooltipName", "Name: {0}"), CurveModel.GetLongDisplayName())
```

<a id="sym-1021705"></a>

## SInteractiveCurveEditorView::FormatToolTipTime

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1300 · function

```
FText SInteractiveCurveEditorView::FormatToolTipTime(const FCurveModel & CurveModel,double EvaluatedTime) const
```

AST · строки 1300–1303

```
1302 Возвращает FText::Format(LOCTEXT("CurveEditorTime", "Time: {0}"), EvaluatedTime)
```

<a id="sym-1021706"></a>

## SInteractiveCurveEditorView::FormatToolTipValue

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1305 · function

```
FText SInteractiveCurveEditorView::FormatToolTipValue(const FCurveModel & CurveModel,double EvaluatedValue) const
```

AST · строки 1305–1308

```
1307 Возвращает FText::Format(LOCTEXT("CurveEditorValue", "Value: {0}"), EvaluatedValue)
```

<a id="sym-1021707"></a>

## SInteractiveCurveEditorView::OnMouseEnter

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1310 · function

```
void SInteractiveCurveEditorView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1310–1320

```
1313 Если (!DragOperation.IsSet())
1315   Вызывает CurveProximities.Reset()
1316   Вызывает RefreshRetainer()
1319 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1021708"></a>

## SInteractiveCurveEditorView::OnMouseLeave

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1322 · function

```
void SInteractiveCurveEditorView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1322–1332

```
1325 Если (!DragOperation.IsSet())
1327   Вызывает CurveProximities.Reset()
1328   Вызывает RefreshRetainer()
1331 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-1021709"></a>

## SInteractiveCurveEditorView::OnMouseMove

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1334 · function

```
FReply SInteractiveCurveEditorView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1334–1371

```
1336 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1337 Объявляет — TSharedPtr<SCurveEditorPanel> EditorPanel = CurveEditor.IsValid() ? CurveEditor->GetPanel() : nullptr;
1338 Если (!CurveEditor || !EditorPanel)
1340   Возвращает FReply::Unhandled()
1344 Если (ActiveContextMenu.Pin())
1346   Возвращает FReply::Unhandled()
1350 Записывает в CachedMousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1352 Если (DragOperation.IsSet())
1354   Объявляет — FVector2D InitialPosition = DragOperation->GetInitialPosition();
1356   Если (!DragOperation->IsDragging() && DragOperation->AttemptDragStart(MouseEvent))
1358     Вызывает DragOperation->DragImpl->BeginDrag(InitialPosition, CachedMousePosition, MouseEvent)
1359     Возвращает FReply::Handled().CaptureMouse(AsShared())
1361   Иначе
1361     Если (DragOperation->IsDragging())
1363       Записывает в bHadMouseMovesThisTick значение true
1364       Вызывает DragOperation->DragImpl->Drag(InitialPosition, CachedMousePosition, MouseEvent)
1366   Возвращает FReply::Handled()
1370 Возвращает FReply::Unhandled()
```

<a id="sym-1021710"></a>

## SInteractiveCurveEditorView::OnFinishedPointerInput

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1373 · function

```
void SInteractiveCurveEditorView::OnFinishedPointerInput()
```

AST · строки 1373–1384

```
1376 Вызывает UpdateCurveProximities(CachedMousePosition)
1379 Если (bHadMouseMovesThisTick && DragOperation && DragOperation->IsDragging())
1381   Вызывает DragOperation->DragImpl->FinishedPointerInput()
1383 Записывает в bHadMouseMovesThisTick значение false
```

<a id="sym-1021711"></a>

## SInteractiveCurveEditorView::OnMouseWheel

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1386 · function

```
FReply SInteractiveCurveEditorView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1386–1430

```
1388 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1389 Если (!CurveEditor || bFixedOutputBounds)
1391   Возвращает FReply::Unhandled()
1394 Объявляет — FCurveEditorScreenSpace ViewSpace = GetViewSpace();
1396 Объявляет — FVector2D MousePixel = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
1397 Объявляет — double CurrentTime = ViewSpace.ScreenToSeconds(MousePixel.X);
1398 Объявляет — double CurrentValue = ViewSpace.ScreenToValue(MousePixel.Y);
1401 Если (DragOperation.IsSet())
1403   Объявляет — FVector2D InitialPosition = DragOperation->GetInitialPosition();
1404   Объявляет — FReply Reply = DragOperation->DragImpl->MouseWheel(InitialPosition, MousePixel, MouseEvent);
1405   Если (Reply.IsEventHandled())
1407     Возвращает Reply
1412 Если (CurveEditor->GetSettings()->GetZoomPosition() == ECurveEditorZoomPosition::CurrentTime)
1414   Если (CurveEditor->GetTimeSliderController().IsValid())
1416     Объявляет — FFrameTime ScrubPosition = CurveEditor->GetTimeSliderController()->GetScrubPosition();
1417     Объявляет — double PlaybackPosition = ScrubPosition / CurveEditor->GetTimeSliderController()->GetTickResolution();
1418     Если (CurveEditor->GetTimeSliderController()->GetViewRange().Contains(PlaybackPosition))
1420       Записывает в CurrentTime значение PlaybackPosition
1425 Объявляет — const double WheelMultiplier = CurveEditor->GetZoomScaleConfig().GetMouseWheelZoomMultiplierClamped();
1426 Объявляет — const double ZoomDelta = 1.0 - FMath::Clamp(0.1 * WheelMultiplier * MouseEvent.GetWheelDelta(), -0.9, 0.9);
1427 Вызывает ZoomAround(FVector2D(ZoomDelta, ZoomDelta), CurrentTime, CurrentValue)
1429 Возвращает FReply::Handled()
```

<a id="sym-1021712"></a>

## SInteractiveCurveEditorView::GetHoveredCurve

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1432 · function

```
TOptional<FCurveModelID> SInteractiveCurveEditorView::GetHoveredCurve() const
```

AST · строки 1432–1441

```
1434 Если (CurveProximities.Num() > 0 && CurveProximities[0].Get<0>().IsValid())
1437   Возвращает CurveProximities[0].Get<0>()
1440 Возвращает TOptional<FCurveModelID>()
```

<a id="sym-1021713"></a>

## SInteractiveCurveEditorView::IsToolTipEnabled

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1443 · function

```
bool SInteractiveCurveEditorView::IsToolTipEnabled() const
```

AST · строки 1443–1452

```
1445 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1446 Если (CurveEditor)
1448   Возвращает (CachedToolTipData.IsSet() && CurveEditor->GetSettings()->GetShowCurveEditorCurveToolTips())
1451 Возвращает false
```

<a id="sym-1021714"></a>

## SInteractiveCurveEditorView::GetToolTipCurveName

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1454 · function

```
FText SInteractiveCurveEditorView::GetToolTipCurveName() const
```

AST · строки 1454–1457

```
1456 Возвращает CachedToolTipData.IsSet() ? CachedToolTipData->Text : FText()
```

<a id="sym-1021715"></a>

## SInteractiveCurveEditorView::GetToolTipTimeText

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1459 · function

```
FText SInteractiveCurveEditorView::GetToolTipTimeText() const
```

AST · строки 1459–1462

```
1461 Возвращает CachedToolTipData.IsSet() ? CachedToolTipData->EvaluatedTime : FText()
```

<a id="sym-1021716"></a>

## SInteractiveCurveEditorView::GetToolTipValueText

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1464 · function

```
FText SInteractiveCurveEditorView::GetToolTipValueText() const
```

AST · строки 1464–1467

```
1466 Возвращает CachedToolTipData.IsSet() ? CachedToolTipData->EvaluatedValue : FText()
```

<a id="sym-1021717"></a>

## SInteractiveCurveEditorView::GetTangentValue

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1469 · function

```
double SInteractiveCurveEditorView::GetTangentValue(const double InTime,const double InValue,FCurveModel * CurveToAddTo,double DeltaTime) const
```

AST · строки 1469–1495

```
1472 Объявляет — double TargetTime = InTime + DeltaTime;
1473 Объявляет — double TargetValue = 0.0;
1474 Вызывает CurveToAddTo->Evaluate(TargetTime, TargetValue)
1475 Объявляет — double TangentValue = (TargetValue - InValue) / FMath::Abs(DeltaTime);
1476 Объявляет — double PrevTangent = DBL_MAX;
1477 Объявляет — int32 Count = 10;
1481 Цикл с условием — while (!FMath::IsNearlyEqual(FMath::Abs(TangentValue), FMath::Abs(PrevTangent)) && Count > 0)
1484   Записывает в PrevTangent значение TangentValue
1485   Обновляет DeltaTime операцией /= с 2.0
1486   Записывает в TargetTime значение InTime + DeltaTime
1489   Вызывает CurveToAddTo->Evaluate(TargetTime, TargetValue)
1490   Записывает в TangentValue значение (TargetValue - InValue) / FMath::Abs(DeltaTime)
1492   Операция — --Count
1494 Возвращает TangentValue
```

<a id="sym-1021718"></a>

## SInteractiveCurveEditorView::HandleDirectKeySelectionByMouse

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1497 · function

```
void SInteractiveCurveEditorView::HandleDirectKeySelectionByMouse(TSharedPtr<FCurveEditor> CurveEditor,const FPointerEvent & MouseEvent,TOptional<FCurvePointHandle> MouseDownPoint)
```

AST · строки 1497–1609

```
1499 Если (!MouseDownPoint.IsSet())
1501   Вызывает CurveEditor->GetSelection().Clear()
1502   Завершает вызов без значения
1505 Объявляет — const bool bIsShiftDown = MouseEvent.IsShiftDown();
1506 Объявляет — const bool bIsAltDown = MouseEvent.IsAltDown();
1507 Объявляет — const bool bIsControlDown = MouseEvent.IsControlDown();
1509 Если (bIsShiftDown)
1511   Вызывает CurveEditor->GetSelection().Add(MouseDownPoint.GetValue())
1513 Иначе
1513   Если (bIsAltDown)
1515     Вызывает CurveEditor->GetSelection().Remove(MouseDownPoint.GetValue())
1517   Иначе
1517     Если (bIsControlDown)
1519       Вызывает CurveEditor->GetSelection().Toggle(MouseDownPoint.GetValue())
1521     Иначе
1523       Объявляет — const bool bKeySelected = CurveEditor->GetSelection().Contains(MouseDownPoint->CurveID, MouseDownPoint->KeyHandle, ECurvePointType::Key);
1524       Объявляет — const bool bLeaveTangentSelected = CurveEditor->GetSelection().Contains(MouseDownPoint->CurveID, MouseDownPoint->KeyHandle, ECurvePointType::LeaveTangent);
1525       Объявляет — const bool bArriveTangentSelected = CurveEditor->GetSelection().Contains(MouseDownPoint->CurveID, MouseDownPoint->KeyHandle, ECurvePointType::ArriveTangent);
1527       Если (bKeySelected || bLeaveTangentSelected || bArriveTangentSelected)
1530         Если (MouseDownPoint->PointType == ECurvePointType::LeaveTangent)
1532           Объявляет — TArray<FCurvePointHandle> CurvePointHandles;
1533           Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
1535             Перебор — for (FKeyHandle Handle : Pair.Value.AsArray())
1538               Если (Pair.Value.PointType(Handle) != ECurvePointType::ArriveTangent)
1540                 Объявляет — FCurvePointHandle CurvePointHandle(Pair.Key, MouseDownPoint->PointType, Handle);
1541                 Вызывает CurvePointHandles.Add(CurvePointHandle)
1546           Если (!bLeaveTangentSelected)
1548             Вызывает CurveEditor->GetSelection().Clear()
1550           Перебор — for (FCurvePointHandle CurvePointHandle : CurvePointHandles)
1552             Вызывает CurveEditor->GetSelection().Add(CurvePointHandle)
1554           Вызывает CurveEditor->GetSelection().Add(MouseDownPoint.GetValue())
1556         Иначе
1556           Если (MouseDownPoint->PointType == ECurvePointType::ArriveTangent)
1558             Объявляет — TArray<FCurvePointHandle> CurvePointHandles;
1559             Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
1561               Перебор — for (FKeyHandle Handle : Pair.Value.AsArray())
1564                 Если (Pair.Value.PointType(Handle) != ECurvePointType::LeaveTangent)
1566                   Объявляет — FCurvePointHandle CurvePointHandle(Pair.Key, MouseDownPoint->PointType, Handle);
1567                   Вызывает CurvePointHandles.Add(CurvePointHandle)
1572             Если (!bArriveTangentSelected)
1574               Вызывает CurveEditor->GetSelection().Clear()
1576             Перебор — for (FCurvePointHandle CurvePointHandle : CurvePointHandles)
1578               Вызывает CurveEditor->GetSelection().Add(CurvePointHandle)
1580             Вызывает CurveEditor->GetSelection().Add(MouseDownPoint.GetValue())
1582           Иначе
1582             Если (MouseDownPoint->PointType == ECurvePointType::Key && !bKeySelected)
1584               Объявляет — TArray<FCurvePointHandle> CurvePointHandles;
1585               Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
1587                 Перебор — for (FKeyHandle Handle : Pair.Value.AsArray())
1589                   Объявляет — FCurvePointHandle CurvePointHandle(Pair.Key, MouseDownPoint->PointType, Handle);
1590                   Вызывает CurvePointHandles.Add(CurvePointHandle)
1594               Вызывает CurveEditor->GetSelection().Clear()
1595               Перебор — for (FCurvePointHandle CurvePointHandle : CurvePointHandles)
1597                 Вызывает CurveEditor->GetSelection().Add(CurvePointHandle)
1599               Вызывает CurveEditor->GetSelection().Add(MouseDownPoint.GetValue())
1603       Иначе
1605         Вызывает CurveEditor->GetSelection().Clear()
1606         Вызывает CurveEditor->GetSelection().Add(MouseDownPoint.GetValue())
```

<a id="sym-1021719"></a>

## SInteractiveCurveEditorView::OnMouseButtonDown

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1611 · function

```
FReply SInteractiveCurveEditorView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1611–1783

```
1613 Объявляет — using namespace UE::CurveEditor;
1615 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1616 Объявляет — TSharedPtr<SCurveEditorPanel> EditorPanel = CurveEditor.IsValid() ? CurveEditor->GetPanel() : nullptr;
1617 Если (!CurveEditor || !EditorPanel)
1619   Возвращает FReply::Unhandled()
1622 Объявляет — FVector2D MousePixel = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
1625 Записывает в CachedMousePosition значение MousePixel
1628 Вызывает RebindContextualActions(MousePixel)
1631 Если (CurveEditor->GetSettings()->AllowMouseEdit(MouseEvent))
1634   Объявляет — TOptional<FCurvePointHandle> NewPoint;
1636   Объявляет — TUniquePtr<FScopedTransaction> RootTransaction;
1639   Если (TOptional<FCurveModelID> HoveredCurve = GetHoveredCurve())
1642     Объявляет — const bool bDraggingKeys = MouseEvent.IsShiftDown() && !CurveEditor->GetSelection().GetAll().IsEmpty();
1645     Объявляет — const bool bKeyAlreadyExists = HitPoint(MousePixel).IsSet();
1647     Объявляет — FCurveModel* CurveToAddTo = CurveEditor->FindCurve(HoveredCurve.GetValue());
1648     Если (CurveToAddTo && !CurveToAddTo->IsReadOnly() && !bDraggingKeys && !bKeyAlreadyExists && CurveEditor->GetSettings()->GetMiddleMouseButtonAddsKey())
1651       Записывает в RootTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("InsertAndMove", "Insert and Move Key"))
1652       Объявляет — const FScopedSelectionChange SelectionChange(CurveEditor);
1653       Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(CurveEditor, *HoveredCurve, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::AddKeys) );
1657       Объявляет — FCurveEditorScreenSpace CurveSpace = GetCurveSpace(HoveredCurve.GetValue());
1658       Объявляет — double MouseTime = CurveSpace.ScreenToSeconds(MousePixel.X);
1659       Объявляет — double MouseValue = CurveSpace.ScreenToValue(MousePixel.Y);
1661       Объявляет — FKeyAttributes KeyAttributes = GetDefaultKeyAttributesForCurveTime(*CurveEditor, *CurveToAddTo, MouseTime);
1663       Объявляет — FCurveSnapMetrics SnapMetrics = CurveEditor->GetCurveSnapMetrics(HoveredCurve.GetValue());
1664       Записывает в MouseTime значение SnapMetrics.SnapInputSeconds(MouseTime)
1665       Записывает в MouseValue значение SnapMetrics.SnapOutput(MouseValue)
1668       Если (MouseEvent.IsControlDown())
1670         Вызывает KeyAttributes.SetTangentMode(RCTM_User)
1673         Объявляет — double DeltaTime = 0.1;
1676         Вызывает CurveToAddTo->Evaluate(MouseTime, MouseValue)
1679         Объявляет — double RightTangent = GetTangentValue(MouseTime, MouseValue, CurveToAddTo, DeltaTime);
1680         Вызывает KeyAttributes.SetLeaveTangent(RightTangent)
1683         Объявляет — double LeftTangent = GetTangentValue(MouseTime, MouseValue, CurveToAddTo, -DeltaTime);
1684         Вызывает KeyAttributes.SetArriveTangent(LeftTangent)
1689       Объявляет — double CurveOutputMin = 0, CurveOutputMax = 1;
1690       Вызывает CurveToAddTo->GetValueRange(CurveOutputMin, CurveOutputMax)
1691       Если (CurveOutputMin == CurveOutputMax)
1693         Записывает в MouseValue значение CurveOutputMin
1697       Объявляет — TOptional<FKeyHandle> NewKey = CurveToAddTo->AddKey(FKeyPosition(MouseTime, MouseValue), KeyAttributes);
1698       Если (NewKey.IsSet())
1700         Записывает в NewPoint значение FCurvePointHandle(HoveredCurve.GetValue(), ECurvePointType::Key, NewKey.GetValue())
1702         Вызывает CurveEditor->GetSelection().Clear()
1703         Вызывает CurveEditor->GetSelection().Add(NewPoint.GetValue())
1705       Иначе
1707         Вызывает RootTransaction->Cancel()
1708         Вызывает RootTransaction.Reset()
1714   Объявляет — ECurvePointType PointType = ECurvePointType::Key;
1715   Если (!NewPoint.IsSet())
1717     Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
1719       Перебор — for (FKeyHandle Handle : Pair.Value.AsArray())
1721         Если (Pair.Value.Contains(Handle, ECurvePointType::ArriveTangent) || Pair.Value.Contains(Handle, ECurvePointType::LeaveTangent))
1723           Записывает в PointType значение ECurvePointType::ArriveTangent
1724           Выходит из ближайшего цикла или switch — break;
1730   Записывает в DragOperation значение FCurveEditorDelayedDrag(MousePixel, MouseEvent.GetEffectingButton())
1731   Записывает в DragOperation->DragImpl значение CreateAndInitializeKeyDrag(*CurveEditor, PointType, NewPoint)
1734   Записывает в DragOperation->Transaction значение RootTransaction ? MoveTemp(RootTransaction) : CreateKeyOperationTransaction(*CurveEditor, PointType)
1736   Возвращает FReply::Handled().PreventThrottling()
1739 Иначе
1739   Если (MouseEvent.IsAltDown() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
1741     Записывает в DragOperation значение FCurveEditorDelayedDrag(MousePixel, MouseEvent.GetEffectingButton())
1742     Записывает в DragOperation->DragImpl значение MakeUnique<FCurveEditorDragOperation_Zoom>(CurveEditor.Get(), SharedThis(this))
1743     Возвращает FReply::Handled()
1745   Иначе
1745     Если (CurveEditor->GetSettings()->AllowMousePan(MouseEvent))
1747       Если (!bFixedOutputBounds)
1749         Записывает в DragOperation значение FCurveEditorDelayedDrag(MousePixel, MouseEvent.GetEffectingButton())
1750         Записывает в DragOperation->DragImpl значение MakeUnique<FCurveEditorDragOperation_PanView>(CurveEditor.Get(), SharedThis(this))
1751         Возвращает FReply::Handled()
1755 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1758   Объявляет — TOptional<FCurvePointHandle> MouseDownPoint = HitPoint(MousePixel);
1759   Если (MouseDownPoint.IsSet())
1761     Если (FCurveModel* CurveModel = CurveEditor->FindCurve(MouseDownPoint->CurveID))
1763       Если (!CurveModel->IsReadOnly())
1767         Объявляет — const FScopedSelectionChange Transaction(WeakCurveEditor, LOCTEXT("ClickKey", "Click Key"));
1768         Вызывает HandleDirectKeySelectionByMouse(CurveEditor, MouseEvent, MouseDownPoint)
1770         Записывает в DragOperation значение FCurveEditorDelayedDrag(MousePixel, MouseEvent.GetEffectingButton())
1771         Записывает в DragOperation->DragImpl значение CreateAndInitializeKeyDrag(*CurveEditor, MouseDownPoint->PointType, MouseDownPoint)
1773         Записывает в DragOperation->Transaction значение CreateKeyOperationTransaction(*CurveEditor, MouseDownPoint->PointType)
1775         Возвращает FReply::Handled().PreventThrottling()
1782 Возвращает FReply::Unhandled()
```

<a id="sym-1021720"></a>

## SInteractiveCurveEditorView::OnMouseCaptureLost

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1785 · function

```
void SInteractiveCurveEditorView::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 1785–1801

```
1789 Ветка препроцессора — #if WITH_EDITOR
1790   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([WeakThis = StaticCastWeakPtr<SInteractiveCurveEditorView>(AsWeak())]() { if (TSharedPtr<SInteractiveCurveEditorView> This = WeakThis.Pin()) { if (!This->HasMouseCapture()) { This->DragOperation.Reset(); } } })
```

<a id="sym-1021721"></a>

## SInteractiveCurveEditorView::OnMouseCaptureLost::__anonae702c860502

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1791 · function

```
SInteractiveCurveEditorView::OnMouseCaptureLost::__anonae702c860502()
```

Лямбда AST · строки 1791–1799

```
1790 Захват лямбды — [WeakThis = StaticCastWeakPtr<SInteractiveCurveEditorView>(AsWeak())]
1792 Если (TSharedPtr<SInteractiveCurveEditorView> This = WeakThis.Pin())
1794   Если (!This->HasMouseCapture())
1796     Вызывает This->DragOperation.Reset()
```

<a id="sym-1021722"></a>

## SInteractiveCurveEditorView::OnMouseButtonUp

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1803 · function

```
FReply SInteractiveCurveEditorView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1803–1920

```
1805 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1806 Объявляет — TSharedPtr<SCurveEditorPanel> EditorPanel = CurveEditor.IsValid() ? CurveEditor->GetPanel() : nullptr;
1807 Если (!CurveEditor || !EditorPanel)
1809   Возвращает FReply::Unhandled()
1812 Объявляет — const bool bDragOperationWasSet = DragOperation.IsSet();
1813 Объявляет — const bool bWasDragging = DragOperation.IsSet() && DragOperation->IsDragging();
1814 Объявляет — FVector2D MousePosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
1815 Если (bWasDragging)
1817   Объявляет — FVector2D InitialPosition = DragOperation->GetInitialPosition();
1818   Вызывает DragOperation->DragImpl->EndDrag(InitialPosition, MousePosition, MouseEvent)
1820   Вызывает DragOperation.Reset()
1821   Возвращает FReply::Handled().ReleaseMouseCapture()
1824 Вызывает DragOperation.Reset()
1827 Если (!bWasDragging && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1829   Объявляет — const bool bIsShiftDown = MouseEvent.IsShiftDown();
1830   Объявляет — const bool bIsAltDown = MouseEvent.IsAltDown();
1831   Объявляет — const bool bIsControlDown = MouseEvent.IsControlDown();
1834   Объявляет — TOptional<FCurveModelID> HitCurve = GetHoveredCurve();
1835   Если (!HitPoint(MousePosition).IsSet() && HitCurve.IsSet())
1837     Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(HitCurve.GetValue());
1838     Объявляет — const TArray<FKeyHandle> KeyHandles = CurveModel->GetAllKeys();
1841     Объявляет — const FCurveEditorSelection& CurrentSelection = CurveEditor->GetSelection();
1842     Объявляет — const FKeyHandleSet* CurveKeys = CurrentSelection.FindForCurve(HitCurve.GetValue());
1843     Объявляет — const int32 NumCurveKeysSelected = CurveKeys ? CurveKeys->Num() : 0;
1845     Объявляет — bool bWouldChangeSelection;
1846     Если (bIsShiftDown)
1848       Записывает в bWouldChangeSelection значение NumCurveKeysSelected < KeyHandles.Num()
1850     Иначе
1850       Если (bIsAltDown)
1852         Записывает в bWouldChangeSelection значение NumCurveKeysSelected > 0
1854       Иначе
1854         Если (bIsControlDown)
1856           Записывает в bWouldChangeSelection значение KeyHandles.Num() > 0
1858         Иначе
1860           Записывает в bWouldChangeSelection значение CurrentSelection.Count() != KeyHandles.Num() || NumCurveKeysSelected != KeyHandles.Num()
1863     Если (bWouldChangeSelection)
1865       Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(WeakCurveEditor, LOCTEXT("ClickCurve", "Click Curve"));
1868       Если (bIsShiftDown)
1870         Вызывает CurveEditor->GetSelection().Add(HitCurve.GetValue(), ECurvePointType::Key, KeyHandles)
1872       Иначе
1872         Если (bIsAltDown)
1874           Вызывает CurveEditor->GetSelection().Remove(HitCurve.GetValue(), ECurvePointType::Key, KeyHandles)
1876         Иначе
1876           Если (bIsControlDown)
1878             Вызывает CurveEditor->GetSelection().Toggle(HitCurve.GetValue(), ECurvePointType::Key, KeyHandles)
1880           Иначе
1882             Вызывает CurveEditor->GetSelection().Clear()
1883             Вызывает CurveEditor->GetSelection().Add(HitCurve.GetValue(), ECurvePointType::Key, KeyHandles)
1887     Возвращает FReply::Handled()
1892 Если (!bWasDragging && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1894   Объявляет — FVector2D MousePixel = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
1895   Объявляет — TOptional<FCurvePointHandle> MouseDownPoint = HitPoint(MousePixel);
1897   Если (MouseDownPoint.IsSet())
1899     Если (FCurveModel* CurveModel = CurveEditor->FindCurve(MouseDownPoint->CurveID))
1901       Если (!CurveModel->IsReadOnly())
1903         Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(WeakCurveEditor, LOCTEXT("ClickKey", "Click Key"));
1904         Вызывает HandleDirectKeySelectionByMouse(CurveEditor, MouseEvent, MouseDownPoint)
1909   Вызывает CreateContextMenu(MyGeometry, MouseEvent)
1910   Возвращает FReply::Handled()
1914 Если (HitPoint(MousePosition) || GetHoveredCurve())
1916   Возвращает FReply::Handled()
1919 Возвращает FReply::Unhandled()
```

<a id="sym-1021723"></a>

## SInteractiveCurveEditorView::CreateContextMenu

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1922 · function

```
void SInteractiveCurveEditorView::CreateContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1922–1956

```
1924 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1925 Объявляет — TSharedPtr<SCurveEditorPanel> EditorPanel = CurveEditor.IsValid() ? CurveEditor->GetPanel() : nullptr;
1926 Если (!CurveEditor || !EditorPanel)
1928   Завершает вызов без значения
1931 Объявляет — FVector2D MousePosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
1933 Объявляет — TOptional<FCurvePointHandle> MouseUpPoint = HitPoint(MousePosition);
1938 Вызывает UpdateCurveProximities(MousePosition)
1941 Вызывает RebindContextualActions(MousePosition)
1948 Объявляет — const bool bCloseAfterSelection = true;
1949 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, EditorPanel->GetCommands());
1951 Вызывает BuildContextMenu(MenuBuilder, MouseUpPoint, GetHoveredCurve())
1954 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1955 Записывает в ActiveContextMenu значение FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-1021724"></a>

## SInteractiveCurveEditorView::BuildContextMenu

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1958 · function

```
void SInteractiveCurveEditorView::BuildContextMenu(FMenuBuilder & MenuBuilder,TOptional<FCurvePointHandle> ClickedPoint,TOptional<FCurveModelID> HoveredCurveID)
```

AST · строки 1958–1965

```
1960 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1961 Если (CurveEditor)
1963   Вызывает FCurveEditorContextMenu::BuildMenu(MenuBuilder, CurveEditor.ToSharedRef(), ClickedPoint, HoveredCurveID)
```

<a id="sym-1021725"></a>

## SInteractiveCurveEditorView::HitPoint

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 1967 · function

```
TOptional<FCurvePointHandle> SInteractiveCurveEditorView::HitPoint(FVector2D MousePixel) const
```

AST · строки 1967–2018

```
1969 Если (!WeakCurveEditor.IsValid())
1971   Возвращает TOptional<FCurvePointHandle>()
1973 Объявляет — const TSharedRef<FCurveEditor> CurveEditor = WeakCurveEditor.Pin().ToSharedRef();
1976 Объявляет — TOptional<FCurvePointHandle> HitPoint;
1977 Объявляет — TOptional<float> ClosestDistance;
1979 Объявляет — TOptional<FCurveModelID> HoveredCurve = GetHoveredCurve();
1981 Объявляет — const TArray<FCurveDrawParams>& DrawParamsArray = CurveDrawParamsCache->GetCurveDrawParams();
1984 Перебор — for (const FCurveDrawParams& DrawParams : DrawParamsArray)
1986   Объявляет — const FCurveModelID& ModelID = DrawParams.GetID();
1989   Если (HoveredCurve.IsSet() && ModelID != HoveredCurve.GetValue())
1991     Переходит к следующей итерации — continue;
1994   Цикл — for (int32 PointIndex = 0; PointIndex < DrawParams.Points.Num(); PointIndex++)
1996     Объявляет — const FCurvePointInfo& Point = DrawParams.Points[PointIndex];
1997     Объявляет — const FKeyDrawInfo& PointDrawInfo = DrawParams.GetKeyDrawInfo(Point.Type, PointIndex);
2001     Объявляет — FVector2D HitTestSize = PointDrawInfo.ScreenSize + FVector2D(4.f, 4.f);
2003     Объявляет — FSlateRect KeyRect = FSlateRect::FromPointAndExtent(Point.ScreenPosition - (HitTestSize / 2.f), HitTestSize);
2005     Если (KeyRect.ContainsPoint(MousePixel))
2007       Объявляет — float DistanceSquared = (KeyRect.GetCenter() - MousePixel).SizeSquared();
2008       Если (DistanceSquared <= ClosestDistance.Get(DistanceSquared))
2010         Записывает в ClosestDistance значение DistanceSquared
2011         Записывает в HitPoint значение FCurvePointHandle(DrawParams.GetID(), Point.Type, Point.KeyHandle)
2017 Возвращает HitPoint
```

<a id="sym-1021726"></a>

## SInteractiveCurveEditorView::RebindContextualActions

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2020 · function

```
void SInteractiveCurveEditorView::RebindContextualActions(FVector2D InMousePosition)
```

AST · строки 2020–2066

```
2022 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2023 Объявляет — TSharedPtr<SCurveEditorPanel> CurveEditorPanel = CurveEditor.IsValid() ? CurveEditor->GetPanel() : nullptr;
2024 Если (!CurveEditorPanel)
2026   Завершает вызов без значения
2029 Объявляет — TSharedPtr<FUICommandList> CommandList = CurveEditorPanel->GetCommands();
2031 Вызывает CommandList->UnmapAction(FCurveEditorCommands::Get().AddKeyHovered)
2032 Вызывает CommandList->UnmapAction(FCurveEditorCommands::Get().PasteKeysHovered)
2033 Вызывает CommandList->UnmapAction(FCurveEditorCommands::Get().AddKeyToAllCurves)
2034 Вызывает CommandList->UnmapAction(FCurveEditorCommands::Get().AddKeyToSelectedCurves)
2035 Вызывает CommandList->UnmapAction(FCurveEditorCommands::Get().ResetKeysToDefaultValues)
2036 Вызывает CommandList->UnmapAction(FCurveEditorCommands::Get().BufferVisibleCurves)
2037 Вызывает CommandList->UnmapAction(FCurveEditorCommands::Get().SwapBufferedCurves)
2038 Вызывает CommandList->UnmapAction(FCurveEditorCommands::Get().ApplyBufferedCurves)
2041 Объявляет — TOptional<FCurveModelID> HoveredCurve = GetHoveredCurve();
2042 Если (HoveredCurve.IsSet())
2044   Объявляет — TSet<FCurveModelID> HoveredCurveSet;
2045   Вызывает HoveredCurveSet.Add(HoveredCurve.GetValue())
2047   Вызывает CommandList->MapAction(FCurveEditorCommands::Get().AddKeyHovered, FExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::AddKeyAtMousePosition, HoveredCurveSet))
2048   Вызывает CommandList->MapAction(FCurveEditorCommands::Get().PasteKeysHovered, FExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::PasteKeys, HoveredCurveSet))
2051 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().AddKeyToAllCurves, FExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::AddKeyAtScrubTime, false))
2053 Вызывает CommandList->MapAction( FCurveEditorCommands::Get().AddKeyToSelectedCurves, FExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::AddKeyAtScrubTime, true /*use selection*/))
2057 Вызывает CommandList->MapAction( FCurveEditorCommands::Get().ResetKeysToDefaultValues, FExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::ResetKeysToDefaultValues, true /*use selection*/))
2063 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().BufferVisibleCurves, FExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::BufferCurves), FCanExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::CanBufferedCurves))
2064 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SwapBufferedCurves, FExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::ApplyBufferCurves, true), FCanExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::CanApplyBufferedCurves))
2065 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ApplyBufferedCurves, FExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::ApplyBufferCurves, false), FCanExecuteAction::CreateSP(this, &SInteractiveCurveEditorView::CanApplyBufferedCurves))
```

<a id="sym-1021727"></a>

## SInteractiveCurveEditorView::BufferCurves

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2068 · function

```
void SInteractiveCurveEditorView::BufferCurves()
```

AST · строки 2068–2081

```
2070 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2071 Если (CurveEditor.IsValid())
2073   Вызывает CurveEditor->AddBufferedCurves(CurveEditor->GetSelectionFromTreeAndKeys())
2076   Если (CurveEditor->GetSettings()->GetShowBufferedCurves())
2078     Вызывает RefreshRetainer()
```

<a id="sym-1021728"></a>

## SInteractiveCurveEditorView::ApplyBufferCurves

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2083 · function

```
void SInteractiveCurveEditorView::ApplyBufferCurves(const bool bSwapBufferCurves)
```

AST · строки 2083–2090

```
2085 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2086 Если (CurveEditor.IsValid())
2088   Вызывает CurveEditor->ApplyBufferedCurves(CurveEditor->GetSelectionFromTreeAndKeys(), bSwapBufferCurves)
```

<a id="sym-1021729"></a>

## SInteractiveCurveEditorView::CanBufferedCurves

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2092 · function

```
bool SInteractiveCurveEditorView::CanBufferedCurves() const
```

AST · строки 2092–2101

```
2094 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2095 Если (CurveEditor.IsValid())
2097   Возвращает CurveEditor->GetSelectionFromTreeAndKeys().Num() > 0
2100 Возвращает false
```

<a id="sym-1021730"></a>

## SInteractiveCurveEditorView::CanApplyBufferedCurves

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2103 · function

```
bool SInteractiveCurveEditorView::CanApplyBufferedCurves() const
```

AST · строки 2103–2112

```
2105 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2106 Если (CurveEditor.IsValid())
2108   Возвращает CurveEditor->GetSelectionFromTreeAndKeys().Num() > 0 && CurveEditor->GetBufferedCurves().Num() > 0
2111 Возвращает false
```

<a id="sym-1021731"></a>

## SInteractiveCurveEditorView::GetDefaultKeyAttributesForCurveTime

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2114 · function

```
FKeyAttributes SInteractiveCurveEditorView::GetDefaultKeyAttributesForCurveTime(const FCurveEditor & CurveEditor,const FCurveModel & CurveModel,double EvalTime) const
```

AST · строки 2114–2139

```
2116 Объявляет — FKeyAttributes KeyAttributes = CurveEditor.GetDefaultKeyAttribute().Get();
2119 Объявляет — TPair<ERichCurveInterpMode, ERichCurveTangentMode> Modes = CurveModel.GetInterpolationMode( EvalTime, KeyAttributes.HasInterpMode() ? KeyAttributes.GetInterpMode() : RCIM_Linear, KeyAttributes.HasTangentMode() ? KeyAttributes.GetTangentMode() : RCTM_Auto );
2125 Если (const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>())
2127   Если (Settings->GetCubicAddKeyPrefersUserTangent())
2129     Если (Modes.Key == RCIM_Cubic)
2131       Записывает в Modes.Value значение RCTM_User
2135 Вызывает KeyAttributes.SetInterpMode(Modes.Key)
2136 Вызывает KeyAttributes.SetTangentMode(Modes.Value)
2138 Возвращает KeyAttributes
```

<a id="sym-1021732"></a>

## SInteractiveCurveEditorView::ResetKeysToDefaultValues

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2141 · function

```
void SInteractiveCurveEditorView::ResetKeysToDefaultValues(bool bUseSelection)
```

AST · строки 2141–2197

```
2143 Объявляет — using namespace UE::CurveEditor;
2145 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2146 Если (!CurveEditor.IsValid())
2148   Завершает вызов без значения
2151 Объявляет — TSet<FCurveModelID> CurvesToReset;
2152 Если (bUseSelection == false)
2154   Записывает в CurvesToReset значение CurveEditor->GetEditedCurves()
2156 Иначе
2158   Перебор — for (const auto& Pair : CurveEditor->GetSelection().GetAll())
2160     Вызывает CurvesToReset.Add(Pair.Key)
2164 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetKeysToDefaultValues", "Set Default Value"));
2165 Объявляет — FScopedSelectionChange SelectionChange(WeakCurveEditor);
2166 Объявляет — FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(WeakCurveEditor, CurvesToReset, ECurveChangeFlags::MoveKeys) );
2170 Объявляет — FCurveEditorSelection& Selection = CurveEditor->GetSelection();
2171 Объявляет — TArray<FKeyHandle> KeyHandles;
2172 Объявляет — TArray<FKeyPosition> SelectedKeyPositions;
2173 Перебор — for (FCurveModelID CurveID : CurvesToReset)
2175   Если (FCurveModel* CurveModel = CurveEditor->FindCurve(CurveID))
2177     Если (CurveModel->HasDefaultValue())
2179       Объявляет — double DefaultValue = CurveModel->GetDefaultValue();
2180       Если (const FKeyHandleSet* SelectionSet = Selection.FindForCurve(CurveID))
2182         Если (SelectionSet->Num() > 0)
2184           Записывает в KeyHandles значение SelectionSet->AsArray()
2185           Вызывает SelectedKeyPositions.SetNum(KeyHandles.Num())
2186           Вызывает CurveModel->GetKeyPositions(KeyHandles, SelectedKeyPositions)
2187           Перебор — for (FKeyPosition &Key : SelectedKeyPositions)
2189             Записывает в Key.OutputValue значение DefaultValue
2191           Вызывает CurveModel->SetKeyPositions(KeyHandles, SelectedKeyPositions)
```

<a id="sym-1021733"></a>

## SInteractiveCurveEditorView::AddKeyAtScrubTime

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2200 · function

```
void SInteractiveCurveEditorView::AddKeyAtScrubTime(bool bUseSelection)
```

AST · строки 2200–2232

```
2202 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2203 Если (!CurveEditor.IsValid())
2205   Завершает вызов без значения
2208 Объявляет — TSet<FCurveModelID> CurvesToAddTo;
2209 Если (bUseSelection == false)
2211   Записывает в CurvesToAddTo значение CurveEditor->GetEditedCurves()
2213 Иначе
2215   Перебор — for (const auto& Pair : CurveEditor->GetSelection().GetAll())
2217     Вызывает CurvesToAddTo.Add(Pair.Key)
2222 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
2223 Если (!TimeSliderController)
2225   Вызывает AddKeyAtMousePosition(CurvesToAddTo)
2226   Завершает вызов без значения
2230 Объявляет — double ScrubTime = TimeSliderController->GetScrubPosition() / TimeSliderController->GetTickResolution();
2231 Вызывает AddKeyAtTime(CurvesToAddTo, ScrubTime)
```

<a id="sym-1021734"></a>

## SInteractiveCurveEditorView::AddKeyAtMousePosition

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2234 · function

```
void SInteractiveCurveEditorView::AddKeyAtMousePosition(TSet<FCurveModelID> ForCurves)
```

AST · строки 2234–2245

```
2236 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2237 Если (!CurveEditor.IsValid())
2239   Завершает вызов без значения
2243 Объявляет — double MouseTime = GetViewSpace().ScreenToSeconds(CachedMousePosition.X);
2244 Вызывает AddKeyAtTime(ForCurves, MouseTime)
```

<a id="sym-1021735"></a>

## SInteractiveCurveEditorView::AddKeyAtTime

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2247 · function

```
void SInteractiveCurveEditorView::AddKeyAtTime(const TSet<FCurveModelID> & ToCurves,double InTime)
```

AST · строки 2247–2350

```
2249 Объявляет — using namespace UE::CurveEditor;
2251 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2252 Если (!CurveEditor.IsValid())
2254   Завершает вызов без значения
2257 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddKeyAtTime", "Add Key"));
2258 Объявляет — FScopedSelectionChange SelectionChange(WeakCurveEditor);
2259 Объявляет — FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(WeakCurveEditor, ToCurves, ECurveChangeFlags::AddKeys) );
2263 Объявляет — bool bAddedKey = false;
2266 Вызывает CurveEditor->GetSelection().Clear()
2268 Перебор — for (const FCurveModelID& CurveModelID : ToCurves)
2270   Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(CurveModelID);
2271   Вызывает check(CurveModel)
2273   Если (CurveModel->IsReadOnly())
2275     Переходит к следующей итерации — continue;
2279   Объявляет — FCurveSnapMetrics SnapMetrics = CurveEditor->GetCurveSnapMetrics(CurveModelID);
2280   Объявляет — double SnappedTime = SnapMetrics.SnapInputSeconds(InTime);
2283   Объявляет — double EvalTime = SnappedTime - CurveModel->GetInputDisplayOffset();
2285   Объявляет — double CurveValue = 0.0;
2286   Если (CurveModel->Evaluate(EvalTime, CurveValue))
2288     Записывает в CurveValue значение SnapMetrics.SnapOutput(CurveValue)
2294     Объявляет — TArray<FKeyHandle> ExistingKeys;
2295     Вызывает CurveModel->GetKeys(EvalTime - KINDA_SMALL_NUMBER, EvalTime + KINDA_SMALL_NUMBER, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), ExistingKeys)
2297     Объявляет — TOptional<FKeyHandle> NewKey;
2299     Если (ExistingKeys.Num() > 0)
2301       Записывает в NewKey значение ExistingKeys[0]
2303     Иначе
2305       Объявляет — FKeyAttributes KeyAttributes = GetDefaultKeyAttributesForCurveTime(*CurveEditor, *CurveModel, EvalTime);
2306       Если (KeyAttributes.HasInterpMode() && KeyAttributes.GetInterpMode() == ERichCurveInterpMode::RCIM_Cubic&& KeyAttributes.HasTangentMode() && (KeyAttributes.GetTangentMode() == RCTM_User || KeyAttributes.GetTangentMode() == RCTM_Break))
2313         Объявляет — double MinTime = 0., MaxTime = 0.;
2314         Вызывает CurveModel->GetTimeRange(MinTime, MaxTime)
2315         Если (EvalTime > MinTime && EvalTime < MaxTime)
2317           Объявляет — const double DeltaTime = 0.1;
2320           Объявляет — double RightTangent = GetTangentValue(EvalTime, CurveValue, CurveModel, DeltaTime);
2321           Вызывает KeyAttributes.SetLeaveTangent(RightTangent)
2324           Объявляет — double LeftTangent = GetTangentValue(EvalTime, CurveValue, CurveModel, -DeltaTime);
2325           Вызывает KeyAttributes.SetArriveTangent(LeftTangent)
2327         Иначе
2329           Вызывает KeyAttributes.SetLeaveTangent(0.0)
2330           Вызывает KeyAttributes.SetArriveTangent(0.0)
2334       Записывает в NewKey значение CurveModel->AddKey(FKeyPosition(EvalTime, CurveValue), KeyAttributes)
2338     Если (NewKey.IsSet())
2340       Записывает в bAddedKey значение true
2341       Вызывает CurveEditor->GetSelection().Add(FCurvePointHandle(CurveModelID, ECurvePointType::Key, NewKey.GetValue()))
2346 Если (!bAddedKey)
2348   Вызывает Transaction.Cancel()
```

<a id="sym-1021736"></a>

## SInteractiveCurveEditorView::PasteKeys

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2352 · function

```
void SInteractiveCurveEditorView::PasteKeys(TSet<FCurveModelID> ToCurves)
```

AST · строки 2352–2361

```
2354 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
2355 Если (!CurveEditor.IsValid())
2357   Завершает вызов без значения
2360 Вызывает CurveEditor->PasteKeys(UE::CurveEditor::FKeyPasteArgs{ ToCurves })
```

<a id="sym-1021737"></a>

## SInteractiveCurveEditorView::OnCurveEditorToolChanged

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2363 · function

```
void SInteractiveCurveEditorView::OnCurveEditorToolChanged(FCurveEditorToolID InToolId)
```

AST · строки 2363–2374

```
2368 Если (DragOperation.IsSet())
2371   Вызывает DragOperation->Cancel()
2372   Вызывает DragOperation.Reset()
```

<a id="sym-1021738"></a>

## SInteractiveCurveEditorView::OnShowValueIndicatorsChanged

Source/Editor/CurveEditor/Private/Views/SInteractiveCurveEditorView.cpp, строка 2376 · function

```
void SInteractiveCurveEditorView::OnShowValueIndicatorsChanged()
```

Передаёт управление RefreshRetainer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2376–2380

```
2379 Вызывает RefreshRetainer()
```

<a id="sym-1021739"></a>

## FKeyPosition::FKeyPosition

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 21 · function

```
FKeyPosition::FKeyPosition()
```

AST · строки 21–23

```
22 Инициализирует — : InputValue(0.0), OutputValue(0.0)
23 Пустое тело функции.
```

<a id="sym-1021740"></a>

## FKeyPosition::FKeyPosition

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 25 · function

```
FKeyPosition::FKeyPosition(double Input,double Output)
```

AST · строки 25–27

```
26 Инициализирует — : InputValue(Input), OutputValue(Output)
27 Пустое тело функции.
```

<a id="sym-1021741"></a>

## FKeyPosition::Transform

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 29 · function

```
FKeyPosition FKeyPosition::Transform(const FTransform2d & InTransform) const
```

AST · строки 29–34

```
31 Объявляет — FVector2d Point(InputValue, OutputValue);
32 Записывает в Point значение InTransform.TransformPoint(Point)
33 Возвращает FKeyPosition(Point.X, Point.Y)
```

<a id="sym-1021742"></a>

## FKeyPosition::operator ==

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 44 · prototype

```
bool FKeyPosition::operator ==(const FKeyPosition & Other) const
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1021743"></a>

## FKeyPosition::operator !=

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 45 · prototype

```
bool FKeyPosition::operator !=(const FKeyPosition & Other) const
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1021744"></a>

## FKeyAttributes::FKeyAttributes

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 56 · function

```
FKeyAttributes::FKeyAttributes()
```

AST · строки 56–72

```
58 Записывает в bHasArriveTangent значение 0
59 Записывает в bHasLeaveTangent значение 0
60 Записывает в bHasInterpMode значение 0
61 Записывает в bHasTangentMode значение 0
62 Записывает в bHasTangentWeightMode значение 0
63 Записывает в bHasArriveTangentWeight значение 0
64 Записывает в bHasLeaveTangentWeight значение 0
65 Записывает в ArriveTangent значение 0.0f
66 Записывает в LeaveTangent значение 0.0f
67 Записывает в InterpMode значение RCIM_Linear
68 Записывает в TangentMode значение RCTM_Auto
69 Записывает в TangentWeightMode значение RCTWM_WeightedNone
70 Записывает в ArriveTangentWeight значение 0.0f
71 Записывает в LeaveTangentWeight значение 0.0f
```

<a id="sym-1021745"></a>

## FKeyAttributes::HasArriveTangent

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 77 · function

```
bool FKeyAttributes::HasArriveTangent() const
```

AST · строки 77–77

```
77 Возвращает bHasArriveTangent
```

<a id="sym-1021746"></a>

## FKeyAttributes::HasLeaveTangent

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 78 · function

```
bool FKeyAttributes::HasLeaveTangent() const
```

AST · строки 78–78

```
78 Возвращает bHasLeaveTangent
```

<a id="sym-1021747"></a>

## FKeyAttributes::HasInterpMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 79 · function

```
bool FKeyAttributes::HasInterpMode() const
```

AST · строки 79–79

```
79 Возвращает bHasInterpMode
```

<a id="sym-1021748"></a>

## FKeyAttributes::HasTangentMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 80 · function

```
bool FKeyAttributes::HasTangentMode() const
```

AST · строки 80–80

```
80 Возвращает bHasTangentMode
```

<a id="sym-1021749"></a>

## FKeyAttributes::HasTangentWeightMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 81 · function

```
bool FKeyAttributes::HasTangentWeightMode() const
```

AST · строки 81–81

```
81 Возвращает bHasTangentWeightMode
```

<a id="sym-1021750"></a>

## FKeyAttributes::HasArriveTangentWeight

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 82 · function

```
bool FKeyAttributes::HasArriveTangentWeight() const
```

AST · строки 82–82

```
82 Возвращает bHasArriveTangentWeight
```

<a id="sym-1021751"></a>

## FKeyAttributes::HasLeaveTangentWeight

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 83 · function

```
bool FKeyAttributes::HasLeaveTangentWeight() const
```

AST · строки 83–83

```
83 Возвращает bHasLeaveTangentWeight
```

<a id="sym-1021752"></a>

## FKeyAttributes::GetArriveTangent

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 88 · function

```
float FKeyAttributes::GetArriveTangent() const
```

AST · строки 88–88

```
88 Вызывает check(bHasArriveTangent)
88 Возвращает ArriveTangent
```

<a id="sym-1021753"></a>

## FKeyAttributes::GetLeaveTangent

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 89 · function

```
float FKeyAttributes::GetLeaveTangent() const
```

AST · строки 89–89

```
89 Вызывает check(bHasLeaveTangent)
89 Возвращает LeaveTangent
```

<a id="sym-1021754"></a>

## FKeyAttributes::GetInterpMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 90 · function

```
ERichCurveInterpMode FKeyAttributes::GetInterpMode() const
```

AST · строки 90–90

```
90 Вызывает check(bHasInterpMode)
90 Возвращает InterpMode
```

<a id="sym-1021755"></a>

## FKeyAttributes::GetTangentMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 91 · function

```
ERichCurveTangentMode FKeyAttributes::GetTangentMode() const
```

AST · строки 91–91

```
91 Вызывает check(bHasTangentMode)
91 Возвращает TangentMode
```

<a id="sym-1021756"></a>

## FKeyAttributes::GetTangentWeightMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 92 · function

```
ERichCurveTangentWeightMode FKeyAttributes::GetTangentWeightMode() const
```

AST · строки 92–92

```
92 Вызывает check(bHasTangentWeightMode)
92 Возвращает TangentWeightMode
```

<a id="sym-1021757"></a>

## FKeyAttributes::GetArriveTangentWeight

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 93 · function

```
float FKeyAttributes::GetArriveTangentWeight() const
```

AST · строки 93–93

```
93 Вызывает check(bHasArriveTangentWeight)
93 Возвращает ArriveTangentWeight
```

<a id="sym-1021758"></a>

## FKeyAttributes::GetLeaveTangentWeight

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 94 · function

```
float FKeyAttributes::GetLeaveTangentWeight() const
```

AST · строки 94–94

```
94 Вызывает check(bHasLeaveTangentWeight)
94 Возвращает LeaveTangentWeight
```

<a id="sym-1021759"></a>

## FKeyAttributes::SetArriveTangent

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 99 · function

```
FKeyAttributes & FKeyAttributes::SetArriveTangent(float InArriveTangent)
```

Границы Ctags · строки 99–99

```
99 Записывает в bHasArriveTangent значение 1
99 Записывает в ArriveTangent значение InArriveTangent
99 Возвращает *this
```

<a id="sym-1021760"></a>

## FKeyAttributes::SetLeaveTangent

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 100 · function

```
FKeyAttributes & FKeyAttributes::SetLeaveTangent(float InLeaveTangent)
```

Границы Ctags · строки 100–100

```
100 Записывает в bHasLeaveTangent значение 1
100 Записывает в LeaveTangent значение InLeaveTangent
100 Возвращает *this
```

<a id="sym-1021761"></a>

## FKeyAttributes::SetInterpMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 101 · function

```
FKeyAttributes & FKeyAttributes::SetInterpMode(ERichCurveInterpMode InInterpMode)
```

Границы Ctags · строки 101–101

```
101 Записывает в bHasInterpMode значение 1
101 Записывает в InterpMode значение InInterpMode
101 Возвращает *this
```

<a id="sym-1021762"></a>

## FKeyAttributes::SetTangentMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 102 · function

```
FKeyAttributes & FKeyAttributes::SetTangentMode(ERichCurveTangentMode InTangentMode)
```

Границы Ctags · строки 102–102

```
102 Записывает в bHasTangentMode значение 1
102 Записывает в TangentMode значение InTangentMode
102 Возвращает *this
```

<a id="sym-1021763"></a>

## FKeyAttributes::SetTangentWeightMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 103 · function

```
FKeyAttributes & FKeyAttributes::SetTangentWeightMode(ERichCurveTangentWeightMode InTangentWeightMode)
```

Границы Ctags · строки 103–103

```
103 Записывает в bHasTangentWeightMode значение 1
103 Записывает в TangentWeightMode значение InTangentWeightMode
103 Возвращает *this
```

<a id="sym-1021764"></a>

## FKeyAttributes::SetArriveTangentWeight

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 104 · function

```
FKeyAttributes & FKeyAttributes::SetArriveTangentWeight(float InArriveTangentWeight)
```

Границы Ctags · строки 104–104

```
104 Записывает в bHasArriveTangentWeight значение 1
104 Записывает в ArriveTangentWeight значение InArriveTangentWeight
104 Возвращает *this
```

<a id="sym-1021765"></a>

## FKeyAttributes::SetLeaveTangentWeight

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 105 · function

```
FKeyAttributes & FKeyAttributes::SetLeaveTangentWeight(float InLeaveTangentWeight)
```

Границы Ctags · строки 105–105

```
105 Записывает в bHasLeaveTangentWeight значение 1
105 Записывает в LeaveTangentWeight значение InLeaveTangentWeight
105 Возвращает *this
```

<a id="sym-1021766"></a>

## FKeyAttributes::UnsetArriveTangent

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 110 · function

```
void FKeyAttributes::UnsetArriveTangent()
```

Выполняет присваивание bHasArriveTangent из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в bHasArriveTangent значение 0
```

<a id="sym-1021767"></a>

## FKeyAttributes::UnsetLeaveTangent

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 111 · function

```
void FKeyAttributes::UnsetLeaveTangent()
```

Выполняет присваивание bHasLeaveTangent из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в bHasLeaveTangent значение 0
```

<a id="sym-1021768"></a>

## FKeyAttributes::UnsetInterpMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 112 · function

```
void FKeyAttributes::UnsetInterpMode()
```

Выполняет присваивание bHasInterpMode из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в bHasInterpMode значение 0
```

<a id="sym-1021769"></a>

## FKeyAttributes::UnsetTangentMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 113 · function

```
void FKeyAttributes::UnsetTangentMode()
```

Выполняет присваивание bHasTangentMode из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в bHasTangentMode значение 0
```

<a id="sym-1021770"></a>

## FKeyAttributes::UnsetTangentWeightMode

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 114 · function

```
void FKeyAttributes::UnsetTangentWeightMode()
```

Выполняет присваивание bHasTangentWeightMode из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в bHasTangentWeightMode значение 0
```

<a id="sym-1021771"></a>

## FKeyAttributes::UnsetArriveTangentWeight

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 115 · function

```
void FKeyAttributes::UnsetArriveTangentWeight()
```

Выполняет присваивание bHasArriveTangentWeight из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–115

```
115 Записывает в bHasArriveTangentWeight значение 0
```

<a id="sym-1021772"></a>

## FKeyAttributes::UnsetLeaveTangentWeight

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 116 · function

```
void FKeyAttributes::UnsetLeaveTangentWeight()
```

Выполняет присваивание bHasLeaveTangentWeight из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в bHasLeaveTangentWeight значение 0
```

<a id="sym-1021773"></a>

## FKeyAttributes::MaskCommon

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 121 · function

```
FKeyAttributes FKeyAttributes::MaskCommon(const FKeyAttributes & A,const FKeyAttributes & B)
```

AST · строки 121–159

```
123 Объявляет — FKeyAttributes NewAttributes;
124 Если (A.bHasArriveTangent && B.bHasArriveTangent && A.ArriveTangent == B.ArriveTangent)
126   Вызывает NewAttributes.SetArriveTangent(A.ArriveTangent)
129 Если (A.bHasLeaveTangent && B.bHasLeaveTangent && A.LeaveTangent == B.LeaveTangent)
131   Вызывает NewAttributes.SetLeaveTangent(A.LeaveTangent)
134 Если (A.bHasInterpMode && B.bHasInterpMode && A.InterpMode == B.InterpMode)
136   Вызывает NewAttributes.SetInterpMode(A.InterpMode)
139 Если (A.bHasTangentMode && B.bHasTangentMode && A.TangentMode == B.TangentMode)
141   Вызывает NewAttributes.SetTangentMode(A.TangentMode)
144 Если (A.bHasTangentWeightMode && B.bHasTangentWeightMode && A.TangentWeightMode == B.TangentWeightMode)
146   Вызывает NewAttributes.SetTangentWeightMode(A.TangentWeightMode)
149 Если (A.bHasArriveTangentWeight && B.bHasArriveTangentWeight && A.ArriveTangentWeight == B.ArriveTangentWeight)
151   Вызывает NewAttributes.SetArriveTangentWeight(A.ArriveTangentWeight)
154 Если (A.bHasLeaveTangentWeight && B.bHasLeaveTangentWeight && A.LeaveTangentWeight == B.LeaveTangentWeight)
156   Вызывает NewAttributes.SetLeaveTangentWeight(A.LeaveTangentWeight)
158 Возвращает NewAttributes
```

<a id="sym-1021774"></a>

## FKeyAttributes::operator ==

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 161 · prototype

```
bool FKeyAttributes::operator ==(const FKeyAttributes & Other) const
```

Явное объявление · строки 161–161

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1021775"></a>

## FKeyAttributes::operator !=

Source/Editor/CurveEditor/Public/CurveDataAbstraction.h, строка 162 · prototype

```
bool FKeyAttributes::operator !=(const FKeyAttributes & Other) const
```

Явное объявление · строки 162–162

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1021776"></a>

## FKeyDrawInfo::FKeyDrawInfo

Source/Editor/CurveEditor/Public/CurveDrawInfo.h, строка 19 · function

```
FKeyDrawInfo::FKeyDrawInfo()
```

AST · строки 19–22

```
20 Инициализирует — : ScreenSize(0.f, 0.f) , Brush(nullptr)
22 Пустое тело функции.
```

<a id="sym-1021777"></a>

## FCurvePointInfo::FCurvePointInfo

Source/Editor/CurveEditor/Public/CurveDrawInfo.h, строка 41 · function

```
FCurvePointInfo::FCurvePointInfo(FKeyHandle InHandle)
```

AST · строки 41–47

```
42 Инициализирует — : KeyHandle(InHandle) , ScreenPosition(0.f, 0.f) , LineDelta(0.f, 0.f) , Type(ECurvePointType::Key) , LayerBias(0)
47 Пустое тело функции.
```

<a id="sym-1021778"></a>

## FCurveDrawParams::FCurveDrawParams

Source/Editor/CurveEditor/Public/CurveDrawInfo.h, строка 101 · function

```
FCurveDrawParams::FCurveDrawParams(FCurveModelID InID)
```

AST · строки 101–105

```
102 Инициализирует — : Color(0.2f, 0.2f, 0.2f) , bKeyDrawEnabled(1) , ID(InID)
105 Пустое тело функции.
```

<a id="sym-1021779"></a>

## FCurveDrawParams::GetID

Source/Editor/CurveEditor/Public/CurveDrawInfo.h, строка 110 · function

```
FCurveModelID FCurveDrawParams::GetID() const
```

AST · строки 110–113

```
112 Возвращает ID
```

<a id="sym-1021780"></a>

## FCurveDrawParams::GetKeyDrawInfo

Source/Editor/CurveEditor/Public/CurveDrawInfo.h, строка 118 · function

```
const FKeyDrawInfo & FCurveDrawParams::GetKeyDrawInfo(ECurvePointType Type,const int32 InPointIndex) const
```

Границы Ctags · строки 118–127

```
120 Выбор ветви — switch (Type)
122   Ветка ECurvePointType::ArriveTangent
122     Возвращает ArriveTangentDrawInfo
123   Ветка ECurvePointType::LeaveTangent
123     Возвращает LeaveTangentDrawInfo
124   Ветка ECurvePointType::Key
124     Возвращает Points[InPointIndex].DrawInfo
126 Возвращает InvalidDrawInfo
```

<a id="sym-1021781"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 64 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetBoolean,bool)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetBoolean,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1021782"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 67 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnCurveColorsChanged,TConstArrayView<FCurveModelID>)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCurveColorsChanged,TConstArrayView<FCurveModelID>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1021783"></a>

## FCurveEditor::FCurveEditor

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 137 · prototype

```
UE_API FCurveEditor::FCurveEditor()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020511)

Комментарий исходника

```
Constructor
```

<a id="sym-1021784"></a>

## FCurveEditor::FCurveEditor

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 142 · prototype

```
FCurveEditor::FCurveEditor(const FCurveEditor &)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1021785"></a>

## FCurveEditor::operator =

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 143 · prototype

```
FCurveEditor & FCurveEditor::operator =(const FCurveEditor &)
```

Явное объявление · строки 143–143

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1021786"></a>

## FCurveEditor::~FCurveEditor

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 145 · prototype

```
UE_API FCurveEditor::~FCurveEditor()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020512)

<a id="sym-1021787"></a>

## FCurveEditor::InitCurveEditor

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 147 · prototype

```
UE_API void FCurveEditor::InitCurveEditor(const FCurveEditorInitParams & InInitParams)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020513)

<a id="sym-1021788"></a>

## FCurveEditor::GetSupportedTangentTypes

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 149 · prototype

```
UE_API int32 FCurveEditor::GetSupportedTangentTypes()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020514)

<a id="sym-1021789"></a>

## FCurveEditor::GetTransactionManager

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 151 · function

```
UE::CurveEditor::FTransactionManager * FCurveEditor::GetTransactionManager() const
```

Возвращает результат TransactionManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает TransactionManager.Get()
```

<a id="sym-1021790"></a>

## FCurveEditor::GetCurveMetaDataCache

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 153 · function

```
UE::CurveEditor::FCurveModelIdCache * FCurveEditor::GetCurveMetaDataCache() const
```

Возвращает результат CurveModelIdCache.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает CurveModelIdCache.Get()
```

<a id="sym-1021791"></a>

## FCurveEditor::SetPanel

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 157 · prototype

```
UE_API void FCurveEditor::SetPanel(TSharedPtr<SCurveEditorPanel> InPanel)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020515)

<a id="sym-1021792"></a>

## FCurveEditor::GetPanel

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 159 · prototype

```
UE_API TSharedPtr<SCurveEditorPanel> FCurveEditor::GetPanel() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020516)

<a id="sym-1021793"></a>

## FCurveEditor::SetView

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 161 · prototype

```
UE_API void FCurveEditor::SetView(TSharedPtr<SCurveEditorView> InPanel)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020517)

<a id="sym-1021794"></a>

## FCurveEditor::GetView

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 163 · prototype

```
UE_API TSharedPtr<SCurveEditorView> FCurveEditor::GetView() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020518)

<a id="sym-1021795"></a>

## FCurveEditor::GetPanelInputSpace

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 165 · prototype

```
UE_API FCurveEditorScreenSpaceH FCurveEditor::GetPanelInputSpace() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020603)

<a id="sym-1021796"></a>

## FCurveEditor::ResetMinMaxes

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 167 · prototype

```
UE_API void FCurveEditor::ResetMinMaxes()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020529)

<a id="sym-1021797"></a>

## FCurveEditor::ZoomToFit

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 175 · prototype

```
UE_API void FCurveEditor::ZoomToFit(EAxisList::Type Axes=EAxisList::All)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020574)

Комментарий исходника

```
Zoom the curve editor to fit all the selected curves (or all curves if none selected)

@param Axes         (Optional) Axes to lock the zoom to
```

<a id="sym-1021798"></a>

## FCurveEditor::ZoomToFitAll

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 181 · prototype

```
UE_API void FCurveEditor::ZoomToFitAll(EAxisList::Type Axes=EAxisList::All)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020575)

Комментарий исходника

```
Zoom the curve editor to fit all the currently visible curves

@param Axes         (Optional) Axes to lock the zoom to
```

<a id="sym-1021799"></a>

## FCurveEditor::ZoomToFitCurves

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 188 · prototype

```
UE_API void FCurveEditor::ZoomToFitCurves(TArrayView<const FCurveModelID> CurveModelIDs,EAxisList::Type Axes=EAxisList::All)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020576)

Комментарий исходника

```
Zoom the curve editor to fit the requested curves.

@param CurveModelIDs The curve IDs to zoom to fit.
@param Axes         (Optional) Axes to lock the zoom to
```

<a id="sym-1021800"></a>

## FCurveEditor::ZoomToFitSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 194 · prototype

```
UE_API void FCurveEditor::ZoomToFitSelection(EAxisList::Type Axes=EAxisList::All)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020577)

Комментарий исходника

```
Zoom the curve editor to fit all the current key selection. Zooms to fit all if less than 2 keys are selected.

@param Axes         (Optional) Axes to lock the zoom to
```

<a id="sym-1021801"></a>

## FCurveEditor::GetZoomScaleConfig

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 197 · prototype

```
UE_API const FCurveEditorZoomScaleConfig & FCurveEditor::GetZoomScaleConfig() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020578)

Комментарий исходника

```
@return The config to use for scaling the zooms.
```

<a id="sym-1021802"></a>

## FCurveEditor::SetBounds

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 202 · prototype

```
UE_API void FCurveEditor::SetBounds(TUniquePtr<ICurveEditorBounds> && InBounds)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020549)

Комментарий исходника

```
Assign a new bounds container to this curve editor
```

<a id="sym-1021803"></a>

## FCurveEditor::GetBounds

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 206 · function

```
const ICurveEditorBounds & FCurveEditor::GetBounds() const
```

Границы Ctags · строки 206–206

```
206 Возвращает *Bounds.Get()
```

<a id="sym-1021804"></a>

## FCurveEditor::GetBounds

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 210 · function

```
ICurveEditorBounds & FCurveEditor::GetBounds()
```

Границы Ctags · строки 210–210

```
210 Возвращает *Bounds.Get()
```

<a id="sym-1021805"></a>

## FCurveEditor::SetTimeSliderController

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 214 · function

```
void FCurveEditor::SetTimeSliderController(TSharedPtr<ITimeSliderController> InTimeSliderController)
```

Выполняет присваивание WeakTimeSliderController из InTimeSliderController. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–214

```
214 Записывает в WeakTimeSliderController значение InTimeSliderController
```

<a id="sym-1021806"></a>

## FCurveEditor::GetTimeSliderController

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 218 · function

```
TSharedPtr<ITimeSliderController> FCurveEditor::GetTimeSliderController() const
```

Возвращает результат WeakTimeSliderController.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает WeakTimeSliderController.Pin()
```

<a id="sym-1021807"></a>

## FCurveEditor::GetCommands

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 222 · function

```
TSharedPtr<FUICommandList> FCurveEditor::GetCommands() const
```

AST · строки 222–222

```
222 Возвращает CommandList
```

<a id="sym-1021808"></a>

## FCurveEditor::IsToolActive

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 226 · prototype

```
UE_API bool FCurveEditor::IsToolActive(const FCurveEditorToolID InToolID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020633)

Комментарий исходника

```
Returns true of the specified tool is currently active.
```

<a id="sym-1021809"></a>

## FCurveEditor::MakeToolActive

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 230 · prototype

```
UE_API void FCurveEditor::MakeToolActive(const FCurveEditorToolID InToolID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020634)

Комментарий исходника

```
Attempts to make the specified tool the active tool. This will cancel the current tool if there is one.
```

<a id="sym-1021810"></a>

## FCurveEditor::GetCurrentTool

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 235 · prototype

```
UE_API ICurveEditorToolExtension * FCurveEditor::GetCurrentTool() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020635)

Комментарий исходника

```
Attempts to get the currently active tool. Will return nullptr if there is no active tool.
Do not store a reference to this returned pointer, instead only store FCurveEditorToolIDs!
```

<a id="sym-1021811"></a>

## FCurveEditor::AddTool

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 237 · prototype

```
UE_API FCurveEditorToolID FCurveEditor::AddTool(TUniquePtr<ICurveEditorToolExtension> && InTool)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020521)

<a id="sym-1021812"></a>

## FCurveEditor::AddAxis

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 247 · prototype

```
UE_API void FCurveEditor::AddAxis(const FName & InIdentifier,TSharedPtr<FCurveEditorAxis> InAxis)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020522)

Комментарий исходника

```
Adds a new axis to this curve editor with the specified name.
@note Calling this function with the same identifier as a previously registered axis will
      overwrite the axis with the new one.

@param InIdentifier      A unique identifer for this axis that can be subsequently used to look up this axis
@param InAxis            The axis definition
```

<a id="sym-1021813"></a>

## FCurveEditor::FindAxis

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 252 · prototype

```
UE_API TSharedPtr<FCurveEditorAxis> FCurveEditor::FindAxis(const FName & InIdentifier) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020523)

Комментарий исходника

```
Find an axis by its ID
```

<a id="sym-1021814"></a>

## FCurveEditor::RemoveAxis

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 257 · prototype

```
UE_API void FCurveEditor::RemoveAxis(const FName & InIdentifier)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020524)

Комментарий исходника

```
Remove the axis with the specified ID
```

<a id="sym-1021815"></a>

## FCurveEditor::ClearAxes

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 262 · prototype

```
UE_API void FCurveEditor::ClearAxes()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020525)

Комментарий исходника

```
Remove all custom axes definitions
```

<a id="sym-1021816"></a>

## FCurveEditor::TranslateSelectedKeys

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 265 · prototype

```
UE_API void FCurveEditor::TranslateSelectedKeys(double SecondsToAdd)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020583)

Комментарий исходника

```
Nudge left or right
```

<a id="sym-1021817"></a>

## FCurveEditor::TranslateSelectedKeysLeft

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 266 · prototype

```
UE_API void FCurveEditor::TranslateSelectedKeysLeft()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020584)

<a id="sym-1021818"></a>

## FCurveEditor::TranslateSelectedKeysRight

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 267 · prototype

```
UE_API void FCurveEditor::TranslateSelectedKeysRight()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020585)

<a id="sym-1021819"></a>

## FCurveEditor::SnapToSelectedKey

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 270 · prototype

```
UE_API void FCurveEditor::SnapToSelectedKey()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020586)

Комментарий исходника

```
Snap time to the first selected key
```

<a id="sym-1021820"></a>

## FCurveEditor::SetSelectionRangeStart

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 274 · function

```
UE_API void FCurveEditor::SetSelectionRangeStart()
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-1021821"></a>

## FCurveEditor::SetSelectionRangeEnd

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 276 · function

```
UE_API void FCurveEditor::SetSelectionRangeEnd()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1021822"></a>

## FCurveEditor::ClearSelectionRange

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 278 · function

```
UE_API void FCurveEditor::ClearSelectionRange()
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-1021823"></a>

## FCurveEditor::SelectAllKeys

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 281 · prototype

```
UE_API void FCurveEditor::SelectAllKeys()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020587)

Комментарий исходника

```
Selection
```

<a id="sym-1021824"></a>

## FCurveEditor::SelectForward

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 282 · prototype

```
UE_API void FCurveEditor::SelectForward()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020588)

<a id="sym-1021825"></a>

## FCurveEditor::SelectBackward

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 283 · prototype

```
UE_API void FCurveEditor::SelectBackward()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020589)

<a id="sym-1021826"></a>

## FCurveEditor::SelectNone

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 284 · prototype

```
UE_API void FCurveEditor::SelectNone()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020590)

<a id="sym-1021827"></a>

## FCurveEditor::InvertSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 285 · prototype

```
UE_API void FCurveEditor::InvertSelection()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020591)

<a id="sym-1021828"></a>

## FCurveEditor::ToggleExpandCollapseNodes

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 288 · prototype

```
UE_API void FCurveEditor::ToggleExpandCollapseNodes(bool bRecursive)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020599)

Комментарий исходника

```
Toggle the expansion state of the selected nodes or all nodes if none selected
```

<a id="sym-1021829"></a>

## FCurveEditor::ExpandAllNodes

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 291 · prototype

```
UE_API void FCurveEditor::ExpandAllNodes()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020600)

Комментарий исходника

```
Expand all nodes in the tree
```

<a id="sym-1021830"></a>

## FCurveEditor::CollapseAllNodes

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 294 · prototype

```
UE_API void FCurveEditor::CollapseAllNodes()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020601)

Комментарий исходника

```
Collapse all nodes in the tree
```

<a id="sym-1021831"></a>

## FCurveEditor::SortAllNodes

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 297 · prototype

```
UE_API void FCurveEditor::SortAllNodes()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020602)

Комментарий исходника

```
Sort all nodes in the tree
```

<a id="sym-1021832"></a>

## FCurveEditor::FindCurve

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 304 · prototype

```
UE_API FCurveModel * FCurveEditor::FindCurve(FCurveModelID CurveID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020519)

Комментарий исходника

```
Find a curve by its ID

@return a ptr to the curve if found, nullptr otherwise
```

<a id="sym-1021833"></a>

## FCurveEditor::AddCurve

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 309 · prototype

```
UE_API FCurveModelID FCurveEditor::AddCurve(TUniquePtr<FCurveModel> && InCurve)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020526)

Комментарий исходника

```
Add a new curve to this editor
```

<a id="sym-1021834"></a>

## FCurveEditor::AddCurveForTreeItem

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 310 · prototype

```
UE_API FCurveModelID FCurveEditor::AddCurveForTreeItem(TUniquePtr<FCurveModel> && InCurve,FCurveEditorTreeItemID TreeItemID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020528)

<a id="sym-1021835"></a>

## FCurveEditor::RemoveCurve

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 315 · prototype

```
UE_API void FCurveEditor::RemoveCurve(FCurveModelID InCurveID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020530)

Комментарий исходника

```
Remove a curve from this editor.
```

<a id="sym-1021836"></a>

## FCurveEditor::RemoveAllCurves

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 318 · prototype

```
UE_API void FCurveEditor::RemoveAllCurves()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020531)

Комментарий исходника

```
Remove all curves from this editor
```

<a id="sym-1021837"></a>

## FCurveEditor::IsCurvePinned

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 320 · prototype

```
UE_API bool FCurveEditor::IsCurvePinned(FCurveModelID InCurveID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020532)

<a id="sym-1021838"></a>

## FCurveEditor::PinCurve

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 322 · prototype

```
UE_API void FCurveEditor::PinCurve(FCurveModelID InCurveID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020533)

<a id="sym-1021839"></a>

## FCurveEditor::UnpinCurve

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 324 · prototype

```
UE_API void FCurveEditor::UnpinCurve(FCurveModelID InCurveID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020534)

<a id="sym-1021840"></a>

## FCurveEditor::GetPinnedCurves

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 326 · function

```
const TSet<FCurveModelID> & FCurveEditor::GetPinnedCurves() const
```

Границы Ctags · строки 326–329

```
328 Возвращает PinnedCurves
```

<a id="sym-1021841"></a>

## FCurveEditor::FindFirstInteractiveView

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 331 · prototype

```
UE_API const SCurveEditorView * FCurveEditor::FindFirstInteractiveView(FCurveModelID InCurveID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020535)

<a id="sym-1021842"></a>

## FCurveEditor::GetSettings

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 336 · function

```
UCurveEditorSettings * FCurveEditor::GetSettings() const
```

AST · строки 336–336

```
336 Возвращает Settings
```

<a id="sym-1021843"></a>

## FCurveEditor::GetCurves

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 340 · prototype

```
UE_API const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & FCurveEditor::GetCurves() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020520)

Комментарий исходника

```
Access all the curves currently contained in the Curve Editor regardless of visibility.
```

<a id="sym-1021844"></a>

## FCurveEditor::GetSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 342 · function

```
FCurveEditorSelection & FCurveEditor::GetSelection()
```

Границы Ctags · строки 342–342

```
342 Возвращает Selection
```

<a id="sym-1021845"></a>

## FCurveEditor::GetSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 343 · function

```
const FCurveEditorSelection & FCurveEditor::GetSelection() const
```

Границы Ctags · строки 343–343

```
343 Возвращает Selection
```

<a id="sym-1021846"></a>

## FCurveEditor::GetCurveSnapMetrics

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 348 · prototype

```
UE_API FCurveSnapMetrics FCurveEditor::GetCurveSnapMetrics(FCurveModelID CurveModel) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020572)

Комментарий исходника

```
Generate a utility struct for snapping values
```

<a id="sym-1021847"></a>

## FCurveEditor::GetGridSpacing

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 353 · function

```
TOptional<float> FCurveEditor::GetGridSpacing() const
```

Возвращает результат FixedGridSpacingAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает FixedGridSpacingAttribute.Get()
```

<a id="sym-1021848"></a>

## FCurveEditor::GetAxisSnap

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 358 · function

```
FCurveEditorAxisSnap FCurveEditor::GetAxisSnap() const
```

AST · строки 358–358

```
358 Возвращает AxisSnapMetrics
```

<a id="sym-1021849"></a>

## FCurveEditor::SetAxisSnap

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 359 · function

```
void FCurveEditor::SetAxisSnap(const FCurveEditorAxisSnap & InAxisSnap)
```

Выполняет присваивание AxisSnapMetrics из InAxisSnap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 359–359

```
359 Записывает в AxisSnapMetrics значение InAxisSnap
```

<a id="sym-1021850"></a>

## FCurveEditor::GetGridLineLabelFormatXAttribute

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 360 · function

```
TAttribute<FText> FCurveEditor::GetGridLineLabelFormatXAttribute() const
```

AST · строки 360–360

```
360 Возвращает GridLineLabelFormatXAttribute
```

<a id="sym-1021851"></a>

## FCurveEditor::GetGridLineLabelFormatYAttribute

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 361 · function

```
TAttribute<FText> FCurveEditor::GetGridLineLabelFormatYAttribute() const
```

AST · строки 361–361

```
361 Возвращает GridLineLabelFormatYAttribute
```

<a id="sym-1021852"></a>

## FCurveEditor::GetDefaultKeyAttributes

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 362 · function

```
TAttribute<FKeyAttributes> FCurveEditor::GetDefaultKeyAttributes() const
```

AST · строки 362–362

```
362 Возвращает DefaultKeyAttributes
```

<a id="sym-1021853"></a>

## FCurveEditor::SuppressBoundTransformUpdates

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 364 · function

```
void FCurveEditor::SuppressBoundTransformUpdates(bool bSuppress)
```

Выполняет присваивание bBoundTransformUpdatesSuppressed из bSuppress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–364

```
364 Записывает в bBoundTransformUpdatesSuppressed значение bSuppress
```

<a id="sym-1021854"></a>

## FCurveEditor::AreBoundTransformUpdatesSuppressed

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 365 · function

```
bool FCurveEditor::AreBoundTransformUpdatesSuppressed() const
```

AST · строки 365–365

```
365 Возвращает bBoundTransformUpdatesSuppressed
```

<a id="sym-1021855"></a>

## FCurveEditor::GetSelectionFromTreeAndKeys

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 368 · prototype

```
UE_API TSet<FCurveModelID> FCurveEditor::GetSelectionFromTreeAndKeys() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020640)

Комментарий исходника

```
Return the curve model IDs that are selected in the tree or have selected keys
```

<a id="sym-1021856"></a>

## FCurveEditor::GetEditedCurves

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 370 · prototype

```
UE_API TSet<FCurveModelID> FCurveEditor::GetEditedCurves() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020636)

<a id="sym-1021857"></a>

## FCurveEditor::GetDefaultKeyAttribute

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 372 · function

```
TAttribute<FKeyAttributes> FCurveEditor::GetDefaultKeyAttribute() const
```

AST · строки 372–372

```
372 Возвращает DefaultKeyAttributes
```

<a id="sym-1021858"></a>

## FCurveEditor::AddBufferedCurves

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 374 · prototype

```
UE_API void FCurveEditor::AddBufferedCurves(const TSet<FCurveModelID> & InCurves)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020637)

Комментарий исходника

```
Create a copy of the specified set of curves.
```

<a id="sym-1021859"></a>

## FCurveEditor::ApplyBufferedCurves

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 376 · prototype

```
UE_API bool FCurveEditor::ApplyBufferedCurves(const TSet<FCurveModelID> & InCurvesToApplyTo,const bool bSwapBufferCurves)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020639)

Комментарий исходника

```
Attempts to apply the buffered curve to the passed in curve set. Returns true on success.
```

<a id="sym-1021860"></a>

## FCurveEditor::GetNumBufferedCurves

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 378 · function

```
int32 FCurveEditor::GetNumBufferedCurves() const
```

Возвращает результат BufferedCurves.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–378

```
378 Возвращает BufferedCurves.Num()
```

<a id="sym-1021861"></a>

## FCurveEditor::GetBufferedCurves

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 380 · function

```
const TArray<TUniquePtr<IBufferedCurveModel>> & FCurveEditor::GetBufferedCurves() const
```

Границы Ctags · строки 380–380

```
380 Возвращает BufferedCurves
```

<a id="sym-1021862"></a>

## FCurveEditor::IsActiveBufferedCurve

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 382 · prototype

```
UE_API bool FCurveEditor::IsActiveBufferedCurve(const TUniquePtr<IBufferedCurveModel> & BufferedCurve) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020641)

Комментарий исходника

```
Returns whether the buffered curve is to be acted on, ie. selected, in the tree view or with selected keys
```

<a id="sym-1021863"></a>

## FCurveEditor::PostUndo

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 387 · prototype

```
UE_API void FCurveEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020642)

Комментарий исходника

```
FEditorUndoClient
```

<a id="sym-1021864"></a>

## FCurveEditor::PostRedo

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 388 · prototype

```
UE_API void FCurveEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020643)

<a id="sym-1021865"></a>

## FCurveEditor::GetEditorExtensions

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 391 · function

```
const TArray<TSharedRef<ICurveEditorExtension>> FCurveEditor::GetEditorExtensions() const
```

AST · строки 391–394

```
393 Возвращает EditorExtensions
```

<a id="sym-1021866"></a>

## FCurveEditor::GetToolExtensions

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 396 · function

```
const TMap<FCurveEditorToolID,TUniquePtr<ICurveEditorToolExtension>> & FCurveEditor::GetToolExtensions() const
```

Границы Ctags · строки 396–399

```
398 Возвращает ToolExtensions
```

<a id="sym-1021867"></a>

## FCurveEditor::GetTreeItem

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 406 · prototype

```
UE_API FCurveEditorTreeItem & FCurveEditor::GetTreeItem(FCurveEditorTreeItemID ItemID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020536)

Комментарий исходника

```
Retrieve a tree item from its ID
```

<a id="sym-1021868"></a>

## FCurveEditor::GetTreeItem

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 411 · prototype

```
UE_API const FCurveEditorTreeItem & FCurveEditor::GetTreeItem(FCurveEditorTreeItemID ItemID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020537)

Комментарий исходника

```
Retrieve a tree item from its ID
```

<a id="sym-1021869"></a>

## FCurveEditor::FindTreeItem

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 416 · prototype

```
UE_API FCurveEditorTreeItem * FCurveEditor::FindTreeItem(FCurveEditorTreeItemID ItemID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020538)

Комментарий исходника

```
Finds a tree item from its ID
```

<a id="sym-1021870"></a>

## FCurveEditor::FindTreeItem

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 421 · prototype

```
UE_API const FCurveEditorTreeItem * FCurveEditor::FindTreeItem(FCurveEditorTreeItemID ItemID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020539)

Комментарий исходника

```
Finds a tree item from its ID
```

<a id="sym-1021871"></a>

## FCurveEditor::GetRootTreeItems

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 426 · prototype

```
UE_API const TArray<FCurveEditorTreeItemID> & FCurveEditor::GetRootTreeItems() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020540)

Комментарий исходника

```
Get const access to the entire set of root tree items
```

<a id="sym-1021872"></a>

## FCurveEditor::GetTreeIDFromCurveID

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 432 · prototype

```
UE_API FCurveEditorTreeItemID FCurveEditor::GetTreeIDFromCurveID(FCurveModelID CurveID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020541)

Комментарий исходника

```
Find a tree ID id associated with a CurveModelID
```

<a id="sym-1021873"></a>

## FCurveEditor::AddTreeItem

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 437 · prototype

```
UE_API FCurveEditorTreeItem * FCurveEditor::AddTreeItem(FCurveEditorTreeItemID ParentID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020542)

Комментарий исходника

```
Add a new tree item to this curve editor
```

<a id="sym-1021874"></a>

## FCurveEditor::RemoveTreeItem

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 442 · prototype

```
UE_API void FCurveEditor::RemoveTreeItem(FCurveEditorTreeItemID ItemID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020543)

Комментарий исходника

```
Remove a tree item from the curve editor
```

<a id="sym-1021875"></a>

## FCurveEditor::RemoveAllTreeItems

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 447 · prototype

```
UE_API void FCurveEditor::RemoveAllTreeItems()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020544)

Комментарий исходника

```
Remove all tree items from the curve editor
```

<a id="sym-1021876"></a>

## FCurveEditor::SetTreeSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 452 · prototype

```
UE_API void FCurveEditor::SetTreeSelection(TArray<FCurveEditorTreeItemID> && TreeItems)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020545)

Комментарий исходника

```
Set the tree selection directly
```

<a id="sym-1021877"></a>

## FCurveEditor::RemoveFromTreeSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 457 · prototype

```
UE_API void FCurveEditor::RemoveFromTreeSelection(TArrayView<const FCurveEditorTreeItemID> TreeItems)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020546)

Комментарий исходника

```
Removes items from the current tree selection.
```

<a id="sym-1021878"></a>

## FCurveEditor::GetTreeSelectionState

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 462 · prototype

```
UE_API ECurveEditorTreeSelectionState FCurveEditor::GetTreeSelectionState(FCurveEditorTreeItemID TreeItemID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020547)

Комментарий исходника

```
Check whether this tree item is selected
```

<a id="sym-1021879"></a>

## FCurveEditor::GetTreeSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 467 · prototype

```
UE_API const TMap<FCurveEditorTreeItemID,ECurveEditorTreeSelectionState> & FCurveEditor::GetTreeSelection() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020548)

Комментарий исходника

```
Retrieve the current tree selection
```

<a id="sym-1021880"></a>

## FCurveEditor::GetTree

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 472 · function

```
FCurveEditorTree * FCurveEditor::GetTree()
```

Применяет унарный оператор & к Tree и возвращает результат.

AST · строки 472–475

```
474 Возвращает &Tree
```

<a id="sym-1021881"></a>

## FCurveEditor::GetTree

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 480 · function

```
const FCurveEditorTree * FCurveEditor::GetTree() const
```

Применяет унарный оператор & к Tree и возвращает результат.

AST · строки 480–483

```
482 Возвращает &Tree
```

<a id="sym-1021882"></a>

## FCurveEditor::IsDoingDirectSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 488 · function

```
bool FCurveEditor::IsDoingDirectSelection() const
```

Возвращает результат Tree.IsDoingDirectSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает Tree.IsDoingDirectSelection()
```

<a id="sym-1021883"></a>

## FCurveEditor::GetActiveCurvesSerialNumber

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 497 · function

```
uint32 FCurveEditor::GetActiveCurvesSerialNumber() const
```

AST · строки 497–500

```
499 Возвращает ActiveCurvesSerialNumber
```

<a id="sym-1021884"></a>

## FCurveEditor::ShouldAutoFrame

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 507 · prototype

```
UE_API bool FCurveEditor::ShouldAutoFrame() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020550)

Комментарий исходника

```
Check whether this curve editor can automatically zoom to the current selection
```

<a id="sym-1021885"></a>

## FCurveEditor::IsInputSnappingEnabled

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 513 · prototype

```
UE_API bool FCurveEditor::IsInputSnappingEnabled() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020592)

Комментарий исходника

```
Check whether keys should be snapped to the input display rate when dragging around
```

<a id="sym-1021886"></a>

## FCurveEditor::ToggleInputSnapping

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 514 · prototype

```
UE_API void FCurveEditor::ToggleInputSnapping()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020593)

<a id="sym-1021887"></a>

## FCurveEditor::IsOutputSnappingEnabled

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 519 · prototype

```
UE_API bool FCurveEditor::IsOutputSnappingEnabled() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020594)

Комментарий исходника

```
Check whether keys should be snapped to the output snap interval when dragging around
```

<a id="sym-1021888"></a>

## FCurveEditor::ToggleOutputSnapping

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 520 · prototype

```
UE_API void FCurveEditor::ToggleOutputSnapping()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020595)

<a id="sym-1021889"></a>

## FCurveEditor::FCurveFlipRangeSettings::FCurveFlipRangeSettings

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 544 · function

```
FCurveEditor::FCurveFlipRangeSettings::FCurveFlipRangeSettings()
```

AST · строки 544–549

```
545 Инициализирует — : RangeType(ECurveFlipRangeType::CustomRange) , MinRange(0.0f) , MaxRange(1.0f)
548 Пустое тело функции.
```

<a id="sym-1021890"></a>

## FCurveEditor::FlipCurve

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 557 · prototype

```
UE_API void FCurveEditor::FlipCurve(ECurveFlipDirection Direction)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020598)

Комментарий исходника

```
Flip the selected curve horizontally or vertically
```

<a id="sym-1021891"></a>

## FCurveEditor::FlipCurveHorizontal

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 558 · prototype

```
UE_API void FCurveEditor::FlipCurveHorizontal(TArray<FKeyPosition> & AllKeyPositions,TArray<FKeyAttributes> & AllKeyAttributes,ECurveFlipRangeType RangeType,float InRangeMin,float InRangeMax,double CurveMinTime,double CurveMaxTime)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020596)

<a id="sym-1021892"></a>

## FCurveEditor::FlipCurveVertical

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 560 · prototype

```
UE_API void FCurveEditor::FlipCurveVertical(TArray<FKeyPosition> & AllKeyPositions,TArray<FKeyAttributes> & AllKeyAttributes,ECurveFlipRangeType RangeType,float InRangeMin,float InRangeMax,double CurveMinVal,double CurveMaxVal)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020597)

<a id="sym-1021893"></a>

## FCurveEditor::CutSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 568 · prototype

```
UE_API void FCurveEditor::CutSelection()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020605)

Комментарий исходника

```
Cut the currently selected keys
```

<a id="sym-1021894"></a>

## FCurveEditor::CopySelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 573 · prototype

```
UE_API void FCurveEditor::CopySelection() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020607)

Комментарий исходника

```
Copy the currently selected keys
```

<a id="sym-1021895"></a>

## FCurveEditor::CanPaste

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 578 · prototype

```
UE_API bool FCurveEditor::CanPaste(const FString & TextToImport) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020612)

Комментарий исходника

```
Returns whether the current clipboard contains objects which CurveEditor can paste
```

<a id="sym-1021896"></a>

## FCurveEditor::ImportCopyBufferFromText

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 581 · prototype

```
UE_API void FCurveEditor::ImportCopyBufferFromText(const FString & TextToImport,TArray<UCurveEditorCopyBuffer * > & ImportedCopyBuffers) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020613)

<a id="sym-1021897"></a>

## FCurveEditor::GetTargetCurvesForPaste

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 582 · prototype

```
UE_API TSet<FCurveModelID> FCurveEditor::GetTargetCurvesForPaste() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020614)

<a id="sym-1021898"></a>

## FCurveEditor::CopyBufferCurveToCurveID

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 585 · prototype

```
UE_API bool FCurveEditor::CopyBufferCurveToCurveID(const UCurveEditorCopyableCurveKeys * InSourceCurve,const FCurveModelID InTargetCurve,TOptional<double> InTimeOffset,const bool bInAddToSelection,const bool bInOverwriteRange)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020615)

<a id="sym-1021899"></a>

## FCurveEditor::CopyBufferCurveToCurveID

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 586 · prototype

```
UE_API bool FCurveEditor::CopyBufferCurveToCurveID(const UCurveEditorCopyableCurveKeys * InSourceCurve,const FCurveModelID InTargetCurve,TOptional<double> InTimeOffset,UE::CurveEditor::ECurveEditorPasteMode InMode,UE::CurveEditor::ECurveEditorPasteFlags InFlags)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020619)

<a id="sym-1021900"></a>

## FCurveEditor::GetChildCurveModelIDs

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 590 · prototype

```
UE_API void FCurveEditor::GetChildCurveModelIDs(const FCurveEditorTreeItemID TreeItemID,TSet<FCurveModelID> & CurveModelIDs) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020606)

<a id="sym-1021901"></a>

## FCurveEditor::PasteKeys

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 595 · prototype

```
UE_API void FCurveEditor::PasteKeys(TSet<FCurveModelID> CurveModelIDs,const bool bInOverwriteRange=false)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020620)

Комментарий исходника

```
Paste keys
```

<a id="sym-1021902"></a>

## FCurveEditor::PasteKeys

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 602 · prototype

```
UE_API void FCurveEditor::PasteKeys(UE::CurveEditor::FKeyPasteArgs InArgs={})
```

[Разбор связанной реализации](symbols-1021.md#sym-1020621)

Комментарий исходника

```
Pastes keys.
@param CurveModelIds Only the curve model IDs specified in this set. If empty, paste all in the clipboard.
@param Flags Flags that modify the operation.
```

<a id="sym-1021903"></a>

## FCurveEditor::DeleteSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 607 · prototype

```
UE_API void FCurveEditor::DeleteSelection()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020622)

Комментарий исходника

```
Delete the currently selected keys
```

<a id="sym-1021904"></a>

## FCurveEditor::ResetSelectedKeysToDefaultValues

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 612 · prototype

```
UE_API void FCurveEditor::ResetSelectedKeysToDefaultValues()
```

Комментарий исходника

```
Reset selected keys to their curve's default value, for curves that support it.
```

<a id="sym-1021905"></a>

## FCurveEditor::CanResetSelectedKeysToDefaultValues

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 617 · prototype

```
UE_API bool FCurveEditor::CanResetSelectedKeysToDefaultValues() const
```

Комментарий исходника

```
Returns true if any selected key belongs to a curve that has a default value.
```

<a id="sym-1021906"></a>

## FCurveEditor::FlattenSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 622 · prototype

```
UE_API void FCurveEditor::FlattenSelection()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020623)

Комментарий исходника

```
Flatten the tangents on the selected keys
```

<a id="sym-1021907"></a>

## FCurveEditor::StraightenSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 627 · prototype

```
UE_API void FCurveEditor::StraightenSelection()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020624)

Комментарий исходника

```
Straighten the tangents on the selected keys
```

<a id="sym-1021908"></a>

## FCurveEditor::MatchLastTangentToFirst

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 632 · prototype

```
UE_API void FCurveEditor::MatchLastTangentToFirst(bool bLastToFirst=true)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020611)

Комментарий исходника

```
Sets the last keys tangents to match the first, if bFirstToLast is false do the opposite
```

<a id="sym-1021909"></a>

## FCurveEditor::SetRandomCurveColorsForSelected

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 637 · prototype

```
UE_API void FCurveEditor::SetRandomCurveColorsForSelected()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020630)

Комментарий исходника

```
Set random curve colors
```

<a id="sym-1021910"></a>

## FCurveEditor::SetCurveColorsForSelected

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 642 · prototype

```
UE_API void FCurveEditor::SetCurveColorsForSelected()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020631)

Комментарий исходника

```
Pick a curve color and set on selected
```

<a id="sym-1021911"></a>

## FCurveEditor::CanFlattenOrStraightenSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 647 · prototype

```
UE_API bool FCurveEditor::CanFlattenOrStraightenSelection() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020625)

Комментарий исходника

```
Do we currently have keys to flatten or straighten?
```

<a id="sym-1021912"></a>

## FCurveEditor::SmartSnapSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 650 · prototype

```
UE_API void FCurveEditor::SmartSnapSelection()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020626)

Комментарий исходника

```
Snaps the selected keys to their nearest whole frames and positions them on the frame intersection with the frame.
```

<a id="sym-1021913"></a>

## FCurveEditor::CanSmartSnapSelection

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 652 · prototype

```
UE_API bool FCurveEditor::CanSmartSnapSelection() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020628)

Комментарий исходника

```
@return Whether there is any key selection.
```

<a id="sym-1021914"></a>

## FCurveEditor::UpdateGeometry

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 659 · prototype

```
UE_API void FCurveEditor::UpdateGeometry(const FGeometry & CurrentGeometry)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020629)

Комментарий исходника

```
Called by SCurveEditorPanel to update the allocated geometry for this curve editor.
```

<a id="sym-1021915"></a>

## FCurveEditor::GetGridLinesX

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 669 · function

```
void FCurveEditor::GetGridLinesX(TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

Передаёт управление ConstructXGridLines с аргументами MajorGridLines, MinorGridLines, MajorGridLabels. Сам вызов записан как отдельная инструкция.

AST · строки 669–672

```
671 Вызывает ConstructXGridLines(MajorGridLines, MinorGridLines, MajorGridLabels)
```

<a id="sym-1021916"></a>

## FCurveEditor::BindCommands

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 677 · prototype

```
UE_API void FCurveEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020551)

Комментарий исходника

```
Bind UI commands that this curve editor responds to
```

<a id="sym-1021917"></a>

## FCurveEditor::GetToolbarPromotedFilters

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 680 · prototype

```
UE_API TSharedPtr<UE::CurveEditor::FPromotedFilterContainer> FCurveEditor::GetToolbarPromotedFilters() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020571)

Комментарий исходника

```
@return The object managing which filters are promoted to the toolbar for quick access.
```

<a id="sym-1021918"></a>

## FCurveEditor::SuspendBroadcast

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 685 · function

```
void FCurveEditor::SuspendBroadcast()
```

AST · строки 685–688

```
687 Операция — SuspendBroadcastCount++
```

<a id="sym-1021919"></a>

## FCurveEditor::ResumeBroadcast

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 690 · function

```
void FCurveEditor::ResumeBroadcast()
```

AST · строки 690–694

```
692 Операция — SuspendBroadcastCount--
693 Вызывает checkf(SuspendBroadcastCount >= 0, TEXT("Suspend/Resume broadcast mismatch Curve Editor!"))
```

<a id="sym-1021920"></a>

## FCurveEditor::IsBroadcasting

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 696 · function

```
bool FCurveEditor::IsBroadcasting()
```

Результат определяет оператор == для левого операнда SuspendBroadcastCount и правого операнда 0.

AST · строки 696–699

```
698 Возвращает SuspendBroadcastCount == 0
```

<a id="sym-1021921"></a>

## FCurveEditor::BroadcastCurveChanged

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 701 · prototype

```
UE_API void FCurveEditor::BroadcastCurveChanged(FCurveModel * InCurve)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020527)

<a id="sym-1021922"></a>

## FCurveEditor::ConstructXGridLines

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 708 · prototype

```
UE_API void FCurveEditor::ConstructXGridLines(TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020604)

Комментарий исходника

```
Construct grid lines along the current display frame rate or time-base
```

<a id="sym-1021923"></a>

## FCurveEditor::ZoomToFitInternal

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 716 · prototype

```
UE_API void FCurveEditor::ZoomToFitInternal(EAxisList::Type Axes,const TMap<FCurveModelID,FKeyHandleSet> & CurveKeySet)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020579)

Комментарий исходника

```
Internal zoom to fit implementation

@param Axes        The axes to zoom (only X or Y supported)
@param CurveKeySet Map from curve ID to keys that should be considered for zoom. Empty key sets will cause the entire curve range to be zoomed.
```

<a id="sym-1021924"></a>

## FCurveEditor::ApplyBufferedCurveToTarget

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 721 · prototype

```
UE_API void FCurveEditor::ApplyBufferedCurveToTarget(const IBufferedCurveModel * BufferedCurve,FCurveModel * TargetCurve)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020638)

Комментарий исходника

```
Apply a specific buffered curve to a specific target curve.
```

<a id="sym-1021925"></a>

## FCurveEditor::OnCustomColorsChanged

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 723 · prototype

```
UE_API void FCurveEditor::OnCustomColorsChanged()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020644)

<a id="sym-1021926"></a>

## FCurveEditor::OnAxisSnappingChanged

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 724 · prototype

```
UE_API void FCurveEditor::OnAxisSnappingChanged()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020645)

<a id="sym-1021927"></a>

## FCurveEditor::ResolveCurve

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 813 · prototype

```
TUniquePtr<FCurveModel> FCurveEditor::ResolveCurve(const FCurveModelID & InCurveID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020646)

Комментарий исходника

```
Tries to re-create a FCurveModel that was in this FCurveEditor previously but has since been removed.
```

<a id="sym-1021928"></a>

## FCurveEditor::HandleCurveColorChanged

Source/Editor/CurveEditor/Public/CurveEditor.h, строка 822 · prototype

```
void FCurveEditor::HandleCurveColorChanged(FCurveModelID CurveId)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020647)

Комментарий исходника

```
Invoked when a curve's color changes (FCurveModel::SetColor is called).
```

<a id="sym-1021929"></a>

## ENUM_CLASS_FLAGS

Source/Editor/CurveEditor/Public/CurveEditorAxis.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(ECurveEditorAxisOrientation)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1021930"></a>

## FCurveEditorAxis::~FCurveEditorAxis

Source/Editor/CurveEditor/Public/CurveEditorAxis.h, строка 30 · prototype

```
FCurveEditorAxis::~FCurveEditorAxis()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1021931"></a>

## FCurveEditorAxis::HasLabels

Source/Editor/CurveEditor/Public/CurveEditorAxis.h, строка 35 · prototype

```
bool FCurveEditorAxis::HasLabels() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020648)

Комментарий исходника

```
Check whether this axis can draw labels
```

<a id="sym-1021932"></a>

## FCurveEditorAxis::MakeLabel

Source/Editor/CurveEditor/Public/CurveEditorAxis.h, строка 41 · prototype

```
FText FCurveEditorAxis::MakeLabel(double Value) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020649)

Комментарий исходника

```
Make a label for the specified value
```

<a id="sym-1021933"></a>

## FCurveEditorAxis::GetGridLines

Source/Editor/CurveEditor/Public/CurveEditorAxis.h, строка 47 · prototype

```
void FCurveEditorAxis::GetGridLines(const FCurveEditor & CurveEditor,const SCurveEditorView & View,FCurveEditorViewAxisID AxisID,TArray<double> & OutMajorGridLines,TArray<double> & OutMinorGridLines,ECurveEditorAxisOrientation Axis) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020650)

Комментарий исходника

```
Get the grid lines for this axis definition
```

<a id="sym-1021934"></a>

## FLinearCurveEditorAxis::GetGridLines

Source/Editor/CurveEditor/Public/CurveEditorAxis.h, строка 66 · prototype

```
void FLinearCurveEditorAxis::GetGridLines(const FCurveEditor & CurveEditor,const SCurveEditorView & View,FCurveEditorViewAxisID AxisID,TArray<double> & OutMajorGridLines,TArray<double> & OutMinorGridLines,ECurveEditorAxisOrientation Axis) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020651)

<a id="sym-1021935"></a>

## FCurveEditorCommands::FCurveEditorCommands

Source/Editor/CurveEditor/Public/CurveEditorCommands.h, строка 23 · function

```
FCurveEditorCommands::FCurveEditorCommands()
```

AST · строки 23–32

```
24 Инициализирует — : TCommands<FCurveEditorCommands> ( TEXT("GenericCurveEditor"), NSLOCTEXT("Contexts", "GenericCurveEditor", "Curve Editor"), NAME_None, FAppStyle::GetAppStyleSetName() )
31 Пустое тело функции.
```

<a id="sym-1021936"></a>

## FCurveEditorCommands::RegisterCommands

Source/Editor/CurveEditor/Public/CurveEditorCommands.h, строка 142 · prototype

```
void FCurveEditorCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1021937"></a>

## UE::CurveEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 25 · prototype

```
UE::CurveEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCurveHasChangedExternally,const FCurveModelID &)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCurveHasChangedExternally,const FCurveModelID &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1021938"></a>

## UE::CurveEditor::FCurveDrawParamsCache::FCurveDrawParamsCache

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 73 · prototype

```
UE_API UE::CurveEditor::FCurveDrawParamsCache::FCurveDrawParamsCache()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020672)

<a id="sym-1021939"></a>

## UE::CurveEditor::FCurveDrawParamsCache::Invalidate

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 79 · prototype

```
UE_API void UE::CurveEditor::FCurveDrawParamsCache::Invalidate(const TSharedRef<SCurveEditorView> & CurveEditorView,TConstArrayView<FCurveModelID> ModelIDs={})
```

[Разбор связанной реализации](symbols-1021.md#sym-1020669)

Комментарий исходника

```
Invalidates the cache for specified view and curve model IDs and causes an update on cached data.
The cache may perform updates that are not instantly relevant asynchronously. To update data synchronous use UpdateCurveDrawParamSynchonous instead.
```

<a id="sym-1021940"></a>

## UE::CurveEditor::FCurveDrawParamsCache::GetCurveCacheFlags

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 85 · function

```
ECurveCacheFlags UE::CurveEditor::FCurveDrawParamsCache::GetCurveCacheFlags() const
```

AST · строки 85–85

```
85 Возвращает CurveCacheFlags
```

<a id="sym-1021941"></a>

## UE::CurveEditor::FCurveDrawParamsCache::GetCurveEditorData

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 88 · function

```
const FCachedCurveEditorData & UE::CurveEditor::FCurveDrawParamsCache::GetCurveEditorData() const
```

Границы Ctags · строки 88–88

```
88 Возвращает CachedCurveEditorData
```

<a id="sym-1021942"></a>

## UE::CurveEditor::FCurveDrawParamsCache::GetCurveDrawParams

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 91 · function

```
const TArray<FCurveDrawParams> & UE::CurveEditor::FCurveDrawParamsCache::GetCurveDrawParams() const
```

Границы Ctags · строки 91–91

```
91 Возвращает CachedDrawParams
```

<a id="sym-1021943"></a>

## UE::CurveEditor::FCurveDrawParamsCache::UpdateAllCurveDrawParamSynchonous

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 94 · prototype

```
UE_API void UE::CurveEditor::FCurveDrawParamsCache::UpdateAllCurveDrawParamSynchonous(const TSharedRef<SCurveEditorView> & CurveEditorView,const TArray<FCurveModelID> & CurveModelIDs,TArray<FCurveDrawParams> & OutParams)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020670)

Комментарий исходника

```
Updates curve draw params for all specified curve models, synchronous.
```

<a id="sym-1021944"></a>

## UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveDrawParamsSynchonous

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 97 · prototype

```
UE_API void UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveDrawParamsSynchonous(const FCurveEditorScreenSpace & CurveSpace,FCurveModel * CurveModel,const FCurveModelID & ModelID,FCurveDrawParams & Params)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020671)

Комментарий исходника

```
Gets curve draw params for a curve model, synchronous.
```

<a id="sym-1021945"></a>

## UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveCacheFlags

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 101 · prototype

```
UE_API void UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveCacheFlags(const TSharedRef<SCurveEditorView> & CurveEditorView)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020674)

Комментарий исходника

```
Updates the curve cache flags
```

<a id="sym-1021946"></a>

## UE::CurveEditor::FCurveDrawParamsCache::DrawCurves

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 104 · prototype

```
UE_API void UE::CurveEditor::FCurveDrawParamsCache::DrawCurves(const TSharedRef<SCurveEditorView> & CurveEditorView,TConstArrayView<FCurveModelID> ModelIDs={})
```

[Разбор связанной реализации](symbols-1021.md#sym-1020675)

Комментарий исходника

```
Draws the curves, possibly async
```

<a id="sym-1021947"></a>

## UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveDrawParams

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsCache.h, строка 107 · prototype

```
UE_API void UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveDrawParams(const TSharedRef<SCurveEditorView> & CurveEditorView,const TArray<FCurveDrawParamsHandle> & CurveDrawParamsHandles)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020673)

Комментарий исходника

```
Updates curve draw params, possibly async
```

<a id="sym-1021948"></a>

## UE::CurveEditor::FCurveDrawParamsHandle::FCurveDrawParamsHandle

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsHandle.h, строка 19 · prototype

```
UE::CurveEditor::FCurveDrawParamsHandle::FCurveDrawParamsHandle()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1021949"></a>

## UE::CurveEditor::FCurveDrawParamsHandle::FCurveDrawParamsHandle

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsHandle.h, строка 22 · prototype

```
UE_API UE::CurveEditor::FCurveDrawParamsHandle::FCurveDrawParamsHandle(const TSharedRef<FCurveDrawParamsCache> & InDrawParamsCache,const int32 InIndex)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020676)

Комментарий исходника

```
Constructs the handle from the index in curve draw params.
```

<a id="sym-1021950"></a>

## UE::CurveEditor::FCurveDrawParamsHandle::Get

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsHandle.h, строка 28 · prototype

```
UE_API FCurveDrawParams * UE::CurveEditor::FCurveDrawParamsHandle::Get() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020677)

Комментарий исходника

```
Returns the draw params or nullptr if the draw params no longer exists. 
Does a slow lookup if the array changed.
```

<a id="sym-1021951"></a>

## UE::CurveEditor::FCurveDrawParamsHandle::GetID

Source/Editor/CurveEditor/Public/CurveEditorCurveDrawParamsHandle.h, строка 31 · function

```
const FCurveModelID & UE::CurveEditor::FCurveDrawParamsHandle::GetID() const
```

Границы Ctags · строки 31–31

```
31 Возвращает CurveModelID
```

<a id="sym-1021952"></a>

## UE::CurveEditor::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/CurveEditor/Public/CurveEditorDelegates.h, строка 21 · prototype

```
UE::CurveEditor::DECLARE_DELEGATE_RetVal_OneParam(TUniquePtr<FCurveModel>,FResolveCurveModelDelegate,const FCurveModelLookUpArgs &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (TUniquePtr<FCurveModel>,FResolveCurveModelDelegate,const FCurveModelLookUpArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1021953"></a>

## CurveEditor::ComputeScreenSpaceTangentOffset

Source/Editor/CurveEditor/Public/CurveEditorHelpers.h, строка 17 · prototype

```
FVector2D CurveEditor::ComputeScreenSpaceTangentOffset(const FCurveEditorScreenSpace & CurveSpace,float Tangent,float Weight)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020686)

<a id="sym-1021954"></a>

## CurveEditor::TangentAndWeightFromOffset

Source/Editor/CurveEditor/Public/CurveEditorHelpers.h, строка 19 · prototype

```
void CurveEditor::TangentAndWeightFromOffset(const FCurveEditorScreenSpace & CurveSpace,const FVector2D & TangentOffset,float & OutTangent,float & OutWeight)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020687)

<a id="sym-1021955"></a>

## CurveEditor::GetVectorFromSlopeAndLength

Source/Editor/CurveEditor/Public/CurveEditorHelpers.h, строка 21 · prototype

```
FVector2D CurveEditor::GetVectorFromSlopeAndLength(float Slope,float Length)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020688)

<a id="sym-1021956"></a>

## CurveEditor::PopulateGridLineValues

Source/Editor/CurveEditor/Public/CurveEditorHelpers.h, строка 23 · prototype

```
void CurveEditor::PopulateGridLineValues(float PhysicalSize,double ViewMin,double ViewMax,uint8 InMinorDivisions,TArray<double> & OutMajorGridLines,TArray<double> & OutMinorGridLines)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020689)

<a id="sym-1021957"></a>

## CurveEditor::ConstructYGridLines

Source/Editor/CurveEditor/Public/CurveEditorHelpers.h, строка 25 · prototype

```
void CurveEditor::ConstructYGridLines(const FCurveEditorScreenSpace & ViewSpace,uint8 InMinorDivisions,TArray<float> & OutMajorGridLines,TArray<float> & OutMinorGridLines,FText GridLineLabelFormatY,TArray<FText> * OutMajorGridLabels)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020690)

<a id="sym-1021958"></a>

## CurveEditor::ConstructFixedYGridLines

Source/Editor/CurveEditor/Public/CurveEditorHelpers.h, строка 27 · prototype

```
void CurveEditor::ConstructFixedYGridLines(const FCurveEditorScreenSpace & ViewSpace,uint8 InMinorDivisions,double InMinorGridStep,TArray<float> & OutMajorGridLines,TArray<float> & OutMinorGridLines,FText GridLineLabelFormatY,TArray<FText> * OutMajorGridLabels,TOptional<double> InOutputMin,TOptional<double> InOutputMax)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020691)

<a id="sym-1021959"></a>

## ICurveEditorKeyProxy::UpdateValuesFromRawData

Source/Editor/CurveEditor/Public/CurveEditorKeyProxy.h, строка 29 · prototype

```
void ICurveEditorKeyProxy::UpdateValuesFromRawData()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1021960"></a>

## FCurveEditorScreenSpaceH::FCurveEditorScreenSpaceH

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 22 · function

```
FCurveEditorScreenSpaceH::FCurveEditorScreenSpaceH(double InPixelWidth,double InInputMin,double InInputMax)
```

AST · строки 22–30

```
23 Инициализирует — : PixelWidth(FMath::Max(InPixelWidth, 1.0)) , InputMin(InInputMin), InputMax(InInputMax)
26 Если (InputMax <= InputMin)
28   Записывает в InputMax значение InputMin + KINDA_SMALL_NUMBER
```

<a id="sym-1021961"></a>

## FCurveEditorScreenSpaceH::ScreenToSeconds

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 35 · function

```
double FCurveEditorScreenSpaceH::ScreenToSeconds(double ScreenPosition) const
```

AST · строки 35–38

```
37 Возвращает InputMin + ScreenPosition / PixelsPerInput()
```

<a id="sym-1021962"></a>

## FCurveEditorScreenSpaceH::SecondsToScreen

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 41 · function

```
double FCurveEditorScreenSpaceH::SecondsToScreen(double InSeconds) const
```

AST · строки 41–44

```
43 Возвращает (InSeconds - InputMin) * PixelsPerInput()
```

<a id="sym-1021963"></a>

## FCurveEditorScreenSpaceH::PixelsPerInput

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 49 · function

```
double FCurveEditorScreenSpaceH::PixelsPerInput() const
```

AST · строки 49–53

```
51 Объявляет — double InputDiff = FMath::Max(InputMax - InputMin, 1e-10);
52 Возвращает PixelWidth / InputDiff
```

<a id="sym-1021964"></a>

## FCurveEditorScreenSpaceH::GetInputMin

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 58 · function

```
double FCurveEditorScreenSpaceH::GetInputMin() const
```

AST · строки 58–58

```
58 Возвращает InputMin
```

<a id="sym-1021965"></a>

## FCurveEditorScreenSpaceH::GetInputMax

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 60 · function

```
double FCurveEditorScreenSpaceH::GetInputMax() const
```

AST · строки 60–60

```
60 Возвращает InputMax
```

<a id="sym-1021966"></a>

## FCurveEditorScreenSpaceH::GetPhysicalWidth

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 62 · function

```
double FCurveEditorScreenSpaceH::GetPhysicalWidth() const
```

AST · строки 62–62

```
62 Возвращает PixelWidth
```

<a id="sym-1021967"></a>

## FCurveEditorScreenSpaceH::ToCurveSpace

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 69 · function

```
FCurveEditorScreenSpaceH FCurveEditorScreenSpaceH::ToCurveSpace(const FTransform2d & CurveTransform) const
```

AST · строки 69–80

```
71 Объявляет — const FVector2D& T = CurveTransform.GetTranslation();
73 Объявляет — double m00, m01, m10, m11;
74 Вызывает CurveTransform.GetMatrix().GetMatrix(m00, m01, m10, m11)
76 Объявляет — double NewInputMin = InputMin * m00 + T.X;
77 Объявляет — double NewInputMax = InputMax * m00 + T.X;
79 Возвращает FCurveEditorScreenSpaceH(PixelWidth, NewInputMin, NewInputMax)
```

<a id="sym-1021968"></a>

## FCurveEditorScreenSpaceV::FCurveEditorScreenSpaceV

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 97 · function

```
FCurveEditorScreenSpaceV::FCurveEditorScreenSpaceV(double InPixelHeight,double InOutputMin,double InOutputMax)
```

AST · строки 97–105

```
98 Инициализирует — : PixelHeight(FMath::Max(InPixelHeight, 1.0)) , OutputMin(InOutputMin), OutputMax(InOutputMax)
101 Если (!ensure(OutputMax > OutputMin))
103   Записывает в OutputMax значение OutputMin + 1.0
```

<a id="sym-1021969"></a>

## FCurveEditorScreenSpaceV::ScreenToValue

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 110 · function

```
double FCurveEditorScreenSpaceV::ScreenToValue(double ScreenPosition) const
```

AST · строки 110–113

```
112 Возвращает OutputMin + (PixelHeight - ScreenPosition) / PixelsPerOutput()
```

<a id="sym-1021970"></a>

## FCurveEditorScreenSpaceV::ValueToScreen

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 116 · function

```
double FCurveEditorScreenSpaceV::ValueToScreen(double InValue) const
```

AST · строки 116–119

```
118 Возвращает (PixelHeight - (InValue - OutputMin) * PixelsPerOutput())
```

<a id="sym-1021971"></a>

## FCurveEditorScreenSpaceV::PixelsPerOutput

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 124 · function

```
double FCurveEditorScreenSpaceV::PixelsPerOutput() const
```

AST · строки 124–128

```
126 Объявляет — double OutputDiff = FMath::Max(OutputMax - OutputMin, 1e-10);
127 Возвращает PixelHeight / OutputDiff
```

<a id="sym-1021972"></a>

## FCurveEditorScreenSpaceV::GetOutputMin

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 133 · function

```
double FCurveEditorScreenSpaceV::GetOutputMin() const
```

AST · строки 133–133

```
133 Возвращает OutputMin
```

<a id="sym-1021973"></a>

## FCurveEditorScreenSpaceV::GetOutputMax

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 135 · function

```
double FCurveEditorScreenSpaceV::GetOutputMax() const
```

AST · строки 135–135

```
135 Возвращает OutputMax
```

<a id="sym-1021974"></a>

## FCurveEditorScreenSpaceV::GetPhysicalHeight

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 137 · function

```
double FCurveEditorScreenSpaceV::GetPhysicalHeight() const
```

AST · строки 137–137

```
137 Возвращает PixelHeight
```

<a id="sym-1021975"></a>

## FCurveEditorScreenSpaceV::ToCurveSpace

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 144 · function

```
FCurveEditorScreenSpaceV FCurveEditorScreenSpaceV::ToCurveSpace(const FTransform2d & CurveTransform) const
```

AST · строки 144–155

```
146 Объявляет — const FVector2D& T = CurveTransform.GetTranslation();
148 Объявляет — double m00, m01, m10, m11;
149 Вызывает CurveTransform.GetMatrix().GetMatrix(m00, m01, m10, m11)
151 Объявляет — double NewOutputMin = OutputMin * m11 + T.Y;
152 Объявляет — double NewOutputMax = OutputMax * m11 + T.Y;
154 Возвращает FCurveEditorScreenSpaceV(PixelHeight, NewOutputMin, NewOutputMax)
```

<a id="sym-1021976"></a>

## FCurveEditorScreenSpace::FCurveEditorScreenSpace

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 171 · function

```
FCurveEditorScreenSpace::FCurveEditorScreenSpace(FVector2D InPixelSize,double InInputMin,double InInputMax,double InOutputMin,double InOutputMax)
```

AST · строки 171–174

```
172 Инициализирует — : FCurveEditorScreenSpaceH(InPixelSize.X, InInputMin, InInputMax) , FCurveEditorScreenSpaceV(InPixelSize.Y, InOutputMin, InOutputMax)
174 Пустое тело функции.
```

<a id="sym-1021977"></a>

## FCurveEditorScreenSpace::GetPhysicalSize

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 179 · function

```
FVector2D FCurveEditorScreenSpace::GetPhysicalSize() const
```

AST · строки 179–179

```
179 Возвращает FVector2D(GetPhysicalWidth(), GetPhysicalHeight())
```

<a id="sym-1021978"></a>

## FCurveEditorScreenSpace::ToCurveSpace

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 186 · function

```
FCurveEditorScreenSpace FCurveEditorScreenSpace::ToCurveSpace(const FTransform2d & CurveTransform) const
```

AST · строки 186–196

```
188 Объявляет — FCurveEditorScreenSpace New = *this;
189 Объявляет — FCurveEditorScreenSpaceH& H = static_cast<FCurveEditorScreenSpaceH&>(New);
190 Объявляет — FCurveEditorScreenSpaceV& V = static_cast<FCurveEditorScreenSpaceV&>(New);
192 Записывает в H значение H.ToCurveSpace(CurveTransform)
193 Записывает в V значение V.ToCurveSpace(CurveTransform)
195 Возвращает New
```

<a id="sym-1021979"></a>

## FCurveEditorScreenSpace::operator ==

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 198 · function

```
bool FCurveEditorScreenSpace::operator ==(const FCurveEditorScreenSpace & Other) const
```

AST · строки 198–207

```
200 Возвращает GetInputMax() == Other.GetInputMin() && GetInputMax() == Other.GetInputMax() && GetPhysicalHeight() == Other.GetPhysicalHeight() && GetOutputMin() == Other.GetOutputMin() && GetOutputMax() == Other.GetOutputMax() && GetPhysicalWidth() == Other.GetPhysicalWidth()
```

<a id="sym-1021980"></a>

## FCurveEditorScreenSpace::operator !=

Source/Editor/CurveEditor/Public/CurveEditorScreenSpace.h, строка 209 · function

```
bool FCurveEditorScreenSpace::operator !=(const FCurveEditorScreenSpace & Other)
```

AST · строки 209–212

```
211 Возвращает !(*this == Other)
```

<a id="sym-1021981"></a>

## FKeyHandleSet::Add

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 42 · prototype

```
UE_API void FKeyHandleSet::Add(FKeyHandle Handle,ECurvePointType PointType)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020740)

Комментарий исходника

```
Add a new key handle to this set
```

<a id="sym-1021982"></a>

## FKeyHandleSet::Toggle

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 47 · prototype

```
UE_API void FKeyHandleSet::Toggle(FKeyHandle Handle,ECurvePointType PointType)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020741)

Комментарий исходника

```
Remove a handle from this set if it already exists, otherwise add it to the set
```

<a id="sym-1021983"></a>

## FKeyHandleSet::Remove

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 52 · prototype

```
UE_API void FKeyHandleSet::Remove(FKeyHandle Handle,ECurvePointType PointType)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020742)

Комментарий исходника

```
Remove a handle from this set
```

<a id="sym-1021984"></a>

## FKeyHandleSet::Replace

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 60 · prototype

```
UE_API void FKeyHandleSet::Replace(const TArrayView<const FKeyHandle> & InKeys,const ECurvePointType InPointType)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020743)

Комментарий исходника

```
Replace this set with exactly these keys and assign them this point type

@param InKeys The array of key handles to reset the set with.
@param InPointType The point type to associate with the keys.
```

<a id="sym-1021985"></a>

## FKeyHandleSet::Contains

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 65 · prototype

```
UE_API bool FKeyHandleSet::Contains(FKeyHandle Handle,ECurvePointType PointType) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020744)

Комментарий исходника

```
Check whether the specified handle exists in this set
```

<a id="sym-1021986"></a>

## FKeyHandleSet::Num

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 70 · function

```
int32 FKeyHandleSet::Num() const
```

Возвращает результат SortedHandles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает SortedHandles.Num()
```

<a id="sym-1021987"></a>

## FKeyHandleSet::AsArray

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 75 · function

```
TArrayView<const FKeyHandle> FKeyHandleSet::AsArray() const
```

AST · строки 75–75

```
75 Возвращает SortedHandles
```

<a id="sym-1021988"></a>

## FKeyHandleSet::PointType

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 80 · function

```
ECurvePointType FKeyHandleSet::PointType(FKeyHandle Handle) const
```

Возвращает результат HandleToPointType.FindChecked с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает HandleToPointType.FindChecked(Handle)
```

<a id="sym-1021989"></a>

## operator <<

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 85 · function

```
FArchive & operator <<(FArchive & Ar,FKeyHandleSet & HandleSet)
```

Границы Ctags · строки 85–90

```
87 Операция — Ar << HandleSet.SortedHandles
88 Операция — Ar << HandleSet.HandleToPointType
89 Возвращает Ar
```

<a id="sym-1021990"></a>

## FScopedSelectionChangedEventSuppressor::FScopedSelectionChangedEventSuppressor

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 104 · prototype

```
UE_API FScopedSelectionChangedEventSuppressor::FScopedSelectionChangedEventSuppressor(FCurveEditorSelection & InSelection)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020711)

<a id="sym-1021991"></a>

## FScopedSelectionChangedEventSuppressor::~FScopedSelectionChangedEventSuppressor

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 105 · prototype

```
UE_API FScopedSelectionChangedEventSuppressor::~FScopedSelectionChangedEventSuppressor()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020712)

<a id="sym-1021992"></a>

## FCurveEditorSelection::FCurveEditorSelection

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 125 · prototype

```
UE_API FCurveEditorSelection::FCurveEditorSelection()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020713)

Комментарий исходника

```
Default constructor
```

<a id="sym-1021993"></a>

## FCurveEditorSelection::FCurveEditorSelection

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 131 · prototype

```
UE_API FCurveEditorSelection::FCurveEditorSelection(TWeakPtr<FCurveEditor> InWeakCurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020714)

Комментарий исходника

```
Constructor which takes a reference to the curve editor, 
which is used to find if a model is read only
```

<a id="sym-1021994"></a>

## FCurveEditorSelection::GetSerialNumber

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 136 · function

```
uint32 FCurveEditorSelection::GetSerialNumber() const
```

AST · строки 136–136

```
136 Возвращает SerialNumber
```

<a id="sym-1021995"></a>

## FCurveEditorSelection::IsEmpty

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 141 · function

```
bool FCurveEditorSelection::IsEmpty() const
```

AST · строки 141–141

```
141 Возвращает CurveToSelectedKeys.Num() == 0
```

<a id="sym-1021996"></a>

## FCurveEditorSelection::GetAll

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 146 · function

```
const TMap<FCurveModelID,FKeyHandleSet> & FCurveEditorSelection::GetAll() const
```

Границы Ctags · строки 146–146

```
146 Возвращает CurveToSelectedKeys
```

<a id="sym-1021997"></a>

## FCurveEditorSelection::FindForCurve

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 151 · prototype

```
UE_API const FKeyHandleSet * FCurveEditorSelection::FindForCurve(FCurveModelID InCurveID) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020720)

Комментарий исходника

```
Retrieve a set of selected key handles for the specified curve
```

<a id="sym-1021998"></a>

## FCurveEditorSelection::Count

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 156 · prototype

```
UE_API int32 FCurveEditorSelection::Count() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020721)

Комментарий исходника

```
Count the total number of selected keys by accumulating the number of selected keys for each curve
```

<a id="sym-1021999"></a>

## FCurveEditorSelection::IsSelected

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 161 · prototype

```
UE_API bool FCurveEditorSelection::IsSelected(FCurvePointHandle InHandle) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020722)

Комментарий исходника

```
Check whether the specified handle is selected
```

<a id="sym-1022000"></a>

## FCurveEditorSelection::Contains

Source/Editor/CurveEditor/Public/CurveEditorSelection.h, строка 166 · prototype

```
UE_API bool FCurveEditorSelection::Contains(FCurveModelID CurveID,FKeyHandle KeyHandle,ECurvePointType PointType) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020723)

Комментарий исходника

```
Check whether the specified handle and curve ID is contained in this selection.
```

