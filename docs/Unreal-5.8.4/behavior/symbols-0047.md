# Записи 46001–47000

[По модулям](README.md) · [Предыдущий том](symbols-0046.md) · [Следующий том](symbols-0048.md)

<a id="sym-46001"></a>

## FControlRigSpaceChannelCurveModel::GetOwningObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 55 · function

```
UObject * FControlRigSpaceChannelCurveModel::GetOwningObject() const
```

Возвращает результат WeakSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает WeakSection.Get()
```

<a id="sym-46002"></a>

## FControlRigSpaceChannelCurveModel::~FControlRigSpaceChannelCurveModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 60 · function

```
FControlRigSpaceChannelCurveModel::~FControlRigSpaceChannelCurveModel()
```

AST · строки 60–66

```
62 Если (FMovieSceneChannelProxy* ChannelProxy = ChannelHandle.GetChannelProxy())
64   Вызывает ChannelProxy->OnDestroy.Remove(OnDestroyHandle)
```

<a id="sym-46003"></a>

## FControlRigSpaceChannelCurveModel::FixupCurve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 68 · function

```
void FControlRigSpaceChannelCurveModel::FixupCurve()
```

AST · строки 68–76

```
70 Если (UMovieSceneSection* Section = WeakSection.Get())
72   Объявляет — FMovieSceneChannelProxy* NewChannelProxy = &Section->GetChannelProxy();
73   Записывает в ChannelHandle значение NewChannelProxy->MakeHandle<FMovieSceneControlRigSpaceChannel>(ChannelHandle.GetChannelIndex())
74   Записывает в OnDestroyHandle значение NewChannelProxy->OnDestroy.AddRaw(this, &FControlRigSpaceChannelCurveModel::FixupCurve)
```

<a id="sym-46004"></a>

## FControlRigSpaceChannelCurveModel::FindRanges

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 77 · function

```
TArray<FKeyBarCurveModel::FBarRange> FControlRigSpaceChannelCurveModel::FindRanges()
```

AST · строки 77–83

```
79 Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
80 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
81 Объявляет — TArray<FKeyBarCurveModel::FBarRange> Range = FControlRigSpaceChannelHelpers::FindRanges(Channel, Section);
82 Возвращает Range
```

<a id="sym-46005"></a>

## FControlRigSpaceChannelCurveModel::GetCurve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 85 · function

```
const void * FControlRigSpaceChannelCurveModel::GetCurve() const
```

Возвращает результат ChannelHandle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает ChannelHandle.Get()
```

<a id="sym-46006"></a>

## FControlRigSpaceChannelCurveModel::Modify

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 90 · function

```
void FControlRigSpaceChannelCurveModel::Modify()
```

AST · строки 90–96

```
92 Если (UMovieSceneSection* Section = WeakSection.Get())
94   Вызывает Section->Modify()
```

<a id="sym-46007"></a>

## FControlRigSpaceChannelCurveModel::AddKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 98 · function

```
void FControlRigSpaceChannelCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InKeyAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

AST · строки 98–129

```
100 Вызывает check(InKeyPositions.Num() == InKeyAttributes.Num() && (!OutKeyHandles || OutKeyHandles->Num() == InKeyPositions.Num()))
102 Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
103 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
104 Если (Channel && Section)
106   Вызывает Section->Modify()
107   Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelData = Channel->GetData();
108   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
110   Цикл — for (int32 Index = 0; Index < InKeyPositions.Num(); ++Index)
112     Объявляет — FKeyPosition Position = InKeyPositions[Index];
113     Объявляет — FKeyAttributes Attributes = InKeyAttributes[Index];
115     Объявляет — FFrameNumber Time = (Position.InputValue * TickResolution).RoundToFrame();
116     Вызывает Section->ExpandToFrame(Time)
118     Объявляет — FMovieSceneControlRigSpaceBaseKey Value;
119     Объявляет — FKeyHandle NewHandle = ChannelData.UpdateOrAddKey(Time, Value);
120     Если (NewHandle != FKeyHandle::Invalid())
122       Если (OutKeyHandles)
124         Записывает в (*OutKeyHandles)[Index] значение NewHandle
```

<a id="sym-46008"></a>

## FControlRigSpaceChannelCurveModel::Evaluate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 131 · function

```
bool FControlRigSpaceChannelCurveModel::Evaluate(double Time,double & OutValue) const
```

AST · строки 131–136

```
134 Записывает в OutValue значение 0.0
135 Возвращает false
```

<a id="sym-46009"></a>

## FControlRigSpaceChannelCurveModel::RemoveKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 138 · function

```
void FControlRigSpaceChannelCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

AST · строки 138–157

```
140 Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
141 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
142 Если (Channel && Section)
144   Вызывает Section->Modify()
146   Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelData = Channel->GetData();
148   Перебор — for (FKeyHandle Handle : InKeys)
150     Объявляет — int32 KeyIndex = ChannelData.GetIndex(Handle);
151     Если (KeyIndex != INDEX_NONE)
153       Вызывает ChannelData.RemoveKey(KeyIndex)
```

<a id="sym-46010"></a>

## FControlRigSpaceChannelCurveModel::DrawCurve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 159 · function

```
void FControlRigSpaceChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

AST · строки 159–162

```
160 Пустое тело функции.
```

<a id="sym-46011"></a>

## FControlRigSpaceChannelCurveModel::GetKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 164 · function

```
void FControlRigSpaceChannelCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 164–188

```
166 Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
167 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
169 Если (Channel && Section)
171   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
173   Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelData = Channel->GetData();
174   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
176   Объявляет — const FFrameNumber StartFrame = MinTime <= MIN_int32 ? MIN_int32 : (MinTime * TickResolution).CeilToFrame();
177   Объявляет — const FFrameNumber EndFrame = MaxTime >= MAX_int32 ? MAX_int32 : (MaxTime * TickResolution).FloorToFrame();
179   Объявляет — const int32 StartingIndex = Algo::LowerBound(Times, StartFrame);
180   Объявляет — const int32 EndingIndex = Algo::UpperBound(Times, EndFrame);
182   Цикл — for (int32 KeyIndex = StartingIndex; KeyIndex < EndingIndex; ++KeyIndex)
185     Вызывает OutKeyHandles.Add(ChannelData.GetHandle(KeyIndex))
```

<a id="sym-46012"></a>

## FControlRigSpaceChannelCurveModel::GetKeyDrawInfo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 191 · function

```
void FControlRigSpaceChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

AST · строки 191–196

```
193 Записывает в OutDrawInfo.Brush значение FAppStyle::Get().GetBrush("FilledBorder")
195 Записывает в OutDrawInfo.ScreenSize значение FVector2D(10, 24)
```

<a id="sym-46013"></a>

## FControlRigSpaceChannelCurveModel::GetKeyPositions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 198 · function

```
void FControlRigSpaceChannelCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

AST · строки 198–222

```
200 Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
201 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
203 Если (Channel && Section)
205   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
207   Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelData = Channel->GetData();
208   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
209   Объявляет — TArrayView<const FMovieSceneControlRigSpaceBaseKey> Values = ChannelData.GetValues();
211   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
213     Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
214     Если (KeyIndex != INDEX_NONE)
216       Записывает в OutKeyPositions[Index].InputValue значение Times[KeyIndex] / TickResolution
218       Записывает в OutKeyPositions[Index].OutputValue значение 0.0
```

<a id="sym-46014"></a>

## FControlRigSpaceChannelCurveModel::SetKeyPositions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 224 · function

```
void FControlRigSpaceChannelCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 224–249

```
226 Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
227 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
229 Если (Channel && Section)
231   Вызывает Section->Modify()
233   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
235   Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelData = Channel->GetData();
236   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
238     Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
239     Если (KeyIndex != INDEX_NONE)
241       Объявляет — FFrameNumber NewTime = (InKeyPositions[Index].InputValue * TickResolution).FloorToFrame();
243       Объявляет — const bool bRemoveDuplicates = ChangeType == EPropertyChangeType::ValueSet;
244       Записывает в KeyIndex значение ChannelData.MoveKey(KeyIndex, NewTime, bRemoveDuplicates)
245       Вызывает Section->ExpandToFrame(NewTime)
```

<a id="sym-46015"></a>

## FControlRigSpaceChannelCurveModel::GetKeyAttributes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 251 · function

```
void FControlRigSpaceChannelCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 251–253

```
252 Пустое тело функции.
```

<a id="sym-46016"></a>

## FControlRigSpaceChannelCurveModel::SetKeyAttributes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 255 · function

```
void FControlRigSpaceChannelCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

AST · строки 255–257

```
256 Пустое тело функции.
```

<a id="sym-46017"></a>

## FControlRigSpaceChannelCurveModel::GetCurveAttributes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 259 · function

```
void FControlRigSpaceChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

AST · строки 259–264

```
262 Вызывает OutCurveAttributes.SetPreExtrapolation(RCCE_None)
263 Вызывает OutCurveAttributes.SetPostExtrapolation(RCCE_None)
```

<a id="sym-46018"></a>

## FControlRigSpaceChannelCurveModel::SetCurveAttributes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 266 · function

```
void FControlRigSpaceChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 266–268

```
267 Пустое тело функции.
```

<a id="sym-46019"></a>

## FControlRigSpaceChannelCurveModel::CreateKeyProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 270 · function

```
void FControlRigSpaceChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 270–272

```
271 Пустое тело функции.
```

<a id="sym-46020"></a>

## FControlRigSpaceChannelCurveModel::GetTimeRange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 274 · function

```
void FControlRigSpaceChannelCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

AST · строки 274–295

```
276 Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
277 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
279 Если (Channel && Section)
281   Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
282   Если (Times.Num() == 0)
284     Записывает в MinTime значение 0.f
285     Записывает в MaxTime значение 0.f
287   Иначе
289     Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
290     Объявляет — double ToTime = TickResolution.AsInterval();
291     Записывает в MinTime значение static_cast<double> (Times[0].Value) * ToTime
292     Записывает в MaxTime значение static_cast<double>(Times[Times.Num() - 1].Value) * ToTime
```

<a id="sym-46021"></a>

## FControlRigSpaceChannelCurveModel::GetValueRange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 297 · function

```
void FControlRigSpaceChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 297–301

```
300 Записывает в MinValue значение MaxValue = 0.0
```

<a id="sym-46022"></a>

## FControlRigSpaceChannelCurveModel::GetNumKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 303 · function

```
int32 FControlRigSpaceChannelCurveModel::GetNumKeys() const
```

AST · строки 303–313

```
305 Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
307 Если (Channel)
309   Возвращает Channel->GetData().GetTimes().Num()
312 Возвращает 0
```

<a id="sym-46023"></a>

## FControlRigSpaceChannelCurveModel::BuildContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigSpaceChannelCurveModel.cpp, строка 315 · function

```
void FControlRigSpaceChannelCurveModel::BuildContextMenu(const FCurveEditor & CurveEditor,FMenuBuilder & MenuBuilder,TOptional<FCurvePointHandle> ClickedPoint)
```

AST · строки 315–341

```
317 Если (IsReadOnly())
319   Завершает вызов без значения
321 Если (ClickedPoint.IsSet())
323   Вызывает MenuBuilder.BeginSection("SpaceContextMenuSection", NSLOCTEXT("CurveEditor", "Space", "Space"))
325   Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
326   Объявляет — const FKeyHandle KeyHandle = ClickedPoint.GetValue().KeyHandle;
327   Если (Channel && KeyHandle != FKeyHandle::Invalid())
329     Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelData = Channel->GetData();
330     Объявляет — int32 KeyIndex = ChannelData.GetIndex(KeyHandle);
331     Объявляет — TArrayView<const FMovieSceneControlRigSpaceBaseKey> Values = ChannelData.GetValues();
332     Если (KeyIndex >= 0 && KeyIndex < Values.Num())
334       Вызывает FControlRigSpaceChannelHelpers::OpenBakeDialog(WeakSequencer.Pin().Get(), Channel, KeyIndex, WeakSection.Get())
339   Вызывает MenuBuilder.EndSection()
```

<a id="sym-46024"></a>

## UControlRigThumbnailRenderer::UControlRigThumbnailRenderer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigThumbnailRenderer.cpp, строка 19 · function

```
UControlRigThumbnailRenderer::UControlRigThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–23

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в RigBlueprint значение nullptr
```

<a id="sym-46025"></a>

## UControlRigThumbnailRenderer::CanVisualizeAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigThumbnailRenderer.cpp, строка 25 · function

```
bool UControlRigThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 25–67

```
27 Объявляет — FControlRigAssetInterfacePtr InRigBlueprint = Object;
28 Если (!InRigBlueprint)
30   Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = Object)
32     Записывает в InRigBlueprint значение RuntimeAsset->GetEditorOnlyData()
36 Если (InRigBlueprint)
38   Если (InRigBlueprint->GetRigModuleIcon())
40     Возвращает true
43   Объявляет — int32 MissingMeshCount = 0;
45   Перебор — for(const TSoftObjectPtr<UControlRigShapeLibrary>& ShapeLibrary : InRigBlueprint->GetShapeLibraries())
47     Если (ShapeLibrary.IsValid())
49       Вызывает InRigBlueprint->GetHierarchy()->ForEach<FRigControlElement>([&](FRigControlElement* ControlElement) -> bool { if (const FControlRigShapeDefinition* ShapeDef = ShapeLibrary->GetShapeByName(ControlElement->Settings.ShapeName)) { constexpr bool bDoNotLoad = false; if (!ShapeDef->GetShapeProxy(bDoNotLoad)) // not yet loaded { MissingMeshCount++; } } return true; // continue the iteration })
64   Возвращает MissingMeshCount == 0
66 Возвращает false
```

<a id="sym-46026"></a>

## UControlRigThumbnailRenderer::CanVisualizeAsset::__anon5ed3cf290102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigThumbnailRenderer.cpp, строка 50 · function

```
bool UControlRigThumbnailRenderer::CanVisualizeAsset::__anon5ed3cf290102(FRigControlElement* ControlElement)
```

Лямбда AST · строки 50–61

```
49 Захват лямбды — [&]
51 Если (const FControlRigShapeDefinition* ShapeDef = ShapeLibrary->GetShapeByName(ControlElement->Settings.ShapeName))
53   Объявляет — constexpr bool bDoNotLoad = false;
54   Если (!ShapeDef->GetShapeProxy(bDoNotLoad))
56     Операция — MissingMeshCount++
60 Возвращает true
```

<a id="sym-46027"></a>

## UControlRigThumbnailRenderer::Draw

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigThumbnailRenderer.cpp, строка 69 · function

```
void UControlRigThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 69–109

```
71 Записывает в RigBlueprint значение nullptr
73 Объявляет — FControlRigAssetInterfacePtr InRigBlueprint = Object;
74 Если (!InRigBlueprint)
76   Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = Object)
78     Записывает в InRigBlueprint значение RuntimeAsset->GetEditorOnlyData()
82 Если (InRigBlueprint)
84   Если (UTexture2D* ModuleIcon = InRigBlueprint->GetRigModuleIcon())
86     Вызывает Canvas->DrawTile(X, Y, Width, Height, 0, 0, 1, 1, FLinearColor::White, ModuleIcon->GetResource(), 1.f)
87     Завершает вызов без значения
90   Объявляет — UObject* ObjectToDraw = InRigBlueprint->GetPreviewSkeletalMesh().Get();
91   Если (ObjectToDraw == nullptr)
93     Записывает в ObjectToDraw значение InRigBlueprint.GetObject()
96   Записывает в RigBlueprint значение InRigBlueprint
97   Вызывает Super::Draw(ObjectToDraw, X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily)
99   Перебор — for (auto Pair : ShapeActors)
101     Если (Pair.Value && Pair.Value->GetOuter())
103       Вызывает Pair.Value->Rename(nullptr, GetTransientPackage())
104       Вызывает Pair.Value->MarkAsGarbage()
107   Вызывает ShapeActors.Reset()
```

<a id="sym-46028"></a>

## UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigThumbnailRenderer.cpp, строка 111 · function

```
void UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent(UObject * Object,UWorld * PreviewWorld)
```

AST · строки 111–257

```
113 Объявляет — TSharedRef<FSkeletalMeshThumbnailScene> ThumbnailScene = ThumbnailSceneCache.EnsureThumbnailScene(Object);
114 Если (ThumbnailScene->GetPreviewActor() && RigBlueprint && !RigBlueprint->GetShapeLibraries().IsEmpty() && RigBlueprint->GetRuntimeAssetInterface())
116   Если (RigBlueprint->GetRigModuleIcon())
118     Завершает вызов без значения
121   Объявляет — UControlRig* ControlRig = nullptr;
124   Объявляет — TArray<UObject*> ArchetypeInstances = RigBlueprint->GetRigVMAssetInterface()->GetArchetypeInstances(false, true);
125   Если (ArchetypeInstances.Num() > 0)
127     Записывает в ControlRig значение Cast<UControlRig>(ArchetypeInstances[0])
130   Объявляет — URigHierarchy* Hierarchy = nullptr;
131   Если (ControlRig == nullptr)
137     Записывает в Hierarchy значение RigBlueprint->GetHierarchy()
139   Иначе
141     Записывает в Hierarchy значение ControlRig->GetHierarchy()
144   Объявляет — FTransform ComponentToWorld = ThumbnailScene->GetPreviewActor()->GetSkeletalMeshComponent()->GetComponentToWorld();
146   Если (Hierarchy)
148     Вызывает Hierarchy->ForEach<FRigControlElement>([&](FRigControlElement* ControlElement) -> bool { switch (ControlElement->Settings.ControlType) { case ERigControlType::Float: case ERigControlType::ScaleFloat: case ERigControlType::Integer: case ERigControlType::Vector2D: case ERigControlType::Position: case ERigControlType::Scale: case ERigControlType::Rotator: case ERigControlType::Transform: case ERigControlType::TransformNoScale: case ERigControlType::EulerTransform: { if (const FControlRigShapeDefinition* ShapeDef = RigBlueprint->GetControlShapeByName(ControlElement->Settings.ShapeName)) { constexpr bool bDoNotLoad = false; UObject* Proxy = ShapeDef->GetShapeProxy(bDoNotLoad); if (Proxy == nullptr) // not yet loaded { return true; } AActor* ShapeActor = [Proxy, PreviewWorld]() -> AActor* { FActorSpawnParameters SpawnInfo; SpawnInfo.SpawnCollisionHandlingOverride = ESpawnActorCollisionHandlingMethod::AlwaysSpawn; SpawnInfo.bNoFail = true; SpawnInfo.ObjectFlags = RF_Transient; if (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Proxy)) { AStaticMeshActor* StaticMeshActor = PreviewWorld->SpawnActor<AStaticMeshActor>(SpawnInfo); StaticMeshActor->GetStaticMeshComponent()->SetStaticMesh(StaticMesh); return StaticMeshActor; } if (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Proxy)) { ASkeletalMeshActor* SkeletalMeshActor = PreviewWorld->SpawnActor<ASkeletalMeshActor>(SpawnInfo); SkeletalMeshActor->GetSkeletalMeshComponent()->SetSkeletalMesh(SkeletalMesh); return SkeletalMeshActor; } ensure(false); return nullptr; }(); if (ShapeActor) { ShapeActor->SetActorEnableCollision(false); UControlRigShapeLibrary* ShapeLibrary = ShapeDef->Library.Get(); if (!ShapeLibrary) // not yet loaded { return true; } UMaterial* DefaultMaterial = ShapeLibrary->DefaultMaterial.Get(); if (!DefaultMaterial) // not yet loaded { return true; } UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(DefaultMaterial, ShapeActor); MaterialInstance->SetVectorParameterValue(ShapeLibrary->MaterialColorParameter, FVector(ControlElement->Settings.ShapeColor)); UPrimitiveComponent* Component = [ShapeActor]() -> UPrimitiveComponent* { if (AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>(ShapeActor)) { return StaticMeshActor->GetStaticMeshComponent(); } if (ASkeletalMeshActor* SkeletalMeshActor = Cast<ASkeletalMeshActor>(ShapeActor)) { return SkeletalMeshActor->GetSkeletalMeshComponent(); } ensure(false); return nullptr; }(); if (Component) { for (int32 Index = 0; Index < Component->GetNumMaterials(); ++Index) { Component->SetMaterial(Index, MaterialInstance); } } const FTransform ShapeGlobalTransform = Hierarchy->GetGlobalControlShapeTransform(ControlElement->GetKey()); ShapeActor->SetActorTransform(ShapeDef->Transform * ShapeGlobalTransform); ShapeActors.Add(ControlElement->GetFName(), ShapeActor); } } break; } default: { break; } } return true; })
```

<a id="sym-46029"></a>

## UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent::__anon5ed3cf290202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigThumbnailRenderer.cpp, строка 149 · function

```
bool UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent::__anon5ed3cf290202(FRigControlElement* ControlElement)
```

Лямбда AST · строки 149–254

```
148 Захват лямбды — [&]
150 Выбор ветви — switch (ControlElement->Settings.ControlType)
152   Ветка ERigControlType::Float
153   Ветка ERigControlType::ScaleFloat
154   Ветка ERigControlType::Integer
155   Ветка ERigControlType::Vector2D
156   Ветка ERigControlType::Position
157   Ветка ERigControlType::Scale
158   Ветка ERigControlType::Rotator
159   Ветка ERigControlType::Transform
160   Ветка ERigControlType::TransformNoScale
161   Ветка ERigControlType::EulerTransform
163     Если (const FControlRigShapeDefinition* ShapeDef = RigBlueprint->GetControlShapeByName(ControlElement->Settings.ShapeName))
165       Объявляет — constexpr bool bDoNotLoad = false;
166       Объявляет — UObject* Proxy = ShapeDef->GetShapeProxy(bDoNotLoad);
167       Если (Proxy == nullptr)
169         Возвращает true
172       Объявляет — AActor* ShapeActor = [Proxy, PreviewWorld]() -> AActor* { FActorSpawnParameters SpawnInfo; SpawnInfo.SpawnCollisionHandlingOverride = ESpawnActorCollisionHandlingMethod::AlwaysSpawn; SpawnInfo.bNoFail = true; SpawnInfo.ObjectFlags = RF_Transient; if (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Proxy)) { AStaticMeshActor* StaticMeshActor = PreviewWorld->SpawnActor<AStaticMeshActor>(SpawnInfo); StaticMeshActor->GetStaticMeshComponent()->SetStaticMesh(StaticMesh); return StaticMeshActor; } if (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Proxy)) { ASkeletalMeshActor* SkeletalMeshActor = PreviewWorld->SpawnActor<ASkeletalMeshActor>(SpawnInfo); SkeletalMeshActor->GetSkeletalMeshComponent()->SetSkeletalMesh(SkeletalMesh); return SkeletalMeshActor; } ensure(false); return nullptr; }();
197       Если (ShapeActor)
199         Вызывает ShapeActor->SetActorEnableCollision(false)
201         Объявляет — UControlRigShapeLibrary* ShapeLibrary = ShapeDef->Library.Get();
202         Если (!ShapeLibrary)
204           Возвращает true
207         Объявляет — UMaterial* DefaultMaterial = ShapeLibrary->DefaultMaterial.Get();
208         Если (!DefaultMaterial)
210           Возвращает true
213         Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(DefaultMaterial, ShapeActor);
214         Вызывает MaterialInstance->SetVectorParameterValue(ShapeLibrary->MaterialColorParameter, FVector(ControlElement->Settings.ShapeColor))
216         Объявляет — UPrimitiveComponent* Component = [ShapeActor]() -> UPrimitiveComponent* { if (AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>(ShapeActor)) { return StaticMeshActor->GetStaticMeshComponent(); } if (ASkeletalMeshActor* SkeletalMeshActor = Cast<ASkeletalMeshActor>(ShapeActor)) { return SkeletalMeshActor->GetSkeletalMeshComponent(); } ensure(false); return nullptr; }();
232         Если (Component)
234           Цикл — for (int32 Index = 0; Index < Component->GetNumMaterials(); ++Index)
236             Вызывает Component->SetMaterial(Index, MaterialInstance)
240         Объявляет — const FTransform ShapeGlobalTransform = Hierarchy->GetGlobalControlShapeTransform(ControlElement->GetKey());
241         Вызывает ShapeActor->SetActorTransform(ShapeDef->Transform * ShapeGlobalTransform)
243         Вызывает ShapeActors.Add(ControlElement->GetFName(), ShapeActor)
246     Выходит из ближайшего цикла или switch — break;
248   Ветка default
250     Выходит из ближайшего цикла или switch — break;
253 Возвращает true
```

<a id="sym-46030"></a>

## UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent::__anon5ed3cf290202::__anon5ed3cf290302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigThumbnailRenderer.cpp, строка 173 · function

```
AActor * UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent::__anon5ed3cf290202::__anon5ed3cf290302()
```

Лямбда AST · строки 173–195

```
172 Захват лямбды — [Proxy, PreviewWorld]
174 Объявляет — FActorSpawnParameters SpawnInfo;
175 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
176 Записывает в SpawnInfo.bNoFail значение true
177 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
179 Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Proxy))
181   Объявляет — AStaticMeshActor* StaticMeshActor = PreviewWorld->SpawnActor<AStaticMeshActor>(SpawnInfo);
182   Вызывает StaticMeshActor->GetStaticMeshComponent()->SetStaticMesh(StaticMesh)
183   Возвращает StaticMeshActor
186 Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Proxy))
188   Объявляет — ASkeletalMeshActor* SkeletalMeshActor = PreviewWorld->SpawnActor<ASkeletalMeshActor>(SpawnInfo);
189   Вызывает SkeletalMeshActor->GetSkeletalMeshComponent()->SetSkeletalMesh(SkeletalMesh)
190   Возвращает SkeletalMeshActor
193 Вызывает ensure(false)
194 Возвращает nullptr
```

<a id="sym-46031"></a>

## UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent::__anon5ed3cf290202::__anon5ed3cf290402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigThumbnailRenderer.cpp, строка 217 · function

```
UPrimitiveComponent * UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent::__anon5ed3cf290202::__anon5ed3cf290402()
```

Лямбда AST · строки 217–230

```
216 Захват лямбды — [ShapeActor]
218 Если (AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>(ShapeActor))
220   Возвращает StaticMeshActor->GetStaticMeshComponent()
223 Если (ASkeletalMeshActor* SkeletalMeshActor = Cast<ASkeletalMeshActor>(ShapeActor))
225   Возвращает SkeletalMeshActor->GetSkeletalMeshComponent()
228 Вызывает ensure(false)
229 Возвращает nullptr
```

<a id="sym-46032"></a>

## UE::ControlRigEditor::FConstrainToolsManager::FConstrainToolsManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 16 · function

```
UE::ControlRigEditor::FConstrainToolsManager::FConstrainToolsManager(const TSharedRef<FTabManager> & InToolkitTabManager,const TSharedRef<FWorkspaceItem> & InWorkspaceMenuGroup,const TSharedRef<FUICommandList> & InToolkitCommandList,FControlRigEditMode & InOwningEditMode,const TSharedRef<FRigSelectionViewModel> & InSelectionViewModel)
```

AST · строки 16–30

```
23 Инициализирует — : TabManager(InToolkitTabManager) , WeakCommandList(InToolkitCommandList) , OwningEditMode(InOwningEditMode) , SelectionViewModel(InSelectionViewModel)
28 Вызывает RegisterTabSpawner(TabManager, InWorkspaceMenuGroup)
29 Вызывает BindCommands()
```

<a id="sym-46033"></a>

## UE::ControlRigEditor::FConstrainToolsManager::~FConstrainToolsManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 32 · function

```
UE::ControlRigEditor::FConstrainToolsManager::~FConstrainToolsManager()
```

AST · строки 32–37

```
34 Вызывает HideWidget()
35 Вызывает UnregisterTabSpawner(TabManager)
36 Вызывает UnbindCommands()
```

<a id="sym-46034"></a>

## UE::ControlRigEditor::FConstrainToolsManager::ToggleVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 39 · function

```
void UE::ControlRigEditor::FConstrainToolsManager::ToggleVisibility() const
```

AST · строки 39–49

```
41 Если (IsShowingWidget())
43   Вызывает HideWidget()
45 Иначе
47   Вызывает ShowWidget()
```

<a id="sym-46035"></a>

## UE::ControlRigEditor::FConstrainToolsManager::ShowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 51 · function

```
void UE::ControlRigEditor::FConstrainToolsManager::ShowWidget() const
```

AST · строки 51–60

```
53 Вызывает TabManager->TryInvokeTab(FControlRigEditModeToolkit::ConstrainingTabName)
55 Если (const TSharedPtr<SConstrainToolsRoot> WidgetContentPin = ConstrainWindowContent.Pin())
57   Объявляет — EControlRigConstrainTab TabState = UControlRigEditModeSettings::Get()->LastUIStates.ConstraintsTabState.LastOpenInlineTab;
58   Вызывает WidgetContentPin->OpenTab(TabState)
```

<a id="sym-46036"></a>

## UE::ControlRigEditor::FConstrainToolsManager::HideWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 62 · function

```
void UE::ControlRigEditor::FConstrainToolsManager::HideWidget() const
```

AST · строки 62–68

```
64 Если (const TSharedPtr<SDockTab> Tab = SpawnedTab.Pin())
66   Вызывает Tab->RequestCloseTab()
```

<a id="sym-46037"></a>

## UE::ControlRigEditor::FConstrainToolsManager::IsShowingWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 70 · function

```
bool UE::ControlRigEditor::FConstrainToolsManager::IsShowingWidget() const
```

Возвращает результат SpawnedTab.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает SpawnedTab.IsValid()
```

<a id="sym-46038"></a>

## UE::ControlRigEditor::FConstrainToolsManager::RegisterTabSpawner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 75 · function

```
void UE::ControlRigEditor::FConstrainToolsManager::RegisterTabSpawner(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FWorkspaceItem> & InWorkspaceMenuGroup)
```

AST · строки 75–85

```
77 Вызывает InTabManager->RegisterTabSpawner( FControlRigEditModeToolkit::ConstrainingTabName, FOnSpawnTab::CreateRaw(this, &FConstrainToolsManager::SpawnSnapperTab) ) .SetDisplayName(LOCTEXT("Tab.Title", "Constrain")) .SetTooltipText(LOCTEXT("Tab.ToolTip", "Snap child objects to a parent object over a set of frames.")) .SetIcon(FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.ConstraintTools"))) .SetGroup(InWorkspaceMenuGroup)
84 Вызывает InTabManager->RegisterDefaultTabWindowSize(FControlRigEditModeToolkit::ConstrainingTabName, FVector2D(380, 500))
```

<a id="sym-46039"></a>

## UE::ControlRigEditor::FConstrainToolsManager::UnregisterTabSpawner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 87 · function

```
void UE::ControlRigEditor::FConstrainToolsManager::UnregisterTabSpawner(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление InTabManager->UnregisterTabSpawner с аргументами FControlRigEditModeToolkit::ConstrainingTabName. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает InTabManager->UnregisterTabSpawner(FControlRigEditModeToolkit::ConstrainingTabName)
```

<a id="sym-46040"></a>

## UE::ControlRigEditor::FConstrainToolsManager::SpawnSnapperTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 92 · function

```
TSharedRef<SDockTab> UE::ControlRigEditor::FConstrainToolsManager::SpawnSnapperTab(const FSpawnTabArgs & Args)
```

AST · строки 92–104

```
94 Возвращает SAssignNew(SpawnedTab, SDockTab) [ SAssignNew(ConstrainWindowContent, SConstrainToolsRoot, OwningEditMode, SelectionViewModel) .OnTabSelected_Lambda([](EControlRigConstrainTab NewTab) { UControlRigEditModeSettings* Settings = UControlRigEditModeSettings::Get(); Settings->LastUIStates.ConstraintsTabState.LastOpenInlineTab = NewTab; Settings->SaveConfig(); }) ]
```

<a id="sym-46041"></a>

## UE::ControlRigEditor::FConstrainToolsManager::SpawnSnapperTab::__anon7a6f61020102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 98 · function

```
UE::ControlRigEditor::FConstrainToolsManager::SpawnSnapperTab::__anon7a6f61020102(EControlRigConstrainTab NewTab)
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — []
99 Объявляет — UControlRigEditModeSettings* Settings = UControlRigEditModeSettings::Get();
100 Записывает в Settings->LastUIStates.ConstraintsTabState.LastOpenInlineTab значение NewTab
101 Вызывает Settings->SaveConfig()
```

<a id="sym-46042"></a>

## UE::ControlRigEditor::FConstrainToolsManager::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 106 · function

```
void UE::ControlRigEditor::FConstrainToolsManager::BindCommands()
```

AST · строки 106–119

```
108 Объявляет — const TSharedPtr<FUICommandList> CommandListPin = WeakCommandList.Pin();
109 Если (!CommandListPin)
111   Завершает вызов без значения
114 Объявляет — FControlRigEditModeCommands& Commands = FControlRigEditModeCommands::Get();
115 Вызывает CommandListPin->MapAction(Commands.ToggleConstrainTab, FExecuteAction::CreateRaw(this, &FConstrainToolsManager::ToggleVisibility))
116 Вызывает CommandListPin->MapAction(Commands.OpenSpacesTab, FExecuteAction::CreateRaw(this, &FConstrainToolsManager::HandleOpenTabCommand, EControlRigConstrainTab::Spaces))
117 Вызывает CommandListPin->MapAction(Commands.OpenConstraintsTab, FExecuteAction::CreateRaw(this, &FConstrainToolsManager::HandleOpenTabCommand, EControlRigConstrainTab::Constraints))
118 Вызывает CommandListPin->MapAction(Commands.OpenSnapperTab, FExecuteAction::CreateRaw(this, &FConstrainToolsManager::HandleOpenTabCommand, EControlRigConstrainTab::Snapper))
```

<a id="sym-46043"></a>

## UE::ControlRigEditor::FConstrainToolsManager::UnbindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 121 · function

```
void UE::ControlRigEditor::FConstrainToolsManager::UnbindCommands()
```

AST · строки 121–134

```
123 Объявляет — const TSharedPtr<FUICommandList> CommandListPin = WeakCommandList.Pin();
124 Если (!CommandListPin || !FControlRigEditModeCommands::IsRegistered())
126   Завершает вызов без значения
129 Объявляет — FControlRigEditModeCommands& Commands = FControlRigEditModeCommands::Get();
130 Вызывает CommandListPin->UnmapAction(Commands.ToggleConstrainTab)
131 Вызывает CommandListPin->UnmapAction(Commands.OpenSpacesTab)
132 Вызывает CommandListPin->UnmapAction(Commands.OpenConstraintsTab)
133 Вызывает CommandListPin->UnmapAction(Commands.OpenSnapperTab)
```

<a id="sym-46044"></a>

## UE::ControlRigEditor::FConstrainToolsManager::HandleOpenTabCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.cpp, строка 136 · function

```
void UE::ControlRigEditor::FConstrainToolsManager::HandleOpenTabCommand(EControlRigConstrainTab InTab)
```

AST · строки 136–145

```
139 Вызывает ShowWidget()
141 Если (const TSharedPtr<SConstrainToolsRoot> WidgetContentPin = ConstrainWindowContent.Pin())
143   Вызывает WidgetContentPin->OpenTab(InTab)
```

<a id="sym-46045"></a>

## UE::ControlRigEditor::FConstrainToolsManager::FConstrainToolsManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 34 · prototype

```
UE::ControlRigEditor::FConstrainToolsManager::FConstrainToolsManager(const TSharedRef<FTabManager> & InToolkitTabManager,const TSharedRef<FWorkspaceItem> & InWorkspaceMenuGroup,const TSharedRef<FUICommandList> & InToolkitCommandList,FControlRigEditMode & InOwningEditMode UE_LIFETIMEBOUND,const TSharedRef<FRigSelectionViewModel> & InSelectionViewModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-46046"></a>

## UE::ControlRigEditor::FConstrainToolsManager::~FConstrainToolsManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 41 · prototype

```
UE::ControlRigEditor::FConstrainToolsManager::~FConstrainToolsManager()
```

[Разбор связанной реализации](symbols-0047.md#sym-46033)

<a id="sym-46047"></a>

## UE::ControlRigEditor::FConstrainToolsManager::ToggleVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 43 · prototype

```
void UE::ControlRigEditor::FConstrainToolsManager::ToggleVisibility() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46034)

<a id="sym-46048"></a>

## UE::ControlRigEditor::FConstrainToolsManager::ShowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 44 · prototype

```
void UE::ControlRigEditor::FConstrainToolsManager::ShowWidget() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46035)

<a id="sym-46049"></a>

## UE::ControlRigEditor::FConstrainToolsManager::HideWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 45 · prototype

```
void UE::ControlRigEditor::FConstrainToolsManager::HideWidget() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46036)

<a id="sym-46050"></a>

## UE::ControlRigEditor::FConstrainToolsManager::IsShowingWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 46 · prototype

```
bool UE::ControlRigEditor::FConstrainToolsManager::IsShowingWidget() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46037)

<a id="sym-46051"></a>

## UE::ControlRigEditor::FConstrainToolsManager::RegisterTabSpawner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 66 · prototype

```
void UE::ControlRigEditor::FConstrainToolsManager::RegisterTabSpawner(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FWorkspaceItem> & InWorkspaceMenuGroup)
```

[Разбор связанной реализации](symbols-0047.md#sym-46038)

Комментарий исходника

```
Tab spawning
```

<a id="sym-46052"></a>

## UE::ControlRigEditor::FConstrainToolsManager::UnregisterTabSpawner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 67 · prototype

```
void UE::ControlRigEditor::FConstrainToolsManager::UnregisterTabSpawner(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0047.md#sym-46039)

<a id="sym-46053"></a>

## UE::ControlRigEditor::FConstrainToolsManager::SpawnSnapperTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 68 · prototype

```
TSharedRef<SDockTab> UE::ControlRigEditor::FConstrainToolsManager::SpawnSnapperTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0047.md#sym-46040)

<a id="sym-46054"></a>

## UE::ControlRigEditor::FConstrainToolsManager::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 71 · prototype

```
void UE::ControlRigEditor::FConstrainToolsManager::BindCommands()
```

[Разбор связанной реализации](symbols-0047.md#sym-46042)

Комментарий исходника

```
Commands
```

<a id="sym-46055"></a>

## UE::ControlRigEditor::FConstrainToolsManager::UnbindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 72 · prototype

```
void UE::ControlRigEditor::FConstrainToolsManager::UnbindCommands()
```

[Разбор связанной реализации](symbols-0047.md#sym-46043)

<a id="sym-46056"></a>

## UE::ControlRigEditor::FConstrainToolsManager::HandleOpenTabCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/ConstrainToolsManager.h, строка 73 · prototype

```
void UE::ControlRigEditor::FConstrainToolsManager::HandleOpenTabCommand(EControlRigConstrainTab InTab)
```

[Разбор связанной реализации](symbols-0047.md#sym-46044)

<a id="sym-46057"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.cpp, строка 19 · function

```
void UE::ControlRigEditor::SConstrainToolsRoot::Construct(const FArguments & InArgs,FControlRigEditMode & InOwningEditMode,const TSharedRef<FRigSelectionViewModel> & InSelectionViewModel)
```

AST · строки 19–55

```
23 Операция — static_assert( static_cast<int32>(EControlRigConstrainTab::Spaces) == 0 && static_cast<int32>(EControlRigConstrainTab::Constraints) == 1 && static_cast<int32>(EControlRigConstrainTab::Snapper) == 2, "Open tab relies on this order. Update the code accordingly." );
30 Записывает в OnTabSelectedDelegate значение InArgs._OnTabSelected
32 Операция — ChildSlot [ SAssignNew(InlineTabs, SInlineTabPanel) .Tabs({ FInlineTabArgs() .SetLabel(LOCTEXT("Spaces", "Spaces")) .SetContent(CreateSpacesContent(InOwningEditMode, InSelectionViewModel)) .SetOnTabSelected(FSimpleDelegate::CreateSP(this, &SConstrainToolsRoot::BroadcastOnTabSelected, EControlRigConstrainTab::Spaces)) .SetIcon(FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.Constrain.Spaces")), FInlineTabArgs() .SetLabel(LOCTEXT("Constraints", "Constraints")) .SetContent(CreateConstraintsContent(InOwningEditMode, InSelectionViewModel)) .SetOnTabSelected(FSimpleDelegate::CreateSP(this, &SConstrainToolsRoot::OnTabSelected_ConstraintsEditionWidget)) .SetIcon(FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.Constrain.Constraints")), FInlineTabArgs() .SetLabel(LOCTEXT("Snapper", "Snapper")) .SetContent(CreateSnapperContent()) .SetOnTabSelected(FSimpleDelegate::CreateSP(this, &SConstrainToolsRoot::BroadcastOnTabSelected, EControlRigConstrainTab::Snapper)) .SetIcon(FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.Constrain.Snapper")), }) ]
```

<a id="sym-46058"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::OpenTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.cpp, строка 57 · function

```
void UE::ControlRigEditor::SConstrainToolsRoot::OpenTab(EControlRigConstrainTab InTab) const
```

AST · строки 57–61

```
60 Вызывает InlineTabs->SwitchToTab(static_cast<int32>(InTab))
```

<a id="sym-46059"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::CreateSpacesContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.cpp, строка 63 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstrainToolsRoot::CreateSpacesContent(FControlRigEditMode & InOwningEditMode,const TSharedRef<FRigSelectionViewModel> & InSelectionViewModel)
```

AST · строки 63–70

```
65 Объявляет — using namespace UE::ControlRigEditor;
66 Объявляет — const FInitialSpacePickerSelection InitialSelection = DetermineInitialSpacePickerSelection(InOwningEditMode);
68 Возвращает SNew(SRigLevelEditorSpacePicker, InOwningEditMode, InSelectionViewModel) .InitialSelection(InitialSelection.WeakHierarchyToControlsMap)
```

<a id="sym-46060"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::CreateConstraintsContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.cpp, строка 72 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstrainToolsRoot::CreateConstraintsContent(FControlRigEditMode & InOwningMode,const TSharedRef<FRigSelectionViewModel> & InSelectionViewModel)
```

AST · строки 72–78

```
76 Возвращает SAssignNew(ConstrainsEditionWidget, SConstraintsEditionWidget_ConstrainPanel, InOwningMode, InSelectionViewModel) .InitiallyCollapsed(false)
```

<a id="sym-46061"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::CreateSnapperContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.cpp, строка 80 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstrainToolsRoot::CreateSnapperContent()
```

Возвращает результат SNew с аргументами SControlRigSnapper. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает SNew(SControlRigSnapper)
```

<a id="sym-46062"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::OnTabSelected_ConstraintsEditionWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.cpp, строка 85 · function

```
void UE::ControlRigEditor::SConstrainToolsRoot::OnTabSelected_ConstraintsEditionWidget() const
```

AST · строки 85–89

```
87 Вызывает ConstrainsEditionWidget->RefreshConstraintList()
88 Вызывает BroadcastOnTabSelected(EControlRigConstrainTab::Constraints)
```

<a id="sym-46063"></a>

## UE::ControlRigEditor::DECLARE_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.h, строка 18 · prototype

```
UE::ControlRigEditor::DECLARE_DELEGATE_OneParam(FOnTabSelected,EControlRigConstrainTab)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTabSelected,EControlRigConstrainTab). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-46064"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.h, строка 31 · function

```
UE::ControlRigEditor::SConstrainToolsRoot::SLATE_BEGIN_ARGS(SConstrainToolsRoot)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-46065"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::SLATE_EVENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.h, строка 33 · prototype

```
UE::ControlRigEditor::SConstrainToolsRoot::SLATE_EVENT(FOnTabSelected,OnTabSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked when one of the named tabs is selected.
```

<a id="sym-46066"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::OpenTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.h, строка 39 · prototype

```
void UE::ControlRigEditor::SConstrainToolsRoot::OpenTab(EControlRigConstrainTab InTab) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46058)

Комментарий исходника

```
Opens the specified tab.
```

<a id="sym-46067"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::CreateSpacesContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.h, строка 52 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstrainToolsRoot::CreateSpacesContent(FControlRigEditMode & InOwningEditMode,const TSharedRef<FRigSelectionViewModel> & InSelectionViewModel)
```

[Разбор связанной реализации](symbols-0047.md#sym-46059)

<a id="sym-46068"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::CreateConstraintsContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstrainToolsRoot::CreateConstraintsContent(FControlRigEditMode & InOwningMode,const TSharedRef<FRigSelectionViewModel> & InSelectionViewModel)
```

[Разбор связанной реализации](symbols-0047.md#sym-46060)

<a id="sym-46069"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::CreateSnapperContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstrainToolsRoot::CreateSnapperContent()
```

[Разбор связанной реализации](symbols-0047.md#sym-46061)

<a id="sym-46070"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::OnTabSelected_ConstraintsEditionWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.h, строка 57 · prototype

```
void UE::ControlRigEditor::SConstrainToolsRoot::OnTabSelected_ConstraintsEditionWidget() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46062)

Комментарий исходника

```
Refreshes the list when we switch to the tab.
```

<a id="sym-46071"></a>

## UE::ControlRigEditor::SConstrainToolsRoot::BroadcastOnTabSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstrainToolsRoot.h, строка 59 · function

```
void UE::ControlRigEditor::SConstrainToolsRoot::BroadcastOnTabSelected(EControlRigConstrainTab ControlRigConstrainTab) const
```

Передаёт управление OnTabSelectedDelegate.ExecuteIfBound с аргументами ControlRigConstrainTab. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает OnTabSelectedDelegate.ExecuteIfBound(ControlRigConstrainTab)
```

<a id="sym-46072"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 18 · function

```
void UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::Construct(const FArguments & InArgs,FControlRigEditMode & InEditMode,const TSharedRef<FRigSelectionViewModel> & InSelectionViewModel)
```

AST · строки 18–65

```
22 Записывает в OwningEditMode значение &InEditMode
23 Записывает в SelectionViewModel значение InSelectionViewModel
25 Вызывает InSelectionViewModel->OnControlSelected().AddSP(this, &SConstraintsEditionWidget_ConstrainPanel::OnControlSelected)
27 Объявляет — constexpr float TopAreaHeight = 22;
28 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2.f) [ SAssignNew(ConstraintsEditionWidget, SConstraintsEditionWidget) // We need to make sure the splitter "row" we're adding is the same height. .LeftSplitterContent() [ SNew(SBox).HeightOverride(TopAreaHeight) [ SNullWidget::NullWidget ] ] .MiddleSplitterContent() [ SNew(SBox).HAlign(HAlign_Left).HeightOverride(TopAreaHeight) [ CreateSelectionComboButton() ] ] .RightSplitterContent() [ SNew(SBox).HeightOverride(TopAreaHeight) [ SNullWidget::NullWidget ] ] .LeftButtonArea() [ CreateAddConstraintButton() ] ] ] ]
64 Вызывает ConstraintsEditionWidget->SetShowConstraints(FBaseConstraintListWidget::EShowConstraints::ShowLevelSequence)
```

<a id="sym-46073"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::~SConstraintsEditionWidget_ConstrainPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 67 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::~SConstraintsEditionWidget_ConstrainPanel()
```

AST · строки 67–70

```
69 Вызывает SelectionViewModel->OnControlSelected().RemoveAll(this)
```

<a id="sym-46074"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 72 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton()
```

AST · строки 72–103

```
74 Возвращает SNew(SComboButton) .OnGetMenuContent_Lambda([this]() { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.BeginSection("Constraints"); for (int32 Index = 0; Index < 4; ++Index) { const FBaseConstraintListWidget::EShowConstraints Constraints = static_cast<FBaseConstraintListWidget::EShowConstraints>(Index); FUIAction ItemAction(FExecuteAction::CreateSP(this, &SConstraintsEditionWidget_ConstrainPanel::OnSelectShowConstraints, Index)); const TAttribute<FText> Text = ConstraintsEditionWidget->GetShowConstraintsText(Constraints); const TAttribute<FText> Tooltip = ConstraintsEditionWidget->GetShowConstraintsTooltip(Constraints); MenuBuilder.AddMenuEntry(Text, Tooltip, FSlateIcon(), ItemAction); } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text_Lambda([this](){ return GetShowConstraintsName(); }) .ToolTipText_Lambda([this]() { return GetShowConstraintsTooltip(); }) ] ]
```

<a id="sym-46075"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton::__anon94bb43400102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 76 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton::__anon94bb43400102()
```

Лямбда AST · строки 76–91

```
75 Захват лямбды — [this]
77 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
79 Вызывает MenuBuilder.BeginSection("Constraints")
80 Цикл — for (int32 Index = 0; Index < 4; ++Index)
82   Объявляет — const FBaseConstraintListWidget::EShowConstraints Constraints = static_cast<FBaseConstraintListWidget::EShowConstraints>(Index);
83   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &SConstraintsEditionWidget_ConstrainPanel::OnSelectShowConstraints, Index));
84   Объявляет — const TAttribute<FText> Text = ConstraintsEditionWidget->GetShowConstraintsText(Constraints);
85   Объявляет — const TAttribute<FText> Tooltip = ConstraintsEditionWidget->GetShowConstraintsTooltip(Constraints);
86   Вызывает MenuBuilder.AddMenuEntry(Text, Tooltip, FSlateIcon(), ItemAction)
88 Вызывает MenuBuilder.EndSection()
90 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-46076"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton::__anon94bb43400202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 99 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton::__anon94bb43400202()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Возвращает GetShowConstraintsName()
```

<a id="sym-46077"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton::__anon94bb43400302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 100 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton::__anon94bb43400302()
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [this]
100 Возвращает GetShowConstraintsTooltip()
```

<a id="sym-46078"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 105 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton()
```

AST · строки 105–128

```
107 Объявляет — const auto IsEnabled = [this] { const ULevel* CurrentLevel = OwningEditMode->GetWorld()->GetCurrentLevel(); const TArray<AActor*> SelectedActors = ObjectPtrDecay(CurrentLevel->Actors).FilterByPredicate([](const AActor* Actor) { return Actor && Actor->IsSelected(); }); return !SelectedActors.IsEmpty(); };
117 Возвращает SNew(SPositiveActionButton) .IsEnabled_Lambda(IsEnabled) .OnClicked(this, &SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked) .Cursor(EMouseCursor::Default) .Text(LOCTEXT("AddConstraint.Label", "Add")) .ToolTipText_Lambda([IsEnabled] { return IsEnabled() ? LOCTEXT("AddConstraint.ToolTip.Enabled", "Add constraint") : LOCTEXT("AddConstraint.ToolTip.Disabled", "Select a control rig to add constraint"); })
```

<a id="sym-46079"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton::__anon94bb43400402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 108 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton::__anon94bb43400402
```

Лямбда AST · строки 108–115

```
107 Захват лямбды — [this]
109 Объявляет — const ULevel* CurrentLevel = OwningEditMode->GetWorld()->GetCurrentLevel();
110 Объявляет — const TArray<AActor*> SelectedActors = ObjectPtrDecay(CurrentLevel->Actors).FilterByPredicate([](const AActor* Actor) { return Actor && Actor->IsSelected(); });
114 Возвращает !SelectedActors.IsEmpty()
```

<a id="sym-46080"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton::__anon94bb43400402::__anon94bb43400502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 111 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton::__anon94bb43400402::__anon94bb43400502(const AActor* Actor)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — []
112 Возвращает Actor && Actor->IsSelected()
```

<a id="sym-46081"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton::__anon94bb43400602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 123 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton::__anon94bb43400602
```

Лямбда AST · строки 123–127

```
122 Захват лямбды — [IsEnabled]
124 Возвращает IsEnabled() ? LOCTEXT("AddConstraint.ToolTip.Enabled", "Add constraint") : LOCTEXT("AddConstraint.ToolTip.Disabled", "Select a control rig to add constraint")
```

<a id="sym-46082"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::OnSelectShowConstraints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 130 · function

```
void UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::OnSelectShowConstraints(int32 Index)
```

AST · строки 130–137

```
132 Если (ConstraintsEditionWidget.IsValid())
134   Объявляет — const SConstraintsEditionWidget::EShowConstraints ShowConstraint = static_cast<SConstraintsEditionWidget::EShowConstraints>(Index);
135   Вызывает ConstraintsEditionWidget->SetShowConstraints(ShowConstraint)
```

<a id="sym-46083"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 139 · function

```
FReply UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked()
```

AST · строки 139–179

```
141 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
143 Объявляет — const auto AddConstraintWidget = [&](ETransformConstraintType InConstraintType) { const TSharedRef<SConstraintMenuEntry> Entry = SNew(SConstraintMenuEntry, InConstraintType) .OnConstraintCreated_Lambda([this]() { ConstraintsEditionWidget->RefreshConstraintList(); ConstraintsEditionWidget->ResetParent(); }) .OnGetParent_Lambda([this]() { const FConstrainable InvalidParent; return ConstraintsEditionWidget ? ConstraintsEditionWidget->GetParent() : InvalidParent; }); MenuBuilder.AddWidget(Entry, FText::GetEmpty(), true); };
160 Вызывает MenuBuilder.BeginSection("CreateConstraint", LOCTEXT("CreateConstraintHeader", "Create New..."))
162 Вызывает AddConstraintWidget(ETransformConstraintType::Translation)
163 Вызывает AddConstraintWidget(ETransformConstraintType::Rotation)
164 Вызывает AddConstraintWidget(ETransformConstraintType::Scale)
165 Вызывает AddConstraintWidget(ETransformConstraintType::Parent)
166 Вызывает AddConstraintWidget(ETransformConstraintType::LookAt)
168 Вызывает MenuBuilder.EndSection()
170 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
178 Возвращает FReply::Handled()
```

<a id="sym-46084"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked::__anon94bb43400702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 144 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked::__anon94bb43400702(ETransformConstraintType InConstraintType)
```

Лямбда AST · строки 144–158

```
143 Захват лямбды — [&]
145 Объявляет — const TSharedRef<SConstraintMenuEntry> Entry = SNew(SConstraintMenuEntry, InConstraintType) .OnConstraintCreated_Lambda([this]() { ConstraintsEditionWidget->RefreshConstraintList(); ConstraintsEditionWidget->ResetParent(); }) .OnGetParent_Lambda([this]() { const FConstrainable InvalidParent; return ConstraintsEditionWidget ? ConstraintsEditionWidget->GetParent() : InvalidParent; });
157 Вызывает MenuBuilder.AddWidget(Entry, FText::GetEmpty(), true)
```

<a id="sym-46085"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked::__anon94bb43400702::__anon94bb43400802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 148 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked::__anon94bb43400702::__anon94bb43400802()
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — [this]
149 Вызывает ConstraintsEditionWidget->RefreshConstraintList()
150 Вызывает ConstraintsEditionWidget->ResetParent()
```

<a id="sym-46086"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked::__anon94bb43400702::__anon94bb43400902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 153 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked::__anon94bb43400702::__anon94bb43400902()
```

Лямбда AST · строки 153–156

```
152 Захват лямбды — [this]
154 Объявляет — const FConstrainable InvalidParent;
155 Возвращает ConstraintsEditionWidget ? ConstraintsEditionWidget->GetParent() : InvalidParent
```

<a id="sym-46087"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::GetShowConstraintsName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 181 · function

```
FText UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::GetShowConstraintsName() const
```

AST · строки 181–186

```
183 Возвращает ConstraintsEditionWidget.IsValid() ? ConstraintsEditionWidget->GetShowConstraintsText(FBaseConstraintListWidget::ShowConstraints) : FText::GetEmpty()
```

<a id="sym-46088"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::GetShowConstraintsTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 188 · function

```
FText UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::GetShowConstraintsTooltip() const
```

AST · строки 188–193

```
190 Возвращает ConstraintsEditionWidget.IsValid() ? ConstraintsEditionWidget->GetShowConstraintsTooltip(FBaseConstraintListWidget::ShowConstraints) : FText::GetEmpty()
```

<a id="sym-46089"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::OnControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.cpp, строка 195 · function

```
void UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::OnControlSelected(UControlRig * Subject,FRigControlElement * RigControlElement,bool bIsSelected) const
```

AST · строки 195–201

```
197 Если (Subject && Subject->GetHierarchy())
199   Вызывает ConstraintsEditionWidget->InvalidateConstraintList()
```

<a id="sym-46090"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 26 · function

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::SLATE_BEGIN_ARGS(SConstraintsEditionWidget_ConstrainPanel)
```

AST · строки 26–28

```
27 Инициализирует — : _InitiallyCollapsed(true)
28 Пустое тело функции.
```

<a id="sym-46091"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 30 · prototype

```
UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::SLATE_ARGUMENT(bool,InitiallyCollapsed)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Whether or not the area is initially collapsed
```

<a id="sym-46092"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::RefreshConstraintList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 36 · function

```
void UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::RefreshConstraintList() const
```

Передаёт управление ConstraintsEditionWidget->RefreshConstraintList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает ConstraintsEditionWidget->RefreshConstraintList()
```

<a id="sym-46093"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateSelectionComboButton()
```

[Разбор связанной реализации](symbols-0047.md#sym-46074)

Комментарий исходника

```
Header area (similar to expandable area border we used to have)
```

<a id="sym-46094"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::CreateAddConstraintButton()
```

[Разбор связанной реализации](symbols-0047.md#sym-46078)

<a id="sym-46095"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::OnSelectShowConstraints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 54 · prototype

```
void UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::OnSelectShowConstraints(int32 Index)
```

[Разбор связанной реализации](symbols-0047.md#sym-46082)

<a id="sym-46096"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 56 · prototype

```
FReply UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::HandleAddConstraintClicked()
```

[Разбор связанной реализации](symbols-0047.md#sym-46083)

Комментарий исходника

```
Spawns the constraints menu when the plus button is pressed.
```

<a id="sym-46097"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::GetShowConstraintsName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 58 · prototype

```
FText UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::GetShowConstraintsName() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46087)

<a id="sym-46098"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::GetShowConstraintsTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 59 · prototype

```
FText UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::GetShowConstraintsTooltip() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46088)

<a id="sym-46099"></a>

## UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::OnControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Constrain/SConstraintsEditionWidget_ConstrainPanel.h, строка 62 · prototype

```
void UE::ControlRigEditor::SConstraintsEditionWidget_ConstrainPanel::OnControlSelected(UControlRig * Subject,FRigControlElement * RigControlElement,bool bIsSelected) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46089)

Комментарий исходника

```
Refresh the constrain widget when the selected control rig changes.
```

<a id="sym-46100"></a>

## FControlRigBaseDockableView::FControlRigBaseDockableView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 15 · function

```
FControlRigBaseDockableView::FControlRigBaseDockableView()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-46101"></a>

## FControlRigBaseDockableView::~FControlRigBaseDockableView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 19 · function

```
FControlRigBaseDockableView::~FControlRigBaseDockableView()
```

AST · строки 19–27

```
21 Если (FControlRigEditMode* EditMode = GetEditMode())
23   Вызывает EditMode->OnControlRigAddedOrRemoved().RemoveAll(this)
24   Вызывает EditMode->OnControlRigSelected().RemoveAll(this)
25   Вызывает EditMode->OnControlRigVisibilityChanged().RemoveAll(this)
```

<a id="sym-46102"></a>

## FControlRigBaseDockableView::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 29 · function

```
TArray<UControlRig * > FControlRigBaseDockableView::GetControlRigs() const
```

AST · строки 29–37

```
31 Объявляет — TArray<UControlRig*> ControlRigs;
32 Если (FControlRigEditMode* EditMode = GetEditMode())
34   Записывает в ControlRigs значение EditMode->GetControlRigsArray(false)
36 Возвращает ControlRigs
```

<a id="sym-46103"></a>

## FControlRigBaseDockableView::SetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 39 · function

```
void FControlRigBaseDockableView::SetEditMode(FControlRigEditMode & InEditMode)
```

AST · строки 39–51

```
41 Записывает в ModeTools значение InEditMode.GetModeManager()
42 Если (FControlRigEditMode* EditMode = GetEditMode())
44   Вызывает EditMode->OnControlRigAddedOrRemoved().RemoveAll(this)
45   Вызывает EditMode->OnControlRigAddedOrRemoved().AddSP(AsSharedWidget(), &FControlRigBaseDockableView::HandleControlAdded)
46   Вызывает EditMode->OnControlRigVisibilityChanged().RemoveAll(this)
47   Вызывает EditMode->OnControlRigVisibilityChanged().AddSP(AsSharedWidget(), &FControlRigBaseDockableView::HandleRigVisibilityChanged)
48   Вызывает EditMode->OnControlRigSelected().RemoveAll(this)
49   Вызывает EditMode->OnControlRigSelected().AddSP(AsSharedWidget(), &FControlRigBaseDockableView::HandlElementSelected)
```

<a id="sym-46104"></a>

## FControlRigBaseDockableView::HandleControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 53 · function

```
void FControlRigBaseDockableView::HandleControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-46105"></a>

## FControlRigBaseDockableView::HandleRigVisibilityChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 57 · function

```
void FControlRigBaseDockableView::HandleRigVisibilityChanged(TArray<UControlRig * > InControlRigs)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-46106"></a>

## FControlRigBaseDockableView::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 61 · function

```
void FControlRigBaseDockableView::HandleControlSelected(UControlRig * ControlRig,FRigControlElement * InControl,bool bSelected)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-46107"></a>

## FControlRigBaseDockableView::HandlElementSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 65 · function

```
void FControlRigBaseDockableView::HandlElementSelected(UControlRig * ControlRig,const FRigElementKey & Key,bool bSelected)
```

AST · строки 65–80

```
67 Если (ControlRig)
69   Если (Key.Type == ERigElementType::Control)
71     Если (FRigBaseElement* BaseElement = ControlRig->GetHierarchy()->Find(Key))
73       Если (FRigControlElement* ControlElement = Cast<FRigControlElement>(BaseElement))
75         Вызывает HandleControlSelected(ControlRig, ControlElement, bSelected)
```

<a id="sym-46108"></a>

## FControlRigBaseDockableView::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 83 · function

```
FControlRigEditMode * FControlRigBaseDockableView::GetEditMode() const
```

AST · строки 83–87

```
85 Объявляет — FControlRigEditMode* EditMode = ModeTools ? static_cast<FControlRigEditMode*>(ModeTools->GetActiveMode(FControlRigEditMode::ModeName)) : nullptr;
86 Возвращает EditMode
```

<a id="sym-46109"></a>

## FControlRigBaseDockableView::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.cpp, строка 89 · function

```
ISequencer * FControlRigBaseDockableView::GetSequencer() const
```

AST · строки 89–102

```
91 Если (!ModeTools)
93   Возвращает nullptr
96 Если (FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(ModeTools->GetActiveMode(FControlRigEditMode::ModeName)))
98   Объявляет — TWeakPtr<ISequencer> Sequencer = EditMode->GetWeakSequencer();
99   Возвращает Sequencer.Pin().Get()
101 Возвращает nullptr
```

<a id="sym-46110"></a>

## FControlRigBaseDockableView::FControlRigBaseDockableView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 20 · prototype

```
FControlRigBaseDockableView::FControlRigBaseDockableView()
```

[Разбор связанной реализации](symbols-0047.md#sym-46100)

<a id="sym-46111"></a>

## FControlRigBaseDockableView::~FControlRigBaseDockableView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 21 · prototype

```
FControlRigBaseDockableView::~FControlRigBaseDockableView()
```

[Разбор связанной реализации](symbols-0047.md#sym-46101)

<a id="sym-46112"></a>

## FControlRigBaseDockableView::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 22 · prototype

```
TArray<UControlRig * > FControlRigBaseDockableView::GetControlRigs() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46102)

<a id="sym-46113"></a>

## FControlRigBaseDockableView::AsSharedWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 24 · prototype

```
TSharedRef<FControlRigBaseDockableView> FControlRigBaseDockableView::AsSharedWidget()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-46114"></a>

## FControlRigBaseDockableView::SetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 25 · prototype

```
void FControlRigBaseDockableView::SetEditMode(FControlRigEditMode & InEditMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46103)

<a id="sym-46115"></a>

## FControlRigBaseDockableView::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 26 · prototype

```
FControlRigEditMode * FControlRigBaseDockableView::GetEditMode() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46108)

<a id="sym-46116"></a>

## FControlRigBaseDockableView::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 29 · prototype

```
void FControlRigBaseDockableView::HandleControlSelected(UControlRig * Subject,FRigControlElement * InControl,bool bSelected)
```

[Разбор связанной реализации](symbols-0047.md#sym-46106)

<a id="sym-46117"></a>

## FControlRigBaseDockableView::HandleControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 30 · prototype

```
void FControlRigBaseDockableView::HandleControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

[Разбор связанной реализации](symbols-0047.md#sym-46104)

<a id="sym-46118"></a>

## FControlRigBaseDockableView::HandleRigVisibilityChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 31 · prototype

```
void FControlRigBaseDockableView::HandleRigVisibilityChanged(TArray<UControlRig * > InControlRigs)
```

[Разбор связанной реализации](symbols-0047.md#sym-46105)

<a id="sym-46119"></a>

## FControlRigBaseDockableView::HandlElementSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 33 · prototype

```
void FControlRigBaseDockableView::HandlElementSelected(UControlRig * Subject,const FRigElementKey & Key,bool bSelected)
```

[Разбор связанной реализации](symbols-0047.md#sym-46107)

<a id="sym-46120"></a>

## FControlRigBaseDockableView::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigBaseDockableView.h, строка 35 · prototype

```
ISequencer * FControlRigBaseDockableView::GetSequencer() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46109)

<a id="sym-46121"></a>

## UE::ControlRigEditMode::Private::GetFocusModeVariable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 130 · function

```
IConsoleVariable * UE::ControlRigEditMode::Private::GetFocusModeVariable()
```

AST · строки 130–133

```
132 Возвращает IConsoleManager::Get().FindConsoleVariable(FocusModeName)
```

<a id="sym-46122"></a>

## UE::ControlRigEditMode::Private::GetLevelEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 135 · function

```
ILevelEditor * UE::ControlRigEditMode::Private::GetLevelEditor()
```

AST · строки 135–146

```
137 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
139   Если (TSharedPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule->GetLevelEditorInstance().Pin())
141     Возвращает LevelEditorPtr.Get()
145 Возвращает nullptr
```

<a id="sym-46123"></a>

## UControlRigEditModeDelegateHelper::OnPoseInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 152 · function

```
void UControlRigEditModeDelegateHelper::OnPoseInitialized()
```

AST · строки 152–158

```
154 Если (EditMode)
156   Вызывает EditMode->OnPoseInitialized()
```

<a id="sym-46124"></a>

## UControlRigEditModeDelegateHelper::PostPoseUpdate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 159 · function

```
void UControlRigEditModeDelegateHelper::PostPoseUpdate()
```

AST · строки 159–165

```
161 Если (EditMode)
163   Вызывает EditMode->PostPoseUpdate()
```

<a id="sym-46125"></a>

## UControlRigEditModeDelegateHelper::AddDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 167 · function

```
void UControlRigEditModeDelegateHelper::AddDelegates(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 167–187

```
169 Если (BoundComponent.IsValid())
171   Если (BoundComponent.Get() == InSkeletalMeshComponent)
173     Завершает вызов без значения
177 Вызывает RemoveDelegates()
179 Записывает в BoundComponent значение InSkeletalMeshComponent
181 Если (BoundComponent.IsValid())
183   Вызывает BoundComponent->OnAnimInitialized.AddDynamic(this, &UControlRigEditModeDelegateHelper::OnPoseInitialized)
184   Записывает в OnBoneTransformsFinalizedHandle значение BoundComponent->RegisterOnBoneTransformsFinalizedDelegate( FOnBoneTransformsFinalizedMultiCast::FDelegate::CreateUObject(this, &UControlRigEditModeDelegateHelper::PostPoseUpdate))
```

<a id="sym-46126"></a>

## UControlRigEditModeDelegateHelper::RemoveDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 189 · function

```
void UControlRigEditModeDelegateHelper::RemoveDelegates()
```

AST · строки 189–198

```
191 Если (BoundComponent.IsValid())
193   Вызывает BoundComponent->OnAnimInitialized.RemoveAll(this)
194   Вызывает BoundComponent->UnregisterOnBoneTransformsFinalizedDelegate(OnBoneTransformsFinalizedHandle)
195   Вызывает OnBoneTransformsFinalizedHandle.Reset()
196   Записывает в BoundComponent значение nullptr
```

<a id="sym-46127"></a>

## FControlRigEditMode::FControlRigEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 222 · function

```
FControlRigEditMode::FControlRigEditMode()
```

AST · строки 222–248

```
223 Инициализирует — : PendingFocus(FPendingWidgetFocus::MakeNoTextEdit()) , bIsChangingControlShapeTransform(false) , bIsTracking(false) , bManipulatorMadeChange(false) , bSelecting(false) , bSelectionChanged(false) , RecreateControlShapesRequired(ERecreateControlRigShape::RecreateNone) , bSuspendHierarchyNotifs(false) , CurrentViewportClient(nullptr) , bIsChangingCoordSystem(false) , bShowControlsAsOverlay(false) , InteractionType((uint8)EControlRigInteractionType::None) , bIsConstructionEventRunning(false)
237 Записывает в StoredPose значение NewObject<UControlRigPoseAsset>(GetTransientPackage(), NAME_None)
238 Записывает в DetailKeyFrameCache значение MakeShared<FDetailKeyFrameCacheAndHandler>()
240 Записывает в bShowControlsAsOverlay значение IsControlsAsOverlayEnabled()
242 Записывает в CommandBindings значение MakeShareable(new FUICommandList)
243 Вызывает BindCommands()
245 Ветка препроцессора — #if WITH_EDITOR
246   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FControlRigEditMode::OnObjectsReplaced)
```

<a id="sym-46128"></a>

## FControlRigEditMode::~FControlRigEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 250 · function

```
FControlRigEditMode::~FControlRigEditMode()
```

AST · строки 250–275

```
252 Записывает в CommandBindings значение nullptr
254 Вызывает DestroyShapesActors(nullptr)
255 Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupHandle)
256 Вызывает OnWorldCleanupHandle.Reset()
257 Вызывает OnControlRigAddedOrRemovedDelegate.Clear()
258 Вызывает OnControlRigSelectedDelegate.Clear()
259 Вызывает OnControlRigVisibilityChangedDelegate.Clear()
261 Объявляет — TArray<TWeakObjectPtr<UControlRig>> PreviousRuntimeRigs = RuntimeControlRigs;
262 Цикл — for (int32 PreviousRuntimeRigIndex = 0; PreviousRuntimeRigIndex < PreviousRuntimeRigs.Num(); PreviousRuntimeRigIndex++)
264   Если (PreviousRuntimeRigs[PreviousRuntimeRigIndex].IsValid())
266     Вызывает RemoveControlRig(PreviousRuntimeRigs[PreviousRuntimeRigIndex].Get())
269 Вызывает RuntimeControlRigs.Reset()
271 Ветка препроцессора — #if WITH_EDITOR
272   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-46129"></a>

## FControlRigEditMode::SetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 277 · function

```
bool FControlRigEditMode::SetSequencer(TWeakPtr<ISequencer> InSequencer)
```

AST · строки 277–343

```
279 Если (InSequencer != WeakSequencer)
281   Если (WeakSequencer.IsValid())
283     Объявляет — constexpr bool bDisable = false;
284     Объявляет — const TSharedPtr<ISequencer> PreviousSequencer = WeakSequencer.Pin();
285     Вызывает PreviousSequencer->GetSequencerWidgetInterface().EnablePendingFocusOnHovering(bDisable)
288   Записывает в WeakSequencer значение InSequencer
290   Вызывает UnsetSequencerDelegates()
292   Вызывает DestroyShapesActors(nullptr)
293   Объявляет — TArray<TWeakObjectPtr<UControlRig>> PreviousRuntimeRigs = RuntimeControlRigs;
294   Цикл — for (int32 PreviousRuntimeRigIndex = 0; PreviousRuntimeRigIndex < PreviousRuntimeRigs.Num(); PreviousRuntimeRigIndex++)
296     Если (PreviousRuntimeRigs[PreviousRuntimeRigIndex].IsValid())
298       Вызывает RemoveControlRig(PreviousRuntimeRigs[PreviousRuntimeRigIndex].Get())
302   Вызывает RuntimeControlRigs.Reset()
304   Если (InSequencer.IsValid())
306     Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
307     Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(Sequencer->GetFocusedMovieSceneSequence()))
309       Объявляет — TArray<FControlRigSequencerBindingProxy> Proxies = UControlRigSequencerEditorLibrary::GetControlRigs(LevelSequence);
310       Перебор — for (FControlRigSequencerBindingProxy& Proxy : Proxies)
312         Если (UControlRig* ControlRig = Proxy.ControlRig.Get())
314           Вызывает AddControlRigInternal(ControlRig)
319     Записывает в LastMovieSceneSig значение Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetSignature()
321     Вызывает SetSequencerDelegates(WeakSequencer)
323     Если (AnimDetailsProxyManager)
325       Вызывает AnimDetailsProxyManager->RequestUpdateProxies()
328     Вызывает Sequencer->GetSequencerWidgetInterface().EnablePendingFocusOnHovering(Private::bFocusMode)
331   Вызывает SetObjects_Internal()
332   Если (FControlRigEditModeToolkit::Outliner.IsValid())
334     Вызывает FControlRigEditModeToolkit::Outliner->SetEditMode(*this)
337   Если (WeakSequencer.IsValid() && !RuntimeControlRigs.IsEmpty())
339     Вызывает RequestToRecreateControlShapeActors()
342 Возвращает false
```

<a id="sym-46130"></a>

## FControlRigEditMode::AddControlRigObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 345 · function

```
bool FControlRigEditMode::AddControlRigObject(UControlRig * InControlRig,const TWeakPtr<ISequencer> & InSequencer)
```

AST · строки 345–363

```
347 Если (InControlRig)
349   Если (RuntimeControlRigs.Contains(InControlRig) == false)
351     Если (InSequencer.IsValid())
353       Если (SetSequencer(InSequencer) == false)
355         Вызывает AddControlRigInternal(InControlRig)
356         Вызывает SetObjects_Internal()
358       Возвращает true
362 Возвращает false
```

<a id="sym-46131"></a>

## FControlRigEditMode::SetObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 365 · function

```
void FControlRigEditMode::SetObjects(UControlRig * ControlRig,UObject * BindingObject,const TWeakPtr<ISequencer> & InSequencer)
```

AST · строки 365–401

```
367 Объявляет — TArray<TWeakObjectPtr<UControlRig>> PreviousRuntimeRigs = RuntimeControlRigs;
368 Цикл — for (int32 PreviousRuntimeRigIndex = 0; PreviousRuntimeRigIndex < PreviousRuntimeRigs.Num(); PreviousRuntimeRigIndex++)
370   Если (PreviousRuntimeRigs[PreviousRuntimeRigIndex].IsValid())
372     Вызывает RemoveControlRig(PreviousRuntimeRigs[PreviousRuntimeRigIndex].Get())
375 Вызывает RuntimeControlRigs.Reset()
377 Если (InSequencer.IsValid())
379   Записывает в WeakSequencer значение InSequencer
383 Если (BindingObject && ControlRig)
385   Если (TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig->GetObjectBinding())
387     Если (ObjectBinding->GetBoundObject() == nullptr)
389       Вызывает ObjectBinding->BindToObject(BindingObject)
393   Вызывает AddControlRigInternal(ControlRig)
395 Иначе
395   Если (ControlRig)
397     Вызывает AddControlRigInternal(ControlRig)
400 Вызывает SetObjects_Internal()
```

<a id="sym-46132"></a>

## FControlRigEditMode::IsInLevelEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 403 · function

```
bool FControlRigEditMode::IsInLevelEditor() const
```

AST · строки 403–406

```
405 Возвращает !AreEditingControlRigDirectly() && GetModeManager() == &GLevelEditorModeTools()
```

<a id="sym-46133"></a>

## FControlRigEditMode::SetUpDetailPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 408 · function

```
void FControlRigEditMode::SetUpDetailPanel() const
```

AST · строки 408–418

```
410 Если (!AreEditingControlRigDirectly() && Toolkit)
412   Объявляет — TSharedPtr<SControlRigEditModeTools> ModeTools = StaticCastSharedPtr<SControlRigEditModeTools>(Toolkit->GetInlineContent());
413   Если (ModeTools.IsValid())
415     Вызывает ModeTools->SetSequencer(WeakSequencer.Pin())
```

<a id="sym-46134"></a>

## FControlRigEditMode::SetObjects_Internal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 420 · function

```
void FControlRigEditMode::SetObjects_Internal()
```

AST · строки 420–473

```
422 Объявляет — bool bHasValidRuntimeControlRig = false;
423 Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
425   Если (UControlRig* RuntimeControlRig = RuntimeRigPtr.Get())
427     Вызывает RuntimeControlRig->ControlModified().RemoveAll(this)
428     Вызывает RuntimeControlRig->GetHierarchy()->OnModified().RemoveAll(this)
430     Вызывает RuntimeControlRig->ControlModified().AddSP(this, &FControlRigEditMode::OnControlModified)
431     Вызывает RuntimeControlRig->GetHierarchy()->OnModified().AddSP(this, &FControlRigEditMode::OnHierarchyModified_AnyThread)
432     Если (USkeletalMeshComponent* MeshComponent = Cast<USkeletalMeshComponent>(GetHostingSceneComponent(RuntimeControlRig)))
434       Объявляет — TStrongObjectPtr<UControlRigEditModeDelegateHelper>* DelegateHelper = DelegateHelpers.Find(RuntimeControlRig);
435       Если (!DelegateHelper)
437         Вызывает DelegateHelpers.Add(RuntimeControlRig, TStrongObjectPtr<UControlRigEditModeDelegateHelper>(NewObject<UControlRigEditModeDelegateHelper>()))
438         Записывает в DelegateHelper значение DelegateHelpers.Find(RuntimeControlRig)
440       Иначе
440         Если (DelegateHelper->IsValid() == false)
442           Вызывает DelegateHelper->Get()->RemoveDelegates()
443           Вызывает DelegateHelpers.Remove(RuntimeControlRig)
444           Записывает в *DelegateHelper значение TStrongObjectPtr<UControlRigEditModeDelegateHelper>(NewObject<UControlRigEditModeDelegateHelper>())
445           Записывает в DelegateHelper->Get()->EditMode значение this
446           Вызывает DelegateHelper->Get()->AddDelegates(MeshComponent)
447           Вызывает DelegateHelpers.Add(RuntimeControlRig, *DelegateHelper)
450       Если (DelegateHelper && DelegateHelper->IsValid())
452         Записывает в bHasValidRuntimeControlRig значение true
458 Если (UsesToolkits() && Toolkit.IsValid())
460   Вызывает StaticCastSharedPtr<FControlRigEditModeToolkit>(Toolkit)->OnControlsChanged(RuntimeControlRigs)
463 Если (!bHasValidRuntimeControlRig)
465   Вызывает DestroyShapesActors(nullptr)
466   Вызывает SetUpDetailPanel()
468 Иначе
471   Вызывает RequestToRecreateControlShapeActors()
```

<a id="sym-46135"></a>

## FControlRigEditMode::UsesToolkits

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 475 · function

```
bool FControlRigEditMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 475–478

```
477 Возвращает true
```

<a id="sym-46136"></a>

## FControlRigEditMode::Enter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 480 · function

```
void FControlRigEditMode::Enter()
```

AST · строки 480–577

```
483 Вызывает FEdMode::Enter()
484 Записывает в LastMovieSceneSig значение FGuid()
485 Если (UsesToolkits())
487   Если (!AreEditingControlRigDirectly())
489     Если (WeakSequencer.IsValid() == false)
491       Вызывает SetSequencer(UE::AnimationEditMode::GetSequencer())
494   Если (!Toolkit.IsValid())
496     Записывает в Toolkit значение MakeShareable(new FControlRigEditModeToolkit(*this))
497     Вызывает Toolkit->Init(Owner->GetToolkitHost())
499     Вызывает Toolkit->GetToolkitCommands()->Append(CommandBindings.ToSharedRef())
502   Объявляет — FEditorModeTools* ModeManager = GetModeManager();
504   Записывает в bIsChangingCoordSystem значение false
505   Если (CoordSystemPerWidgetMode.Num() < (UE::Widget::WM_Max))
507     Вызывает CoordSystemPerWidgetMode.SetNum(UE::Widget::WM_Max)
508     Объявляет — ECoordSystem CoordSystem = ModeManager->GetCoordSystem();
509     Цикл — for (int32 i = 0; i < UE::Widget::WM_Max; ++i)
511       Записывает в CoordSystemPerWidgetMode[i] значение CoordSystem
515   Вызывает ModeManager->OnWidgetModeChanged().AddSP(this, &FControlRigEditMode::OnWidgetModeChanged)
516   Вызывает ModeManager->OnCoordSystemChanged().AddSP(this, &FControlRigEditMode::OnCoordSystemChanged)
519 Записывает в WorldPtr значение GetWorld()
520 Записывает в OnWorldCleanupHandle значение FWorldDelegates::OnWorldCleanup.AddSP(this, &FControlRigEditMode::OnWorldCleanup)
521 Вызывает SetObjects_Internal()
523 Если (UControlRigEditModeSettings* Settings = GetMutableSettings())
525   Если (!Settings->OnSettingsChange.IsBoundToObject(this))
527     Вызывает Settings->OnSettingsChange.AddSP(this, &FControlRigEditMode::OnSettingsChanged)
529   Если (!Settings->OnSettingChanged().IsBoundToObject(this))
531     Вызывает Settings->OnSettingChanged().AddSP(this, &FControlRigEditMode::OnSettingsPropertyChanged)
535 Если (IsInLevelEditor() && !ViewportSelectabilityDelegateHandle.IsValid())
537   Записывает в ViewportSelectabilityDelegateHandle значение FEditorViewportSelectability::RegisterObjectSelectablePredicate( FOnIsObjectSelectableInViewport::CreateRaw(this, &FControlRigEditMode::IsViewportObjectSelectable) )
542 Если (IsInLevelEditor())
544   Вызывает UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu("LevelEditor.ViewportToolbar.Transform")
545   Вызывает UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu("LevelEditor.ViewportToolbar.Show")
546   Если (GEngine)
548     Вызывает GEngine->OnActorMoving().AddRaw(this, &FControlRigEditMode::HandleActorMoving)
552 Если (UModeManagerInteractiveToolsContext* const InteractiveToolsContext = GetModeManager()->GetInteractiveToolsContext())
554   Если (!BuildViewportInteractionsDelegate.IsValid())
556     Записывает в BuildViewportInteractionsDelegate значение InteractiveToolsContext->OnBuildViewportInteractions().AddSPLambda(this, [](UViewportInteractionsBehaviorSource* Source) { // Add interactions specific to Control Rig Source->AddInteraction<UControlRigFrustumSelectInteraction>(); })
564 Вызывает RegisterPendingFocusMode()
565 Вызывает BindDirectControl()
568 Записывает в WeakGizmoContext значение GetModeManager()->GetGizmoContext()
570 Если (IsInLevelEditor())
572   Вызывает ConstraintsCache.RegisterNotifications()
573   Вызывает Keyframer.Initialize()
575   Записывает в AnimDetailsProxyManager значение NewObject<UAnimDetailsProxyManager>(GetTransientPackage(), NAME_None)
```

<a id="sym-46137"></a>

## FControlRigEditMode::Enter::__anon88e358930102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 557 · function

```
FControlRigEditMode::Enter::__anon88e358930102(UViewportInteractionsBehaviorSource* Source)
```

Лямбда AST · строки 557–560

```
556 Захват лямбды — []
559 Вызывает Source->AddInteraction<UControlRigFrustumSelectInteraction>()
```

<a id="sym-46138"></a>

## ClearOutAnyActiveTools

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 580 · function

```
void ClearOutAnyActiveTools()
```

AST · строки 580–593

```
582 Если (ILevelEditor* LevelEditor = Private::GetLevelEditor())
584   Объявляет — FString ActiveToolName = LevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->GetActiveToolName(EToolSide::Left);
586   Если (ActiveToolName == TEXT("SequencerPivotTool"))
588     Вызывает LevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->DeactivateTool( EToolSide::Left, EToolShutdownType::Completed )
```

<a id="sym-46139"></a>

## FControlRigEditMode::Exit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 595 · function

```
void FControlRigEditMode::Exit()
```

AST · строки 595–701

```
597 Записывает в AnimDetailsProxyManager значение nullptr
599 Вызывает ConstraintsCache.UnregisterNotifications()
600 Вызывает ConstraintsCache.Reset()
602 Если (WeakGizmoContext.IsValid())
604   Записывает в WeakGizmoContext->RotationContext значение FRotationContext()
605   Вызывает WeakGizmoContext.Reset()
608 Если (IsInLevelEditor())
610   Вызывает UE::ControlRig::RemoveControlRigViewportToolbarExtensions()
612   Если (const ILevelEditor* const LevelEditor = Private::GetLevelEditor())
614     Если (UModeManagerInteractiveToolsContext* const InteractiveToolsContext = LevelEditor->GetEditorModeManager().GetInteractiveToolsContext())
616       Вызывает InteractiveToolsContext->OnBuildViewportInteractions().Remove(BuildViewportInteractionsDelegate)
617       Вызывает BuildViewportInteractionsDelegate.Reset()
622 Если (GEngine)
624   Вызывает GEngine->OnActorMoving().RemoveAll(this)
627 Если (ViewportSelectabilityDelegateHandle.IsValid())
629   Вызывает FEditorViewportSelectability::UnregisterObjectSelectablePredicate(ViewportSelectabilityDelegateHandle)
630   Вызывает ViewportSelectabilityDelegateHandle.Reset()
633 Вызывает UnregisterPendingFocusMode()
634 Вызывает DirectControl.UnBind()
636 Вызывает ClearOutAnyActiveTools()
637 Вызывает OnControlRigAddedOrRemovedDelegate.Clear()
638 Вызывает OnControlRigSelectedDelegate.Clear()
639 Вызывает OnControlRigVisibilityChangedDelegate.Clear()
640 Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
642   Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
644     Вызывает ControlRig->ClearControlSelection()
648 Если (!InteractionScopes.IsEmpty())
650   Если (GEditor)
652     Вызывает GEditor->EndTransaction()
655   Вызывает InteractionScopes.Reset()
656   Записывает в bManipulatorMadeChange значение false
659 Если (FControlRigEditModeToolkit::Details.IsValid())
661   Вызывает FControlRigEditModeToolkit::Details.Reset()
663 Если (FControlRigEditModeToolkit::Outliner.IsValid())
665   Вызывает FControlRigEditModeToolkit::Outliner.Reset()
667 Если (Toolkit.IsValid())
669   Вызывает FToolkitManager::Get().CloseToolkit(Toolkit.ToSharedRef())
670   Вызывает Toolkit.Reset()
673 Вызывает DestroyShapesActors(nullptr)
675 Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupHandle)
676 Вызывает OnWorldCleanupHandle.Reset()
678 Объявляет — TArray<TWeakObjectPtr<UControlRig>> PreviousRuntimeRigs = RuntimeControlRigs;
679 Цикл — for (int32 PreviousRuntimeRigIndex = 0; PreviousRuntimeRigIndex < PreviousRuntimeRigs.Num(); PreviousRuntimeRigIndex++)
681   Если (PreviousRuntimeRigs[PreviousRuntimeRigIndex].IsValid())
683     Вызывает RemoveControlRig(PreviousRuntimeRigs[PreviousRuntimeRigIndex].Get())
686 Вызывает RuntimeControlRigs.Reset()
689 Объявляет — FEditorModeTools* ModeManager = GetModeManager();
690 Вызывает ModeManager->OnWidgetModeChanged().RemoveAll(this)
691 Вызывает ModeManager->OnCoordSystemChanged().RemoveAll(this)
693 Если (UControlRigEditModeSettings* Settings = GetMutableSettings())
695   Вызывает Settings->OnSettingsChange.RemoveAll(this)
696   Вызывает Settings->OnSettingChanged().RemoveAll(this)
700 Вызывает FEdMode::Exit()
```

<a id="sym-46140"></a>

## FControlRigEditMode::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 703 · function

```
void FControlRigEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 703–900

```
705 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
708 Если (ViewportClient == nullptr || ViewportClient->Viewport == nullptr)
710   Завершает вызов без значения
713 Вызывает CheckMovieSceneSig()
715 Если (DeferredItemsToFrame.Num() > 0)
717   Объявляет — TGuardValue<FEditorViewportClient*> ViewportGuard(CurrentViewportClient, ViewportClient);
718   Вызывает FrameItems(DeferredItemsToFrame)
719   Вызывает DeferredItemsToFrame.Reset()
722 Если (bSelectionChanged)
724   Вызывает SetUpDetailPanel()
725   Вызывает HandleSelectionChanged()
726   Записывает в bSelectionChanged значение false
728 Иначе
731   Вызывает UpdatePivotTransforms()
734 Если (!AreEditingControlRigDirectly() == false)
736   Вызывает ViewportClient->Invalidate()
740 Если (RecreateControlShapesRequired != ERecreateControlRigShape::RecreateNone && !(FSlateApplication::Get().HasAnyMouseCaptor() || GUnrealEd->IsUserInteracting()))
742   Вызывает RecreateControlShapeActors()
743   Объявляет — const bool bAreEditingControlRigDirectly = AreEditingControlRigDirectly();
744   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
746     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
748       Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig);
749       Перебор — for (const FRigElementKey& SelectedKey : SelectedRigElements)
751         Если (SelectedKey.Type == ERigElementType::Control)
753           Объявляет — AControlRigShapeActor* ShapeActor = GetControlShapeFromControlName(ControlRig,SelectedKey.Name);
754           Если (ShapeActor)
756             Вызывает ShapeActor->SetSelected(true)
762   Вызывает SetUpDetailPanel()
763   Вызывает HandleSelectionChanged()
764   Записывает в RecreateControlShapesRequired значение ERecreateControlRigShape::RecreateNone
765   Вызывает ControlRigsToRecreate.SetNum(0)
766   Если (DetailKeyFrameCache)
768     Вызывает DetailKeyFrameCache->ResetCachedData()
771   Вызывает OnControlRigShapeActorsRecreatedDelegate.Broadcast()
780 Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
782   Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
784     Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig);
785     Перебор — for (const FRigElementKey& SelectedKey : SelectedRigElements)
787       Если (SelectedKey.Type == ERigElementType::Control)
789         Объявляет — AControlRigShapeActor* ShapeActor = GetControlShapeFromControlName(ControlRig, SelectedKey.Name);
790         Если (ShapeActor && !ShapeActor->IsSelected())
792           Вызывает ShapeActor->SetSelected(true)
802 Вызывает PostPoseUpdate(ViewportClient)
804 Если (!AreEditingControlRigDirectly() == false)
806   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
808     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
810       Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig);
811       Объявляет — UE::Widget::EWidgetMode CurrentWidgetMode = ViewportClient->GetWidgetMode();
812       Если (!RequestedWidgetModes.IsEmpty())
814         Если (RequestedWidgetModes.Last() != CurrentWidgetMode)
816           Записывает в CurrentWidgetMode значение RequestedWidgetModes.Last()
817           Вызывает ViewportClient->SetWidgetMode(CurrentWidgetMode)
819         Вызывает RequestedWidgetModes.Reset()
821       Перебор — for (FRigElementKey SelectedRigElement : SelectedRigElements)
824         Если (AControlRigShapeActor* ShapeActor = GetControlShapeFromControlName(ControlRig, SelectedRigElement.Name))
826           Если (!ModeSupportedByShapeActor(ShapeActor, CurrentWidgetMode))
828             Если (FRigControlElement* ControlElement = ControlRig->FindControl(SelectedRigElement.Name))
830               Выбор ветви — switch (ControlElement->Settings.ControlType)
832                 Ветка ERigControlType::Float
833                 Ветка ERigControlType::Integer
834                 Ветка ERigControlType::Vector2D
835                 Ветка ERigControlType::Position
836                 Ветка ERigControlType::Transform
837                 Ветка ERigControlType::TransformNoScale
838                 Ветка ERigControlType::EulerTransform
840                   Вызывает ViewportClient->SetWidgetMode(UE::Widget::WM_Translate)
841                   Выходит из ближайшего цикла или switch — break;
843                 Ветка ERigControlType::Rotator
845                   Вызывает ViewportClient->SetWidgetMode(UE::Widget::WM_Rotate)
846                   Выходит из ближайшего цикла или switch — break;
848                 Ветка ERigControlType::Scale
849                 Ветка ERigControlType::ScaleFloat
851                   Вызывает ViewportClient->SetWidgetMode(UE::Widget::WM_Scale)
852                   Выходит из ближайшего цикла или switch — break;
855               Завершает вызов без значения
864 Вызывает DetailKeyFrameCache->UpdateIfDirty()
866 Вызывает UpdateRotationContext()
868 Если (bUpdateNonInteractingRigs && InteractionScopes.IsEmpty())
871   Перебор — for (const TWeakObjectPtr<UControlRig>& NonInteractingRig: NonInteractingRigs)
873     Объявляет — UControlRig* Rig = NonInteractingRig.Get();
874     Если (USceneComponent* BoundComponent = Rig ? GetHostingSceneComponent(Rig) : nullptr)
876       Вызывает TransformableHandleUtils::MarkComponentForEvaluation(BoundComponent, false)
878       Перебор — for (const TWeakObjectPtr<UTickableConstraint>& WeakConstraint: ConstraintsCache.Get(BoundComponent, WorldPtr))
880         Если (UTickableConstraint* Constraint = WeakConstraint.Get(); Constraint->Active)
882           Если (UTickableParentConstraint* ParentConst = Cast<UTickableParentConstraint>(Constraint))
884             Если (USceneComponent* ParentComponent = TransformableHandleUtils::GetTarget<USceneComponent>(ParentConst->ParentTRSHandle))
886               Объявляет — constexpr bool bRecursive = true;
887               Вызывает TransformableHandleUtils::MarkComponentForEvaluation(ParentComponent, bRecursive)
891           Вызывает FConstraintsManagerController::Get(WorldPtr).MarkConstraintForEvaluation(Constraint)
896   Вызывает FConstraintsManagerController::Get(WorldPtr).FlushEvaluationGraph()
897   Вызывает TickManipulatableObjects(NonInteractingRigs)
898   Записывает в bUpdateNonInteractingRigs значение false
```

<a id="sym-46141"></a>

## HFKRigBoneProxy::DECLARE_HIT_PROXY

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 905 · prototype

```
HFKRigBoneProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-46142"></a>

## HFKRigBoneProxy::HFKRigBoneProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 910 · function

```
HFKRigBoneProxy::HFKRigBoneProxy()
```

AST · строки 910–914

```
911 Инициализирует — : HHitProxy(HPP_Foreground) , BoneName(NAME_None) , ControlRig(nullptr)
914 Пустое тело функции.
```

<a id="sym-46143"></a>

## HFKRigBoneProxy::HFKRigBoneProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 916 · function

```
HFKRigBoneProxy::HFKRigBoneProxy(FName InBoneName,UControlRig * InControlRig)
```

AST · строки 916–921

```
917 Инициализирует — : HHitProxy(HPP_Foreground) , BoneName(InBoneName) , ControlRig(InControlRig)
920 Пустое тело функции.
```

<a id="sym-46144"></a>

## HFKRigBoneProxy::GetMouseCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 924 · function

```
EMouseCursor::Type HFKRigBoneProxy::GetMouseCursor()
```

AST · строки 924–924

```
924 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-46145"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 928 · function

```
IMPLEMENT_HIT_PROXY(HFKRigBoneProxy,HHitProxy)
```

Границы Ctags · строки 928–992

```
933 Объявляет — TSet<FName> ActiveControls;
934 Если (WeakSequencer.IsValid() == false)
936   Возвращает ActiveControls
938 Если (TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig->GetObjectBinding())
940   Объявляет — USceneComponent* Component = Cast<USceneComponent>(ObjectBinding->GetBoundObject());
941   Если (!Component)
943     Возвращает ActiveControls
945   Объявляет — const bool bCreateHandleIfMissing = false;
946   Объявляет — FName CreatedFolderName = NAME_None;
947   Объявляет — FGuid ObjectHandle = WeakSequencer.Pin()->GetHandleToObject(Component, bCreateHandleIfMissing);
948   Если (!ObjectHandle.IsValid())
950     Объявляет — UObject* ActorObject = Component->GetOwner();
951     Записывает в ObjectHandle значение WeakSequencer.Pin()->GetHandleToObject(ActorObject, bCreateHandleIfMissing)
952     Если (!ObjectHandle.IsValid())
954       Возвращает ActiveControls
957   Объявляет — bool bCreateTrack = false;
958   Объявляет — UMovieScene* MovieScene = WeakSequencer.Pin()->GetFocusedMovieSceneSequence()->GetMovieScene();
959   Если (!MovieScene)
961     Возвращает ActiveControls
963   Если (FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectHandle))
965     Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
967       Если (UMovieSceneControlRigParameterTrack* ControlRigParameterTrack = Cast<UMovieSceneControlRigParameterTrack>(Track))
969         Если (ControlRigParameterTrack->GetControlRig() == ControlRig)
971           Объявляет — TArray<FRigControlElement*> Controls;
972           Вызывает ControlRig->GetControlsInOrder(Controls)
973           Объявляет — int Index = 0;
974           Перебор — for (FRigControlElement* ControlElement : Controls)
976             Объявляет — UMovieSceneControlRigParameterSection* ActiveSection = Cast<UMovieSceneControlRigParameterSection>(ControlRigParameterTrack->GetSectionToKey(ControlElement->GetFName()));
977             Если (ActiveSection)
979               Если (ActiveSection->GetControlNameMask(ControlElement->GetFName()))
981                 Вызывает ActiveControls.Add(ControlElement->GetFName())
983               Операция — ++Index
991 Возвращает ActiveControls
```

<a id="sym-46146"></a>

## FControlRigEditMode::Render

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 994 · function

```
void FControlRigEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 994–1206

```
996 Вызывает DragToolHandler.Render3DDragTool(View, PDI)
998 Объявляет — const UControlRigEditModeSettings* EditModeSettings = GetSettings();
999 Если (!IsDisplayControlsEnabled())
1001   Завершает вызов без значения
1004 Объявляет — FEditorViewportClient* EditorViewportClient = (FEditorViewportClient*)Viewport->GetClient();
1005 Объявляет — const bool bIsInGameView = !AreEditingControlRigDirectly() ? EditorViewportClient && EditorViewportClient->IsInGameView() : false;
1006 Если (bIsInGameView)
1009   Завершает вызов без значения
1012 Объявляет — const EWorldType::Type WorldType = Viewport->GetClient()->GetWorld()->WorldType;
1013 Объявляет — const bool bIsEditorWorld = WorldType == EWorldType::Editor || WorldType == EWorldType::EditorPreview;
1015 Объявляет — const bool bIsAssetEditor = (WorldType == EWorldType::Editor || WorldType == EWorldType::EditorPreview) && EditorViewportClient && !EditorViewportClient->IsLevelEditorClient();
1020 Перебор — for (TWeakObjectPtr<UControlRig>& ControlRigPtr : RuntimeControlRigs)
1022   Объявляет — UControlRig* ControlRig = ControlRigPtr.Get();
1024   Если (ControlRig && ControlRig->GetControlsVisible())
1026     Объявляет — FTransform ComponentTransform = FTransform::Identity;
1027     Если (!AreEditingControlRigDirectly())
1029       Записывает в ComponentTransform значение GetHostingSceneComponentTransform(ControlRig)
1032     Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
1033     Объявляет — const bool bHasFKRig = (ControlRig->IsA<UAdditiveControlRig>() || ControlRig->IsA<UFKControlRig>());
1035     Если (EditModeSettings->bDisplayHierarchy || bHasFKRig)
1037       Объявляет — const bool bBoolSetHitProxies = PDI && PDI->IsHitTesting() && bHasFKRig;
1038       Объявляет — TSet<FName> ActiveControlName;
1039       Если (bHasFKRig)
1041         Записывает в ActiveControlName значение GetActiveControlsFromSequencer(ControlRig)
1043       Вызывает Hierarchy->ForEach<FRigTransformElement>([PDI, Hierarchy, ComponentTransform, ControlRig, bHasFKRig, bBoolSetHitProxies, ActiveControlName](FRigTransformElement* TransformElement) -> bool { if(const FRigControlElement* ControlElement = Cast<FRigControlElement>(TransformElement)) { if(ControlElement->Settings.AnimationType != ERigControlAnimationType::AnimationControl) { return true; } if (UModularRig* ModularRig = Cast<UModularRig>(ControlRig)) { const FString ModuleName = Hierarchy->GetModuleName(ControlElement->GetKey()); if (FRigModuleInstance* Module = ModularRig->FindModule(*ModuleName)) { if (UControlRig* ModuleRig = Module->GetRig()) { if (!ModuleRig->GetControlsVisible()) { return true; } } } } } const FTransform Transform = Hierarchy->GetTransform(TransformElement, ERigTransformType::CurrentGlobal); FRigBaseElementParentArray Parents = Hierarchy->GetParents(TransformElement); for (FRigBaseElement* ParentElement : Parents) { if (FRigTransformElement* ParentTransformElement = Cast<FRigTransformElement>(ParentElement)) { FLinearColor Color = FLinearColor::White; if (bHasFKRig) { FName ControlName = UFKControlRig::GetControlName(ParentTransformElement->GetFName(), ParentTransformElement->GetType()); if (ActiveControlName.Num() > 0 && ActiveControlName.Contains(ControlName) == false) { continue; } if (ControlRig->IsControlSelected(ControlName)) { Color = FLinearColor::Yellow; } } const FTransform ParentTransform = Hierarchy->GetTransform(ParentTransformElement, ERigTransformType::CurrentGlobal); const bool bHitTesting = bBoolSetHitProxies && (ParentTransformElement->GetType() == ERigElementType::Bone); if (PDI) { if (bHitTesting) { PDI->SetHitProxy(new HFKRigBoneProxy(ParentTransformElement->GetFName(), ControlRig)); } PDI->DrawLine(ComponentTransform.TransformPosition(Transform.GetLocation()), ComponentTransform.TransformPosition(ParentTransform.GetLocation()), Color, SDPG_Foreground); if (bHitTesting) { PDI->SetHitProxy(nullptr); } } } } FLinearColor Color = FLinearColor::White; if (bHasFKRig) { FName ControlName = UFKControlRig::GetControlName(TransformElement->GetFName(), TransformElement->GetType()); if (ActiveControlName.Num() > 0 && ActiveControlName.Contains(ControlName) == false) { return true; } if (ControlRig->IsControlSelected(ControlName)) { Color = FLinearColor::Yellow; } } if (PDI) { const bool bHitTesting = PDI->IsHitTesting() && bBoolSetHitProxies && (TransformElement->GetType() == ERigElementType::Bone); if (bHitTesting) { PDI->SetHitProxy(new HFKRigBoneProxy(TransformElement->GetFName(), ControlRig)); } PDI->DrawPoint(ComponentTransform.TransformPosition(Transform.GetLocation()), Color, 5.0f, SDPG_Foreground); if (bHitTesting) { PDI->SetHitProxy(nullptr); } } return true; })
1137     Объявляет — const float AxisScale = GetAxesOnSelectionScale();
1139     Если (bIsEditorWorld && (IsDisplayNullsEnabled() || ControlRig->IsConstructionModeEnabled()))
1141       Объявляет — TArray<FTransform> SpaceTransforms;
1142       Объявляет — TArray<FTransform> SelectedSpaceTransforms;
1143       Вызывает Hierarchy->ForEach<FRigNullElement>([&SpaceTransforms, &SelectedSpaceTransforms, Hierarchy](FRigNullElement* NullElement) -> bool { if (Hierarchy->IsSelected(NullElement->GetIndex())) { SelectedSpaceTransforms.Add(Hierarchy->GetTransform(NullElement, ERigTransformType::CurrentGlobal)); } else { SpaceTransforms.Add(Hierarchy->GetTransform(NullElement, ERigTransformType::CurrentGlobal)); } return true; })
1156       Вызывает ControlRig->DrawInterface.DrawAxes(FTransform::Identity, SpaceTransforms, AxisScale)
1157       Вызывает ControlRig->DrawInterface.DrawAxes(FTransform::Identity, SelectedSpaceTransforms, FLinearColor(1.0f, 0.34f, 0.0f, 1.0f), AxisScale)
1160     Объявляет — const bool bDisplayAxesOnSelection = IsDisplayAxesOnSelectionEnabled();
1162     Если (PDI && bDisplayAxesOnSelection && AxisScale > SMALL_NUMBER)
1166       Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig);
1167       Вызывает PDI->AddReserveLines(SDPG_Foreground, SelectedRigElements.Num() * 3)
1169       Перебор — for (const FRigElementKey& SelectedElement : SelectedRigElements)
1171         Объявляет — FTransform ElementTransform = Hierarchy->GetGlobalTransform(SelectedElement);
1172         Записывает в ElementTransform значение ElementTransform * ComponentTransform
1174         Вызывает PDI->DrawLine(ElementTransform.GetTranslation(), ElementTransform.TransformPosition(FVector(AxisScale, 0.f, 0.f)), FLinearColor::Red, SDPG_Foreground)
1175         Вызывает PDI->DrawLine(ElementTransform.GetTranslation(), ElementTransform.TransformPosition(FVector(0.f, AxisScale, 0.f)), FLinearColor::Green, SDPG_Foreground)
1176         Вызывает PDI->DrawLine(ElementTransform.GetTranslation(), ElementTransform.TransformPosition(FVector(0.f, 0.f, AxisScale)), FLinearColor::Blue, SDPG_Foreground)
1181     Если (PDI && bIsEditorWorld && (IsDisplaySocketsEnabled() || ControlRig->IsConstructionModeEnabled()) && AxisScale > SMALL_NUMBER)
1186       Объявляет — const float Scale = AxisScale;
1187       Вызывает PDI->AddReserveLines(SDPG_Foreground, Hierarchy->Num(ERigElementType::Socket) * 3)
1188       Объявляет — static const FLinearColor SocketColor = FControlRigEditorStyle::Get().SocketUserInterfaceColor;
1190       Вызывает Hierarchy->ForEach<FRigSocketElement>([this, Hierarchy, PDI, ComponentTransform, Scale](FRigSocketElement* Socket) { FTransform ElementTransform = Hierarchy->GetGlobalTransform(Socket->GetIndex()); ElementTransform = ElementTransform * ComponentTransform; PDI->DrawLine(ElementTransform.GetTranslation(), ElementTransform.TransformPosition(FVector(Scale, 0.f, 0.f)), SocketColor, SDPG_Foreground); PDI->DrawLine(ElementTransform.GetTranslation(), ElementTransform.TransformPosition(FVector(0.f, Scale, 0.f)), SocketColor, SDPG_Foreground); PDI->DrawLine(ElementTransform.GetTranslation(), ElementTransform.TransformPosition(FVector(0.f, 0.f, Scale)), SocketColor, SDPG_Foreground); return true; })
1203     Вызывает ControlRig->DrawIntoPDI(PDI, ComponentTransform)
```

<a id="sym-46147"></a>

## FControlRigEditMode::Render::__anon88e358930202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1044 · function

```
bool FControlRigEditMode::Render::__anon88e358930202(FRigTransformElement* TransformElement)
```

Лямбда AST · строки 1044–1134

```
1043 Захват лямбды — [PDI, Hierarchy, ComponentTransform, ControlRig, bHasFKRig, bBoolSetHitProxies, ActiveControlName]
1045 Если (const FRigControlElement* ControlElement = Cast<FRigControlElement>(TransformElement))
1047   Если (ControlElement->Settings.AnimationType != ERigControlAnimationType::AnimationControl)
1049     Возвращает true
1052   Если (UModularRig* ModularRig = Cast<UModularRig>(ControlRig))
1054     Объявляет — const FString ModuleName = Hierarchy->GetModuleName(ControlElement->GetKey());
1055     Если (FRigModuleInstance* Module = ModularRig->FindModule(*ModuleName))
1057       Если (UControlRig* ModuleRig = Module->GetRig())
1059         Если (!ModuleRig->GetControlsVisible())
1061           Возвращает true
1068 Объявляет — const FTransform Transform = Hierarchy->GetTransform(TransformElement, ERigTransformType::CurrentGlobal);
1070 Объявляет — FRigBaseElementParentArray Parents = Hierarchy->GetParents(TransformElement);
1071 Перебор — for (FRigBaseElement* ParentElement : Parents)
1073   Если (FRigTransformElement* ParentTransformElement = Cast<FRigTransformElement>(ParentElement))
1075     Объявляет — FLinearColor Color = FLinearColor::White;
1076     Если (bHasFKRig)
1078       Объявляет — FName ControlName = UFKControlRig::GetControlName(ParentTransformElement->GetFName(), ParentTransformElement->GetType());
1079       Если (ActiveControlName.Num() > 0 && ActiveControlName.Contains(ControlName) == false)
1081         Переходит к следующей итерации — continue;
1083       Если (ControlRig->IsControlSelected(ControlName))
1085         Записывает в Color значение FLinearColor::Yellow
1088     Объявляет — const FTransform ParentTransform = Hierarchy->GetTransform(ParentTransformElement, ERigTransformType::CurrentGlobal);
1089     Объявляет — const bool bHitTesting = bBoolSetHitProxies && (ParentTransformElement->GetType() == ERigElementType::Bone);
1090     Если (PDI)
1092       Если (bHitTesting)
1094         Вызывает PDI->SetHitProxy(new HFKRigBoneProxy(ParentTransformElement->GetFName(), ControlRig))
1096       Вызывает PDI->DrawLine(ComponentTransform.TransformPosition(Transform.GetLocation()), ComponentTransform.TransformPosition(ParentTransform.GetLocation()), Color, SDPG_Foreground)
1097       Если (bHitTesting)
1099         Вызывает PDI->SetHitProxy(nullptr)
1105 Объявляет — FLinearColor Color = FLinearColor::White;
1106 Если (bHasFKRig)
1108   Объявляет — FName ControlName = UFKControlRig::GetControlName(TransformElement->GetFName(), TransformElement->GetType());
1109   Если (ActiveControlName.Num() > 0 && ActiveControlName.Contains(ControlName) == false)
1111     Возвращает true
1113   Если (ControlRig->IsControlSelected(ControlName))
1115     Записывает в Color значение FLinearColor::Yellow
1118 Если (PDI)
1120   Объявляет — const bool bHitTesting = PDI->IsHitTesting() && bBoolSetHitProxies && (TransformElement->GetType() == ERigElementType::Bone);
1121   Если (bHitTesting)
1123     Вызывает PDI->SetHitProxy(new HFKRigBoneProxy(TransformElement->GetFName(), ControlRig))
1125   Вызывает PDI->DrawPoint(ComponentTransform.TransformPosition(Transform.GetLocation()), Color, 5.0f, SDPG_Foreground)
1127   Если (bHitTesting)
1129     Вызывает PDI->SetHitProxy(nullptr)
1133 Возвращает true
```

<a id="sym-46148"></a>

## FControlRigEditMode::Render::__anon88e358930302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1144 · function

```
bool FControlRigEditMode::Render::__anon88e358930302(FRigNullElement* NullElement)
```

Лямбда AST · строки 1144–1154

```
1143 Захват лямбды — [&SpaceTransforms, &SelectedSpaceTransforms, Hierarchy]
1145 Если (Hierarchy->IsSelected(NullElement->GetIndex()))
1147   Вызывает SelectedSpaceTransforms.Add(Hierarchy->GetTransform(NullElement, ERigTransformType::CurrentGlobal))
1149 Иначе
1151   Вызывает SpaceTransforms.Add(Hierarchy->GetTransform(NullElement, ERigTransformType::CurrentGlobal))
1153 Возвращает true
```

<a id="sym-46149"></a>

## FControlRigEditMode::Render::__anon88e358930402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1191 · function

```
FControlRigEditMode::Render::__anon88e358930402(FRigSocketElement* Socket)
```

Лямбда AST · строки 1191–1200

```
1190 Захват лямбды — [this, Hierarchy, PDI, ComponentTransform, Scale]
1192 Объявляет — FTransform ElementTransform = Hierarchy->GetGlobalTransform(Socket->GetIndex());
1193 Записывает в ElementTransform значение ElementTransform * ComponentTransform
1195 Вызывает PDI->DrawLine(ElementTransform.GetTranslation(), ElementTransform.TransformPosition(FVector(Scale, 0.f, 0.f)), SocketColor, SDPG_Foreground)
1196 Вызывает PDI->DrawLine(ElementTransform.GetTranslation(), ElementTransform.TransformPosition(FVector(0.f, Scale, 0.f)), SocketColor, SDPG_Foreground)
1197 Вызывает PDI->DrawLine(ElementTransform.GetTranslation(), ElementTransform.TransformPosition(FVector(0.f, 0.f, Scale)), SocketColor, SDPG_Foreground)
1199 Возвращает true
```

<a id="sym-46150"></a>

## FControlRigEditMode::DrawHUD

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1208 · function

```
void FControlRigEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 1208–1227

```
1210 Вызывает IPersonaEditMode::DrawHUD(ViewportClient, Viewport, View, Canvas)
1211 Вызывает DragToolHandler.RenderDragTool(View, Canvas)
1215 Перебор — for (TWeakObjectPtr<UControlRig>& ControlRigPtr : RuntimeControlRigs)
1217   Если (UControlRig* ControlRig = ControlRigPtr.Get())
1219     Объявляет — FTransform ComponentTransform = FTransform::Identity;
1220     Если (!AreEditingControlRigDirectly())
1222       Записывает в ComponentTransform значение GetHostingSceneComponentTransform(ControlRig)
1224     Вызывает ControlRig->DrawIntoCanvas(Canvas, View, ComponentTransform)
```

<a id="sym-46151"></a>

## FControlRigEditMode::StartTracking

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1229 · function

```
bool FControlRigEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 1229–1255

```
1231 Если (RuntimeControlRigs.IsEmpty())
1233   Возвращает false
1236 Если (IsMovingCamera(InViewport))
1238   Вызывает InViewportClient->SetCurrentWidgetAxis(EAxisList::None)
1239   Возвращает true
1241 Если (IsDoingDrag(InViewport))
1243   Вызывает DragToolHandler.MakeDragTool(InViewportClient)
1244   Возвращает DragToolHandler.StartTracking(InViewportClient, InViewport)
1247 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
1248 Если (CurrentAxis == EAxisList::None)
1251   Возвращает false
1254 Возвращает HandleBeginTransform(InViewportClient)
```

<a id="sym-46152"></a>

## FControlRigEditMode::EndTracking

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1257 · function

```
bool FControlRigEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 1257–1274

```
1259 Если (RuntimeControlRigs.IsEmpty())
1261   Возвращает false
1264 Если (IsMovingCamera(InViewport))
1266   Возвращает true
1268 Если (DragToolHandler.EndTracking(InViewportClient, InViewport))
1270   Возвращает true
1273 Возвращает HandleEndTransform(InViewportClient)
```

<a id="sym-46153"></a>

## FControlRigEditMode::BeginTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1276 · function

```
bool FControlRigEditMode::BeginTransform(const FGizmoState & InState)
```

AST · строки 1276–1279

```
1278 Возвращает HandleBeginTransform(Owner->GetFocusedViewportClient())
```

<a id="sym-46154"></a>

## FControlRigEditMode::EndTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1281 · function

```
bool FControlRigEditMode::EndTransform(const FGizmoState & InState)
```

AST · строки 1281–1284

```
1283 Возвращает HandleEndTransform(Owner->GetFocusedViewportClient())
```

<a id="sym-46155"></a>

## FControlRigEditMode::HandleBeginTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1286 · function

```
bool FControlRigEditMode::HandleBeginTransform(const FEditorViewportClient * InViewportClient)
```

AST · строки 1286–1442

```
1288 Записывает в bOtherSelectedObjects значение false
1290 Если (!InViewportClient)
1292   Возвращает false
1296 Если (AreEditingControlRigDirectly())
1298   Перебор — for (TWeakObjectPtr<UControlRig> ControlRig : RuntimeControlRigs)
1300     Если (ControlRig->IsRigModuleInstance())
1302       Возвращает false
1307 Записывает в InteractionType значение GetInteractionType(InViewportClient)
1308 Записывает в bIsTracking значение true
1309 Вызывает InteractionDependencies.Reset()
1311 Объявляет — const bool bDeferAutokeyOnMouseRelease = !bSequencerPlaying && IsInLevelEditor();
1312 Вызывает Keyframer.Enable(bDeferAutokeyOnMouseRelease)
1314 Если (InteractionScopes.Num() == 0)
1316   Объявляет — const bool bShouldModify = [this]() -> bool { if (AreEditingControlRigDirectly()) { for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs) { if (UControlRig* ControlRig = RuntimeRigPtr.Get()) { TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig); for (const FRigElementKey& Key : SelectedRigElements) { if (Key.Type != ERigElementType::Control) { return true; } } } } } return !AreEditingControlRigDirectly(); }();
1339   Если (AreEditingControlRigDirectly())
1341     Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
1343       Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
1345         Объявляет — UObject* Blueprint = ControlRig->GetClass()->ClassGeneratedBy;
1346         Если (!Blueprint)
1348           Записывает в Blueprint значение ControlRig->GetGeneratedByAsset().GetObject()
1350         Если (Blueprint)
1352           Вызывает Blueprint->SetFlags(RF_Transactional)
1353           Если (bShouldModify)
1355             Вызывает Blueprint->Modify()
1358         Вызывает ControlRig->SetFlags(RF_Transactional)
1359         Если (bShouldModify)
1361           Вызывает ControlRig->Modify()
1371 Если (!AreEditingControlRigDirectly())
1373   Если (OnGizmoInteractionStartedDelegate.IsBound())
1375     Объявляет — FMultiControlRigElementSelection Selection;
1376     Записывает в Selection.Rigs значение RuntimeControlRigs
1377     Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
1379       Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
1381         Если (AreRigElementSelectedAndMovable(ControlRig))
1383           Вызывает Selection.KeysPerRig.Add(GetSelectedRigElements(ControlRig))
1387     Вызывает OnGizmoInteractionStartedDelegate.Broadcast(Selection, (EControlRigInteractionType)InteractionType)
1389   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
1391     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
1393       Если (AreRigElementSelectedAndMovable(ControlRig))
1396         Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig);
1397         Объявляет — TUniquePtr<FControlRigInteractionScope> InteractionScope = MakeUnique<FControlRigInteractionScope>( ControlRig, SelectedRigElements, static_cast<EControlRigInteractionType>(InteractionType) );
1400         Вызывает InteractionScopes.Emplace(ControlRig, MoveTemp(InteractionScope))
1401         Записывает в ControlRig->bInteractionJustBegan значение true
1403       Иначе
1405         Записывает в bManipulatorMadeChange значение false
1410 Иначе
1410   Если (UControlRigEditorSettings::Get()->bEnableUndoForPoseInteraction)
1412     Объявляет — UControlRig* ControlRig = RuntimeControlRigs[0].Get();
1413     Если (OnGizmoInteractionStartedDelegate.IsBound())
1415       Объявляет — FMultiControlRigElementSelection Selection;
1416       Записывает в Selection.Rigs значение {ControlRig}
1417       Вызывает Selection.KeysPerRig.Add(GetSelectedRigElements(ControlRig))
1419       Вызывает OnGizmoInteractionStartedDelegate.Broadcast(Selection, (EControlRigInteractionType)InteractionType)
1422     Объявляет — TUniquePtr<FControlRigInteractionScope> InteractionScope = MakeUnique<FControlRigInteractionScope>( ControlRig, GetSelectedRigElements(ControlRig), static_cast<EControlRigInteractionType>(InteractionType) );
1425     Вызывает InteractionScopes.Emplace(ControlRig, MoveTemp(InteractionScope))
1427   Иначе
1429     Записывает в bManipulatorMadeChange значение false
1432 Объявляет — const bool bInteractingWithControls = !InteractionScopes.IsEmpty();
1436 Вызывает CacheAnyOtherSelectedObjects()
1437 Вызывает CacheNonInteractingRigsToUpdate()
1439 Записывает в bOtherSelectedObjects значение bInteractingWithControls ? !SelectedObjects.IsEmpty() : false
1441 Возвращает bOtherSelectedObjects ? false : bInteractingWithControls
```

<a id="sym-46156"></a>

## FControlRigEditMode::HandleBeginTransform::__anon88e358930502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1317 · function

```
bool FControlRigEditMode::HandleBeginTransform::__anon88e358930502()
```

Лямбда AST · строки 1317–1337

```
1316 Захват лямбды — [this]
1318 Если (AreEditingControlRigDirectly())
1320   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
1322     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
1324       Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig);
1325       Перебор — for (const FRigElementKey& Key : SelectedRigElements)
1327         Если (Key.Type != ERigElementType::Control)
1329           Возвращает true
1336 Возвращает !AreEditingControlRigDirectly()
```

<a id="sym-46157"></a>

## FControlRigEditMode::HandleEndTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1444 · function

```
bool FControlRigEditMode::HandleEndTransform(FEditorViewportClient * InViewportClient)
```

AST · строки 1444–1528

```
1446 Если (!InViewportClient)
1448   Возвращает false
1451 Объявляет — const FControlRigInteractionTransformContext TransformContext(InViewportClient->GetWidgetMode());
1452 Объявляет — const bool bWasInteracting = bManipulatorMadeChange && InteractionType != (uint8)EControlRigInteractionType::None;
1453 Объявляет — const bool bHadOtherSelectedObjects = bOtherSelectedObjects;
1455 Записывает в InteractionType значение (uint8)EControlRigInteractionType::None
1456 Записывает в bIsTracking значение false
1457 Вызывает InteractionDependencies.Reset()
1458 Записывает в bOtherSelectedObjects значение false
1459 Вызывает SelectedObjects.Reset()
1460 Записывает в bUpdateNonInteractingRigs значение false
1461 Вызывает NonInteractingRigs.Reset()
1463 Если (InteractionScopes.Num() > 0)
1465   Объявляет — TArray<TWeakObjectPtr<UControlRig>> RigsToTick;
1466   Вызывает RigsToTick.Reserve(InteractionScopes.Num())
1468   Если (OnGizmoInteractionEndedDelegate.IsBound())
1470     Объявляет — FMultiControlRigElementSelection Selection;
1471     Объявляет — TArray<UControlRig*> Rigs;
1472     Вызывает InteractionScopes.GetKeys(Rigs)
1473     Вызывает Selection.Rigs.Append(Rigs)
1474     Перебор — for (UControlRig* ControlRig : Rigs)
1476       Если (AreRigElementSelectedAndMovable(ControlRig))
1478         Вызывает Selection.KeysPerRig.Add(GetSelectedRigElements(ControlRig))
1481     Вызывает OnGizmoInteractionEndedDelegate.Broadcast(Selection)
1484   Перебор — for (const TPair<UControlRig*, TUniquePtr<FControlRigInteractionScope>>& RigInteractionScope : InteractionScopes)
1486     Если (UControlRig* ControlRig = RigInteractionScope.Key)
1488       Вызывает RigsToTick.Add(ControlRig)
1491     Если (const TUniquePtr<FControlRigInteractionScope>& InteractionScope = RigInteractionScope.Value)
1493       Вызывает Keyframer.Apply(*InteractionScope, TransformContext)
1497   Вызывает Keyframer.Finalize(InViewportClient->GetWorld())
1498   Вызывает Keyframer.Reset()
1501   Если (bManipulatorMadeChange)
1503     Записывает в bManipulatorMadeChange значение false
1504     Вызывает GEditor->EndTransaction()
1507   Вызывает InteractionScopes.Reset()
1509   Если (bWasInteracting && !AreEditingControlRigDirectly())
1514     Вызывает TickManipulatableObjects(RigsToTick)
1516     Объявляет — static constexpr bool bInvalidateChildViews = false;
1517     Объявляет — static constexpr bool bInvalidateHitProxies = true;
1518     Вызывает InViewportClient->Invalidate(bInvalidateChildViews, bInvalidateHitProxies)
1522   Возвращает !bHadOtherSelectedObjects
1525 Записывает в bManipulatorMadeChange значение false
1527 Возвращает false
```

<a id="sym-46158"></a>

## FControlRigEditMode::UsesTransformWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1530 · function

```
bool FControlRigEditMode::UsesTransformWidget() const
```

AST · строки 1530–1550

```
1532 Перебор — for (const auto& Pairs : ControlRigShapeActors)
1534   Если (TStrongObjectPtr<UControlRig> ControlRig = Pairs.Key.Pin())
1536     Перебор — for (const AControlRigShapeActor* ShapeActor : Pairs.Value)
1538       Если (ShapeActor->IsSelected())
1540         Возвращает true
1543     Если (AreRigElementSelectedAndMovable(ControlRig.Get()))
1545       Возвращает true
1549 Возвращает FEdMode::UsesTransformWidget()
```

<a id="sym-46159"></a>

## FControlRigEditMode::UsesTransformWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1552 · function

```
bool FControlRigEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 1552–1572

```
1554 Перебор — for (const auto& Pairs : ControlRigShapeActors)
1556   Если (TStrongObjectPtr<UControlRig> ControlRig = Pairs.Key.Pin())
1558     Перебор — for (const AControlRigShapeActor* ShapeActor : Pairs.Value)
1560       Если (ShapeActor->IsSelected())
1562         Возвращает ModeSupportedByShapeActor(ShapeActor, CheckMode)
1565     Если (AreRigElementSelectedAndMovable(ControlRig.Get()))
1567       Возвращает true
1571 Возвращает FEdMode::UsesTransformWidget(CheckMode)
```

<a id="sym-46160"></a>

## FControlRigEditMode::GetWidgetLocation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1574 · function

```
FVector FControlRigEditMode::GetWidgetLocation() const
```

AST · строки 1574–1603

```
1576 Объявляет — FVector PivotLocation(0.0, 0.0, 0.0);
1577 Объявляет — int NumSelected = 0;
1578 Перебор — for (const auto& Pairs : ControlRigShapeActors)
1580   Если (TStrongObjectPtr<UControlRig> ControlRig = Pairs.Key.Pin())
1582     Если (AreRigElementSelectedAndMovable(ControlRig.Get()))
1584       Если (const FTransform* PivotTransform = PivotTransforms.Find(ControlRig.Get()))
1587         Объявляет — FTransform Transform = *PivotTransform;
1588         Вызывает UpdatePivotTransformsIfNeeded(ControlRig.Get(), Transform)
1589         Объявляет — const FTransform ComponentTransform = GetHostingSceneComponentTransform(ControlRig.Get());
1590         Обновляет PivotLocation операцией += с ComponentTransform.TransformPosition(Transform.GetLocation())
1591         Операция — ++NumSelected
1596 Если (NumSelected > 0)
1598   Обновляет PivotLocation операцией /= с (NumSelected)
1599   Возвращает PivotLocation
1602 Возвращает FEdMode::GetWidgetLocation()
```

<a id="sym-46161"></a>

## FControlRigEditMode::GetPivotForOrbit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1605 · function

```
bool FControlRigEditMode::GetPivotForOrbit(FVector & OutPivot) const
```

AST · строки 1605–1615

```
1607 Объявляет — constexpr bool bUseShape = true;
1608 Если (IsControlSelected(bUseShape))
1610   Записывает в OutPivot значение GetWidgetLocation()
1611   Возвращает true
1614 Возвращает FEdMode::GetPivotForOrbit(OutPivot)
```

<a id="sym-46162"></a>

## FControlRigEditMode::GetCustomDrawingCoordinateSystem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1617 · function

```
bool FControlRigEditMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

AST · строки 1617–1638

```
1620 Перебор — for (const auto& Pairs : ControlRigShapeActors)
1622   Если (TStrongObjectPtr<UControlRig> ControlRig = Pairs.Key.Pin())
1624     Если (AreRigElementSelectedAndMovable(ControlRig.Get()))
1626       Если (const FTransform* PivotTransform = PivotTransforms.Find(ControlRig.Get()))
1629         Объявляет — FTransform Transform = *PivotTransform;
1630         Вызывает UpdatePivotTransformsIfNeeded(ControlRig.Get(), Transform)
1631         Записывает в OutMatrix значение Transform.ToMatrixNoScale().RemoveTranslation()
1632         Возвращает true
1637 Возвращает false
```

<a id="sym-46163"></a>

## FControlRigEditMode::GetCustomInputCoordinateSystem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1640 · function

```
bool FControlRigEditMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

Возвращает результат GetCustomDrawingCoordinateSystem с аргументами OutMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1640–1643

```
1642 Возвращает GetCustomDrawingCoordinateSystem(OutMatrix, InData)
```

<a id="sym-46164"></a>

## FControlRigEditMode::GetCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1645 · function

```
bool FControlRigEditMode::GetCursor(EMouseCursor::Type & OutCursor) const
```

AST · строки 1645–1677

```
1647 Если (!GetOnlySelectRigControls())
1649   Возвращает false
1652 Объявляет — const FEditorModeTools* const ModeManager = GetModeManager();
1653 Объявляет — const FEditorViewportClient* const HoveredViewportClient = ModeManager ? ModeManager->GetHoveredViewportClient() : nullptr;
1654 Если (!HoveredViewportClient || !HoveredViewportClient->Viewport)
1656   Возвращает false
1659 Объявляет — HHitProxy* const HitProxy = HoveredViewportClient->Viewport->GetHitProxy( HoveredViewportClient->Viewport->GetMouseX(), HoveredViewportClient->Viewport->GetMouseY() );
1663 Если (!HitProxy)
1665   Записывает в OutCursor значение EMouseCursor::Default
1666   Возвращает true
1669 Объявляет — const bool bSelectable = IsViewportHitProxySelectable(HitProxy);
1670 Если (!bSelectable)
1672   Записывает в OutCursor значение EMouseCursor::Default
1673   Возвращает true
1676 Возвращает false
```

<a id="sym-46165"></a>

## FControlRigEditMode::HandleClick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1679 · function

```
bool FControlRigEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 1679–1915

```
1681 Объявляет — const bool bClickSelectThroughGizmo = CVarClickSelectThroughGizmo.GetValueOnGameThread();
1684 Если (Click.IsControlDown() == false && bClickSelectThroughGizmo == false)
1686   Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
1688   Если (CurrentAxis != EAxisList::None)
1690     Возвращает true
1694 Записывает в InteractionType значение GetInteractionType(InViewportClient)
1696 Если (HActor* ActorHitProxy = HitProxyCast<HActor>(HitProxy))
1698   Если (ActorHitProxy->Actor)
1700     Если (ActorHitProxy->Actor->IsA<AControlRigShapeActor>())
1702       Объявляет — AControlRigShapeActor* ShapeActor = CastChecked<AControlRigShapeActor>(ActorHitProxy->Actor);
1703       Если (ShapeActor->IsSelectable() && ShapeActor->ControlRig.IsValid())
1705         Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectControlTransaction", "Select Control"), !AreEditingControlRigDirectly() && !GIsTransacting);
1708         Объявляет — const bool bInteractionScopePresent = InteractionScopes.Remove(ShapeActor->ControlRig.Get()) > 0;
1710         Объявляет — const FName& ControlName = ShapeActor->ControlName;
1711         Если (Click.IsShiftDown())
1713           Вызывает SetRigElementSelection(ShapeActor->ControlRig.Get(),ERigElementType::Control, ControlName, true)
1715         Иначе
1715           Если (Click.IsControlDown())
1717             Если (UControlRig* ControlRig = ShapeActor->ControlRig.Get())
1719               Объявляет — bool bIsSelected = ControlRig->IsControlSelected(ControlName);
1720               Вызывает SetRigElementSelection(ControlRig, ERigElementType::Control, ControlName, !bIsSelected)
1723           Иначе
1726             Если (!AreEditingControlRigDirectly())
1728               Если (GEditor && GEditor->GetSelectedActorCount())
1730                 Вызывает GEditor->SelectNone(false, true)
1731                 Вызывает GEditor->NoteSelectionChange()
1734               Если (WeakSequencer.IsValid())
1736                 Если (ISequencer* SequencerPtr = WeakSequencer.Pin().Get())
1738                   Вызывает SequencerPtr->GetViewModel()->GetSelection()->Empty()
1742             Вызывает ClearRigElementSelection(ValidControlTypeMask())
1743             Вызывает SetRigElementSelection(ShapeActor->ControlRig.Get(),ERigElementType::Control, ControlName, true)
1746         Если (bInteractionScopePresent)
1748           Объявляет — UControlRig* Rig = ShapeActor->ControlRig.Get();
1749           Объявляет — TUniquePtr<FControlRigInteractionScope> InteractionScope = MakeUnique<FControlRigInteractionScope>( Rig, GetSelectedRigElements(ShapeActor->ControlRig.Get()), static_cast<EControlRigInteractionType>(InteractionType) );
1752           Вызывает InteractionScopes.Add(Rig, MoveTemp(InteractionScope))
1758         Если (Click.GetKey() == EKeys::RightMouseButton)
1760           Вызывает OpenContextMenu(InViewportClient)
1763         Возвращает true
1766       Возвращает true
1768     Иначе
1770       Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
1772         Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
1776           Объявляет — UAdditiveControlRig* AdditiveControlRig = Cast<UAdditiveControlRig>(ControlRig);
1777           Объявляет — UFKControlRig* FKControlRig = Cast<UFKControlRig>(ControlRig);
1779           Если ((AdditiveControlRig || FKControlRig) && ControlRig->GetObjectBinding().IsValid())
1781             Если (USkeletalMeshComponent* RigMeshComp = Cast<USkeletalMeshComponent>(ControlRig->GetObjectBinding()->GetBoundObject()))
1783               Объявляет — const USkeletalMeshComponent* SkelComp = Cast<USkeletalMeshComponent>(ActorHitProxy->PrimComponent);
1785               Если (SkelComp == RigMeshComp)
1787                 Объявляет — FHitResult Result(1.0f);
1788                 Объявляет — bool bHit = RigMeshComp->LineTraceComponent(Result, Click.GetOrigin(), Click.GetOrigin() + Click.GetDirection() * ControlRigSelectionConstants::BodyTraceDistance, FCollisionQueryParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(), true));
1790                 Если (bHit)
1792                   Объявляет — FName ControlName(*(Result.BoneName.ToString() + TEXT("_CONTROL")));
1793                   Если (ControlRig->FindControl(ControlName))
1795                     Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectControlTransaction", "Select Control"), !AreEditingControlRigDirectly() && !GIsTransacting);
1797                     Если (Click.IsShiftDown())
1799                       Вызывает SetRigElementSelection(ControlRig,ERigElementType::Control, ControlName, true)
1801                     Иначе
1801                       Если (Click.IsControlDown())
1803                         Объявляет — bool bIsSelected = ControlRig->IsControlSelected(ControlName);
1804                         Вызывает SetRigElementSelection(ControlRig, ERigElementType::Control, ControlName, !bIsSelected)
1806                       Иначе
1808                         Вызывает ClearRigElementSelection(ValidControlTypeMask())
1809                         Вызывает SetRigElementSelection(ControlRig,ERigElementType::Control, ControlName, true)
1811                     Возвращает true
1822 Иначе
1822   Если (HFKRigBoneProxy* FKBoneProxy = HitProxyCast<HFKRigBoneProxy>(HitProxy))
1824     Объявляет — FName ControlName(*(FKBoneProxy->BoneName.ToString() + TEXT("_CONTROL")));
1825     Если (FKBoneProxy->ControlRig->FindControl(ControlName))
1827       Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectControlTransaction", "Select Control"), !AreEditingControlRigDirectly() && !GIsTransacting);
1829       Если (Click.IsShiftDown())
1831         Вызывает SetRigElementSelection(FKBoneProxy->ControlRig,ERigElementType::Control, ControlName, true)
1833       Иначе
1833         Если (Click.IsControlDown())
1835           Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
1837             Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
1839               Объявляет — bool bIsSelected = ControlRig->IsControlSelected(ControlName);
1840               Вызывает SetRigElementSelection(FKBoneProxy->ControlRig, ERigElementType::Control, ControlName, !bIsSelected)
1844         Иначе
1846           Вызывает ClearRigElementSelection(ValidControlTypeMask())
1847           Вызывает SetRigElementSelection(FKBoneProxy->ControlRig,ERigElementType::Control, ControlName, true)
1849       Возвращает true
1852   Иначе
1852     Если (HPersonaBoneHitProxy* BoneHitProxy = HitProxyCast<HPersonaBoneHitProxy>(HitProxy))
1854       Если (RuntimeControlRigs.Num() > 0)
1856         Если (UControlRig* DebuggedControlRig = RuntimeControlRigs[0].Get())
1858           Объявляет — URigHierarchy* Hierarchy = DebuggedControlRig->GetHierarchy();
1861           Цикл — for (int32 Index = 0; Index < Hierarchy->Num(); Index++)
1863             Объявляет — const FRigElementKey ElementToSelect = Hierarchy->GetKey(Index);
1864             Если (ElementToSelect.Type == ERigElementType::Bone && ElementToSelect.Name == BoneHitProxy->BoneName)
1866               Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1868                 Вызывает Hierarchy->GetController()->SelectElement(ElementToSelect, true)
1870               Иначе
1870                 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
1872                   Объявляет — const bool bSelect = !Hierarchy->IsSelected(ElementToSelect);
1873                   Вызывает Hierarchy->GetController()->SelectElement(ElementToSelect, bSelect)
1875                 Иначе
1877                   Объявляет — TArray<FRigElementKey> NewSelection;
1878                   Вызывает NewSelection.Add(ElementToSelect)
1879                   Вызывает Hierarchy->GetController()->SetSelection(NewSelection)
1881               Возвращает true
1887     Иначе
1889       Записывает в InteractionType значение (uint8)EControlRigInteractionType::None
1894 Если (Click.GetKey() == EKeys::RightMouseButton)
1896   Вызывает OpenContextMenu(InViewportClient)
1897   Возвращает true
1902 Если (Click.IsShiftDown() ==false && Click.IsControlDown() == false)
1904   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectControlTransaction", "Select Control"), !AreEditingControlRigDirectly() && !GIsTransacting);
1905   Вызывает ClearRigElementSelection(FRigElementTypeHelper::ToMask(ERigElementType::All))
1908 Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
1909 Если (Settings && Settings->bOnlySelectRigControls)
1911   Возвращает true
1914 Возвращает FEdMode::HandleClick(InViewportClient, HitProxy, Click)
```

<a id="sym-46166"></a>

## FControlRigEditMode::OpenContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1917 · function

```
void FControlRigEditMode::OpenContextMenu(FEditorViewportClient * InViewportClient)
```

AST · строки 1917–1950

```
1919 Объявляет — TSharedPtr<FUICommandList> Commands = CommandBindings;
1920 Если (OnContextMenuCommandsDelegate.IsBound())
1922   Записывает в Commands значение OnContextMenuCommandsDelegate.Execute()
1925 Если (OnGetContextMenuDelegate.IsBound())
1927   Объявляет — TSharedPtr<SWidget> MenuWidget = SNullWidget::NullWidget;
1929   Если (UToolMenu* ContextMenu = OnGetContextMenuDelegate.Execute())
1931     Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1932     Записывает в MenuWidget значение ToolMenus->GenerateWidget(ContextMenu)
1935   Объявляет — TSharedPtr<SWidget> ParentWidget = InViewportClient->GetEditorViewportWidget();
1937   Если (MenuWidget.IsValid() && ParentWidget.IsValid())
1939     Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1941     Вызывает FSlateApplication::Get().PushMenu( ParentWidget.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-46167"></a>

## IntersectsBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1953 · function

```
bool IntersectsBox(AActor & InActor,const FBox & InBox,FLevelEditorViewportClient * LevelViewportClient,bool bUseStrictSelection)
```

AST · строки 1953–1986

```
1955 Объявляет — bool bActorHitByBox = false;
1956 Если (InActor.IsHiddenEd())
1958   Возвращает false
1961 Объявляет — const TArray<FName>& HiddenLayers = LevelViewportClient->ViewHiddenLayers;
1962 Объявляет — bool bActorIsVisible = true;
1963 Перебор — for ( auto Layer : InActor.Layers )
1966   Если ( HiddenLayers.Contains( Layer ) )
1968     Возвращает false
1973 Перебор — for (UActorComponent* Component : InActor.GetComponents())
1975   Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component);
1976   Если (PrimitiveComponent && PrimitiveComponent->IsRegistered() && PrimitiveComponent->IsVisibleInEditor())
1978     Если (PrimitiveComponent->IsShown(LevelViewportClient->EngineShowFlags) && PrimitiveComponent->ComponentIsTouchingSelectionBox(InBox, false, bUseStrictSelection))
1980       Возвращает true
1985 Возвращает false
```

<a id="sym-46168"></a>

## FControlRigEditMode::BoxSelect

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 1988 · function

```
bool FControlRigEditMode::BoxSelect(FBox & InBox,bool InSelect)
```

AST · строки 1988–2049

```
1990 Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
1991 Объявляет — FLevelEditorViewportClient* LevelViewportClient = GCurrentLevelEditingViewportClient;
1992 Если (LevelViewportClient->IsInGameView() == true || !IsDisplayControlsEnabled())
1994   Возвращает FEdMode::BoxSelect(InBox, InSelect)
1996 Объявляет — const bool bStrictDragSelection = GetDefault<ULevelEditorViewportSettings>()->bStrictBoxSelection;
1998 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectControlTransaction", "Select Control"), !AreEditingControlRigDirectly() && !GIsTransacting);
1999 Объявляет — const bool bShiftDown = LevelViewportClient->Viewport->KeyState(EKeys::LeftShift) || LevelViewportClient->Viewport->KeyState(EKeys::RightShift);
2000 Если (!bShiftDown)
2002   Вызывает ClearRigElementSelection(ValidControlTypeMask())
2006 Объявляет — TMap<TWeakObjectPtr<UControlRig>, TArray<FRigElementKey>> ControlsToSelect;
2007 Перебор — for (const auto& [WeakControlRig, ShapeActors]: ControlRigShapeActors)
2009   Если (TStrongObjectPtr<UControlRig> ControlRig = WeakControlRig.Pin())
2011     Если (ControlRig && ControlRig->GetControlsVisible())
2013       Перебор — for (AControlRigShapeActor* ShapeActor : ShapeActors)
2015         Объявляет — const bool bTreatShape = ShapeActor && ShapeActor->IsSelectable() && !ShapeActor->IsTemporarilyHiddenInEditor();
2016         Если (!bTreatShape)
2018           Переходит к следующей итерации — continue;
2021         Объявляет — const bool bPivotInBox = CVarMarqueePivotSelect.GetValueOnGameThread() && InBox.IsInsideOrOn(ShapeActor->GetActorLocation());
2024         Если (bPivotInBox || IntersectsBox(*ShapeActor, InBox, LevelViewportClient, bStrictDragSelection))
2026           Объявляет — TArray<FRigElementKey>& Controls = ControlsToSelect.FindOrAdd(ControlRig.Get());
2027           Вызывает Controls.Add(ShapeActor->GetElementKey())
2034 Объявляет — const bool bSomethingSelected = !ControlsToSelect.IsEmpty();
2035 Если (bSomethingSelected)
2037   Объявляет — static constexpr bool bSelected = true;
2038   Вызывает SetRigElementsSelectionInternal(ControlsToSelect, bSelected)
2039   Возвращает true
2042 Вызывает ScopedTransaction.Cancel()
2044 Если (Settings && Settings->bOnlySelectRigControls)
2046   Возвращает true
2048 Возвращает FEdMode::BoxSelect(InBox, InSelect)
```

<a id="sym-46169"></a>

## FControlRigEditMode::FrustumSelect

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2051 · function

```
bool FControlRigEditMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect)
```

AST · строки 2051–2232

```
2053 Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
2054 Если (!Settings)
2056   Возвращает false
2061 Объявляет — const bool bAreTopBottomMalformed = InFrustum.Planes[0].IsNearlyZero() && InFrustum.Planes[2].IsNearlyZero();
2062 Объявляет — const bool bAreRightLeftMalformed = InFrustum.Planes[1].IsNearlyZero() && InFrustum.Planes[3].IsNearlyZero();
2063 Объявляет — const bool bMalformedFrustum = bAreTopBottomMalformed || bAreRightLeftMalformed;
2064 Если (bMalformedFrustum || InViewportClient->IsInGameView() == true || !IsDisplayControlsEnabled())
2066   Возвращает Settings->bOnlySelectRigControls
2069 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectControlTransaction", "Select Control"), !AreEditingControlRigDirectly() && !GIsTransacting);
2070 Объявляет — const bool bShiftDown = InViewportClient->Viewport->KeyState(EKeys::LeftShift) || InViewportClient->Viewport->KeyState(EKeys::RightShift);
2071 Если (!bShiftDown)
2073   Вызывает ClearRigElementSelection(ValidControlTypeMask())
2076 Объявляет — TMap<TWeakObjectPtr<UControlRig>, TArray<FRigElementKey>> ControlsToSelect;
2078 Если (CVarMarqueePivotSelect.GetValueOnGameThread())
2080   Перебор — for (const auto& [WeakControlRig, ShapeActors] : ControlRigShapeActors)
2082     Если (TStrongObjectPtr<UControlRig> ControlRig = WeakControlRig.Pin())
2084       Если (ControlRig && ControlRig->GetControlsVisible())
2086         Перебор — for (AControlRigShapeActor* ShapeActor : ShapeActors)
2088           Если (!ShapeActor || !ShapeActor->IsSelectable() || ShapeActor->IsTemporarilyHiddenInEditor())
2090             Переходит к следующей итерации — continue;
2092           Если (InFrustum.IntersectPoint(ShapeActor->GetActorLocation()))
2094             Вызывает ControlsToSelect.FindOrAdd(ControlRig.Get()).AddUnique(ShapeActor->GetElementKey())
2102 Объявляет — FSelectionHelper SelectionHelper(InViewportClient, ControlRigShapeActors, ControlsToSelect);
2103 Вызывает SelectionHelper.GetFromFrustum(InFrustum)
2105 Объявляет — bool bSomethingSelected = !ControlsToSelect.IsEmpty();
2106 Если (bSomethingSelected)
2108   Объявляет — static constexpr bool bSelected = true;
2109   Вызывает SetRigElementsSelectionInternal(ControlsToSelect, bSelected)
2112 Объявляет — EWorldType::Type WorldType = InViewportClient->GetWorld()->WorldType;
2113 Объявляет — const bool bIsAssetEditor = (WorldType == EWorldType::Editor || WorldType == EWorldType::EditorPreview) && !InViewportClient->IsLevelEditorClient();
2117 Если (bIsAssetEditor)
2119   Объявляет — float BoneRadius = 1;
2120   Объявляет — EBoneDrawMode::Type BoneDrawMode = EBoneDrawMode::None;
2121   Если (const FAnimationViewportClient* AnimViewportClient = static_cast<FAnimationViewportClient*>(InViewportClient))
2123     Записывает в BoneDrawMode значение AnimViewportClient->GetBoneDrawMode()
2124     Записывает в BoneRadius значение AnimViewportClient->GetBoneDrawSize()
2127   Если (BoneDrawMode != EBoneDrawMode::None)
2129     Перебор — for(TWeakObjectPtr<UControlRig> WeakControlRig : RuntimeControlRigs)
2131       Если (UControlRig* ControlRig = WeakControlRig.Get())
2133         Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
2135           Объявляет — TArray<FRigBoneElement*> Bones = Hierarchy->GetBones();
2136           Цикл — for(int32 Index = 0; Index < Bones.Num(); Index++)
2138             Объявляет — const int32 BoneIndex = Bones[Index]->GetIndex();
2139             Объявляет — const TArray<int32> Children = Hierarchy->GetChildren(BoneIndex);
2141             Объявляет — const FVector Start = Hierarchy->GetGlobalTransform(BoneIndex).GetLocation();
2143             Если (InFrustum.IntersectSphere(Start, 0.1f * BoneRadius))
2145               Записывает в bSomethingSelected значение true
2146               Вызывает SetRigElementSelection(ControlRig, ERigElementType::Bone, Bones[Index]->GetFName(), true)
2147               Переходит к следующей итерации — continue;
2150             Объявляет — bool bSelectedBone = false;
2151             Перебор — for(int32 ChildIndex : Children)
2153               Если (Hierarchy->Get(ChildIndex)->GetType() != ERigElementType::Bone)
2155                 Переходит к следующей итерации — continue;
2158               Объявляет — const FVector End = Hierarchy->GetGlobalTransform(ChildIndex).GetLocation();
2160               Объявляет — const float BoneLength = (End - Start).Size();
2161               Объявляет — const float Radius = FMath::Max(BoneLength * 0.05f, 0.1f) * BoneRadius;
2162               Объявляет — const int32 Steps = FMath::CeilToInt(BoneLength / (Radius * 1.5f) + 0.5);
2163               Объявляет — const FVector Step = (End - Start) / FVector::FReal(Steps - 1);
2166               Объявляет — FVector Position = Start;
2167               Цикл — for(int32 StepIndex = 0; StepIndex < Steps; StepIndex++)
2169                 Если (InFrustum.IntersectSphere(Position, Radius))
2171                   Записывает в bSomethingSelected значение true
2172                   Записывает в bSelectedBone значение true
2173                   Вызывает SetRigElementSelection(ControlRig, ERigElementType::Bone, Bones[Index]->GetFName(), true)
2174                   Выходит из ближайшего цикла или switch — break;
2176                 Обновляет Position операцией += с Step
2179               Если (bSelectedBone)
2181                 Выходит из ближайшего цикла или switch — break;
2190   Перебор — for(TWeakObjectPtr<UControlRig> WeakControlRig : RuntimeControlRigs)
2192     Если (UControlRig* ControlRig = WeakControlRig.Get())
2194       Если (IsDisplayNullsEnabled() || ControlRig->IsConstructionModeEnabled())
2196         Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
2198           Объявляет — TArray<FRigNullElement*> Nulls = Hierarchy->GetNulls();
2199           Цикл — for(int32 Index = 0; Index < Nulls.Num(); Index++)
2201             Объявляет — const int32 NullIndex = Nulls[Index]->GetIndex();
2203             Объявляет — const FTransform Transform = Hierarchy->GetGlobalTransform(NullIndex);
2204             Объявляет — const FVector Origin = Transform.GetLocation();
2205             Объявляет — const float MaxScale = Transform.GetMaximumAxisScale();
2207             Объявляет — const float AxisScale = GetAxesOnSelectionScale();
2208             Если (InFrustum.IntersectSphere(Origin, MaxScale * AxisScale))
2210               Записывает в bSomethingSelected значение true
2211               Вызывает SetRigElementSelection(ControlRig, ERigElementType::Null, Nulls[Index]->GetFName(), true)
2220 Если (bSomethingSelected == true)
2222   Возвращает true
2225 Вызывает ScopedTransaction.Cancel()
2227 Если (Settings->bOnlySelectRigControls)
2229   Возвращает true
2231 Возвращает FEdMode::FrustumSelect(InFrustum, InViewportClient, InSelect)
```

<a id="sym-46170"></a>

## FControlRigEditMode::SelectNone

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2234 · function

```
void FControlRigEditMode::SelectNone()
```

AST · строки 2234–2239

```
2236 Вызывает ClearRigElementSelection(FRigElementTypeHelper::ToMask(ERigElementType::All))
2238 Вызывает FEdMode::SelectNone()
```

<a id="sym-46171"></a>

## FControlRigEditMode::IsMovingCamera

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2241 · function

```
bool FControlRigEditMode::IsMovingCamera(const FViewport * InViewport) const
```

AST · строки 2241–2246

```
2243 Объявляет — const bool LeftMouseButtonDown = InViewport->KeyState(EKeys::LeftMouseButton);
2244 Объявляет — const bool bIsAltKeyDown = InViewport->KeyState(EKeys::LeftAlt) || InViewport->KeyState(EKeys::RightAlt);
2245 Возвращает LeftMouseButtonDown && bIsAltKeyDown
```

<a id="sym-46172"></a>

## FControlRigEditMode::IsDoingDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2248 · function

```
bool FControlRigEditMode::IsDoingDrag(const FViewport * InViewport) const
```

AST · строки 2248–2268

```
2250 Если (!UControlRigEditorSettings::Get()->bLeftMouseDragDoesMarquee)
2252   Возвращает false
2255 Если (Owner && Owner->GetInteractiveToolsContext()->InputRouter->HasActiveMouseCapture())
2258   Возвращает false
2261 Объявляет — const bool LeftMouseButtonDown = InViewport->KeyState(EKeys::LeftMouseButton);
2262 Объявляет — const bool bIsCtrlKeyDown = InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
2263 Объявляет — const bool bIsAltKeyDown = InViewport->KeyState(EKeys::LeftAlt) || InViewport->KeyState(EKeys::RightAlt);
2264 Объявляет — const EAxisList::Type CurrentAxis = GetCurrentWidgetAxis();
2267 Возвращает LeftMouseButtonDown && (CurrentAxis == EAxisList::None) && !bIsCtrlKeyDown && !bIsAltKeyDown
```

<a id="sym-46173"></a>

## FControlRigEditMode::InputDelta

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2270 · function

```
bool FControlRigEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 2270–2585

```
2272 Если (IsDoingDrag(InViewport))
2274   Возвращает DragToolHandler.InputDelta(InViewportClient, InViewport, InDrag, InRot, InScale)
2277 Объявляет — const bool bCtrlDown = InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
2278 Объявляет — const bool bShiftDown = InViewport->KeyState(EKeys::LeftShift) || InViewport->KeyState(EKeys::RightShift);
2283 Объявляет — const bool bEnableMMB = UEditorInteractiveGizmoManager::AreEditorGizmosAllowed(InViewportClient->GetModeTools());
2285 Объявляет — const bool bMouseButtonDown = InViewport->KeyState(EKeys::LeftMouseButton) || (bCtrlDown && InViewport->KeyState(EKeys::RightMouseButton)) || bEnableMMB;
2290 Объявляет — const UE::Widget::EWidgetMode WidgetMode = InViewportClient->GetWidgetMode();
2291 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
2292 Объявляет — const EControlRigInteractionTransformSpace TransformSpace = GetTransformSpace();
2294 Объявляет — FControlRigInteractionTransformContext TransformContext;
2295 Записывает в TransformContext.bTranslation значение !InDrag.IsZero() && (WidgetMode == UE::Widget::WM_Translate || WidgetMode == UE::Widget::WM_TranslateRotateZ)
2296 Записывает в TransformContext.Drag значение InDrag
2297 Записывает в TransformContext.bRotation значение !InRot.IsZero() && (WidgetMode == UE::Widget::WM_Rotate || WidgetMode == UE::Widget::WM_TranslateRotateZ)
2298 Записывает в TransformContext.Rot значение InRot
2299 Записывает в TransformContext.bScale значение !InScale.IsZero() && WidgetMode == UE::Widget::WM_Scale
2300 Записывает в TransformContext.Scale значение InScale
2301 Записывает в TransformContext.Space значение TransformSpace
2303 Объявляет — const bool EnableLocalTransform = [Settings = GetSettings(), TransformSpace, TransformContext]() { if (Settings && Settings->bLocalTransformsInEachLocalSpace) { switch (TransformSpace) { case EControlRigInteractionTransformSpace::World: return false; case EControlRigInteractionTransformSpace::Local: case EControlRigInteractionTransformSpace::Parent: return true; case EControlRigInteractionTransformSpace::Explicit: return TransformContext.bTranslation; default: break; } } return false; }();
2323 Объявляет — auto GatherSelectedKeys = [&]() -> FMultiControlRigElementSelection { FMultiControlRigElementSelection MultiRigSelection; for (TPair<TWeakObjectPtr<UControlRig>, TArray<TObjectPtr<AControlRigShapeActor>>>& Pairs : ControlRigShapeActors) { if (TStrongObjectPtr<UControlRig> ControlRig = Pairs.Key.Pin()) { MultiRigSelection.Rigs.Add(Pairs.Key); FRigElementKeyCollection& Keys = MultiRigSelection.KeysPerRig.Add_GetRef({}); if (AreRigElementsSelected(ValidControlTypeMask(), ControlRig.Get())) { for (TObjectPtr<AControlRigShapeActor> ShapeActor : Pairs.Value) { if (ShapeActor->IsEnabled() && ShapeActor->IsSelected()) { Keys.Add(ShapeActor->GetElementKey()); } } } } } return MultiRigSelection; };
2347 Если (InteractionScopes.Num() > 0 && bMouseButtonDown && CurrentAxis != EAxisList::None && TransformContext.CanTransform())
2350   Если (bSequencerPlaying)
2353     Вызывает InteractionDependencies.Reset()
2357   Если (OnGizmoInteractionPreUpdatedDelegate.IsBound())
2359     Объявляет — FMultiControlRigElementSelection MultiRigSelection = GatherSelectedKeys();
2360     Вызывает OnGizmoInteractionPreUpdatedDelegate.Broadcast(MultiRigSelection, TransformContext)
2363   Перебор — for (auto& Pairs : ControlRigShapeActors)
2365     Если (TStrongObjectPtr<UControlRig> ControlRig = Pairs.Key.Pin())
2367       Если (AreRigElementsSelected(ValidControlTypeMask(), ControlRig.Get()))
2369         Объявляет — FTransform ComponentTransform = GetHostingSceneComponentTransform(ControlRig.Get());
2371         Если (bIsChangingControlShapeTransform)
2373           Перебор — for (AControlRigShapeActor* ShapeActor : Pairs.Value)
2375             Если (ShapeActor->IsSelected())
2377               Если (bManipulatorMadeChange == false)
2379                 Вызывает GEditor->BeginTransaction(LOCTEXT("ChangeControlShapeTransaction", "Change Control Shape Transform"))
2382               Вызывает ChangeControlShapeTransform(ShapeActor, TransformContext, ComponentTransform)
2383               Записывает в bManipulatorMadeChange значение true
2386               Выходит из ближайшего цикла или switch — break;
2390         Иначе
2392           Объявляет — bool bDoLocal = EnableLocalTransform;
2393           Объявляет — bool bUseLocal = false;
2394           Объявляет — bool bCalcLocal = bDoLocal;
2395           Объявляет — bool bFirstTime = true;
2396           Объявляет — FTransform InOutLocal = FTransform::Identity;
2398           Объявляет — bool const bJustStartedManipulation = !bManipulatorMadeChange;
2399           Объявляет — const bool bAnyAdditiveRig = ControlRig->IsAdditive();
2401           Объявляет — TMap<AControlRigShapeActor*, TArray<TFunction<void()>>> TasksPerActor;
2402           Перебор — for (AControlRigShapeActor* ShapeActor : Pairs.Value)
2404             Если (ShapeActor->IsEnabled() && ShapeActor->IsSelected())
2407               Если (bManipulatorMadeChange == false)
2409                 Вызывает GEditor->BeginTransaction(LOCTEXT("MoveControlTransaction", "Move Control"))
2413               Если (ControlRig->ElementsBeingInteracted.IsEmpty() && InteractionScopes.Contains(ControlRig.Get()))
2415                 Вызывает GetInteractionDependencies(ControlRig.Get())
2416                 Вызывает EvaluateRig(ControlRig.Get())
2420               Если (!bAnyAdditiveRig)
2422                 Если (bFirstTime)
2424                   Записывает в bFirstTime значение false
2426                 Иначе
2428                   Если (bDoLocal)
2430                     Записывает в bUseLocal значение true
2431                     Записывает в bDoLocal значение false
2436               Если (bJustStartedManipulation)
2438                 Если (const FRigControlElement* ControlElement = ControlRig->FindControl(ShapeActor->ControlName))
2440                   Записывает в ShapeActor->OffsetTransform значение ControlRig->GetHierarchy()->GetGlobalControlOffsetTransform(ControlElement->GetKey(), false)
2444               Объявляет — TArray<TFunction<void()>> Tasks;
2445               Вызывает MoveControlShape(ShapeActor, TransformContext, ComponentTransform, bUseLocal, bDoLocal, &InOutLocal, Tasks)
2446               Вызывает TasksPerActor.Add(ShapeActor, Tasks)
2447               Записывает в bManipulatorMadeChange значение true
2453           Объявляет — const FPendingControlRigEvaluator _(this);
2457           Цикл с условием — while(!TasksPerActor.IsEmpty())
2460             Объявляет — const FPendingControlRigEvaluator _(this);
2463             Объявляет — TArray<AControlRigShapeActor*> KeysToRemove;
2464             Перебор — for(TPair<AControlRigShapeActor*, TArray<TFunction<void()>>>& Pair : TasksPerActor)
2466               Если (!Pair.Value.IsEmpty())
2468                 Объявляет — TFunction<void()> Task = Pair.Value[0];
2469                 Вызывает Pair.Value.RemoveAt(0)
2470                 Вызывает Task()
2472               Иначе
2474                 Вызывает KeysToRemove.Add(Pair.Key)
2478             Перебор — for(AControlRigShapeActor* KeyToRemove : KeysToRemove)
2480               Вызывает TasksPerActor.Remove(KeyToRemove)
2485       Иначе
2485         Если (AreRigElementSelectedAndMovable(ControlRig.Get()))
2487           Объявляет — FTransform ComponentTransform = GetHostingSceneComponentTransform(ControlRig.Get());
2491           Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig.Get());
2493           Цикл — for (int32 Index = 0; Index < SelectedRigElements.Num(); ++Index)
2495             Объявляет — const ERigElementType SelectedRigElementType = SelectedRigElements[Index].Type;
2497             Если (SelectedRigElementType == ERigElementType::Control)
2499               Объявляет — FTransform NewWorldTransform = OnGetRigElementTransformDelegate.Execute(SelectedRigElements[Index], false, true) * ComponentTransform;
2500               Объявляет — bool bTransformChanged = false;
2501               Если (TransformContext.bRotation)
2503                 Объявляет — FQuat CurrentRotation = NewWorldTransform.GetRotation();
2504                 Записывает в CurrentRotation значение (TransformContext.Rot.Quaternion() * CurrentRotation)
2505                 Вызывает NewWorldTransform.SetRotation(CurrentRotation)
2506                 Записывает в bTransformChanged значение true
2509               Если (TransformContext.bTranslation)
2511                 Объявляет — FVector CurrentLocation = NewWorldTransform.GetLocation();
2512                 Записывает в CurrentLocation значение CurrentLocation + TransformContext.Drag
2513                 Вызывает NewWorldTransform.SetLocation(CurrentLocation)
2514                 Записывает в bTransformChanged значение true
2517               Если (TransformContext.bScale)
2519                 Объявляет — FVector CurrentScale = NewWorldTransform.GetScale3D();
2520                 Записывает в CurrentScale значение CurrentScale + TransformContext.Scale
2521                 Вызывает NewWorldTransform.SetScale3D(CurrentScale)
2522                 Записывает в bTransformChanged значение true
2525               Если (bTransformChanged)
2527                 Если (bManipulatorMadeChange == false)
2529                   Вызывает GEditor->BeginTransaction(LOCTEXT("MoveControlTransaction", "Move Control"))
2531                 Объявляет — FTransform NewComponentTransform = NewWorldTransform.GetRelativeTransform(ComponentTransform);
2532                 Вызывает OnSetRigElementTransformDelegate.Execute(SelectedRigElements[Index], NewComponentTransform, false)
2533                 Записывает в bManipulatorMadeChange значение true
2542 Вызывает UpdatePivotTransforms()
2544 Если (OnGizmoInteractionPostUpdatedDelegate.IsBound())
2546   Объявляет — FMultiControlRigElementSelection MultiRigSelection = GatherSelectedKeys();
2547   Вызывает OnGizmoInteractionPostUpdatedDelegate.Broadcast(MultiRigSelection, TransformContext)
2550 Если (bManipulatorMadeChange)
2552   Объявляет — TArray<TWeakObjectPtr<UControlRig>> RigsToTick;
2553   Вызывает RigsToTick.Reserve(InteractionScopes.Num())
2554   Вызывает Algo::Transform(InteractionScopes, RigsToTick, [](const TPair<UControlRig*, TUniquePtr<FControlRigInteractionScope>>& InteractionData) { return InteractionData.Key; })
2559   Вызывает RigsToTick.Append(NonInteractingRigs)
2562   Перебор — for (const TWeakObjectPtr<UControlRig>& NonInteractingRig: NonInteractingRigs)
2564     Объявляет — UControlRig* Rig = NonInteractingRig.Get();
2565     Если (USceneComponent* BoundComponent = Rig ? GetHostingSceneComponent(Rig) : nullptr)
2567       Перебор — for (const TWeakObjectPtr<UTickableConstraint>& WeakConstraint: ConstraintsCache.Get(BoundComponent, WorldPtr))
2569         Если (UTickableConstraint* Constraint = WeakConstraint.Get(); Constraint->Active)
2571           Вызывает FConstraintsManagerController::Get(WorldPtr).MarkConstraintForEvaluation(Constraint)
2576   Вызывает FConstraintsManagerController::Get(WorldPtr).FlushEvaluationGraph()
2578   Вызывает TickManipulatableObjects(RigsToTick)
2581 Записывает в DirectControl.bHasTransformChanged значение bOtherSelectedObjects || bManipulatorMadeChange
2584 Возвращает bOtherSelectedObjects ? false : bManipulatorMadeChange
```

<a id="sym-46174"></a>

## FControlRigEditMode::InputDelta::__anon88e358930602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2304 · function

```
FControlRigEditMode::InputDelta::__anon88e358930602()
```

Лямбда AST · строки 2304–2321

```
2303 Захват лямбды — [Settings = GetSettings(), TransformSpace, TransformContext]
2305 Если (Settings && Settings->bLocalTransformsInEachLocalSpace)
2307   Выбор ветви — switch (TransformSpace)
2309     Ветка EControlRigInteractionTransformSpace::World
2310       Возвращает false
2311     Ветка EControlRigInteractionTransformSpace::Local
2312     Ветка EControlRigInteractionTransformSpace::Parent
2313       Возвращает true
2314     Ветка EControlRigInteractionTransformSpace::Explicit
2315       Возвращает TransformContext.bTranslation
2316     Ветка default
2317       Выходит из ближайшего цикла или switch — break;
2320 Возвращает false
```

<a id="sym-46175"></a>

## FControlRigEditMode::InputDelta::__anon88e358930702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2324 · function

```
FMultiControlRigElementSelection FControlRigEditMode::InputDelta::__anon88e358930702()
```

Лямбда AST · строки 2324–2345

```
2323 Захват лямбды — [&]
2325 Объявляет — FMultiControlRigElementSelection MultiRigSelection;
2326 Перебор — for (TPair<TWeakObjectPtr<UControlRig>, TArray<TObjectPtr<AControlRigShapeActor>>>& Pairs : ControlRigShapeActors)
2328   Если (TStrongObjectPtr<UControlRig> ControlRig = Pairs.Key.Pin())
2330     Вызывает MultiRigSelection.Rigs.Add(Pairs.Key)
2331     Объявляет — FRigElementKeyCollection& Keys = MultiRigSelection.KeysPerRig.Add_GetRef({});
2332     Если (AreRigElementsSelected(ValidControlTypeMask(), ControlRig.Get()))
2334       Перебор — for (TObjectPtr<AControlRigShapeActor> ShapeActor : Pairs.Value)
2336         Если (ShapeActor->IsEnabled() && ShapeActor->IsSelected())
2338           Вызывает Keys.Add(ShapeActor->GetElementKey())
2344 Возвращает MultiRigSelection
```

<a id="sym-46176"></a>

## FControlRigEditMode::InputDelta::__anon88e358930802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2555 · function

```
FControlRigEditMode::InputDelta::__anon88e358930802(const TPair<UControlRig*, TUniquePtr<FControlRigInteractionScope>>& InteractionData)
```

Лямбда AST · строки 2555–2557

```
2554 Захват лямбды — []
2556 Возвращает InteractionData.Key
```

<a id="sym-46177"></a>

## FControlRigEditMode::ShouldDrawWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2587 · function

```
bool FControlRigEditMode::ShouldDrawWidget() const
```

AST · строки 2587–2605

```
2589 Перебор — for (const TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
2591   Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
2593     Объявляет — const TSharedPtr<IControlRigObjectBinding>& Binding = ControlRig->GetObjectBinding();
2594     Если (Binding && Binding->GetBoundObject())
2596       Если (AreRigElementSelectedAndMovable(ControlRig))
2598         Возвращает true
2604 Возвращает FEdMode::ShouldDrawWidget()
```

<a id="sym-46178"></a>

## FControlRigEditMode::IsCompatibleWith

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2607 · function

```
bool FControlRigEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

AST · строки 2607–2610

```
2609 Возвращает OtherModeID == FName(TEXT("EM_SequencerMode"), FNAME_Find) || OtherModeID == FName(TEXT("MotionTrailEditorMode"), FNAME_Find)
```

<a id="sym-46179"></a>

## FControlRigEditMode::AddReferencedObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2612 · function

```
void FControlRigEditMode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 2612–2628

```
2614 Перебор — for (auto& ShapeActors : ControlRigShapeActors)
2616   Перебор — for (auto& ShapeActor : ShapeActors.Value)
2618     Вызывает Collector.AddReferencedObject(ShapeActor)
2622 Вызывает Collector.AddReferencedObject(AnimDetailsProxyManager)
2624 Если (StoredPose)
2626   Вызывает Collector.AddReferencedObject(StoredPose)
```

<a id="sym-46180"></a>

## FControlRigEditMode::ClearRigElementSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2630 · function

```
void FControlRigEditMode::ClearRigElementSelection(uint32 InTypes)
```

AST · строки 2630–2677

```
2632 Объявляет — auto GetController = [bControlRigEditor = AreEditingControlRigDirectly()](UControlRig* InControlRig) -> URigHierarchyController* { if (InControlRig) { if (!bControlRigEditor) { if (URigHierarchy* Hierarchy = InControlRig->GetHierarchy()) { return Hierarchy->GetController(); } } else if (FControlRigAssetInterfacePtr Blueprint = InControlRig->GetClass()->ClassGeneratedBy) { return Blueprint->GetHierarchyController(); } else if (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = InControlRig->GetGeneratedByAsset().GetObject()) { return RuntimeAsset->GetHierarchy()->GetController(true); } } return nullptr; };
2658 Объявляет — using namespace UE::Sequencer;
2659 Объявляет — TUniquePtr<FSelectionEventSuppressor> SequencerSelectionGuard;
2660 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr)
2662   Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel();
2663   Если (TSharedPtr<FSequencerSelection> SequencerSelection = SequencerViewModel ? SequencerViewModel->GetSelection() : nullptr)
2665     Вызывает SequencerSelectionGuard.Reset(new FSelectionEventSuppressor(SequencerSelection.Get()))
2669 Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
2671   Если (URigHierarchyController* Controller = GetController(RuntimeRigPtr.Get()))
2673     Объявляет — constexpr bool bSetupUndo = true;
2674     Вызывает Controller->ClearSelection(bSetupUndo)
```

<a id="sym-46181"></a>

## FControlRigEditMode::ClearRigElementSelection::__anon88e358930902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2633 · function

```
URigHierarchyController * FControlRigEditMode::ClearRigElementSelection::__anon88e358930902(UControlRig* InControlRig)
```

Лямбда AST · строки 2633–2654

```
2632 Захват лямбды — [bControlRigEditor = AreEditingControlRigDirectly()]
2634 Если (InControlRig)
2636   Если (!bControlRigEditor)
2638     Если (URigHierarchy* Hierarchy = InControlRig->GetHierarchy())
2640       Возвращает Hierarchy->GetController()
2643   Иначе
2643     Если (FControlRigAssetInterfacePtr Blueprint = InControlRig->GetClass()->ClassGeneratedBy)
2645       Возвращает Blueprint->GetHierarchyController()
2647     Иначе
2647       Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = InControlRig->GetGeneratedByAsset().GetObject())
2649         Возвращает RuntimeAsset->GetHierarchy()->GetController(true)
2653 Возвращает nullptr
```

<a id="sym-46182"></a>

## FControlRigEditMode::SetRigElementSelectionInternal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2680 · function

```
void FControlRigEditMode::SetRigElementSelectionInternal(UControlRig * ControlRig,ERigElementType Type,const FName & InRigElementName,bool bSelected)
```

AST · строки 2680–2687

```
2682 Если (URigHierarchyController* Controller = ControlRig->GetHierarchy()->GetController())
2684   Объявляет — constexpr bool bSetupUndo = true;
2685   Вызывает Controller->SelectElement(FRigElementKey(InRigElementName, Type), bSelected, false, bSetupUndo)
```

<a id="sym-46183"></a>

## FControlRigEditMode::SetRigElementSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2689 · function

```
void FControlRigEditMode::SetRigElementSelection(UControlRig * ControlRig,ERigElementType Type,const FName & InRigElementName,bool bSelected)
```

AST · строки 2689–2699

```
2691 Если (!bSelecting)
2693   Объявляет — TGuardValue<bool> ReentrantGuard(bSelecting, true);
2695   Вызывает SetRigElementSelectionInternal(ControlRig,Type, InRigElementName, bSelected)
2697   Вызывает HandleSelectionChanged()
```

<a id="sym-46184"></a>

## FControlRigEditMode::SetRigElementSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2701 · function

```
void FControlRigEditMode::SetRigElementSelection(UControlRig * ControlRig,ERigElementType Type,const TArray<FName> & InRigElementNames,bool bSelected)
```

AST · строки 2701–2715

```
2703 Если (!bSelecting && ControlRig)
2705   Объявляет — TMap<TWeakObjectPtr<UControlRig>, TArray<FRigElementKey>> RigElementsToSelect;
2706   Объявляет — TArray<FRigElementKey>& ElementsToSelect = RigElementsToSelect.FindOrAdd(ControlRig);
2707   Вызывает ElementsToSelect.Reserve(InRigElementNames.Num())
2708   Вызывает Algo::Transform(InRigElementNames, ElementsToSelect, [Type](const FName& ElementName) { return FRigElementKey(ElementName, Type); })
2713   Возвращает SetRigElementsSelectionInternal(RigElementsToSelect, bSelected)
```

<a id="sym-46185"></a>

## FControlRigEditMode::SetRigElementSelection::__anon88e358930a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2709 · function

```
FControlRigEditMode::SetRigElementSelection::__anon88e358930a02(const FName& ElementName)
```

Лямбда AST · строки 2709–2711

```
2708 Захват лямбды — [Type]
2710 Возвращает FRigElementKey(ElementName, Type)
```

<a id="sym-46186"></a>

## FControlRigEditMode::SetRigElementsSelectionInternal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2717 · function

```
void FControlRigEditMode::SetRigElementsSelectionInternal(const TMap<TWeakObjectPtr<UControlRig>,TArray<FRigElementKey>> & InRigElementsToSelect,const bool bSelected)
```

AST · строки 2717–2756

```
2719 Если (bSelecting || InRigElementsToSelect.IsEmpty())
2721   Завершает вызов без значения
2726 Объявляет — using namespace UE::Sequencer;
2727 Объявляет — TUniquePtr<FSelectionEventSuppressor> SequencerSelectionGuard;
2728 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr)
2730   Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel();
2731   Если (TSharedPtr<FSequencerSelection> SequencerSelection = SequencerViewModel ? SequencerViewModel->GetSelection() : nullptr)
2733     Вызывает SequencerSelectionGuard.Reset(new FSelectionEventSuppressor(SequencerSelection.Get()))
2737 Объявляет — TGuardValue<bool> ReentrantGuard(bSelecting, true);
2739 Перебор — for (const auto& [WeakControlRig, Elements]: InRigElementsToSelect)
2741   Если (TStrongObjectPtr<UControlRig> ControlRig = WeakControlRig.Pin())
2743     Объявляет — URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr;
2744     Если (URigHierarchyController* Controller = Hierarchy ? Hierarchy->GetController() : nullptr)
2746       Перебор — for (const FRigElementKey& Element : Elements)
2748         Объявляет — constexpr bool bSetupUndo = true;
2749         Вызывает Controller->SelectElement(Element, bSelected, false, bSetupUndo)
2755 Вызывает HandleSelectionChanged()
```

<a id="sym-46187"></a>

## FControlRigEditMode::GetSelectedRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2758 · function

```
TArray<FRigElementKey> FControlRigEditMode::GetSelectedRigElements() const
```

AST · строки 2758–2767

```
2760 Если (GetControlRigs().Num() > 0)
2762   Объявляет — UControlRig* ControlRig = GetControlRigs()[0].Get();
2763   Возвращает GetSelectedRigElements(ControlRig)
2765 Возвращает TArray<FRigElementKey>()
```

<a id="sym-46188"></a>

## FControlRigEditMode::GetSelectedRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2769 · function

```
TArray<FRigElementKey> FControlRigEditMode::GetSelectedRigElements(UControlRig * ControlRig)
```

AST · строки 2769–2817

```
2771 Объявляет — TArray<FRigElementKey> SelectedKeys;
2772 Если (ControlRig == nullptr)
2774   Возвращает SelectedKeys
2777 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
2778 Если (Hierarchy == nullptr)
2780   Возвращает SelectedKeys
2783 Записывает в SelectedKeys значение Hierarchy->GetSelectedKeys()
2789 Если (SelectedKeys.Num() == 1)
2791   Если (SelectedKeys[0].Type == ERigElementType::Bone || SelectedKeys[0].Type == ERigElementType::Null)
2793     Объявляет — const FName ControlName = UControlRig::GetNameForTransientControl(SelectedKeys[0]);
2794     Объявляет — const FRigElementKey TransientControlKey = FRigElementKey(ControlName, ERigElementType::Control);
2795     Если (Hierarchy->Contains(TransientControlKey))
2797       Вызывает SelectedKeys.Add(TransientControlKey)
2802 Иначе
2806   Объявляет — TArray<FRigControlElement*> TransientControls = Hierarchy->GetTransientControls();
2808   Если (TransientControls.Num() > 0)
2810     Если (ensure(SelectedKeys.Num() == 0))
2812       Вызывает SelectedKeys.Add(TransientControls[0]->GetKey())
2816 Возвращает SelectedKeys
```

<a id="sym-46189"></a>

## FControlRigEditMode::AreRigElementsSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2819 · function

```
bool FControlRigEditMode::AreRigElementsSelected(uint32 InTypes,UControlRig * InControlRig) const
```

AST · строки 2819–2849

```
2821 Если (IsInLevelEditor() && InControlRig)
2824   Объявляет — const URigHierarchy* Hierarchy = InControlRig->GetHierarchy();
2825   Если (!Hierarchy)
2827     Возвращает false
2830   Возвращает Hierarchy->HasAnythingSelectedByPredicate([InTypes](const FRigElementKey& InSelectedKey) { return FRigElementTypeHelper::DoesHave(InTypes, InSelectedKey.Type); })
2835 Если (InControlRig == nullptr && GetControlRigs().Num() > 0)
2837   Записывает в InControlRig значение GetControlRigs()[0].Get()
2839 Объявляет — const TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(InControlRig);
2840 Перебор — for (const FRigElementKey& Ele : SelectedRigElements)
2842   Если (FRigElementTypeHelper::DoesHave(InTypes, Ele.Type))
2844     Возвращает true
2848 Возвращает false
```

<a id="sym-46190"></a>

## FControlRigEditMode::AreRigElementsSelected::__anon88e358930b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2831 · function

```
FControlRigEditMode::AreRigElementsSelected::__anon88e358930b02(const FRigElementKey& InSelectedKey)
```

Лямбда AST · строки 2831–2833

```
2830 Захват лямбды — [InTypes]
2832 Возвращает FRigElementTypeHelper::DoesHave(InTypes, InSelectedKey.Type)
```

<a id="sym-46191"></a>

## FControlRigEditMode::RefreshObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2851 · function

```
void FControlRigEditMode::RefreshObjects()
```

Передаёт управление SetObjects_Internal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2851–2854

```
2853 Вызывает SetObjects_Internal()
```

<a id="sym-46192"></a>

## FControlRigEditMode::CanRemoveFromPreviewScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2856 · function

```
bool FControlRigEditMode::CanRemoveFromPreviewScene(const USceneComponent * InComponent)
```

AST · строки 2856–2873

```
2858 Перебор — for (auto& ShapeActors : ControlRigShapeActors)
2860   Перебор — for (auto& ShapeActor : ShapeActors.Value)
2862     Объявляет — TInlineComponentArray<USceneComponent*> SceneComponents;
2863     Вызывает ShapeActor->GetComponents(SceneComponents, true)
2864     Если (SceneComponents.Contains(InComponent))
2866       Возвращает false
2872 Возвращает true
```

<a id="sym-46193"></a>

## FControlRigEditMode::GetCoordSystemSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2875 · function

```
ECoordSystem FControlRigEditMode::GetCoordSystemSpace() const
```

AST · строки 2875–2888

```
2877 Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
2878 Если (Settings && Settings->bCoordSystemPerWidgetMode)
2880   Объявляет — const int32 WidgetMode = static_cast<int32>(GetModeManager()->GetWidgetMode());
2881   Если (CoordSystemPerWidgetMode.IsValidIndex(WidgetMode))
2883     Возвращает CoordSystemPerWidgetMode[WidgetMode]
2887 Возвращает GetModeManager()->GetCoordSystem()
```

<a id="sym-46194"></a>

## FControlRigEditMode::ComputePivotFromEditedShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2890 · function

```
bool FControlRigEditMode::ComputePivotFromEditedShape(UControlRig * InControlRig,FTransform & OutTransform) const
```

AST · строки 2890–2923

```
2892 Объявляет — const URigHierarchy* Hierarchy = InControlRig ? InControlRig->GetHierarchy() : nullptr;
2893 Если (!Hierarchy)
2895   Возвращает false
2898 Если (!ensure(bIsChangingControlShapeTransform))
2900   Возвращает false
2903 Записывает в OutTransform значение FTransform::Identity
2905 Если (auto* ShapeActors = ControlRigShapeActors.Find(InControlRig))
2908   Объявляет — const int32 Index = ShapeActors->IndexOfByPredicate([](const TObjectPtr<AControlRigShapeActor>& ShapeActor) { return IsValid(ShapeActor) && ShapeActor->IsSelected(); });
2913   Если (Index != INDEX_NONE)
2915     Если (FRigControlElement* ControlElement = InControlRig->FindControl((*ShapeActors)[Index]->ControlName))
2917       Записывает в OutTransform значение Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::CurrentGlobal)
2922 Возвращает true
```

<a id="sym-46195"></a>

## FControlRigEditMode::ComputePivotFromEditedShape::__anon88e358930c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2909 · function

```
FControlRigEditMode::ComputePivotFromEditedShape::__anon88e358930c02(const TObjectPtr<AControlRigShapeActor>& ShapeActor)
```

Лямбда AST · строки 2909–2911

```
2908 Захват лямбды — []
2910 Возвращает IsValid(ShapeActor) && ShapeActor->IsSelected()
```

<a id="sym-46196"></a>

## FControlRigEditMode::GetTransformSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2925 · function

```
EControlRigInteractionTransformSpace FControlRigEditMode::GetTransformSpace() const
```

AST · строки 2925–2941

```
2927 Выбор ветви — switch (GetCoordSystemSpace())
2929   Ветка COORD_World
2930     Возвращает EControlRigInteractionTransformSpace::World
2931   Ветка COORD_Local
2932     Возвращает EControlRigInteractionTransformSpace::Local
2933   Ветка COORD_Parent
2934     Возвращает EControlRigInteractionTransformSpace::Parent
2935   Ветка COORD_Explicit
2936     Возвращает EControlRigInteractionTransformSpace::Explicit
2937   Ветка default
2938     Выходит из ближайшего цикла или switch — break;
2940 Возвращает EControlRigInteractionTransformSpace::Local
```

<a id="sym-46197"></a>

## FControlRigEditMode::GetPivotOrientation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 2943 · function

```
FTransform FControlRigEditMode::GetPivotOrientation(const FRigElementKey & InControlKey,const UControlRig * InControlRig,URigHierarchy * InHierarchy,const EControlRigInteractionTransformSpace InSpace,const FTransform & InComponentTransform) const
```

AST · строки 2943–3008

```
2947 Объявляет — FRigControlElement* Control = InHierarchy->Find<FRigControlElement>(InControlKey);
2948 Если (!Control)
2950   Возвращает FTransform::Identity
2953 Выбор ветви — switch (InSpace)
2955   Ветка EControlRigInteractionTransformSpace::World
2956   Ветка EControlRigInteractionTransformSpace::Local
2957     Возвращает InHierarchy->GetTransform(Control, ERigTransformType::CurrentGlobal)
2958   Ветка EControlRigInteractionTransformSpace::Parent
2960     Если (TOptional<FTransform> ConstraintSpace = GetConstraintParentTransform(InControlRig, InControlKey.Name))
2962       Возвращает ConstraintSpace->GetRelativeTransform(InComponentTransform)
2965     Объявляет — const int32 NumParents = InHierarchy->GetNumberOfParents(Control);
2966     Возвращает NumParents > 0 ? InHierarchy->GetParentTransform(Control, ERigTransformType::CurrentGlobal) : InHierarchy->GetTransform(Control, ERigTransformType::CurrentGlobal)
2968   Ветка EControlRigInteractionTransformSpace::Explicit
2970     Объявляет — FRotationContext& RotationContext = GetRotationContext();
2972     Объявляет — const bool bRotating = GetModeManager()->GetWidgetMode() == UE::Widget::EWidgetMode::WM_Rotate;
2973     Объявляет — const bool bUsePreferredRotationOrder = InHierarchy->GetUsePreferredRotationOrder(Control);
2975     Записывает в RotationContext.RotationOrder значение bUsePreferredRotationOrder ? InHierarchy->GetControlPreferredEulerRotationOrder(Control) : EEulerRotationOrder::XYZ
2976     Записывает в RotationContext.Rotation значение InHierarchy->GetControlPreferredRotator(Control)
2978     Если (bRotating)
2980       Если (TOptional<FTransform> ConstraintSpace = GetConstraintParentTransform(InControlRig, InControlKey.Name))
2982         Записывает в RotationContext.Offset значение *ConstraintSpace
2984       Иначе
2986         Объявляет — const FTransform Offset = InHierarchy->GetControlOffsetTransform(Control, ERigTransformType::CurrentGlobal);
2987         Записывает в RotationContext.Offset значение Offset * InComponentTransform
2990       Возвращает InHierarchy->GetTransform(Control, ERigTransformType::CurrentGlobal)
2993     Записывает в RotationContext.Offset значение FTransform::Identity
2994     Если (IsInLevelEditor())
2996       Если (TOptional<FTransform> ConstraintSpace = GetConstraintParentTransform(InControlRig, InControlKey.Name))
2998         Возвращает ConstraintSpace->GetRelativeTransform(InComponentTransform)
3001     Возвращает InHierarchy->GetControlOffsetTransform(Control, ERigTransformType::CurrentGlobal)
3003   Ветка default
3004     Выходит из ближайшего цикла или switch — break;
3007 Возвращает FTransform::Identity
```

<a id="sym-46198"></a>

## FControlRigEditMode::ComputePivotFromShapeActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3010 · function

```
bool FControlRigEditMode::ComputePivotFromShapeActors(UControlRig * InControlRig,const bool bEachLocalSpace,const EControlRigInteractionTransformSpace InSpace,FTransform & OutTransform) const
```

AST · строки 3010–3064

```
3012 Если (!ensure(!bIsChangingControlShapeTransform))
3014   Возвращает false
3017 Объявляет — URigHierarchy* Hierarchy = InControlRig ? InControlRig->GetHierarchy() : nullptr;
3018 Если (!Hierarchy)
3020   Возвращает false
3022 Объявляет — const FTransform ComponentTransform = GetHostingSceneComponentTransform(InControlRig);
3024 Объявляет — FTransform LastTransform = FTransform::Identity, PivotTransform = FTransform::Identity;
3026 Если (const auto* ShapeActors = ControlRigShapeActors.Find(InControlRig))
3031   Объявляет — int32 NumSelectedControls = 0;
3032   Объявляет — FVector PivotLocation = FVector::ZeroVector;
3033   Перебор — for (const TObjectPtr<AControlRigShapeActor>& ShapeActor : *ShapeActors)
3035     Если (IsValid(ShapeActor) && ShapeActor->IsSelected())
3037       Объявляет — const FRigElementKey ControlKey = ShapeActor->GetElementKey();
3038       Объявляет — const FTransform ShapeTransform = ShapeActor->GetActorTransform().GetRelativeTransform(ComponentTransform);
3039       Записывает в LastTransform значение GetPivotOrientation(ControlKey, InControlRig, Hierarchy, InSpace, ComponentTransform)
3040       Обновляет PivotLocation операцией += с ShapeTransform.GetLocation()
3042       Операция — ++NumSelectedControls
3043       Если (bEachLocalSpace)
3045         Выходит из ближайшего цикла или switch — break;
3050   Если (NumSelectedControls > 1)
3052     Обновляет PivotLocation операцией /= с static_cast<double>(NumSelectedControls)
3054   Вызывает PivotTransform.SetLocation(PivotLocation)
3058 Объявляет — const FTransform WorldTransform = LastTransform * ComponentTransform;
3059 Вызывает PivotTransform.SetRotation(WorldTransform.GetRotation())
3061 Записывает в OutTransform значение PivotTransform
3063 Возвращает true
```

<a id="sym-46199"></a>

## FControlRigEditMode::ComputePivotFromElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3066 · function

```
bool FControlRigEditMode::ComputePivotFromElements(UControlRig * InControlRig,FTransform & OutTransform) const
```

AST · строки 3066–3112

```
3068 Если (!ensure(!bIsChangingControlShapeTransform))
3070   Возвращает false
3073 Объявляет — const URigHierarchy* Hierarchy = InControlRig ? InControlRig->GetHierarchy() : nullptr;
3074 Если (!Hierarchy)
3076   Возвращает false
3079 Объявляет — const FTransform ComponentTransform = GetHostingSceneComponentTransform(InControlRig);
3081 Объявляет — int32 NumSelection = 0;
3082 Объявляет — FTransform LastTransform = FTransform::Identity, PivotTransform = FTransform::Identity;
3083 Объявляет — FVector PivotLocation = FVector::ZeroVector;
3084 Объявляет — const TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(InControlRig);
3086 Цикл — for (int32 Index = 0; Index < SelectedRigElements.Num(); ++Index)
3088   Если (SelectedRigElements[Index].Type == ERigElementType::Control)
3090     Записывает в LastTransform значение OnGetRigElementTransformDelegate.Execute(SelectedRigElements[Index], false, true)
3091     Обновляет PivotLocation операцией += с LastTransform.GetLocation()
3092     Операция — ++NumSelection
3096 Если (NumSelection == 1)
3099   Объявляет — const FTransform WorldTransform = LastTransform * ComponentTransform;
3100   Вызывает PivotTransform.SetRotation(WorldTransform.GetRotation())
3102 Иначе
3102   Если (NumSelection > 1)
3104     Обновляет PivotLocation операцией /= с static_cast<double>(NumSelection)
3105     Вызывает PivotTransform.SetRotation(ComponentTransform.GetRotation())
3108 Вызывает PivotTransform.SetLocation(PivotLocation)
3109 Записывает в OutTransform значение PivotTransform
3111 Возвращает true
```

<a id="sym-46200"></a>

## FControlRigEditMode::UpdatePivotTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3114 · function

```
void FControlRigEditMode::UpdatePivotTransforms()
```

AST · строки 3114–3180

```
3116 Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
3117 Объявляет — const bool bEachLocalSpace = Settings && Settings->bLocalTransformsInEachLocalSpace;
3119 Вызывает PivotTransforms.Reset()
3121 Перебор — for (const TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
3123   Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
3125     Объявляет — bool bAdd = false;
3126     Объявляет — FTransform Pivot = FTransform::Identity;
3128     Если (AreRigElementsSelected(ValidControlTypeMask(), ControlRig))
3130       Если (bIsChangingControlShapeTransform)
3132         Записывает в bAdd значение ComputePivotFromEditedShape(ControlRig, Pivot)
3134       Иначе
3136         Записывает в bAdd значение ComputePivotFromShapeActors(ControlRig, bEachLocalSpace, GetTransformSpace(), Pivot)
3139     Иначе
3139       Если (AreRigElementSelectedAndMovable(ControlRig))
3143         Записывает в bAdd значение ComputePivotFromElements(ControlRig, Pivot)
3146     Если (bAdd)
3148       Вызывает PivotTransforms.Add(ControlRig, MoveTemp(Pivot))
3153 Записывает в bPivotsNeedUpdate значение false
3158 Если (IsInLevelEditor() && InteractionScopes.IsEmpty() && !bSequencerPlaying)
3160   Если (HasPivotTransformsChanged())
3162     Перебор — for (FEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
3164       Если (LevelVC)
3166         Если (!LevelVC->IsRealtime())
3168           Вызывает LevelVC->RequestRealTimeFrames(1)
3171         Если (LevelVC->Viewport)
3173           Вызывает LevelVC->Viewport->InvalidateHitProxy()
3178   Записывает в LastPivotTransforms значение PivotTransforms
```

<a id="sym-46201"></a>

## FControlRigEditMode::RequestTransformWidgetMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3182 · function

```
void FControlRigEditMode::RequestTransformWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

Передаёт управление RequestedWidgetModes.Add с аргументами InWidgetMode. Сам вызов записан как отдельная инструкция.

AST · строки 3182–3185

```
3184 Вызывает RequestedWidgetModes.Add(InWidgetMode)
```

<a id="sym-46202"></a>

## FControlRigEditMode::HasPivotTransformsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3187 · function

```
bool FControlRigEditMode::HasPivotTransformsChanged() const
```

AST · строки 3187–3208

```
3189 Если (PivotTransforms.Num() != LastPivotTransforms.Num())
3191   Возвращает true
3193 Перебор — for (const TPair<UControlRig*, FTransform>& Transform : PivotTransforms)
3195   Если (const FTransform* LastTransform = LastPivotTransforms.Find(Transform.Key))
3197     Если (Transform.Value.Equals(*LastTransform, 1e-4f) == false)
3199       Возвращает true
3202   Иначе
3204     Возвращает true
3207 Возвращает false
```

<a id="sym-46203"></a>

## FControlRigEditMode::UpdatePivotTransformsIfNeeded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3210 · function

```
void FControlRigEditMode::UpdatePivotTransformsIfNeeded(UControlRig * InControlRig,FTransform & InOutTransform) const
```

AST · строки 3210–3258

```
3212 Если (!bPivotsNeedUpdate)
3214   Завершает вызов без значения
3217 Если (!InControlRig || !InControlRig->GetHierarchy())
3219   Завершает вызов без значения
3223 Если (auto* ShapeActors = ControlRigShapeActors.Find(InControlRig))
3225   Объявляет — FTransform ComponentTransform = FTransform::Identity;
3226   Если (!AreEditingControlRigDirectly())
3228     Записывает в ComponentTransform значение GetHostingSceneComponentTransform(InControlRig)
3230   Перебор — for (AControlRigShapeActor* ShapeActor : *ShapeActors)
3232     Если (FRigTransformElement* ControlElement = InControlRig->FindControl(ShapeActor->ControlName))
3234       Объявляет — const FTransform Transform = InControlRig->GetHierarchy()->GetTransform(ControlElement, ERigTransformType::CurrentGlobal);
3235       Вызывает ShapeActor->SetActorTransform(Transform * ComponentTransform)
3241 Если (AreRigElementsSelected(ValidControlTypeMask(), InControlRig))
3243   Если (bIsChangingControlShapeTransform)
3245     Вызывает ComputePivotFromEditedShape(InControlRig, InOutTransform)
3247   Иначе
3249     Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
3250     Объявляет — const bool bEachLocalSpace = Settings && Settings->bLocalTransformsInEachLocalSpace;
3251     Вызывает ComputePivotFromShapeActors(InControlRig, bEachLocalSpace, GetTransformSpace(), InOutTransform)
3254 Иначе
3254   Если (AreRigElementSelectedAndMovable(InControlRig))
3256     Вызывает ComputePivotFromElements(InControlRig, InOutTransform)
```

<a id="sym-46204"></a>

## FControlRigEditMode::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3260 · function

```
void FControlRigEditMode::HandleSelectionChanged()
```

AST · строки 3260–3291

```
3262 Объявляет — constexpr bool bFromChildActors = true;
3263 Перебор — for (const auto& ShapeActors : ControlRigShapeActors)
3265   Перебор — for (const TObjectPtr<AControlRigShapeActor>& ShapeActor : ShapeActors.Value)
3267     Вызывает ShapeActor->ForEachComponent<UPrimitiveComponent>(bFromChildActors, [](UPrimitiveComponent* PrimitiveComponent) { PrimitiveComponent->PushSelectionToProxy(); })
3275 Если (bIsChangingControlShapeTransform)
3277   Если (!CanChangeControlShapeTransform())
3279     Записывает в bIsChangingControlShapeTransform значение false
3284 Вызывает UpdatePivotTransforms()
3287 Если (!AreEditingControlRigDirectly())
3289   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-46205"></a>

## FControlRigEditMode::HandleSelectionChanged::__anon88e358930d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3268 · function

```
FControlRigEditMode::HandleSelectionChanged::__anon88e358930d02(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 3268–3270

```
3267 Захват лямбды — []
3269 Вызывает PrimitiveComponent->PushSelectionToProxy()
```

<a id="sym-46206"></a>

## FControlRigEditMode::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3293 · function

```
void FControlRigEditMode::BindCommands()
```

AST · строки 3293–3408

```
3295 Объявляет — const FControlRigEditModeCommands& Commands = FControlRigEditModeCommands::Get();
3297 Вызывает CommandBindings->MapAction( Commands.ToggleManipulators, FExecuteAction::CreateRaw(this, &FControlRigEditMode::ToggleManipulators))
3300 Вызывает CommandBindings->MapAction( Commands.ToggleModuleManipulators, FExecuteAction::CreateRaw(this, &FControlRigEditMode::ToggleModuleManipulators))
3303 Вызывает CommandBindings->MapAction( Commands.ToggleAllManipulators, FExecuteAction::CreateRaw(this, &FControlRigEditMode::ToggleAllManipulators))
3306 Вызывает CommandBindings->MapAction( Commands.ToggleControlsAsOverlay, FExecuteAction::CreateRaw(this, &FControlRigEditMode::ToggleControlsAsOverlay))
3309 Вызывает CommandBindings->MapAction( Commands.ZeroTransforms, FExecuteAction::CreateRaw(this, &FControlRigEditMode::ZeroTransforms, true, false, (UControlRig*) nullptr))
3312 Вызывает CommandBindings->MapAction( Commands.ZeroAllTransforms, FExecuteAction::CreateRaw(this, &FControlRigEditMode::ZeroTransforms, false, false, (UControlRig*) nullptr))
3315 Вызывает CommandBindings->MapAction( Commands.InvertTransforms, FExecuteAction::CreateRaw(this, &FControlRigEditMode::InvertInputPose, true, false))
3318 Вызывает CommandBindings->MapAction( Commands.InvertAllTransforms, FExecuteAction::CreateRaw(this, &FControlRigEditMode::InvertInputPose, false, false))
3321 Вызывает CommandBindings->MapAction( Commands.InvertTransformsAndChannels, FExecuteAction::CreateRaw(this, &FControlRigEditMode::InvertInputPose, true, true))
3324 Вызывает CommandBindings->MapAction( Commands.InvertAllTransformsAndChannels, FExecuteAction::CreateRaw(this, &FControlRigEditMode::InvertInputPose, false, true))
3327 Вызывает CommandBindings->MapAction( Commands.ClearSelection, FExecuteAction::CreateRaw(this, &FControlRigEditMode::ClearSelection))
3331 Вызывает CommandBindings->MapAction( Commands.FrameSelection, FExecuteAction::CreateRaw(this, &FControlRigEditMode::FrameSelection), FCanExecuteAction::CreateRaw(this, &FControlRigEditMode::CanFrameSelection) )
3337 Вызывает CommandBindings->MapAction( Commands.IsolateLinkedAnimTracks, FExecuteAction::CreateRaw(this, &FControlRigEditMode::IsolateLinkedAnimTracksForAllBindings, true))
3341 Вызывает CommandBindings->MapAction( Commands.UnIsolateLinkedAnimTracks, FExecuteAction::CreateRaw(this, &FControlRigEditMode::IsolateLinkedAnimTracksForAllBindings, false))
3345 Вызывает CommandBindings->MapAction( Commands.ToggleControlShapeTransformEdit, FExecuteAction::CreateRaw(this, &FControlRigEditMode::ToggleControlShapeTransformEdit))
3349 Вызывает CommandBindings->MapAction( Commands.SelectMirroredControls, FExecuteAction::CreateRaw(this, &FControlRigEditMode::SelectMirroredControls))
3353 Вызывает CommandBindings->MapAction( Commands.AddMirroredControlsToSelection, FExecuteAction::CreateRaw(this, &FControlRigEditMode::AddMirroredControlsToSelection))
3357 Вызывает CommandBindings->MapAction( Commands.MirrorSelectedControls, FExecuteAction::CreateRaw(this, &FControlRigEditMode::MirrorSelectedControls))
3361 Вызывает CommandBindings->MapAction( Commands.MirrorUnselectedControls, FExecuteAction::CreateRaw(this, &FControlRigEditMode::MirrorUnselectedControls))
3365 Вызывает CommandBindings->MapAction( Commands.SelectAllControls, FExecuteAction::CreateRaw(this, &FControlRigEditMode::SelectAllControls))
3369 Вызывает CommandBindings->MapAction( Commands.SavePose, FExecuteAction::CreateRaw(this, &FControlRigEditMode::SavePose,0))
3373 Вызывает CommandBindings->MapAction( Commands.SelectPose, FExecuteAction::CreateRaw(this, &FControlRigEditMode::SelectPose,false, 0))
3377 Вызывает CommandBindings->MapAction( Commands.SelectMirrorPose, FExecuteAction::CreateRaw(this, &FControlRigEditMode::SelectPose, true, 0))
3381 Вызывает CommandBindings->MapAction( Commands.PastePose, FExecuteAction::CreateRaw(this, &FControlRigEditMode::PastePose, false, 0))
3385 Вызывает CommandBindings->MapAction( Commands.PasteMirrorPose, FExecuteAction::CreateRaw(this, &FControlRigEditMode::PastePose, true, 0))
3389 Вызывает CommandBindings->MapAction( Commands.SetAnimLayerPassthroughKey, FExecuteAction::CreateRaw(this, &FControlRigEditMode::SetAnimLayerPassthroughKey))
3393 Вызывает CommandBindings->MapAction( Commands.SelectAnimLayerWeightChannel, FExecuteAction::CreateRaw(this, &FControlRigEditMode::SelectAnimLayerWeightChannel))
3397 Вызывает CommandBindings->MapAction( Commands.OpenSpacePickerWidget, FExecuteAction::CreateRaw(this, &FControlRigEditMode::OpenTabMenu))
3401 Вызывает CommandBindings->MapAction( Commands.TogglePivotMode, FExecuteAction::CreateRaw(this, &FControlRigEditMode::TogglePivotMode))
3405 Вызывает CommandBindings->MapAction( Commands.ToggleMotionTrails, FExecuteAction::CreateRaw(this, &FControlRigEditMode::ToggleMotionTrails))
```

<a id="sym-46207"></a>

## FControlRigEditMode::IsolateLinkedAnimTracksForAllBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3410 · function

```
void FControlRigEditMode::IsolateLinkedAnimTracksForAllBindings(bool bIsolate)
```

AST · строки 3410–3436

```
3412 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
3413 Если (!Sequencer.IsValid())
3415   Завершает вызов без значения
3417 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
3418 Если (!Sequence)
3420   Завершает вызов без значения
3422 Объявляет — const UMovieScene* MovieScene = Sequence->GetMovieScene();
3423 Если (!MovieScene)
3425   Завершает вызов без значения
3427 Объявляет — const TArray<FMovieSceneBinding>& Bindings = MovieScene->GetBindings();
3427 Операция — ;
3428 Объявляет — TArray<FGuid> Guids;
3429 Вызывает Guids.SetNum(Bindings.Num())
3430 Цикл — for (int32 Index = 0; Index < Bindings.Num(); ++Index)
3432   Записывает в Guids[Index] значение Bindings[Index].GetObjectGuid()
3434 Вызывает UE::Sequencer::FCommonAnimationTrackEditor::IsolateLinkedAnimTracks(Sequencer, Guids, bIsolate)
```

<a id="sym-46208"></a>

## FControlRigEditMode::IsControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3438 · function

```
bool FControlRigEditMode::IsControlSelected(const bool bUseShapes) const
```

AST · строки 3438–3478

```
3440 Объявляет — static constexpr uint32 ControlType = static_cast<uint32>(ERigElementType::Control);
3442 Если (bUseShapes)
3444   Перебор — for (const auto& [WeakControlRig, Shapes] : ControlRigShapeActors)
3446     Если (TStrongObjectPtr<UControlRig> ControlRig = WeakControlRig.Pin())
3448       Перебор — for (const AControlRigShapeActor* ShapeActor : Shapes)
3450         Если (ShapeActor && ShapeActor->IsSelected())
3452           Возвращает true
3456       Если (ControlRig && AreRigElementsSelected(ControlType,ControlRig.Get()))
3458         Возвращает true
3463 Иначе
3465   Перебор — for (const TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
3467     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
3469       Если (AreRigElementsSelected(ControlType,ControlRig))
3471         Возвращает true
3477 Возвращает false
```

<a id="sym-46209"></a>

## FControlRigEditMode::CanFrameSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3480 · function

```
bool FControlRigEditMode::CanFrameSelection()
```

AST · строки 3480–3493

```
3482 Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
3484   Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
3486     Если (GetSelectedRigElements(ControlRig).Num() > 0)
3488       Возвращает true
3492 Возвращает false
3492 Операция — ;
```

<a id="sym-46210"></a>

## FControlRigEditMode::ClearSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3495 · function

```
void FControlRigEditMode::ClearSelection()
```

AST · строки 3495–3506

```
3497 Объявляет — const bool bShouldActuallyTransact = !AreEditingControlRigDirectly() && !GIsTransacting;
3498 Объявляет — const FScopedTransaction ScopedTransaction(LOCTEXT("AnimMode_ClearSelectionTransaction", "Clear Selection"), bShouldActuallyTransact);
3500 Вызывает ClearRigElementSelection(FRigElementTypeHelper::ToMask(ERigElementType::All))
3502 Если (GEditor)
3504   Вызывает GEditor->Exec(GetWorld(), TEXT("SELECT NONE"))
```

<a id="sym-46211"></a>

## FControlRigEditMode::FrameSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3508 · function

```
void FControlRigEditMode::FrameSelection()
```

AST · строки 3508–3551

```
3510 Если (IsInLevelEditor())
3512   Объявляет — TArray<AActor*> Actors;
3513   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
3515     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
3517       Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig);
3518       Перебор — for (const FRigElementKey& SelectedKey : SelectedRigElements)
3520         Если (SelectedKey.Type == ERigElementType::Control)
3522           Объявляет — AControlRigShapeActor* ShapeActor = GetControlShapeFromControlName(ControlRig, SelectedKey.Name);
3523           Если (ShapeActor)
3525             Вызывает Actors.Add(ShapeActor)
3532   Если (Actors.Num())
3534     Объявляет — TArray<UPrimitiveComponent*> SelectedComponents;
3535     Вызывает GEditor->MoveViewportCamerasToActor(Actors, SelectedComponents, true)
3538 Иначе
3540   Объявляет — TArray<FRigElementKey> SelectedRigElements;
3541   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
3543     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
3545       Вызывает SelectedRigElements.Append(GetSelectedRigElements(ControlRig))
3549   Вызывает FrameItems(SelectedRigElements)
```

<a id="sym-46212"></a>

## FControlRigEditMode::FrameItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3553 · function

```
void FControlRigEditMode::FrameItems(const TArray<FRigElementKey> & InItems)
```

AST · строки 3553–3589

```
3555 Если (!OnGetRigElementTransformDelegate.IsBound())
3557   Завершает вызов без значения
3560 Если (CurrentViewportClient == nullptr)
3562   Записывает в DeferredItemsToFrame значение InItems
3563   Завершает вызов без значения
3566 Объявляет — FBox Box(ForceInit);
3568 Цикл — for (int32 Index = 0; Index < InItems.Num(); ++Index)
3570   Объявляет — static const float Radius = 20.f;
3571   Если (InItems[Index].Type == ERigElementType::Bone || InItems[Index].Type == ERigElementType::Null)
3573     Объявляет — FTransform Transform = OnGetRigElementTransformDelegate.Execute(InItems[Index], false, true);
3574     Обновляет Box операцией += с Transform.TransformPosition(FVector::OneVector * Radius)
3575     Обновляет Box операцией += с Transform.TransformPosition(FVector::OneVector * -Radius)
3577   Иначе
3577     Если (InItems[Index].Type == ERigElementType::Control)
3579       Объявляет — FTransform Transform = OnGetRigElementTransformDelegate.Execute(InItems[Index], false, true);
3580       Обновляет Box операцией += с Transform.TransformPosition(FVector::OneVector * Radius)
3581       Обновляет Box операцией += с Transform.TransformPosition(FVector::OneVector * -Radius)
3585 Если (Box.IsValid)
3587   Вызывает CurrentViewportClient->FocusViewportOnBox(Box)
```

<a id="sym-46213"></a>

## FControlRigEditMode::GetInteractionType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3591 · function

```
uint8 FControlRigEditMode::GetInteractionType(const FEditorViewportClient * InViewportClient)
```

AST · строки 3591–3618

```
3593 Объявляет — EControlRigInteractionType Result = EControlRigInteractionType::None;
3594 Если (InViewportClient->IsMovingCamera())
3596   Возвращает static_cast<uint8>(Result)
3599 Выбор ветви — switch (InViewportClient->GetWidgetMode())
3601   Ветка UE::Widget::WM_Translate
3602     Вызывает EnumAddFlags(Result, EControlRigInteractionType::Translate)
3603     Выходит из ближайшего цикла или switch — break;
3604   Ветка UE::Widget::WM_TranslateRotateZ
3605     Вызывает EnumAddFlags(Result, EControlRigInteractionType::Translate)
3606     Вызывает EnumAddFlags(Result, EControlRigInteractionType::Rotate)
3607     Выходит из ближайшего цикла или switch — break;
3608   Ветка UE::Widget::WM_Rotate
3609     Вызывает EnumAddFlags(Result, EControlRigInteractionType::Rotate)
3610     Выходит из ближайшего цикла или switch — break;
3611   Ветка UE::Widget::WM_Scale
3612     Вызывает EnumAddFlags(Result, EControlRigInteractionType::Scale)
3613     Выходит из ближайшего цикла или switch — break;
3614   Ветка default
3615     Выходит из ближайшего цикла или switch — break;
3617 Возвращает static_cast<uint8>(Result)
```

<a id="sym-46214"></a>

## FControlRigEditMode::ToggleControlShapeTransformEdit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3620 · function

```
void FControlRigEditMode::ToggleControlShapeTransformEdit()
```

AST · строки 3620–3630

```
3622 Если (bIsChangingControlShapeTransform)
3624   Записывает в bIsChangingControlShapeTransform значение false
3626 Иначе
3626   Если (CanChangeControlShapeTransform())
3628     Записывает в bIsChangingControlShapeTransform значение true
```

<a id="sym-46215"></a>

## FControlRigEditMode::GetAllSelectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3632 · function

```
void FControlRigEditMode::GetAllSelectedControls(TMap<UControlRig *,TArray<FRigElementKey>> & OutSelectedControls) const
```

AST · строки 3632–3648

```
3634 Перебор — for (const TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
3636   Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
3638     Если (const URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
3640       Объявляет — TArray<FRigElementKey> SelectedControls = Hierarchy->GetSelectedKeys(ERigElementType::Control);
3641       Если (SelectedControls.Num() > 0)
3643         Вызывает OutSelectedControls.Add(ControlRig, SelectedControls)
```

<a id="sym-46216"></a>

## FControlRigEditMode::SetAnimLayerPassthroughKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3650 · function

```
void FControlRigEditMode::SetAnimLayerPassthroughKey()
```

AST · строки 3650–3671

```
3652 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
3653 Если (Sequencer)
3655   Если (UAnimLayers* AnimLayers = UAnimLayers::GetAnimLayers(Sequencer))
3657     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetPassthroughKey_Transaction", "Set Passthrough Key"), !GIsTransacting);
3658     Перебор — for (UAnimLayer* AnimLayer : AnimLayers->AnimLayers)
3660       Если (AnimLayer->GetSelectedInList())
3662         Объявляет — int32 Index = AnimLayers->GetAnimLayerIndex(AnimLayer);
3663         Если (Index != INDEX_NONE)
3665           Вызывает AnimLayers->SetPassthroughKey(Sequencer, Index)
```

<a id="sym-46217"></a>

## FControlRigEditMode::SelectAnimLayerWeightChannel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3673 · function

```
void FControlRigEditMode::SelectAnimLayerWeightChannel()
```

AST · строки 3673–3690

```
3675 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
3676 Если (Sequencer)
3678   Если (UAnimLayers* AnimLayers = UAnimLayers::GetAnimLayers(Sequencer))
3680     Объявляет — const bool bClearSelection = !(FSlateApplication::Get().GetModifierKeys().IsShiftDown());
3681     Перебор — for (UAnimLayer* AnimLayer : AnimLayers->AnimLayers)
3683       Если (AnimLayer->GetSelectedInList())
3685         Вызывает AnimLayer->SelectWeightChannel(bClearSelection)
```

<a id="sym-46218"></a>

## FControlRigEditMode::OpenTabMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3692 · function

```
void FControlRigEditMode::OpenTabMenu()
```

AST с фрагментами · строки 3692–3762

```
3694 Объявляет — using namespace UE::ControlRigBlutility;
3696 Если (!SupportUtilityActions())
3698   Возвращает OpenSpacePickerWidget()
3701 Объявляет — auto GetViewportWidget = [ModeTools = GetModeManager()]() -> TWeakPtr<SViewport> { // NOTE: remove ModeTools == &GLevelEditorModeTools() to extend the tab menu in the ControlRig editor as well. if (ModeTools && ModeTools == &GLevelEditorModeTools()) { if (FEditorViewportClient* HoveredVPC = ModeTools->GetHoveredViewportClient()) { const TSharedPtr<SEditorViewport>& EditorViewport = HoveredVPC->GetEditorViewportWidget(); const TSharedPtr<FSceneViewport>& SceneViewport = EditorViewport ? EditorViewport->GetSceneViewport() : nullptr; return SceneViewport ? SceneViewport->GetViewportWidget() : nullptr; } } return nullptr; };
3716 Объявляет — FControlRigUtilityActions Actions;
3717 Объявляет — const TWeakPtr<SViewport>& ViewportWidget = GetViewportWidget();
3718 Если (!ViewportWidget.IsValid() || (Actions = FControlRigUtilityActions::GetControlRigUtilityActions(WorldPtr, RuntimeControlRigs), Actions.UtilityAndRigIndices.IsEmpty())
3721   Возвращает OpenSpacePickerWidget()
3724 Объявляет — constexpr bool bCloseAfterSelection = true;
3725 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
3729 Объявляет — using namespace UE::ControlRigEditor;
3730 Если (const TSharedPtr<SRigSpacePickerMenuEntry> SpacePickerMenuEntry = GetSpacePickerManager().CreateSpacePickerMenuEntry())
3732   Вызывает MenuBuilder.BeginSection("SpacePicker", LOCTEXT("SpacePicker", "Switch Space"))
3733   Вызывает MenuBuilder.AddWidget(SpacePickerMenuEntry.ToSharedRef(), FText::GetEmpty())
3734   Вызывает MenuBuilder.EndSection()
3740 Объявляет — const FBlutilityMenuExtensions::FMenuParams MenuParams({ LOCTEXT("ControlRigMode_Actions", "Control Rig Actions"), LOCTEXT("ControlRigMode_Tooltip", "Control Rig Actions Tooltip"), NAME_None, false});
3746 Объявляет — const FBlutilityMenuExtensions::FObjectActionParams ActionParams({ MoveTemp(Actions.SupportedRigs), MoveTemp(Actions.UtilityAndRigIndices), [](const FProperty*) { return true; } });
3752 Вызывает FBlutilityMenuExtensions::CreateObjectBlutilityActionsMenu(MenuBuilder, MenuParams, ActionParams)
3756 Вызывает FSlateApplication::Get().PushMenu( ViewportWidget.Pin().ToSharedRef(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
```

<a id="sym-46219"></a>

## FControlRigEditMode::OpenTabMenu::__anon88e358930e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3702 · function

```
TWeakPtr<SViewport> FControlRigEditMode::OpenTabMenu::__anon88e358930e02()
```

Лямбда AST · строки 3702–3714

```
3701 Захват лямбды — [ModeTools = GetModeManager()]
3704 Если (ModeTools && ModeTools == &GLevelEditorModeTools())
3706   Если (FEditorViewportClient* HoveredVPC = ModeTools->GetHoveredViewportClient())
3708     Объявляет — const TSharedPtr<SEditorViewport>& EditorViewport = HoveredVPC->GetEditorViewportWidget();
3709     Объявляет — const TSharedPtr<FSceneViewport>& SceneViewport = EditorViewport ? EditorViewport->GetSceneViewport() : nullptr;
3710     Возвращает SceneViewport ? SceneViewport->GetViewportWidget() : nullptr
3713 Возвращает nullptr
```

<a id="sym-46220"></a>

## FControlRigEditMode::OpenTabMenu::__anon88e358930f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3749 · function

```
FControlRigEditMode::OpenTabMenu::__anon88e358930f02(const FProperty*)
```

Лямбда AST · строки 3749–3749

```
3749 Захват лямбды — []
3749 Возвращает true
```

<a id="sym-46221"></a>

## FControlRigEditMode::OpenSpacePickerWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3764 · function

```
void FControlRigEditMode::OpenSpacePickerWidget()
```

AST · строки 3764–3767

```
3766 Вызывает GetSpacePickerManager().SummonSpacePickerAtCursor()
```

<a id="sym-46222"></a>

## FControlRigEditMode::GetSpacePickerManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3769 · function

```
UE::ControlRigEditor::FRigFloatingSpacePickerManager & FControlRigEditMode::GetSpacePickerManager()
```

Границы Ctags · строки 3769–3779

```
3771 Объявляет — using namespace UE::ControlRigEditor;
3773 Если (!FloatingSpacePickerManager)
3775   Записывает в FloatingSpacePickerManager значение MakePimpl<FRigFloatingSpacePickerManager>(*this)
3778 Возвращает *FloatingSpacePickerManager
```

<a id="sym-46223"></a>

## ToggleTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3781 · function

```
void ToggleTool(const FString & InToolName)
```

AST · строки 3781–3801

```
3783 Если (ILevelEditor* LevelEditor = Private::GetLevelEditor())
3785   Объявляет — FString ActiveToolName = LevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->GetActiveToolName(EToolSide::Left);
3787   Если (ActiveToolName == InToolName)
3789     Вызывает LevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->DeactivateTool( EToolSide::Left, EToolShutdownType::Completed )
3793   Иначе
3795     Вызывает LevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->SelectActiveToolType( EToolSide::Left, InToolName )
3798     Вызывает LevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->ActivateTool(EToolSide::Left)
```

<a id="sym-46224"></a>

## FControlRigEditMode::TogglePivotMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3803 · function

```
void FControlRigEditMode::TogglePivotMode()
```

AST · строки 3803–3807

```
3805 Объявляет — FString Tool = TEXT("SequencerPivotTool");
3806 Вызывает ToggleTool(Tool)
```

<a id="sym-46225"></a>

## FControlRigEditMode::ToggleMotionTrails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3809 · function

```
void FControlRigEditMode::ToggleMotionTrails()
```

AST · строки 3809–3817

```
3811 Если (UMotionTrailToolOptions* Settings = GetMutableDefault<UMotionTrailToolOptions>())
3813   Записывает в Settings->bShowTrails значение !Settings->bShowTrails
3814   Объявляет — FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails)));
3815   Вызывает Settings->PostEditChangeProperty(ShowTrailEvent)
```

<a id="sym-46226"></a>

## FControlRigEditMode::GetToggleControlShapeTransformEditHotKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3819 · function

```
FText FControlRigEditMode::GetToggleControlShapeTransformEditHotKey() const
```

AST · строки 3819–3823

```
3821 Объявляет — const FControlRigEditModeCommands& Commands = FControlRigEditModeCommands::Get();
3822 Возвращает Commands.ToggleControlShapeTransformEdit->GetInputText()
```

<a id="sym-46227"></a>

## FControlRigEditMode::ToggleManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3825 · function

```
void FControlRigEditMode::ToggleManipulators()
```

AST · строки 3825–3851

```
3827 Если (!AreEditingControlRigDirectly())
3829   Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> SelectedControls;
3830   Вызывает GetAllSelectedControls(SelectedControls)
3831   Объявляет — TArray<UControlRig*> ControlRigs;
3832   Вызывает SelectedControls.GenerateKeyArray(ControlRigs)
3833   Перебор — for (UControlRig* ControlRig : ControlRigs)
3835     Если (ControlRig)
3837       Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ToggleControlsVisibility", "Toggle Controls Visibility"),!GIsTransacting);
3838       Вызывает ControlRig->Modify()
3839       Вызывает ControlRig->ToggleControlsVisible()
3840       Если (OnControlRigVisibilityChangedDelegate.IsBound())
3842         Вызывает OnControlRigVisibilityChangedDelegate.Broadcast({ControlRig})
3847 Иначе
3849   Вызывает ToggleDisplayControlsEnabled()
```

<a id="sym-46228"></a>

## FControlRigEditMode::ToggleModuleManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3853 · function

```
void FControlRigEditMode::ToggleModuleManipulators()
```

AST · строки 3853–3896

```
3855 Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
3857 Если (!AreEditingControlRigDirectly() && IsDisplayControlsEnabled())
3859   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
3861     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
3863       Если (ControlRig->GetControlsVisible())
3865         Если (UModularRig* ModularRig = Cast<UModularRig>(ControlRig))
3867           Объявляет — TArray<FString> ModuleNames;
3868           Объявляет — TArray<UControlRig*> ChangedRigs;
3869           Объявляет — TArray<FRigElementKey> Selected = GetSelectedRigElements(ControlRig);
3870           Перебор — for (const FRigElementKey& Key : Selected)
3872             Объявляет — const FString ModuleName = ControlRig->GetHierarchy()->GetModuleName(Key);
3873             Вызывает ModuleNames.AddUnique(ModuleName)
3875           Перебор — for (const FString& ModuleName : ModuleNames)
3877             Если (FRigModuleInstance* Module = ModularRig->FindModule(*ModuleName))
3879               Если (UControlRig* Rig = Module->GetRig())
3881                 Вызывает Rig->ToggleControlsVisible()
3882                 Вызывает ChangedRigs.Add(Rig)
3887           Если (OnControlRigVisibilityChangedDelegate.IsBound())
3889             Вызывает OnControlRigVisibilityChangedDelegate.Broadcast(ChangedRigs)
```

<a id="sym-46229"></a>

## FControlRigEditMode::OpenPoseLibraryTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3898 · function

```
void FControlRigEditMode::OpenPoseLibraryTab()
```

AST · строки 3898–3904

```
3900 Если (UsesToolkits() && Toolkit.IsValid())
3902   Вызывает StaticCastSharedPtr<FControlRigEditModeToolkit>(Toolkit)->TryInvokeToolkitUI(FControlRigEditModeToolkit::PoseTabName)
```

<a id="sym-46230"></a>

## FControlRigEditMode::ClosePoseLibraryTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3906 · function

```
void FControlRigEditMode::ClosePoseLibraryTab()
```

AST · строки 3906–3912

```
3908 Если (UsesToolkits() && Toolkit.IsValid())
3910   Вызывает StaticCastSharedPtr<FControlRigEditModeToolkit>(Toolkit)->TryCloseToolkitUI(FControlRigEditModeToolkit::PoseTabName)
```

<a id="sym-46231"></a>

## FControlRigEditMode::ToggleAllManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3914 · function

```
void FControlRigEditMode::ToggleAllManipulators()
```

AST · строки 3914–3938

```
3916 Вызывает ToggleDisplayControlsEnabled()
3919 Если (!AreEditingControlRigDirectly() && IsDisplayControlsEnabled())
3922   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
3924     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
3926       Вызывает ControlRig->SetControlsVisible(true)
3927       Если (UModularRig* ModularRig = Cast<UModularRig>(ControlRig))
3929         Вызывает ModularRig->ForEachModule([](FRigModuleInstance* Module) { Module->GetRig()->SetControlsVisible(true); return true; })
```

<a id="sym-46232"></a>

## FControlRigEditMode::ToggleAllManipulators::__anon88e358931002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3930 · function

```
FControlRigEditMode::ToggleAllManipulators::__anon88e358931002(FRigModuleInstance* Module)
```

Лямбда AST · строки 3930–3933

```
3929 Захват лямбды — []
3931 Вызывает Module->GetRig()->SetControlsVisible(true)
3932 Возвращает true
```

<a id="sym-46233"></a>

## FControlRigEditMode::IsDisplayControlsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3940 · function

```
bool FControlRigEditMode::IsDisplayControlsEnabled() const
```

AST · строки 3940–3943

```
3942 Возвращает !GetDefault<UControlRigEditModeSettings>()->bHideControlShapes
```

<a id="sym-46234"></a>

## FControlRigEditMode::ToggleDisplayControlsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3945 · function

```
void FControlRigEditMode::ToggleDisplayControlsEnabled()
```

AST · строки 3945–3950

```
3947 Объявляет — UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>();
3948 Записывает в Settings->bHideControlShapes значение !Settings->bHideControlShapes
3949 Вызывает Settings->SaveConfig()
```

<a id="sym-46235"></a>

## FControlRigEditMode::IsControlsAsOverlayEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3952 · function

```
bool FControlRigEditMode::IsControlsAsOverlayEnabled() const
```

AST · строки 3952–3955

```
3954 Возвращает GetDefault<UControlRigEditModeSettings>()->bShowControlsAsOverlay
```

<a id="sym-46236"></a>

## FControlRigEditMode::ToggleControlsAsOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3957 · function

```
void FControlRigEditMode::ToggleControlsAsOverlay()
```

AST · строки 3957–3962

```
3959 Объявляет — UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>();
3960 Записывает в Settings->bShowControlsAsOverlay значение !Settings->bShowControlsAsOverlay
3961 Вызывает Settings->SaveConfig()
```

<a id="sym-46237"></a>

## FControlRigEditMode::IsDisplayNullsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3964 · function

```
bool FControlRigEditMode::IsDisplayNullsEnabled() const
```

AST · строки 3964–3967

```
3966 Возвращает GetDefault<UControlRigEditModeSettings>()->bDisplayNulls
```

<a id="sym-46238"></a>

## FControlRigEditMode::ToggleDisplayNulls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3969 · function

```
void FControlRigEditMode::ToggleDisplayNulls()
```

AST · строки 3969–3974

```
3971 Объявляет — UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>();
3972 Записывает в Settings->bDisplayNulls значение !Settings->bDisplayNulls
3973 Вызывает Settings->SaveConfig()
```

<a id="sym-46239"></a>

## FControlRigEditMode::IsDisplaySocketsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3976 · function

```
bool FControlRigEditMode::IsDisplaySocketsEnabled() const
```

AST · строки 3976–3979

```
3978 Возвращает GetDefault<UControlRigEditModeSettings>()->bDisplaySockets
```

<a id="sym-46240"></a>

## FControlRigEditMode::ToggleDisplaySockets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3981 · function

```
void FControlRigEditMode::ToggleDisplaySockets()
```

AST · строки 3981–3986

```
3983 Объявляет — UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>();
3984 Записывает в Settings->bDisplaySockets значение !Settings->bDisplaySockets
3985 Вызывает Settings->SaveConfig()
```

<a id="sym-46241"></a>

## FControlRigEditMode::IsDisplayAxesOnSelectionEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3988 · function

```
bool FControlRigEditMode::IsDisplayAxesOnSelectionEnabled() const
```

AST · строки 3988–3991

```
3990 Возвращает GetDefault<UControlRigEditModeSettings>()->bDisplayAxesOnSelection
```

<a id="sym-46242"></a>

## FControlRigEditMode::ToggleDisplayAxesOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 3993 · function

```
void FControlRigEditMode::ToggleDisplayAxesOnSelection()
```

AST · строки 3993–3998

```
3995 Объявляет — UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>();
3996 Записывает в Settings->bDisplayAxesOnSelection значение !Settings->bDisplayAxesOnSelection
3997 Вызывает Settings->SaveConfig()
```

<a id="sym-46243"></a>

## FControlRigEditMode::GetAxesOnSelectionScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4000 · function

```
float FControlRigEditMode::GetAxesOnSelectionScale() const
```

AST · строки 4000–4003

```
4002 Возвращает GetDefault<UControlRigEditModeSettings>()->AxisScale
```

<a id="sym-46244"></a>

## FControlRigEditMode::AreControlsVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4005 · function

```
bool FControlRigEditMode::AreControlsVisible() const
```

AST · строки 4005–4027

```
4007 Если (!AreEditingControlRigDirectly())
4009   Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> SelectedControls;
4010   Вызывает GetAllSelectedControls(SelectedControls)
4011   Объявляет — TArray<UControlRig*> ControlRigs;
4012   Вызывает SelectedControls.GenerateKeyArray(ControlRigs)
4013   Перебор — for (UControlRig* ControlRig : ControlRigs)
4015     Если (ControlRig)
4017       Если (!ControlRig->bControlsVisible)
4019         Возвращает false
4023   Возвращает true
4026 Возвращает IsDisplayControlsEnabled()
```

<a id="sym-46245"></a>

## FControlRigEditMode::GetRigElementsForSettingTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4029 · function

```
TArray<FRigElementKey> FControlRigEditMode::GetRigElementsForSettingTransforms(UControlRig * ControlRig,bool bSelectionOnly,bool bIncludeChannels)
```

AST · строки 4029–4077

```
4031 Объявляет — TArray<FRigElementKey> RigElements;
4032 Если (bSelectionOnly)
4034   Записывает в RigElements значение GetSelectedRigElements(ControlRig)
4035   Если (ControlRig->IsAdditive())
4038     Записывает в RigElements значение RigElements.FilterByPredicate([ControlRig](const FRigElementKey& Key) { if (FRigControlElement* Element = ControlRig->FindControl(Key.Name)) { return Element->CanTreatAsAdditive(); } return true; })
4048 Иначе
4050   Объявляет — TArray<FRigBaseElement*> Elements = ControlRig->GetHierarchy()->GetElementsOfType<FRigBaseElement>(true);
4051   Перебор — for (const FRigBaseElement* Element : Elements)
4054     Если (const FRigControlElement* Control = Cast<FRigControlElement>(Element))
4056       Если (ControlRig->IsAdditive() && !Control->CanTreatAsAdditive())
4058         Переходит к следующей итерации — continue;
4061     Вызывает RigElements.Add(Element->GetKey())
4065 Если (bIncludeChannels == false)
4067   Записывает в RigElements значение RigElements.FilterByPredicate([ControlRig](const FRigElementKey& Key) { if (FRigControlElement* Element = ControlRig->FindControl(Key.Name)) { return Element->IsAnimationChannel() == false; } return true; })
4076 Возвращает RigElements
```

<a id="sym-46246"></a>

## FControlRigEditMode::GetRigElementsForSettingTransforms::__anon88e358931102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4039 · function

```
FControlRigEditMode::GetRigElementsForSettingTransforms::__anon88e358931102(const FRigElementKey& Key)
```

Лямбда AST · строки 4039–4045

```
4038 Захват лямбды — [ControlRig]
4040 Если (FRigControlElement* Element = ControlRig->FindControl(Key.Name))
4042   Возвращает Element->CanTreatAsAdditive()
4044 Возвращает true
```

<a id="sym-46247"></a>

## FControlRigEditMode::GetRigElementsForSettingTransforms::__anon88e358931202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4068 · function

```
FControlRigEditMode::GetRigElementsForSettingTransforms::__anon88e358931202(const FRigElementKey& Key)
```

Лямбда AST · строки 4068–4074

```
4067 Захват лямбды — [ControlRig]
4069 Если (FRigControlElement* Element = ControlRig->FindControl(Key.Name))
4071   Возвращает Element->IsAnimationChannel() == false
4073 Возвращает true
```

<a id="sym-46248"></a>

## FControlRigEditMode::ZeroTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4079 · function

```
void FControlRigEditMode::ZeroTransforms(bool bSelectionOnly,bool bIncludeChannels,UControlRig * InControlRig)
```

AST · строки 4079–4105

```
4082 Объявляет — TArray<UControlRig*> ControlRigs;
4083 Если (InControlRig)
4085   Записывает в ControlRigs значение {InControlRig}
4087 Иначе
4089   Записывает в ControlRigs значение GetControlRigsBasedOnSelection(bSelectionOnly)
4092 Если (ControlRigs.Num() == 0)
4094   Завершает вызов без значения
4097 Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyZeroTransforms", "Zero Transforms"));
4098 Объявляет — FRigControlModifiedContext Context;
4099 Записывает в Context.SetKey значение EControlRigSetKey::DoNotCare
4101 Перебор — for (UControlRig* ControlRig : ControlRigs)
4103   Вызывает ZeroTransforms(ControlRig, Context, bSelectionOnly, bIncludeChannels)
```

<a id="sym-46249"></a>

## FControlRigEditMode::ZeroTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4107 · function

```
void FControlRigEditMode::ZeroTransforms(UControlRig * ControlRig,const FRigControlModifiedContext & Context,bool bSelectionOnly,bool bIncludeChannels)
```

AST · строки 4107–4308

```
4109 Объявляет — TArray<FRigElementKey> ControlsToReset;
4110 Объявляет — TArray<FRigElementKey> ControlsInteracting;
4111 Объявляет — TArray<FRigElementKey> TransformElementsToReset;
4113 Объявляет — TArray<FRigElementKey> SelectedRigElements = FControlRigEditMode::GetRigElementsForSettingTransforms(ControlRig, bSelectionOnly, bIncludeChannels);
4114 Если (bSelectionOnly)
4116   Записывает в ControlsToReset значение SelectedRigElements
4117   Записывает в ControlsInteracting значение SelectedRigElements
4118   Записывает в TransformElementsToReset значение SelectedRigElements
4120 Иначе
4122   Записывает в TransformElementsToReset значение SelectedRigElements
4123   Объявляет — TArray<FRigControlElement*> Controls;
4124   Вызывает ControlRig->GetControlsInOrder(Controls)
4125   Вызывает ControlsToReset.SetNum(0)
4126   Вызывает ControlsInteracting.SetNum(0)
4127   Перебор — for (const FRigControlElement* Control : Controls)
4130     Если (ControlRig->IsAdditive() && Control->Settings.ControlType == ERigControlType::Bool)
4132       Переходит к следующей итерации — continue;
4134     Если (bIncludeChannels == false && Control->IsAnimationChannel())
4136       Переходит к следующей итерации — continue;
4138     Вызывает ControlsToReset.Add(Control->GetKey())
4139     Если (Control->Settings.AnimationType == ERigControlAnimationType::AnimationControl || Control->IsAnimationChannel())
4142       Вызывает ControlsInteracting.Add(Control->GetKey())
4146 Объявляет — bool bHasNonDefaultParent = false;
4147 Объявляет — TMap<FRigElementKey, FRigElementKey> Parents;
4148 Перебор — for (const FRigElementKey& Key : TransformElementsToReset)
4150   Объявляет — FRigElementKey SpaceKey = ControlRig->GetHierarchy()->GetActiveParent(Key);
4151   Вызывает Parents.Add(Key, SpaceKey)
4152   Если (!bHasNonDefaultParent && SpaceKey != ControlRig->GetHierarchy()->GetDefaultParentKey())
4154     Записывает в bHasNonDefaultParent значение true
4158 Объявляет — FControlRigInteractionScope InteractionScope(ControlRig, ControlsInteracting);
4159 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
4161 Перебор — for (const FRigElementKey& ElementToReset : TransformElementsToReset)
4163   Объявляет — FRigControlElement* ControlElement = nullptr;
4164   Если (ElementToReset.Type == ERigElementType::Control)
4166     Записывает в ControlElement значение ControlRig->FindControl(ElementToReset.Name)
4167     Если (ControlElement->Settings.bIsTransientControl)
4169       Если (UControlRig::GetNodeNameFromTransientControl(ControlElement->GetKey()).IsEmpty())
4171         Записывает в ControlElement значение nullptr
4176   Объявляет — const FTransform InitialLocalTransform = ControlRig->GetInitialLocalTransform(ElementToReset);
4177   Вызывает ControlRig->Modify()
4178   Если (bHasNonDefaultParent == true)
4180     Вызывает Hierarchy->SwitchToDefaultParent(ElementToReset)
4182   Если (ControlElement)
4184     Объявляет — const FVector InitialAngles = Hierarchy->GetControlPreferredEulerAngles(ControlElement, ControlElement->Settings.PreferredRotationOrder, true);
4185     Вызывает Hierarchy->SetControlPreferredEulerAngles(ControlElement, InitialAngles, ControlElement->Settings.PreferredRotationOrder)
4186     Вызывает ControlRig->SetControlLocalTransform(ElementToReset.Name, InitialLocalTransform, true, Context, true, true)
4188     Вызывает NotifyDrivenControls(ControlRig, ElementToReset, Context)
4190     Если (bHasNonDefaultParent == false)
4192       Вызывает ControlRig->ControlModified().Broadcast(ControlRig, ControlElement, EControlRigSetKey::DoNotCare)
4195   Иначе
4197     Вызывает Hierarchy->SetLocalTransform(ElementToReset, InitialLocalTransform, false, true, true)
4201   Объявляет — FControlRigAssetStrongReference AssetReference = ControlRig->GetAssetReference();
4202   Если (FControlRigAssetInterfacePtr Asset = AssetReference.GetEditorAsset())
4204     Если (Asset->GetDebuggedControlRig() == ControlRig)
4206       Вызывает Asset->GetHierarchy()->SetLocalTransform(ElementToReset, InitialLocalTransform)
4211 Если (bHasNonDefaultParent == true)
4213   Вызывает EvaluateRig(ControlRig)
4216   Объявляет — TMap<FRigElementKey, FTransform> GlobalTransforms;
4217   Перебор — for (const FRigElementKey& ElementToReset : TransformElementsToReset)
4219     Если (ElementToReset.IsTypeOf(ERigElementType::Control))
4221       Объявляет — FRigControlElement* ControlElement = ControlRig->FindControl(ElementToReset.Name);
4222       Если (ControlElement && !ControlElement->Settings.bIsTransientControl)
4224         Объявляет — FTransform GlobalTransform = Hierarchy->GetGlobalTransform(ElementToReset);
4225         Вызывает GlobalTransforms.Emplace(ElementToReset, GlobalTransform)
4227       Вызывает NotifyDrivenControls(ControlRig, ElementToReset,Context)
4229     Иначе
4231       Объявляет — FTransform GlobalTransform = Hierarchy->GetGlobalTransform(ElementToReset);
4232       Вызывает GlobalTransforms.Add(ElementToReset, GlobalTransform)
4236   Перебор — for (const FRigElementKey& ElementToReset : TransformElementsToReset)
4238     Если (const FRigElementKey* SpaceKey = Parents.Find(ElementToReset))
4240       Если (ElementToReset.IsTypeOf(ERigElementType::Control))
4242         Объявляет — FRigControlElement* ControlElement = ControlRig->FindControl(ElementToReset.Name);
4243         Если (ControlElement && !ControlElement->Settings.bIsTransientControl)
4245           Вызывает Hierarchy->SwitchToParent(ElementToReset, *SpaceKey)
4248       Иначе
4250         Вызывает Hierarchy->SwitchToParent(ElementToReset, *SpaceKey)
4256   Объявляет — const FRigControlModifiedContext DefaultContext;
4257   Объявляет — constexpr bool bNotify = true, bSetupUndo = true, bNoPython = false, bFixEuler = true;
4259   Цикл — for (int32 SetHack = 0; SetHack < 2; ++SetHack)
4261     Объявляет — const TGuardValue<bool> GuardEvaluationType(ControlRig->bEvaluationTriggeredFromInteraction, true);
4262     Вызывает ControlRig->Evaluate_AnyThread()
4263     Перебор — for (const FRigElementKey& ElementToReset : TransformElementsToReset)
4265       Если (const FTransform* GlobalTransform = GlobalTransforms.Find(ElementToReset))
4267         Если (ElementToReset.IsTypeOf(ERigElementType::Control))
4269           Объявляет — FRigControlElement* ControlElement = ControlRig->FindControl(ElementToReset.Name);
4270           Если (ControlElement && !ControlElement->Settings.bIsTransientControl)
4272             Вызывает ControlRig->SetControlGlobalTransform(ElementToReset.Name, *GlobalTransform, bNotify, DefaultContext, bSetupUndo, bNoPython, bFixEuler)
4273             Вызывает ControlRig->Evaluate_AnyThread()
4274             Вызывает NotifyDrivenControls(ControlRig, ElementToReset, Context)
4277         Иначе
4279           Вызывает Hierarchy->SetGlobalTransform(ElementToReset, *GlobalTransform, false, true, bSetupUndo)
4286   Перебор — for (const FRigElementKey& ControlToReset : ControlsToReset)
4288     Объявляет — FRigControlElement* ControlElement = ControlRig->FindControl(ControlToReset.Name);
4289     Если (ControlElement && !ControlElement->Settings.bIsTransientControl)
4291       Вызывает ControlRig->ControlModified().Broadcast(ControlRig, ControlElement, EControlRigSetKey::DoNotCare)
4295 Иначе
4298   Объявляет — TArray<FName> NewEventQueue = {FRigUnit_InteractionExecution::EventName};
4299   Вызывает NewEventQueue.Append(ControlRig->EventQueue)
4300   Объявляет — TGuardValue<TArray<FName>> EventGuard(ControlRig->EventQueue, NewEventQueue);
4301   Объявляет — const TGuardValue<bool> GuardEvaluationType(ControlRig->bEvaluationTriggeredFromInteraction, true);
4302   Вызывает ControlRig->Evaluate_AnyThread()
4303   Перебор — for (const FRigElementKey& ControlToReset : ControlsToReset)
4305     Вызывает NotifyDrivenControls(ControlRig, ControlToReset, Context)
```

<a id="sym-46250"></a>

## FControlRigEditMode::GetControlRigsBasedOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4310 · function

```
TArray<UControlRig * > FControlRigEditMode::GetControlRigsBasedOnSelection(bool bSelectionOnly) const
```

AST · строки 4310–4331

```
4312 Объявляет — TArray<UControlRig*> SelectedControlRigs;
4313 Объявляет — TArray<UControlRig*> AllControlRigs;
4314 Перебор — for (const TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
4316   Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
4318     Если (ControlRig->CurrentControlSelection().Num() > 0)
4320       Вызывает SelectedControlRigs.Add(ControlRig)
4322     Вызывает AllControlRigs.Add(ControlRig)
4326 Если (SelectedControlRigs.Num() > 0 || bSelectionOnly)
4328   Возвращает SelectedControlRigs
4330 Возвращает AllControlRigs
```

<a id="sym-46251"></a>

## FControlRigEditMode::InvertInputPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4333 · function

```
void FControlRigEditMode::InvertInputPose(bool bSelectionOnly,bool bIncludeChannels)
```

AST · строки 4333–4349

```
4336 Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsBasedOnSelection(bSelectionOnly);
4337 Если (ControlRigs.Num() == 0)
4339   Завершает вызов без значения
4342 Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyInvertTransformsToRestPose", "Invert Transforms to Rest Pose"));
4343 Объявляет — FRigControlModifiedContext Context;
4344 Записывает в Context.SetKey значение EControlRigSetKey::DoNotCare
4345 Перебор — for (UControlRig* ControlRig : ControlRigs)
4347   Вызывает InvertInputPose(ControlRig, Context, bSelectionOnly, bIncludeChannels)
```

<a id="sym-46252"></a>

## FControlRigEditMode::InvertInputPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4351 · function

```
void FControlRigEditMode::InvertInputPose(UControlRig * ControlRig,const FRigControlModifiedContext & Context,bool bSelectionOnly,bool bIncludeChannels)
```

AST · строки 4351–4372

```
4353 Если (!ControlRig->IsAdditive())
4355   Вызывает ZeroTransforms(ControlRig, Context, bSelectionOnly, bIncludeChannels)
4356   Завершает вызов без значения
4359 Объявляет — TArray<FRigElementKey> SelectedRigElements;
4360 Если (bSelectionOnly)
4362   Записывает в SelectedRigElements значение FControlRigEditMode::GetRigElementsForSettingTransforms(ControlRig, bSelectionOnly, bIncludeChannels)
4365 Объявляет — const TArray<FRigControlElement*> ModifiedElements = ControlRig->InvertInputPose(SelectedRigElements, Context.SetKey);
4366 Вызывает EvaluateRig(ControlRig)
4368 Перебор — for (FRigControlElement* ControlElement : ModifiedElements)
4370   Вызывает ControlRig->ControlModified().Broadcast(ControlRig, ControlElement, Context.SetKey)
```

<a id="sym-46253"></a>

## FControlRigEditMode::MouseMove

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4374 · function

```
bool FControlRigEditMode::MouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InX,int32 InY)
```

AST · строки 4374–4441

```
4377 Если (!MouseMoveCache.Update(InViewport, InX, InY))
4379   Возвращает false
4383 Объявляет — auto HasAnyHoverableShapeActor = [this, InViewportClient]() { if (RecreateControlShapesRequired != ERecreateControlRigShape::RecreateNone) { return false; } if (!InteractionScopes.IsEmpty()) { return false; } if (!InViewportClient || InViewportClient->IsInGameView()) { return false; } if (bSequencerPlaying) { return false; } for (auto&[ControlRig, ShapeActors]: ControlRigShapeActors) { for (const AControlRigShapeActor* ShapeActor : ShapeActors) { if (ShapeActor && ShapeActor->IsSelectable() && !ShapeActor->IsTemporarilyHiddenInEditor()) { return true; } } } return false; };
4418 Если (HasAnyHoverableShapeActor())
4420   Объявляет — HHitProxy* const HitProxy = InViewport->GetHitProxy(InX, InY);
4421   Объявляет — const HActor* ActorHitProxy = HitProxyCast<HActor>(HitProxy);
4422   Объявляет — const AControlRigShapeActor* HitShape = ActorHitProxy && ActorHitProxy->Actor ? Cast<AControlRigShapeActor>(ActorHitProxy->Actor) : nullptr;
4423   Объявляет — auto IsHovered = [HitShape](const AControlRigShapeActor* InShapeActor) { return HitShape ? InShapeActor == HitShape : false; };
4428   Перебор — for (const auto& [ControlRig, Shapes] : ControlRigShapeActors)
4430     Перебор — for (AControlRigShapeActor* ShapeActor : Shapes)
4432       Если (ShapeActor)
4434         Вызывает ShapeActor->SetHovered(ShapeActor->IsSelected() ? true : IsHovered(ShapeActor))
4440 Возвращает false
```

<a id="sym-46254"></a>

## FControlRigEditMode::MouseMove::__anon88e358931302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4384 · function

```
FControlRigEditMode::MouseMove::__anon88e358931302()
```

Лямбда AST · строки 4384–4416

```
4383 Захват лямбды — [this, InViewportClient]
4385 Если (RecreateControlShapesRequired != ERecreateControlRigShape::RecreateNone)
4387   Возвращает false
4390 Если (!InteractionScopes.IsEmpty())
4392   Возвращает false
4395 Если (!InViewportClient || InViewportClient->IsInGameView())
4397   Возвращает false
4400 Если (bSequencerPlaying)
4402   Возвращает false
4405 Перебор — for (auto&[ControlRig, ShapeActors]: ControlRigShapeActors)
4407   Перебор — for (const AControlRigShapeActor* ShapeActor : ShapeActors)
4409     Если (ShapeActor && ShapeActor->IsSelectable() && !ShapeActor->IsTemporarilyHiddenInEditor())
4411       Возвращает true
4415 Возвращает false
```

<a id="sym-46255"></a>

## FControlRigEditMode::MouseMove::__anon88e358931402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4424 · function

```
FControlRigEditMode::MouseMove::__anon88e358931402(const AControlRigShapeActor* InShapeActor)
```

Лямбда AST · строки 4424–4426

```
4423 Захват лямбды — [HitShape]
4425 Возвращает HitShape ? InShapeActor == HitShape : false
```

<a id="sym-46256"></a>

## FControlRigEditMode::MouseEnter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4443 · function

```
bool FControlRigEditMode::MouseEnter(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InX,int32 InY)
```

AST · строки 4443–4463

```
4445 Если (PendingFocus.IsEnabled() && InViewportClient)
4447   Объявляет — const FEditorModeTools* ModeTools = GetModeManager();
4448   Если (ModeTools && ModeTools == &GLevelEditorModeTools())
4450     Объявляет — FEditorViewportClient* HoveredVPC = ModeTools->GetHoveredViewportClient();
4451     Если (HoveredVPC == InViewportClient)
4453       Объявляет — const TWeakPtr<SViewport> ViewportWidget = InViewportClient->GetEditorViewportWidget()->GetSceneViewport()->GetViewportWidget();
4454       Если (ViewportWidget.IsValid())
4456         Вызывает PendingFocus.SetPendingFocusIfNeeded(ViewportWidget.Pin()->GetContent())
4462 Возвращает IPersonaEditMode::MouseEnter(InViewportClient, InViewport, InX, InY)
```

<a id="sym-46257"></a>

## FControlRigEditMode::MouseLeave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4465 · function

```
bool FControlRigEditMode::MouseLeave(FEditorViewportClient *,FViewport *)
```

AST · строки 4465–4478

```
4467 Вызывает PendingFocus.ResetPendingFocus()
4469 Перебор — for (auto& ShapeActors : ControlRigShapeActors)
4471   Перебор — for (AControlRigShapeActor* ShapeActor : ShapeActors.Value)
4473     Вызывает ShapeActor->SetHovered(ShapeActor->IsSelected())
4477 Возвращает false
```

<a id="sym-46258"></a>

## FControlRigEditMode::RegisterPendingFocusMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4480 · function

```
void FControlRigEditMode::RegisterPendingFocusMode()
```

AST · строки 4480–4506

```
4482 Если (!IsInLevelEditor())
4484   Завершает вызов без значения
4487 Объявляет — static IConsoleVariable* UseFocusMode = Private::GetFocusModeVariable();
4488 Если (ensure(UseFocusMode))
4490   Объявляет — auto OnFocusModeChanged = [this](IConsoleVariable*) { PendingFocus.Enable(Private::bFocusMode); if (WeakSequencer.IsValid()) { TSharedPtr<ISequencer> PreviousSequencer = WeakSequencer.Pin(); PreviousSequencer->GetSequencerWidgetInterface().EnablePendingFocusOnHovering(Private::bFocusMode); } };
4499   Если (!PendingFocusHandle.IsValid())
4501     Записывает в PendingFocusHandle значение UseFocusMode->OnChangedDelegate().AddLambda(OnFocusModeChanged)
4503   Вызывает OnFocusModeChanged(UseFocusMode)
4504   Вызывает UseFocusMode->ClearFlags(ECVF_SetByDeviceProfile)
```

<a id="sym-46259"></a>

## FControlRigEditMode::RegisterPendingFocusMode::__anon88e358931502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4491 · function

```
FControlRigEditMode::RegisterPendingFocusMode::__anon88e358931502(IConsoleVariable*)
```

Лямбда AST · строки 4491–4498

```
4490 Захват лямбды — [this]
4492 Вызывает PendingFocus.Enable(Private::bFocusMode)
4493 Если (WeakSequencer.IsValid())
4495   Объявляет — TSharedPtr<ISequencer> PreviousSequencer = WeakSequencer.Pin();
4496   Вызывает PreviousSequencer->GetSequencerWidgetInterface().EnablePendingFocusOnHovering(Private::bFocusMode)
```

<a id="sym-46260"></a>

## FControlRigEditMode::UnregisterPendingFocusMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4508 · function

```
void FControlRigEditMode::UnregisterPendingFocusMode()
```

AST · строки 4508–4527

```
4510 Объявляет — constexpr bool bDisable = false;
4511 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
4513   Вызывает Sequencer->GetSequencerWidgetInterface().EnablePendingFocusOnHovering(bDisable)
4516 Вызывает PendingFocus.Enable(bDisable)
4518 Если (PendingFocusHandle.IsValid())
4520   Объявляет — static IConsoleVariable* UseFocusMode = Private::GetFocusModeVariable();
4521   Если (ensure(UseFocusMode))
4523     Вызывает UseFocusMode->OnChangedDelegate().Remove(PendingFocusHandle)
4525   Вызывает PendingFocusHandle.Reset()
```

<a id="sym-46261"></a>

## FControlRigEditMode::SetSequencerDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4529 · function

```
void FControlRigEditMode::SetSequencerDelegates(const TWeakPtr<ISequencer> & InWeakSequencer)
```

AST · строки 4529–4556

```
4531 Если (ensure(InWeakSequencer == WeakSequencer))
4533   Если (WeakSequencer.IsValid())
4535     Вызывает DetailKeyFrameCache->SetDelegates(WeakSequencer, this)
4537     Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
4539       Объявляет — auto AddSequencerStatusBinding = [this](TMulticastDelegate<void()>& InDelegate) { if (!InDelegate.IsBoundToObject(this)) { InDelegate.AddRaw(this, &FControlRigEditMode::UpdateSequencerStatus); } };
4547       Вызывает AddSequencerStatusBinding(Sequencer->OnPlayEvent())
4548       Вызывает AddSequencerStatusBinding(Sequencer->OnStopEvent())
4550       Вызывает AddSequencerStatusBinding(Sequencer->OnGlobalTimeChanged())
4551       Вызывает AddSequencerStatusBinding(Sequencer->OnEndScrubbingEvent())
4555 Вызывает UpdateSequencerStatus()
```

<a id="sym-46262"></a>

## FControlRigEditMode::SetSequencerDelegates::__anon88e358931602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4540 · function

```
FControlRigEditMode::SetSequencerDelegates::__anon88e358931602(TMulticastDelegate<void()>& InDelegate)
```

Лямбда AST · строки 4540–4545

```
4539 Захват лямбды — [this]
4541 Если (!InDelegate.IsBoundToObject(this))
4543   Вызывает InDelegate.AddRaw(this, &FControlRigEditMode::UpdateSequencerStatus)
```

<a id="sym-46263"></a>

## FControlRigEditMode::UnsetSequencerDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4558 · function

```
void FControlRigEditMode::UnsetSequencerDelegates() const
```

AST · строки 4558–4569

```
4560 Вызывает DetailKeyFrameCache->UnsetDelegates()
4562 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
4564   Вызывает Sequencer->OnPlayEvent().RemoveAll(this)
4565   Вызывает Sequencer->OnStopEvent().RemoveAll(this)
4566   Вызывает Sequencer->OnGlobalTimeChanged().RemoveAll(this)
4567   Вызывает Sequencer->OnEndScrubbingEvent().RemoveAll(this)
```

<a id="sym-46264"></a>

## FControlRigEditMode::UpdateSequencerStatus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4571 · function

```
void FControlRigEditMode::UpdateSequencerStatus()
```

AST · строки 4571–4604

```
4573 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr;
4574 Объявляет — const bool bIsSequencerPlaying = Sequencer.IsValid() && Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing;
4576 Если (bIsSequencerPlaying != bSequencerPlaying)
4578   Записывает в bSequencerPlaying значение bIsSequencerPlaying
4581   Объявляет — const bool bDeferAutokeyOnMouseRelease = !bSequencerPlaying && IsInLevelEditor();
4584   Объявляет — const bool HasPendingKeyframes = Keyframer.IsEnabled() && !bDeferAutokeyOnMouseRelease && !InteractionScopes.IsEmpty();
4585   Если (HasPendingKeyframes)
4587     Если (FEditorModeTools* ModeTools = GetModeManager())
4589       Объявляет — const FControlRigInteractionTransformContext TransformContext(ModeTools->GetWidgetMode());
4590       Перебор — for (const auto& [ControlRig, InteractionScope] : InteractionScopes)
4592         Если (InteractionScope)
4594           Вызывает Keyframer.Apply(*InteractionScope, TransformContext)
4597       Вызывает Keyframer.Finalize(ModeTools->GetWorld())
4602   Вызывает Keyframer.Enable(bDeferAutokeyOnMouseRelease)
```

<a id="sym-46265"></a>

## FControlRigEditMode::CheckMovieSceneSig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4606 · function

```
bool FControlRigEditMode::CheckMovieSceneSig()
```

AST · строки 4606–4656

```
4608 Объявляет — bool bSomethingChanged = false;
4609 Если (WeakSequencer.IsValid())
4611   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
4612   Если (Sequencer->GetFocusedMovieSceneSequence() && Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene())
4614     Объявляет — FGuid CurrentMovieSceneSig = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetSignature();
4615     Если (LastMovieSceneSig != CurrentMovieSceneSig)
4617       Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(Sequencer->GetFocusedMovieSceneSequence()))
4619         Объявляет — TArray<TWeakObjectPtr<UControlRig>> CurrentControlRigs;
4620         Объявляет — TArray<FControlRigSequencerBindingProxy> Proxies = UControlRigSequencerEditorLibrary::GetControlRigs(LevelSequence);
4621         Перебор — for (FControlRigSequencerBindingProxy& Proxy : Proxies)
4623           Если (UControlRig* ControlRig = Proxy.ControlRig.Get())
4625             Вызывает CurrentControlRigs.Add(ControlRig)
4626             Если (RuntimeControlRigs.Contains(ControlRig) == false)
4628               Вызывает AddControlRigInternal(ControlRig)
4629               Записывает в bSomethingChanged значение true
4633         Объявляет — TArray<TWeakObjectPtr<UControlRig>> ControlRigsToRemove;
4634         Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
4636           Если (CurrentControlRigs.Contains(RuntimeRigPtr) == false)
4638             Вызывает ControlRigsToRemove.Add(RuntimeRigPtr)
4641         Перебор — for (TWeakObjectPtr<UControlRig>& OldRuntimeRigPtr : ControlRigsToRemove)
4643           Вызывает RemoveControlRig(OldRuntimeRigPtr.Get())
4646       Записывает в LastMovieSceneSig значение CurrentMovieSceneSig
4647       Если (bSomethingChanged)
4649         Вызывает SetObjects_Internal()
4651       Вызывает DetailKeyFrameCache->ResetCachedData()
4655 Возвращает bSomethingChanged
```

<a id="sym-46266"></a>

## FControlRigEditMode::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4658 · function

```
void FControlRigEditMode::PostUndo()
```

AST · строки 4658–4737

```
4660 Объявляет — bool bInvalidateViewport = false;
4661 Если (WeakSequencer.IsValid())
4663   Объявляет — bool bHaveInvalidControlRig = false;
4664   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
4666     Если (RuntimeRigPtr.IsValid() == false)
4668       Записывает в bHaveInvalidControlRig значение bInvalidateViewport = true
4669       Выходит из ближайшего цикла или switch — break;
4673   Если (bHaveInvalidControlRig == true)
4675     Объявляет — TArray<TWeakObjectPtr<UControlRig>> PreviousRuntimeRigs = RuntimeControlRigs;
4676     Цикл — for (int32 PreviousRuntimeRigIndex = 0; PreviousRuntimeRigIndex < PreviousRuntimeRigs.Num(); PreviousRuntimeRigIndex++)
4678       Если (PreviousRuntimeRigs[PreviousRuntimeRigIndex].IsValid())
4680         Вызывает RemoveControlRig(PreviousRuntimeRigs[PreviousRuntimeRigIndex].Get())
4683     Вызывает RuntimeControlRigs.Reset()
4684     Вызывает DestroyShapesActors(nullptr)
4685     Вызывает DelegateHelpers.Reset()
4686     Вызывает RuntimeControlRigs.Reset()
4688   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
4689   Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(Sequencer->GetFocusedMovieSceneSequence()))
4691     Объявляет — bool bSomethingAdded = false;
4692     Объявляет — TArray<FControlRigSequencerBindingProxy> Proxies = UControlRigSequencerEditorLibrary::GetControlRigs(LevelSequence);
4693     Перебор — for (FControlRigSequencerBindingProxy& Proxy : Proxies)
4695       Если (UControlRig* ControlRig = Proxy.ControlRig.Get())
4697         Если (RuntimeControlRigs.Contains(ControlRig) == false)
4699           Вызывает AddControlRigInternal(ControlRig)
4700           Записывает в bSomethingAdded значение true
4705     Если (bSomethingAdded)
4707       Вызывает Sequencer->ForceEvaluate()
4708       Вызывает SetObjects_Internal()
4709       Записывает в bInvalidateViewport значение true
4713 Иначе
4715   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
4717     Если (RuntimeRigPtr.IsValid() == false)
4719       Вызывает DestroyShapesActors(RuntimeRigPtr.Get())
4720       Записывает в bInvalidateViewport значение true
4726 Если (!AreEditingControlRigDirectly() && (bInvalidateViewport || UsesTransformWidget()))
4728   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this]() { //due to tick ordering need to manually make sure we get everything done in correct order. PostPoseUpdate(); UpdatePivotTransforms(); GEditor->RedrawLevelEditingViewports(true); })
```

<a id="sym-46267"></a>

## FControlRigEditMode::PostUndo::__anon88e358931702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4729 · function

```
FControlRigEditMode::PostUndo::__anon88e358931702()
```

Лямбда AST · строки 4729–4734

```
4728 Захват лямбды — [this]
4731 Вызывает PostPoseUpdate()
4732 Вызывает UpdatePivotTransforms()
4733 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-46268"></a>

## FControlRigEditMode::GetActionDragDuplicate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4739 · function

```
EEditAction::Type FControlRigEditMode::GetActionDragDuplicate()
```

AST · строки 4739–4743

```
4742 Возвращает EEditAction::Halt
```

<a id="sym-46269"></a>

## FControlRigEditMode::ClearOutHidden

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4745 · function

```
void FControlRigEditMode::ClearOutHidden(UControlRig * InControlRig)
```

Передаёт управление ControlRigEditMode::Shapes::ClearOutHidden с аргументами InControlRig. Сам вызов записан как отдельная инструкция.

AST · строки 4745–4748

```
4747 Вызывает ControlRigEditMode::Shapes::ClearOutHidden(InControlRig)
```

<a id="sym-46270"></a>

## FControlRigEditMode::ShowControlRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4750 · function

```
void FControlRigEditMode::ShowControlRigControls(UControlRig * InControlRig,const TSet<FString> & InNames,bool bVal)
```

Передаёт управление ControlRigEditMode::Shapes::ShowControlRigControls с аргументами InControlRig, InNames, bVal. Сам вызов записан как отдельная инструкция.

AST · строки 4750–4753

```
4752 Вызывает ControlRigEditMode::Shapes::ShowControlRigControls(InControlRig, InNames, bVal)
```

<a id="sym-46271"></a>

## FControlRigEditMode::RequestToRecreateControlShapeActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4755 · function

```
void FControlRigEditMode::RequestToRecreateControlShapeActors(UControlRig * ControlRig)
```

AST · строки 4755–4772

```
4757 Если (ControlRig)
4759   Если (RecreateControlShapesRequired != ERecreateControlRigShape::RecreateAll)
4761     Записывает в RecreateControlShapesRequired значение ERecreateControlRigShape::RecreateSpecified
4762     Если (ControlRigsToRecreate.Find(ControlRig) == INDEX_NONE)
4764       Вызывает ControlRigsToRecreate.Add(ControlRig)
4768 Иначе
4770   Записывает в RecreateControlShapesRequired значение ERecreateControlRigShape::RecreateAll
```

<a id="sym-46272"></a>

## FControlRigEditMode::TryUpdatingControlsShapes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4774 · function

```
bool FControlRigEditMode::TryUpdatingControlsShapes(UControlRig * InControlRig)
```

AST · строки 4774–4909

```
4776 Объявляет — using namespace ControlRigEditMode::Shapes;
4778 Объявляет — const URigHierarchy* Hierarchy = InControlRig ? InControlRig->GetHierarchy() : nullptr;
4779 Если (!Hierarchy)
4781   Возвращает false
4787 Объявляет — UE::TScopeLock EvaluateLock(InControlRig->GetEvaluateMutex());
4789 Объявляет — const auto* ShapeActors = ControlRigShapeActors.Find(InControlRig);
4790 Если (!ShapeActors)
4793   Вызывает CreateShapeActors(InControlRig)
4794   Возвращает true
4798 Объявляет — TArray<FRigControlElement*> Controls;
4799 Вызывает GetControlsEligibleForShapes(InControlRig, Controls)
4801 Если (Controls.IsEmpty())
4804   Вызывает DestroyShapesActors(InControlRig)
4805   Вызывает ClearOutHidden(InControlRig)
4806   Возвращает true
4810 Объявляет — const TArray<TObjectPtr<AControlRigShapeActor>>& Shapes = *ShapeActors;
4811 Объявляет — const int32 NumShapes = Shapes.Num();
4813 Объявляет — TArray<FRigControlElement*> ControlPerShapeActor;
4814 Вызывает ControlPerShapeActor.SetNumZeroed(NumShapes)
4816 Если (Controls.Num() == NumShapes)
4819   Цикл — for (int32 ShapeActorIndex = 0; ShapeActorIndex < NumShapes; ShapeActorIndex++)
4821     Если (const AControlRigShapeActor* Actor = Shapes[ShapeActorIndex].Get())
4823       Объявляет — const int32 ControlIndex = Controls.IndexOfByPredicate([Actor](const FRigControlElement* Control) { return Control && Control->GetFName() == Actor->ControlName; });
4827       Если (ControlIndex != INDEX_NONE)
4829         Записывает в ControlPerShapeActor[ShapeActorIndex] значение Controls[ControlIndex]
4830         Вызывает Controls.RemoveAtSwap(ControlIndex)
4833     Иначе
4835       Возвращает false
4841 Если (!Controls.IsEmpty())
4843   Возвращает false
4849 Объявляет — const TArray<TSoftObjectPtr<UControlRigShapeLibrary>>& ShapeLibraries = InControlRig->GetShapeLibraries();
4850 Цикл — for (int32 ShapeActorIndex = 0; ShapeActorIndex < NumShapes; ShapeActorIndex++)
4852   Объявляет — AControlRigShapeActor* ShapeActor = Shapes[ShapeActorIndex].Get();
4853   Объявляет — FRigControlElement* ControlElement = ControlPerShapeActor[ShapeActorIndex];
4854   Если (ShapeActor && ControlElement)
4856     Объявляет — const FTransform ShapeTransform = Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::CurrentLocal);
4857     Если (const FControlRigShapeDefinition* ShapeDef = UControlRigShapeLibrary::GetShapeByName(ControlElement->Settings.ShapeName, ShapeLibraries, InControlRig->ShapeLibraryNameMap))
4859       Объявляет — const FTransform& MeshTransform = ShapeDef->Transform;
4860       Если (UObject* ShapeProxy = ShapeDef->GetShapeProxy())
4862         Объявляет — UPrimitiveComponent* Component = ShapeActor->GetProxyComponent(ShapeProxy);
4863         Если (Component && ShapeDef->PostSetupFunction)
4865           Вызывает ShapeDef->PostSetupFunction(ShapeActor)
4869       Если (UPrimitiveComponent* ProxyComponent = ShapeActor->ProxyComponent.Get())
4871         Вызывает ProxyComponent->SetRelativeTransform(MeshTransform * ShapeTransform)
4874     Иначе
4876       Если (UPrimitiveComponent* ProxyComponent = ShapeActor->ProxyComponent.Get())
4878         Вызывает ProxyComponent->SetRelativeTransform(ShapeTransform)
4885 Объявляет — FTransform ComponentTransform = FTransform::Identity;
4886 Если (!AreEditingControlRigDirectly())
4888   Записывает в ComponentTransform значение GetHostingSceneComponentTransform(InControlRig)
4891 Объявляет — const FShapeUpdateParams Params(InControlRig, ComponentTransform, IsControlRigSkelMeshVisible(InControlRig), IsInLevelEditor(), !IsDisplayControlsEnabled());
4892 Цикл — for (int32 ShapeActorIndex = 0; ShapeActorIndex < NumShapes; ShapeActorIndex++)
4894   Объявляет — AControlRigShapeActor* ShapeActor = Shapes[ShapeActorIndex].Get();
4895   Объявляет — FRigControlElement* ControlElement = ControlPerShapeActor[ShapeActorIndex];
4896   Если (ShapeActor && ControlElement)
4898     Вызывает UpdateControlShape(ShapeActor, ControlElement, Params)
4905   Вызывает ShapeActor->MarkComponentsRenderStateDirty()
4908 Возвращает true
```

<a id="sym-46273"></a>

## FControlRigEditMode::TryUpdatingControlsShapes::__anon88e358931802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4824 · function

```
FControlRigEditMode::TryUpdatingControlsShapes::__anon88e358931802(const FRigControlElement* Control)
```

Лямбда AST · строки 4824–4826

```
4823 Захват лямбды — [Actor]
4825 Возвращает Control && Control->GetFName() == Actor->ControlName
```

<a id="sym-46274"></a>

## FControlRigEditMode::RecreateControlShapeActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4911 · function

```
void FControlRigEditMode::RecreateControlShapeActors()
```

AST · строки 4911–4951

```
4913 Если (RecreateControlShapesRequired == ERecreateControlRigShape::RecreateAll)
4916   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
4918     Если (UControlRig* RuntimeControlRig = RuntimeRigPtr.Get())
4920       Вызывает DestroyShapesActors(RuntimeControlRig)
4921       Вызывает CreateShapeActors(RuntimeControlRig)
4924   Записывает в RecreateControlShapesRequired значение ERecreateControlRigShape::RecreateNone
4925   Завершает вызов без значения
4928 Если (ControlRigsToRecreate.IsEmpty())
4931   Завершает вызов без значения
4935 Объявляет — TArray<UControlRig*> ControlRigsCopy = ControlRigsToRecreate;
4936 Перебор — for (UControlRig* ControlRig : ControlRigsCopy)
4938   Если (!IsValid(ControlRig))
4940     Переходит к следующей итерации — continue;
4942   Объявляет — const bool bUpdated = TryUpdatingControlsShapes(ControlRig);
4943   Если (!bUpdated)
4945     Вызывает DestroyShapesActors(ControlRig)
4946     Вызывает CreateShapeActors(ControlRig)
4949 Записывает в RecreateControlShapesRequired значение ERecreateControlRigShape::RecreateNone
4950 Вызывает ControlRigsToRecreate.Empty()
```

<a id="sym-46275"></a>

## FControlRigEditMode::CreateShapeActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4953 · function

```
void FControlRigEditMode::CreateShapeActors(UControlRig * InControlRig)
```

AST с фрагментами · строки 4953–5121

```
4955 Если (URigVMHost::IsGarbageOrDestroyed(WorldPtr))
4957   Завершает вызов без значения
4959 Если (URigVMHost::IsGarbageOrDestroyed(WorldPtr->GetCurrentLevel()))
4961   Завершает вызов без значения
4964 Объявляет — using namespace ControlRigEditMode::Shapes;
4966 Если (bShowControlsAsOverlay)
4969   Записывает в GetMutableDefault<UEditorPerProjectUserSettings>()->bAllowSelectTranslucent значение true
4972 Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
4973 Объявляет — const TArray<TSoftObjectPtr<UControlRigShapeLibrary>> ShapeLibraries = InControlRig->GetShapeLibraries();
4975 Объявляет — const int32 ControlRigIndex = RuntimeControlRigs.Find(InControlRig);
4976 Объявляет — URigHierarchy* Hierarchy = InControlRig->GetHierarchy();
4980 Объявляет — UE::TScopeLock EvaluateLock(InControlRig->GetEvaluateMutex());
4984 Объявляет — TArray<FRigElementKey> ControlKeys;
4986 Объявляет — TArray<FRigControlElement*> Controls;
4987 Вызывает GetControlsEligibleForShapes(InControlRig, Controls)
4988 Вызывает Algo::Transform(Controls, ControlKeys, [](const FRigControlElement* Control) { return Control->GetKey(); })
4993 Объявляет — TArray<AControlRigShapeActor*> NewShapeActors;
4994 Вызывает NewShapeActors.Reserve(ControlKeys.Num())
4996 Объявляет — TArray<const FControlRigShapeDefinition*> ShapeDefinitions;
4997 Перебор — for (const FRigElementKey& ControlKey : ControlKeys)
4999   Объявляет — FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(ControlKey);
5000   Если (!ControlElement)
5002     Переходит к следующей итерации — continue;
5007   Объявляет — const FRigControlSettings ControlSettings = ControlElement->Settings;
5009   Объявляет — FControlShapeActorCreationParam Param;
5010   Записывает в Param.ManipObj значение InControlRig
5011   Записывает в Param.ControlRigIndex значение ControlRigIndex
5012   Записывает в Param.ControlRig значение InControlRig
5013   Записывает в Param.ControlName значение ControlElement->GetFName()
5014   Записывает в Param.ShapeName значение ControlSettings.ShapeName
5015   Записывает в Param.SpawnTransform значение InControlRig->GetControlGlobalTransform(ControlElement->GetFName())
5016   Записывает в Param.ShapeTransform значение Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::CurrentLocal)
5017   Записывает в Param.bSelectable значение ControlSettings.IsSelectable(false)
5019   Объявляет — const FControlRigShapeDefinition* ShapeDef = UControlRigShapeLibrary::GetShapeByName(ControlSettings.ShapeName, ShapeLibraries, InControlRig->ShapeLibraryNameMap);
5020   Если (ShapeDef)
5022     Записывает в Param.MeshTransform значение ShapeDef->Transform
5023     Записывает в Param.Proxy значение ShapeDef->GetShapeProxy()
5024     Записывает в Param.Material значение ShapeDef->Library->DefaultMaterial
5025     Если (bShowControlsAsOverlay)
5027       Объявляет — TSoftObjectPtr<UMaterial> XRayMaterial = ShapeDef->Library->XRayMaterial;
5028       Если (XRayMaterial.IsPending())
5030         Вызывает XRayMaterial.LoadSynchronous()
5032       Если (XRayMaterial.IsValid())
5034         Записывает в Param.Material значение XRayMaterial
5037     Записывает в Param.ColorParameterName значение ShapeDef->Library->MaterialColorParameter
5038     Записывает в Param.HoveredParameterName значение ShapeDef->Library->MaterialHoveredParameter
5039     Записывает в Param.HoveredColorParameterName значение ShapeDef->Library->MaterialHoveredColorParameter
5040     Если (Settings)
5042       Записывает в Param.HoveredColor значение Settings->HoveredColor
5044     Записывает в Param.PostSetupFunction значение ShapeDef->PostSetupFunction
5047   Записывает в Param.Color значение ControlSettings.ShapeColor
5050   Объявляет — AControlRigShapeActor* NewShapeActor = FControlRigShapeHelper::CreateDefaultShapeActor(WorldPtr, Param);
5051   Если (NewShapeActor)
5054     Вызывает NewShapeActor->SetActorHiddenInGame(true)
5055     Вызывает NewShapeActors.Add(NewShapeActor)
5056     Вызывает ShapeDefinitions.Add(ShapeDef)
5061 Объявляет — auto* ShapeActors = ControlRigShapeActors.Find(InControlRig);
5062 Если (ShapeActors)
5065   Вызывает DestroyShapesActorsFromWorld(*ShapeActors)
5066   Записывает в *ShapeActors значение NewShapeActors
5068 Иначе
5070   Записывает в ShapeActors значение &ControlRigShapeActors.Emplace(InControlRig, ObjectPtrWrap(NewShapeActors))
5074 Если (ensure(ShapeActors))
5076   Объявляет — const USceneComponent* Component = GetHostingSceneComponent(InControlRig);
5077   Если (AActor* PreviewActor = Component ? Component->GetOwner() : nullptr)
5079     Цикл — for (int32 Index = 0; Index < ShapeActors->Num(); Index++)
5081       Если (AControlRigShapeActor* ShapeActor = ShapeActors->operator[](Index))
5086         Объявляет — USceneComponent* ParentComponent = PreviewActor->GetRootComponent();
5087         Если (ParentComponent)
5089           Вызывает ShapeActor->AttachToComponent(ParentComponent, FAttachmentTransformRules::KeepWorldTransform)
5092         Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimitiveComponents;
5093         Вызывает ShapeActor->GetComponents(PrimitiveComponents, true)
5094         Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
5096           Записывает в PrimitiveComponent->SelectionOverrideDelegate значение UPrimitiveComponent::FSelectionOverride::CreateRaw(this, &FControlRigEditMode::ShapeSelectionOverride)
5097           Вызывает PrimitiveComponent->PushSelectionToProxy()
5100         Если (const FControlRigShapeDefinition* ShapeDefinition = ShapeDefinitions[Index])
5102           Если (ShapeDefinition->PostSetupFunction)
5104             Вызывает ShapeDefinition->PostSetupFunction(ShapeActor)
5112 Если (!AreEditingControlRigDirectly())
5114   Если (DetailKeyFrameCache)
5116     Вызывает DetailKeyFrameCache->ResetCachedData()
5120 Вызывает OnControlRigShapeActorsRecreatedDelegate.Broadcast()
```

<a id="sym-46276"></a>

## FControlRigEditMode::CreateShapeActors::__anon88e358931902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 4989 · function

```
FControlRigEditMode::CreateShapeActors::__anon88e358931902(const FRigControlElement* Control)
```

Лямбда AST · строки 4989–4989

```
4988 Захват лямбды — []
4989 Возвращает Control->GetKey()
```

<a id="sym-46277"></a>

## FControlRigEditMode::GetEditModeFromWorldContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5123 · function

```
FControlRigEditMode * FControlRigEditMode::GetEditModeFromWorldContext(UWorld * InWorldContext)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 5123–5126

```
5125 Возвращает nullptr
```

<a id="sym-46278"></a>

## FControlRigEditMode::ShapeSelectionOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5128 · function

```
bool FControlRigEditMode::ShapeSelectionOverride(const UPrimitiveComponent * InComponent) const
```

AST · строки 5128–5142

```
5131 Если (AreEditingControlRigDirectly())
5133   Объявляет — AControlRigShapeActor* OwnerActor = Cast<AControlRigShapeActor>(InComponent->GetOwner());
5134   Если (OwnerActor)
5137     Возвращает OwnerActor->IsSelected()
5141 Возвращает false
```

<a id="sym-46279"></a>

## FControlRigEditMode::OnObjectsReplaced

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5144 · function

```
void FControlRigEditMode::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 5144–5173

```
5146 Объявляет — bool bHasAnyRigBeenReplaced = false;
5148 Объявляет — const TArray<TWeakObjectPtr<UControlRig>> PreviousRuntimeRigs(RuntimeControlRigs);
5149 Перебор — for (const TWeakObjectPtr<UControlRig>& WeakControlRig: PreviousRuntimeRigs)
5151   Если (UControlRig* OldControlRig = WeakControlRig.Get())
5153     Если (UControlRig* NewControlRig = Cast<UControlRig>(OldToNewInstanceMap.FindRef(OldControlRig)))
5156       Вызывает RemoveControlRig(OldControlRig)
5159       Вызывает AddControlRigInternal(NewControlRig)
5160       Вызывает NewControlRig->Initialize()
5162       Вызывает CopyControlsVisibility(OldControlRig, NewControlRig)
5164       Записывает в bHasAnyRigBeenReplaced значение true
5169 Если (bHasAnyRigBeenReplaced)
5171   Вызывает SetObjects_Internal()
```

<a id="sym-46280"></a>

## FControlRigEditMode::CopyControlsVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5175 · function

```
void FControlRigEditMode::CopyControlsVisibility(const UControlRig * SourceRig,UControlRig * TargetRig)
```

AST · строки 5175–5196

```
5177 Записывает в TargetRig->bControlsVisible значение SourceRig->bControlsVisible
5178 Если (const UModularRig* SourceModularRig = Cast<UModularRig>(SourceRig))
5180   Если (UModularRig* TargetModularRig = Cast<UModularRig>(TargetRig))
5182     Перебор — for (const FRigModuleInstance& SourceModule : SourceModularRig->Modules)
5184       Если (FRigModuleInstance* TargetModule = TargetModularRig->FindModule(SourceModule.Name))
5186         Объявляет — UControlRig* SourceModuleRig = SourceModule.GetRig();
5187         Объявляет — UControlRig* TargetModuleRig = TargetModule->GetRig();
5188         Если (SourceModuleRig && TargetModuleRig)
5190           Записывает в TargetModuleRig->bControlsVisible значение SourceModuleRig->bControlsVisible
```

<a id="sym-46281"></a>

## FControlRigEditMode::IsTransformDelegateAvailable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5198 · function

```
bool FControlRigEditMode::IsTransformDelegateAvailable() const
```

AST · строки 5198–5201

```
5200 Возвращает (OnGetRigElementTransformDelegate.IsBound() && OnSetRigElementTransformDelegate.IsBound())
```

<a id="sym-46282"></a>

## UE::Private::IsControlSelectedAndTransformable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5206 · function

```
bool UE::Private::IsControlSelectedAndTransformable(const URigHierarchy * InHierarchy,const FRigElementKey & InSelectedKey)
```

AST · строки 5206–5221

```
5208 Если (!FRigElementTypeHelper::DoesHave(FControlRigEditMode::ValidControlTypeMask(), InSelectedKey.Type))
5210   Возвращает false
5213 Объявляет — const FRigControlElement* ControlElement = InHierarchy ? InHierarchy->Find<FRigControlElement>(InSelectedKey) : nullptr;
5214 Если (!ControlElement)
5216   Возвращает false
5219 Объявляет — constexpr bool bRespectVisibility = false;
5220 Возвращает ControlElement->Settings.IsSelectable(bRespectVisibility)
```

<a id="sym-46283"></a>

## FControlRigEditMode::AreRigElementSelectedAndMovable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5225 · function

```
bool FControlRigEditMode::AreRigElementSelectedAndMovable(UControlRig * InControlRig) const
```

AST · строки 5225–5280

```
5227 Если (!InControlRig)
5229   Возвращает false
5233 Если (IsInLevelEditor())
5235   Объявляет — const URigHierarchy* Hierarchy = InControlRig->GetHierarchy();
5236   Если (!Hierarchy)
5238     Возвращает false
5241   Возвращает Hierarchy->HasAnythingSelectedByPredicate([Hierarchy](const FRigElementKey& InSelectedKey) { return UE::Private::IsControlSelectedAndTransformable(Hierarchy, InSelectedKey); })
5247 Объявляет — auto IsAnySelectedControlMovable = [this, InControlRig]() { const TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(InControlRig); const URigHierarchy* Hierarchy = InControlRig->GetHierarchy(); return SelectedRigElements.ContainsByPredicate([Hierarchy](const FRigElementKey& InSelectedKey) { return UE::Private::IsControlSelectedAndTransformable(Hierarchy, InSelectedKey); }); };
5258 Если (!IsAnySelectedControlMovable())
5260   Возвращает false
5264 Если (AreEditingControlRigDirectly())
5266   Если (!IsTransformDelegateAvailable())
5268     Возвращает false
5271 Иначе
5279 Возвращает true
```

<a id="sym-46284"></a>

## FControlRigEditMode::AreRigElementSelectedAndMovable::__anon88e358931a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5242 · function

```
FControlRigEditMode::AreRigElementSelectedAndMovable::__anon88e358931a02(const FRigElementKey& InSelectedKey)
```

Лямбда AST · строки 5242–5244

```
5241 Захват лямбды — [Hierarchy]
5243 Возвращает UE::Private::IsControlSelectedAndTransformable(Hierarchy, InSelectedKey)
```

<a id="sym-46285"></a>

## FControlRigEditMode::AreRigElementSelectedAndMovable::__anon88e358931b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5248 · function

```
FControlRigEditMode::AreRigElementSelectedAndMovable::__anon88e358931b02()
```

Лямбда AST · строки 5248–5256

```
5247 Захват лямбды — [this, InControlRig]
5249 Объявляет — const TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(InControlRig);
5251 Объявляет — const URigHierarchy* Hierarchy = InControlRig->GetHierarchy();
5252 Возвращает SelectedRigElements.ContainsByPredicate([Hierarchy](const FRigElementKey& InSelectedKey) { return UE::Private::IsControlSelectedAndTransformable(Hierarchy, InSelectedKey); })
```

<a id="sym-46286"></a>

## FControlRigEditMode::AreRigElementSelectedAndMovable::__anon88e358931b02::__anon88e358931c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5253 · function

```
FControlRigEditMode::AreRigElementSelectedAndMovable::__anon88e358931b02::__anon88e358931c02(const FRigElementKey& InSelectedKey)
```

Лямбда AST · строки 5253–5255

```
5252 Захват лямбды — [Hierarchy]
5254 Возвращает UE::Private::IsControlSelectedAndTransformable(Hierarchy, InSelectedKey)
```

<a id="sym-46287"></a>

## FControlRigEditMode::ReplaceControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5282 · function

```
void FControlRigEditMode::ReplaceControlRig(UControlRig * OldControlRig,UControlRig * NewControlRig)
```

AST · строки 5282–5293

```
5284 Если (OldControlRig != nullptr)
5286   Вызывает RemoveControlRig(OldControlRig)
5288 Вызывает AddControlRigInternal(NewControlRig)
5289 Вызывает SetObjects_Internal()
5290 Вызывает RequestToRecreateControlShapeActors(NewControlRig)
5292 Вызывает CopyControlsVisibility(OldControlRig, NewControlRig)
```

<a id="sym-46288"></a>

## FControlRigEditMode::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5294 · function

```
void FControlRigEditMode::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 5294–5496

```
5296 Объявляет — const FRigBaseElement* InElement = InSubject.Element;
5297 Объявляет — const FRigBaseComponent* InComponent = InSubject.Component;
5299 Если (bSuspendHierarchyNotifs)
5301   Завершает вызов без значения
5306 Если (InNotif == ERigHierarchyNotification::HierarchyReset)
5308   Вызывает RequestToRecreateControlShapeActors()
5311 Если (!InElement)
5313   Завершает вызов без значения
5316 Вызывает check(InElement)
5317 Выбор ветви — switch(InNotif)
5319   Ветка ERigHierarchyNotification::ElementAdded
5320   Ветка ERigHierarchyNotification::ElementRemoved
5321   Ветка ERigHierarchyNotification::ElementRenamed
5322   Ветка ERigHierarchyNotification::ElementReordered
5323   Ветка ERigHierarchyNotification::HierarchyReset
5325     Объявляет — UControlRig* ControlRig = InHierarchy->GetTypedOuter<UControlRig>();
5326     Вызывает RequestToRecreateControlShapeActors(ControlRig)
5327     Выходит из ближайшего цикла или switch — break;
5329   Ветка ERigHierarchyNotification::ControlSettingChanged
5330   Ветка ERigHierarchyNotification::ControlVisibilityChanged
5331   Ветка ERigHierarchyNotification::ControlShapeTransformChanged
5333     Объявляет — const FRigElementKey Key = InElement->GetKey();
5334     Объявляет — UControlRig* ControlRig = InHierarchy->GetTypedOuter<UControlRig>();
5335     Если (Key.Type == ERigElementType::Control)
5337       Если (const FRigControlElement* ControlElement = Cast<FRigControlElement>(InElement))
5339         Если (AControlRigShapeActor* ShapeActor = GetControlShapeFromControlName(ControlRig,Key.Name))
5342           Объявляет — const bool bHideManipulators = !IsDisplayControlsEnabled();
5343           Если (ShapeActor->UpdateControlSettings(InNotif, ControlRig, ControlElement, bHideManipulators, !AreEditingControlRigDirectly()))
5345             Выходит из ближайшего цикла или switch — break;
5351     Если (ControlRig != nullptr)
5354       Вызывает RequestToRecreateControlShapeActors(ControlRig)
5356     Выходит из ближайшего цикла или switch — break;
5358   Ветка ERigHierarchyNotification::ControlDrivenListChanged
5360     Если (!AreEditingControlRigDirectly())
5366       Если (FRigControlElement* ControlElement = InHierarchy->Find<FRigControlElement>(InElement->GetKey()))
5368         Объявляет — const UControlRig* ControlRig = InHierarchy->GetTypedOuter<UControlRig>();
5369         Объявляет — const UAnimDetailsSelection* Selection = AnimDetailsProxyManager ? AnimDetailsProxyManager->GetAnimDetailsSelection() : nullptr;
5371         Если (Selection && Selection->IsControlElementSelected(ControlRig, ControlElement))
5374           Если (URigHierarchyController* Controller = InHierarchy->GetController())
5376             Объявляет — const FRigElementKey Key = ControlElement->GetKey();
5380             Объявляет — TGuardValue<TArray<FRigElementKey>> DrivenGuard( ControlElement->Settings.DrivenControls, ControlElement->Settings.PreviouslyDrivenControls);
5384             Вызывает Controller->DeselectElement(Key)
5388             Вызывает Controller->SelectElement(Key)
5393     Выходит из ближайшего цикла или switch — break;
5395   Ветка ERigHierarchyNotification::ElementSelected
5396   Ветка ERigHierarchyNotification::ElementDeselected
5398     Объявляет — const FRigElementKey Key = InElement->GetKey();
5400     Выбор ветви — switch (InElement->GetType())
5402       Ветка ERigElementType::Bone
5403       Ветка ERigElementType::Null
5404       Ветка ERigElementType::Curve
5405       Ветка ERigElementType::Control
5406       Ветка ERigElementType::Physics
5407       Ветка ERigElementType::Reference
5408       Ветка ERigElementType::Connector
5409       Ветка ERigElementType::Socket
5411         Объявляет — const bool bSelected = InNotif == ERigHierarchyNotification::ElementSelected;
5414         Объявляет — UControlRig* ControlRig = InHierarchy->GetTypedOuter<UControlRig>();
5415         Если (ControlRig == nullptr)
5417           Если (RuntimeControlRigs.Num() > 0)
5419             Записывает в ControlRig значение RuntimeControlRigs[0].Get()
5422         Если (ControlRig)
5424           Вызывает OnControlRigSelectedDelegate.Broadcast(ControlRig, Key, bSelected)
5426         Иначе
5428           Завершает вызов без значения
5432         Если (Key.Type == ERigElementType::Control)
5434           Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectControlTransaction", "Select Control"), !AreEditingControlRigDirectly() && !GIsTransacting);
5435           Объявляет — AControlRigShapeActor* ShapeActor = GetControlShapeFromControlName(ControlRig,Key.Name);
5436           Если (ShapeActor)
5438             Вызывает ShapeActor->SetSelected(bSelected)
5441           Объявляет — const FRigControlElement* ControlElement = ControlRig->GetHierarchy()->Find<FRigControlElement>(Key);
5442           Если (!AreEditingControlRigDirectly() && ControlElement && ControlElement->CanDriveControls())
5446             Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
5448             Объявляет — const TArray<FRigElementKey>& DrivenKeys = ControlElement->Settings.DrivenControls;
5449             Перебор — for(const FRigElementKey& DrivenKey : DrivenKeys)
5451               Если (FRigControlElement* DrivenControl = ControlRig->GetHierarchy()->Find<FRigControlElement>(DrivenKey))
5453                 Если (AControlRigShapeActor* DrivenShapeActor = GetControlShapeFromControlName(ControlRig,DrivenControl->GetFName()))
5455                   Если (bSelected)
5457                     Записывает в DrivenShapeActor->OverrideColor значение Settings->DrivenControlColor
5459                   Иначе
5461                     Записывает в DrivenShapeActor->OverrideColor значение FLinearColor(0, 0, 0, 0)
5469         Если (!bSelectionChanged)
5471           Вызывает DirectControl.Reset()
5474         Записывает в bSelectionChanged значение true
5476         Выходит из ближайшего цикла или switch — break;
5478       Ветка default
5480         Вызывает ensureMsgf(false, TEXT("Unsupported Type of RigElement: %s"), *Key.ToString())
5481         Выходит из ближайшего цикла или switch — break;
5485   Ветка ERigHierarchyNotification::ParentWeightsChanged
5487     Выходит из ближайшего цикла или switch — break;
5489   Ветка ERigHierarchyNotification::InteractionBracketOpened
5490   Ветка ERigHierarchyNotification::InteractionBracketClosed
5491   Ветка default
5493     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-46289"></a>

## FControlRigEditMode::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5498 · function

```
void FControlRigEditMode::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 5498–5557

```
5500 Если (bSuspendHierarchyNotifs)
5502   Завершает вызов без значения
5505 Если (bIsConstructionEventRunning)
5507   Завершает вызов без значения
5510 Если (IsInGameThread())
5512   Вызывает OnHierarchyModified(InNotif, InHierarchy, InSubject)
5513   Завершает вызов без значения
5516 Если (InNotif != ERigHierarchyNotification::ControlSettingChanged && InNotif != ERigHierarchyNotification::ControlVisibilityChanged && InNotif != ERigHierarchyNotification::ControlDrivenListChanged && InNotif != ERigHierarchyNotification::ControlShapeTransformChanged && InNotif != ERigHierarchyNotification::ElementSelected && InNotif != ERigHierarchyNotification::ElementDeselected)
5523   Вызывает OnHierarchyModified(InNotif, InHierarchy, InSubject)
5524   Завершает вызов без значения
5527 Объявляет — FRigElementKey ElementKey;
5528 Объявляет — FRigComponentKey ComponentKey;
5529 Если (InSubject.Element)
5531   Записывает в ElementKey значение InSubject.Element->GetKey()
5533 Иначе
5533   Если (InSubject.Component)
5535     Записывает в ElementKey значение InSubject.Component->GetElementKey()
5536     Записывает в ComponentKey значение InSubject.Component->GetKey()
5539 Объявляет — TWeakObjectPtr<URigHierarchy> WeakHierarchy = InHierarchy;
5541 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, InNotif, WeakHierarchy, ElementKey, ComponentKey]() { if(!WeakHierarchy.IsValid()) { return; } if(const FRigBaseComponent* Component = WeakHierarchy.Get()->FindComponent(ComponentKey)) { OnHierarchyModified(InNotif, WeakHierarchy.Get(), Component); } else if (const FRigBaseElement* Element = WeakHierarchy.Get()->Find(ElementKey)) { OnHierarchyModified(InNotif, WeakHierarchy.Get(), Element); } })
```

<a id="sym-46290"></a>

## FControlRigEditMode::OnHierarchyModified_AnyThread::__anon88e358931d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5542 · function

```
FControlRigEditMode::OnHierarchyModified_AnyThread::__anon88e358931d02()
```

Лямбда AST · строки 5542–5556

```
5541 Захват лямбды — [this, InNotif, WeakHierarchy, ElementKey, ComponentKey]
5543 Если (!WeakHierarchy.IsValid())
5545   Завершает вызов без значения
5547 Если (const FRigBaseComponent* Component = WeakHierarchy.Get()->FindComponent(ComponentKey))
5549   Вызывает OnHierarchyModified(InNotif, WeakHierarchy.Get(), Component)
5551 Иначе
5551   Если (const FRigBaseElement* Element = WeakHierarchy.Get()->Find(ElementKey))
5553     Вызывает OnHierarchyModified(InNotif, WeakHierarchy.Get(), Element)
```

<a id="sym-46291"></a>

## FControlRigEditMode::OnControlModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5559 · function

```
void FControlRigEditMode::OnControlModified(UControlRig * Subject,FRigControlElement * InControlElement,const FRigControlModifiedContext & Context)
```

AST · строки 5559–5573

```
5563 Если (IsInGameThread() && AnimDetailsProxyManager)
5566   Если (!bSequencerPlaying)
5568     Вызывает AnimDetailsProxyManager->RequestUpdateProxyValues()
5572 Записывает в bPivotsNeedUpdate значение true
```

<a id="sym-46292"></a>

## FControlRigEditMode::OnPreConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5575 · function

```
void FControlRigEditMode::OnPreConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

Выполняет присваивание bIsConstructionEventRunning из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5575–5578

```
5577 Записывает в bIsConstructionEventRunning значение true
```

<a id="sym-46293"></a>

## FControlRigEditMode::OnPostConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5580 · function

```
void FControlRigEditMode::OnPostConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

AST · строки 5580–5626

```
5582 Записывает в bIsConstructionEventRunning значение false
5584 Объявляет — const int32 RigIndex = RuntimeControlRigs.Find(InRig);
5585 Если (!LastHierarchyHash.IsValidIndex(RigIndex) || !LastShapeLibraryHash.IsValidIndex(RigIndex))
5587   Завершает вызов без значения
5590 Объявляет — const int32 HierarchyHash = InRig->GetHierarchy()->GetTopologyHash(false, true);
5591 Объявляет — const int32 ShapeLibraryHash = InRig->GetShapeLibraryHash();
5592 Если ((LastHierarchyHash[RigIndex] != HierarchyHash) || (LastShapeLibraryHash[RigIndex] != ShapeLibraryHash))
5595   Записывает в LastHierarchyHash[RigIndex] значение HierarchyHash
5596   Записывает в LastShapeLibraryHash[RigIndex] значение ShapeLibraryHash
5598   Объявляет — auto Task = [this, InRig]() { RequestToRecreateControlShapeActors(InRig); const TArray<TObjectPtr<AControlRigShapeActor>>* ExistingShapeActors = ControlRigShapeActors.Find(InRig); if (!ExistingShapeActors || ExistingShapeActors->IsEmpty()) { RecreateControlShapeActors(); HandleSelectionChanged(); if (DetailKeyFrameCache) { DetailKeyFrameCache->ResetCachedData(); } } };
5614   Если (IsInGameThread())
5616     Вызывает Task()
5618   Иначе
5620     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Task]() { Task(); })
```

<a id="sym-46294"></a>

## FControlRigEditMode::OnPostConstruction_AnyThread::__anon88e358931e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5599 · function

```
FControlRigEditMode::OnPostConstruction_AnyThread::__anon88e358931e02()
```

Лямбда AST · строки 5599–5612

```
5598 Захват лямбды — [this, InRig]
5600 Вызывает RequestToRecreateControlShapeActors(InRig)
5602 Объявляет — const TArray<TObjectPtr<AControlRigShapeActor>>* ExistingShapeActors = ControlRigShapeActors.Find(InRig);
5603 Если (!ExistingShapeActors || ExistingShapeActors->IsEmpty())
5605   Вызывает RecreateControlShapeActors()
5606   Вызывает HandleSelectionChanged()
5607   Если (DetailKeyFrameCache)
5609     Вызывает DetailKeyFrameCache->ResetCachedData()
```

<a id="sym-46295"></a>

## FControlRigEditMode::OnPostConstruction_AnyThread::__anon88e358931f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5621 · function

```
FControlRigEditMode::OnPostConstruction_AnyThread::__anon88e358931f02()
```

Лямбда AST · строки 5621–5623

```
5620 Захват лямбды — [Task]
5622 Вызывает Task()
```

<a id="sym-46296"></a>

## FControlRigEditMode::OnWidgetModeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5628 · function

```
void FControlRigEditMode::OnWidgetModeChanged(UE::Widget::EWidgetMode InWidgetMode)
```

AST · строки 5628–5642

```
5630 Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
5631 Если (Settings && Settings->bCoordSystemPerWidgetMode)
5633   Объявляет — TGuardValue<bool> ReentrantGuardSelf(bIsChangingCoordSystem, true);
5635   Объявляет — FEditorModeTools* ModeManager = GetModeManager();
5636   Объявляет — int32 WidgetMode = (int32)ModeManager->GetWidgetMode();
5637   Если (WidgetMode >= 0 && WidgetMode < CoordSystemPerWidgetMode.Num())
5639     Вызывает ModeManager->SetCoordSystem(CoordSystemPerWidgetMode[WidgetMode])
```

<a id="sym-46297"></a>

## FControlRigEditMode::OnCoordSystemChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5644 · function

```
void FControlRigEditMode::OnCoordSystemChanged(ECoordSystem InCoordSystem)
```

AST · строки 5644–5655

```
5646 Объявляет — TGuardValue<bool> ReentrantGuardSelf(bIsChangingCoordSystem, true);
5648 Объявляет — FEditorModeTools* ModeManager = GetModeManager();
5649 Объявляет — int32 WidgetMode = (int32)ModeManager->GetWidgetMode();
5650 Объявляет — ECoordSystem CoordSystem = ModeManager->GetCoordSystem();
5651 Если (WidgetMode >= 0 && WidgetMode < CoordSystemPerWidgetMode.Num())
5653   Записывает в CoordSystemPerWidgetMode[WidgetMode] значение CoordSystem
```

<a id="sym-46298"></a>

## FControlRigEditMode::CanChangeControlShapeTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5657 · function

```
bool FControlRigEditMode::CanChangeControlShapeTransform()
```

AST · строки 5657–5693

```
5659 Если (AreEditingControlRigDirectly())
5661   Перебор — for (TWeakObjectPtr<UControlRig> RuntimeRigPtr : RuntimeControlRigs)
5663     Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
5665       Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig);
5667       Если (SelectedRigElements.Num() == 1)
5669         Если (AreRigElementsSelected(ValidControlTypeMask(),ControlRig))
5672           Если (FRigControlElement* ControlElement = ControlRig->GetHierarchy()->Find<FRigControlElement>(SelectedRigElements[0]))
5674             Если (ControlElement->Settings.IsVisible())
5676               Если (AControlRigShapeActor* ShapeActor = GetControlShapeFromControlName(ControlRig,SelectedRigElements[0].Name))
5678                 Если (ensure(ShapeActor->IsSelected()))
5680                   Возвращает true
5692 Возвращает false
```

<a id="sym-46299"></a>

## FControlRigEditMode::OnSettingsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5695 · function

```
void FControlRigEditMode::OnSettingsChanged(const UControlRigEditModeSettings * InSettings)
```

AST · строки 5695–5715

```
5697 Если (!InSettings)
5699   Завершает вызов без значения
5703 Если (bShowControlsAsOverlay != IsControlsAsOverlayEnabled())
5705   Записывает в bShowControlsAsOverlay значение IsControlsAsOverlayEnabled()
5706   Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
5708     Если (UControlRig* RuntimeControlRig = RuntimeRigPtr.Get())
5710       Вызывает UpdateSelectabilityOnSkeletalMeshes(RuntimeControlRig, !bShowControlsAsOverlay)
5713   Вызывает RequestToRecreateControlShapeActors()
```

<a id="sym-46300"></a>

## FControlRigEditMode::OnSettingsPropertyChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5717 · function

```
void FControlRigEditMode::OnSettingsPropertyChanged(UObject * InObject,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 5717–5744

```
5719 Объявляет — UControlRigEditModeSettings* Settings = Cast<UControlRigEditModeSettings>(InObject);
5720 Если (!Settings)
5722   Завершает вызов без значения
5725 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UControlRigEditModeSettings, HoveredColor))
5727   Если (RecreateControlShapesRequired == ERecreateControlRigShape::RecreateNone)
5729     Перебор — for (const auto&[ControlRig, ShapeActors]: ControlRigShapeActors)
5731       Если (ControlRig.IsValid())
5733         Перебор — for (AControlRigShapeActor* ShapeActor : ShapeActors)
5735           Если (ShapeActor)
5737             Вызывает ShapeActor->SetHoveredColor(Settings->HoveredColor)
```

<a id="sym-46301"></a>

## FControlRigEditMode::SetControlShapeTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5746 · function

```
void FControlRigEditMode::SetControlShapeTransform(const AControlRigShapeActor * InShapeActor,const FTransform & InGlobalTransform,const FTransform & InToWorldTransform,const FRigControlModifiedContext & InContext,const bool bPrintPython,const FControlRigInteractionTransformContext & InTransformContext,const bool bFixEulerFlips) const
```

AST · строки 5746–5865

```
5755 Объявляет — UControlRig* ControlRig = InShapeActor->ControlRig.Get();
5756 Объявляет — URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr;
5757 Если (!Hierarchy)
5759   Завершает вызов без значения
5762 Объявляет — FRigControlElement* ControlElement = ControlRig->FindControl(InShapeActor->ControlName);
5763 Если (!ControlElement)
5765   Завершает вызов без значения
5768 Объявляет — static constexpr bool bNotify = true, bUndo = true;
5769 Объявляет — const FExplicitRotationInteraction ExplicitRotation(InTransformContext, ControlRig, Hierarchy, ControlElement, InToWorldTransform);
5770 Объявляет — const bool bApplyExplicitRotation = ExplicitRotation.IsValid();
5772 Если (AreEditingControlRigDirectly())
5774   Если (bApplyExplicitRotation)
5776     Вызывает ExplicitRotation.Apply(InGlobalTransform, InContext, bPrintPython)
5778   Иначе
5781     Вызывает ControlRig->SetControlGlobalTransform( InShapeActor->ControlName, InGlobalTransform, bNotify, InContext, bUndo, bPrintPython, bFixEulerFlips)
5784   Завершает вызов без значения
5787 Объявляет — auto EvaluateRigIfAdditive = [ControlRig]() { // skip compensation and evaluate the rig to force notifications: auto-key and constraints updates (among others) are based on // UControlRig::OnControlModified being broadcast but this only happens on evaluation for additive rigs. // constraint compensation is disabled while manipulating in that case to avoid re-entrant evaluations if (ControlRig->IsAdditive()) { TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true); const TGuardValue<float> AbsoluteTimeGuard(ControlRig->AbsoluteTime, ControlRig->AbsoluteTime); const TGuardValue<bool> GuardEvaluationType(ControlRig->bEvaluationTriggeredFromInteraction, true); ControlRig->Evaluate_AnyThread(); } };
5802 Объявляет — UWorld* World = ControlRig->GetWorld();
5803 Объявляет — const uint32 ControlHash = UTransformableControlHandle::ComputeHash(ControlRig, InShapeActor->ControlName);
5804 Объявляет — const bool bNeedsConstraintPostProcess = ConstraintsCache.HasAnyActiveConstraint(ControlHash, World);
5805 Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > EmptyConstraints;
5806 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> >& Constraints = bNeedsConstraintPostProcess ? ConstraintsCache.Get(ControlHash, World) : EmptyConstraints;
5811 Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
5812 Если (bApplyExplicitRotation)
5814   Вызывает ExplicitRotation.Apply(InGlobalTransform, InContext, bPrintPython, Constraints)
5816 Иначе
5818   Вызывает ControlRig->SetControlGlobalTransform( InShapeActor->ControlName, InGlobalTransform, bNotify, InContext, bUndo, bPrintPython, bFixEulerFlips)
5820   Вызывает EvaluateRigIfAdditive()
5824 Объявляет — FTransform LocalTransform = ControlRig->GetControlLocalTransform(InShapeActor->ControlName);
5826 Объявляет — FControlKeyframeData KeyframeData;
5827 Записывает в KeyframeData.LocalTransform значение LocalTransform
5829 Если (bNeedsConstraintPostProcess)
5831   Если (!bApplyExplicitRotation)
5834     Объявляет — const FTransform WorldTransform = InGlobalTransform * InToWorldTransform;
5836     Объявляет — const TOptional<FTransform> RelativeTransform = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(Constraints, LocalTransform, WorldTransform);
5838     Если (RelativeTransform)
5840       Записывает в LocalTransform значение *RelativeTransform
5841       Записывает в KeyframeData.LocalTransform значение LocalTransform
5842       Записывает в KeyframeData.bConstraintSpace значение true
5845     Объявляет — FRigControlModifiedContext Context = InContext;
5846     Записывает в Context.bConstraintUpdate значение false
5848     Вызывает ControlRig->SetControlLocalTransform(InShapeActor->ControlName, LocalTransform, bNotify, Context, bUndo, bFixEulerFlips)
5849     Вызывает EvaluateRigIfAdditive()
5851   Иначе
5853     Записывает в KeyframeData.bConstraintSpace значение true
5857 Если (bNeedsConstraintPostProcess || ConstraintsCache.HasAnyActiveConstraint(GetHostingSceneComponent(ControlRig), World))
5859   Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
5860   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
5861   Вызывает Controller.EvaluateAllConstraints()
5864 Вызывает Keyframer.Store(ControlHash, MoveTemp(KeyframeData))
```

<a id="sym-46302"></a>

## FControlRigEditMode::SetControlShapeTransform::__anon88e358932002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5788 · function

```
FControlRigEditMode::SetControlShapeTransform::__anon88e358932002()
```

Лямбда AST · строки 5788–5799

```
5787 Захват лямбды — [ControlRig]
5792 Если (ControlRig->IsAdditive())
5794   Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
5795   Объявляет — const TGuardValue<float> AbsoluteTimeGuard(ControlRig->AbsoluteTime, ControlRig->AbsoluteTime);
5796   Объявляет — const TGuardValue<bool> GuardEvaluationType(ControlRig->bEvaluationTriggeredFromInteraction, true);
5797   Вызывает ControlRig->Evaluate_AnyThread()
```

<a id="sym-46303"></a>

## FControlRigEditMode::GetControlShapeTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5867 · function

```
FTransform FControlRigEditMode::GetControlShapeTransform(const AControlRigShapeActor * ShapeActor)
```

AST · строки 5867–5874

```
5869 Если (const UControlRig* ControlRig = ShapeActor->ControlRig.Get())
5871   Возвращает ControlRig->GetControlGlobalTransform(ShapeActor->ControlName)
5873 Возвращает FTransform::Identity
```

<a id="sym-46304"></a>

## FControlRigEditMode::MoveControlShapeLocally

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 5876 · function

```
bool FControlRigEditMode::MoveControlShapeLocally(AControlRigShapeActor * ShapeActor,const FControlRigInteractionTransformContext & InTransformContext,const FTransform & ToWorldTransform,const FTransform & InLocal)
```

AST · строки 5876–6025

```
5880 Если (!ensure(InTransformContext.CanTransform()))
5882   Возвращает false
5885 Объявляет — UControlRig* ControlRig = ShapeActor ? ShapeActor->ControlRig.Get() : nullptr;
5886 Если (!ensure(ControlRig))
5888   Возвращает false
5891 Объявляет — bool bTransformChanged = false;
5893 Объявляет — FTransform CurrentLocalTransform = ControlRig->GetControlLocalTransform(ShapeActor->ControlName);
5895 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
5896 Объявляет — FRigControlElement* Control = Hierarchy ? Hierarchy->Find<FRigControlElement>(ShapeActor->GetElementKey()) : nullptr;
5898 Если (InTransformContext.bRotation)
5900   Объявляет — FQuat CurrentRotation = CurrentLocalTransform.GetRotation();
5902   Объявляет — FQuat DeltaRot = InLocal.GetRotation();
5904   Если (ensure(Control))
5906     Выбор ветви — switch(InTransformContext.Space)
5908       Ветка EControlRigInteractionTransformSpace::World
5909       Ветка EControlRigInteractionTransformSpace::Explicit
5910         Вызывает ensure(false)
5911         Выходит из ближайшего цикла или switch — break;
5912       Ветка EControlRigInteractionTransformSpace::Local
5913         Выходит из ближайшего цикла или switch — break;
5914       Ветка EControlRigInteractionTransformSpace::Parent
5916         Объявляет — const int32 NumParents = Hierarchy->GetNumberOfParents(Control);
5917         Объявляет — const FTransform Global = Hierarchy->GetTransform(Control, ERigTransformType::CurrentGlobal);
5918         Объявляет — const FTransform Parent = NumParents > 0 ? Hierarchy->GetParentTransform(Control, ERigTransformType::CurrentGlobal) : Global;
5920         Объявляет — FTransform RelativeToParent = Global.GetRelativeTransform(Parent);
5921         Записывает в RelativeToParent значение RelativeToParent * DeltaRot
5922         Объявляет — const FTransform NewGlobal = RelativeToParent * Parent;
5924         Записывает в DeltaRot значение NewGlobal.GetRelativeTransform(Global).GetRotation()
5925         Выходит из ближайшего цикла или switch — break;
5930   Записывает в CurrentRotation значение (CurrentRotation * DeltaRot)
5932   Вызывает CurrentLocalTransform.SetRotation(CurrentRotation)
5933   Записывает в bTransformChanged значение true
5936 Если (InTransformContext.bTranslation)
5938   Объявляет — FVector CurrentLocation = CurrentLocalTransform.GetLocation();
5940   Объявляет — FVector Delta = InLocal.GetLocation();
5942   Если (ensure(Control))
5944     Выбор ветви — switch(InTransformContext.Space)
5946       Ветка EControlRigInteractionTransformSpace::World
5947         Вызывает ensure(false)
5948         Выходит из ближайшего цикла или switch — break;
5949       Ветка EControlRigInteractionTransformSpace::Local
5952         Объявляет — const FTransform Global = Hierarchy->GetTransform(Control, ERigTransformType::CurrentGlobal);
5953         Объявляет — const FVector GlobalDelta = Global.TransformVector(Delta);
5954         Объявляет — const FTransform Offset = Hierarchy->GetControlOffsetTransform(Control, ERigTransformType::CurrentGlobal);
5955         Записывает в Delta значение Offset.InverseTransformVector(GlobalDelta)
5956         Выходит из ближайшего цикла или switch — break;
5958       Ветка EControlRigInteractionTransformSpace::Parent
5961         Объявляет — FTransform Parent = FTransform::Identity;
5962         Если (TOptional<FTransform> ConstraintSpace = GetConstraintParentTransform(ControlRig, ShapeActor->ControlName))
5964           Записывает в Parent значение ConstraintSpace->GetRelativeTransform(ToWorldTransform)
5966         Иначе
5968           Объявляет — const int32 NumParents = Hierarchy->GetNumberOfParents(Control);
5969           Записывает в Parent значение NumParents > 0 ? Hierarchy->GetParentTransform(Control, ERigTransformType::CurrentGlobal) : Hierarchy->GetTransform(Control, ERigTransformType::CurrentGlobal)
5973         Объявляет — const FVector GlobalDelta = Parent.TransformVector(Delta);
5974         Объявляет — const FTransform Offset = Hierarchy->GetControlOffsetTransform(Control, ERigTransformType::CurrentGlobal);
5975         Записывает в Delta значение Offset.InverseTransformVector(GlobalDelta)
5976         Выходит из ближайшего цикла или switch — break;
5978       Ветка EControlRigInteractionTransformSpace::Explicit
5981         Выходит из ближайшего цикла или switch — break;
5985     Записывает в CurrentLocation значение CurrentLocation + Delta
5987   Вызывает CurrentLocalTransform.SetLocation(CurrentLocation)
5988   Записывает в bTransformChanged значение true
5991 Если (bTransformChanged)
5993   Записывает в ControlRig->InteractionType значение InteractionType
5994   Вызывает ControlRig->ElementsBeingInteracted.AddUnique(ShapeActor->GetElementKey())
5996   Объявляет — const bool bDeferAutokey = Keyframer.IsEnabled();
5997   Объявляет — const FRigControlModifiedContext Context(bDeferAutokey ? EControlRigSetKey::Never : EControlRigSetKey::DoNotCare);
5998   Вызывает ControlRig->SetControlLocalTransform(ShapeActor->ControlName, CurrentLocalTransform,true, Context, true, /*fix eulers*/ true)
6000   Объявляет — FTransform CurrentTransform = ControlRig->GetControlGlobalTransform(ShapeActor->ControlName);
6001   Записывает в CurrentTransform значение ToWorldTransform * CurrentTransform
6007   Записывает в CurrentTransform значение CurrentTransform.GetRelativeTransform(ShapeActor->OffsetTransform)
6008   Записывает в CurrentTransform значение CurrentTransform * ControlRig->GetHierarchy()->GetGlobalControlOffsetTransform(ShapeActor->GetElementKey(), false)
6013   Вызывает RigsToEvaluateDuringThisTick.AddUnique(ControlRig)
6015   Если (bDeferAutokey)
6017     Объявляет — FControlKeyframeData KeyframeData;
6018     Записывает в KeyframeData.LocalTransform значение ControlRig->GetControlLocalTransform(ShapeActor->ControlName)
6019     Объявляет — const uint32 ControlHash = UTransformableControlHandle::ComputeHash(ControlRig, ShapeActor->ControlName);
6020     Вызывает Keyframer.Store(ControlHash, MoveTemp(KeyframeData))
6024 Возвращает bTransformChanged
```

<a id="sym-46305"></a>

## FControlRigEditMode::MoveControlShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6027 · function

```
void FControlRigEditMode::MoveControlShape(AControlRigShapeActor * ShapeActor,const FControlRigInteractionTransformContext & InTransformContext,const FTransform & ToWorldTransform,const bool bUseLocal,const bool bCalcLocal,FTransform * InOutLocal,TArray<TFunction<void ()>> & OutTasks)
```

AST · строки 6027–6299

```
6032 Если (!ensure(InTransformContext.CanTransform()))
6034   Завершает вызов без значения
6037 Объявляет — UControlRig* ControlRig = ShapeActor ? ShapeActor->ControlRig.Get() : nullptr;
6038 Если (!ensure(ControlRig))
6040   Завершает вызов без значения
6044 Если (!ShapeActor->GetAttachParentActor())
6046   Если (USceneComponent* SceneComponent = GetHostingSceneComponent(ControlRig))
6048     Если (AActor* OwnerActor = SceneComponent->GetOwner())
6053       Объявляет — USceneComponent* ParentComponent = OwnerActor->GetRootComponent();
6054       Если (ParentComponent)
6056         Вызывает ShapeActor->AttachToComponent(ParentComponent, FAttachmentTransformRules::KeepWorldTransform)
6063 Объявляет — bool bTransformChanged = false;
6064 Если (bUseLocal && InOutLocal)
6066   Записывает в bTransformChanged значение MoveControlShapeLocally(ShapeActor, InTransformContext, ToWorldTransform, *InOutLocal)
6067   Если (bTransformChanged)
6069     Завершает вызов без значения
6074 Объявляет — FInteractionDependencyCache& Dependencies = GetInteractionDependencies(ControlRig);
6077 Объявляет — const bool bSolveImmediately = (!bUseLocal && bCalcLocal) || Dependencies.HasDownwardDependencies(ShapeActor->GetElementKey()) || Dependencies.CheckAndUpdateParentsPoseVersion();
6080 Объявляет — const bool bQueueTasks = !bSolveImmediately;
6082 Если (bQueueTasks)
6084   Вызывает RigsToEvaluateDuringThisTick.AddUnique(ControlRig)
6086 Иначе
6088   Вызывает EvaluateRig(ControlRig)
6092 Объявляет — FTransform CurrentTransform;
6093 Объявляет — FRigControlElement* ControlElement = ControlRig->FindControl(ShapeActor->ControlName);
6094 Если (ShapeActor->ProxyComponent.Get())
6097   Объявляет — const FTransform Transform = ControlRig->GetHierarchy()->GetTransform(ControlElement, ERigTransformType::CurrentGlobal);
6098   Вызывает ShapeActor->SetActorTransform(Transform * ToWorldTransform)
6100   Если (const AActor* AttachParentActor = ShapeActor->GetAttachParentActor())
6102     Объявляет — const FTransform& ParentTransform = AttachParentActor->GetTransform();
6103     Записывает в CurrentTransform значение ShapeActor->GetGlobalTransform() * ParentTransform
6105   Иначе
6107     Записывает в CurrentTransform значение ShapeActor->GetGlobalTransform()
6110 Иначе
6115   Записывает в CurrentTransform значение GetControlShapeTransform(ShapeActor) * ToWorldTransform
6117 Объявляет — const FTransform GlobalTransform(CurrentTransform);
6119 Если (InTransformContext.bRotation)
6121   Объявляет — FQuat CurrentRotation = CurrentTransform.GetRotation();
6122   Записывает в CurrentRotation значение (InTransformContext.Rot.Quaternion() * CurrentRotation)
6123   Вызывает CurrentTransform.SetRotation(CurrentRotation)
6124   Записывает в bTransformChanged значение true
6127 Если (InTransformContext.bTranslation)
6129   Объявляет — FVector CurrentLocation = CurrentTransform.GetLocation();
6130   Записывает в CurrentLocation значение CurrentLocation + InTransformContext.Drag
6131   Вызывает CurrentTransform.SetLocation(CurrentLocation)
6132   Записывает в bTransformChanged значение true
6135 Если (InTransformContext.bScale)
6137   Объявляет — FVector CurrentScale = CurrentTransform.GetScale3D();
6138   Записывает в CurrentScale значение CurrentScale + InTransformContext.Scale
6139   Вызывает CurrentTransform.SetScale3D(CurrentScale)
6140   Записывает в bTransformChanged значение true
6143 Если (bTransformChanged)
6145   Записывает в ControlRig->InteractionType значение InteractionType
6146   Вызывает ControlRig->ElementsBeingInteracted.AddUnique(ShapeActor->GetElementKey())
6148   Объявляет — FTransform NewTransform = CurrentTransform.GetRelativeTransform(ToWorldTransform);
6150   Объявляет — FRigControlModifiedContext Context;
6151   Записывает в Context.EventName значение FRigUnit_BeginExecution::EventName
6152   Записывает в Context.bConstraintUpdate значение true
6154   Объявляет — const bool bDeferAutokey = Keyframer.IsEnabled();
6155   Если (bDeferAutokey)
6157     Записывает в Context.SetKey значение EControlRigSetKey::Never
6160   Объявляет — FTransform TransformSpace = FTransform::Identity;
6161   Если (bCalcLocal && InOutLocal)
6163     Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
6164     Записывает в *InOutLocal значение ControlRig->GetControlLocalTransform(ShapeActor->ControlName)
6166     Выбор ветви — switch (InTransformContext.Space)
6168       Ветка EControlRigInteractionTransformSpace::World
6169         Вызывает ensure(false)
6170         Выходит из ближайшего цикла или switch — break;
6171       Ветка EControlRigInteractionTransformSpace::Local
6172         Записывает в TransformSpace значение GlobalTransform
6173         Выходит из ближайшего цикла или switch — break;
6174       Ветка EControlRigInteractionTransformSpace::Parent
6176         Если (TOptional<FTransform> ConstraintSpace = GetConstraintParentTransform(ControlRig, ShapeActor->ControlName))
6178           Записывает в TransformSpace значение *ConstraintSpace
6180         Иначе
6182           Объявляет — const int32 NumParents = Hierarchy->GetNumberOfParents(ControlElement);
6183           Если (NumParents > 0)
6185             Записывает в TransformSpace значение Hierarchy->GetParentTransform(ControlElement, ERigTransformType::CurrentGlobal) * ToWorldTransform
6187           Иначе
6189             Записывает в TransformSpace значение GlobalTransform
6193         Выходит из ближайшего цикла или switch — break;
6194       Ветка EControlRigInteractionTransformSpace::Explicit
6195         Если (ensure(InTransformContext.bTranslation))
6197           Если (TOptional<FTransform> ConstraintSpace = GetConstraintParentTransform(ControlRig, ShapeActor->ControlName))
6199             Записывает в TransformSpace значение *ConstraintSpace
6201           Иначе
6203             Записывает в TransformSpace значение Hierarchy->GetControlOffsetTransform(ControlElement, ERigTransformType::CurrentGlobal) * ToWorldTransform
6206         Выходит из ближайшего цикла или switch — break;
6210   Объявляет — const UWorld* World = ControlRig->GetWorld();
6211   Объявляет — const bool bPrintPythonCommands = World ? World->IsPreviewWorld() : false;
6213   Объявляет — const bool bIsTransientControl = ControlElement ? ControlElement->Settings.bIsTransientControl : false;
6218   Если (bIsTransientControl && World && World->IsPlayInEditor() && !World->IsPaused())
6220     Вызывает ControlRig->GetHierarchy()->SetPose(ControlRig->InputPoseOnDebuggedRig)
6223   Объявляет — const FTransform ToWorldTransformCopy = ToWorldTransform;
6225   Объявляет — const TFunction<void()> SetControlShapeTask = [this, ShapeActor, ControlRig, ControlElement, NewTransform, ToWorldTransformCopy, Context, bPrintPythonCommands, bIsTransientControl, InTransformContext, bQueueTasks]() { //fix flips and do rotation orders only if not additive or fk rig const bool bFixEulerFlips = (!ControlRig->IsAdditive() || ControlRig->IsA<UFKControlRig>()) && InTransformContext.bRotation; SetControlShapeTransform(ShapeActor, NewTransform, ToWorldTransformCopy, Context, bPrintPythonCommands, InTransformContext, bFixEulerFlips); NotifyDrivenControls(ControlRig, ShapeActor->GetElementKey(),Context); if (ControlElement && !bIsTransientControl) { if(bQueueTasks) { RigsToEvaluateDuringThisTick.AddUnique(ControlRig); } else { EvaluateRig(ControlRig); } } };
6246   Объявляет — const TFunction<void()> SetGlobalAndUpdateLocalTask = [ShapeActor, CurrentTransform, ControlRig, bCalcLocal, InOutLocal, InTransformContext, TransformSpace]() { // Don't set the global transform to the shape actor to avoid drifting //ShapeActor->SetGlobalTransform(CurrentTransform); if (bCalcLocal && InOutLocal) { const FTransform NewLocal = ControlRig->GetControlLocalTransform(ShapeActor->ControlName); *InOutLocal = NewLocal.GetRelativeTransform(*InOutLocal); switch (InTransformContext.Space) { case EControlRigInteractionTransformSpace::World: break; case EControlRigInteractionTransformSpace::Local: if (InTransformContext.bTranslation) { InOutLocal->SetLocation(TransformSpace.InverseTransformVector(InTransformContext.Drag)); } break; case EControlRigInteractionTransformSpace::Parent: if (InTransformContext.bTranslation) { InOutLocal->SetLocation(TransformSpace.InverseTransformVector(InTransformContext.Drag)); } if (InTransformContext.bRotation) { FQuat SpaceRotation = TransformSpace.GetRotation(); SpaceRotation = (InTransformContext.Rot.Quaternion() * SpaceRotation); InOutLocal->SetRotation(TransformSpace.InverseTransformRotation(SpaceRotation)); } break; case EControlRigInteractionTransformSpace::Explicit: if (InTransformContext.bTranslation) { InOutLocal->SetLocation(TransformSpace.InverseTransformVector(InTransformContext.Drag)); } break; } } };
6288   Если (bQueueTasks)
6290     Вызывает OutTasks.Add(SetControlShapeTask)
6291     Вызывает OutTasks.Add(SetGlobalAndUpdateLocalTask)
6293   Иначе
6295     Вызывает SetControlShapeTask()
6296     Вызывает SetGlobalAndUpdateLocalTask()
```

<a id="sym-46306"></a>

## FControlRigEditMode::MoveControlShape::__anon88e358932102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6227 · function

```
FControlRigEditMode::MoveControlShape::__anon88e358932102()
```

Лямбда AST · строки 6227–6244

```
6225 Захват лямбды — [this, ShapeActor, ControlRig, ControlElement, NewTransform, ToWorldTransformCopy, Context, bPrintPythonCommands, bIsTransientControl, InTransformContext, bQueueTasks]
6229 Объявляет — const bool bFixEulerFlips = (!ControlRig->IsAdditive() || ControlRig->IsA<UFKControlRig>()) && InTransformContext.bRotation;
6230 Вызывает SetControlShapeTransform(ShapeActor, NewTransform, ToWorldTransformCopy, Context, bPrintPythonCommands, InTransformContext, bFixEulerFlips)
6231 Вызывает NotifyDrivenControls(ControlRig, ShapeActor->GetElementKey(),Context)
6233 Если (ControlElement && !bIsTransientControl)
6235   Если (bQueueTasks)
6237     Вызывает RigsToEvaluateDuringThisTick.AddUnique(ControlRig)
6239   Иначе
6241     Вызывает EvaluateRig(ControlRig)
```

<a id="sym-46307"></a>

## FControlRigEditMode::MoveControlShape::__anon88e358932202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6246 · function

```
FControlRigEditMode::MoveControlShape::__anon88e358932202()
```

Лямбда AST · строки 6246–6286

```
6246 Захват лямбды — [ShapeActor, CurrentTransform, ControlRig, bCalcLocal, InOutLocal, InTransformContext, TransformSpace]
6251 Если (bCalcLocal && InOutLocal)
6253   Объявляет — const FTransform NewLocal = ControlRig->GetControlLocalTransform(ShapeActor->ControlName);
6254   Записывает в *InOutLocal значение NewLocal.GetRelativeTransform(*InOutLocal)
6256   Выбор ветви — switch (InTransformContext.Space)
6258     Ветка EControlRigInteractionTransformSpace::World
6259       Выходит из ближайшего цикла или switch — break;
6260     Ветка EControlRigInteractionTransformSpace::Local
6261       Если (InTransformContext.bTranslation)
6263         Вызывает InOutLocal->SetLocation(TransformSpace.InverseTransformVector(InTransformContext.Drag))
6265       Выходит из ближайшего цикла или switch — break;
6266     Ветка EControlRigInteractionTransformSpace::Parent
6267       Если (InTransformContext.bTranslation)
6269         Вызывает InOutLocal->SetLocation(TransformSpace.InverseTransformVector(InTransformContext.Drag))
6271       Если (InTransformContext.bRotation)
6273         Объявляет — FQuat SpaceRotation = TransformSpace.GetRotation();
6274         Записывает в SpaceRotation значение (InTransformContext.Rot.Quaternion() * SpaceRotation)
6275         Вызывает InOutLocal->SetRotation(TransformSpace.InverseTransformRotation(SpaceRotation))
6277       Выходит из ближайшего цикла или switch — break;
6278     Ветка EControlRigInteractionTransformSpace::Explicit
6279       Если (InTransformContext.bTranslation)
6281         Вызывает InOutLocal->SetLocation(TransformSpace.InverseTransformVector(InTransformContext.Drag))
6283       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-46308"></a>

## FControlRigEditMode::ChangeControlShapeTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6301 · function

```
void FControlRigEditMode::ChangeControlShapeTransform(AControlRigShapeActor * InShapeActor,const FControlRigInteractionTransformContext & InContext,const FTransform & ToWorldTransform)
```

AST · строки 6301–6364

```
6303 Если (!InContext.CanTransform())
6305   Завершает вызов без значения
6308 Объявляет — UControlRig* ControlRig = InShapeActor->ControlRig.Get();
6309 Объявляет — URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr;
6310 Если (!Hierarchy)
6312   Завершает вызов без значения
6315 Объявляет — FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(InShapeActor->GetElementKey());
6316 Если (!ControlElement)
6318   Завершает вызов без значения
6321 Объявляет — FTransform CurrentTransform = Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::CurrentGlobal);
6322 Записывает в CurrentTransform значение CurrentTransform * ToWorldTransform
6324 Если (InContext.bRotation)
6326   Объявляет — FQuat CurrentRotation = CurrentTransform.GetRotation();
6327   Записывает в CurrentRotation значение (InContext.Rot.Quaternion() * CurrentRotation)
6328   Вызывает CurrentTransform.SetRotation(CurrentRotation)
6331 Если (InContext.bTranslation)
6333   Объявляет — FVector CurrentLocation = CurrentTransform.GetLocation();
6334   Записывает в CurrentLocation значение CurrentLocation + InContext.Drag
6335   Вызывает CurrentTransform.SetLocation(CurrentLocation)
6338 Если (InContext.bScale)
6340   Объявляет — FVector CurrentScale = CurrentTransform.GetScale3D();
6341   Записывает в CurrentScale значение CurrentScale + InContext.Scale
6342   Вызывает CurrentTransform.SetScale3D(CurrentScale)
6345 Объявляет — FTransform NewTransform = CurrentTransform.GetRelativeTransform(ToWorldTransform);
6348 Вызывает Hierarchy->SetControlShapeTransform(ControlElement, NewTransform, ERigTransformType::CurrentGlobal, false)
6349 Объявляет — const FTransform CurrentLocalShapeTransform = Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::CurrentLocal);
6351 Вызывает Hierarchy->SetControlShapeTransform(ControlElement, CurrentLocalShapeTransform, ERigTransformType::InitialLocal, true)
6353 Объявляет — FTransform MeshTransform = FTransform::Identity;
6354 Объявляет — FTransform ShapeTransform = CurrentLocalShapeTransform;
6355 Если (const FControlRigShapeDefinition* Gizmo = UControlRigShapeLibrary::GetShapeByName(ControlElement->Settings.ShapeName, ControlRig->GetShapeLibraries(), ControlRig->ShapeLibraryNameMap))
6357   Записывает в MeshTransform значение Gizmo->Transform
6360 Если (UPrimitiveComponent* ProxyComponent = InShapeActor->ProxyComponent.Get())
6362   Вызывает ProxyComponent->SetRelativeTransform(MeshTransform * ShapeTransform)
```

<a id="sym-46309"></a>

## FControlRigEditMode::ModeSupportedByShapeActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6367 · function

```
bool FControlRigEditMode::ModeSupportedByShapeActor(const AControlRigShapeActor * ShapeActor,UE::Widget::EWidgetMode InMode) const
```

AST · строки 6367–6382

```
6369 Если (UControlRig* ControlRig = ShapeActor->ControlRig.Get())
6371   Если (const FRigControlElement* ControlElement = ControlRig->FindControl(ShapeActor->ControlName))
6373     Если (bIsChangingControlShapeTransform)
6375       Возвращает true
6378     Возвращает ControlRigEditMode::Shapes::IsModeSupported(ControlElement->Settings.ControlType, InMode)
6381 Возвращает false
```

<a id="sym-46310"></a>

## FControlRigEditMode::IsControlRigSkelMeshVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6384 · function

```
bool FControlRigEditMode::IsControlRigSkelMeshVisible(const UControlRig * InControlRig) const
```

AST · строки 6384–6399

```
6386 Если (IsInLevelEditor())
6388   Если (InControlRig)
6390     Если (const USceneComponent* SceneComponent = GetHostingSceneComponent(InControlRig))
6392       Объявляет — const AActor* Actor = SceneComponent->GetTypedOuter<AActor>();
6393       Возвращает Actor ? (Actor->IsHiddenEd() == false && SceneComponent->IsVisibleInEditor()) : SceneComponent->IsVisibleInEditor()
6396   Возвращает false
6398 Возвращает true
```

<a id="sym-46311"></a>

## FControlRigEditMode::GetControlShapeFromControlName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6401 · function

```
AControlRigShapeActor * FControlRigEditMode::GetControlShapeFromControlName(UControlRig * InControlRig,const FName & ControlName) const
```

AST · строки 6401–6416

```
6403 Объявляет — const auto* ShapeActors = ControlRigShapeActors.Find(InControlRig);
6404 Если (ShapeActors)
6406   Перебор — for (AControlRigShapeActor* ShapeActor : *ShapeActors)
6408     Если (ShapeActor->ControlName == ControlName)
6410       Возвращает ShapeActor
6415 Возвращает nullptr
```

<a id="sym-46312"></a>

## FControlRigEditMode::AddControlRigInternal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6418 · function

```
void FControlRigEditMode::AddControlRigInternal(UControlRig * InControlRig)
```

AST · строки 6418–6453

```
6420 Вызывает RuntimeControlRigs.AddUnique(InControlRig)
6421 Вызывает LastHierarchyHash.Add(INDEX_NONE)
6422 Вызывает LastShapeLibraryHash.Add(INDEX_NONE)
6424 Вызывает InControlRig->SetControlsVisible(true)
6425 Если (UModularRig* ModularRig = Cast<UModularRig>(InControlRig))
6427   Вызывает ModularRig->ForEachModule([](FRigModuleInstance* Module) { if (UControlRig* Rig = Module->GetRig()) { Rig->SetControlsVisible(true); } return true; })
6436 Вызывает InControlRig->PostInitInstanceIfRequired()
6438 Вызывает InControlRig->GetHierarchy()->OnModified().RemoveAll(this)
6439 Вызывает InControlRig->OnPostConstruction_AnyThread().RemoveAll(this)
6441 Вызывает InControlRig->GetHierarchy()->OnModified().AddSP(this, &FControlRigEditMode::OnHierarchyModified_AnyThread)
6442 Вызывает InControlRig->OnPostConstruction_AnyThread().AddSP(this, &FControlRigEditMode::OnPostConstruction_AnyThread)
6445 Если (WeakSequencer.IsValid())
6447   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
6448   Вызывает Sequencer->ObjectImplicitlyAdded(InControlRig)
6450 Вызывает OnControlRigAddedOrRemovedDelegate.Broadcast(InControlRig, true)
6452 Вызывает UpdateSelectabilityOnSkeletalMeshes(InControlRig, !bShowControlsAsOverlay)
```

<a id="sym-46313"></a>

## FControlRigEditMode::AddControlRigInternal::__anon88e358932302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6428 · function

```
FControlRigEditMode::AddControlRigInternal::__anon88e358932302(FRigModuleInstance* Module)
```

Лямбда AST · строки 6428–6434

```
6427 Захват лямбды — []
6429 Если (UControlRig* Rig = Module->GetRig())
6431   Вызывает Rig->SetControlsVisible(true)
6433 Возвращает true
```

<a id="sym-46314"></a>

## FControlRigEditMode::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6455 · function

```
TArrayView<const TWeakObjectPtr<UControlRig>> FControlRigEditMode::GetControlRigs() const
```

Возвращает результат MakeArrayView с аргументами RuntimeControlRigs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6455–6458

```
6457 Возвращает MakeArrayView(RuntimeControlRigs)
```

<a id="sym-46315"></a>

## FControlRigEditMode::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6460 · function

```
TArrayView<TWeakObjectPtr<UControlRig>> FControlRigEditMode::GetControlRigs()
```

Возвращает результат MakeArrayView с аргументами RuntimeControlRigs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6460–6463

```
6462 Возвращает MakeArrayView(RuntimeControlRigs)
```

<a id="sym-46316"></a>

## FControlRigEditMode::GetControlRigsArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6465 · function

```
TArray<UControlRig * > FControlRigEditMode::GetControlRigsArray(bool bIsVisible)
```

AST · строки 6465–6476

```
6467 Объявляет — TArray < UControlRig*> ControlRigs;
6468 Перебор — for (TWeakObjectPtr<UControlRig> ControlRigPtr : RuntimeControlRigs)
6470   Если (ControlRigPtr.IsValid() && ControlRigPtr.Get() != nullptr && (bIsVisible == false ||ControlRigPtr.Get()->GetControlsVisible()))
6472     Вызывает ControlRigs.Add(ControlRigPtr.Get())
6475 Возвращает ControlRigs
```

<a id="sym-46317"></a>

## FControlRigEditMode::GetControlRigsArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6478 · function

```
TArray<const UControlRig * > FControlRigEditMode::GetControlRigsArray(bool bIsVisible) const
```

AST · строки 6478–6489

```
6480 Объявляет — TArray<const UControlRig*> ControlRigs;
6481 Перебор — for (const TWeakObjectPtr<UControlRig> ControlRigPtr : RuntimeControlRigs)
6483   Если (ControlRigPtr.IsValid() && ControlRigPtr.Get() != nullptr && (bIsVisible == false || ControlRigPtr.Get()->GetControlsVisible()))
6485     Вызывает ControlRigs.Add(ControlRigPtr.Get())
6488 Возвращает ControlRigs
```

<a id="sym-46318"></a>

## FControlRigEditMode::RemoveControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6491 · function

```
void FControlRigEditMode::RemoveControlRig(UControlRig * InControlRig)
```

AST · строки 6491–6543

```
6493 Если (InControlRig == nullptr)
6495   Завершает вызов без значения
6498 Если (!URigVMHost::IsGarbageOrDestroyed(InControlRig))
6500   Вызывает InControlRig->ControlModified().RemoveAll(this)
6501   Если (URigHierarchy* Hierarchy = InControlRig->GetHierarchy())
6503     Вызывает Hierarchy->OnModified().RemoveAll(this)
6505   Вызывает InControlRig->OnPreConstructionForUI_AnyThread().RemoveAll(this)
6506   Вызывает InControlRig->OnPostConstruction_AnyThread().RemoveAll(this)
6509 Объявляет — int32 Index = RuntimeControlRigs.Find(InControlRig);
6510 Объявляет — TStrongObjectPtr<UControlRigEditModeDelegateHelper>* DelegateHelper = DelegateHelpers.Find(InControlRig);
6511 Если (DelegateHelper && DelegateHelper->IsValid())
6513   Вызывает DelegateHelper->Get()->RemoveDelegates()
6514   Вызывает DelegateHelper->Reset()
6515   Вызывает DelegateHelpers.Remove(InControlRig)
6517 Вызывает DestroyShapesActors(InControlRig)
6518 Вызывает ClearOutHidden(InControlRig)
6519 Если (RuntimeControlRigs.IsValidIndex(Index))
6521   Вызывает RuntimeControlRigs.RemoveAt(Index)
6523 Если (LastHierarchyHash.IsValidIndex(Index))
6525   Вызывает LastHierarchyHash.RemoveAt(Index)
6527 Если (LastShapeLibraryHash.IsValidIndex(Index))
6529   Вызывает LastShapeLibraryHash.RemoveAt(Index)
6532 Вызывает ControlRigsToRecreate.Remove(InControlRig)
6535 Если (WeakSequencer.IsValid())
6537   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
6538   Вызывает Sequencer->ObjectImplicitlyRemoved(InControlRig)
6540 Вызывает OnControlRigAddedOrRemovedDelegate.Broadcast(InControlRig, false)
6542 Вызывает UpdateSelectabilityOnSkeletalMeshes(InControlRig, true)
```

<a id="sym-46319"></a>

## FControlRigEditMode::TickManipulatableObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6545 · function

```
void FControlRigEditMode::TickManipulatableObjects(const TArray<TWeakObjectPtr<UControlRig>> & InRigs) const
```

AST · строки 6545–6619

```
6547 Объявляет — auto UpdateSkeletalMeshComponent = [](USkeletalMeshComponent* InSkeletalMeshComponent) { if (InSkeletalMeshComponent && !InSkeletalMeshComponent->IsPostEvaluatingAnimation() && InSkeletalMeshComponent->PoseTickedThisFrame()) { // "Copy Pose from Mesh" requires AnimInstance::PreUpdate() to copy the parent bone transforms. // have to TickAnimation() to ensure that PreUpdate() is called on all anim instances constexpr float DeltaTime = 0.f; constexpr bool bDontNeedValidRootMotion = false; InSkeletalMeshComponent->TickAnimation(DeltaTime, bDontNeedValidRootMotion); InSkeletalMeshComponent->RefreshBoneTransforms(); InSkeletalMeshComponent->RefreshFollowerComponents(); InSkeletalMeshComponent->UpdateComponentToWorld(); InSkeletalMeshComponent->FinalizeBoneTransform(); InSkeletalMeshComponent->MarkRenderTransformDirty(); InSkeletalMeshComponent->MarkRenderDynamicDataDirty(); } };
6567 Объявляет — const TArray<TWeakObjectPtr<UControlRig>>& RigsToTick = InRigs.IsEmpty() ? RuntimeControlRigs : InRigs;
6568 Перебор — for (const TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RigsToTick)
6570   Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
6572     Объявляет — const TGuardValue<bool> GuardEvaluationType(ControlRig->bEvaluationTriggeredFromInteraction, true);
6575     Объявляет — USceneComponent* SceneComponent = GetHostingSceneComponent(ControlRig);
6577     Если (UControlRigComponent* ControlRigComponent = Cast<UControlRigComponent>(SceneComponent))
6579       Вызывает ControlRigComponent->Update()
6581     Иначе
6581       Если (USkeletalMeshComponent* MeshComponent = Cast<USkeletalMeshComponent>(SceneComponent))
6583         Если (!ControlRig->ContainsSimulation())
6592           Объявляет — const AActor* ThisActor = MeshComponent->GetOwner();
6593           Объявляет — TArray<USceneComponent*> ChildrenComponents;
6594           Вызывает MeshComponent->GetChildrenComponents(true, ChildrenComponents)
6595           Объявляет — TInlineComponentArray<USkeletalMeshComponent*> SkeletalMeshesToUpdate;
6596           Вызывает SkeletalMeshesToUpdate.Add(MeshComponent)
6597           Перебор — for (USceneComponent* ChildComponent : ChildrenComponents)
6599             Если (USkeletalMeshComponent* ChildMeshComponent = Cast<USkeletalMeshComponent>(ChildComponent))
6601               Если (ThisActor == ChildMeshComponent->GetOwner())
6603                 Вызывает SkeletalMeshesToUpdate.Add(ChildMeshComponent)
6609           Перебор — for (USkeletalMeshComponent* SkeletalMeshToUpdate : SkeletalMeshesToUpdate)
6611             Вызывает UpdateSkeletalMeshComponent(SkeletalMeshToUpdate)
6618 Вызывает PostPoseUpdate(nullptr, InRigs)
```

<a id="sym-46320"></a>

## FControlRigEditMode::TickManipulatableObjects::__anon88e358932402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6548 · function

```
FControlRigEditMode::TickManipulatableObjects::__anon88e358932402(USkeletalMeshComponent* InSkeletalMeshComponent)
```

Лямбда AST · строки 6548–6565

```
6547 Захват лямбды — []
6549 Если (InSkeletalMeshComponent && !InSkeletalMeshComponent->IsPostEvaluatingAnimation() && InSkeletalMeshComponent->PoseTickedThisFrame())
6554   Объявляет — constexpr float DeltaTime = 0.f;
6555   Объявляет — constexpr bool bDontNeedValidRootMotion = false;
6557   Вызывает InSkeletalMeshComponent->TickAnimation(DeltaTime, bDontNeedValidRootMotion)
6558   Вызывает InSkeletalMeshComponent->RefreshBoneTransforms()
6559   Вызывает InSkeletalMeshComponent->RefreshFollowerComponents()
6560   Вызывает InSkeletalMeshComponent->UpdateComponentToWorld()
6561   Вызывает InSkeletalMeshComponent->FinalizeBoneTransform()
6562   Вызывает InSkeletalMeshComponent->MarkRenderTransformDirty()
6563   Вызывает InSkeletalMeshComponent->MarkRenderDynamicDataDirty()
```

<a id="sym-46321"></a>

## FControlRigEditMode::OnWorldCleanup

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6622 · function

```
void FControlRigEditMode::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 6622–6636

```
6625 Если ((WorldPtr == World) || (Owner && Owner->GetWorld() == World))
6627   Вызывает DestroyShapesActors(nullptr)
6632 Если (WorldPtr == World)
6634   Записывает в WorldPtr значение nullptr
```

<a id="sym-46322"></a>

## FControlRigEditMode::OnEditorClosed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6638 · function

```
void FControlRigEditMode::OnEditorClosed()
```

AST · строки 6638–6642

```
6640 Вызывает ControlRigShapeActors.Reset()
6641 Вызывает ControlRigsToRecreate.Reset()
```

<a id="sym-46323"></a>

## FControlRigEditMode::FMarqueeDragTool::FMarqueeDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6644 · function

```
FControlRigEditMode::FMarqueeDragTool::FMarqueeDragTool()
```

Границы Ctags · строки 6644–6647

```
6646 Пустое тело функции.
```

<a id="sym-46324"></a>

## FControlRigEditMode::FMarqueeDragTool::StartTracking

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6649 · function

```
bool FControlRigEditMode::FMarqueeDragTool::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Границы Ctags · строки 6649–6652

```
6651 Возвращает (DragTool.IsValid() && InViewportClient->GetCurrentWidgetAxis() == EAxisList::None)
```

<a id="sym-46325"></a>

## FControlRigEditMode::FMarqueeDragTool::EndTracking

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6654 · function

```
bool FControlRigEditMode::FMarqueeDragTool::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Границы Ctags · строки 6654–6674

```
6656 Если (!bIsDeletingDragTool)
6659   Объявляет — TGuardValue<bool> RecursionGuard(bIsDeletingDragTool, true);
6662   Если (DragTool.IsValid())
6664     Если (DragTool->IsDragging())
6666       Вызывает DragTool->EndDrag()
6668     Вызывает DragTool.Reset()
6669     Возвращает true
6673 Возвращает false
```

<a id="sym-46326"></a>

## FControlRigEditMode::FMarqueeDragTool::MakeDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6676 · function

```
void FControlRigEditMode::FMarqueeDragTool::MakeDragTool(FEditorViewportClient * InViewportClient)
```

Границы Ctags · строки 6676–6687

```
6678 Вызывает DragTool.Reset()
6679 Если (InViewportClient->IsOrtho())
6681   Записывает в DragTool значение MakeShareable( new FDragTool_ActorBoxSelect(InViewportClient) )
6683 Иначе
6685   Записывает в DragTool значение MakeShareable( new FDragTool_ActorFrustumSelect(InViewportClient) )
```

<a id="sym-46327"></a>

## FControlRigEditMode::FMarqueeDragTool::InputDelta

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6689 · function

```
bool FControlRigEditMode::FMarqueeDragTool::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

Границы Ctags · строки 6689–6711

```
6691 Если (DragTool.IsValid() == false || InViewportClient->GetCurrentWidgetAxis() != EAxisList::None)
6693   Возвращает false
6695 Если (DragTool->IsDragging() == false)
6697   Объявляет — int32 InX = InViewport->GetMouseX();
6698   Объявляет — int32 InY = InViewport->GetMouseY();
6699   Объявляет — FVector2D Start(InX, InY);
6701   Вызывает DragTool->StartDrag(InViewportClient, GEditor->ClickLocation,Start)
6703 Объявляет — const bool bUsingDragTool = UsingDragTool();
6704 Если (bUsingDragTool == false)
6706   Возвращает false
6709 Вызывает DragTool->AddDelta(InDrag)
6710 Возвращает true
```

<a id="sym-46328"></a>

## FControlRigEditMode::FMarqueeDragTool::UsingDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6713 · function

```
bool FControlRigEditMode::FMarqueeDragTool::UsingDragTool() const
```

Границы Ctags · строки 6713–6716

```
6715 Возвращает DragTool.IsValid() && DragTool->IsDragging()
```

<a id="sym-46329"></a>

## FControlRigEditMode::FMarqueeDragTool::Render3DDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6718 · function

```
void FControlRigEditMode::FMarqueeDragTool::Render3DDragTool(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Границы Ctags · строки 6718–6724

```
6720 Если (DragTool.IsValid())
6722   Вызывает DragTool->Render3D(View, PDI)
```

<a id="sym-46330"></a>

## FControlRigEditMode::FMarqueeDragTool::RenderDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6726 · function

```
void FControlRigEditMode::FMarqueeDragTool::RenderDragTool(const FSceneView * View,FCanvas * Canvas)
```

Границы Ctags · строки 6726–6732

```
6728 Если (DragTool.IsValid())
6730   Вызывает DragTool->Render(View, Canvas)
```

<a id="sym-46331"></a>

## FControlRigEditMode::DestroyShapesActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6734 · function

```
void FControlRigEditMode::DestroyShapesActors(UControlRig * InControlRig)
```

AST · строки 6734–6759

```
6736 Объявляет — using namespace ControlRigEditMode::Shapes;
6738 Если (!InControlRig)
6741   Перебор — for(auto& ShapeActors: ControlRigShapeActors)
6743     Вызывает DestroyShapesActorsFromWorld(ShapeActors.Value)
6745   Вызывает ControlRigEditMode::Shapes::ClearOutHidden(nullptr)
6746   Вызывает ControlRigShapeActors.Reset()
6747   Вызывает ControlRigsToRecreate.Reset()
6749   Завершает вызов без значения
6753 Вызывает ControlRigsToRecreate.Remove(InControlRig)
6754 Если (const auto* ShapeActors = ControlRigShapeActors.Find(InControlRig))
6756   Вызывает DestroyShapesActorsFromWorld(*ShapeActors)
6757   Вызывает ControlRigShapeActors.Remove(InControlRig)
```

<a id="sym-46332"></a>

## FControlRigEditMode::GetHostingSceneComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6761 · function

```
USceneComponent * FControlRigEditMode::GetHostingSceneComponent(const UControlRig * ControlRig) const
```

AST · строки 6761–6802

```
6763 Объявляет — const TArrayView<const TWeakObjectPtr<UControlRig>> Rigs = GetControlRigs();
6764 Если (!ControlRig && !Rigs.IsEmpty())
6766   Записывает в ControlRig значение Rigs[0].Get()
6769 Объявляет — const TSharedPtr<IControlRigObjectBinding>& ObjectBinding = ControlRig ? ControlRig->GetObjectBinding() : nullptr;
6770 Объявляет — UObject* BoundObject = ObjectBinding ? ObjectBinding->GetBoundObject() : nullptr;
6771 Если (!BoundObject)
6773   Возвращает nullptr
6776 Если (USceneComponent* BoundSceneComponent = Cast<USceneComponent>(BoundObject))
6778   Возвращает BoundSceneComponent
6781 Если (const USkeleton* BoundSkeleton = Cast<USkeleton>(BoundObject))
6784   Если (WorldPtr && WorldPtr->PersistentLevel)
6786     Объявляет — const TObjectPtr<AActor>* PreviewActor = WorldPtr->PersistentLevel->Actors.FindByPredicate([](const TObjectPtr<AActor>& Actor) { return Actor && Actor->GetClass() == AAnimationEditorPreviewActor::StaticClass(); });
6791     Если (PreviewActor)
6793       Если (UDebugSkelMeshComponent* DebugComponent = (*PreviewActor)->FindComponentByClass<UDebugSkelMeshComponent>())
6795         Возвращает DebugComponent
6801 Возвращает nullptr
```

<a id="sym-46333"></a>

## FControlRigEditMode::GetHostingSceneComponent::__anon88e358932502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6787 · function

```
FControlRigEditMode::GetHostingSceneComponent::__anon88e358932502(const TObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 6787–6789

```
6786 Захват лямбды — []
6788 Возвращает Actor && Actor->GetClass() == AAnimationEditorPreviewActor::StaticClass()
```

<a id="sym-46334"></a>

## FControlRigEditMode::GetHostingSceneComponentTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6804 · function

```
FTransform FControlRigEditMode::GetHostingSceneComponentTransform(const UControlRig * ControlRig) const
```

AST · строки 6804–6851

```
6809 Если (IsInLevelEditor())
6811   Если (ControlRig == nullptr && GetControlRigs().Num() > 0)
6813     Записывает в ControlRig значение GetControlRigs()[0].Get()
6816   Объявляет — USceneComponent* HostingComponent = GetHostingSceneComponent(ControlRig);
6817   Объявляет — FTransform Result = HostingComponent ? HostingComponent->GetComponentTransform() : FTransform::Identity;
6823   Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
6825     Объявляет — const UMovieSceneEntitySystemLinker* EntityLinker = Sequencer->GetEvaluationTemplate().GetEntitySystemLinker();
6827     Если (EntityLinker && HostingComponent)
6829       Объявляет — TArray<IMovieSceneRootMotionOffsetProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneRootMotionOffsetProvider>( IMovieSceneRootMotionOffsetProvider::GetModularFeatureName());
6832       Перебор — for (IMovieSceneRootMotionOffsetProvider* Provider : Providers)
6834         Если (!Provider)
6836           Переходит к следующей итерации — continue;
6838         Объявляет — FTransform Offset = Provider->GetRootMotionOffset(EntityLinker, HostingComponent, ControlRig);
6839         Если (!Offset.Equals(FTransform::Identity))
6841           Записывает в Result значение Offset.Inverse() * Result
6842           Выходит из ближайшего цикла или switch — break;
6848   Возвращает Result
6850 Возвращает FTransform::Identity
```

<a id="sym-46335"></a>

## FControlRigEditMode::OnPoseInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6853 · function

```
void FControlRigEditMode::OnPoseInitialized()
```

Передаёт управление OnAnimSystemInitializedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6853–6856

```
6855 Вызывает OnAnimSystemInitializedDelegate.Broadcast()
```

<a id="sym-46336"></a>

## FControlRigEditMode::PostPoseUpdate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6858 · function

```
void FControlRigEditMode::PostPoseUpdate(const FEditorViewportClient * InViewportClient,const TArray<TWeakObjectPtr<UControlRig>> & InRigs) const
```

AST · строки 6858–6910

```
6860 Если (bDoPostPoseUpdate == false)
6862   Завершает вызов без значения
6865 Объявляет — using namespace ControlRigEditMode::Shapes;
6867 Объявляет — const bool bIsGameView = InViewportClient ? InViewportClient->IsInGameView() : false;
6868 Если (bIsGameView)
6871   Завершает вызов без значения
6874 Объявляет — const bool bAreEditingControlRigDirectly = AreEditingControlRigDirectly();
6875 Объявляет — auto UpdateShapes = [this, bAreEditingControlRigDirectly](const TWeakObjectPtr<UControlRig> WeakControlRig, const TArray<TObjectPtr<AControlRigShapeActor>>& ShapeActors) { if(TStrongObjectPtr<UControlRig> ControlRig = WeakControlRig.Pin()) { const FTransform ComponentTransform = bAreEditingControlRigDirectly ? FTransform::Identity : GetHostingSceneComponentTransform(ControlRig.Get()); FShapeUpdateParams Params(ControlRig.Get(), ComponentTransform, IsControlRigSkelMeshVisible(ControlRig.Get()), IsInLevelEditor(), !IsDisplayControlsEnabled()); for (AControlRigShapeActor* ShapeActor : ShapeActors) { UpdateControlShape(ShapeActor, ControlRig->FindControl(ShapeActor->ControlName), Params); } } };
6889 Если (InRigs.IsEmpty())
6892   Перебор — for (const TPair<TWeakObjectPtr<UControlRig>,TArray<TObjectPtr<AControlRigShapeActor>>>& ShapeActors : ControlRigShapeActors)
6894     Вызывает UpdateShapes(ShapeActors.Key, ShapeActors.Value)
6897 Иначе
6899   Перебор — for (const TWeakObjectPtr<UControlRig>& RigPtr: InRigs)
6901     Если (TStrongObjectPtr<UControlRig> ControlRig = RigPtr.Pin())
6903       Если (const TArray<TObjectPtr<AControlRigShapeActor>>* ShapeActors = ControlRigShapeActors.Find(ControlRig.Get()))
6905         Вызывает UpdateShapes(RigPtr, *ShapeActors)
```

<a id="sym-46337"></a>

## FControlRigEditMode::PostPoseUpdate::__anon88e358932602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6876 · function

```
FControlRigEditMode::PostPoseUpdate::__anon88e358932602(const TWeakObjectPtr<UControlRig> WeakControlRig, const TArray<TObjectPtr<AControlRigShapeActor>>& ShapeActors)
```

Лямбда AST · строки 6876–6887

```
6875 Захват лямбды — [this, bAreEditingControlRigDirectly]
6877 Если (TStrongObjectPtr<UControlRig> ControlRig = WeakControlRig.Pin())
6879   Объявляет — const FTransform ComponentTransform = bAreEditingControlRigDirectly ? FTransform::Identity : GetHostingSceneComponentTransform(ControlRig.Get());
6881   Объявляет — FShapeUpdateParams Params(ControlRig.Get(), ComponentTransform, IsControlRigSkelMeshVisible(ControlRig.Get()), IsInLevelEditor(), !IsDisplayControlsEnabled());
6882   Перебор — for (AControlRigShapeActor* ShapeActor : ShapeActors)
6884     Вызывает UpdateControlShape(ShapeActor, ControlRig->FindControl(ShapeActor->ControlName), Params)
```

<a id="sym-46338"></a>

## FControlRigEditMode::NotifyDrivenControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6912 · function

```
void FControlRigEditMode::NotifyDrivenControls(UControlRig * InControlRig,const FRigElementKey & InKey,const FRigControlModifiedContext & InContext)
```

AST · строки 6912–6933

```
6915 Если (FRigControlElement* ControlElement = InControlRig->GetHierarchy()->Find<FRigControlElement>(InKey))
6917   Если (ControlElement->CanDriveControls())
6919     Объявляет — const bool bFixEulerFlips = InControlRig->IsAdditive() == false ? true : false;
6920     Объявляет — FRigControlModifiedContext Context(InContext);
6921     Записывает в Context.EventName значение FRigUnit_BeginExecution::EventName
6923     Перебор — for(const FRigElementKey& DrivenKey : ControlElement->Settings.DrivenControls)
6925       Если (DrivenKey.Type == ERigElementType::Control)
6927         Объявляет — const FTransform DrivenTransform = InControlRig->GetControlLocalTransform(DrivenKey.Name);
6928         Вызывает InControlRig->SetControlLocalTransform(DrivenKey.Name, DrivenTransform, true, Context, false /*undo*/, bFixEulerFlips)
```

<a id="sym-46339"></a>

## FControlRigEditMode::UpdateSelectabilityOnSkeletalMeshes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6935 · function

```
void FControlRigEditMode::UpdateSelectabilityOnSkeletalMeshes(UControlRig * InControlRig,bool bEnabled)
```

AST · строки 6935–6956

```
6937 Если (const USceneComponent* HostingComponent = GetHostingSceneComponent(InControlRig))
6939   Если (const AActor* HostingOwner = HostingComponent->GetOwner())
6941     Перебор — for(UActorComponent* ActorComponent : HostingOwner->GetComponents())
6943       Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(ActorComponent))
6945         Записывает в SkeletalMeshComponent->bSelectable значение bEnabled
6946         Вызывает SkeletalMeshComponent->MarkRenderStateDirty()
6948       Иначе
6948         Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(ActorComponent))
6950           Записывает в StaticMeshComponent->bSelectable значение bEnabled
6951           Вызывает StaticMeshComponent->MarkRenderStateDirty()
```

<a id="sym-46340"></a>

## FControlRigEditMode::IsViewportHitProxySelectable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6958 · function

```
bool FControlRigEditMode::IsViewportHitProxySelectable(HHitProxy * const InHitProxy) const
```

AST · строки 6958–6976

```
6960 Если (!InHitProxy)
6962   Возвращает false
6965 Если (InHitProxy->IsA(HWidgetAxis::StaticGetType()) || InHitProxy->IsA(HFKRigBoneProxy::StaticGetType()))
6967   Возвращает true
6970 Если (const HActor* const ActorHitProxy = HitProxyCast<HActor>(InHitProxy))
6972   Возвращает IsViewportObjectSelectable(ActorHitProxy->Actor)
6975 Возвращает false
```

<a id="sym-46341"></a>

## FControlRigEditMode::IsViewportObjectSelectable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 6978 · function

```
bool FControlRigEditMode::IsViewportObjectSelectable(UObject * const InObject) const
```

AST · строки 6978–7001

```
6980 Если (!IsInLevelEditor())
6982   Возвращает true
6985 Объявляет — const UControlRigEditModeSettings* const Settings = GetSettings();
6986 Если (!Settings || !Settings->bOnlySelectRigControls)
6988   Возвращает true
6991 Объявляет — const AActor* Actor = Cast<AActor>(InObject);
6992 Если (!Actor)
6994   Если (const UActorComponent* const ActorComponent = Cast<UActorComponent>(InObject))
6996     Записывает в Actor значение ActorComponent->GetOwner()
7000 Возвращает !Actor || Actor->IsA<AControlRigShapeActor>()
```

<a id="sym-46342"></a>

## FControlRigEditMode::SetOnlySelectRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7003 · function

```
void FControlRigEditMode::SetOnlySelectRigControls(bool Val)
```

AST · строки 7003–7008

```
7005 Объявляет — UControlRigEditModeSettings* Settings = GetMutableSettings();
7006 Записывает в Settings->bOnlySelectRigControls значение Val
7007 Вызывает Settings->SaveConfig()
```

<a id="sym-46343"></a>

## FControlRigEditMode::GetOnlySelectRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7010 · function

```
bool FControlRigEditMode::GetOnlySelectRigControls() const
```

AST · строки 7010–7014

```
7012 Объявляет — const UControlRigEditModeSettings* Settings = GetSettings();
7013 Возвращает Settings->bOnlySelectRigControls
```

<a id="sym-46344"></a>

## GetControlRigsWithSelectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7016 · function

```
TArray<UControlRig * > GetControlRigsWithSelectedControls(const TArray<UControlRig * > & InControlRigs)
```

AST · строки 7016–7027

```
7018 Объявляет — TArray<UControlRig*> SelectedControlRigs;
7019 Перебор — for (UControlRig* ControlRig : InControlRigs)
7021   Если (ControlRig && ControlRig->CurrentControlSelection().Num() > 0)
7023     Вызывает SelectedControlRigs.Add(ControlRig)
7026 Возвращает SelectedControlRigs
```

<a id="sym-46345"></a>

## FControlRigEditMode::SelectMirroredControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7030 · function

```
void FControlRigEditMode::SelectMirroredControls()
```

AST · строки 7030–7052

```
7032 Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsArray(false);
7033 Записывает в ControlRigs значение GetControlRigsWithSelectedControls(ControlRigs)
7034 Если (ControlRigs.Num() == 0)
7036   Завершает вызов без значения
7039 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectMirroredControls", "Select Mirrored Controls"), !GIsTransacting);
7040 Объявляет — FGCScopeGuard Guard;
7041 Объявляет — UControlRigPoseAsset* TempPose = NewObject<UControlRigPoseAsset>(GetTransientPackage(), NAME_None);
7043 Перебор — for (UControlRig* ControlRig : ControlRigs)
7045   Если (ControlRig)
7047     Вызывает ControlRig->Modify()
7048     Вызывает TempPose->SavePose(ControlRig, false, false/*bSaveValues*/)
7049     Вызывает TempPose->SelectControls(ControlRig, true)
```

<a id="sym-46346"></a>

## FControlRigEditMode::AddMirroredControlsToSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7055 · function

```
void FControlRigEditMode::AddMirroredControlsToSelection()
```

AST · строки 7055–7076

```
7057 Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsArray(false);
7058 Записывает в ControlRigs значение GetControlRigsWithSelectedControls(ControlRigs)
7059 Если (ControlRigs.Num() == 0)
7061   Завершает вызов без значения
7064 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("AddMirroredControlsToSelection", "Add Mirrored Controls to Selection"), !GIsTransacting);
7065 Объявляет — FGCScopeGuard Guard;
7066 Объявляет — UControlRigPoseAsset* TempPose = NewObject<UControlRigPoseAsset>(GetTransientPackage(), NAME_None);
7067 Перебор — for (UControlRig* ControlRig : ControlRigs)
7069   Если (ControlRig)
7071     Вызывает ControlRig->Modify()
7072     Вызывает TempPose->SavePose(ControlRig, false, false/*bSaveValues*/)
7073     Вызывает TempPose->SelectControls(ControlRig, true, false)
```

<a id="sym-46347"></a>

## FControlRigEditMode::MirrorSelectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7079 · function

```
void FControlRigEditMode::MirrorSelectedControls()
```

AST · строки 7079–7100

```
7081 Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsArray(false);
7082 Записывает в ControlRigs значение GetControlRigsWithSelectedControls(ControlRigs)
7083 Если (ControlRigs.Num() == 0)
7085   Завершает вызов без значения
7087 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("MirrorSelectedControls", "Mirror Selected Controls"), !GIsTransacting);
7088 Объявляет — FGCScopeGuard Guard;
7089 Объявляет — UControlRigPoseAsset* TempPose = NewObject<UControlRigPoseAsset>(GetTransientPackage(), NAME_None);
7091 Перебор — for (UControlRig* ControlRig : ControlRigs)
7093   Если (ControlRig)
7095     Вызывает ControlRig->Modify()
7096     Вызывает TempPose->SavePose(ControlRig, true)
7097     Вызывает TempPose->PastePose(ControlRig, /*setkey*/false, true)
```

<a id="sym-46348"></a>

## FControlRigEditMode::MirrorUnselectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7103 · function

```
void FControlRigEditMode::MirrorUnselectedControls()
```

AST · строки 7103–7126

```
7105 Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsArray(false);
7106 Записывает в ControlRigs значение GetControlRigsWithSelectedControls(ControlRigs)
7107 Если (ControlRigs.Num() == 0)
7109   Завершает вызов без значения
7111 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("MirrorSelectedControls", "Mirror Selected Controls"), !GIsTransacting);
7112 Объявляет — FGCScopeGuard Guard;
7113 Объявляет — UControlRigPoseAsset* TempPose = NewObject<UControlRigPoseAsset>(GetTransientPackage(), NAME_None);
7115 Перебор — for (UControlRig* ControlRig : ControlRigs)
7117   Если (ControlRig)
7119     Вызывает ControlRig->Modify()
7120     Вызывает TempPose->SavePose(ControlRig, false)
7121     Вызывает TempPose->SelectControls(ControlRig, true)
7122     Вызывает TempPose->PastePose(ControlRig, /*setkey*/false, true)
7123     Вызывает TempPose->SelectControls(ControlRig, false)
```

<a id="sym-46349"></a>

## FControlRigEditMode::SelectAllControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7129 · function

```
void FControlRigEditMode::SelectAllControls()
```

AST · строки 7129–7149

```
7131 Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsArray(false);
7132 Записывает в ControlRigs значение GetControlRigsWithSelectedControls(ControlRigs)
7133 Если (ControlRigs.Num() == 0)
7135   Завершает вызов без значения
7137 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectAllControls", "Select All Controls"), !GIsTransacting);
7138 Объявляет — FGCScopeGuard Guard;
7139 Объявляет — UControlRigPoseAsset* TempPose = NewObject<UControlRigPoseAsset>(GetTransientPackage(), NAME_None);
7140 Перебор — for (UControlRig* ControlRig : ControlRigs)
7142   Если (ControlRig)
7144     Вызывает ControlRig->Modify()
7145     Вызывает TempPose->SavePose(ControlRig, true, false/*bSaveValues*/)
7146     Вызывает TempPose->SelectControls(ControlRig)
```

<a id="sym-46350"></a>

## FControlRigEditMode::SavePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7152 · function

```
void FControlRigEditMode::SavePose(int32 PoseNum)
```

AST · строки 7152–7167

```
7154 Если (StoredPose)
7156   Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsArray(false);
7157   Записывает в ControlRigs значение GetControlRigsWithSelectedControls(ControlRigs)
7158   Перебор — for (UControlRig* ControlRig : ControlRigs)
7160     Если (ControlRig)
7162       Вызывает StoredPose->SavePose(ControlRig, false)
7163       Завершает вызов без значения
```

<a id="sym-46351"></a>

## FControlRigEditMode::SelectPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7170 · function

```
void FControlRigEditMode::SelectPose(bool bMirror,int32 PoseNum)
```

AST · строки 7170–7202

```
7172 Если (StoredPose)
7174   Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsArray(false);
7175   Если (ControlRigs.Num() < 0)
7177     Завершает вызов без значения
7179   Иначе
7179     Если (ControlRigs.Num() == 1 && ControlRigs[0])
7181       Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectPoseControls", "Select Pose Controls"), !GIsTransacting);
7182       Вызывает ControlRigs[0]->Modify()
7183       Вызывает StoredPose->SelectControls(ControlRigs[0], bMirror)
7184       Завершает вызов без значения
7186   Записывает в ControlRigs значение GetControlRigsWithSelectedControls(ControlRigs)
7187   Если (ControlRigs.Num() == 0)
7189     Завершает вызов без значения
7191   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectPoseControls", "Select Pose Controls"), !GIsTransacting);
7193   Перебор — for (UControlRig* ControlRig : ControlRigs)
7195     Если (ControlRig)
7197       Вызывает ControlRig->Modify()
7198       Вызывает StoredPose->SelectControls(ControlRig, bMirror)
```

<a id="sym-46352"></a>

## FControlRigEditMode::PastePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7205 · function

```
void FControlRigEditMode::PastePose(bool bMirror,int32 PoseNum)
```

AST · строки 7205–7226

```
7207 Если (StoredPose)
7209   Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsArray(false);
7210   Записывает в ControlRigs значение GetControlRigsWithSelectedControls(ControlRigs)
7211   Если (ControlRigs.Num() == 0)
7213     Завершает вызов без значения
7215   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("PastePose", "Paste Pose"), !GIsTransacting);
7216   Перебор — for (UControlRig* ControlRig : ControlRigs)
7218     Если (ControlRig)
7220       Вызывает ControlRig->Modify()
7221       Вызывает StoredPose->PastePose(ControlRig,/*setkey*/false, bMirror)
7222       Завершает вызов без значения
```

<a id="sym-46353"></a>

## FControlRigEditMode::GetSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7228 · function

```
const UControlRigEditModeSettings * FControlRigEditMode::GetSettings() const
```

AST · строки 7228–7235

```
7230 Если (!WeakSettings.IsValid())
7232   Записывает в WeakSettings значение GetMutableDefault<UControlRigEditModeSettings>()
7234 Возвращает WeakSettings.Get()
```

<a id="sym-46354"></a>

## FControlRigEditMode::GetMutableSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7237 · function

```
UControlRigEditModeSettings * FControlRigEditMode::GetMutableSettings() const
```

AST · строки 7237–7244

```
7239 Если (!WeakSettings.IsValid())
7241   Записывает в WeakSettings значение GetMutableDefault<UControlRigEditModeSettings>()
7243 Возвращает WeakSettings.Get()
```

<a id="sym-46355"></a>

## FControlRigEditMode::GetRotationContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7246 · function

```
FRotationContext & FControlRigEditMode::GetRotationContext() const
```

Границы Ctags · строки 7246–7250

```
7248 Объявляет — static FRotationContext DefaultContext;
7249 Возвращает WeakGizmoContext.IsValid() ? WeakGizmoContext->RotationContext : DefaultContext
```

<a id="sym-46356"></a>

## FControlRigEditMode::UpdateRotationContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7252 · function

```
void FControlRigEditMode::UpdateRotationContext()
```

AST · строки 7252–7308

```
7254 Если (!WeakGizmoContext.IsValid())
7256   Завершает вызов без значения
7259 Объявляет — FRotationContext& RotationContext = GetRotationContext();
7260 Записывает в RotationContext значение FRotationContext()
7262 Объявляет — const bool bIsExplicitRotation = GetCoordSystemSpace() == COORD_Explicit;
7263 Объявляет — const bool bRotating = GetModeManager()->GetWidgetMode() == UE::Widget::EWidgetMode::WM_Rotate;
7264 Записывает в RotationContext.bUseExplicitRotator значение bIsExplicitRotation && bRotating
7266 Если (!RotationContext.bUseExplicitRotator)
7268   Завершает вызов без значения
7271 Перебор — for (const auto& [WeakControlRig, Shapes] : ControlRigShapeActors)
7273   Если (TStrongObjectPtr<UControlRig> ControlRig = WeakControlRig.Pin())
7275     Если (const URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr)
7277       Если (Hierarchy->UsesPreferredEulerAngles())
7279         Перебор — for (const AControlRigShapeActor* ShapeActor : Shapes)
7281           Если (ShapeActor->IsEnabled() && ShapeActor->IsSelected())
7283             Объявляет — FRigControlElement* Control = ControlRig->FindControl(ShapeActor->ControlName);
7284             Объявляет — const bool bUsePreferredRotationOrder = Hierarchy->GetUsePreferredRotationOrder(Control);
7286             Записывает в RotationContext.RotationOrder значение bUsePreferredRotationOrder ? Hierarchy->GetControlPreferredEulerRotationOrder(Control) : EEulerRotationOrder::XYZ
7287             Записывает в RotationContext.Rotation значение Hierarchy->GetControlPreferredRotator(Control)
7289             Если (TOptional<FTransform> ConstraintSpace = GetConstraintParentTransform(ControlRig.Get(), ShapeActor->ControlName))
7291               Записывает в RotationContext.Offset значение *ConstraintSpace
7293             Иначе
7295               Объявляет — const FTransform Offset = Hierarchy->GetControlOffsetTransform(Control, ERigTransformType::CurrentGlobal);
7296               Объявляет — const FTransform ComponentTransform = GetHostingSceneComponentTransform(ControlRig.Get());
7297               Записывает в RotationContext.Offset значение Offset * ComponentTransform
7301             Завершает вызов без значения
```

<a id="sym-46357"></a>

## FControlRigEditMode::GetInteractionDependencies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7310 · function

```
FInteractionDependencyCache & FControlRigEditMode::GetInteractionDependencies(UControlRig * InControlRig)
```

Границы Ctags · строки 7310–7382

```
7312 Если (FInteractionDependencyCache* DependencyCache = InteractionDependencies.Find(InControlRig))
7314   Возвращает *DependencyCache
7317 Объявляет — static FInteractionDependencyCache DummyDependencies;
7319 Если (const TArray<TObjectPtr<AControlRigShapeActor>>* ShapeActors = ControlRigShapeActors.Find(InControlRig))
7321   Объявляет — URigHierarchy* Hierarchy = InControlRig->GetHierarchy();
7324   Объявляет — TArray<FRigControlElement*> SelectedControls;
7325   Перебор — for (const TObjectPtr<AControlRigShapeActor>& ShapeActor: *ShapeActors)
7327     Если (ShapeActor && ShapeActor->IsEnabled() && ShapeActor->IsSelected())
7329       Если (FRigControlElement* Control = Hierarchy->Find<FRigControlElement>(ShapeActor->GetElementKey()))
7331         Вызывает SelectedControls.Add(Control)
7336   Если (SelectedControls.IsEmpty())
7338     Возвращает DummyDependencies
7342   Объявляет — FInteractionDependencyCache& NewDependency = InteractionDependencies.Add(InControlRig);
7343   Записывает в NewDependency.WeakHierarchy значение Hierarchy
7346   Объявляет — const FRigDependenciesProviderForControlRig DependencyProvider(InControlRig);
7348   Цикл — for (int32 Index = 0; Index < SelectedControls.Num(); ++Index)
7350     Объявляет — FRigControlElement* Control = SelectedControls[Index];
7351     Цикл — for (int32 NextIndex = Index+1; NextIndex < SelectedControls.Num(); ++NextIndex)
7353       Объявляет — FRigControlElement* OtherControl = SelectedControls[NextIndex];
7354       Если (Hierarchy->IsParentedTo(Control, OtherControl, DependencyProvider))
7356         Вызывает NewDependency.Parents.Add(OtherControl->GetKey())
7357         Вызывает NewDependency.Children.Add(Control->GetKey())
7359       Иначе
7359         Если (Hierarchy->IsParentedTo(OtherControl, Control, DependencyProvider))
7361           Вызывает NewDependency.Parents.Add(Control->GetKey())
7362           Вызывает NewDependency.Children.Add(OtherControl->GetKey())
7367     Объявляет — const FRigBaseElementParentArray Parents = Hierarchy->GetParents(Control);
7368     Вызывает NewDependency.ParentsPoseVersion.Reserve(Parents.Num())
7369     Перебор — for (const FRigBaseElement* Parent: Parents)
7371       Если (const FRigTransformElement* TransformParent = Cast<FRigTransformElement>(Parent))
7373         Записывает в NewDependency.ParentsPoseVersion.FindOrAdd(Parent->GetIndex()) значение Hierarchy->GetPoseVersion(TransformParent)
7378   Возвращает NewDependency
7381 Возвращает DummyDependencies
```

<a id="sym-46358"></a>

## FDetailKeyFrameCacheAndHandler::IsPropertyKeyable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7388 · function

```
bool FDetailKeyFrameCacheAndHandler::IsPropertyKeyable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 7388–7484

```
7390 Объявляет — const FProperty* Property = InPropertyHandle.GetProperty();
7391 Если (!InObjectClass || !Property)
7393   Возвращает false
7395 Объявляет — const FName PropertyName = Property->GetFName();
7397 Объявляет — TArray<UObject*> OuterObjects;
7398 Вызывает InPropertyHandle.GetOuterObjects(OuterObjects)
7399 Перебор — for (UObject* OuterObject : OuterObjects)
7401   Если (UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(OuterObject))
7403     Объявляет — UControlRig* ControlRig = Proxy->GetControlRig();
7404     Объявляет — FRigControlElement* ControlElement = Proxy->GetControlElement();
7406     Если (ControlRig && ControlElement)
7408       Если (!ControlRig->GetHierarchy()->IsAnimatable(ControlElement))
7410         Возвращает false
7416 Если (InObjectClass->IsChildOf(UAnimLayer::StaticClass()))
7418   Возвращает true
7421 Если (InObjectClass->IsChildOf(UAnimDetailsProxyTransform::StaticClass()) && (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location) || PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation) || PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale)))
7426   Возвращает true
7429 Если (InObjectClass->IsChildOf(UAnimDetailsProxyLocation::StaticClass()) && PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyLocation, Location))
7432   Возвращает true
7435 Если (InObjectClass->IsChildOf(UAnimDetailsProxyRotation::StaticClass()) && PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyRotation, Rotation))
7438   Возвращает true
7441 Если (InObjectClass->IsChildOf(UAnimDetailsProxyScale::StaticClass()) && PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyScale, Scale))
7444   Возвращает true
7447 Если (InObjectClass->IsChildOf(UAnimDetailsProxyVector2D::StaticClass()) && PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyVector2D, Vector2D))
7450   Возвращает true
7453 Если (InObjectClass->IsChildOf(UAnimDetailsProxyInteger::StaticClass()) && PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyInteger, Integer))
7456   Возвращает true
7459 Если (InObjectClass->IsChildOf(UAnimDetailsProxyEnum::StaticClass()) && PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyEnum, Enum))
7462   Возвращает true
7465 Если (InObjectClass->IsChildOf(UAnimDetailsProxyBool::StaticClass()) && PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyBool, Bool))
7468   Возвращает true
7471 Если (InObjectClass->IsChildOf(UAnimDetailsProxyFloat::StaticClass()) && PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyFloat, Float))
7474   Возвращает true
7477 Объявляет — FCanKeyPropertyParams CanKeyPropertyParams(InObjectClass, InPropertyHandle);
7478 Если (WeakSequencer.IsValid() && WeakSequencer.Pin()->CanKeyProperty(CanKeyPropertyParams))
7480   Возвращает true
7483 Возвращает false
```

<a id="sym-46359"></a>

## FDetailKeyFrameCacheAndHandler::IsPropertyKeyingEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7486 · function

```
bool FDetailKeyFrameCacheAndHandler::IsPropertyKeyingEnabled() const
```

AST · строки 7486–7494

```
7488 Если (WeakSequencer.IsValid() && WeakSequencer.Pin()->GetFocusedMovieSceneSequence())
7490   Возвращает true
7493 Возвращает false
```

<a id="sym-46360"></a>

## FDetailKeyFrameCacheAndHandler::IsPropertyAnimated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7496 · function

```
bool FDetailKeyFrameCacheAndHandler::IsPropertyAnimated(const IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

AST · строки 7496–7515

```
7498 Если (WeakSequencer.IsValid() && WeakSequencer.Pin()->GetFocusedMovieSceneSequence())
7500   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
7501   Объявляет — constexpr bool bCreateHandleIfMissing = false;
7502   Объявляет — FGuid ObjectHandle = Sequencer->GetHandleToObject(ParentObject, bCreateHandleIfMissing);
7503   Если (ObjectHandle.IsValid())
7505     Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
7506     Объявляет — FProperty* Property = PropertyHandle.GetProperty();
7507     Объявляет — TSharedRef<FPropertyPath> PropertyPath = FPropertyPath::CreateEmpty();
7508     Вызывает PropertyPath->AddProperty(FPropertyInfo(Property))
7509     Объявляет — FName PropertyName(*PropertyPath->ToString(TEXT(".")));
7510     Объявляет — TSubclassOf<UMovieSceneTrack> TrackClass;
7511     Возвращает MovieScene->FindTrack(TrackClass, ObjectHandle, PropertyName) != nullptr
7514 Возвращает false
```

<a id="sym-46361"></a>

## FDetailKeyFrameCacheAndHandler::OnKeyPropertyClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7517 · function

```
void FDetailKeyFrameCacheAndHandler::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

AST · строки 7517–7542

```
7519 Если (!WeakSequencer.IsValid() || !WeakSequencer.Pin()->IsAllowedToChange())
7521   Завершает вызов без значения
7523 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("KeyAttribute", "Key Attribute"), !GIsTransacting);
7524 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
7526 Объявляет — TArray<UObject*> Objects;
7527 Вызывает KeyedPropertyHandle.GetOuterObjects(Objects)
7528 Перебор — for (UObject* Object : Objects)
7530   Если (Object)
7532     Если (UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(Object))
7534       Вызывает Proxy->SetKey(KeyedPropertyHandle)
7536     Иначе
7536       Если (UAnimLayer* AnimLayer = (Object->GetTypedOuter<UAnimLayer>()))
7538         Вызывает AnimLayer->SetKey(SequencerPtr, KeyedPropertyHandle)
```

<a id="sym-46362"></a>

## FDetailKeyFrameCacheAndHandler::GetPropertyKeyedStatus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7544 · function

```
EPropertyKeyedStatus FDetailKeyFrameCacheAndHandler::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

AST · строки 7544–7596

```
7546 Если (WeakSequencer.IsValid() == false)
7548   Возвращает EPropertyKeyedStatus::NotKeyed
7551 Если (const EPropertyKeyedStatus* ExistingKeyedStatus = CachedPropertyKeyedStatusMap.Find(&PropertyHandle))
7553   Возвращает *ExistingKeyedStatus
7557 Объявляет — IPropertyHandle* NotConst = const_cast<IPropertyHandle*>(&PropertyHandle);
7558 Вызывает NotConst->NotifyPostChange(EPropertyChangeType::ToggleEditable)
7561 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
7562 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr->GetFocusedMovieSceneSequence();
7563 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
7565 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
7566 Если (!MovieScene)
7568   Возвращает KeyedStatus
7571 Объявляет — TArray<UObject*> OuterObjects;
7572 Вызывает PropertyHandle.GetOuterObjects(OuterObjects)
7573 Если (OuterObjects.IsEmpty())
7575   Возвращает EPropertyKeyedStatus::NotKeyed
7578 Перебор — for (UObject* Object : OuterObjects)
7580   Если (Object)
7582     Если (UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(Object))
7584       Записывает в KeyedStatus значение FMath::Max(KeyedStatus, Proxy->GetPropertyKeyedStatus(PropertyHandle))
7586     Иначе
7586       Если (UAnimLayer* AnimLayer = (Object->GetTypedOuter<UAnimLayer>()))
7588         Записывает в KeyedStatus значение FMath::Max(KeyedStatus, AnimLayer->GetPropertyKeyedStatus(SequencerPtr, PropertyHandle))
7593 Вызывает CachedPropertyKeyedStatusMap.Add(&PropertyHandle, KeyedStatus)
7595 Возвращает KeyedStatus
```

<a id="sym-46363"></a>

## FDetailKeyFrameCacheAndHandler::SetDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7598 · function

```
void FDetailKeyFrameCacheAndHandler::SetDelegates(TWeakPtr<ISequencer> & InWeakSequencer,FControlRigEditMode * InEditMode)
```

AST · строки 7598–7610

```
7600 Записывает в WeakSequencer значение InWeakSequencer
7601 Записывает в EditMode значение InEditMode
7602 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
7604   Вызывает Sequencer->OnMovieSceneDataChanged().AddRaw(this, &FDetailKeyFrameCacheAndHandler::OnMovieSceneDataChanged)
7605   Вызывает Sequencer->OnGlobalTimeChanged().AddRaw(this, &FDetailKeyFrameCacheAndHandler::OnGlobalTimeChanged)
7606   Вызывает Sequencer->OnEndScrubbingEvent().AddRaw(this, &FDetailKeyFrameCacheAndHandler::ResetCachedData)
7607   Вызывает Sequencer->OnChannelChangedWithTime().AddRaw(this, &FDetailKeyFrameCacheAndHandler::OnChannelChangedWithTime)
7608   Вызывает Sequencer->OnStopEvent().AddRaw(this, &FDetailKeyFrameCacheAndHandler::ResetCachedData)
```

<a id="sym-46364"></a>

## FDetailKeyFrameCacheAndHandler::UnsetDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7612 · function

```
void FDetailKeyFrameCacheAndHandler::UnsetDelegates()
```

AST · строки 7612–7622

```
7614 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
7616   Вызывает Sequencer->OnMovieSceneDataChanged().RemoveAll(this)
7617   Вызывает Sequencer->OnGlobalTimeChanged().RemoveAll(this)
7618   Вызывает Sequencer->OnEndScrubbingEvent().RemoveAll(this)
7619   Вызывает Sequencer->OnChannelChangedWithTime().RemoveAll(this)
7620   Вызывает Sequencer->OnStopEvent().RemoveAll(this)
```

<a id="sym-46365"></a>

## FDetailKeyFrameCacheAndHandler::OnGlobalTimeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7624 · function

```
void FDetailKeyFrameCacheAndHandler::OnGlobalTimeChanged()
```

AST · строки 7624–7632

```
7627 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
7628 Если (Sequencer.IsValid() && Sequencer->GetPlaybackStatus() != EMovieScenePlayerStatus::Playing)
7630   Вызывает ResetCachedData()
```

<a id="sym-46366"></a>

## FDetailKeyFrameCacheAndHandler::OnMovieSceneDataChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7634 · function

```
void FDetailKeyFrameCacheAndHandler::OnMovieSceneDataChanged(EMovieSceneDataChangeType DataChangeType)
```

AST · строки 7634–7644

```
7636 Если (DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemAdded || DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemRemoved || DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemsChanged || DataChangeType == EMovieSceneDataChangeType::ActiveMovieSceneChanged || DataChangeType == EMovieSceneDataChangeType::RefreshAllImmediately)
7642   Вызывает ResetCachedData()
```

<a id="sym-46367"></a>

## FDetailKeyFrameCacheAndHandler::OnChannelChangedWithTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7646 · function

```
void FDetailKeyFrameCacheAndHandler::OnChannelChangedWithTime(const TArray<FFrameNumber> &,const FMovieSceneChannelMetaData *,UMovieSceneSection *)
```

Передаёт управление ResetCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7646–7649

```
7648 Вызывает ResetCachedData()
```

<a id="sym-46368"></a>

## FDetailKeyFrameCacheAndHandler::ResetCachedData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7651 · function

```
void FDetailKeyFrameCacheAndHandler::ResetCachedData()
```

AST · строки 7651–7655

```
7653 Вызывает CachedPropertyKeyedStatusMap.Reset()
7654 Записывает в bValuesDirty значение true
```

<a id="sym-46369"></a>

## FDetailKeyFrameCacheAndHandler::UpdateIfDirty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7657 · function

```
void FDetailKeyFrameCacheAndHandler::UpdateIfDirty()
```

AST · строки 7657–7672

```
7659 Если (bValuesDirty == true)
7661   Если (FMovieSceneConstraintChannelHelper::bDoNotCompensate == false)
7663     Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
7664     Если (ProxyManager)
7666       Вызывает ProxyManager->RequestUpdateProxyValues()
7669     Записывает в bValuesDirty значение false
```

<a id="sym-46370"></a>

## FControlRigEditMode::FPendingControlRigEvaluator::~FPendingControlRigEvaluator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7674 · function

```
FControlRigEditMode::FPendingControlRigEvaluator::~FPendingControlRigEvaluator()
```

Границы Ctags · строки 7674–7684

```
7676 Если (--EditMode->RigEvaluationBracket == 0)
7678   Перебор — for(UControlRig* ControlRig : EditMode->RigsToEvaluateDuringThisTick)
7680     Вызывает FControlRigEditMode::EvaluateRig(ControlRig)
7682   Вызывает EditMode->RigsToEvaluateDuringThisTick.Reset()
```

<a id="sym-46371"></a>

## FControlRigEditMode::EvaluateRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7686 · function

```
void FControlRigEditMode::EvaluateRig(UControlRig * InControlRig)
```

AST · строки 7686–7694

```
7688 Если (InControlRig)
7690   Объявляет — const TGuardValue<float> AbsoluteTimeGuard(InControlRig->AbsoluteTime, InControlRig->AbsoluteTime);
7691   Объявляет — const TGuardValue<bool> GuardEvaluationType(InControlRig->bEvaluationTriggeredFromInteraction, true);
7692   Вызывает InControlRig->Evaluate_AnyThread()
```

<a id="sym-46372"></a>

## FControlRigEditMode::GetConstraintParentTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7696 · function

```
TOptional<FTransform> FControlRigEditMode::GetConstraintParentTransform(const UControlRig * InControlRig,const FName & InControlName) const
```

AST · строки 7696–7712

```
7698 Объявляет — static const TOptional<FTransform> Dummy;
7700 Если (IsInLevelEditor())
7702   Если (!InControlRig || InControlName == NAME_None)
7704     Возвращает Dummy
7707   Объявляет — const uint32 ControlHash = UTransformableControlHandle::ComputeHash(InControlRig, InControlName);
7708   Возвращает ConstraintsCache.GetParentTransform(ControlHash, InControlRig->GetWorld())
7711 Возвращает Dummy
```

<a id="sym-46373"></a>

## FControlRigEditMode::HandleActorMoving

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7714 · function

```
void FControlRigEditMode::HandleActorMoving(AActor * InMovedActor)
```

AST · строки 7714–7736

```
7716 Если (!bUpdateNonInteractingRigs && InMovedActor)
7718   Записывает в bUpdateNonInteractingRigs значение SelectedObjects.Contains(InMovedActor) || SelectedObjects.Contains(InMovedActor->GetRootComponent())
7722   Если (!bUpdateNonInteractingRigs)
7724     Объявляет — constexpr bool bFromChildActors = true;
7725     Вызывает InMovedActor->ForEachComponent<USceneComponent>( bFromChildActors, [&Objects = SelectedObjects, &Found = bUpdateNonInteractingRigs](USceneComponent* Component) { if (!Found) { Found = Objects.Contains(Component); } })
```

<a id="sym-46374"></a>

## FControlRigEditMode::HandleActorMoving::__anon88e358932702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7728 · function

```
FControlRigEditMode::HandleActorMoving::__anon88e358932702(USceneComponent* Component)
```

Лямбда AST · строки 7728–7733

```
7727 Захват лямбды — [&Objects = SelectedObjects, &Found = bUpdateNonInteractingRigs]
7729 Если (!Found)
7731   Записывает в Found значение Objects.Contains(Component)
```

<a id="sym-46375"></a>

## FControlRigEditMode::CacheAnyOtherSelectedObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7738 · function

```
void FControlRigEditMode::CacheAnyOtherSelectedObjects()
```

AST · строки 7738–7781

```
7740 Если (!IsInLevelEditor())
7742   Завершает вызов без значения
7745 Вызывает SelectedObjects.Reset()
7748 Объявляет — TArray< TWeakObjectPtr<UObject> > Selection;
7749 Вызывает GetModeManager()->GetSelectedActors()->GetSelectedObjects(Selection)
7750 Вызывает Selection.RemoveAll([](const TWeakObjectPtr<UObject>& WeakActor) { return !WeakActor.IsValid() || WeakActor->IsA<AControlRigShapeActor>(); })
7755 Если (!Selection.IsEmpty())
7757   Вызывает SelectedObjects.Reserve(Selection.Num())
7758   Перебор — for (TWeakObjectPtr<UObject> WeakActor: Selection)
7760     Если (AActor* Actor = Cast<AActor>(WeakActor))
7762       Вызывает SelectedObjects.Add(Actor)
7765   Завершает вызов без значения
7769 Вызывает GetModeManager()->GetSelectedComponents()->GetSelectedObjects(Selection)
7770 Перебор — for (const TWeakObjectPtr<UControlRig>& ControlRigPtr : RuntimeControlRigs)
7772   Если (const TSharedPtr<IControlRigObjectBinding>& Binding = ControlRigPtr.IsValid() ? ControlRigPtr->GetObjectBinding() : nullptr)
7774     Если (UObject* BoundObject = Binding->GetBoundObject())
7776       Вызывает Selection.Remove(BoundObject)
7780 Вызывает SelectedObjects.Append(Selection)
```

<a id="sym-46376"></a>

## FControlRigEditMode::CacheAnyOtherSelectedObjects::__anon88e358932802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7751 · function

```
FControlRigEditMode::CacheAnyOtherSelectedObjects::__anon88e358932802(const TWeakObjectPtr<UObject>& WeakActor)
```

Лямбда AST · строки 7751–7753

```
7750 Захват лямбды — []
7752 Возвращает !WeakActor.IsValid() || WeakActor->IsA<AControlRigShapeActor>()
```

<a id="sym-46377"></a>

## FControlRigEditMode::CacheNonInteractingRigsToUpdate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7783 · function

```
void FControlRigEditMode::CacheNonInteractingRigsToUpdate()
```

AST · строки 7783–7877

```
7785 Если (!IsInLevelEditor())
7787   Завершает вызов без значения
7790 Записывает в bUpdateNonInteractingRigs значение false
7791 Вызывает NonInteractingRigs.Reset()
7794 Если (!InteractionScopes.IsEmpty())
7796   Объявляет — TSet<TWeakObjectPtr<UControlRig>> InteractingRigs;
7797   Объявляет — TSet<USceneComponent*> InteractingComponents;
7799   Перебор — for (const auto& [InteractingRig, InteractionScope] : InteractionScopes)
7801     Если (InteractingRig)
7803       Вызывает InteractingRigs.Add(InteractingRig)
7804       Если (USceneComponent* BoundComponent = GetHostingSceneComponent(InteractingRig))
7806         Вызывает InteractingComponents.Add(BoundComponent)
7811   Объявляет — const TArrayView<const TWeakObjectPtr<UControlRig>> Rigs = GetControlRigs();
7812   Если (InteractingRigs.Num() == Rigs.Num())
7814     Завершает вызов без значения
7817   Перебор — for (const TWeakObjectPtr<UControlRig>& Rig: Rigs)
7819     Если (UControlRig* NonInteractingRig = Rig.Get(); !InteractingRigs.Contains(NonInteractingRig))
7821       Если (USceneComponent* BoundComponent = GetHostingSceneComponent(NonInteractingRig))
7823         Перебор — for (USceneComponent* ComponentToTick: InteractingComponents)
7825           Если (ConstraintsCache.HasAnyDependency(BoundComponent, ComponentToTick, WorldPtr))
7827             Вызывает NonInteractingRigs.Add(NonInteractingRig)
7828             Выходит из ближайшего цикла или switch — break;
7834   Завершает вызов без значения
7838 Если (!SelectedObjects.IsEmpty())
7840   Перебор — for (const TWeakObjectPtr<UControlRig>& Rig: GetControlRigs())
7842     Если (UControlRig* NonInteractingRig = Rig.Get())
7844       Если (USceneComponent* BoundComponent = GetHostingSceneComponent(NonInteractingRig))
7846         Объявляет — FComponentDependency ComponentDependency(BoundComponent, WorldPtr, ConstraintsCache);
7848         Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject: SelectedObjects)
7850           Если (UObject* Object = SelectedObject.Get())
7852             Если (AActor* Actor = Cast<AActor>(Object))
7854               Объявляет — const TInlineComponentArray<USceneComponent*> Components(Actor);
7855               Объявляет — const bool bDepends = Components.ContainsByPredicate([&ComponentDependency](USceneComponent* Component) { return ComponentDependency.DependsOn(Component); });
7860               Если (bDepends)
7862                 Вызывает NonInteractingRigs.Add(NonInteractingRig)
7863                 Выходит из ближайшего цикла или switch — break;
7866             Иначе
7866               Если (ComponentDependency.DependsOn(Object))
7868                 Вызывает NonInteractingRigs.Add(NonInteractingRig)
7869                 Выходит из ближайшего цикла или switch — break;
```

<a id="sym-46378"></a>

## FControlRigEditMode::CacheNonInteractingRigsToUpdate::__anon88e358932902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7856 · function

```
FControlRigEditMode::CacheNonInteractingRigsToUpdate::__anon88e358932902(USceneComponent* Component)
```

Лямбда AST · строки 7856–7858

```
7855 Захват лямбды — [&ComponentDependency]
7857 Возвращает ComponentDependency.DependsOn(Component)
```

<a id="sym-46379"></a>

## FControlRigEditMode::BindDirectControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7879 · function

```
void FControlRigEditMode::BindDirectControl()
```

AST · строки 7879–7929

```
7881 Вызывает DirectControl.Bind(Owner)
7883 Объявляет — auto GetSequencer = [this]() { return WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr; };
7888 Объявляет — auto ShouldSelectControlsOnly = [this]() { return GetOnlySelectRigControls(); };
7893 Записывает в DirectControl.HitProxyFilterFunction значение [GetSequencer, ShouldSelectControlsOnly](HHitProxy* HitProxy) { if (HitProxy) { const HActor* ActorHitProxy = HitProxyCast<HActor>(HitProxy); if (!ActorHitProxy || !IsValid(ActorHitProxy->Actor)) { return false; } if (ShouldSelectControlsOnly() && !ActorHitProxy->Actor->IsA<AControlRigShapeActor>()) { return false; } if (TSharedPtr<ISequencer> Sequencer = GetSequencer()) { using SequencerSelectionGuard = TGuardValue_Bitfield_Cleanup<TFunction<void()>>; const SequencerSelectionGuard NotificationGuard([Sequencer, bSelectability = Sequencer->IsViewportSelectionLimited()]() { Sequencer->SetViewportSelectionLimited(bSelectability); }); Sequencer->SetViewportSelectionLimited(true); return Sequencer->IsObjectSelectableInViewport(ActorHitProxy->Actor); } return true; } return false; }
7925 Записывает в DirectControl.SequencerFunction значение [this]() { return WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr; }
```

<a id="sym-46380"></a>

## FControlRigEditMode::BindDirectControl::__anon88e358932a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7884 · function

```
FControlRigEditMode::BindDirectControl::__anon88e358932a02()
```

Лямбда AST · строки 7884–7886

```
7883 Захват лямбды — [this]
7885 Возвращает WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr
```

<a id="sym-46381"></a>

## FControlRigEditMode::BindDirectControl::__anon88e358932b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7889 · function

```
FControlRigEditMode::BindDirectControl::__anon88e358932b02()
```

Лямбда AST · строки 7889–7891

```
7888 Захват лямбды — [this]
7890 Возвращает GetOnlySelectRigControls()
```

<a id="sym-46382"></a>

## FControlRigEditMode::BindDirectControl::__anon88e358932c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7894 · function

```
FControlRigEditMode::BindDirectControl::__anon88e358932c02(HHitProxy* HitProxy)
```

Лямбда AST · строки 7894–7923

```
7893 Захват лямбды — [GetSequencer, ShouldSelectControlsOnly]
7895 Если (HitProxy)
7897   Объявляет — const HActor* ActorHitProxy = HitProxyCast<HActor>(HitProxy);
7898   Если (!ActorHitProxy || !IsValid(ActorHitProxy->Actor))
7900     Возвращает false
7903   Если (ShouldSelectControlsOnly() && !ActorHitProxy->Actor->IsA<AControlRigShapeActor>())
7905     Возвращает false
7908   Если (TSharedPtr<ISequencer> Sequencer = GetSequencer())
7910     Операция — using SequencerSelectionGuard = TGuardValue_Bitfield_Cleanup<TFunction<void()>>;
7911     Объявляет — const SequencerSelectionGuard NotificationGuard([Sequencer, bSelectability = Sequencer->IsViewportSelectionLimited()]() { Sequencer->SetViewportSelectionLimited(bSelectability); });
7915     Вызывает Sequencer->SetViewportSelectionLimited(true)
7916     Возвращает Sequencer->IsObjectSelectableInViewport(ActorHitProxy->Actor)
7919   Возвращает true
7922 Возвращает false
```

<a id="sym-46383"></a>

## FControlRigEditMode::BindDirectControl::__anon88e358932c02::__anon88e358932d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7912 · function

```
FControlRigEditMode::BindDirectControl::__anon88e358932c02::__anon88e358932d02()
```

Лямбда AST · строки 7912–7914

```
7911 Захват лямбды — [Sequencer, bSelectability = Sequencer->IsViewportSelectionLimited()]
7913 Вызывает Sequencer->SetViewportSelectionLimited(bSelectability)
```

<a id="sym-46384"></a>

## FControlRigEditMode::BindDirectControl::__anon88e358932e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditMode.cpp, строка 7926 · function

```
FControlRigEditMode::BindDirectControl::__anon88e358932e02()
```

Лямбда AST · строки 7926–7928

```
7925 Захват лямбды — [this]
7927 Возвращает WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr
```

<a id="sym-46385"></a>

## FControlRigEditModeCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeCommands.cpp, строка 7 · function

```
void FControlRigEditModeCommands::RegisterCommands()
```

AST · строки 7–67

```
9 Вызывает UI_COMMAND(InvertTransformsAndChannels, "Invert Selected Controls And Channels to Rest Pose", "Invert the Selected Controls and Channels to Rest Pose", EUserInterfaceActionType::Button, FInputChord())
10 Вызывает UI_COMMAND(InvertAllTransformsAndChannels, "Invert All Controls and Channels to Rest Pose", "Invert all of the Controls And Channels to Rest Pose", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(InvertTransforms, "Invert to Rest Pose", "Invert the Controls Transforms to Rest Pose", EUserInterfaceActionType::Button, FInputChord(EKeys::G, EModifierKey::Control))
12 Вызывает UI_COMMAND(InvertAllTransforms, "Invert All Transform to Rest Pose", "Invert all of the Controls Transforms to Rest Pose", EUserInterfaceActionType::Button, FInputChord(EKeys::G, EModifierKey::Control | EModifierKey::Shift))
13 Вызывает UI_COMMAND(ZeroTransforms, "Zeros Transforms", "Resets Control Transforms to Zero", EUserInterfaceActionType::Button, FInputChord(EKeys::I, EModifierKey::Control))
14 Вызывает UI_COMMAND(ZeroAllTransforms, "Zeros All Transforms", "Resets all of the Control Transforms to Zero", EUserInterfaceActionType::Button, FInputChord(EKeys::I, EModifierKey::Control | EModifierKey::Shift))
15 Вызывает UI_COMMAND(ToggleManipulators, "Toggle Shapes", "Toggles visibility of active control rig shapes in the viewport", EUserInterfaceActionType::Button, FInputChord(EKeys::T, EModifierKey::Control | EModifierKey::Alt))
16 Вызывает UI_COMMAND(ToggleModuleManipulators, "Toggle Module Shapes", "Toggles visibility of active control rig shapes belonging to selected modules in the viewport", EUserInterfaceActionType::Button, FInputChord(EKeys::T, EModifierKey::Control))
17 Вызывает UI_COMMAND(ToggleAllManipulators, "Toggle All Shapes", "Toggles visibility of all control rig shapes in the viewport", EUserInterfaceActionType::Button, FInputChord(EKeys::T))
18 Вызывает UI_COMMAND(ToggleControlsAsOverlay, "Toggle Controls As Overlay", "Toggles showing controls as overlay", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(FrameSelection, "Frame Selection", "Focus the viewport on the current selection", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
20 Вызывает UI_COMMAND(ClearSelection, "Clear Selection", "Clear Selection", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
22 Вызывает UI_COMMAND(SetAnimLayerPassthroughKey,"Set Anim Layer Passthrough Key","Set previous layer value on current selected anim layer", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(SelectAnimLayerWeightChannel, "Select Anim Layer Weight Channel", "Select the weight channel for the selected anim layer", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(SelectMirroredControls, "Select Mirrored Controls", " Select mirrored Controls on current selection", EUserInterfaceActionType::Button, FInputChord(EKeys::M, EModifierKey::Control))
27 Вызывает UI_COMMAND(AddMirroredControlsToSelection, "Add Mirrored Controls to Selection", "Select mirrored Controls on current selection, keeping current selection", EUserInterfaceActionType::Button, FInputChord(EKeys::M, EModifierKey::Shift))
29 Вызывает UI_COMMAND(MirrorSelectedControls, "Mirror Selected Controls", "Put selected Controls to mirrored Pose", EUserInterfaceActionType::Button, FInputChord(EKeys::M, EModifierKey::Shift | EModifierKey::Control))
31 Вызывает UI_COMMAND(MirrorUnselectedControls, "Mirror Unselected Controls", "Put unselected Controls to mirrored Selection Pose", EUserInterfaceActionType::Button, FInputChord(EKeys::M, EModifierKey::Alt))
34 Вызывает UI_COMMAND(SelectAllControls, "Select All Controls", "Select All Controls", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape, EModifierKey::Shift))
36 Вызывает UI_COMMAND(SavePose, "Save Current Pose", "Save current Pose", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(SelectPose, "Select Saved Pose", "Select Controls on saved Pose", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(PastePose, "Paste Saved Pose", "Paste Controls from saved Pose", EUserInterfaceActionType::Button, FInputChord())
39 Вызывает UI_COMMAND(SelectMirrorPose, "Select Mirrored Saved Pose", "Select mirrored Controls on saved Pose", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(PasteMirrorPose, "Paste Mirrored Saved Pose", "Paste mirrored Controls from saved Pose", EUserInterfaceActionType::Button, FInputChord())
42 Вызывает UI_COMMAND(TogglePivotMode, "Toggle Pivot Mode Tool", "Toggle Pivot Mode Tool", EUserInterfaceActionType::ToggleButton, FInputChord())
43 Вызывает UI_COMMAND(ToggleMotionTrails, "Toggle Motion Paths Tool", "Toggle Motion paths Tool", EUserInterfaceActionType::ToggleButton, FInputChord())
45 Вызывает UI_COMMAND(ToggleControlShapeTransformEdit, "Toggle Shape Transform Edit", "Toggle Editing Selected Control's Shape Transform", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Period, EModifierKey::Control))
46 Вызывает UI_COMMAND(OpenSpacePickerWidget, "Open the Space Picker", "Allows space switching on the control", EUserInterfaceActionType::Button, FInputChord(EKeys::Tab))
48 Вызывает UI_COMMAND(IsolateLinkedAnimTracks, "Isolate Linked Anim Tracks", "Isolate linked anim tracks for every binding in the current Sequencer", EUserInterfaceActionType::Button, FInputChord())
49 Вызывает UI_COMMAND(UnIsolateLinkedAnimTracks, "Un-Isolate Linked Anim Tracks", "Un-isolate linked anim tracks for every binding in the current Sequencer", EUserInterfaceActionType::Button, FInputChord())
51 Вызывает UI_COMMAND(SummonSelectionSetsWidget, "Move Selection Sets to cursor", "Places the selection sets overlay at your mouse position", EUserInterfaceActionType::Button, FInputChord())
52 Вызывает UI_COMMAND(ToggleSelectionSetsWidget, "Show or hide Selection Sets", "Shows the selection sets UI if it's hidden, and hides it if it's visible.", EUserInterfaceActionType::Button, FInputChord())
54 Вызывает UI_COMMAND(SummonTweenWidget, "Move Tween Slider to cursor", "Places the tween slider at your mouse position", EUserInterfaceActionType::Button, FInputChord(EKeys::U))
55 Вызывает UI_COMMAND(ToggleTweenWidget, "Show or hide Tween Slider", "Shows the tween slider if it's hidden, and hides it if it's visible.", EUserInterfaceActionType::Button, FInputChord(EKeys::U, EModifierKey::Alt))
57 Вызывает UI_COMMAND(ToggleAnimLayersTab, "Show or hide Anim Layers tab", "Toggles the visibility of the Anim Layers tab.", EUserInterfaceActionType::Button, FInputChord())
59 Вызывает UI_COMMAND(TogglePoseLibraryTab, "Show or hide Pose Library tab", "Toggles the visibility of the Pose Library tab.", EUserInterfaceActionType::Button, FInputChord())
61 Вызывает UI_COMMAND(ToggleConstrainTab, "Show or hide Constrain tab", "Toggles the visibility of the constrain tab.", EUserInterfaceActionType::Button, FInputChord())
62 Вызывает UI_COMMAND(OpenSpacesTab, "Open Spaces tab", "Opens the spaces tab in the constrain tab.", EUserInterfaceActionType::Button, FInputChord())
63 Вызывает UI_COMMAND(OpenConstraintsTab, "Open Constraints tab", "Opens the constraints tab in the constrain tab.", EUserInterfaceActionType::Button, FInputChord())
64 Вызывает UI_COMMAND(OpenSnapperTab, "Open Snapper tab", "Opens the snapper tab in the constrain tab.", EUserInterfaceActionType::Button, FInputChord())
66 Вызывает UI_COMMAND(ClickAndDrag, "Enable Click and Drag", "Enables Click and Drag manipulation.", EUserInterfaceActionType::None, FInputChord(EKeys::N))
```

<a id="sym-46386"></a>

## FControlRigEditModeCommands::FControlRigEditModeCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeCommands.h, строка 13 · function

```
FControlRigEditModeCommands::FControlRigEditModeCommands()
```

AST · строки 13–20

```
13 Инициализирует — : TCommands<FControlRigEditModeCommands> ( "ControlRigEditMode", NSLOCTEXT("Contexts", "RigAnimation", "Rig Animation"), NAME_None, // "MainFrame" // @todo Fix this crash FControlRigEditorStyle::Get().GetStyleSetName() // Icon Style Set )
20 Пустое тело функции.
```

<a id="sym-46387"></a>

## FControlRigEditModeCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeCommands.h, строка 155 · prototype

```
void FControlRigEditModeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0047.md#sym-46385)

Комментарий исходника

```
Initialize commands
```

<a id="sym-46388"></a>

## UControlRigEditModeSettings::PreEditChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.cpp, строка 11 · function

```
void UControlRigEditModeSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

Передаёт управление Super::PreEditChange с аргументами PropertyAboutToChange. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-46389"></a>

## UControlRigEditModeSettings::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.cpp, строка 16 · function

```
void UControlRigEditModeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 16–25

```
18 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
19 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
22   Вызывает SaveConfig()
24 Вызывает OnSettingsChange.Broadcast(this)
```

<a id="sym-46390"></a>

## UControlRigEditModeSettings::PostEditUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.cpp, строка 28 · function

```
void UControlRigEditModeSettings::PostEditUndo()
```

Передаёт управление OnSettingsChange.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает OnSettingsChange.Broadcast(this)
```

<a id="sym-46391"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FGizmoScaleSet,float)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FGizmoScaleSet,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-46392"></a>

## UControlRigEditModeSettings::UControlRigEditModeSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.h, строка 31 · function

```
UControlRigEditModeSettings::UControlRigEditModeSettings()
```

AST · строки 31–45

```
32 Инициализирует — : bDisplayHierarchy(false) , bDisplayNulls(false) , bDisplaySockets(false) , bHideControlShapes(false) , bShowAllProxyControls(false) , bShowControlsAsOverlay(false) , bDisplayAxesOnSelection(false) , AxisScale(10.f) , bCoordSystemPerWidgetMode(true) , bOnlySelectRigControls(false) , bLocalTransformsInEachLocalSpace(true)
44 Записывает в DrivenControlColor значение FLinearColor::White * FLinearColor(FVector::OneVector * 0.8f)
```

<a id="sym-46393"></a>

## UControlRigEditModeSettings::PreEditChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.h, строка 48 · prototype

```
void UControlRigEditModeSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0047.md#sym-46388)

Комментарий исходника

```
UObject interface
```

<a id="sym-46394"></a>

## UControlRigEditModeSettings::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.h, строка 49 · prototype

```
void UControlRigEditModeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46389)

<a id="sym-46395"></a>

## UControlRigEditModeSettings::PostEditUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.h, строка 51 · prototype

```
void UControlRigEditModeSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-0047.md#sym-46390)

<a id="sym-46396"></a>

## UControlRigEditModeSettings::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.h, строка 55 · function

```
UControlRigEditModeSettings * UControlRigEditModeSettings::Get()
```

AST · строки 55–55

```
55 Возвращает GetMutableDefault<UControlRigEditModeSettings>()
```

<a id="sym-46397"></a>

## UControlRigEditModeSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeSettings.h, строка 136 · prototype

```
UControlRigEditModeSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdateSettings,const UControlRigEditModeSettings *)
```

Явное объявление · строки 136–136

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateSettings,const UControlRigEditModeSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-46398"></a>

## FControlRigEditModeToolkit::FControlRigEditModeToolkit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 74 · function

```
FControlRigEditModeToolkit::FControlRigEditModeToolkit(FControlRigEditMode & InEditMode)
```

AST · строки 74–77

```
75 Инициализирует — : EditMode(InEditMode) , SelectionViewModel(MakeShared<UE::ControlRigEditor::FRigSelectionViewModel>())
77 Пустое тело функции.
```

<a id="sym-46399"></a>

## FControlRigEditModeToolkit::~FControlRigEditModeToolkit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 79 · function

```
FControlRigEditModeToolkit::~FControlRigEditModeToolkit()
```

AST · строки 79–85

```
81 Если (ModeTools)
83   Вызывает ModeTools->Cleanup()
```

<a id="sym-46400"></a>

## FControlRigEditModeToolkit::Init

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 87 · function

```
void FControlRigEditModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost)
```

AST · строки 87–108

```
89 Вызывает SAssignNew(ModeTools, SControlRigEditModeTools, SelectionViewModel)
91 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
93 Объявляет — FDetailsViewArgs DetailsViewArgs;
94 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
95 Записывает в DetailsViewArgs.bLockable значение false
96 Записывает в DetailsViewArgs.bAllowSearch значение false
97 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
98 Записывает в DetailsViewArgs.bHideSelectionTip значение true
99 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение false
100 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
101 Записывает в DetailsViewArgs.bShowOptions значение false
102 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
103 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
105 Вызывает BindCommands()
107 Вызывает FModeToolkit::Init(InitToolkitHost)
```

<a id="sym-46401"></a>

## FControlRigEditModeToolkit::GetToolPaletteNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 110 · function

```
void FControlRigEditModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

Выполняет присваивание InPaletteName из AnimationPaletteNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в InPaletteName значение AnimationPaletteNames
```

<a id="sym-46402"></a>

## FControlRigEditModeToolkit::GetToolPaletteDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 115 · function

```
FText FControlRigEditModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

AST · строки 115–122

```
117 Если (PaletteName == AnimationName)
119   Возвращает FText::FromName(AnimationName)
121 Возвращает FText()
```

<a id="sym-46403"></a>

## FControlRigEditModeToolkit::BuildToolPalette

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 124 · function

```
void FControlRigEditModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolBarBuilder)
```

AST · строки 124–130

```
126 Если (PaletteName == AnimationName)
128   Вызывает BuildToolBar(ToolBarBuilder)
```

<a id="sym-46404"></a>

## FControlRigEditModeToolkit::TryToggleToolkitUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 132 · function

```
void FControlRigEditModeToolkit::TryToggleToolkitUI(const FName InName)
```

AST · строки 132–142

```
134 Если (IsToolkitUIActive(InName))
136   Вызывает TryCloseToolkitUI(InName)
138 Иначе
140   Вызывает TryInvokeToolkitUI(InName)
```

<a id="sym-46405"></a>

## UE::ControlRigEditor::ToolkitDetail::GetTabIdForUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 150 · function

```
TOptional<FName> UE::ControlRigEditor::ToolkitDetail::GetTabIdForUI(const FName InName)
```

AST · строки 150–190

```
152 Если (InName == FControlRigEditModeToolkit::MotionTrailTabName)
154   Возвращает FControlRigEditModeToolkit::MotionTrailTabName
157 Если (InName == FControlRigEditModeToolkit::AnimLayerTabName)
159   Возвращает FControlRigEditModeToolkit::AnimLayerTabName
162 Если (InName == FControlRigEditModeToolkit::PoseTabName)
164   Возвращает FControlRigEditModeToolkit::PoseTabName
167 Если (InName == FControlRigEditModeToolkit::SnapperTabName)
169   Возвращает FControlRigEditModeToolkit::SnapperTabName
172 Если (InName == FControlRigEditModeToolkit::OutlinerTabName)
174   Возвращает UAssetEditorUISubsystem::TopRightTabID
177 Если (InName == FControlRigEditModeToolkit::DetailsTabName)
179   Возвращает UAssetEditorUISubsystem::BottomRightTabID
182 Ветка препроцессора — #if SELECTION_SETS_AS_TAB
183   Если (InName == FControlRigEditModeToolkit::SelectionSetsTabName)
185     Возвращает FControlRigEditModeToolkit::SelectionSetsTabName
189 Возвращает {}
```

<a id="sym-46406"></a>

## FControlRigEditModeToolkit::TryInvokeToolkitUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 193 · function

```
void FControlRigEditModeToolkit::TryInvokeToolkitUI(const FName InName)
```

AST с фрагментами · строки 193–217

```
195 Объявляет — const TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
196 Объявляет — const TOptional<FName> TabName = UE::ControlRigEditor::ToolkitDetail::GetTabIdForUI(InName);
198 Если (ModeUILayerPtr && TabName)
200   Объявляет — const FTabId TabID(*TabName);
201   Вызывает ModeUILayerPtr->GetTabManager()->TryInvokeTab(TabID, false /*bIsActive*/)
203 Иначе
203   Если (InName == TweenOverlayName)
205     Вызывает TweenOverlayManager->ShowWidget()
207   Иначе
207     Если (InName == ConstrainingTabName)
209       Вызывает ConstrainToolsManager->ShowWidget()
211 Ветка препроцессора — #if SELECTION_SETS_AS_TAB == 0
212   Объявляет — else if (InName == SelectionSetsOverlayName)
214   Вызывает SelectionSetsOverlayManager->ShowWidget()
```

<a id="sym-46407"></a>

## FControlRigEditModeToolkit::TryCloseToolkitUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 219 · function

```
void FControlRigEditModeToolkit::TryCloseToolkitUI(const FName InName) const
```

AST с фрагментами · строки 219–247

```
221 Объявляет — const TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
222 Объявляет — const TOptional<FName> TabName = UE::ControlRigEditor::ToolkitDetail::GetTabIdForUI(InName);
223 Объявляет — const TSharedPtr<SDockTab> LiveTab = ModeUILayerPtr && TabName ? ModeUILayerPtr->GetTabManager()->FindExistingLiveTab(FTabId(*TabName)) : nullptr;
224 Если (TabName && LiveTab)
226   Вызывает LiveTab->RequestCloseTab()
228 Иначе
228   Если (TabName)
230     Завершает вызов без значения
233 Если (InName == TweenOverlayName)
235   Вызывает TweenOverlayManager->HideWidget()
237 Иначе
237   Если (InName == ConstrainingTabName)
239     Вызывает ConstrainToolsManager->HideWidget()
241 Ветка препроцессора — #if SELECTION_SETS_AS_TAB == 0
242   Объявляет — else if (InName == SelectionSetsOverlayName)
244   Вызывает SelectionSetsOverlayManager->HideWidget()
```

<a id="sym-46408"></a>

## FControlRigEditModeToolkit::IsToolkitUIActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 249 · function

```
bool FControlRigEditModeToolkit::IsToolkitUIActive(const FName InName) const
```

AST с фрагментами · строки 249–271

```
251 Если (InName == TweenOverlayName)
253   Возвращает TweenOverlayManager->IsShowingWidget()
255 Ветка препроцессора — #if SELECTION_SETS_AS_TAB == 0
256   Объявляет — else if (InName == SelectionSetsOverlayName)
258   Возвращает SelectionSetsOverlayManager->IsShowingWidget()
262 Если (InName == ConstrainingTabName)
264   Возвращает ConstrainToolsManager->IsShowingWidget()
267 Объявляет — const TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
268 Объявляет — const TOptional<FName> TabName = UE::ControlRigEditor::ToolkitDetail::GetTabIdForUI(InName);
269 Возвращает ModeUILayerPtr && ensureMsgf(TabName, TEXT("You passed in an unknown UI name!")) && ModeUILayerPtr->GetTabManager()->FindExistingLiveTab(FTabId(*TabName)).IsValid()
```

<a id="sym-46409"></a>

## FControlRigEditModeToolkit::OnControlsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 273 · function

```
void FControlRigEditModeToolkit::OnControlsChanged(TConstArrayView<TWeakObjectPtr<UControlRig>> InControlRigs) const
```

Передаёт управление SelectionViewModel->SetControls с аргументами InControlRigs. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает SelectionViewModel->SetControls(InControlRigs)
```

<a id="sym-46410"></a>

## FControlRigEditModeToolkit::GetActiveToolDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 278 · function

```
FText FControlRigEditModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 278–281

```
280 Возвращает FText::FromString(TEXT("Control Rig Editing"))
```

<a id="sym-46411"></a>

## FControlRigEditModeToolkit::GetActiveToolMessage

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 283 · function

```
FText FControlRigEditModeToolkit::GetActiveToolMessage() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает FText::GetEmpty()
```

<a id="sym-46412"></a>

## SpawnPoseTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 288 · function

```
TSharedRef<SDockTab> SpawnPoseTab(const FSpawnTabArgs & Args,TWeakPtr<FControlRigEditModeToolkit> SharedToolkit)
```

AST · строки 288–295

```
290 Возвращает SNew(SDockTab) [ SNew(SControlRigBaseListWidget) .InSharedToolkit(SharedToolkit) ]
```

<a id="sym-46413"></a>

## SpawnSnapperTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 297 · function

```
TSharedRef<SDockTab> SpawnSnapperTab(const FSpawnTabArgs & Args)
```

AST · строки 297–303

```
299 Возвращает SNew(SDockTab) [ SNew(SControlRigSnapper) ]
```

<a id="sym-46414"></a>

## SpawnMotionTrailTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 305 · function

```
TSharedRef<SDockTab> SpawnMotionTrailTab(const FSpawnTabArgs & Args)
```

AST · строки 305–311

```
307 Возвращает SNew(SDockTab) [ SNew(SMotionTrailOptions) ]
```

<a id="sym-46415"></a>

## SpawnSelectionSetsTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 314 · function

```
TSharedRef<SDockTab> SpawnSelectionSetsTab(const FSpawnTabArgs & Args,FControlRigEditMode * InEditorMode)
```

AST · строки 314–320

```
316 Возвращает SNew(SDockTab) [ SNew(SSelectionSets, *InEditorMode) ]
```

<a id="sym-46416"></a>

## SpawnAnimLayerTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 322 · function

```
TSharedRef<SDockTab> SpawnAnimLayerTab(const FSpawnTabArgs & Args,FControlRigEditMode * InEditorMode)
```

AST · строки 322–328

```
324 Возвращает SNew(SDockTab) [ SNew(SAnimLayers, *InEditorMode) ]
```

<a id="sym-46417"></a>

## SpawnOutlinerTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 330 · function

```
TSharedRef<SDockTab> SpawnOutlinerTab(const FSpawnTabArgs & Args,FControlRigEditMode * InEditorMode)
```

AST · строки 330–336

```
332 Возвращает SNew(SDockTab) [ SAssignNew(FControlRigEditModeToolkit::Outliner, SControlRigOutliner, *InEditorMode) ]
```

<a id="sym-46418"></a>

## SpawnDetailsTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 338 · function

```
TSharedRef<SDockTab> SpawnDetailsTab(const FSpawnTabArgs & Args,FControlRigEditMode * InEditorMode)
```

AST · строки 338–367

```
340 Объявляет — UAnimDetailsProxyManager* ProxyManager = InEditorMode ? InEditorMode->GetAnimDetailsProxyManager() : nullptr;
342 Если (ProxyManager)
344   Вызывает ProxyManager->SetSuspended(false)
346   Объявляет — const TWeakObjectPtr<UAnimDetailsProxyManager> WeakProxyManager = ProxyManager;
347   Возвращает SNew(SDockTab) .OnTabClosed_Lambda([WeakProxyManager](TSharedRef<SDockTab> InTab) { if (WeakProxyManager.IsValid()) { // For performance reasons, suspend the anim details proxy manager while its view is not spawned WeakProxyManager->SetSuspended(true); } }) [ SAssignNew(FControlRigEditModeToolkit::Details, UE::ControlRigEditor::SAnimDetailsView) ]
360 Иначе
362   Возвращает SNew(SDockTab) [ SNullWidget::NullWidget ]
```

<a id="sym-46419"></a>

## SpawnDetailsTab::__anon970e9c790202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 349 · function

```
SpawnDetailsTab::__anon970e9c790202(TSharedRef<SDockTab> InTab)
```

Лямбда AST · строки 349–355

```
348 Захват лямбды — [WeakProxyManager]
350 Если (WeakProxyManager.IsValid())
353   Вызывает WeakProxyManager->SetSuspended(true)
```

<a id="sym-46420"></a>

## FControlRigEditModeToolkit::RequestModeUITabs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 369 · function

```
void FControlRigEditModeToolkit::RequestModeUITabs()
```

AST · строки 369–447

```
371 Вызывает FModeToolkit::RequestModeUITabs()
372 Если (ModeUILayer.IsValid())
374   Объявляет — const TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
375   Объявляет — const TSharedRef<FWorkspaceItem> MenuGroup = ModeUILayerPtr->GetModeMenuCategory().ToSharedRef();
376   Записывает в WorkspaceMenuCategory значение MenuGroup
378   Объявляет — FMinorTabConfig DetailTabInfo;
379   Записывает в DetailTabInfo.OnSpawnTab значение FOnSpawnTab::CreateStatic(&SpawnDetailsTab, &EditMode)
380   Записывает в DetailTabInfo.TabLabel значение LOCTEXT("ControlRigDetailTab", "Anim Details")
381   Записывает в DetailTabInfo.TabTooltip значение LOCTEXT("ControlRigDetailTabTooltip", "Show Details For Selected Controls.")
382   Вызывает ModeUILayerPtr->SetModePanelInfo(UAssetEditorUISubsystem::BottomRightTabID, DetailTabInfo)
384   Объявляет — FMinorTabConfig OutlinerTabInfo;
385   Записывает в OutlinerTabInfo.OnSpawnTab значение FOnSpawnTab::CreateStatic(&SpawnOutlinerTab, &EditMode)
386   Записывает в OutlinerTabInfo.TabLabel значение LOCTEXT("AnimationOutlinerTab", "Anim Outliner")
387   Записывает в OutlinerTabInfo.TabTooltip значение LOCTEXT("AnimationOutlinerTabTooltip", "Control Rig Controls")
388   Вызывает ModeUILayerPtr->SetModePanelInfo(UAssetEditorUISubsystem::TopRightTabID, OutlinerTabInfo)
397   Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(SnapperTabName)
398   Вызывает ModeUILayerPtr->GetTabManager()->RegisterTabSpawner(SnapperTabName, FOnSpawnTab::CreateStatic(&SpawnSnapperTab)) .SetDisplayName(LOCTEXT("ControlRigSnapperTab", "Control Rig Snapper")) .SetTooltipText(LOCTEXT("ControlRigSnapperTabTooltip", "Snap child objects to a parent object over a set of frames.")) .SetGroup(MenuGroup) .SetIcon(FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.ConstraintTools")))
403   Вызывает ModeUILayerPtr->GetTabManager()->RegisterDefaultTabWindowSize(SnapperTabName, FVector2D(300, 325))
405   Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(PoseTabName)
407   Объявляет — TWeakPtr<FControlRigEditModeToolkit> WeakToolkit = SharedThis(this);
408   Вызывает ModeUILayerPtr->GetTabManager()->RegisterTabSpawner(PoseTabName, FOnSpawnTab::CreateLambda([WeakToolkit](const FSpawnTabArgs& Args) { return SpawnPoseTab(Args, WeakToolkit); })) .SetDisplayName(LOCTEXT("ControlRigPoseTab", "Control Rig Pose")) .SetTooltipText(LOCTEXT("ControlRigPoseTabTooltip", "Show Poses.")) .SetGroup(MenuGroup) .SetIcon(FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.PoseTool")))
416   Вызывает ModeUILayerPtr->GetTabManager()->RegisterDefaultTabWindowSize(PoseTabName, FVector2D(675, 625))
418   Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(MotionTrailTabName)
419   Вызывает ModeUILayerPtr->GetTabManager()->RegisterTabSpawner(MotionTrailTabName, FOnSpawnTab::CreateStatic(&SpawnMotionTrailTab)) .SetDisplayName(LOCTEXT("MotionTrailTab", "Motion Trail")) .SetTooltipText(LOCTEXT("MotionTrailTabTooltip", "Display motion trails for animated objects.")) .SetGroup(MenuGroup) .SetIcon(FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.EditableMotionTrails")))
424   Вызывает ModeUILayerPtr->GetTabManager()->RegisterDefaultTabWindowSize(MotionTrailTabName, FVector2D(425, 575))
426   Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(AnimLayerTabName)
427   Вызывает ModeUILayerPtr->GetTabManager()->RegisterTabSpawner(AnimLayerTabName, FOnSpawnTab::CreateStatic(&SpawnAnimLayerTab,&EditMode)) .SetDisplayName(LOCTEXT("AnimLayerTab", "Anim Layers")) .SetTooltipText(LOCTEXT("AnimationLayerTabTooltip", "Animation layers")) .SetGroup(MenuGroup) .SetIcon(FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.AnimLayers")))
432   Вызывает ModeUILayerPtr->GetTabManager()->RegisterDefaultTabWindowSize(AnimLayerTabName, FVector2D(425, 200))
434   Ветка препроцессора — #if SELECTION_SETS_AS_TAB
435     Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(SelectionSetsTabName)
436     Вызывает ModeUILayerPtr->GetTabManager()->RegisterTabSpawner(SelectionSetsTabName, FOnSpawnTab::CreateStatic(&SpawnSelectionSetsTab, &EditMode)) .SetDisplayName(LOCTEXT("SelectionSetsTab", "Sets")) .SetTooltipText(LOCTEXT("SelectionSetsTabTooltip", "Selection Sets")) .SetGroup(MenuGroup) .SetIcon(FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.SelectionSet")))
441     Вызывает ModeUILayerPtr->GetTabManager()->RegisterDefaultTabWindowSize(SelectionSetsTabName, FVector2D(425, 200))
```

<a id="sym-46421"></a>

## FControlRigEditModeToolkit::RequestModeUITabs::__anon970e9c790302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 409 · function

```
FControlRigEditModeToolkit::RequestModeUITabs::__anon970e9c790302(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [WeakToolkit]
410 Возвращает SpawnPoseTab(Args, WeakToolkit)
```

<a id="sym-46422"></a>

## FControlRigEditModeToolkit::InvokeUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 449 · function

```
void FControlRigEditModeToolkit::InvokeUI()
```

AST с фрагментами · строки 449–539

```
451 Вызывает FModeToolkit::InvokeUI()
453 Объявляет — const TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
454 Если (!ModeUILayerPtr)
456   Завершает вызов без значения
459 Вызывает ModeUILayerPtr->GetTabManager()->TryInvokeTab(UAssetEditorUISubsystem::TopRightTabID)
461 Вызывает ModeUILayerPtr->GetTabManager()->TryInvokeTab(UAssetEditorUISubsystem::BottomRightTabID)
464 Записывает в TweenOverlayManager значение MakeUnique<UE::ControlRigEditor::FTweenOverlayManager>(GetToolkitHost(), GetToolkitCommands(), SharedThis(&EditMode))
466 Вызывает checkf(WorkspaceMenuCategory, TEXT("WorkspaceMenuCategory should have been set in RequestModeUITabs by now."))
467 Записывает в ConstrainToolsManager значение MakeUnique<UE::ControlRigEditor::FConstrainToolsManager>( ModeUILayerPtr->GetTabManager().ToSharedRef(), GetWorkspaceMenuCategory(), GetToolkitCommands(), EditMode, SelectionViewModel )
471 Объявляет — const FControlRigUIRestoreStates& RestoreStates = UControlRigEditModeSettings::Get()->LastUIStates;
473 Ветка препроцессора — #if SELECTION_SETS_AS_TAB
474   Если (RestoreStates.bSelectionSetsOpen)
476     Вызывает TryInvokeToolkitUI(SelectionSetsTabName)
491   Ветка препроцессора — #else
492     Записывает в SelectionSetsOverlayManager значение MakeUnique<UE::AIE::FSelectionSetsOverlayManager>(GetToolkitHost(), GetToolkitCommands(), SharedThis(&EditMode))
493     Если (RestoreStates.bSelectionSetsOpen)
495       Вызывает SelectionSetsOverlayManager->ShowWidget()
499 Если (RestoreStates.ConstraintsTabState.bWasOpen)
501   Вызывает ConstrainToolsManager->ShowWidget()
504 Если (RestoreStates.bAnimLayerTabOpen)
506   Вызывает TryInvokeToolkitUI(AnimLayerTabName)
508 Иначе
508   Если (TSharedPtr<ISequencer> SequencerPtr = UAnimLayers::GetSequencerFromAsset())
511     Если (UAnimLayers* AnimLayers = UAnimLayers::GetAnimLayers(SequencerPtr.Get()))
513       Если (AnimLayers && AnimLayers->bOpenUIOnOpen)
515         Вызывает TryInvokeToolkitUI(AnimLayerTabName)
520 Если (RestoreStates.bSnapperTabOpen)
522   Вызывает TryInvokeToolkitUI(SnapperTabName)
525 Если (RestoreStates.bPoseTabOpen)
527   Вызывает TryInvokeToolkitUI(PoseTabName)
530 Объявляет — UMotionTrailToolOptions* Settings = GetMutableDefault<UMotionTrailToolOptions>();
531 Если (RestoreStates.bMotionTrailsOn && Settings)
533   Записывает в Settings->bShowTrails значение true
534   Объявляет — FPropertyChangedEvent ShowTrailEvent( UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails)) );
537   Вызывает Settings->PostEditChangeProperty(ShowTrailEvent)
```

<a id="sym-46423"></a>

## FControlRigEditModeToolkit::ShutdownUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 541 · function

```
void FControlRigEditModeToolkit::ShutdownUI()
```

AST · строки 541–545

```
543 Вызывает FModeToolkit::ShutdownUI()
544 Вызывает UnregisterAndRemoveFloatingTabs()
```

<a id="sym-46424"></a>

## FControlRigEditModeToolkit::UnregisterAndRemoveFloatingTabs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 547 · function

```
void FControlRigEditModeToolkit::UnregisterAndRemoveFloatingTabs()
```

AST · строки 547–615

```
549 Если (!FSlateApplication::IsInitialized())
551   Завершает вызов без значения
554 Вызывает SaveLayoutState()
555 Объявляет — FControlRigUIRestoreStates& RestoreStates = UControlRigEditModeSettings::Get()->LastUIStates;
557 Если (TweenOverlayManager)
559   Вызывает TweenOverlayManager.Reset()
562 Если (ConstrainToolsManager)
564   Вызывает ConstrainToolsManager.Reset()
567 Ветка препроцессора — #if SELECTION_SETS_AS_TAB == 0
568   Если (SelectionSetsOverlayManager)
570     Если (RestoreStates.bSelectionSetsOpen)
572       Вызывает SelectionSetsOverlayManager->DestroyWidget()
574     Вызывает SelectionSetsOverlayManager.Reset()
578 Если (const TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin())
580   Вызывает TryCloseToolkitUI(MotionTrailTabName)
581   Вызывает TryCloseToolkitUI(AnimLayerTabName)
582   Вызывает TryCloseToolkitUI(SnapperTabName)
583   Вызывает TryCloseToolkitUI(PoseTabName)
584   Ветка препроцессора — #if SELECTION_SETS_AS_TAB
585     Вызывает TryCloseToolkitUI(SelectionSetsTabName)
588   Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(MotionTrailTabName)
589   Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(AnimLayerTabName)
590   Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(SnapperTabName)
591   Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(PoseTabName)
592   Ветка препроцессора — #if SELECTION_SETS_AS_TAB
593     Вызывает ModeUILayerPtr->GetTabManager()->UnregisterTabSpawner(SelectionSetsTabName)
596   Если (UMotionTrailToolOptions* Settings = GetMutableDefault<UMotionTrailToolOptions>())
598     Если (Settings->bShowTrails)
600       Записывает в Settings->bShowTrails значение false
601       Объявляет — FPropertyChangedEvent ShowTrailEvent( UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails)) );
604       Вызывает Settings->PostEditChangeProperty(ShowTrailEvent)
608   Объявляет — const TSharedPtr<ISequencer> SequencerPtr = UAnimLayers::GetSequencerFromAsset();
609   Объявляет — UAnimLayers* AnimLayers = SequencerPtr ? UAnimLayers::GetAnimLayers(SequencerPtr.Get()) : nullptr;
610   Если (AnimLayers)
612     Записывает в AnimLayers->bOpenUIOnOpen значение RestoreStates.bAnimLayerTabOpen
```

<a id="sym-46425"></a>

## FControlRigEditModeToolkit::SaveLayoutState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 617 · function

```
void FControlRigEditModeToolkit::SaveLayoutState() const
```

AST · строки 617–634

```
619 Объявляет — UControlRigEditModeSettings* Settings = UControlRigEditModeSettings::Get();
620 Объявляет — FControlRigUIRestoreStates& RestoreStates = Settings->LastUIStates;
622 Записывает в RestoreStates.bMotionTrailsOn значение IsToolkitUIActive(MotionTrailTabName)
623 Записывает в RestoreStates.bAnimLayerTabOpen значение IsToolkitUIActive(AnimLayerTabName)
624 Записывает в RestoreStates.bPoseTabOpen значение IsToolkitUIActive(PoseTabName)
625 Записывает в RestoreStates.bSnapperTabOpen значение IsToolkitUIActive(SnapperTabName)
626 Записывает в RestoreStates.ConstraintsTabState.bWasOpen значение IsToolkitUIActive(ConstrainingTabName)
627 Ветка препроцессора — #if SELECTION_SETS_AS_TAB
628   Записывает в RestoreStates.bSelectionSetsOpen значение IsToolkitUIActive(SelectionSetsTabName)
629   Ветка препроцессора — #else
630     Записывает в RestoreStates.bSelectionSetsOpen значение IsToolkitUIActive(SelectionSetsOverlayName)
633 Вызывает Settings->SaveConfig()
```

<a id="sym-46426"></a>

## FControlRigEditModeToolkit::BuildToolBar

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 636 · function

```
void FControlRigEditModeToolkit::BuildToolBar(FToolBarBuilder & InToolBarBuilder)
```

AST · строки 636–795

```
639 Вызывает InToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([]() { const TWeakPtr<ISequencer>& WeakSequencer = UE::AnimationEditMode::GetSequencer(); if (const TSharedPtr<ISequencer>& Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr) { Sequencer->SetShowCurveEditor(!Sequencer->GetCurveEditorIsVisible()); } }), FCanExecuteAction::CreateLambda([] { const TWeakPtr<ISequencer>& WeakSequencer = UE::AnimationEditMode::GetSequencer(); const TSharedPtr<ISequencer>& Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr; return Sequencer != nullptr; }), FIsActionChecked::CreateLambda([]() { const TWeakPtr<ISequencer>& WeakSequencer = UE::AnimationEditMode::GetSequencer(); if (const TSharedPtr<ISequencer>& Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr) { return Sequencer->GetCurveEditorIsVisible(); } return false; }) ), NAME_None, LOCTEXT("CurveEditor", "Curve Editor"), LOCTEXT("CurveEditorTooltip", "Toggle the Curve Editor"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCurveEditor")), EUserInterfaceActionType::ToggleButton )
673 Вызывает InToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FControlRigEditModeToolkit::TryToggleToolkitUI, FControlRigEditModeToolkit::PoseTabName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FControlRigEditModeToolkit::IsToolkitUIActive, FControlRigEditModeToolkit::PoseTabName) ), NAME_None, LOCTEXT("Poses", "Poses"), LOCTEXT("PosesTooltip", "Show Poses"), FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.PoseTool")), EUserInterfaceActionType::ToggleButton )
687 Вызывает InToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FControlRigEditModeToolkit::TryToggleToolkitUI, FControlRigEditModeToolkit::TweenOverlayName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FControlRigEditModeToolkit::IsToolkitUIActive, FControlRigEditModeToolkit::TweenOverlayName) ), NAME_None, LOCTEXT("Tweens", "Tweens"), LOCTEXT("TweensTooltip", "Create Tweens.\n\nDefault bindings:\nU - While hidden, temporarily bring widget to your cursor\nU+LMB - While visible, indirectly move the slider\nAlt+U - Toggle visibility\nShift+U - Cycle function\nCtrl+U - Toggle Overshoot Mode"), FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.TweenTool")), EUserInterfaceActionType::ToggleButton )
700 Вызывает InToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FControlRigEditModeToolkit::TryToggleToolkitUI, FControlRigEditModeToolkit::ConstrainingTabName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FControlRigEditModeToolkit::IsToolkitUIActive, FControlRigEditModeToolkit::ConstrainingTabName) ), NAME_None, LOCTEXT("Constrain", "Constrain"), LOCTEXT("SnapperTooltip", "Tools for constraining, such as snapping, space picker, and constraints edition."), FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.ConstraintTools")), EUserInterfaceActionType::ToggleButton )
714 Ветка препроцессора — #if SELECTION_SETS_AS_TAB
715   Вызывает InToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateRaw(this, &FControlRigEditModeToolkit::TryToggleToolkitUI, FControlRigEditModeToolkit::SelectionSetsTabName), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FControlRigEditModeToolkit::IsToolkitUIActive, FControlRigEditModeToolkit::SelectionSetsTabName) ), NAME_None, LOCTEXT("Sets", "Sets"), LOCTEXT("SelectionSetsTooltip", "Open Selection Sets"), FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.SelectionSet")), EUserInterfaceActionType::ToggleButton )
727   Ветка препроцессора — #else
728     Вызывает InToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateRaw(this, &FControlRigEditModeToolkit::TryToggleToolkitUI, FControlRigEditModeToolkit::SelectionSetsOverlayName), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FControlRigEditModeToolkit::IsToolkitUIActive, FControlRigEditModeToolkit::SelectionSetsOverlayName) ), NAME_None, LOCTEXT("Sets", "Sets"), LOCTEXT("SelectionSetsTooltip", "Open Selection Sets"), FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.SelectionSet")), EUserInterfaceActionType::ToggleButton )
755 Вызывает InToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FControlRigEditModeToolkit::TryToggleToolkitUI, FControlRigEditModeToolkit::AnimLayerTabName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FControlRigEditModeToolkit::IsToolkitUIActive, FControlRigEditModeToolkit::AnimLayerTabName) ), NAME_None, LOCTEXT("Layers", "Layers"), LOCTEXT("AnimLayersTooltip", "Display animation layers"), FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.AnimLayers")), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-46427"></a>

## FControlRigEditModeToolkit::BuildToolBar::__anon970e9c790402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 642 · function

```
FControlRigEditModeToolkit::BuildToolBar::__anon970e9c790402()
```

Лямбда AST · строки 642–648

```
641 Захват лямбды — []
643 Объявляет — const TWeakPtr<ISequencer>& WeakSequencer = UE::AnimationEditMode::GetSequencer();
644 Если (const TSharedPtr<ISequencer>& Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr)
646   Вызывает Sequencer->SetShowCurveEditor(!Sequencer->GetCurveEditorIsVisible())
```

<a id="sym-46428"></a>

## FControlRigEditModeToolkit::BuildToolBar::__anon970e9c790502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 650 · function

```
FControlRigEditModeToolkit::BuildToolBar::__anon970e9c790502
```

Лямбда AST · строки 650–654

```
649 Захват лямбды — []
651 Объявляет — const TWeakPtr<ISequencer>& WeakSequencer = UE::AnimationEditMode::GetSequencer();
652 Объявляет — const TSharedPtr<ISequencer>& Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr;
653 Возвращает Sequencer != nullptr
```

<a id="sym-46429"></a>

## FControlRigEditModeToolkit::BuildToolBar::__anon970e9c790602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 656 · function

```
FControlRigEditModeToolkit::BuildToolBar::__anon970e9c790602()
```

Лямбда AST · строки 656–663

```
655 Захват лямбды — []
657 Объявляет — const TWeakPtr<ISequencer>& WeakSequencer = UE::AnimationEditMode::GetSequencer();
658 Если (const TSharedPtr<ISequencer>& Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr)
660   Возвращает Sequencer->GetCurveEditorIsVisible()
662 Возвращает false
```

<a id="sym-46430"></a>

## FControlRigEditModeToolkit::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.cpp, строка 797 · function

```
void FControlRigEditModeToolkit::BindCommands()
```

AST · строки 797–816

```
799 Объявляет — FControlRigEditModeCommands& Comands = FControlRigEditModeCommands::Get();
800 Ветка препроцессора — #if SELECTION_SETS_AS_TAB
801   Вызывает ToolkitCommands->MapAction( Comands.ToggleSelectionSetsWidget, FExecuteAction::CreateSP(this, &FControlRigEditModeToolkit::TryToggleToolkitUI, SelectionSetsTabName) )
807 Вызывает ToolkitCommands->MapAction( Comands.ToggleAnimLayersTab, FExecuteAction::CreateSP(this, &FControlRigEditModeToolkit::TryToggleToolkitUI, AnimLayerTabName) )
812 Вызывает ToolkitCommands->MapAction( Comands.TogglePoseLibraryTab, FExecuteAction::CreateSP(this, &FControlRigEditModeToolkit::TryToggleToolkitUI, PoseTabName) )
```

<a id="sym-46431"></a>

## FControlRigEditModeToolkit::FControlRigEditModeToolkit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 39 · prototype

```
FControlRigEditModeToolkit::FControlRigEditModeToolkit(FControlRigEditMode & InEditMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46398)

<a id="sym-46432"></a>

## FControlRigEditModeToolkit::GetToolkitFName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 43 · function

```
FName FControlRigEditModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "AnimationMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FName("AnimationMode")
```

<a id="sym-46433"></a>

## FControlRigEditModeToolkit::GetBaseToolkitName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 44 · function

```
FText FControlRigEditModeToolkit::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "AnimationModeToolkit", "DisplayName", "Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает NSLOCTEXT("AnimationModeToolkit", "DisplayName", "Animation")
```

<a id="sym-46434"></a>

## FControlRigEditModeToolkit::GetEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 45 · function

```
class:FEdMode * FControlRigEditModeToolkit::GetEditorMode() const
```

Применяет унарный оператор & к EditMode и возвращает результат.

AST · строки 45–45

```
45 Возвращает &EditMode
```

<a id="sym-46435"></a>

## FControlRigEditModeToolkit::GetInlineContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 46 · function

```
TSharedPtr<class SWidget> FControlRigEditModeToolkit::GetInlineContent() const
```

AST · строки 46–46

```
46 Возвращает ModeTools
```

<a id="sym-46436"></a>

## FControlRigEditModeToolkit::ProcessCommandBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 47 · function

```
bool FControlRigEditModeToolkit::ProcessCommandBindings(const FKeyEvent & InKeyEvent) const
```

AST · строки 47–50

```
49 Возвращает EditMode.GetCommandBindings() && EditMode.GetCommandBindings()->ProcessCommandBindings(InKeyEvent)
```

<a id="sym-46437"></a>

## FControlRigEditModeToolkit::Init

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 51 · prototype

```
void FControlRigEditModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost)
```

[Разбор связанной реализации](symbols-0047.md#sym-46400)

<a id="sym-46438"></a>

## FControlRigEditModeToolkit::GetToolPaletteNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 54 · prototype

```
void FControlRigEditModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46401)

Комментарий исходника

```
Mode Toolbar Palettes *
```

<a id="sym-46439"></a>

## FControlRigEditModeToolkit::GetToolPaletteDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 55 · prototype

```
FText FControlRigEditModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46402)

<a id="sym-46440"></a>

## FControlRigEditModeToolkit::BuildToolPalette

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 56 · prototype

```
void FControlRigEditModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0047.md#sym-46403)

<a id="sym-46441"></a>

## FControlRigEditModeToolkit::GetActiveToolDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 59 · prototype

```
FText FControlRigEditModeToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46410)

Комментарий исходника

```
Modes Panel Header Information *
```

<a id="sym-46442"></a>

## FControlRigEditModeToolkit::GetActiveToolMessage

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 60 · prototype

```
FText FControlRigEditModeToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46411)

<a id="sym-46443"></a>

## FControlRigEditModeToolkit::TryToggleToolkitUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 63 · prototype

```
void FControlRigEditModeToolkit::TryToggleToolkitUI(const FName InName)
```

[Разбор связанной реализации](symbols-0047.md#sym-46404)

Комментарий исходника

```
If the named UI is shown, hide it. If it's hidden, show it.
```

<a id="sym-46444"></a>

## FControlRigEditModeToolkit::TryInvokeToolkitUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 65 · prototype

```
void FControlRigEditModeToolkit::TryInvokeToolkitUI(const FName InName)
```

[Разбор связанной реализации](symbols-0047.md#sym-46406)

Комментарий исходника

```
Tries to spawn the named UI. If already spawned, and it's a tab, highlight it (little flash).
```

<a id="sym-46445"></a>

## FControlRigEditModeToolkit::TryCloseToolkitUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 67 · prototype

```
void FControlRigEditModeToolkit::TryCloseToolkitUI(const FName InName) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46407)

Комментарий исходника

```
Tries to hide the named UI.
```

<a id="sym-46446"></a>

## FControlRigEditModeToolkit::IsToolkitUIActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 69 · prototype

```
bool FControlRigEditModeToolkit::IsToolkitUIActive(const FName InName) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46408)

Комментарий исходника

```
@return Whether the named UI is open
```

<a id="sym-46447"></a>

## FControlRigEditModeToolkit::OnControlsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 72 · prototype

```
void FControlRigEditModeToolkit::OnControlsChanged(TConstArrayView<TWeakObjectPtr<UControlRig>> InControlRigs) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46409)

Комментарий исходника

```
Called when the global array of control rigs changed the user is working on has changed.
```

<a id="sym-46448"></a>

## FControlRigEditModeToolkit::GetConstrainToolsManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 75 · function

```
UE::ControlRigEditor::FConstrainToolsManager * FControlRigEditModeToolkit::GetConstrainToolsManager() const
```

Возвращает результат ConstrainToolsManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает ConstrainToolsManager.Get()
```

<a id="sym-46449"></a>

## FControlRigEditModeToolkit::RequestModeUITabs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 99 · prototype

```
void FControlRigEditModeToolkit::RequestModeUITabs()
```

[Разбор связанной реализации](symbols-0047.md#sym-46420)

Комментарий исходника

```
FModeToolkit Interface
```

<a id="sym-46450"></a>

## FControlRigEditModeToolkit::InvokeUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 100 · prototype

```
void FControlRigEditModeToolkit::InvokeUI()
```

[Разбор связанной реализации](symbols-0047.md#sym-46422)

<a id="sym-46451"></a>

## FControlRigEditModeToolkit::ShutdownUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 101 · prototype

```
void FControlRigEditModeToolkit::ShutdownUI()
```

[Разбор связанной реализации](symbols-0047.md#sym-46423)

<a id="sym-46452"></a>

## FControlRigEditModeToolkit::UnregisterAndRemoveFloatingTabs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 104 · prototype

```
void FControlRigEditModeToolkit::UnregisterAndRemoveFloatingTabs()
```

[Разбор связанной реализации](symbols-0047.md#sym-46424)

Комментарий исходника

```
Removes all UI, unregisters tab spawners, and saves the state so it can be restored next time.
```

<a id="sym-46453"></a>

## FControlRigEditModeToolkit::SaveLayoutState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 106 · prototype

```
void FControlRigEditModeToolkit::SaveLayoutState() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46425)

Комментарий исходника

```
Saves the layout state into config so it can be restored next time the user restarts the editor.
```

<a id="sym-46454"></a>

## FControlRigEditModeToolkit::BuildToolBar

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 128 · prototype

```
void FControlRigEditModeToolkit::BuildToolBar(FToolBarBuilder & ToolBarBuilder)
```

[Разбор связанной реализации](symbols-0047.md#sym-46426)

Комментарий исходника

```
Adds the toolbar items to the toolbar builder.
```

<a id="sym-46455"></a>

## FControlRigEditModeToolkit::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeToolkit.h, строка 130 · prototype

```
void FControlRigEditModeToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0047.md#sym-46430)

<a id="sym-46456"></a>

## UE::ControlRigEditMode::FExplicitRotationInteraction::FExplicitRotationInteraction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 22 · function

```
UE::ControlRigEditMode::FExplicitRotationInteraction::FExplicitRotationInteraction(const FControlRigInteractionTransformContext & InContext,UControlRig * InControlRig,URigHierarchy * InHierarchy,FRigControlElement * InControlElement,const FTransform & InComponentWorldTransform)
```

AST · строки 22–32

```
27 Инициализирует — : TransformContext(InContext) , ControlRig(InControlRig) , Hierarchy(InHierarchy) , ControlElement(InControlElement) , ComponentWorldTransform(InComponentWorldTransform)
32 Пустое тело функции.
```

<a id="sym-46457"></a>

## UE::ControlRigEditMode::FExplicitRotationInteraction::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 34 · function

```
bool UE::ControlRigEditMode::FExplicitRotationInteraction::IsValid() const
```

AST · строки 34–59

```
36 Объявляет — const bool bIsExplicitRotation = TransformContext.bRotation && TransformContext.Space == EControlRigInteractionTransformSpace::Explicit && !TransformContext.Rot.IsZero();
37 Если (!bIsExplicitRotation)
39   Возвращает false
42 Если (!ControlRig || !Hierarchy)
44   Возвращает false
47 Если (ControlRig->IsAdditive() || !Hierarchy->UsesPreferredEulerAngles())
49   Возвращает false
52 Если (!ControlElement)
54   Возвращает false
57 Объявляет — const ERigControlType ControlType = ControlElement->Settings.ControlType;
58 Возвращает ControlType == ERigControlType::Rotator || ControlType == ERigControlType::EulerTransform
```

<a id="sym-46458"></a>

## UE::ControlRigEditMode::FExplicitRotationInteraction::Apply

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 61 · function

```
void UE::ControlRigEditMode::FExplicitRotationInteraction::Apply(const FTransform & InGlobalTransform,const FRigControlModifiedContext & InContext,const bool bPrintPython,const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints) const
```

AST · строки 61–119

```
67 Объявляет — static constexpr bool bNotify = true, bUndo = true;
69 Объявляет — const FName ControlName = ControlElement->GetKey().Name;
70 Объявляет — const ERigControlType ControlType = ControlElement->Settings.ControlType;
72 Объявляет — const FVector DeltaEulerAngle(TransformContext.Rot.Roll, TransformContext.Rot.Pitch, TransformContext.Rot.Yaw);
73 Объявляет — FVector NewEulerAngle = Hierarchy->GetControlSpecifiedEulerAngle(ControlElement);
74 Обновляет NewEulerAngle операцией += с DeltaEulerAngle
76 Если (ControlType == ERigControlType::Rotator)
78   Объявляет — const FQuat Quat = Hierarchy->GetControlQuaternion(ControlElement, NewEulerAngle);
79   Объявляет — const FRotator Rotator(Quat);
81   Вызывает Hierarchy->SetControlSpecifiedEulerAngle(ControlElement, NewEulerAngle)
82   Вызывает ControlRig->SetControlValue<FRotator>(ControlName, Rotator, bNotify, InContext, bUndo, bPrintPython)
84 Иначе
84   Если (ControlType == ERigControlType::EulerTransform)
86     Объявляет — FRigControlModifiedContext Context = InContext;
88     Объявляет — const FQuat Quat = Hierarchy->GetControlQuaternion(ControlElement, NewEulerAngle);
90     Объявляет — FEulerTransform EulerTransform;
91     Если (InConstraints.IsEmpty())
93       Объявляет — FRigControlValue NewValue = ControlRig->GetControlValueFromGlobalTransform(ControlName, InGlobalTransform, ERigTransformType::CurrentGlobal);
94       Записывает в EulerTransform значение NewValue.Get<FRigControlValue::FEulerTransform_Float>().ToTransform()
95       Записывает в EulerTransform.Rotation значение FRotator(Quat)
97     Иначе
99       Записывает в Context.bConstraintUpdate значение false
101       Объявляет — const FTransform WorldTransform = InGlobalTransform * ComponentWorldTransform;
102       Объявляет — FTransform LocalTransform = ControlRig->GetControlLocalTransform(ControlName);
104       Объявляет — const TOptional<FTransform> RelativeTransform = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(InConstraints, LocalTransform, WorldTransform);
106       Если (ensure(RelativeTransform))
108         Записывает в LocalTransform значение *RelativeTransform
111       Записывает в EulerTransform значение FEulerTransform(LocalTransform)
112       Записывает в EulerTransform.Rotation значение FRotator(Quat)
115     Вызывает Hierarchy->SetControlSpecifiedEulerAngle(ControlElement, NewEulerAngle)
116     Вызывает ControlRig->SetControlValue<FRigControlValue::FEulerTransform_Float>(ControlName, EulerTransform, bNotify, Context, bUndo, bPrintPython)
117     Вызывает Hierarchy->SetControlSpecifiedEulerAngle(ControlElement, NewEulerAngle)
```

<a id="sym-46459"></a>

## UE::ControlRigEditMode::FSelectionHelper::FSelectionHelper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 121 · function

```
UE::ControlRigEditMode::FSelectionHelper::FSelectionHelper(FEditorViewportClient * InViewportClient,const TMap<TWeakObjectPtr<UControlRig>,TArray<TObjectPtr<AControlRigShapeActor>>> & InControlRigShapeActors,TMap<TWeakObjectPtr<UControlRig>,TArray<FRigElementKey>> & OutElements)
```

AST · строки 121–138

```
125 Инициализирует — : ViewportClient(InViewportClient) , ControlRigShapeActors(InControlRigShapeActors) , Elements(OutElements) , LevelEditorViewportSettings(GetDefault<ULevelEditorViewportSettings>())
130 Если (ensure(InViewportClient))
132   Если (InViewportClient->IsLevelEditorClient())
134     Объявляет — FLevelEditorViewportClient* LevelViewportClient = static_cast<FLevelEditorViewportClient*>(InViewportClient);
135     Записывает в HiddenLayers значение LevelViewportClient->ViewHiddenLayers
```

<a id="sym-46460"></a>

## UE::ControlRigEditMode::FSelectionHelper::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 140 · function

```
bool UE::ControlRigEditMode::FSelectionHelper::IsValid() const
```

AST · строки 140–143

```
142 Возвращает ViewportClient && ViewportClient->Viewport
```

<a id="sym-46461"></a>

## UE::ControlRigEditMode::FSelectionHelper::GetFromFrustum

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 145 · function

```
void UE::ControlRigEditMode::FSelectionHelper::GetFromFrustum(const FConvexVolume & InFrustum) const
```

AST · строки 145–197

```
147 Если (!IsValid())
149   Завершает вызов без значения
153 Объявляет — bool bTransparentBoxSelection = ViewportClient->IsLevelEditorClient() ? LevelEditorViewportSettings->bTransparentBoxSelection : true;
154 Если (!bTransparentBoxSelection)
156   Если (const TOptional<FIntRect> Rect = RectangleFromFrustum(InFrustum))
158     Вызывает GetNonOccludedElements(*Rect)
160   Иначе
162     Записывает в bTransparentBoxSelection значение true
166 Если (bTransparentBoxSelection)
168   Перебор — for (const auto& [WeakControlRig, ShapeActors]: ControlRigShapeActors)
170     Если (TStrongObjectPtr<UControlRig> ControlRig = WeakControlRig.Pin())
172       Если (ControlRig && ControlRig->GetControlsVisible())
174         Перебор — for (AControlRigShapeActor* ShapeActor : ShapeActors)
176           Объявляет — const bool bTreatShape = ShapeActor && ShapeActor->IsSelectable() && !ShapeActor->IsTemporarilyHiddenInEditor();
177           Если (bTreatShape)
179             Перебор — for (UActorComponent* Component : ShapeActor->GetComponents())
181               Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component);
182               Если (PrimitiveComponent && PrimitiveComponent->IsRegistered() && PrimitiveComponent->IsVisibleInEditor())
184                 Если (PrimitiveComponent->IsShown(ViewportClient->EngineShowFlags) && PrimitiveComponent->ComponentIsTouchingSelectionFrustum(InFrustum, false /*only bsp*/, false/*encompass entire*/))
186                   Объявляет — TArray<FRigElementKey>& Controls = Elements.FindOrAdd(ControlRig.Get());
187                   Вызывает Controls.Add(ShapeActor->GetElementKey())
```

<a id="sym-46462"></a>

## UE::ControlRigEditMode::Private::GetHitProxySize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 202 · function

```
uint32 UE::ControlRigEditMode::Private::GetHitProxySize()
```

AST · строки 202–219

```
205 Объявляет — static uint32 HitProxySize = 0;
206 Если (HitProxySize == 0)
208   Записывает в HitProxySize значение 5
209   Если (GIsEditor && GConfig)
211     Объявляет — int32 HitProxySizeFromConfig = 5;
212     Если (GConfig->GetInt( TEXT("UnrealEd.HitProxy"), TEXT("HitProxySize"), HitProxySizeFromConfig, GEditorIni ))
214       Записывает в HitProxySize значение static_cast<uint32>(FMath::Clamp(HitProxySizeFromConfig, 1, MAX_HITPROXYSIZE))
218 Возвращает HitProxySize
```

<a id="sym-46463"></a>

## UE::ControlRigEditMode::FSelectionHelper::RectangleFromFrustum

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 223 · function

```
TOptional<FIntRect> UE::ControlRigEditMode::FSelectionHelper::RectangleFromFrustum(const FConvexVolume & InFrustum) const
```

AST · строки 223–324

```
225 Объявляет — static TOptional<FIntRect> InvalidBox;
227 Если (!IsValid())
229   Возвращает InvalidBox
232 Объявляет — const FConvexVolume::FPlaneArray& Planes = InFrustum.Planes;
233 Объявляет — const int32 NumPlanes = Planes.Num();
234 Если (NumPlanes < 4)
236   Возвращает InvalidBox
239 Объявляет — FSceneInterface* Scene = ViewportClient->GetScene();
240 Если (!Scene)
242   Возвращает InvalidBox
245 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(ViewportClient->Viewport, Scene, ViewportClient->EngineShowFlags ));
246 Объявляет — const FSceneView* SceneView = ViewportClient->CalcSceneView(&ViewFamily);
247 Если (!SceneView)
249   Возвращает InvalidBox
252 Объявляет — FPlane NearPlane;
253 Если (!SceneView->ViewMatrices.GetWorldToClip().GetFrustumNearPlane(NearPlane))
255   Возвращает InvalidBox
258 Объявляет — const FVector& ViewLocation = ViewportClient->GetViewLocation();
261 Объявляет — TArray<FVector> Intersections;
262 Вызывает Intersections.Reserve(4)
263 Объявляет — constexpr double Threshold = FMath::Square(0.001);
264 Цикл — for (uint8 Index = 0; Index < 4; Index++)
266   Объявляет — FVector Direction = FVector::CrossProduct(Planes[Index], Planes[(Index+1)%4]);
267   Объявляет — const double DD = Direction.SizeSquared();
268   Если (DD >= Threshold)
271     Вызывает Direction.Normalize()
272     Вызывает Intersections.Add(FMath::RayPlaneIntersection(ViewLocation, Direction, NearPlane))
276 Если (Intersections.Num() == 4)
279   Объявляет — FVector2D ScreenPos[4];
280   Объявляет — bool bIsProjectionValid = true;
281   Цикл — for (uint8 Index = 0; Index < 4; Index++)
283     Обновляет bIsProjectionValid операцией &= с SceneView->ScreenToPixel(SceneView->WorldToScreen(Intersections[Index]), ScreenPos[Index])
286   Если (bIsProjectionValid)
288     Объявляет — FVector2D& TopLeft = ScreenPos[3], BottomRight = ScreenPos[1];
290     Объявляет — const int32 HitProxySize = Private::GetHitProxySize();
291     Объявляет — const double dHitProxySize(HitProxySize);
293     Если (BottomRight.X - TopLeft.X < 2.0 * dHitProxySize)
295       Объявляет — const double MidX = 0.5 * (BottomRight.X + TopLeft.X);
296       Записывает в TopLeft.X значение MidX - dHitProxySize
297       Записывает в BottomRight.X значение MidX + dHitProxySize
300     Если (BottomRight.Y - TopLeft.Y < 2.0 * dHitProxySize)
302       Объявляет — const double MidY = 0.5 * (BottomRight.Y + TopLeft.Y);
303       Записывает в TopLeft.Y значение MidY - dHitProxySize
304       Записывает в BottomRight.Y значение MidY + dHitProxySize
307     Объявляет — const FIntPoint ViewportSize = ViewportClient->Viewport->GetSizeXY();
309     Объявляет — const int32 MinX = FMath::Clamp(FMath::FloorToInt32(TopLeft.X), 0, ViewportSize.X-1);
310     Объявляет — const int32 MinY = FMath::Clamp(FMath::FloorToInt32(TopLeft.Y), 0, ViewportSize.Y-1);
312     Объявляет — const int32 MinXClamp = (MinX + HitProxySize) > (ViewportSize.X-1) ? MinX + 1 : MinX + HitProxySize;
313     Объявляет — const int32 MinYClamp = (MinY + HitProxySize) > (ViewportSize.Y-1) ? MinY + 1 : MinY + HitProxySize;
315     Объявляет — const int32 MaxX = FMath::Clamp(FMath::CeilToInt32(BottomRight.X), MinXClamp, ViewportSize.X);
316     Объявляет — const int32 MaxY = FMath::Clamp(FMath::CeilToInt32(BottomRight.Y), MinYClamp, ViewportSize.Y);
318     Объявляет — const FIntRect Rect(MinX, MinY, MaxX, MaxY);
319     Возвращает Rect
323 Возвращает InvalidBox
```

<a id="sym-46464"></a>

## UE::ControlRigEditMode::FSelectionHelper::GetNonOccludedElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 326 · function

```
void UE::ControlRigEditMode::FSelectionHelper::GetNonOccludedElements(const FIntRect & InRect) const
```

AST · строки 326–350

```
328 Если (!IsValid())
330   Завершает вызов без значения
334 Вызывает ViewportClient->Viewport->EnumerateHitProxiesInRect(InRect, [this](HHitProxy* HitProxy) { const HActor* ActorHitProxy = HitProxyCast<HActor>(HitProxy); if (const AControlRigShapeActor* ShapeActor = ActorHitProxy ? Cast<AControlRigShapeActor>(ActorHitProxy->Actor) : nullptr) { if (ShapeActor->IsSelectable() && !ShapeActor->IsTemporarilyHiddenInEditor()) { if (UControlRig* ControlRig = ShapeActor->ControlRig.Get()) { TArray<FRigElementKey>& Controls = Elements.FindOrAdd(ControlRig); Controls.AddUnique(ShapeActor->GetElementKey()); } } } return true; })
```

<a id="sym-46465"></a>

## UE::ControlRigEditMode::FSelectionHelper::GetNonOccludedElements::__anon8f5750310102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigEditModeUtil.cpp, строка 335 · function

```
UE::ControlRigEditMode::FSelectionHelper::GetNonOccludedElements::__anon8f5750310102(HHitProxy* HitProxy)
```

Лямбда AST · строки 335–349

```
334 Захват лямбды — [this]
336 Объявляет — const HActor* ActorHitProxy = HitProxyCast<HActor>(HitProxy);
337 Если (const AControlRigShapeActor* ShapeActor = ActorHitProxy ? Cast<AControlRigShapeActor>(ActorHitProxy->Actor) : nullptr)
339   Если (ShapeActor->IsSelectable() && !ShapeActor->IsTemporarilyHiddenInEditor())
341     Если (UControlRig* ControlRig = ShapeActor->ControlRig.Get())
343       Объявляет — TArray<FRigElementKey>& Controls = Elements.FindOrAdd(ControlRig);
344       Вызывает Controls.AddUnique(ShapeActor->GetElementKey())
348 Возвращает true
```

<a id="sym-46466"></a>

## UE::ControlRigBlutility::SupportUtilityActions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 24 · function

```
bool UE::ControlRigBlutility::SupportUtilityActions()
```

AST · строки 24–28

```
26 Объявляет — const UControlRigEditModeSettings* Settings = GetDefault<UControlRigEditModeSettings>();
27 Возвращает Settings ? Settings->bSupportUtilityActions : false
```

<a id="sym-46467"></a>

## UE::ControlRigBlutility::IsControlSelectable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 30 · function

```
bool UE::ControlRigBlutility::IsControlSelectable(const URigHierarchy * InHierarchy,const FRigElementKey & InSelectedKey)
```

AST · строки 30–42

```
32 Объявляет — constexpr uint32 CtrlMask = static_cast<uint32>(ERigElementType::Control);
34 Если (!FRigElementTypeHelper::DoesHave(CtrlMask, InSelectedKey.Type))
36   Возвращает false
39 Объявляет — constexpr bool bDoNotRespectVisibility = false;
40 Объявляет — const FRigControlElement* ControlElement = InHierarchy ? InHierarchy->Find<FRigControlElement>(InSelectedKey) : nullptr;
41 Возвращает ControlElement ? ControlElement->Settings.IsSelectable(bDoNotRespectVisibility) : false
```

<a id="sym-46468"></a>

## UE::ControlRigBlutility::FSelectedRigs::TryAdding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 46 · function

```
void UE::ControlRigBlutility::FSelectedRigs::TryAdding(UControlRig * ControlRig,const USceneComponent * Bound)
```

AST · строки 46–76

```
48 Если (ControlRig)
50   Если (Bound)
52     Если (Bound->IsSelectedInEditor())
54       Возвращает AddSelectedRig(ControlRig)
57     Если (AActor* Actor = Bound->GetTypedOuter<AActor>(); Actor && Actor->IsSelectedInEditor())
59       Возвращает AddSelectedRig(ControlRig)
63   Если (const URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
65     Объявляет — const bool AnySelectedControl = Hierarchy->HasAnythingSelectedByPredicate([Hierarchy](const FRigElementKey& InSelectedKey) { return IsControlSelectable(Hierarchy, InSelectedKey); });
70     Если (AnySelectedControl)
72       Возвращает AddSelectedRig(ControlRig)
```

<a id="sym-46469"></a>

## UE::ControlRigBlutility::FSelectedRigs::TryAdding::__anonb7c99a6d0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 66 · function

```
UE::ControlRigBlutility::FSelectedRigs::TryAdding::__anonb7c99a6d0102(const FRigElementKey& InSelectedKey)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [Hierarchy]
67 Возвращает IsControlSelectable(Hierarchy, InSelectedKey)
```

<a id="sym-46470"></a>

## UE::ControlRigBlutility::FSelectedRigs::AddSelectedRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 78 · function

```
void UE::ControlRigBlutility::FSelectedRigs::AddSelectedRig(UControlRig * ControlRig)
```

AST · строки 78–103

```
80 Вызывает SelectedRigs.Add(ControlRig)
83 Если (UModularRig* ModularRig = Cast<UModularRig>(ControlRig))
85   Объявляет — TSet<UControlRig*> SelectedModules;
86   Объявляет — const URigHierarchy* Hierarchy = ModularRig->GetHierarchy();
87   Перебор — for (const FRigElementKey& Control: Hierarchy->GetSelectedKeys(ERigElementType::Control))
89     Если (const FName ModuleName = Hierarchy->GetModuleFName(Control); ModuleName != NAME_None)
91       Объявляет — const FRigModuleInstance* Module = ModularRig->FindModule(ModuleName);
92       Если (UControlRig* ModuleRig = Module ? Module->GetRig() : nullptr)
94         Вызывает SelectedModules.Add(ModuleRig)
98   Если (!SelectedModules.IsEmpty())
100     Вызывает SelectedModulesPerRig.Emplace(ControlRig, MoveTemp(SelectedModules))
```

<a id="sym-46471"></a>

## UE::ControlRigBlutility::GetBoundComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 109 · function

```
USceneComponent * UE::ControlRigBlutility::GetBoundComponent(const UControlRig * ControlRig,const UWorld * InWorld)
```

AST · строки 109–144

```
111 Объявляет — const TSharedPtr<IControlRigObjectBinding>& ObjectBinding = ControlRig ? ControlRig->GetObjectBinding() : nullptr;
112 Объявляет — UObject* BoundObject = ObjectBinding ? ObjectBinding->GetBoundObject() : nullptr;
113 Если (!BoundObject)
115   Возвращает nullptr
118 Если (USceneComponent* BoundSceneComponent = Cast<USceneComponent>(BoundObject))
120   Возвращает BoundSceneComponent
123 Если (const USkeleton* BoundSkeleton = Cast<USkeleton>(BoundObject))
126   Если (InWorld && InWorld->PersistentLevel)
128     Объявляет — const TObjectPtr<AActor>* PreviewActor = InWorld->PersistentLevel->Actors.FindByPredicate([](const TObjectPtr<AActor>& Actor) { return Actor && Actor->GetClass() == AAnimationEditorPreviewActor::StaticClass(); });
133     Если (PreviewActor)
135       Если (UDebugSkelMeshComponent* DebugComponent = (*PreviewActor)->FindComponentByClass<UDebugSkelMeshComponent>())
137         Возвращает DebugComponent
143 Возвращает nullptr
```

<a id="sym-46472"></a>

## UE::ControlRigBlutility::GetBoundComponent::__anonb7c99a6d0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 129 · function

```
UE::ControlRigBlutility::GetBoundComponent::__anonb7c99a6d0202(const TObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — []
130 Возвращает Actor && Actor->GetClass() == AAnimationEditorPreviewActor::StaticClass()
```

<a id="sym-46473"></a>

## UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 146 · function

```
FControlRigUtilityActions UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions(const UWorld * InWorld,const TArrayView<TWeakObjectPtr<UControlRig>> & InRigs)
```

AST · строки 146–258

```
150 Объявляет — FControlRigUtilityActions Actions;
151 Если (!SupportUtilityActions())
153   Возвращает Actions
156 Объявляет — FSelectedRigs Selection;
157 Перебор — for (const TWeakObjectPtr<UControlRig>& WeakControlRig: InRigs)
159   Если (UControlRig* ControlRig = WeakControlRig.IsValid() ? WeakControlRig.Get() : nullptr)
161     Объявляет — const USceneComponent* Bound = GetBoundComponent(ControlRig, InWorld);
162     Вызывает Selection.TryAdding(ControlRig, Bound)
166 Объявляет — const TArray<UControlRig*> SelectedRigs = MoveTemp(Selection.SelectedRigs);
167 Объявляет — const TMap<UControlRig*, TSet<UControlRig*>> SelectedModulesPerRig = MoveTemp(Selection.SelectedModulesPerRig);
168 Если (SelectedRigs.IsEmpty())
171   Возвращает Actions
174 Объявляет — const bool bOnlyGeneric = [&SelectedRigs]() { if (SelectedRigs.Num() > 1) { for (int32 Index = 1; Index < SelectedRigs.Num(); Index++) { if (SelectedRigs[Index] != SelectedRigs[Index-1]) { return true; } } } return false; }();
189 Объявляет — auto ProcessRigAction = [&Actions, &SelectedRigs, &SelectedModulesPerRig, bOnlyGeneric](const TSharedRef<FAssetActionUtilityPrototype>& ActionUtilityPrototype) { const TArray<TSoftClassPtr<UObject>> SupportedClasses = [ActionUtilityPrototype]() { if (ActionUtilityPrototype->IsLatestVersion() && !ActionUtilityPrototype->GetCallableFunctions().IsEmpty()) { return ActionUtilityPrototype->GetSupportedClasses().FilterByPredicate([](const TSoftClassPtr<UObject>& SupportedClass) { const UClass* SupportedClassPtr = SupportedClass.Get(); return SupportedClassPtr && SupportedClassPtr->IsChildOf(UControlRig::StaticClass()); }); } return TArray<TSoftClassPtr<UObject>>(); }(); if (SupportedClasses.IsEmpty()) { return; } for (UControlRig* SelectedRig : SelectedRigs) { const bool bIsRigSupported = Algo::AnyOf(SupportedClasses, [SelectedRig, bOnlyGeneric, &SelectedModulesPerRig](const TSoftClassPtr<UObject>& SupportedClass) { return bOnlyGeneric ? SupportedClass == UControlRig::StaticClass() : SelectedRig->IsA(SupportedClass.Get()); }); if (bIsRigSupported) { const int32 Index = Actions.SupportedRigs.AddUnique(SelectedRig); Actions.UtilityAndRigIndices.FindOrAdd(ActionUtilityPrototype).Add(Index); } else if (!bOnlyGeneric && SelectedRig->IsModularRig()) { if (UModularRig* ModularRig = Cast<UModularRig>(SelectedRig)) { for (const TSoftClassPtr<UObject>& SupportedClass: SupportedClasses) { if (const TSet<UControlRig*>* SelectedModules = SelectedModulesPerRig.Find(ModularRig)) { for (UControlRig* SelectedModuleRig: *SelectedModules) { if (SelectedModuleRig->IsA(SupportedClass.Get())) { const int32 Index = Actions.SupportedRigs.AddUnique(SelectedModuleRig); Actions.UtilityAndRigIndices.FindOrAdd(ActionUtilityPrototype).Add(Index); } } } } } } } };
244 Объявляет — TArray<FAssetData> UtilAssets;
245 Вызывает FBlutilityMenuExtensions::GetBlutilityClasses(UtilAssets, UActorActionUtility::StaticClass()->GetClassPathName())
246 Перебор — for (const FAssetData& UtilAsset : UtilAssets)
248   Если (const UClass* ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(UtilAsset))
250     Если (ParentClass->IsChildOf(UActorActionUtility::StaticClass()))
252       Вызывает ProcessRigAction(MakeShared<FAssetActionUtilityPrototype>(UtilAsset))
257 Возвращает Actions
```

<a id="sym-46474"></a>

## UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 175 · function

```
UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0302()
```

Лямбда AST · строки 175–187

```
174 Захват лямбды — [&SelectedRigs]
176 Если (SelectedRigs.Num() > 1)
178   Цикл — for (int32 Index = 1; Index < SelectedRigs.Num(); Index++)
180     Если (SelectedRigs[Index] != SelectedRigs[Index-1])
182       Возвращает true
186 Возвращает false
```

<a id="sym-46475"></a>

## UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 190 · function

```
UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0402(const TSharedRef<FAssetActionUtilityPrototype>& ActionUtilityPrototype)
```

Лямбда AST · строки 190–242

```
189 Захват лямбды — [&Actions, &SelectedRigs, &SelectedModulesPerRig, bOnlyGeneric]
191 Объявляет — const TArray<TSoftClassPtr<UObject>> SupportedClasses = [ActionUtilityPrototype]() { if (ActionUtilityPrototype->IsLatestVersion() && !ActionUtilityPrototype->GetCallableFunctions().IsEmpty()) { return ActionUtilityPrototype->GetSupportedClasses().FilterByPredicate([](const TSoftClassPtr<UObject>& SupportedClass) { const UClass* SupportedClassPtr = SupportedClass.Get(); return SupportedClassPtr && SupportedClassPtr->IsChildOf(UControlRig::StaticClass()); }); } return TArray<TSoftClassPtr<UObject>>(); }();
204 Если (SupportedClasses.IsEmpty())
206   Завершает вызов без значения
209 Перебор — for (UControlRig* SelectedRig : SelectedRigs)
211   Объявляет — const bool bIsRigSupported = Algo::AnyOf(SupportedClasses, [SelectedRig, bOnlyGeneric, &SelectedModulesPerRig](const TSoftClassPtr<UObject>& SupportedClass) { return bOnlyGeneric ? SupportedClass == UControlRig::StaticClass() : SelectedRig->IsA(SupportedClass.Get()); });
216   Если (bIsRigSupported)
218     Объявляет — const int32 Index = Actions.SupportedRigs.AddUnique(SelectedRig);
219     Вызывает Actions.UtilityAndRigIndices.FindOrAdd(ActionUtilityPrototype).Add(Index)
221   Иначе
221     Если (!bOnlyGeneric && SelectedRig->IsModularRig())
223       Если (UModularRig* ModularRig = Cast<UModularRig>(SelectedRig))
225         Перебор — for (const TSoftClassPtr<UObject>& SupportedClass: SupportedClasses)
227           Если (const TSet<UControlRig*>* SelectedModules = SelectedModulesPerRig.Find(ModularRig))
229             Перебор — for (UControlRig* SelectedModuleRig: *SelectedModules)
231               Если (SelectedModuleRig->IsA(SupportedClass.Get()))
233                 Объявляет — const int32 Index = Actions.SupportedRigs.AddUnique(SelectedModuleRig);
234                 Вызывает Actions.UtilityAndRigIndices.FindOrAdd(ActionUtilityPrototype).Add(Index)
```

<a id="sym-46476"></a>

## UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0402::__anonb7c99a6d0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 192 · function

```
UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0402::__anonb7c99a6d0502()
```

Лямбда AST · строки 192–202

```
191 Захват лямбды — [ActionUtilityPrototype]
193 Если (ActionUtilityPrototype->IsLatestVersion() && !ActionUtilityPrototype->GetCallableFunctions().IsEmpty())
195   Возвращает ActionUtilityPrototype->GetSupportedClasses().FilterByPredicate([](const TSoftClassPtr<UObject>& SupportedClass) { const UClass* SupportedClassPtr = SupportedClass.Get(); return SupportedClassPtr && SupportedClassPtr->IsChildOf(UControlRig::StaticClass()); })
201 Возвращает TArray<TSoftClassPtr<UObject>>()
```

<a id="sym-46477"></a>

## UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0402::__anonb7c99a6d0502::__anonb7c99a6d0602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 196 · function

```
UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0402::__anonb7c99a6d0502::__anonb7c99a6d0602(const TSoftClassPtr<UObject>& SupportedClass)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — []
197 Объявляет — const UClass* SupportedClassPtr = SupportedClass.Get();
198 Возвращает SupportedClassPtr && SupportedClassPtr->IsChildOf(UControlRig::StaticClass())
```

<a id="sym-46478"></a>

## UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0402::__anonb7c99a6d0702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.cpp, строка 212 · function

```
UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions::__anonb7c99a6d0402::__anonb7c99a6d0702(const TSoftClassPtr<UObject>& SupportedClass)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [SelectedRig, bOnlyGeneric, &SelectedModulesPerRig]
213 Возвращает bOnlyGeneric ? SupportedClass == UControlRig::StaticClass() : SelectedRig->IsA(SupportedClass.Get())
```

<a id="sym-46479"></a>

## UE::ControlRigBlutility::SupportUtilityActions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.h, строка 19 · prototype

```
bool UE::ControlRigBlutility::SupportUtilityActions()
```

[Разбор связанной реализации](symbols-0047.md#sym-46466)

Комментарий исходника

```
Returns true if control rig utility actions are supported.
```

<a id="sym-46480"></a>

## UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlRigUtilityActions.h, строка 25 · prototype

```
FControlRigUtilityActions UE::ControlRigBlutility::FControlRigUtilityActions::GetControlRigUtilityActions(const UWorld * InWorld,const TArrayView<TWeakObjectPtr<UControlRig>> & InRigs)
```

[Разбор связанной реализации](symbols-0047.md#sym-46473)

Комментарий исходника

```
Returns the actions/functions and rigs to which they can be applied.
```

<a id="sym-46481"></a>

## ControlRigEditMode::Shapes::ClearOutHidden

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 23 · function

```
void ControlRigEditMode::Shapes::ClearOutHidden(UControlRig * InControlRig)
```

AST · строки 23–33

```
25 Если (InControlRig == nullptr)
27   Вызывает HiddenControls.Reset()
29 Иначе
31   Вызывает HiddenControls.Remove(InControlRig)
```

<a id="sym-46482"></a>

## ControlRigEditMode::Shapes::ShowControlRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 35 · function

```
void ControlRigEditMode::Shapes::ShowControlRigControls(UControlRig * InControlRig,const TSet<FString> & InNames,bool bVal)
```

AST · строки 35–55

```
37 Если (InControlRig)
39   Объявляет — FControls& Names = HiddenControls.FindOrAdd(InControlRig);
40   Если (bVal)
42     Перебор — for (const FString& Name : InNames)
44       Вызывает Names.ControlNames.Remove(Name)
47   Иначе
49     Перебор — for (const FString& Name : InNames)
51       Вызывает Names.ControlNames.Add(Name)
```

<a id="sym-46483"></a>

## ControlRigEditMode::Shapes::IsSupportedControlType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 57 · function

```
bool ControlRigEditMode::Shapes::IsSupportedControlType(const ERigControlType & ControlType)
```

AST · строки 57–81

```
59 Выбор ветви — switch (ControlType)
61   Ветка ERigControlType::Float
62   Ветка ERigControlType::ScaleFloat
63   Ветка ERigControlType::Integer
64   Ветка ERigControlType::Vector2D
65   Ветка ERigControlType::Position
66   Ветка ERigControlType::Scale
67   Ветка ERigControlType::Rotator
68   Ветка ERigControlType::Transform
69   Ветка ERigControlType::TransformNoScale
70   Ветка ERigControlType::EulerTransform
72     Возвращает true
74   Ветка default
76     Выходит из ближайшего цикла или switch — break;
80 Возвращает false
```

<a id="sym-46484"></a>

## ControlRigEditMode::Shapes::IsModeSupported

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 83 · function

```
bool ControlRigEditMode::Shapes::IsModeSupported(const ERigControlType & InControlType,const UE::Widget::EWidgetMode & InMode)
```

AST · строки 83–169

```
85 Если (IsSupportedControlType(InControlType))
87   Выбор ветви — switch (InMode)
89     Ветка UE::Widget::WM_None
90       Возвращает true
91     Ветка UE::Widget::WM_Rotate
93       Выбор ветви — switch (InControlType)
95         Ветка ERigControlType::Rotator
96         Ветка ERigControlType::Transform
97         Ветка ERigControlType::TransformNoScale
98         Ветка ERigControlType::EulerTransform
100           Возвращает true
102         Ветка default
104           Выходит из ближайшего цикла или switch — break;
107       Выходит из ближайшего цикла или switch — break;
109     Ветка UE::Widget::WM_Translate
111       Выбор ветви — switch (InControlType)
113         Ветка ERigControlType::Float
114         Ветка ERigControlType::Integer
115         Ветка ERigControlType::Vector2D
116         Ветка ERigControlType::Position
117         Ветка ERigControlType::Transform
118         Ветка ERigControlType::TransformNoScale
119         Ветка ERigControlType::EulerTransform
121           Возвращает true
123         Ветка default
125           Выходит из ближайшего цикла или switch — break;
128       Выходит из ближайшего цикла или switch — break;
130     Ветка UE::Widget::WM_Scale
132       Выбор ветви — switch (InControlType)
134         Ветка ERigControlType::Scale
135         Ветка ERigControlType::ScaleFloat
136         Ветка ERigControlType::Transform
137         Ветка ERigControlType::EulerTransform
139           Возвращает true
141         Ветка default
143           Выходит из ближайшего цикла или switch — break;
146       Выходит из ближайшего цикла или switch — break;
148     Ветка UE::Widget::WM_TranslateRotateZ
150       Выбор ветви — switch (InControlType)
152         Ветка ERigControlType::Transform
153         Ветка ERigControlType::TransformNoScale
154         Ветка ERigControlType::EulerTransform
156           Возвращает true
158         Ветка default
160           Выходит из ближайшего цикла или switch — break;
163       Выходит из ближайшего цикла или switch — break;
168 Возвращает false
```

<a id="sym-46485"></a>

## ControlRigEditMode::Shapes::GetControlsEligibleForShapes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 171 · function

```
void ControlRigEditMode::Shapes::GetControlsEligibleForShapes(const UControlRig * InControlRig,TArray<FRigControlElement * > & OutControls)
```

AST · строки 171–186

```
173 Вызывает OutControls.Reset()
175 Объявляет — const URigHierarchy* Hierarchy = InControlRig ? InControlRig->GetHierarchy() : nullptr;
176 Если (!Hierarchy)
178   Завершает вызов без значения
181 Записывает в OutControls значение Hierarchy->GetFilteredElements<FRigControlElement>([](const FRigControlElement* ControlElement) { const FRigControlSettings& ControlSettings = ControlElement->Settings; return ControlSettings.SupportsShape() && IsSupportedControlType(ControlSettings.ControlType); })
```

<a id="sym-46486"></a>

## ControlRigEditMode::Shapes::GetControlsEligibleForShapes::__anon27b190900102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 182 · function

```
ControlRigEditMode::Shapes::GetControlsEligibleForShapes::__anon27b190900102(const FRigControlElement* ControlElement)
```

Лямбда AST · строки 182–185

```
181 Захват лямбды — []
183 Объявляет — const FRigControlSettings& ControlSettings = ControlElement->Settings;
184 Возвращает ControlSettings.SupportsShape() && IsSupportedControlType(ControlSettings.ControlType)
```

<a id="sym-46487"></a>

## ControlRigEditMode::Shapes::DestroyShapesActorsFromWorld

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 188 · function

```
void ControlRigEditMode::Shapes::DestroyShapesActorsFromWorld(const TArray<TObjectPtr<AControlRigShapeActor>> & InShapeActorsToDestroy)
```

AST · строки 188–208

```
192 Объявляет — static constexpr bool bShouldModifyLevel = true;
194 Перебор — for (const TObjectPtr<AControlRigShapeActor>& ShapeActorPtr: InShapeActorsToDestroy)
196   Если (AControlRigShapeActor* ShapeActor = ShapeActorPtr.Get())
198     Если (UWorld* World = ShapeActor->GetWorld())
200       Если (ShapeActor->GetAttachParentActor())
202         Вызывает ShapeActor->DetachFromActor(FDetachmentTransformRules::KeepRelativeTransform)
204       Вызывает World->EditorDestroyActor(ShapeActor,bShouldModifyLevel)
```

<a id="sym-46488"></a>

## ControlRigEditMode::Shapes::FShapeUpdateParams::FShapeUpdateParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 210 · function

```
ControlRigEditMode::Shapes::FShapeUpdateParams::FShapeUpdateParams(const UControlRig * InControlRig,const FTransform & InComponentTransform,const bool InSkeletalMeshVisible,const bool IsInLevelEditor,const bool bInHideControlShapes)
```

AST · строки 210–228

```
216 Инициализирует — : ControlRig(InControlRig) , Hierarchy(InControlRig->GetHierarchy()) , Settings(GetDefault<UControlRigEditModeSettings>()) , ComponentTransform(InComponentTransform) , bIsSkeletalMeshVisible(InSkeletalMeshVisible) , bIsInLevelEditor(IsInLevelEditor) , bHideControlShapes(bInHideControlShapes)
224 Если (IsValid())
226   Записывает в bControlsHiddenInViewport значение bHideControlShapes || !ControlRig->GetControlsVisible() || !bIsSkeletalMeshVisible
```

<a id="sym-46489"></a>

## ControlRigEditMode::Shapes::FShapeUpdateParams::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 230 · function

```
bool ControlRigEditMode::Shapes::FShapeUpdateParams::IsValid() const
```

AST · строки 230–233

```
232 Возвращает ControlRig && Hierarchy && Settings
```

<a id="sym-46490"></a>

## ControlRigEditMode::Shapes::UpdateControlShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.cpp, строка 235 · function

```
void ControlRigEditMode::Shapes::UpdateControlShape(AControlRigShapeActor * InShapeActor,FRigControlElement * InControlElement,const FShapeUpdateParams & InUpdateParams)
```

AST · строки 235–299

```
237 Если (!InShapeActor || !InControlElement || !InUpdateParams.IsValid())
239   Завершает вызов без значения
242 Если (InUpdateParams.bIsGameView)
244   Вызывает InShapeActor->SetIsTemporarilyHiddenInEditor(true)
245   Завершает вызов без значения
249 Объявляет — const FTransform Transform = InUpdateParams.Hierarchy->GetTransform(InControlElement, ERigTransformType::CurrentGlobal);
250 Вызывает InShapeActor->SetActorTransform(Transform * InUpdateParams.ComponentTransform)
252 Объявляет — const FRigControlSettings& ControlSettings = InControlElement->Settings;
255 Объявляет — bool bIsVisible = ControlSettings.IsVisible();
256 Если (const UModularRig* ModularRig = Cast<UModularRig>(InUpdateParams.ControlRig))
258   Объявляет — const FString ModuleName = InUpdateParams.Hierarchy->GetModuleName(InControlElement->GetKey());
259   Если (const FRigModuleInstance* Module = ModularRig->FindModule(*ModuleName))
261     Обновляет bIsVisible операцией &= с Module->GetRig()->GetControlsVisible()
264 Объявляет — bool bRespectVisibilityForSelection = !InUpdateParams.bIsInLevelEditor;
266 Объявляет — const bool bControlsHiddenInViewport = InUpdateParams.bHideControlShapes || !InUpdateParams.ControlRig->GetControlsVisible() || !InUpdateParams.bIsSkeletalMeshVisible;
271 Если (!bControlsHiddenInViewport)
273   Если (ControlSettings.AnimationType == ERigControlAnimationType::ProxyControl)
275     Записывает в bRespectVisibilityForSelection значение false
276     Если (InUpdateParams.Settings->bShowAllProxyControls)
278       Записывает в bIsVisible значение true
283 Если (bIsVisible)
285   Если (FControls* HiddenControlNames = HiddenControls.Find(InShapeActor->ControlRig))
287     Записывает в bIsVisible значение HiddenControlNames->ControlNames.Contains(InControlElement->GetName()) == false
291 Вызывает InShapeActor->SetIsTemporarilyHiddenInEditor(!bIsVisible || InUpdateParams.bControlsHiddenInViewport)
294 Вызывает InShapeActor->SetShapeColor(InShapeActor->OverrideColor.A < SMALL_NUMBER ? ControlSettings.ShapeColor : InShapeActor->OverrideColor)
298 Вызывает InShapeActor->SetSelectable( ControlSettings.IsSelectable(bRespectVisibilityForSelection) )
```

<a id="sym-46491"></a>

## ControlRigEditMode::Shapes::IsSupportedControlType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.h, строка 19 · prototype

```
bool ControlRigEditMode::Shapes::IsSupportedControlType(const ERigControlType & ControlType)
```

[Разбор связанной реализации](symbols-0047.md#sym-46483)

<a id="sym-46492"></a>

## ControlRigEditMode::Shapes::IsModeSupported

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.h, строка 22 · prototype

```
bool ControlRigEditMode::Shapes::IsModeSupported(const ERigControlType & InControlType,const UE::Widget::EWidgetMode & InMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46484)

Комментарий исходника

```
Returns true if the control type supports being modified using this widget mode
```

<a id="sym-46493"></a>

## ControlRigEditMode::Shapes::GetControlsEligibleForShapes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.h, строка 25 · prototype

```
void ControlRigEditMode::Shapes::GetControlsEligibleForShapes(const UControlRig * InControlRig,TArray<FRigControlElement * > & OutControls)
```

[Разбор связанной реализации](symbols-0047.md#sym-46485)

Комментарий исходника

```
Returns the list of controls for which a shape is expected
```

<a id="sym-46494"></a>

## ControlRigEditMode::Shapes::DestroyShapesActorsFromWorld

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.h, строка 28 · prototype

```
void ControlRigEditMode::Shapes::DestroyShapesActorsFromWorld(const TArray<TObjectPtr<AControlRigShapeActor>> & InShapeActorsToDestroy)
```

[Разбор связанной реализации](symbols-0047.md#sym-46487)

Комментарий исходника

```
Destroys shape actors and removes them from their UWorld
```

<a id="sym-46495"></a>

## ControlRigEditMode::Shapes::FShapeUpdateParams::FShapeUpdateParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.h, строка 33 · prototype

```
ControlRigEditMode::Shapes::FShapeUpdateParams::FShapeUpdateParams(const UControlRig * InControlRig,const FTransform & InComponentTransform,const bool InSkeletalMeshVisible,const bool IsInLevelEditor,const bool bInHideControlShapes)
```

[Разбор связанной реализации](symbols-0047.md#sym-46488)

<a id="sym-46496"></a>

## ControlRigEditMode::Shapes::FShapeUpdateParams::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.h, строка 49 · prototype

```
bool ControlRigEditMode::Shapes::FShapeUpdateParams::IsValid() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46489)

<a id="sym-46497"></a>

## ControlRigEditMode::Shapes::UpdateControlShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.h, строка 53 · prototype

```
void ControlRigEditMode::Shapes::UpdateControlShape(AControlRigShapeActor * InShapeActor,FRigControlElement * InControlElement,const FShapeUpdateParams & InUpdateParams)
```

[Разбор связанной реализации](symbols-0047.md#sym-46490)

Комментарий исходника

```
Updates shape actors transform, visibility, etc.
```

<a id="sym-46498"></a>

## ControlRigEditMode::Shapes::ClearOutHidden

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.h, строка 57 · prototype

```
void ControlRigEditMode::Shapes::ClearOutHidden(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46481)

Комментарий исходника

```
handle per control visibility by keeping list of hidden controls. We won't create these when requested
clear out the hidden ones on this control rig or all if InControlRig is null
```

<a id="sym-46499"></a>

## ControlRigEditMode::Shapes::ShowControlRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/ControlShapeActorHelper.h, строка 59 · prototype

```
void ControlRigEditMode::Shapes::ShowControlRigControls(UControlRig * InControlRig,const TSet<FString> & Names,bool bVal)
```

[Разбор связанной реализации](symbols-0047.md#sym-46482)

Комментарий исходника

```
user is responsible to make sure we recreate them at some other point after the map is set up
```

<a id="sym-46500"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::~FRigSelectionViewModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.cpp, строка 9 · function

```
UE::ControlRigEditor::FRigSelectionViewModel::~FRigSelectionViewModel()
```

Передаёт управление CleanupSubscriptions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает CleanupSubscriptions()
```

<a id="sym-46501"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::SetControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.cpp, строка 14 · function

```
void UE::ControlRigEditor::FRigSelectionViewModel::SetControls(TConstArrayView<TWeakObjectPtr<UControlRig>> InControlRigs)
```

AST · строки 14–28

```
16 Вызывает CleanupSubscriptions()
18 Перебор — for (const TWeakObjectPtr<UControlRig>& WeakControlRig : InControlRigs)
20   Если (UControlRig* ControlRig = WeakControlRig.Get())
22     Вызывает RuntimeRigs.AddUnique(ControlRig)
23     Вызывает ControlRig->ControlSelected().AddRaw(this, &FRigSelectionViewModel::BroadcastOnRigElementSelected)
27 Вызывает OnControlsChangedDelegate.Broadcast()
```

<a id="sym-46502"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::CleanupSubscriptions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.cpp, строка 30 · function

```
void UE::ControlRigEditor::FRigSelectionViewModel::CleanupSubscriptions()
```

AST · строки 30–41

```
32 Перебор — for (const TWeakObjectPtr<UControlRig>& WeakControlRig : RuntimeRigs)
34   Если (UControlRig* ControlRig = WeakControlRig.Get())
36     Вызывает ControlRig->ControlSelected().RemoveAll(this)
40 Вызывает RuntimeRigs.Reset()
```

<a id="sym-46503"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::BroadcastOnRigElementSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.cpp, строка 43 · function

```
void UE::ControlRigEditor::FRigSelectionViewModel::BroadcastOnRigElementSelected(UControlRig * InSubject,FRigControlElement * InElement,bool bIsSelected)
```

Передаёт управление OnControlSelectedDelegate.Broadcast с аргументами InSubject, InElement, bIsSelected. Сам вызов записан как отдельная инструкция.

AST · строки 43–48

```
47 Вызывает OnControlSelectedDelegate.Broadcast(InSubject, InElement, bIsSelected)
```

<a id="sym-46504"></a>

## UE::ControlRigEditor::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.h, строка 10 · prototype

```
UE::ControlRigEditor::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnControlSelected,UControlRig *,FRigControlElement *,bool)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControlSelected,UControlRig *,FRigControlElement *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-46505"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::~FRigSelectionViewModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.h, строка 21 · prototype

```
UE::ControlRigEditor::FRigSelectionViewModel::~FRigSelectionViewModel()
```

[Разбор связанной реализации](symbols-0047.md#sym-46500)

<a id="sym-46506"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::SetControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.h, строка 24 · prototype

```
void UE::ControlRigEditor::FRigSelectionViewModel::SetControls(TConstArrayView<TWeakObjectPtr<UControlRig>> InControlRigs)
```

[Разбор связанной реализации](symbols-0047.md#sym-46501)

Комментарий исходника

```
Called when the global array of control rigs that the user is working on changes.
```

<a id="sym-46507"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.h, строка 27 · function

```
TConstArrayView<TWeakObjectPtr<UControlRig>> UE::ControlRigEditor::FRigSelectionViewModel::GetControlRigs() const
```

AST · строки 27–27

```
27 Возвращает RuntimeRigs
```

<a id="sym-46508"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::OnControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.h, строка 30 · function

```
FOnControlSelected & UE::ControlRigEditor::FRigSelectionViewModel::OnControlSelected()
```

Границы Ctags · строки 30–30

```
30 Возвращает OnControlSelectedDelegate
```

<a id="sym-46509"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::OnControlsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.h, строка 32 · function

```
FOnControlsChanged & UE::ControlRigEditor::FRigSelectionViewModel::OnControlsChanged()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnControlsChangedDelegate
```

<a id="sym-46510"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::CleanupSubscriptions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.h, строка 46 · prototype

```
void UE::ControlRigEditor::FRigSelectionViewModel::CleanupSubscriptions()
```

[Разбор связанной реализации](symbols-0047.md#sym-46502)

Комментарий исходника

```
Unbinds all subscriptions.
```

<a id="sym-46511"></a>

## UE::ControlRigEditor::FRigSelectionViewModel::BroadcastOnRigElementSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Models/RigSelectionViewModel.h, строка 48 · prototype

```
void UE::ControlRigEditor::FRigSelectionViewModel::BroadcastOnRigElementSelected(UControlRig * InSubject,FRigControlElement * InElement,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0047.md#sym-46503)

<a id="sym-46512"></a>

## SComponentPickerPopup::DECLARE_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SComponentPickerPopup.h, строка 21 · prototype

```
SComponentPickerPopup::DECLARE_DELEGATE_OneParam(FOnComponentChosen,FName)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComponentChosen,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-46513"></a>

## SComponentPickerPopup::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SComponentPickerPopup.h, строка 23 · function

```
SComponentPickerPopup::SLATE_BEGIN_ARGS(SComponentPickerPopup)
```

AST · строки 23–25

```
24 Инициализирует — : _Actor(NULL), _bCheckForSockets(true)
25 Пустое тело функции.
```

<a id="sym-46514"></a>

## SComponentPickerPopup::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SComponentPickerPopup.h, строка 28 · prototype

```
SComponentPickerPopup::SLATE_ARGUMENT(AActor *,Actor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
An actor with components
```

<a id="sym-46515"></a>

## SComponentPickerPopup::MakeListViewWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SComponentPickerPopup.h, строка 45 · function

```
TSharedRef<ITableRow> SComponentPickerPopup::MakeListViewWidget(TSharedPtr<FName> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 45–51

```
47 Возвращает SNew(STableRow< TSharedPtr<FName> >, OwnerTable) [ SNew(STextBlock).Text(FText::FromName(*InItem.Get())) ]
```

<a id="sym-46516"></a>

## SComponentPickerPopup::OnComponentSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SComponentPickerPopup.h, строка 53 · function

```
void SComponentPickerPopup::OnComponentSelected(TSharedPtr<FName> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 53–61

```
55 Вызывает FSlateApplication::Get().DismissAllMenus()
57 Если (OnComponentChosen.IsBound())
59   Вызывает OnComponentChosen.Execute(*InItem.Get())
```

<a id="sym-46517"></a>

## SComponentPickerPopup::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SComponentPickerPopup.h, строка 64 · function

```
void SComponentPickerPopup::Construct(const FArguments & InArgs)
```

AST · строки 64–114

```
66 Записывает в OnComponentChosen значение InArgs._OnComponentChosen
67 Объявляет — AActor* Actor = InArgs._Actor;
68 Объявляет — bool bCheckForSockets = InArgs._bCheckForSockets;
70 Объявляет — TInlineComponentArray<USceneComponent*> Components(Actor);
72 Вызывает ComponentNames.Empty()
73 Перебор — for (USceneComponent* Component : Components)
75   Если (bCheckForSockets == false || Component->HasAnySockets())
77     Вызывает ComponentNames.Add(MakeShareable(new FName(Component->GetFName())))
82 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Background"))) .Padding(5) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 1.0f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("SocketChooser.TitleFont"))) .Text(NSLOCTEXT("ComponentChooser", "ChooseComponentLabel", "Choose Component")) ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(512) [ SNew(SBox) .WidthOverride(256) .Content() [ SNew(SListView< TSharedPtr<FName> >) .ListItemsSource(&ComponentNames) .OnGenerateRow(this, &SComponentPickerPopup::MakeListViewWidget) .OnSelectionChanged(this, &SComponentPickerPopup::OnComponentSelected) ] ] ] ]
```

<a id="sym-46518"></a>

## SControlPicker::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.cpp, строка 24 · function

```
void SControlPicker::Construct(const FArguments & InArgs,UWorld * InWorld)
```

AST · строки 24–31

```
26 Операция — ChildSlot [ SAssignNew(EditorUserWidgetHost, SEditorUserWidgetHost, InWorld) .Visibility(this, &SControlPicker::ShowWidgetHost) ]
```

<a id="sym-46519"></a>

## SControlPicker::SetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.cpp, строка 33 · function

```
void SControlPicker::SetControlRig(UControlRig * InRig)
```

AST · строки 33–39

```
35 Если (InRig != RigPtr.Get())
37   Записывает в RigPtr значение InRig
```

<a id="sym-46520"></a>

## SControlPicker::GetRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.cpp, строка 41 · function

```
UControlRig * SControlPicker::GetRig() const
```

Возвращает результат RigPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает RigPtr.Get()
```

<a id="sym-46521"></a>

## SControlPicker::ShowWidgetHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.cpp, строка 46 · function

```
EVisibility SControlPicker::ShowWidgetHost() const
```

AST · строки 46–49

```
48 Возвращает (GetRig() != nullptr) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-46522"></a>

## SControlPicker::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 23 · function

```
SControlPicker::SLATE_BEGIN_ARGS(SControlPicker)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-46523"></a>

## SControlPicker::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 25 · prototype

```
SControlPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-46524"></a>

## SControlPicker::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 27 · prototype

```
void SControlPicker::Construct(const FArguments & InArgs,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0047.md#sym-46518)

<a id="sym-46525"></a>

## SControlPicker::SetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 30 · prototype

```
void SControlPicker::SetControlRig(UControlRig * InRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46519)

Комментарий исходника

```
Set the rig to display manipulators for
```

<a id="sym-46526"></a>

## SControlPicker::SetSelectedManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 33 · prototype

```
void SControlPicker::SetSelectedManipulators(const TArray<FName> & Manipulators)
```

Комментарий исходника

```
Set the manipulators that are currently selected
```

<a id="sym-46527"></a>

## SControlPicker::SelectManipulator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 36 · prototype

```
void SControlPicker::SelectManipulator(FName ManipulatorName,bool bAddToSelection)
```

Комментарий исходника

```
Call when a button is clicked, will fire OnManipulatorsPicked
```

<a id="sym-46528"></a>

## SControlPicker::ClearSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 38 · prototype

```
void SControlPicker::ClearSelection()
```

Комментарий исходника

```
Call when background clicked, will fired OnManipulatorsPicked
```

<a id="sym-46529"></a>

## SControlPicker::SelectAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 40 · prototype

```
void SControlPicker::SelectAll()
```

Комментарий исходника

```
Select all manipulators
```

<a id="sym-46530"></a>

## SControlPicker::IsManipulatorSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 43 · prototype

```
bool SControlPicker::IsManipulatorSelected(FName ManipulatorName)
```

Комментарий исходника

```
Returns whether a particular manipulator is selected
```

<a id="sym-46531"></a>

## SControlPicker::GetRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 46 · prototype

```
UControlRig * SControlPicker::GetRig() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46520)

Комментарий исходника

```
Returns the rig we are displaying controls for
```

<a id="sym-46532"></a>

## SControlPicker::IsControlIK

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 49 · prototype

```
bool SControlPicker::IsControlIK(FName ControlName) const
```

Комментарий исходника

```
See if the limb/spine is in IK mode, or FK
```

<a id="sym-46533"></a>

## SControlPicker::ToggleControlKinematicMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 52 · prototype

```
void SControlPicker::ToggleControlKinematicMode(FName ControlName)
```

Комментарий исходника

```
Toggle kinematic mode for a limb/spine, by name
```

<a id="sym-46534"></a>

## SControlPicker::ShowWidgetHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlPicker.h, строка 56 · prototype

```
EVisibility SControlPicker::ShowWidgetHost() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46521)

<a id="sym-46535"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 66 · prototype

```
DECLARE_DELEGATE_OneParam(FCreateControlAssetDelegate,FString)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FCreateControlAssetDelegate,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-46536"></a>

## FCreateControlAssetRigDialog::GetControlAssetParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 71 · prototype

```
void FCreateControlAssetRigDialog::GetControlAssetParams(FControlRigAssetType Type,FCreateControlAssetDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0047.md#sym-46543)

<a id="sym-46537"></a>

## SCreateControlAssetRigDialog::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 77 · function

```
SCreateControlAssetRigDialog::SLATE_BEGIN_ARGS(SCreateControlAssetRigDialog)
```

AST · строки 77–78

```
77 Инициализирует — : _AssetType(FControlRigAssetType::ControlRigPose)
78 Пустое тело функции.
```

<a id="sym-46538"></a>

## SCreateControlAssetRigDialog::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 80 · prototype

```
SCreateControlAssetRigDialog::SLATE_ARGUMENT(FControlRigAssetType,AssetType)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-46539"></a>

## SCreateControlAssetRigDialog::~SCreateControlAssetRigDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 86 · function

```
SCreateControlAssetRigDialog::~SCreateControlAssetRigDialog()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-46540"></a>

## SCreateControlAssetRigDialog::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 90 · function

```
void SCreateControlAssetRigDialog::Construct(const FArguments & InArgs)
```

AST · строки 90–153

```
92 Записывает в AssetType значение InArgs._AssetType
94 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
96 Объявляет — FDetailsViewArgs DetailsViewArgs;
97 Записывает в DetailsViewArgs.bShowOptions значение false
98 Записывает в DetailsViewArgs.bAllowSearch значение false
99 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
100 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
101 Записывает в DetailsViewArgs.bLockable значение false
102 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
103 Записывает в DetailsViewArgs.ViewIdentifier значение "Create Control Asset"
105 Записывает в DetailView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
107 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ DetailView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5.f) [ SNew(SButton) .ContentPadding(FMargin(10, 5)) .Text(LOCTEXT("CreateControlAssetRig", "Create Asset")) .OnClicked(this, &SCreateControlAssetRigDialog::OnCreateControlAssetRig) ] ]
129 Выбор ветви — switch (AssetType)
131   Ветка FControlRigAssetType::ControlRigPose
133     Объявляет — UCreateControlPoseAssetRigSettings* AssetSettings = GetMutableDefault<UCreateControlPoseAssetRigSettings>();
134     Вызывает DetailView->SetObject(AssetSettings)
135     Выходит из ближайшего цикла или switch — break;
151 Операция — ;
```

<a id="sym-46541"></a>

## SCreateControlAssetRigDialog::SetDelegate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 155 · function

```
void SCreateControlAssetRigDialog::SetDelegate(FCreateControlAssetDelegate & InDelegate)
```

Выполняет присваивание Delegate из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в Delegate значение InDelegate
```

<a id="sym-46542"></a>

## SCreateControlAssetRigDialog::OnCreateControlAssetRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 162 · function

```
FReply SCreateControlAssetRigDialog::OnCreateControlAssetRig()
```

AST · строки 162–199

```
164 Объявляет — FString AssetName("");
165 Выбор ветви — switch (AssetType)
167   Ветка FControlRigAssetType::ControlRigPose
169     Объявляет — UCreateControlPoseAssetRigSettings* AssetSettings = GetMutableDefault<UCreateControlPoseAssetRigSettings>();
170     Записывает в AssetName значение AssetSettings->AssetName
171     Выходит из ближайшего цикла или switch — break;
187 Операция — ;
189 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
190 Если (Delegate.IsBound())
192   Вызывает Delegate.Execute(AssetName)
194 Если (Window.IsValid())
196   Вызывает Window->RequestDestroyWindow()
198 Возвращает FReply::Handled()
```

<a id="sym-46543"></a>

## FCreateControlAssetRigDialog::GetControlAssetParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 206 · function

```
void FCreateControlAssetRigDialog::GetControlAssetParams(FControlRigAssetType Type,FCreateControlAssetDelegate & InDelegate)
```

AST · строки 206–238

```
208 Объявляет — FText TitleText;
209 Выбор ветви — switch (Type)
211   Ветка FControlRigAssetType::ControlRigPose
212     Записывает в TitleText значение LOCTEXT("CreateControlAssetRigPose", "Create Control Rig Pose")
213     Выходит из ближайшего цикла или switch — break;
214   Ветка FControlRigAssetType::ControlRigAnimation
215     Записывает в TitleText значение LOCTEXT("CreateControlAssetRigAnimation", "Create Control Rig Animation")
216     Выходит из ближайшего цикла или switch — break;
217   Ветка FControlRigAssetType::ControlRigSelectionSet
218     Записывает в TitleText значение LOCTEXT("CreateControlAssetRigSelectionSet", "Create Control Rig Selection Set")
219     Выходит из ближайшего цикла или switch — break;
220 Операция — ;
224 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(TitleText) .HasCloseButton(true) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(400.0f, 200.0f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false);
232 Объявляет — TSharedRef<SCreateControlAssetRigDialog> DialogWidget = SNew(SCreateControlAssetRigDialog).AssetType(Type);
233 Вызывает DialogWidget->SetDelegate(InDelegate)
234 Вызывает Window->SetContent(DialogWidget)
236 Вызывает FSlateApplication::Get().AddWindow(Window)
```

<a id="sym-46544"></a>

## SControlRigPoseAnimSelectionToolbar::SControlRigPoseAnimSelectionToolbar

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 249 · prototype

```
SControlRigPoseAnimSelectionToolbar::SControlRigPoseAnimSelectionToolbar()
```

[Разбор связанной реализации](symbols-0047.md#sym-46550)

Комментарий исходника

```
Default constructor.
```

<a id="sym-46545"></a>

## SControlRigPoseAnimSelectionToolbar::~SControlRigPoseAnimSelectionToolbar

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 252 · prototype

```
SControlRigPoseAnimSelectionToolbar::~SControlRigPoseAnimSelectionToolbar()
```

[Разбор связанной реализации](symbols-0047.md#sym-46551)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-46546"></a>

## SControlRigPoseAnimSelectionToolbar::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 254 · function

```
SControlRigPoseAnimSelectionToolbar::SLATE_BEGIN_ARGS(SControlRigPoseAnimSelectionToolbar)
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-46547"></a>

## SControlRigPoseAnimSelectionToolbar::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 255 · prototype

```
SControlRigPoseAnimSelectionToolbar::SLATE_ARGUMENT(SControlRigBaseListWidget *,OwningControlRigWidget)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-46548"></a>

## SControlRigPoseAnimSelectionToolbar::MakeControlRigAssetDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 260 · prototype

```
void SControlRigPoseAnimSelectionToolbar::MakeControlRigAssetDialog(FControlRigAssetType Type,bool bSelectAll)
```

[Разбор связанной реализации](symbols-0047.md#sym-46553)

<a id="sym-46549"></a>

## SControlRigPoseAnimSelectionToolbar::CanExecuteMakeControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 261 · prototype

```
bool SControlRigPoseAnimSelectionToolbar::CanExecuteMakeControlRigAsset()
```

[Разбор связанной реализации](symbols-0047.md#sym-46555)

<a id="sym-46550"></a>

## SControlRigPoseAnimSelectionToolbar::SControlRigPoseAnimSelectionToolbar

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 271 · function

```
SControlRigPoseAnimSelectionToolbar::SControlRigPoseAnimSelectionToolbar()
```

AST · строки 271–273

```
271 Инициализирует — :OwningControlRigWidget(nullptr)
272 Пустое тело функции.
```

<a id="sym-46551"></a>

## SControlRigPoseAnimSelectionToolbar::~SControlRigPoseAnimSelectionToolbar

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 275 · function

```
SControlRigPoseAnimSelectionToolbar::~SControlRigPoseAnimSelectionToolbar()
```

AST · строки 275–277

```
276 Пустое тело функции.
```

<a id="sym-46552"></a>

## SControlRigPoseAnimSelectionToolbar::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 280 · function

```
void SControlRigPoseAnimSelectionToolbar::Construct(const FArguments & InArgs)
```

AST · строки 280–416

```
283 Записывает в OwningControlRigWidget значение InArgs._OwningControlRigWidget
285 Объявляет — FToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None, TSharedPtr<FExtender>(), true);
286 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Visible)
287 Объявляет — FUIAction CreatePoseDialog( FExecuteAction::CreateRaw(this, &SControlRigPoseAnimSelectionToolbar::MakeControlRigAssetDialog, FControlRigAssetType::ControlRigPose,false), FCanExecuteAction::CreateRaw(this, &SControlRigPoseAnimSelectionToolbar::CanExecuteMakeControlRigAsset));
301 Вызывает ToolbarBuilder.BeginSection("Create")
303 Вызывает ToolbarBuilder.AddToolBarButton(CreatePoseDialog, NAME_None, LOCTEXT("CreatePose", "Create Pose"), LOCTEXT("CreatePoseTooltip", "Create pose asset from selection."), FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.CreatePose")), EUserInterfaceActionType::Button )
382 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(0.0f) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) [ ToolbarBuilder.MakeWidget() ] ] /* + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) [ RightToolbarBuilder.MakeWidget() ] ]*/ ]
```

<a id="sym-46553"></a>

## SControlRigPoseAnimSelectionToolbar::MakeControlRigAssetDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 418 · function

```
void SControlRigPoseAnimSelectionToolbar::MakeControlRigAssetDialog(FControlRigAssetType Type,bool bSelectAll)
```

AST · строки 418–490

```
420 Объявляет — FControlRigEditMode* ControlRigEditMode = OwningControlRigWidget->GetEditMode();
421 Если (!ControlRigEditMode)
423   Завершает вызов без значения
426 Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> AllSelectedControls;
427 Вызывает ControlRigEditMode->GetAllSelectedControls(AllSelectedControls)
429 Если (AllSelectedControls.Num() > 1)
431   Завершает вызов без значения
434 Если (AllSelectedControls.Num() <= 0)
436   Объявляет — FText ConfirmDelete = LOCTEXT("ConfirmNoSelectedControls", "You are saving a Pose with no selected Controls - are you sure?");
438   Объявляет — FSuppressableWarningDialog::FSetupInfo Info(ConfirmDelete, LOCTEXT("SavePose", "Save Pose"), "SavePose_Warning");
439   Записывает в Info.ConfirmText значение LOCTEXT("SavePose_Yes", "Yes")
440   Записывает в Info.CancelText значение LOCTEXT("SavePose_No", "No")
442   Объявляет — FSuppressableWarningDialog SavePose(Info);
443   Если (SavePose.ShowModal() == FSuppressableWarningDialog::Cancel)
445     Завершает вызов без значения
449 Объявляет — FCreateControlAssetDelegate GetNameCallback = FCreateControlAssetDelegate::CreateLambda([this, Type, bSelectAll](FString AssetName) { if (OwningControlRigWidget) { FString Path = OwningControlRigWidget->GetCurrentlySelectedPath(); FControlRigEditMode* ControlRigEditMode = OwningControlRigWidget->GetEditMode(); if (ControlRigEditMode ) { TMap<UControlRig*, TArray<FRigElementKey>> AllSelectedControls; ControlRigEditMode->GetAllSelectedControls(AllSelectedControls); if (AllSelectedControls.Num() == 1) { TArray<UControlRig*> ControlRigs; AllSelectedControls.GenerateKeyArray(ControlRigs); UControlRig* ControlRig =ControlRigs[0]; UObject* NewAsset = nullptr; switch (Type) { case FControlRigAssetType::ControlRigPose: NewAsset = FControlRigToolAsset::SaveAsset<UControlRigPoseAsset>(ControlRig, Path, AssetName, bSelectAll); break; case FControlRigAssetType::ControlRigAnimation: break; case FControlRigAssetType::ControlRigSelectionSet: break; default: break; }; if (NewAsset) { FControlRigView::CaptureThumbnail(NewAsset); OwningControlRigWidget->SelectThisAsset(NewAsset); } } } } });
489 Вызывает FCreateControlAssetRigDialog::GetControlAssetParams(Type, GetNameCallback)
```

<a id="sym-46554"></a>

## SControlRigPoseAnimSelectionToolbar::MakeControlRigAssetDialog::__anon2c5b5f760102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 450 · function

```
SControlRigPoseAnimSelectionToolbar::MakeControlRigAssetDialog::__anon2c5b5f760102(FString AssetName)
```

Лямбда AST · строки 450–487

```
449 Захват лямбды — [this, Type, bSelectAll]
451 Если (OwningControlRigWidget)
453   Объявляет — FString Path = OwningControlRigWidget->GetCurrentlySelectedPath();
455   Объявляет — FControlRigEditMode* ControlRigEditMode = OwningControlRigWidget->GetEditMode();
456   Если (ControlRigEditMode )
458     Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> AllSelectedControls;
459     Вызывает ControlRigEditMode->GetAllSelectedControls(AllSelectedControls)
460     Если (AllSelectedControls.Num() == 1)
462       Объявляет — TArray<UControlRig*> ControlRigs;
463       Вызывает AllSelectedControls.GenerateKeyArray(ControlRigs)
464       Объявляет — UControlRig* ControlRig =ControlRigs[0];
465       Объявляет — UObject* NewAsset = nullptr;
466       Выбор ветви — switch (Type)
468         Ветка FControlRigAssetType::ControlRigPose
469           Записывает в NewAsset значение FControlRigToolAsset::SaveAsset<UControlRigPoseAsset>(ControlRig, Path, AssetName, bSelectAll)
471           Выходит из ближайшего цикла или switch — break;
472         Ветка FControlRigAssetType::ControlRigAnimation
473           Выходит из ближайшего цикла или switch — break;
474         Ветка FControlRigAssetType::ControlRigSelectionSet
475           Выходит из ближайшего цикла или switch — break;
476         Ветка default
477           Выходит из ближайшего цикла или switch — break;
478       Операция — ;
479       Если (NewAsset)
481         Вызывает FControlRigView::CaptureThumbnail(NewAsset)
482         Вызывает OwningControlRigWidget->SelectThisAsset(NewAsset)
```

<a id="sym-46555"></a>

## SControlRigPoseAnimSelectionToolbar::CanExecuteMakeControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 492 · function

```
bool SControlRigPoseAnimSelectionToolbar::CanExecuteMakeControlRigAsset()
```

AST · строки 492–509

```
494 Объявляет — FControlRigEditMode* ControlRigEditMode = OwningControlRigWidget->GetEditMode();
495 Если (!ControlRigEditMode)
497   Возвращает false
500 Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> AllSelectedControls;
501 Вызывает ControlRigEditMode->GetAllSelectedControls(AllSelectedControls)
503 Если (AllSelectedControls.Num() != 1)
505   Возвращает false
508 Возвращает true
```

<a id="sym-46556"></a>

## SPathDialogWithAllowList::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 564 · function

```
SPathDialogWithAllowList::SLATE_BEGIN_ARGS(SPathDialogWithAllowList)
```

AST · строки 564–566

```
565 Пустое тело функции.
```

<a id="sym-46557"></a>

## SPathDialogWithAllowList::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 568 · function

```
SPathDialogWithAllowList::SLATE_ARGUMENT(FText,DefaultAssetPath)
```

Границы Ctags · строки 568–574

```
573 Пустое тело функции.
```

<a id="sym-46558"></a>

## SPathDialogWithAllowList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 576 · prototype

```
void SPathDialogWithAllowList::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0047.md#sym-46564)

<a id="sym-46559"></a>

## SPathDialogWithAllowList::ShowModal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 580 · prototype

```
EAppReturnType::Type SPathDialogWithAllowList::ShowModal()
```

[Разбор связанной реализации](symbols-0047.md#sym-46568)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-46560"></a>

## SPathDialogWithAllowList::GetAssetPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 583 · prototype

```
FString SPathDialogWithAllowList::GetAssetPath()
```

[Разбор связанной реализации](symbols-0047.md#sym-46569)

Комментарий исходника

```
Gets the resulting asset path
```

<a id="sym-46561"></a>

## SPathDialogWithAllowList::OnPathChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 586 · prototype

```
void SPathDialogWithAllowList::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-0047.md#sym-46565)

<a id="sym-46562"></a>

## SPathDialogWithAllowList::OnButtonClick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 587 · prototype

```
FReply SPathDialogWithAllowList::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0047.md#sym-46566)

<a id="sym-46563"></a>

## SPathDialogWithAllowList::IsOkButtonEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 588 · prototype

```
bool SPathDialogWithAllowList::IsOkButtonEnabled() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46567)

<a id="sym-46564"></a>

## SPathDialogWithAllowList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 594 · function

```
void SPathDialogWithAllowList::Construct(const FArguments & InArgs)
```

AST · строки 594–665

```
596 Записывает в AssetPath значение FText::FromString(FPackageName::GetLongPackagePath(InArgs._DefaultAssetPath.ToString()))
598 Объявляет — FPathPickerConfig PathPickerConfig;
599 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SPathDialogWithAllowList::OnPathChange)
601 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
603 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SPathDialogWithAllowList_Title", "Select Folder To Contain Poses")) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SelectPath", "Select Path")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] +SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SPathDialogWithAllowList::OnButtonClick, EAppReturnType::Ok) .IsEnabled(this, &SPathDialogWithAllowList::IsOkButtonEnabled) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SPathDialogWithAllowList::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-46565"></a>

## SPathDialogWithAllowList::OnPathChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 667 · function

```
void SPathDialogWithAllowList::OnPathChange(const FString & NewPath)
```

AST · строки 667–670

```
669 Записывает в AssetPath значение FText::FromString(NewPath)
```

<a id="sym-46566"></a>

## SPathDialogWithAllowList::OnButtonClick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 672 · function

```
FReply SPathDialogWithAllowList::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 672–678

```
674 Записывает в UserResponse значение ButtonID
675 Вызывает RequestDestroyWindow()
677 Возвращает FReply::Handled()
```

<a id="sym-46567"></a>

## SPathDialogWithAllowList::IsOkButtonEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 680 · function

```
bool SPathDialogWithAllowList::IsOkButtonEnabled() const
```

AST · строки 680–683

```
682 Возвращает !AssetPath.IsEmptyOrWhitespace()
```

<a id="sym-46568"></a>

## SPathDialogWithAllowList::ShowModal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 685 · function

```
EAppReturnType::Type SPathDialogWithAllowList::ShowModal()
```

AST · строки 685–689

```
687 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
688 Возвращает UserResponse
```

<a id="sym-46569"></a>

## SPathDialogWithAllowList::GetAssetPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 691 · function

```
FString SPathDialogWithAllowList::GetAssetPath()
```

Возвращает результат AssetPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает AssetPath.ToString()
```

<a id="sym-46570"></a>

## SControlRigBaseListWidget::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 699 · function

```
void SControlRigBaseListWidget::Construct(const FArguments & InArgs)
```

AST · строки 699–850

```
701 Записывает в WeakToolkit значение InArgs._InSharedToolkit
702 Объявляет — FControlRigEditMode* EditMode = GetEditMode();
703 Вызывает BindCommands()
705 Объявляет — const UControlRigPoseProjectSettings* PoseSettings = GetDefault<UControlRigPoseProjectSettings>();
708 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
709 Объявляет — FString RootPath = TEXT("/Game");
710 Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
712   Объявляет — const FString EditorWorldPackageName = EditorWorld->GetPackage()->GetName();
713   Если (!EditorWorldPackageName.StartsWith(TEXT("/Temp/")))
715     Объявляет — FString NewPackageFolder = FPackageName::GetLongPackagePath(EditorWorldPackageName);
716     Если (AssetTools.GetWritableFolderPermissionList()->PassesStartsWithFilter(NewPackageFolder))
718       Записывает в RootPath значение NewPackageFolder
723 Объявляет — TArray<FString> PosesDirectories = PoseSettings->GetAssetPaths();
724 Перебор — for (FString& PoseDirectory : PosesDirectories)
727   Если (FPaths::IsRelative(PoseDirectory))
729     Записывает в PoseDirectory значение RootPath / PoseDirectory
732   Если (CurrentlySelectedInternalPath.IsEmpty())
734     Записывает в CurrentlySelectedInternalPath значение PoseDirectory
738 Объявляет — FName CurrentlySelectedVirtualPath;
739 Вызывает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(FStringView(CurrentlySelectedInternalPath), CurrentlySelectedVirtualPath)
741 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
744 Объявляет — FAssetPickerConfig AssetPickerConfig;
747 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UControlRigPoseAsset::StaticClass()->GetClassPathName())
749 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Tile
750 Записывает в AssetPickerConfig.bAllowDragging значение false
751 Записывает в AssetPickerConfig.bCanShowFolders значение true
752 Записывает в AssetPickerConfig.bCanShowRealTimeThumbnails значение true
753 Записывает в AssetPickerConfig.ThumbnailLabel значение EThumbnailLabel::AssetName
754 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение false
755 Вызывает AssetPickerConfig.Filter.PackagePaths.Add(CurrentlySelectedVirtualPath)
756 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SControlRigBaseListWidget::OnAssetSelected)
757 Записывает в AssetPickerConfig.OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &SControlRigBaseListWidget::OnAssetsActivated)
758 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("ControlPoseDialog")
759 Записывает в AssetPickerConfig.bCanShowDevelopersFolder значение true
760 Записывает в AssetPickerConfig.OnFolderEntered значение FOnPathSelected::CreateSP(this, &SControlRigBaseListWidget::HandleAssetViewFolderEntered)
761 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &SControlRigBaseListWidget::OnGetAssetContextMenu)
762 Вызывает AssetPickerConfig.SetFilterDelegates.Add(&SetFilterDelegate)
763 Вызывает AssetPickerConfig.GetCurrentSelectionDelegates.Add(&GetCurrentSelectionDelegate)
764 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Multi
765 Записывает в AssetPickerConfig.bAllowDragging значение false
766 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoPoses_Warning", "No Poses Found, Create One Using Button In Upper Left Corner")
767 Записывает в AssetPickerConfig.OnIsAssetValidForCustomToolTip значение FOnIsAssetValidForCustomToolTip::CreateLambda([](const FAssetData& AssetData) {return AssetData.IsAssetLoaded(); })
769 Объявляет — FPathPickerConfig PathPickerConfig;
770 Записывает в PathPickerConfig.bAddDefaultPath значение true
771 Записывает в PathPickerConfig.bOnPathSelectedPassesVirtualPaths значение false
772 Записывает в PathPickerConfig.DefaultPath значение CurrentlySelectedInternalPath
773 Записывает в CustomFolderPermissionList значение PathPickerConfig.CustomFolderPermissionList = MakeShared<FPathPermissionList>()
774 Перебор — for (const FString& Path : PosesDirectories)
776   Вызывает PathPickerConfig.CustomFolderPermissionList.Get()->AddAllowListItem("PoseLibrary", Path)
779 Записывает в PathPickerConfig.OnGetFolderContextMenu значение FOnGetFolderContextMenu::CreateSP(this, &SControlRigBaseListWidget::OnGetFolderContextMenu)
780 Записывает в PathPickerConfig.bFocusSearchBoxWhenOpened значение false
781 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SControlRigBaseListWidget::HandlePathSelected)
782 Вызывает PathPickerConfig.SetPathsDelegates.Add(&SetPathsDelegate)
783 Записывает в PathPickerConfig.bAllowContextMenu значение true
786 Объявляет — TSharedRef<SVerticalBox> MainVerticalBox = SNew(SVerticalBox);
788 Записывает в AssetPicker значение ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig)
789 Записывает в PathPicker значение ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig)
791 Операция — MainVerticalBox->AddSlot() .AutoHeight() [ SNew(SControlRigPoseAnimSelectionToolbar).OwningControlRigWidget(this) ]
798 Операция — MainVerticalBox->AddSlot() .HAlign(HAlign_Fill) .FillHeight(0.6) .Padding(0, 0, 0, 4) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(0.66f) [ SNew(SSplitter) + SSplitter::Slot() .Value(0.33f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ PathPicker.ToSharedRef() ] ] + SSplitter::Slot() .Value(0.66f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ AssetPicker.ToSharedRef() ] ] ] + SSplitter::Slot() .Value(0.4f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ViewContainer, SBox) .Padding(FMargin(5.0f, 0, 0, 0)) ] ] ]
843 Операция — ChildSlot [ MainVerticalBox ]
848 Записывает в CurrentViewType значение ESelectedControlAsset::Type::None
849 Вызывает CreateCurrentView(nullptr)
```

<a id="sym-46571"></a>

## SControlRigBaseListWidget::Construct::__anon2c5b5f760202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 767 · function

```
SControlRigBaseListWidget::Construct::__anon2c5b5f760202(const FAssetData& AssetData)
```

Лямбда AST · строки 767–767

```
767 Захват лямбды — []
767 Возвращает AssetData.IsAssetLoaded()
```

<a id="sym-46572"></a>

## SControlRigBaseListWidget::~SControlRigBaseListWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 852 · function

```
SControlRigBaseListWidget::~SControlRigBaseListWidget()
```

AST · строки 852–854

```
853 Пустое тело функции.
```

<a id="sym-46573"></a>

## SControlRigBaseListWidget::NotifyUser

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 856 · function

```
void SControlRigBaseListWidget::NotifyUser(FNotificationInfo & NotificationInfo)
```

AST · строки 856–863

```
858 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
859 Если (Notification.IsValid())
861   Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-46574"></a>

## SControlRigBaseListWidget::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 865 · function

```
FControlRigEditMode * SControlRigBaseListWidget::GetEditMode()
```

AST · строки 865–869

```
867 Объявляет — FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(WeakToolkit.Pin()->GetEditorMode());
868 Возвращает ControlRigEditMode
```

<a id="sym-46575"></a>

## SControlRigBaseListWidget::GetAssetNameText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 871 · function

```
FText SControlRigBaseListWidget::GetAssetNameText() const
```

Возвращает результат FText::FromString с аргументами CurrentlyEnteredAssetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–874

```
873 Возвращает FText::FromString(CurrentlyEnteredAssetName)
```

<a id="sym-46576"></a>

## SControlRigBaseListWidget::GetPathNameText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 876 · function

```
FText SControlRigBaseListWidget::GetPathNameText() const
```

Возвращает результат FText::FromString с аргументами CurrentlySelectedInternalPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–879

```
878 Возвращает FText::FromString(CurrentlySelectedInternalPath)
```

<a id="sym-46577"></a>

## SControlRigBaseListWidget::SetCurrentlySelectedPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 881 · function

```
void SControlRigBaseListWidget::SetCurrentlySelectedPath(const FString & NewPath)
```

AST · строки 881–885

```
883 Записывает в CurrentlySelectedInternalPath значение NewPath
884 Вызывает UpdateInputValidity()
```

<a id="sym-46578"></a>

## SControlRigBaseListWidget::GetCurrentlySelectedPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 887 · function

```
FString SControlRigBaseListWidget::GetCurrentlySelectedPath() const
```

AST · строки 887–890

```
889 Возвращает CurrentlySelectedInternalPath
```

<a id="sym-46579"></a>

## SControlRigBaseListWidget::SetCurrentlyEnteredAssetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 891 · function

```
void SControlRigBaseListWidget::SetCurrentlyEnteredAssetName(const FString & NewName)
```

AST · строки 891–895

```
893 Записывает в CurrentlyEnteredAssetName значение NewName
894 Вызывает UpdateInputValidity()
```

<a id="sym-46580"></a>

## SControlRigBaseListWidget::UpdateInputValidity

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 898 · function

```
void SControlRigBaseListWidget::UpdateInputValidity()
```

AST · строки 898–929

```
900 Записывает в bLastInputValidityCheckSuccessful значение true
902 Если (CurrentlyEnteredAssetName.IsEmpty())
904   Записывает в bLastInputValidityCheckSuccessful значение false
907 Если (bLastInputValidityCheckSuccessful)
909   Если (CurrentlySelectedInternalPath.IsEmpty())
911     Записывает в bLastInputValidityCheckSuccessful значение false
```

<a id="sym-46581"></a>

## SControlRigBaseListWidget::GetObjectPathForSave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 932 · function

```
FString SControlRigBaseListWidget::GetObjectPathForSave() const
```

AST · строки 932–935

```
934 Возвращает CurrentlySelectedInternalPath / CurrentlyEnteredAssetName + TEXT(".") + CurrentlyEnteredAssetName
```

<a id="sym-46582"></a>

## SControlRigBaseListWidget::SelectThisAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 937 · function

```
void SControlRigBaseListWidget::SelectThisAsset(UObject * Asset)
```

AST · строки 937–958

```
939 Если (Asset != nullptr)
941   Если (UControlRigPoseAsset* PoseAsset = Cast<UControlRigPoseAsset>(Asset))
943     Записывает в CurrentViewType значение ESelectedControlAsset::Type::Pose
945   Иначе
947     Записывает в CurrentViewType значение ESelectedControlAsset::Type::None
949   Объявляет — FString Path = FPaths::GetPath(Asset->GetOutermost()->GetPathName());
950   Вызывает SetCurrentlySelectedPath(Path)
951   Вызывает SetCurrentlyEnteredAssetName(Asset->GetName())
953 Иначе
955   Записывает в CurrentViewType значение ESelectedControlAsset::Type::None
957 Вызывает CreateCurrentView(Asset)
```

<a id="sym-46583"></a>

## SControlRigBaseListWidget::OnAssetSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 960 · function

```
void SControlRigBaseListWidget::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 960–968

```
962 Объявляет — UObject* Asset = nullptr;
963 Если (AssetData.IsValid())
965   Записывает в Asset значение AssetData.GetAsset()
967 Вызывает SelectThisAsset(Asset)
```

<a id="sym-46584"></a>

## SControlRigBaseListWidget::OnAssetsActivated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 970 · function

```
void SControlRigBaseListWidget::OnAssetsActivated(const TArray<FAssetData> & SelectedAssets,EAssetTypeActivationMethod::Type ActivationType)
```

AST · строки 970–1006

```
972 Если (SelectedAssets.Num() == 1 && (ActivationType == EAssetTypeActivationMethod::DoubleClicked))
974   Объявляет — UObject* Asset = nullptr;
976   Если (SelectedAssets[0].IsValid())
978     Записывает в Asset значение SelectedAssets[0].GetAsset()
979     Объявляет — UControlRigPoseAsset* PoseAsset = Cast<UControlRigPoseAsset>(Asset);
980     Если (PoseAsset)
982       Вызывает ExecutePastePose(PoseAsset)
985       Если (FSlateApplication::Get().GetModifierKeys().IsAltDown())
987         Объявляет — FControlRigEditMode* ControlRigEditMode = GetEditMode();
988         Если (ControlRigEditMode)
990           Объявляет — TArray<UControlRig*> ControlRigs = ControlRigEditMode->GetControlRigsArray(false /*bIsVisible*/);
991           Если (ControlRigs.Num() > 0)
993             Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectControls", "Select Controls"));
994             Перебор — for (UControlRig* ControlRig : ControlRigs)
996               Вызывает ControlRig->Modify()
997               Вызывает PoseAsset->SelectControls(ControlRig, SControlRigPoseView::IsMirror())
1004   Вызывает SelectThisAsset(Asset)
```

<a id="sym-46585"></a>

## SControlRigBaseListWidget::FilterChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1008 · function

```
void SControlRigBaseListWidget::FilterChanged()
```

AST · строки 1008–1017

```
1010 Объявляет — FName CurrentlySelectedVirtualPath;
1011 Вызывает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(FStringView(CurrentlySelectedInternalPath), CurrentlySelectedVirtualPath)
1013 Объявляет — FARFilter NewFilter;
1014 Вызывает NewFilter.PackagePaths.Add(CurrentlySelectedVirtualPath)
1015 Вызывает NewFilter.ClassPaths.Add(UControlRigPoseAsset::StaticClass()->GetClassPathName())
1016 Вызывает SetFilterDelegate.ExecuteIfBound(NewFilter)
```

<a id="sym-46586"></a>

## SControlRigBaseListWidget::HandlePathSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1019 · function

```
void SControlRigBaseListWidget::HandlePathSelected(const FString & NewPath)
```

AST · строки 1019–1023

```
1021 Вызывает SetCurrentlySelectedPath(NewPath)
1022 Вызывает FilterChanged()
```

<a id="sym-46587"></a>

## SControlRigBaseListWidget::HandleAssetViewFolderEntered

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1025 · function

```
void SControlRigBaseListWidget::HandleAssetViewFolderEntered(const FString & NewPath)
```

AST · строки 1025–1032

```
1027 Вызывает SetCurrentlySelectedPath(NewPath)
1029 Объявляет — TArray<FString> NewPaths;
1030 Вызывает NewPaths.Add(NewPath)
1031 Вызывает SetPathsDelegate.Execute(NewPaths)
```

<a id="sym-46588"></a>

## SControlRigBaseListWidget::OnGetFolderContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1034 · function

```
TSharedPtr<SWidget> SControlRigBaseListWidget::OnGetFolderContextMenu(const TArray<FString> & SelectedPaths,FContentBrowserMenuExtender_SelectedPaths InMenuExtender,FOnCreateNewFolder InOnCreateNewFolder)
```

AST · строки 1034–1090

```
1037 Объявляет — TSharedPtr<FExtender> Extender;
1038 Если (InMenuExtender.IsBound())
1040   Записывает в Extender значение InMenuExtender.Execute(SelectedPaths)
1043 Объявляет — FMenuBuilder MenuBuilder(true /*bInShouldCloseWindowAfterMenuSelection*/, Commands, Extender);
1044 Вызывает MenuBuilder.BeginSection("AssetDialogOptions", LOCTEXT("AssetDialogMenuHeading", "Options"))
1046 Если (SelectedPaths.Num() == 1)
1049   Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecuteAddFolder, SelectedPaths[0]));
1050   Объявляет — const FText Label = LOCTEXT("AddFolder", "Add Folder");
1051   Объявляет — const FText ToolTipText = LOCTEXT("AddFolder Tooltip", "Add Folder to the current selected folder");
1052   Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1055   Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecuteRenameFolder, SelectedPaths[0]));
1056   Объявляет — const FText Label = LOCTEXT("RenameFolder", "Rename Folder");
1057   Объявляет — const FText ToolTipText = LOCTEXT("RenameFolderTooltip", "Rename selected folder");
1058   Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1060   Вызывает MenuBuilder.AddSeparator()
1070 Иначе
1070   Если (SelectedPaths.Num() > 0)
1082 Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecuteAddFolderToView));
1083 Объявляет — const FText Label = LOCTEXT("AddExistingFolderToView", "Add Existing Folder To View");
1084 Объявляет — const FText ToolTipText = LOCTEXT("AddExistingFolderToViewTooltip", "Add an existing folder to this view.");
1085 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1087 Вызывает MenuBuilder.EndSection()
1089 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-46589"></a>

## SControlRigBaseListWidget::OnGetAssetContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1092 · function

```
TSharedPtr<SWidget> SControlRigBaseListWidget::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 1092–1181

```
1094 Объявляет — FMenuBuilder MenuBuilder(true /*bInShouldCloseWindowAfterMenuSelection*/, Commands);
1095 Если (SelectedAssets.Num() == 0)
1097   Возвращает nullptr
1099 Вызывает MenuBuilder.BeginSection("PoseDialogOptions", LOCTEXT("Asset", "Asset"))
1101 Если (SelectedAssets.Num() == 1)
1103   Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecuteRenameAssets, SelectedAssets), FCanExecuteAction::CreateRaw(this, &SControlRigBaseListWidget::CanExecuteRenameAssets, SelectedAssets));
1105   Объявляет — const FText Label = LOCTEXT("RenameAssetButton", "Rename Asset");
1106   Объявляет — const FText ToolTipText = LOCTEXT("RenameAssetButtonTooltip", "Rename the selected asset");
1107   Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1111 Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecuteSaveAssets, SelectedAssets));
1112 Объявляет — const FText Label = LOCTEXT("SaveAssetButton", "Save Asset");
1113 Объявляет — const FText ToolTipText = LOCTEXT("SaveAssetButtonTooltip", "Save the selected assets");
1114 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1117 Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecuteDeleteAssets, SelectedAssets));
1118 Объявляет — const FText Label = LOCTEXT("DeleteAssetButton", "Delete Asset");
1119 Объявляет — const FText ToolTipText = LOCTEXT("DeleteAssetButtonTooltip", "Delete the selected assets.");
1120 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1123 Вызывает MenuBuilder.EndSection()
1125 Объявляет — UObject* SelectedAsset = SelectedAssets[0].GetAsset();
1126 Если (SelectedAsset)
1129   Объявляет — UControlRigPoseAsset* PoseAsset = Cast<UControlRigPoseAsset>(SelectedAsset);
1130   Если (PoseAsset)
1132     Вызывает MenuBuilder.BeginSection("PoseDialogOptions", LOCTEXT("PoseDialogMenuHeading", "Paste"))
1135     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecutePastePose, PoseAsset), FCanExecuteAction::CreateRaw(this, &SControlRigBaseListWidget::CanExecutePastePose, PoseAsset));
1137     Объявляет — const FText Label = LOCTEXT("PastePoseButton", "Paste Pose");
1138     Объявляет — const FText ToolTipText = LOCTEXT("PastePoseButtonTooltip", "Paste the selected pose");
1139     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1143     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecutePasteMirrorPose, PoseAsset), FCanExecuteAction::CreateRaw(this, &SControlRigBaseListWidget::CanExecutePasteMirrorPose, PoseAsset));
1145     Объявляет — const FText Label = LOCTEXT("PasteMirrorPoseButton", "Paste Mirror Pose");
1146     Объявляет — const FText ToolTipText = LOCTEXT("PasteMirrorPoseButtonTooltip", "Paste the mirror of the pose");
1147     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1149     Вызывает MenuBuilder.EndSection()
1151     Вызывает MenuBuilder.BeginSection("PoseDialogOptions", LOCTEXT("PoseDialogSelectHeading", "Selection"))
1153     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecuteSelectControls, PoseAsset));
1154     Объявляет — const FText Label = LOCTEXT("SelectControls", "Select Controls");
1155     Объявляет — const FText ToolTipText = LOCTEXT("SelectControlsTooltip", "Select controls in this pose on active control rig");
1156     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1158     Вызывает MenuBuilder.EndSection()
1160     Вызывает MenuBuilder.BeginSection("PoseDialogOptions", LOCTEXT("PoseDialogUpdateHeading", "Update"))
1162     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecuteUpdatePose, PoseAsset));
1163     Объявляет — const FText Label = LOCTEXT("UpdatePose", "Update Pose");
1164     Объявляет — const FText ToolTipText = LOCTEXT("UpdatePoseTooltip", "Update the pose based upon current control rig pose and selected controls");
1165     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1167     Вызывает MenuBuilder.EndSection()
1171 Вызывает MenuBuilder.BeginSection("PoseDialogOptions", LOCTEXT("PoseDialogRenameControlsHeading", "Rename Controls"))
1173 Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SControlRigBaseListWidget::ExecuteRenamePoseControls, SelectedAssets));
1174 Объявляет — const FText Label = LOCTEXT("RenameControls", "Rename Controls");
1175 Объявляет — const FText ToolTipText = LOCTEXT("RenameControlsTooltip", "Rename controls in pose asset");
1176 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
1178 Вызывает MenuBuilder.EndSection()
1180 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-46590"></a>

## SControlRigBaseListWidget::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1183 · function

```
void SControlRigBaseListWidget::BindCommands()
```

AST · строки 1183–1186

```
1185 Записывает в Commands значение TSharedPtr< FUICommandList >(new FUICommandList)
```

<a id="sym-46591"></a>

## SControlRigBaseListWidget::ExecuteRenameFolder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1188 · function

```
void SControlRigBaseListWidget::ExecuteRenameFolder(const FString SelectedPath)
```

AST · строки 1188–1192

```
1190 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1191 Вызывает ContentBrowserModule.Get().ExecuteRename(PathPicker)
```

<a id="sym-46592"></a>

## SControlRigBaseListWidget::ExecuteAddFolder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1194 · function

```
void SControlRigBaseListWidget::ExecuteAddFolder(const FString SelectedPath)
```

AST · строки 1194–1198

```
1196 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1197 Вызывает ContentBrowserModule.Get().ExecuteAddFolder(PathPicker)
```

<a id="sym-46593"></a>

## SControlRigBaseListWidget::ExecuteRenameAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1200 · function

```
void SControlRigBaseListWidget::ExecuteRenameAssets(const TArray<FAssetData> SelectedAssets)
```

AST · строки 1200–1204

```
1202 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1203 Вызывает ContentBrowserModule.Get().ExecuteRename(AssetPicker)
```

<a id="sym-46594"></a>

## SControlRigBaseListWidget::CanExecuteRenameAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1206 · function

```
bool SControlRigBaseListWidget::CanExecuteRenameAssets(const TArray<FAssetData> SelectedAssets) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1206–1209

```
1208 Возвращает true
```

<a id="sym-46595"></a>

## SControlRigBaseListWidget::ExecuteSaveAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1211 · function

```
void SControlRigBaseListWidget::ExecuteSaveAssets(const TArray<FAssetData> SelectedAssets)
```

AST · строки 1211–1222

```
1213 Объявляет — TArray<UPackage*> PackagesToSave;
1214 Перебор — for (const FAssetData& AssetData : SelectedAssets)
1216   Если (AssetData.IsValid() && AssetData.GetPackage())
1218     Вызывает PackagesToSave.Add(AssetData.GetPackage())
1219     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false /*bCheckDirty*/, false /*bPromptToSave*/)
```

<a id="sym-46596"></a>

## SControlRigBaseListWidget::ExecuteDeleteAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1224 · function

```
void SControlRigBaseListWidget::ExecuteDeleteAssets(const TArray<FAssetData> SelectedAssets)
```

AST · строки 1224–1228

```
1226 Вызывает ObjectTools::DeleteAssets(SelectedAssets)
1227 Вызывает SelectThisAsset(nullptr)
```

<a id="sym-46597"></a>

## SControlRigBaseListWidget::ExecuteAddFolderToView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1230 · function

```
void SControlRigBaseListWidget::ExecuteAddFolderToView()
```

AST · строки 1230–1249

```
1232 Объявляет — TSharedRef<SPathDialogWithAllowList> NewAnimDlg = SNew(SPathDialogWithAllowList);
1235 Если (NewAnimDlg->ShowModal() != EAppReturnType::Cancel)
1237   Объявляет — FString AssetPath = NewAnimDlg->GetAssetPath();
1238   Вызывает CustomFolderPermissionList.Get()->AddAllowListItem("PoseLibrary", AssetPath)
1239   Объявляет — UControlRigPoseProjectSettings* PoseSettings = GetMutableDefault<UControlRigPoseProjectSettings>();
1240   Объявляет — FDirectoryPath Path;
1241   Записывает в Path.Path значение AssetPath
1242   Вызывает PoseSettings->RootSaveDirs.Add(Path)
1243   Вызывает PoseSettings->SaveConfig()
1246   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1247   Вызывает ContentBrowserModule.Get().RefreshPathView(PathPicker)
```

<a id="sym-46598"></a>

## SControlRigBaseListWidget::ExecuteDeleteFolder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1251 · function

```
void SControlRigBaseListWidget::ExecuteDeleteFolder(const TArray<FString> SelectedFolders)
```

AST · строки 1251–1327

```
1252 Пустое тело функции.
```

<a id="sym-46599"></a>

## SControlRigBaseListWidget::ExecuteDeleteFolderConfirmed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1329 · function

```
FReply SControlRigBaseListWidget::ExecuteDeleteFolderConfirmed()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1329–1358

```
1357 Возвращает FReply::Handled()
```

<a id="sym-46600"></a>

## SControlRigBaseListWidget::ExecutePastePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1361 · function

```
void SControlRigBaseListWidget::ExecutePastePose(UControlRigPoseAsset * PoseAsset)
```

AST · строки 1361–1380

```
1363 Если (PoseAsset)
1365   Объявляет — FControlRigEditMode* ControlRigEditMode = GetEditMode();
1366   Если (ControlRigEditMode)
1368     Объявляет — TArray<UControlRig*> ControlRigs = ControlRigEditMode->GetControlRigsArray(false /*bIsVisible*/);
1369     Если (ControlRigs.Num() > 0)
1371       Объявляет — const FScopedTransaction Transaction(LOCTEXT("PastePose", "Paste Pose"));
1372       Перебор — for (UControlRig* ControlRig : ControlRigs)
1374         Вызывает ControlRig->Modify()
1375         Вызывает PoseAsset->PastePose(ControlRig)
```

<a id="sym-46601"></a>

## SControlRigBaseListWidget::CanExecutePastePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1382 · function

```
bool SControlRigBaseListWidget::CanExecutePastePose(UControlRigPoseAsset * PoseAsset) const
```

Результат определяет оператор != для левого операнда PoseAsset и правого операнда nullptr.

AST · строки 1382–1385

```
1384 Возвращает PoseAsset != nullptr
```

<a id="sym-46602"></a>

## SControlRigBaseListWidget::ExecuteUpdatePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1387 · function

```
void SControlRigBaseListWidget::ExecuteUpdatePose(UControlRigPoseAsset * PoseAsset)
```

Передаёт управление FControlRigUpdatePoseDialog::UpdatePose с аргументами PoseAsset. Сам вызов записан как отдельная инструкция.

AST · строки 1387–1390

```
1389 Вызывает FControlRigUpdatePoseDialog::UpdatePose(PoseAsset)
```

<a id="sym-46603"></a>

## SControlRigBaseListWidget::ExecuteSelectControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1392 · function

```
void SControlRigBaseListWidget::ExecuteSelectControls(UControlRigPoseAsset * PoseAsset)
```

AST · строки 1392–1425

```
1394 Объявляет — FControlRigEditMode* ControlRigEditMode = GetEditMode();
1395 Если (ControlRigEditMode)
1397   Объявляет — TArray<UControlRig*> ControlRigs = ControlRigEditMode->GetControlRigsArray(false /*bIsVisible*/);
1398   Если (ControlRigs.Num() > 0)
1400     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectControls", "Select Controls"));
1401     Перебор — for (UControlRig* ControlRig : ControlRigs)
1403       Вызывает ControlRig->Modify()
1404       Вызывает PoseAsset->SelectControls(ControlRig)
1408 Иначе
1410   Объявляет — ULevelSequence *LevelSequence = ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence();
1411   Если (LevelSequence)
1413     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectControls", "Select Controls"));
1414     Объявляет — TArray<FControlRigSequencerBindingProxy> Proxies = UControlRigSequencerEditorLibrary::GetControlRigs(LevelSequence);
1415     Перебор — for (FControlRigSequencerBindingProxy& Proxy: Proxies)
1417       Если (Proxy.ControlRig)
1419         Вызывает Proxy.ControlRig->Modify()
1420         Вызывает PoseAsset->SelectControls(Proxy.ControlRig)
```

<a id="sym-46604"></a>

## SControlRigBaseListWidget::ExecutePasteMirrorPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1427 · function

```
void SControlRigBaseListWidget::ExecutePasteMirrorPose(UControlRigPoseAsset * PoseAsset)
```

AST · строки 1427–1446

```
1429 Если (PoseAsset)
1431   Объявляет — FControlRigEditMode* ControlRigEditMode = GetEditMode();
1432   Если (ControlRigEditMode)
1434     Объявляет — TArray<UControlRig*> ControlRigs = ControlRigEditMode->GetControlRigsArray(false /*bIsVisible*/);
1435     Если (ControlRigs.Num() > 0)
1437       Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteMirrorPose", "Paste Mirror Pose"));
1438       Перебор — for (UControlRig* ControlRig : ControlRigs)
1440         Вызывает ControlRig->Modify()
1441         Вызывает PoseAsset->PastePose(ControlRig, false, true)
```

<a id="sym-46605"></a>

## SControlRigBaseListWidget::CanExecutePasteMirrorPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1448 · function

```
bool SControlRigBaseListWidget::CanExecutePasteMirrorPose(UControlRigPoseAsset * PoseAsset) const
```

Результат определяет оператор != для левого операнда PoseAsset и правого операнда nullptr.

AST · строки 1448–1451

```
1450 Возвращает PoseAsset != nullptr
```

<a id="sym-46606"></a>

## SControlRigBaseListWidget::ExecuteRenamePoseControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1453 · function

```
void SControlRigBaseListWidget::ExecuteRenamePoseControls(const TArray<FAssetData> SelectedAssets)
```

AST · строки 1453–1466

```
1455 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1456 Объявляет — TArray<UControlRigPoseAsset*> SelectedObjects;
1457 Перебор — for (const FAssetData& AssetData : SelectedAssets)
1459   Если (AssetData.IsValid() && AssetData.GetAsset() && AssetData.GetAsset()->IsA<UControlRigPoseAsset>())
1461     Объявляет — UControlRigPoseAsset* PoseAsset = Cast<UControlRigPoseAsset>(AssetData.GetAsset());
1462     Вызывает SelectedObjects.Add(PoseAsset)
1465 Вызывает FControlRigRenameControlsDialog::RenameControls(SelectedObjects)
```

<a id="sym-46607"></a>

## SControlRigBaseListWidget::CreateCurrentView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1468 · function

```
void SControlRigBaseListWidget::CreateCurrentView(UObject * Asset)
```

AST · строки 1468–1496

```
1470 Вызывает PoseView.Reset()
1471 Вызывает AnimationView.Reset()
1472 Вызывает SelectionSetView.Reset()
1473 Вызывает EmptyBox.Reset()
1474 Объявляет — TSharedRef<SWidget> NewView = SNullWidget::NullWidget;
1475 Выбор ветви — switch (CurrentViewType)
1477   Ветка ESelectedControlAsset::Type::Pose
1478     Записывает в PoseView значение CreatePoseView(Asset)
1479     Вызывает ViewContainer->SetContent(PoseView.ToSharedRef())
1480     Выходит из ближайшего цикла или switch — break;
1481   Ветка ESelectedControlAsset::Type::Animation
1482     Записывает в AnimationView значение CreateAnimationView(Asset)
1484     Вызывает ViewContainer->SetContent(AnimationView.ToSharedRef())
1485     Выходит из ближайшего цикла или switch — break;
1486   Ветка ESelectedControlAsset::Type::SelectionSet
1487     Записывает в SelectionSetView значение CreateSelectionSetView(Asset)
1489     Вызывает ViewContainer->SetContent(SelectionSetView.ToSharedRef())
1490     Выходит из ближайшего цикла или switch — break;
1491   Ветка ESelectedControlAsset::Type::None
1492     Записывает в EmptyBox значение SNew(SBox)
1493     Вызывает ViewContainer->SetContent(EmptyBox.ToSharedRef())
1494     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-46608"></a>

## SControlRigBaseListWidget::CreatePoseView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1498 · function

```
TSharedRef<class SControlRigPoseView> SControlRigBaseListWidget::CreatePoseView(UObject * InObject)
```

AST · строки 1498–1504

```
1500 Объявляет — UControlRigPoseAsset* PoseAsset = Cast<UControlRigPoseAsset>(InObject);
1501 Возвращает SNew(SControlRigPoseView) .PoseAsset(PoseAsset) .OwningWidget(SharedThis(this))
```

<a id="sym-46609"></a>

## SControlRigBaseListWidget::CreateAnimationView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1506 · function

```
TSharedRef<class SControlRigPoseView> SControlRigBaseListWidget::CreateAnimationView(UObject * InObject)
```

AST · строки 1506–1510

```
1508 Возвращает SNew(SControlRigPoseView) .OwningWidget(SharedThis(this))
```

<a id="sym-46610"></a>

## SControlRigBaseListWidget::CreateSelectionSetView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.cpp, строка 1512 · function

```
TSharedRef<class SControlRigPoseView> SControlRigBaseListWidget::CreateSelectionSetView(UObject * InObject)
```

AST · строки 1512–1516

```
1514 Возвращает SNew(SControlRigPoseView) .OwningWidget(SharedThis(this))
```

<a id="sym-46611"></a>

## SControlRigBaseListWidget::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 44 · function

```
SControlRigBaseListWidget::SLATE_BEGIN_ARGS(SControlRigBaseListWidget)
```

AST · строки 44–46

```
46 Пустое тело функции.
```

<a id="sym-46612"></a>

## SControlRigBaseListWidget::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 50 · prototype

```
void SControlRigBaseListWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0047.md#sym-46570)

<a id="sym-46613"></a>

## SControlRigBaseListWidget::SControlRigBaseListWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 53 · function

```
SControlRigBaseListWidget::SControlRigBaseListWidget()
```

AST · строки 53–53

```
53 Инициализирует — : bLastInputValidityCheckSuccessful(false)
53 Пустое тело функции.
```

<a id="sym-46614"></a>

## SControlRigBaseListWidget::~SControlRigBaseListWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 54 · prototype

```
SControlRigBaseListWidget::~SControlRigBaseListWidget()
```

[Разбор связанной реализации](symbols-0047.md#sym-46572)

<a id="sym-46615"></a>

## SControlRigBaseListWidget::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 56 · prototype

```
FControlRigEditMode * SControlRigBaseListWidget::GetEditMode()
```

[Разбор связанной реализации](symbols-0047.md#sym-46574)

<a id="sym-46616"></a>

## SControlRigBaseListWidget::FilterChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 59 · prototype

```
void SControlRigBaseListWidget::FilterChanged()
```

[Разбор связанной реализации](symbols-0047.md#sym-46585)

Комментарий исходника

```
Notification that filter has changed, this includes new folder selected
```

<a id="sym-46617"></a>

## SControlRigBaseListWidget::GetCurrentlySelectedPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 62 · prototype

```
FString SControlRigBaseListWidget::GetCurrentlySelectedPath() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46578)

Комментарий исходника

```
Current Path we use to save the asset.
```

<a id="sym-46618"></a>

## SControlRigBaseListWidget::SelectThisAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 65 · prototype

```
void SControlRigBaseListWidget::SelectThisAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46582)

Комментарий исходника

```
Select this Asset, make sure Views all sync up
```

<a id="sym-46619"></a>

## SControlRigBaseListWidget::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 68 · prototype

```
void SControlRigBaseListWidget::BindCommands()
```

[Разбор связанной реализации](symbols-0047.md#sym-46590)

<a id="sym-46620"></a>

## SControlRigBaseListWidget::GetAssetNameText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 71 · prototype

```
FText SControlRigBaseListWidget::GetAssetNameText() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46575)

Комментарий исходника

```
Asset Related Functions
```

<a id="sym-46621"></a>

## SControlRigBaseListWidget::GetPathNameText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 72 · prototype

```
FText SControlRigBaseListWidget::GetPathNameText() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46576)

<a id="sym-46622"></a>

## SControlRigBaseListWidget::SetCurrentlySelectedPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 73 · prototype

```
void SControlRigBaseListWidget::SetCurrentlySelectedPath(const FString & NewPath)
```

[Разбор связанной реализации](symbols-0047.md#sym-46577)

<a id="sym-46623"></a>

## SControlRigBaseListWidget::SetCurrentlyEnteredAssetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 74 · prototype

```
void SControlRigBaseListWidget::SetCurrentlyEnteredAssetName(const FString & NewName)
```

[Разбор связанной реализации](symbols-0047.md#sym-46579)

<a id="sym-46624"></a>

## SControlRigBaseListWidget::UpdateInputValidity

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 75 · prototype

```
void SControlRigBaseListWidget::UpdateInputValidity()
```

[Разбор связанной реализации](symbols-0047.md#sym-46580)

<a id="sym-46625"></a>

## SControlRigBaseListWidget::GetObjectPathForSave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 76 · prototype

```
FString SControlRigBaseListWidget::GetObjectPathForSave() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46581)

<a id="sym-46626"></a>

## SControlRigBaseListWidget::OnAssetSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 79 · prototype

```
void SControlRigBaseListWidget::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0047.md#sym-46583)

Комментарий исходника

```
Asset Browser Functions
```

<a id="sym-46627"></a>

## SControlRigBaseListWidget::OnAssetsActivated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 80 · prototype

```
void SControlRigBaseListWidget::OnAssetsActivated(const TArray<FAssetData> & SelectedAssets,EAssetTypeActivationMethod::Type ActivationType)
```

[Разбор связанной реализации](symbols-0047.md#sym-46584)

<a id="sym-46628"></a>

## SControlRigBaseListWidget::HandleAssetViewFolderEntered

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 81 · prototype

```
void SControlRigBaseListWidget::HandleAssetViewFolderEntered(const FString & NewPath)
```

[Разбор связанной реализации](symbols-0047.md#sym-46587)

<a id="sym-46629"></a>

## SControlRigBaseListWidget::OnGetAssetContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 82 · prototype

```
TSharedPtr<SWidget> SControlRigBaseListWidget::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0047.md#sym-46589)

<a id="sym-46630"></a>

## SControlRigBaseListWidget::HandlePathSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 83 · prototype

```
void SControlRigBaseListWidget::HandlePathSelected(const FString & NewPath)
```

[Разбор связанной реализации](symbols-0047.md#sym-46586)

<a id="sym-46631"></a>

## SControlRigBaseListWidget::OnGetFolderContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 84 · prototype

```
TSharedPtr<SWidget> SControlRigBaseListWidget::OnGetFolderContextMenu(const TArray<FString> & SelectedPaths,FContentBrowserMenuExtender_SelectedPaths InMenuExtender,FOnCreateNewFolder InOnCreateNewFolder)
```

[Разбор связанной реализации](symbols-0047.md#sym-46588)

<a id="sym-46632"></a>

## SControlRigBaseListWidget::ExecuteDeleteFolder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 90 · prototype

```
void SControlRigBaseListWidget::ExecuteDeleteFolder(const TArray<FString> SelectedPaths)
```

[Разбор связанной реализации](symbols-0047.md#sym-46598)

Комментарий исходника

```
Context Menu Functions
```

<a id="sym-46633"></a>

## SControlRigBaseListWidget::ExecuteRenameFolder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 91 · prototype

```
void SControlRigBaseListWidget::ExecuteRenameFolder(const FString SelectedPath)
```

[Разбор связанной реализации](symbols-0047.md#sym-46591)

<a id="sym-46634"></a>

## SControlRigBaseListWidget::ExecuteAddFolder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 92 · prototype

```
void SControlRigBaseListWidget::ExecuteAddFolder(const FString SelectedPath)
```

[Разбор связанной реализации](symbols-0047.md#sym-46592)

<a id="sym-46635"></a>

## SControlRigBaseListWidget::ExecuteDeleteFolderConfirmed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 93 · prototype

```
FReply SControlRigBaseListWidget::ExecuteDeleteFolderConfirmed()
```

[Разбор связанной реализации](symbols-0047.md#sym-46599)

<a id="sym-46636"></a>

## SControlRigBaseListWidget::ExecuteRenameAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 94 · prototype

```
void SControlRigBaseListWidget::ExecuteRenameAssets(const TArray<FAssetData> RenameAssets)
```

[Разбор связанной реализации](symbols-0047.md#sym-46593)

<a id="sym-46637"></a>

## SControlRigBaseListWidget::CanExecuteRenameAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 95 · prototype

```
bool SControlRigBaseListWidget::CanExecuteRenameAssets(const TArray<FAssetData> RenameAssets) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46594)

<a id="sym-46638"></a>

## SControlRigBaseListWidget::ExecuteSaveAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 96 · prototype

```
void SControlRigBaseListWidget::ExecuteSaveAssets(const TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-0047.md#sym-46595)

<a id="sym-46639"></a>

## SControlRigBaseListWidget::ExecuteDeleteAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 97 · prototype

```
void SControlRigBaseListWidget::ExecuteDeleteAssets(const TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-0047.md#sym-46596)

<a id="sym-46640"></a>

## SControlRigBaseListWidget::ExecutePastePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 98 · prototype

```
void SControlRigBaseListWidget::ExecutePastePose(UControlRigPoseAsset * PoseAsset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46600)

<a id="sym-46641"></a>

## SControlRigBaseListWidget::CanExecutePastePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 99 · prototype

```
bool SControlRigBaseListWidget::CanExecutePastePose(UControlRigPoseAsset * PoseAsset) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46601)

<a id="sym-46642"></a>

## SControlRigBaseListWidget::ExecuteSelectControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 100 · prototype

```
void SControlRigBaseListWidget::ExecuteSelectControls(UControlRigPoseAsset * PoseAsset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46603)

<a id="sym-46643"></a>

## SControlRigBaseListWidget::ExecutePasteMirrorPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 101 · prototype

```
void SControlRigBaseListWidget::ExecutePasteMirrorPose(UControlRigPoseAsset * PoseAsset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46604)

<a id="sym-46644"></a>

## SControlRigBaseListWidget::CanExecutePasteMirrorPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 102 · prototype

```
bool SControlRigBaseListWidget::CanExecutePasteMirrorPose(UControlRigPoseAsset * PoseAsset) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46605)

<a id="sym-46645"></a>

## SControlRigBaseListWidget::ExecuteUpdatePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 103 · prototype

```
void SControlRigBaseListWidget::ExecuteUpdatePose(UControlRigPoseAsset * PoseAsset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46602)

<a id="sym-46646"></a>

## SControlRigBaseListWidget::ExecuteRenamePoseControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 104 · prototype

```
void SControlRigBaseListWidget::ExecuteRenamePoseControls(const TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-0047.md#sym-46606)

<a id="sym-46647"></a>

## SControlRigBaseListWidget::ExecuteAddFolderToView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 105 · prototype

```
void SControlRigBaseListWidget::ExecuteAddFolderToView()
```

[Разбор связанной реализации](symbols-0047.md#sym-46597)

<a id="sym-46648"></a>

## SControlRigBaseListWidget::CreateCurrentView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 108 · prototype

```
void SControlRigBaseListWidget::CreateCurrentView(UObject * Asset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46607)

Комментарий исходника

```
Create the Views for the Selected Asset
```

<a id="sym-46649"></a>

## SControlRigBaseListWidget::CreatePoseView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 109 · prototype

```
TSharedRef<SControlRigPoseView> SControlRigBaseListWidget::CreatePoseView(UObject * Asset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46608)

<a id="sym-46650"></a>

## SControlRigBaseListWidget::CreateAnimationView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 110 · prototype

```
TSharedRef<SControlRigPoseView> SControlRigBaseListWidget::CreateAnimationView(UObject * Asset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46609)

<a id="sym-46651"></a>

## SControlRigBaseListWidget::CreateSelectionSetView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 111 · prototype

```
TSharedRef<SControlRigPoseView> SControlRigBaseListWidget::CreateSelectionSetView(UObject * Asset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46610)

<a id="sym-46652"></a>

## SControlRigBaseListWidget::NotifyUser

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigBaseListWidget.h, строка 135 · prototype

```
void SControlRigBaseListWidget::NotifyUser(FNotificationInfo & NotificationInfo)
```

[Разбор связанной реализации](symbols-0047.md#sym-46573)

Комментарий исходника

```
Utility function to display notifications to the user
```

<a id="sym-46653"></a>

## FControlRigView::CaptureThumbnail

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 32 · function

```
void FControlRigView::CaptureThumbnail(UObject * Asset)
```

AST · строки 32–55

```
34 Объявляет — FViewport* Viewport = GEditor->GetActiveViewport();
36 Если (GCurrentLevelEditingViewportClient && Viewport)
39   Объявляет — FLevelEditorViewportClient* OldViewportClient = GCurrentLevelEditingViewportClient;
41   Записывает в GCurrentLevelEditingViewportClient значение NULL
42   Вызывает Viewport->Draw()
44   Объявляет — TArray<FAssetData> SelectedAssets;
45   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
46   Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(Asset));
47   Вызывает SelectedAssets.Emplace(AssetData)
48   Вызывает AssetViewUtils::CaptureThumbnailFromViewport(Viewport, SelectedAssets)
51   Записывает в GCurrentLevelEditingViewportClient значение OldViewportClient
52   Вызывает Viewport->Draw()
```

<a id="sym-46654"></a>

## SControlRigAssetEditableTextBox::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 61 · function

```
SControlRigAssetEditableTextBox::SLATE_BEGIN_ARGS(SControlRigAssetEditableTextBox)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-46655"></a>

## SControlRigAssetEditableTextBox::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 63 · prototype

```
SControlRigAssetEditableTextBox::SLATE_ARGUMENT(TWeakObjectPtr<UObject>,Asset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-46656"></a>

## SControlRigAssetEditableTextBox::GetNameText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 78 · prototype

```
FText SControlRigAssetEditableTextBox::GetNameText() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46661)

Комментарий исходника

```
Getter for the Text attribute of the editable text inside this widget
```

<a id="sym-46657"></a>

## SControlRigAssetEditableTextBox::GetNameTooltipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 81 · prototype

```
FText SControlRigAssetEditableTextBox::GetNameTooltipText() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46662)

Комментарий исходника

```
Getter for the ToolTipText attribute of the editable text inside this widget
```

<a id="sym-46658"></a>

## SControlRigAssetEditableTextBox::OnNameTextCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 85 · prototype

```
void SControlRigAssetEditableTextBox::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0047.md#sym-46663)

Комментарий исходника

```
Getter for the OnTextCommitted event of the editable text inside this widget
```

<a id="sym-46659"></a>

## SControlRigAssetEditableTextBox::OnTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 88 · prototype

```
void SControlRigAssetEditableTextBox::OnTextChanged(const FText & InLabel)
```

[Разбор связанной реализации](symbols-0047.md#sym-46664)

Комментарий исходника

```
Callback to verify a text change
```

<a id="sym-46660"></a>

## SControlRigAssetEditableTextBox::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 98 · function

```
void SControlRigAssetEditableTextBox::Construct(const FArguments & InArgs)
```

AST · строки 98–111

```
100 Записывает в Asset значение InArgs._Asset
101 Операция — ChildSlot [ SAssignNew(TextBox, STextBlock) .Text(this, &SControlRigAssetEditableTextBox::GetNameText) // Current Thinking is to not have this be editable here, so removing it, but leaving in case we change our minds again. //.ToolTipText(this, &SControlRigAssetEditableTextBox::GetNameTooltipText) //.OnTextCommitted(this, &SControlRigAssetEditableTextBox::OnNameTextCommitted) //.OnTextChanged(this, &SControlRigAssetEditableTextBox::OnTextChanged) //.RevertTextOnEscape(true) ]
```

<a id="sym-46661"></a>

## SControlRigAssetEditableTextBox::GetNameText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 113 · function

```
FText SControlRigAssetEditableTextBox::GetNameText() const
```

AST · строки 113–121

```
115 Если (Asset.IsValid())
117   Объявляет — FString Result = Asset.Get()->GetName();
118   Возвращает FText::FromString(Result)
120 Возвращает FText()
```

<a id="sym-46662"></a>

## SControlRigAssetEditableTextBox::GetNameTooltipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 123 · function

```
FText SControlRigAssetEditableTextBox::GetNameTooltipText() const
```

AST · строки 123–128

```
125 Объявляет — FText Result = FText::Format(LOCTEXT("AssetRenameTooltip", "Rename the selected {0}"), FText::FromString(Asset.Get()->GetClass()->GetName()));
127 Возвращает Result
```

<a id="sym-46663"></a>

## SControlRigAssetEditableTextBox::OnNameTextCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 131 · function

```
void SControlRigAssetEditableTextBox::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 131–169

```
134 Если (InTextCommit != ETextCommit::OnCleared)
136   Объявляет — FText TrimmedText = FText::TrimPrecedingAndTrailing(NewText);
138   Если (!TrimmedText.IsEmpty())
141     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
142     Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(Asset.Get()));
143     Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(Asset->GetOutermost()->GetName());
147     Объявляет — TArray<UPackage*> PackagesToSave;
148     Вызывает PackagesToSave.Add(Asset->GetPackage())
149     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false /*bCheckDirty*/, false /*bPromptToSave*/)
151     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
153     Объявляет — TArray<FAssetRenameData> AssetsAndNames;
154     Вызывает AssetsAndNames.Emplace(FAssetRenameData(Asset, PackagePath, TrimmedText.ToString()))
155     Вызывает AssetToolsModule.Get().RenameAssetsWithDialog(AssetsAndNames)
160   Объявляет — TSharedPtr< SWindow > ParentWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
161   Если (ParentWindow.IsValid())
163     Вызывает ParentWindow->SetWidgetToFocusOnActivate(NULL)
```

<a id="sym-46664"></a>

## SControlRigAssetEditableTextBox::OnTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 171 · function

```
void SControlRigAssetEditableTextBox::OnTextChanged(const FText & InLabel)
```

AST · строки 171–186

```
173 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(Asset->GetOutermost()->GetName());
174 Объявляет — const FString PackageName = PackagePath / InLabel.ToString();
175 Объявляет — const FString ObjectPath = FString::Printf(TEXT("%s.%s"), *PackageName, *(InLabel.ToString()));
177 Объявляет — FText OutErrorMessage;
178 Если (!AssetViewUtils::IsValidObjectPathForCreate(ObjectPath, OutErrorMessage))
182 Иначе
```

<a id="sym-46665"></a>

## SControlRigPoseView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 195 · function

```
void SControlRigPoseView::Construct(const FArguments & InArgs)
```

AST · строки 195–509

```
197 Записывает в PoseAsset значение InArgs._PoseAsset
198 Записывает в OwningWidget значение InArgs._OwningWidget
200 Записывает в PoseBlendValue значение 0.0f
201 Записывает в bIsBlending значение false
202 Записывает в bSliderStartedTransaction значение false
204 Объявляет — TSharedRef<SWidget> ThumbnailWidget = GetThumbnailWidget();
205 Объявляет — TSharedRef <SControlRigAssetEditableTextBox> ObjectNameBox = SNew(SControlRigAssetEditableTextBox).Asset(PoseAsset);
210 Объявляет — UControlRigPoseMirrorSettings* MirrorSettings = GetMutableDefault<UControlRigPoseMirrorSettings>();
211 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
213 Объявляет — FDetailsViewArgs DetailsViewArgs;
214 Записывает в DetailsViewArgs.bShowOptions значение false
215 Записывает в DetailsViewArgs.bAllowSearch значение false
216 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
217 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
218 Записывает в DetailsViewArgs.bLockable значение false
219 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
220 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
221 Записывает в DetailsViewArgs.NotifyHook значение this
222 Записывает в DetailsViewArgs.ViewIdentifier значение "Create Control Asset"
224 Записывает в MirrorDetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
225 Вызывает MirrorDetailsView->SetObject(MirrorSettings)
227 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .Padding(0, 0, 0, 4) [ SAssignNew(PoseSplitter, SSplitter) .OnSplitterFinishedResizing(this, &SControlRigPoseView::OnSplitterFinishedResizing) + SSplitter::Slot() .Value(SplitterSlotValues[0]) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(5.f) [ SNew(SBox) .VAlign(VAlign_Center) [ ObjectNameBox ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(5.f) [ SNew(SBox) .VAlign(VAlign_Center) [ ThumbnailWidget ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(5.f) [ SNew(SButton) .ContentPadding(FMargin(10, 5)) .Text(LOCTEXT("CaptureThmbnail", "Capture Thumbnail")) .ToolTipText(LOCTEXT("CaptureThmbnailTooltip", "Captures a thumbnail from the active viewport")) .OnClicked(this, &SControlRigPoseView::OnCaptureThumbnail) ] ] ] + SSplitter::Slot() .Value(SplitterSlotValues[1]) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(5.f) [ SNew(SButton) .ContentPadding(FMargin(10, 5)) .Text(LOCTEXT("PastePose", "Paste Pose")) .OnClicked(this, &SControlRigPoseView::OnPastePose) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(2.5f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .Padding(2.5f) [ SNew(SCheckBox) .IsChecked(this, &SControlRigPoseView::IsKeyPoseChecked) .OnCheckStateChanged(this, &SControlRigPoseView::OnKeyPoseChecked) .Padding(2.5f) [ SNew(STextBlock).Text(LOCTEXT("Key", "Key")) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .Padding(2.5f) [ SNew(SCheckBox) .IsChecked(this, &SControlRigPoseView::IsMirrorPoseChecked) .OnCheckStateChanged(this, &SControlRigPoseView::OnMirrorPoseChecked) .IsEnabled(this, &SControlRigPoseView::IsMirrorEnabled) .Padding(1.0f) [ SNew(STextBlock).Text(LOCTEXT("Mirror", "Mirror")) .IsEnabled(this, &SControlRigPoseView::IsMirrorEnabled) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .Padding(2.5f) [ SNew(SCheckBox) .IsChecked(this, &SControlRigPoseView::IsAdditivePoseChecked) .OnCheckStateChanged(this, &SControlRigPoseView::OnAdditivePoseChecked) .Padding(1.0f) [ SNew(STextBlock).Text(LOCTEXT("Additive", "Additive")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(2.5f) [ SNew(SSpinBox<float>) // Only allow spinning if we have a single value .PreventThrottling(true) .Value(this, &SControlRigPoseView::OnGetPoseBlendValue) .ToolTipText(LOCTEXT("BlendTooltip", "Blend between current pose and pose asset. Use Alt to extend values")) .MinValue(-1.0f) .MaxValue(2.0f) .MinSliderValue_Lambda([]() ->float { if (SControlRigPoseView::bIsAdditive) { return -1.0; } return SControlRigPoseView::bDynamicMin; }) .MaxSliderValue_Lambda([]() ->float { if (SControlRigPoseView::bIsAdditive) { return 2.0f; } return SControlRigPoseView::bDynamicMax; }) .SliderExponent(1) .Delta(0.005f) .MinDesiredWidth(100.0f) .SupportDynamicSliderMinValue(true) .SupportDynamicSliderMaxValue(true) .OnDynamicSliderMinValueChanged_Lambda([](float NewMinSliderValue, TWeakPtr<SWidget> InValueChangedSourceWidget, bool bIsOriginator, bool bUpdateOnlyIfLower) { if (((NewMinSliderValue < SControlRigPoseView::bDynamicMin) && bUpdateOnlyIfLower) || !bUpdateOnlyIfLower) { SControlRigPoseView::bDynamicMin = NewMinSliderValue; } }) .OnDynamicSliderMaxValueChanged_Lambda([](float NewMaxSliderValue, TWeakPtr<SWidget> InValueChangedSourceWidget, bool bIsOriginator, bool bUpdateOnlyIfHigher) { if (((NewMaxSliderValue > SControlRigPoseView::bDynamicMax) && bUpdateOnlyIfHigher) || !bUpdateOnlyIfHigher) { SControlRigPoseView::bDynamicMax = NewMaxSliderValue; } }) .OnValueChanged(this, &SControlRigPoseView::OnPoseBlendChanged) .OnValueCommitted(this, &SControlRigPoseView::OnPoseBlendCommited) .OnBeginSliderMovement(this,&SControlRigPoseView::OnBeginSliderMovement) .OnEndSliderMovement(this,&SControlRigPoseView::OnEndSliderMovement) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(15.f) [ SNew(SButton) .ContentPadding(FMargin(10, 5)) .Text(LOCTEXT("SelectControls", "Select Controls")) .OnClicked(this, &SControlRigPoseView::OnSelectControls) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(3.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(3.0f, 2.0f)) .Visibility(EVisibility::HitTestInvisible) [ SAssignNew(TextStatusBlock1, STextBlock) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(3.0f, 0.0f)) .Visibility(EVisibility::HitTestInvisible) [ SAssignNew(TextStatusBlock2, STextBlock) ] ] ] ] + SSplitter::Slot() .Value(SplitterSlotValues[2]) [ MirrorDetailsView.ToSharedRef() ] /* todo may want to put this back, it let's you see the controls... + SSplitter::Slot() .Value(0.33f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(2.f) [ SNew(SButton) .ContentPadding(FMargin(5, 5)) .Text(LOCTEXT("SelectControls", "Select Controls")) .ToolTipText(LOCTEXT("SelectControlsTooltip", "Select controls from this asset")) .OnClicked(this, &SControlRigPoseView::OnSelectControls) ] + SVerticalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Center) .Padding(5.f) [ SNew(SListView< TSharedPtr<FString> >) .ItemHeight(24) .ListItemsSource(&ControlList) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SControlRigPoseView::OnGenerateWidgetForList) ] ] ] */ ] ]
497 Если (OwningWidget.IsValid())
499   Если (FControlRigEditMode* EditMode = OwningWidget.Pin()->GetEditMode())
501     Вызывает EditMode->OnControlRigAddedOrRemoved().AddSP(SharedThis(this), &SControlRigPoseView::HandleControlAdded)
502     Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigs();
503     Перебор — for (UControlRig* ControlRig : ControlRigs)
505       Вызывает HandleControlAdded(ControlRig, true)
```

<a id="sym-46666"></a>

## SControlRigPoseView::Construct::__anon12a1740a0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 371 · function

```
float SControlRigPoseView::Construct::__anon12a1740a0102()
```

Лямбда AST · строки 371–378

```
370 Захват лямбды — []
372 Если (SControlRigPoseView::bIsAdditive)
374   Возвращает -1.0
376 Возвращает SControlRigPoseView::bDynamicMin
```

<a id="sym-46667"></a>

## SControlRigPoseView::Construct::__anon12a1740a0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 380 · function

```
float SControlRigPoseView::Construct::__anon12a1740a0202()
```

Лямбда AST · строки 380–387

```
379 Захват лямбды — []
381 Если (SControlRigPoseView::bIsAdditive)
383   Возвращает 2.0f
385 Возвращает SControlRigPoseView::bDynamicMax
```

<a id="sym-46668"></a>

## SControlRigPoseView::Construct::__anon12a1740a0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 394 · function

```
SControlRigPoseView::Construct::__anon12a1740a0302(float NewMinSliderValue, TWeakPtr<SWidget> InValueChangedSourceWidget, bool bIsOriginator, bool bUpdateOnlyIfLower)
```

Лямбда AST · строки 394–400

```
393 Захват лямбды — []
395 Если (((NewMinSliderValue < SControlRigPoseView::bDynamicMin) && bUpdateOnlyIfLower) || !bUpdateOnlyIfLower)
397   Записывает в SControlRigPoseView::bDynamicMin значение NewMinSliderValue
```

<a id="sym-46669"></a>

## SControlRigPoseView::Construct::__anon12a1740a0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 402 · function

```
SControlRigPoseView::Construct::__anon12a1740a0402(float NewMaxSliderValue, TWeakPtr<SWidget> InValueChangedSourceWidget, bool bIsOriginator, bool bUpdateOnlyIfHigher)
```

Лямбда AST · строки 402–408

```
401 Захват лямбды — []
403 Если (((NewMaxSliderValue > SControlRigPoseView::bDynamicMax) && bUpdateOnlyIfHigher) || !bUpdateOnlyIfHigher)
405   Записывает в SControlRigPoseView::bDynamicMax значение NewMaxSliderValue
```

<a id="sym-46670"></a>

## SControlRigPoseView::~SControlRigPoseView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 511 · function

```
SControlRigPoseView::~SControlRigPoseView()
```

AST · строки 511–536

```
513 Если (OwningWidget.IsValid() && OwningWidget.Pin()->GetEditMode())
515   Объявляет — FControlRigEditMode* EditMode = OwningWidget.Pin()->GetEditMode();
516   Вызывает EditMode->OnControlRigAddedOrRemoved().RemoveAll(this)
517   Объявляет — TArray<UControlRig*> EditModeRigs = EditMode->GetControlRigsArray(false /*bIsVisible*/);
518   Перебор — for (UControlRig* ControlRig : EditModeRigs)
520     Если (ControlRig)
522       Вызывает ControlRig->ControlSelected().RemoveAll(this)
526 Иначе
528   Перебор — for (TWeakObjectPtr<UControlRig>& CurrentControlRig: CurrentControlRigs)
530     Если (CurrentControlRig.IsValid())
532       Вызывает (CurrentControlRig.Get())->ControlSelected().RemoveAll(this)
```

<a id="sym-46671"></a>

## SControlRigPoseView::NotifyPostChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 538 · function

```
void SControlRigPoseView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

Выполняет присваивание bUpdateStatusBlocks из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 538–541

```
540 Записывает в bUpdateStatusBlocks значение true
```

<a id="sym-46672"></a>

## SControlRigPoseView::IsKeyPoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 543 · function

```
ECheckBoxState SControlRigPoseView::IsKeyPoseChecked() const
```

AST · строки 543–550

```
545 Если (bIsKey)
547   Возвращает ECheckBoxState::Checked
549 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-46673"></a>

## SControlRigPoseView::OnKeyPoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 552 · function

```
void SControlRigPoseView::OnKeyPoseChecked(ECheckBoxState NewState)
```

AST · строки 552–562

```
554 Если (NewState == ECheckBoxState::Checked)
556   Записывает в bIsKey значение true
558 Иначе
560   Записывает в bIsKey значение false
```

<a id="sym-46674"></a>

## SControlRigPoseView::IsMirrorPoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 564 · function

```
ECheckBoxState SControlRigPoseView::IsMirrorPoseChecked() const
```

AST · строки 564–571

```
566 Если (bIsMirror)
568   Возвращает ECheckBoxState::Checked
570 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-46675"></a>

## SControlRigPoseView::OnMirrorPoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 573 · function

```
void SControlRigPoseView::OnMirrorPoseChecked(ECheckBoxState NewState)
```

AST · строки 573–584

```
575 Если (NewState == ECheckBoxState::Checked)
577   Записывает в bIsMirror значение true
579 Иначе
581   Записывает в bIsMirror значение false
583 Записывает в bUpdateStatusBlocks значение true
```

<a id="sym-46676"></a>

## SControlRigPoseView::IsMirrorEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 586 · function

```
bool SControlRigPoseView::IsMirrorEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 586–589

```
588 Возвращает true
```

<a id="sym-46677"></a>

## SControlRigPoseView::IsAdditivePoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 591 · function

```
ECheckBoxState SControlRigPoseView::IsAdditivePoseChecked() const
```

AST · строки 591–598

```
593 Если (bIsAdditive)
595   Возвращает ECheckBoxState::Checked
597 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-46678"></a>

## SControlRigPoseView::OnAdditivePoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 600 · function

```
void SControlRigPoseView::OnAdditivePoseChecked(ECheckBoxState NewState)
```

AST · строки 600–611

```
602 Если (NewState == ECheckBoxState::Checked)
604   Записывает в bIsAdditive значение true
606 Иначе
608   Записывает в bIsAdditive значение false
610 Записывает в bUpdateStatusBlocks значение true
```

<a id="sym-46679"></a>

## SControlRigPoseView::OnPastePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 613 · function

```
FReply SControlRigPoseView::OnPastePose()
```

AST · строки 613–627

```
615 Если (PoseAsset.IsValid())
617   Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigs();
618   Перебор — for (UControlRig* ControlRig : ControlRigs)
620     Если (ControlRig)
622       Вызывает PoseAsset->PastePose(ControlRig, bIsKey, bIsMirror,bIsAdditive)
626 Возвращает FReply::Handled()
```

<a id="sym-46680"></a>

## SControlRigPoseView::OnSelectControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 629 · function

```
FReply SControlRigPoseView::OnSelectControls()
```

AST · строки 629–649

```
631 Если (PoseAsset.IsValid())
633   Объявляет — bool bIsSelected = true;
634   Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigs(bIsSelected);
635   Если (ControlRigs.Num() == 0)
637     Записывает в bIsSelected значение false
638     Записывает в ControlRigs значение GetControlRigs(bIsSelected)
640   Перебор — for (UControlRig* ControlRig : ControlRigs)
642     Если (ControlRig)
644       Вызывает PoseAsset->SelectControls(ControlRig, bIsMirror)
648 Возвращает FReply::Handled()
```

<a id="sym-46681"></a>

## SControlRigPoseView::OnPoseBlendChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 651 · function

```
void SControlRigPoseView::OnPoseBlendChanged(float ChangedVal)
```

AST · строки 651–685

```
653 Объявляет — auto ControlRigContainsControls = [this] (const UControlRig* InControlRig) { TArray<FName> ControlNames = PoseAsset->GetControlNames(); for (FName ControlName : ControlNames) { if (InControlRig->FindControl(ControlName)) { return true; } } return false; };
666 Если (PoseAsset.IsValid())
668   Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigs();
669   Перебор — for (UControlRig* ControlRig : ControlRigs)
671     Если (ControlRig && ControlRigContainsControls(ControlRig))
673       Записывает в PoseBlendValue значение ChangedVal
674       Если (!bIsBlending)
676         Записывает в bIsBlending значение true
677         Вызывает PoseAsset->GetCurrentPose(ControlRig, TempPose)
680       Вызывает PoseAsset->BlendWithInitialPoses(TempPose, ControlRig, false, bIsMirror, PoseBlendValue, bIsAdditive)
681       Вызывает PoseAsset->BlendWithInitialPoses(TempPose, ControlRig, false, bIsMirror, PoseBlendValue, bIsAdditive)
```

<a id="sym-46682"></a>

## SControlRigPoseView::OnPoseBlendChanged::__anon12a1740a0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 654 · function

```
SControlRigPoseView::OnPoseBlendChanged::__anon12a1740a0502(const UControlRig* InControlRig)
```

Лямбда AST · строки 654–664

```
653 Захват лямбды — [this]
655 Объявляет — TArray<FName> ControlNames = PoseAsset->GetControlNames();
656 Перебор — for (FName ControlName : ControlNames)
658   Если (InControlRig->FindControl(ControlName))
660     Возвращает true
663 Возвращает false
```

<a id="sym-46683"></a>

## SControlRigPoseView::OnBeginSliderMovement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 686 · function

```
void SControlRigPoseView::OnBeginSliderMovement()
```

AST · строки 686–693

```
688 Если (bSliderStartedTransaction == false)
690   Записывает в bSliderStartedTransaction значение true
691   Вызывает GEditor->BeginTransaction(LOCTEXT("PastePoseTransation", "Paste Pose"))
```

<a id="sym-46684"></a>

## SControlRigPoseView::OnEndSliderMovement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 694 · function

```
void SControlRigPoseView::OnEndSliderMovement(float NewValue)
```

AST · строки 694–702

```
696 Если (bSliderStartedTransaction)
698   Вызывает GEditor->EndTransaction()
699   Записывает в bSliderStartedTransaction значение false
```

<a id="sym-46685"></a>

## SControlRigPoseView::OnPoseBlendCommited

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 704 · function

```
void SControlRigPoseView::OnPoseBlendCommited(float ChangedVal,ETextCommit::Type Type)
```

AST · строки 704–726

```
706 Если (PoseAsset.IsValid())
708   Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigs();
709   Если (ControlRigs.Num() > 0)
711     Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("PastePoseTransaction", "Paste Pose"));
712     Перебор — for (UControlRig* ControlRig : ControlRigs)
714       Если (ControlRig)
716         Записывает в PoseBlendValue значение ChangedVal
717         Вызывает PoseAsset->BlendWithInitialPoses(TempPose, ControlRig, bIsKey, bIsMirror, PoseBlendValue, bIsAdditive)
718         Вызывает PoseAsset->BlendWithInitialPoses(TempPose, ControlRig, bIsKey, bIsMirror, PoseBlendValue, bIsAdditive)
719         Записывает в bIsBlending значение false
720         Записывает в PoseBlendValue значение 0.0f
```

<a id="sym-46686"></a>

## SControlRigPoseView::OnCaptureThumbnail

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 728 · function

```
FReply SControlRigPoseView::OnCaptureThumbnail()
```

AST · строки 728–732

```
730 Вызывает FControlRigView::CaptureThumbnail(PoseAsset.Get())
731 Возвращает FReply::Handled()
```

<a id="sym-46687"></a>

## SControlRigPoseView::GetThumbnailWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 734 · function

```
TSharedRef<SWidget> SControlRigPoseView::GetThumbnailWidget()
```

AST · строки 734–758

```
736 Объявляет — const int32 ThumbnailSize = 128;
737 Записывает в Thumbnail значение MakeShareable(new FAssetThumbnail(PoseAsset.Get(), ThumbnailSize, ThumbnailSize, UThumbnailManager::Get().GetSharedThumbnailPool()))
738 Объявляет — FAssetThumbnailConfig ThumbnailConfig;
739 Записывает в ThumbnailConfig.bAllowFadeIn значение false
740 Записывает в ThumbnailConfig.bAllowHintText значение false
741 Записывает в ThumbnailConfig.bAllowRealTimeOnHovered значение false
742 Записывает в ThumbnailConfig.bForceGenericThumbnail значение false
744 Объявляет — TSharedRef<SOverlay> ItemContentsOverlay = SNew(SOverlay);
745 Операция — ItemContentsOverlay->AddSlot() [ Thumbnail->MakeThumbnailWidget(ThumbnailConfig) ]
750 Возвращает SNew(SBox) .Padding(0) .WidthOverride(ThumbnailSize) .HeightOverride(ThumbnailSize) [ ItemContentsOverlay ]
```

<a id="sym-46688"></a>

## SControlRigPoseView::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 760 · function

```
TArray<UControlRig * > SControlRigPoseView::GetControlRigs(bool bIsSelected)
```

AST · строки 760–801

```
762 Объявляет — TArray<UControlRig*> NewControlRigs;
763 Если (OwningWidget.IsValid())
765   Объявляет — FControlRigEditMode* EditMode = OwningWidget.Pin()->GetEditMode();
766   Если (EditMode)
768     Записывает в NewControlRigs значение EditMode->GetControlRigsArray(false /*bIsVisible*/)
770   Перебор — for (TWeakObjectPtr<UControlRig> ControlRigPtr : CurrentControlRigs)
772     Если (ControlRigPtr.IsValid())
774       Если (NewControlRigs.Contains(ControlRigPtr.Get()) == false)
776         Вызывает (ControlRigPtr.Get())->ControlSelected().RemoveAll(this)
780   Если (EditMode)
782     Записывает в CurrentControlRigs значение EditMode->GetControlRigs()
785 Если (bIsSelected)
787   Объявляет — TArray<UControlRig*> SelectedControlRigs;
788   Перебор — for (TWeakObjectPtr<UControlRig> ControlRigPtr : CurrentControlRigs)
790     Если (ControlRigPtr.IsValid() && ControlRigPtr->CurrentControlSelection().Num() > 0)
792       Вызывает SelectedControlRigs.Add(ControlRigPtr.Get())
795   Если (SelectedControlRigs.Num() > 0)
797     Возвращает SelectedControlRigs
800 Возвращает NewControlRigs
```

<a id="sym-46689"></a>

## SControlRigPoseView::HandleControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 816 · function

```
void SControlRigPoseView::HandleControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

AST · строки 816–831

```
818 Если (ControlRig)
820   Если (bIsAdded)
822     Вызывает (ControlRig)->ControlSelected().RemoveAll(this)
823     Вызывает (ControlRig)->ControlSelected().AddRaw(this, &SControlRigPoseView::HandleControlSelected)
825   Иначе
827     Вызывает (ControlRig)->ControlSelected().RemoveAll(this)
830 Записывает в bUpdateStatusBlocks значение true
```

<a id="sym-46690"></a>

## SControlRigPoseView::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 833 · function

```
void SControlRigPoseView::HandleControlSelected(UControlRig * Subject,FRigControlElement * InControl,bool bSelected)
```

Выполняет присваивание bUpdateStatusBlocks из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 833–836

```
835 Записывает в bUpdateStatusBlocks значение true
```

<a id="sym-46691"></a>

## SControlRigPoseView::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 838 · function

```
void SControlRigPoseView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 838–847

```
840 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
842 Если (bUpdateStatusBlocks)
844   Вызывает UpdateStatusBlocks()
845   Записывает в bUpdateStatusBlocks значение false
```

<a id="sym-46692"></a>

## SControlRigPoseView::UpdateStatusBlocks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 849 · function

```
void SControlRigPoseView::UpdateStatusBlocks()
```

AST · строки 849–914

```
851 Объявляет — FText StatusText1;
852 Объявляет — FText StatusText2;
853 Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigs();
854 Если (PoseAsset.IsValid() && ControlRigs.Num() > 0)
857   Объявляет — FFormatNamedArguments NamedArgs;
858   Объявляет — TArray<FName> ControlNames = PoseAsset->GetControlNames();
859   Вызывает NamedArgs.Add("Total", ControlNames.Num())
860   Объявляет — int32 TotalSelected = 0;
861   Объявляет — uint32 Matching = 0;
862   Объявляет — uint32 MirrorMatching = 0;
863   Перебор — for (UControlRig* ControlRig : ControlRigs)
865     Объявляет — TArray<FName> SelectedNames = ControlRig->CurrentControlSelection();
866     Обновляет TotalSelected операцией += с SelectedNames.Num()
867     Перебор — for (const FName& ControlName : ControlNames)
869       Перебор — for (const FName& SelectedName : SelectedNames)
871         Если (SelectedName == ControlName)
873           Операция — ++Matching
874           Если (SControlRigPoseView::bIsMirror)
876             Если (PoseAsset->DoesMirrorMatch(ControlRig, ControlName))
878               Операция — ++MirrorMatching
886   Вызывает NamedArgs.Add("Selected", TotalSelected)
887   Вызывает NamedArgs.Add("Matching", Matching)
888   Вызывает NamedArgs.Add("MirrorMatching", MirrorMatching)
890   Если (SControlRigPoseView::bIsMirror)
892     Записывает в StatusText1 значение FText::Format(LOCTEXT("NumberControlsAndMatch", "{Total} Controls Matching {Matching} of {Selected} Selected"), NamedArgs)
893     Записывает в StatusText2 значение FText::Format(LOCTEXT("NumberMirroredMatch", " {MirrorMatching} Mirror String Matches"), NamedArgs)
895   Иначе
897     Записывает в StatusText1 значение FText::Format(LOCTEXT("NumberControlsAndMatch", "{Total} Controls Matching {Matching} of {Selected} Selected"), NamedArgs)
898     Записывает в StatusText2 значение FText::GetEmpty()
901 Иначе
903   Записывает в StatusText1 значение FText::GetEmpty()
904   Записывает в StatusText2 значение FText::GetEmpty()
906 Если (TextStatusBlock1.IsValid())
908   Вызывает TextStatusBlock1->SetText(StatusText1)
910 Если (TextStatusBlock2.IsValid())
912   Вызывает TextStatusBlock2->SetText(StatusText2)
```

<a id="sym-46693"></a>

## SControlRigPoseView::OnSplitterFinishedResizing

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.cpp, строка 916 · function

```
void SControlRigPoseView::OnSplitterFinishedResizing()
```

AST · строки 916–925

```
918 Если (PoseSplitter.IsValid())
920   Цикл — for (int32 SlotIndex = 0; SlotIndex < 3; ++SlotIndex)
922     Записывает в SplitterSlotValues[SlotIndex] значение PoseSplitter->SlotAt(SlotIndex).GetSizeValue()
```

<a id="sym-46694"></a>

## FControlRigView::CaptureThumbnail

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 29 · prototype

```
void FControlRigView::CaptureThumbnail(UObject * Asset)
```

[Разбор связанной реализации](symbols-0047.md#sym-46653)

<a id="sym-46695"></a>

## SControlRigPoseView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 34 · function

```
SControlRigPoseView::SLATE_BEGIN_ARGS(SControlRigPoseView)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-46696"></a>

## SControlRigPoseView::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 35 · prototype

```
SControlRigPoseView::SLATE_ARGUMENT(UControlRigPoseAsset *,PoseAsset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-46697"></a>

## SControlRigPoseView::~SControlRigPoseView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 41 · prototype

```
SControlRigPoseView::~SControlRigPoseView()
```

[Разбор связанной реализации](symbols-0047.md#sym-46670)

<a id="sym-46698"></a>

## SControlRigPoseView::NotifyPostChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 44 · prototype

```
void SControlRigPoseView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0047.md#sym-46671)

Комментарий исходника

```
FNotifyHook
```

<a id="sym-46699"></a>

## SControlRigPoseView::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 45 · prototype

```
void SControlRigPoseView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0047.md#sym-46691)

<a id="sym-46700"></a>

## SControlRigPoseView::UpdateStatusBlocks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 48 · prototype

```
void SControlRigPoseView::UpdateStatusBlocks()
```

[Разбор связанной реализации](symbols-0047.md#sym-46692)

<a id="sym-46701"></a>

## SControlRigPoseView::IsKeyPoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 53 · prototype

```
ECheckBoxState SControlRigPoseView::IsKeyPoseChecked() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46672)

Комментарий исходника

```
Delegates and Helpers
```

<a id="sym-46702"></a>

## SControlRigPoseView::OnKeyPoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 54 · prototype

```
void SControlRigPoseView::OnKeyPoseChecked(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0047.md#sym-46673)

<a id="sym-46703"></a>

## SControlRigPoseView::IsMirrorPoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 55 · prototype

```
ECheckBoxState SControlRigPoseView::IsMirrorPoseChecked() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46674)

<a id="sym-46704"></a>

## SControlRigPoseView::OnMirrorPoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 56 · prototype

```
void SControlRigPoseView::OnMirrorPoseChecked(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0047.md#sym-46675)

<a id="sym-46705"></a>

## SControlRigPoseView::IsAdditivePoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 57 · prototype

```
ECheckBoxState SControlRigPoseView::IsAdditivePoseChecked() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46677)

<a id="sym-46706"></a>

## SControlRigPoseView::OnAdditivePoseChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 58 · prototype

```
void SControlRigPoseView::OnAdditivePoseChecked(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0047.md#sym-46678)

<a id="sym-46707"></a>

## SControlRigPoseView::IsMirrorEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 59 · prototype

```
bool SControlRigPoseView::IsMirrorEnabled() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46676)

<a id="sym-46708"></a>

## SControlRigPoseView::OnPoseBlendChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 60 · prototype

```
void SControlRigPoseView::OnPoseBlendChanged(float ChangedVal)
```

[Разбор связанной реализации](symbols-0047.md#sym-46681)

<a id="sym-46709"></a>

## SControlRigPoseView::OnPoseBlendCommited

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 61 · prototype

```
void SControlRigPoseView::OnPoseBlendCommited(float ChangedVal,ETextCommit::Type Type)
```

[Разбор связанной реализации](symbols-0047.md#sym-46685)

<a id="sym-46710"></a>

## SControlRigPoseView::OnBeginSliderMovement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 62 · prototype

```
void SControlRigPoseView::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0047.md#sym-46683)

<a id="sym-46711"></a>

## SControlRigPoseView::OnEndSliderMovement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 63 · prototype

```
void SControlRigPoseView::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-0047.md#sym-46684)

<a id="sym-46712"></a>

## SControlRigPoseView::OnGetPoseBlendValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 64 · function

```
float SControlRigPoseView::OnGetPoseBlendValue() const
```

AST · строки 64–64

```
64 Возвращает PoseBlendValue
```

<a id="sym-46713"></a>

## SControlRigPoseView::OnPastePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 65 · prototype

```
FReply SControlRigPoseView::OnPastePose()
```

[Разбор связанной реализации](symbols-0047.md#sym-46679)

<a id="sym-46714"></a>

## SControlRigPoseView::OnSelectControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 66 · prototype

```
FReply SControlRigPoseView::OnSelectControls()
```

[Разбор связанной реализации](symbols-0047.md#sym-46680)

<a id="sym-46715"></a>

## SControlRigPoseView::OnCaptureThumbnail

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 67 · prototype

```
FReply SControlRigPoseView::OnCaptureThumbnail()
```

[Разбор связанной реализации](symbols-0047.md#sym-46686)

<a id="sym-46716"></a>

## SControlRigPoseView::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 68 · prototype

```
void SControlRigPoseView::HandleControlSelected(UControlRig * Subject,FRigControlElement * InControl,bool bSelected)
```

[Разбор связанной реализации](symbols-0047.md#sym-46690)

<a id="sym-46717"></a>

## SControlRigPoseView::HandleControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 69 · prototype

```
void SControlRigPoseView::HandleControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

[Разбор связанной реализации](symbols-0047.md#sym-46689)

<a id="sym-46718"></a>

## SControlRigPoseView::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 70 · prototype

```
TArray<UControlRig * > SControlRigPoseView::GetControlRigs(bool bIsSelected=false)
```

[Разбор связанной реализации](symbols-0047.md#sym-46688)

<a id="sym-46719"></a>

## SControlRigPoseView::OnSplitterFinishedResizing

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 79 · prototype

```
void SControlRigPoseView::OnSplitterFinishedResizing()
```

[Разбор связанной реализации](symbols-0047.md#sym-46693)

<a id="sym-46720"></a>

## SControlRigPoseView::GetThumbnailWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 87 · prototype

```
TSharedRef<SWidget> SControlRigPoseView::GetThumbnailWidget()
```

[Разбор связанной реализации](symbols-0047.md#sym-46687)

<a id="sym-46721"></a>

## SControlRigPoseView::OnGenerateWidgetForList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 100 · function

```
TSharedRef<ITableRow> SControlRigPoseView::OnGenerateWidgetForList(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 100–113

```
103 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) .Content() [ SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::FromString((*InItem))) ] ]
```

<a id="sym-46722"></a>

## SControlRigPoseView::IsMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigControlViews.h, строка 116 · function

```
bool SControlRigPoseView::IsMirror()
```

AST · строки 116–116

```
116 Возвращает bIsMirror
```

<a id="sym-46723"></a>

## SControlRigEditModeTools::Cleanup

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 48 · function

```
void SControlRigEditModeTools::Cleanup()
```

AST · строки 48–58

```
51 Если (FSlateApplication::IsInitialized())
53   Если (SettingsDetailsView)
55     Вызывает SettingsDetailsView->SetKeyframeHandler(nullptr)
```

<a id="sym-46724"></a>

## SControlRigEditModeTools::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 60 · function

```
void SControlRigEditModeTools::Construct(const FArguments & InArgs,const TSharedRef<UE::ControlRigEditor::FRigSelectionViewModel> & InRigViewModel)
```

AST · строки 60–131

```
62 Записывает в RigViewModel значение InRigViewModel
63 Вызывает RigViewModel->OnControlsChanged().AddSP(this, &SControlRigEditModeTools::UpdateOverridesDetailsView)
66 Объявляет — FDetailsViewArgs DetailsViewArgs;
68 Записывает в DetailsViewArgs.bAllowSearch значение true
69 Записывает в DetailsViewArgs.bHideSelectionTip значение true
70 Записывает в DetailsViewArgs.bLockable значение false
71 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
72 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
73 Записывает в DetailsViewArgs.bShowOptions значение false
74 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение true
75 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
76 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
77 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
78 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
79 Записывает в DetailsViewArgs.bShowScrollBar значение false
82 Записывает в SettingsDetailsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs)
83 Записывает в OverridesDetailsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs)
84 Вызывает OverridesDetailsView->OnFinishedChangingProperties().AddSP(this, &SControlRigEditModeTools::OnOverrideOptionFinishedChange)
85 Вызывает OverridesDetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SControlRigEditModeTools::ShouldShowOverrideProperty))
87 Операция — ChildSlot [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SettingsDetailsView.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SExpandableArea) .InitiallyCollapsed(true) .Visibility(this, &SControlRigEditModeTools::GetOverridesExpanderVisibility) .AreaTitle(LOCTEXT("OverridesWidget", "Overrides")) .AreaTitleFont(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f)) .HeaderContent() [ SNew(SHorizontalBox) // "Overrides" label +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("OverridesWidget", "Overrides")) .Font(FCoreStyle::Get().GetFontStyle("ExpandableArea.TitleFont")) ] ] .BodyContent() [ OverridesDetailsView.ToSharedRef() ] ] ] ]
```

<a id="sym-46725"></a>

## SControlRigEditModeTools::~SControlRigEditModeTools

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 133 · function

```
SControlRigEditModeTools::~SControlRigEditModeTools()
```

AST · строки 133–136

```
135 Вызывает RigViewModel->OnControlsChanged().RemoveAll(this)
```

<a id="sym-46726"></a>

## SControlRigEditModeTools::SetSettingsDetailsObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 138 · function

```
void SControlRigEditModeTools::SetSettingsDetailsObject(const TWeakObjectPtr<> & InObject)
```

AST · строки 138–167

```
140 Если (SettingsDetailsView)
142   Объявляет — TArray<TWeakObjectPtr<>> Objects;
144   Объявляет — bool bIsControlRigSettings = false;
145   Если (InObject.IsValid())
147     Вызывает Objects.Add(InObject)
148     Записывает в bIsControlRigSettings значение InObject->IsA<UControlRigEditModeSettings>()
151   Если (bIsControlRigSettings)
154     Вызывает SettingsDetailsView->SetKeyframeHandler(nullptr)
155     Вызывает SettingsDetailsView->SetIsPropertyVisibleDelegate(nullptr)
156     Вызывает SettingsDetailsView->SetIsPropertyReadOnlyDelegate(nullptr)
158   Иначе
160     Вызывает SettingsDetailsView->SetKeyframeHandler(SharedThis(this))
161     Вызывает SettingsDetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateStatic(&SControlRigEditModeTools::ShouldShowPropertyOnDetailCustomization))
162     Вызывает SettingsDetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateStatic(&SControlRigEditModeTools::IsReadOnlyPropertyOnDetailCustomization))
165   Вызывает SettingsDetailsView->SetObjects(Objects)
```

<a id="sym-46727"></a>

## SControlRigEditModeTools::SetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 169 · function

```
void SControlRigEditModeTools::SetSequencer(TWeakPtr<ISequencer> InSequencer)
```

AST · строки 169–173

```
171 Записывает в WeakSequencer значение InSequencer.Pin()
172 Вызывает UpdateOverridesDetailsView()
```

<a id="sym-46728"></a>

## SControlRigEditModeTools::IsPropertyKeyable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 175 · function

```
bool SControlRigEditModeTools::IsPropertyKeyable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 175–197

```
177 Если (InObjectClass && InObjectClass->IsChildOf(UAnimDetailsProxyTransform::StaticClass()))
179   Возвращает true
181 Если (InObjectClass && InObjectClass->IsChildOf(UAnimDetailsProxyTransform::StaticClass()) && InPropertyHandle.GetProperty() && (InPropertyHandle.GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location) || InPropertyHandle.GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation) || InPropertyHandle.GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale)))
186   Возвращает true
189 Объявляет — FCanKeyPropertyParams CanKeyPropertyParams(InObjectClass, InPropertyHandle);
190 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
191 Если (Sequencer.IsValid() && Sequencer->CanKeyProperty(CanKeyPropertyParams))
193   Возвращает true
196 Возвращает false
```

<a id="sym-46729"></a>

## SControlRigEditModeTools::IsPropertyKeyingEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 199 · function

```
bool SControlRigEditModeTools::IsPropertyKeyingEnabled() const
```

AST · строки 199–208

```
201 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
202 Если (Sequencer.IsValid() && Sequencer->GetFocusedMovieSceneSequence())
204   Возвращает true
207 Возвращает false
```

<a id="sym-46730"></a>

## SControlRigEditModeTools::IsPropertyAnimated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 210 · function

```
bool SControlRigEditModeTools::IsPropertyAnimated(const IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

AST · строки 210–229

```
212 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
213 Если (Sequencer.IsValid() && Sequencer->GetFocusedMovieSceneSequence())
215   Объявляет — constexpr bool bCreateHandleIfMissing = false;
216   Объявляет — FGuid ObjectHandle = Sequencer->GetHandleToObject(ParentObject, bCreateHandleIfMissing);
217   Если (ObjectHandle.IsValid())
219     Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
220     Объявляет — FProperty* Property = PropertyHandle.GetProperty();
221     Объявляет — TSharedRef<FPropertyPath> PropertyPath = FPropertyPath::CreateEmpty();
222     Вызывает PropertyPath->AddProperty(FPropertyInfo(Property))
223     Объявляет — FName PropertyName(*PropertyPath->ToString(TEXT(".")));
224     Объявляет — TSubclassOf<UMovieSceneTrack> TrackClass;
225     Возвращает MovieScene->FindTrack(TrackClass, ObjectHandle, PropertyName) != nullptr
228 Возвращает false
```

<a id="sym-46731"></a>

## SControlRigEditModeTools::OnKeyPropertyClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 231 · function

```
void SControlRigEditModeTools::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

AST · строки 231–250

```
233 Если (!WeakSequencer.IsValid() || !WeakSequencer.Pin()->IsAllowedToChange())
235   Завершает вызов без значения
238 Объявляет — TArray<UObject*> Objects;
239 Вызывает KeyedPropertyHandle.GetOuterObjects(Objects)
240 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
242 Перебор — for (UObject *Object : Objects)
244   Объявляет — UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(Object);
245   Если (Proxy)
247     Вызывает Proxy->SetKey(KeyedPropertyHandle)
```

<a id="sym-46732"></a>

## SControlRigEditModeTools::ShouldShowPropertyOnDetailCustomization

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 252 · function

```
bool SControlRigEditModeTools::ShouldShowPropertyOnDetailCustomization(const FPropertyAndParent & InPropertyAndParent)
```

AST · строки 252–279

```
254 Объявляет — auto ShouldPropertyBeVisible = [](const FProperty& InProperty) { // Always show settings properties if (InProperty.GetOwner<UClass>() == UControlRigEditModeSettings::StaticClass()) { return true; } return InProperty.HasAnyPropertyFlags(CPF_Interp) || InProperty.HasMetaData(FRigVMStruct::InputMetaName) || InProperty.HasMetaData(FRigVMStruct::OutputMetaName); };
265 Если (InPropertyAndParent.Property.IsA<FStructProperty>())
267   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(&InPropertyAndParent.Property);
268   Цикл — for (TFieldIterator<FProperty> PropertyIt(StructProperty->Struct); PropertyIt; ++PropertyIt)
270     Если (ShouldPropertyBeVisible(**PropertyIt))
272       Возвращает true
277 Возвращает ShouldPropertyBeVisible(InPropertyAndParent.Property) || (InPropertyAndParent.ParentProperties.Num() > 0 && ShouldPropertyBeVisible(*InPropertyAndParent.ParentProperties[0]))
```

<a id="sym-46733"></a>

## SControlRigEditModeTools::ShouldShowPropertyOnDetailCustomization::__anona7ccc8370102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 255 · function

```
SControlRigEditModeTools::ShouldShowPropertyOnDetailCustomization::__anona7ccc8370102(const FProperty& InProperty)
```

Лямбда AST · строки 255–263

```
254 Захват лямбды — []
257 Если (InProperty.GetOwner<UClass>() == UControlRigEditModeSettings::StaticClass())
259   Возвращает true
262 Возвращает InProperty.HasAnyPropertyFlags(CPF_Interp) || InProperty.HasMetaData(FRigVMStruct::InputMetaName) || InProperty.HasMetaData(FRigVMStruct::OutputMetaName)
```

<a id="sym-46734"></a>

## SControlRigEditModeTools::IsReadOnlyPropertyOnDetailCustomization

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 281 · function

```
bool SControlRigEditModeTools::IsReadOnlyPropertyOnDetailCustomization(const FPropertyAndParent & InPropertyAndParent)
```

AST · строки 281–307

```
283 Объявляет — auto ShouldPropertyBeEnabled = [](const FProperty& InProperty) { // Always show settings properties if (InProperty.GetOwner<UClass>() == UControlRigEditModeSettings::StaticClass()) { return true; } return InProperty.HasAnyPropertyFlags(CPF_Interp) || InProperty.HasMetaData(FRigVMStruct::InputMetaName); };
293 Если (InPropertyAndParent.Property.IsA<FStructProperty>())
295   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(&InPropertyAndParent.Property);
296   Цикл — for (TFieldIterator<FProperty> PropertyIt(StructProperty->Struct); PropertyIt; ++PropertyIt)
298     Если (ShouldPropertyBeEnabled(**PropertyIt))
300       Возвращает false
305 Возвращает !(ShouldPropertyBeEnabled(InPropertyAndParent.Property) || (InPropertyAndParent.ParentProperties.Num() > 0 && ShouldPropertyBeEnabled(*InPropertyAndParent.ParentProperties[0])))
```

<a id="sym-46735"></a>

## SControlRigEditModeTools::IsReadOnlyPropertyOnDetailCustomization::__anona7ccc8370202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 284 · function

```
SControlRigEditModeTools::IsReadOnlyPropertyOnDetailCustomization::__anona7ccc8370202(const FProperty& InProperty)
```

Лямбда AST · строки 284–291

```
283 Захват лямбды — []
286 Если (InProperty.GetOwner<UClass>() == UControlRigEditModeSettings::StaticClass())
288   Возвращает true
290 Возвращает InProperty.HasAnyPropertyFlags(CPF_Interp) || InProperty.HasMetaData(FRigVMStruct::InputMetaName)
```

<a id="sym-46736"></a>

## SControlRigEditModeTools::GetOverridesExpanderVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 350 · function

```
EVisibility SControlRigEditModeTools::GetOverridesExpanderVisibility() const
```

AST · строки 350–360

```
352 Если (CVarControlRigEnableOverrides.GetValueOnAnyThread())
354   Если (!OverridesDetailsView->GetSelectedObjects().IsEmpty())
356     Возвращает EVisibility::Visible
359 Возвращает EVisibility::Collapsed
```

<a id="sym-46737"></a>

## SControlRigEditModeTools::OnOverrideOptionFinishedChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 362 · function

```
void SControlRigEditModeTools::OnOverrideOptionFinishedChange(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 362–385

```
364 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = OverridesDetailsView->GetSelectedObjects();
365 Перебор — for(const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
367   Если (UMovieSceneControlRigParameterSection* CRSection = Cast<UMovieSceneControlRigParameterSection>(SelectedObject.Get()))
369     Если (UControlRig* ControlRig = CRSection->GetControlRig())
371       Объявляет — TGuardValue<bool> _(CRSection->bSuspendOverrideAssetSync, true);
372       Вызывает ControlRig->UnlinkAllOverrideAssets()
373       Перебор — for(const TSoftObjectPtr<UControlRigOverrideAsset>& OverrideAssetPtr : CRSection->OverrideAssets)
375         Если (UControlRigOverrideAsset* OverrideAsset = OverrideAssetPtr.LoadSynchronous())
377           Вызывает ControlRig->LinkOverrideAsset(OverrideAsset)
380       Вызывает CRSection->UpdateOverrideAssetDelegates()
381       Вызывает CRSection->ReconstructChannelProxy()
```

<a id="sym-46738"></a>

## SControlRigEditModeTools::ShouldShowOverrideProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 387 · function

```
bool SControlRigEditModeTools::ShouldShowOverrideProperty(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 387–393

```
389 Объявляет — static const FProperty* OverrideAssetsProperty = UMovieSceneControlRigParameterSection::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(UMovieSceneControlRigParameterSection, OverrideAssets));
391 Возвращает OverrideAssetsProperty == &InPropertyAndParent.Property || InPropertyAndParent.ParentProperties.Contains(OverrideAssetsProperty)
```

<a id="sym-46739"></a>

## SControlRigEditModeTools::UpdateOverridesDetailsView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.cpp, строка 395 · function

```
void SControlRigEditModeTools::UpdateOverridesDetailsView()
```

AST · строки 395–416

```
397 Объявляет — TArray<TWeakObjectPtr<>> Sections;
398 Если (WeakSequencer.IsValid())
400   Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
401   Перебор — for(const TWeakObjectPtr<UControlRig>& WeakControlRig : RigViewModel->GetControlRigs())
403     Если (const UControlRig* ControlRig = WeakControlRig.Get())
405       Если (!ControlRig->CurrentControlSelection().IsEmpty())
407         Если (UMovieSceneControlRigParameterSection* CRSection = FControlRigSpaceChannelHelpers::GetControlRigSection(Sequencer, ControlRig))
409           Вызывает Sections.Emplace(CRSection)
415 Вызывает OverridesDetailsView->SetObjects(Sections)
```

<a id="sym-46740"></a>

## SControlRigEditModeTools::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 23 · function

```
SControlRigEditModeTools::SLATE_BEGIN_ARGS(SControlRigEditModeTools)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-46741"></a>

## SControlRigEditModeTools::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 24 · prototype

```
SControlRigEditModeTools::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-46742"></a>

## SControlRigEditModeTools::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 26 · prototype

```
void SControlRigEditModeTools::Construct(const FArguments & InArgs,const TSharedRef<UE::ControlRigEditor::FRigSelectionViewModel> & InRigViewModel)
```

[Разбор связанной реализации](symbols-0047.md#sym-46724)

<a id="sym-46743"></a>

## SControlRigEditModeTools::Cleanup

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 29 · prototype

```
void SControlRigEditModeTools::Cleanup()
```

[Разбор связанной реализации](symbols-0047.md#sym-46723)

<a id="sym-46744"></a>

## SControlRigEditModeTools::SetSettingsDetailsObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 32 · prototype

```
void SControlRigEditModeTools::SetSettingsDetailsObject(const TWeakObjectPtr<> & InObject)
```

[Разбор связанной реализации](symbols-0047.md#sym-46726)

Комментарий исходника

```
Set the objects to be displayed in the details panel
```

<a id="sym-46745"></a>

## SControlRigEditModeTools::SetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 35 · prototype

```
void SControlRigEditModeTools::SetSequencer(TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0047.md#sym-46727)

Комментарий исходника

```
Set the sequencer we are bound to
```

<a id="sym-46746"></a>

## SControlRigEditModeTools::IsPropertyKeyable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 38 · prototype

```
bool SControlRigEditModeTools::IsPropertyKeyable(const UClass * InObjectClass,const class IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46728)

Комментарий исходника

```
IDetailKeyframeHandler interface
```

<a id="sym-46747"></a>

## SControlRigEditModeTools::IsPropertyKeyingEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 39 · prototype

```
bool SControlRigEditModeTools::IsPropertyKeyingEnabled() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46729)

<a id="sym-46748"></a>

## SControlRigEditModeTools::OnKeyPropertyClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 40 · prototype

```
void SControlRigEditModeTools::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

[Разбор связанной реализации](symbols-0047.md#sym-46731)

<a id="sym-46749"></a>

## SControlRigEditModeTools::IsPropertyAnimated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 41 · prototype

```
bool SControlRigEditModeTools::IsPropertyAnimated(const class IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46730)

<a id="sym-46750"></a>

## SControlRigEditModeTools::ShouldShowPropertyOnDetailCustomization

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 55 · prototype

```
bool SControlRigEditModeTools::ShouldShowPropertyOnDetailCustomization(const struct FPropertyAndParent & InPropertyAndParent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46732)

Комментарий исходника

```
Display or edit set up for property
```

<a id="sym-46751"></a>

## SControlRigEditModeTools::IsReadOnlyPropertyOnDetailCustomization

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 56 · prototype

```
bool SControlRigEditModeTools::IsReadOnlyPropertyOnDetailCustomization(const struct FPropertyAndParent & InPropertyAndParent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46734)

<a id="sym-46752"></a>

## SControlRigEditModeTools::GetOverridesExpanderVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 58 · prototype

```
EVisibility SControlRigEditModeTools::GetOverridesExpanderVisibility() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46736)

<a id="sym-46753"></a>

## SControlRigEditModeTools::OnOverrideOptionFinishedChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 59 · prototype

```
void SControlRigEditModeTools::OnOverrideOptionFinishedChange(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46737)

<a id="sym-46754"></a>

## SControlRigEditModeTools::ShouldShowOverrideProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 60 · prototype

```
bool SControlRigEditModeTools::ShouldShowOverrideProperty(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46738)

<a id="sym-46755"></a>

## SControlRigEditModeTools::UpdateOverridesDetailsView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigEditModeTools.h, строка 61 · prototype

```
void SControlRigEditModeTools::UpdateOverridesDetailsView()
```

[Разбор связанной реализации](symbols-0047.md#sym-46739)

<a id="sym-46756"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 57 · function

```
uint32 GetTypeHash(const FMultiRigData & Data)
```

AST · строки 57–65

```
59 Возвращает GetTypeHash(TTuple<FMultiRigData::EMultiRigDataType, FName, const UControlRig*, FRigElementKey> ( Data.Type, Data.GetItemName(), Data.WeakControlRig.Get(), Data.GetElementKey()) )
```

<a id="sym-46757"></a>

## FMultiRigData::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 67 · function

```
FText FMultiRigData::GetName() const
```

AST · строки 67–91

```
69 Если (IsControlElement())
71   Возвращает FText::FromName(Key->Name)
74 Если (IsModule() || IsActor() || IsComponent())
76   Возвращает FText::FromName(GetItemName())
79 Если (UControlRig* ControlRigPtr = WeakControlRig.Get())
81   Объявляет — FString ControlRigName = ControlRigPtr->GetName();
82   Если (UMovieSceneNameableTrack* Track = Cast<UMovieSceneNameableTrack>(ControlRigPtr->GetOuter()))
84     Записывает в ControlRigName значение Track->GetDisplayName().ToString()
87   Возвращает FText::Format(LOCTEXT("ControlTitle", "{0}"), FText::AsCultureInvariant(ControlRigName))
90 Возвращает FText::FromName(NAME_None)
```

<a id="sym-46758"></a>

## FMultiRigData::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 93 · function

```
FText FMultiRigData::GetDisplayName(const FRigHierarchyTreeDisplaySettings & InSettings) const
```

AST · строки 93–140

```
95 Если (!CachedDisplayName.IsSet())
97   Если (Key.IsSet())
99     Если (const URigHierarchy* Hierarchy = GetHierarchy())
101       Объявляет — const FRigElementKey& RigElementKey = Key.GetValue();
102       Объявляет — const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(RigElementKey);
103       Объявляет — EElementNameDisplayMode ElementNameDisplayMode = InSettings.NameDisplayMode;
104       Если (ControlElement)
108         Если (ControlElement->Settings.AnimationType == ERigControlAnimationType::AnimationChannel)
110           Объявляет — const FRigElementKey ParentElementKey = Hierarchy->GetFirstParent(RigElementKey);
111           Если (Hierarchy->GetModuleFName(ParentElementKey) == Hierarchy->GetModuleFName(RigElementKey))
113             Записывает в ElementNameDisplayMode значение EElementNameDisplayMode::ForceShort
118       Объявляет — const FText DisplayNameForUI = Hierarchy->GetDisplayNameForUI(RigElementKey, ElementNameDisplayMode);
119       Если (!DisplayNameForUI.IsEmpty())
121         Записывает в CachedDisplayName значение DisplayNameForUI
123       Иначе
123         Если (ControlElement)
125           Если (!ControlElement->Settings.DisplayName.IsNone())
127             Записывает в CachedDisplayName значение FText::FromName(ControlElement->Settings.DisplayName)
133   Если (!CachedDisplayName.IsSet())
135     Записывает в CachedDisplayName значение GetName()
139 Возвращает *CachedDisplayName
```

<a id="sym-46759"></a>

## FMultiRigData::InvalidateDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 142 · function

```
void FMultiRigData::InvalidateDisplayName() const
```

Передаёт управление CachedDisplayName.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает CachedDisplayName.Reset()
```

<a id="sym-46760"></a>

## FMultiRigData::GetToolTipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 147 · function

```
FText FMultiRigData::GetToolTipText(const FRigHierarchyTreeDisplaySettings & Settings) const
```

AST · строки 147–157

```
149 Если (IsControlElement())
151   Возвращает FText::Format(LOCTEXT("SMultiRigHierarchyItemControlTooltip", "{0}"), FText::FromName(GetElementKey().Name))
153 Иначе
155   Возвращает FText::Format(LOCTEXT("SMultiRigHierarchyModuleControlTooltip", "{0}\n\nUse Alt+Click to select subtree."), GetDisplayName(Settings))
```

<a id="sym-46761"></a>

## FMultiRigData::operator ==

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 159 · function

```
bool FMultiRigData::operator ==(const FMultiRigData & Other) const
```

AST · строки 159–171

```
161 Если (WeakControlRig == Other.WeakControlRig && Type == Other.Type && Key == Other.Key && Name == Other.Name && UniqueID == Other.UniqueID)
167   Возвращает true
170 Возвращает false
```

<a id="sym-46762"></a>

## FMultiRigData::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 173 · function

```
bool FMultiRigData::IsValid() const
```

AST · строки 173–194

```
175 Если (Type >= EMultiRigDataType_Invalid)
177   Возвращает false
180 Если (WeakControlRig.IsValid())
182   Если (Key.IsSet())
184     Возвращает Key->IsValid()
186   Если (Name.IsSet())
188     Возвращает !Name->IsNone()
190   Возвращает true
193 Возвращает (IsActor() || IsComponent()) && UniqueID.IsSet()
```

<a id="sym-46763"></a>

## FMultiRigData::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 196 · function

```
URigHierarchy * FMultiRigData::GetHierarchy() const
```

AST · строки 196–203

```
198 Если (UControlRig* ControlRigPtr = WeakControlRig.Get())
200   Возвращает ControlRigPtr->GetHierarchy()
202 Возвращает nullptr
```

<a id="sym-46764"></a>

## FMultiRigData::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 205 · function

```
bool FMultiRigData::IsModularRig() const
```

AST · строки 205–212

```
207 Если (TStrongObjectPtr<UControlRig> Rig = WeakControlRig.Pin())
209   Возвращает Rig->IsModularRig()
211 Возвращает false
```

<a id="sym-46765"></a>

## FMultiRigData::GetModuleInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 214 · function

```
FRigModuleInstance * FMultiRigData::GetModuleInstance() const
```

AST · строки 214–227

```
216 Если (IsModularRig() && IsModule())
218   Если (TStrongObjectPtr<UControlRig> Rig = WeakControlRig.Pin())
220     Если (UModularRig* ModularRig = Cast<UModularRig>(Rig.Get()))
222       Возвращает ModularRig->FindModule(GetItemName())
226 Возвращает nullptr
```

<a id="sym-46766"></a>

## FMultiRigTreeElement::FMultiRigTreeElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 233 · function

```
FMultiRigTreeElement::FMultiRigTreeElement(const FMultiRigData & InData,TWeakPtr<SMultiRigHierarchyTreeView> InTreeView,ERigTreeFilterResult InFilterResult)
```

AST · строки 233–243

```
235 Записывает в Data значение InData
236 Записывает в FilterResult значение InFilterResult
238 Если (InTreeView.IsValid() && Data.IsValid())
240   Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = InTreeView.Pin()->GetTreeDelegates().GetDisplaySettings();
241   Вызывает RefreshDisplaySettings(Data.GetHierarchy(), Settings)
```

<a id="sym-46767"></a>

## FMultiRigTreeElement::MakeTreeRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 245 · function

```
TSharedRef<ITableRow> FMultiRigTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMultiRigTreeElement> InRigTreeElement,TSharedPtr<SMultiRigHierarchyTreeView> InTreeView,const FRigHierarchyTreeDisplaySettings & InSettings,bool bPinned)
```

Возвращает результат SNew с аргументами SMultiRigHierarchyItem, InOwnerTable, InRigTreeElement, InTreeView, InSettings, bPinned. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–249

```
247 Возвращает SNew(SMultiRigHierarchyItem, InOwnerTable, InRigTreeElement, InTreeView, InSettings, bPinned)
```

<a id="sym-46768"></a>

## FMultiRigTreeElement::RefreshDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 251 · function

```
void FMultiRigTreeElement::RefreshDisplaySettings(const URigHierarchy * InHierarchy,const FRigHierarchyTreeDisplaySettings & InSettings)
```

AST · строки 251–284

```
253 Объявляет — TPair<const FSlateBrush*, FSlateColor> Result;
254 Если (InHierarchy)
256   Записывает в Result значение SMultiRigHierarchyItem::GetBrushForElementType(InHierarchy, Data)
259 Записывает в IconBrush значение Result.Key
260 Записывает в IconColor значение Result.Value
262 Если (FilterResult == ERigTreeFilterResult::Shown)
264   Записывает в IconColor значение IconColor.IsColorSpecified() && InSettings.bShowIconColors ? Result.Value : FSlateColor::UseForeground()
265   Объявляет — const bool bIsKey = Data.IsControlElement();
266   Объявляет — const bool bIsModule = Data.IsModule();
267   Объявляет — const bool bIsSuperItem = !bIsModule && !bIsKey;
268   Если (bIsSuperItem || bIsModule)
270     Записывает в TextColor значение FSlateColor(FLinearColor::White)
272   Иначе
274     Записывает в TextColor значение FSlateColor::UseForeground()
277 Иначе
279   Записывает в IconColor значение IconColor.IsColorSpecified() && InSettings.bShowIconColors ? FSlateColor(Result.Value.GetSpecifiedColor() * 0.5f) : FSlateColor(FLinearColor::Gray * 0.5f)
280   Записывает в TextColor значение FSlateColor::UseForeground()
283 Вызывает Data.InvalidateDisplayName()
```

<a id="sym-46769"></a>

## FMultiRigTreeElement::AreControlsVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 286 · function

```
bool FMultiRigTreeElement::AreControlsVisible() const
```

AST · строки 286–311

```
288 Выбор ветви — switch (Data.Type)
290   Ветка FMultiRigData::EMultiRigDataType_ControlRig
292     Если (TStrongObjectPtr<UControlRig> Rig = Data.WeakControlRig.Pin())
294       Возвращает Rig->GetControlsVisible()
296     Выходит из ближайшего цикла или switch — break;
298   Ветка FMultiRigData::EMultiRigDataType_Module
300     Если (FRigModuleInstance* Module = Data.GetModuleInstance())
302       Если (UControlRig* ModuleRig = Module->GetRig())
304         Возвращает ModuleRig->GetControlsVisible()
307     Выходит из ближайшего цикла или switch — break;
310 Возвращает false
```

<a id="sym-46770"></a>

## SMultiRigHierarchyItem::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 317 · function

```
void SMultiRigHierarchyItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMultiRigTreeElement> InRigTreeElement,TSharedPtr<SMultiRigHierarchyTreeView> InTreeView,const FRigHierarchyTreeDisplaySettings & InSettings,bool bPinned)
```

AST · строки 317–344

```
319 Записывает в WeakRigTreeElement значение InRigTreeElement
320 Записывает в TreeView значение InTreeView
321 Записывает в Delegates значение InTreeView->GetTreeDelegates()
324 Если (!InRigTreeElement->Data.IsValid())
326   Вызывает SMultiColumnTableRow<TSharedPtr<FMultiRigTreeElement>>::Construct( SMultiColumnTableRow<TSharedPtr<FMultiRigTreeElement>>::FArguments() .ShowSelection(false) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(200.f) [ SNew(SSpacer) ] ], OwnerTable)
338   Завершает вызов без значения
341 Вызывает SMultiColumnTableRow<TSharedPtr<FMultiRigTreeElement>>::Construct( SMultiColumnTableRow<TSharedPtr<FMultiRigTreeElement>>::FArguments() .ShowWires(true), OwnerTable)
```

<a id="sym-46771"></a>

## SMultiRigHierarchyItem::OnToggleVisibilityClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 346 · function

```
FReply SMultiRigHierarchyItem::OnToggleVisibilityClicked()
```

AST · строки 346–426

```
348 Если (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin())
350   Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> ElementsToToggle;
351   Вызывает ElementsToToggle.Add(Element)
352   Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
354     Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> SelectedItems = TreeView->GetSelectedItems();
357     Если (SelectedItems.Contains(Element))
359       Перебор — for (TSharedPtr<FMultiRigTreeElement> Selected : SelectedItems)
361         Если (Selected->Data.IsModule())
363           Вызывает ElementsToToggle.AddUnique(Selected)
367     Иначе
370       Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> Descendants = Element->Children;
371       Цикл — for (int32 i=0; i<Descendants.Num(); i++)
373         Если (Descendants[i]->Data.IsModule())
375           Вызывает ElementsToToggle.AddUnique(Descendants[i])
376           Вызывает Descendants.Append(Descendants[i]->Children)
382   Объявляет — TArray<UControlRig*> RigsToToggle;
384   Объявляет — TOptional<bool> bSetControlsVisible;
385   Перебор — for (TSharedPtr<FMultiRigTreeElement> ElementToToggle : ElementsToToggle)
387     Если (!ElementToToggle->Data.IsControlElement())
389       Объявляет — UControlRig* Rig = nullptr;
390       Если (ElementToToggle->Data.IsModule())
392         Если (FRigModuleInstance* Module = ElementToToggle->Data.GetModuleInstance())
394           Записывает в Rig значение Module->GetRig()
397       Иначе
399         Записывает в Rig значение ElementToToggle->Data.WeakControlRig.Get()
402       Если (Rig)
404         Если (!bSetControlsVisible.IsSet())
406           Записывает в bSetControlsVisible значение !Rig->GetControlsVisible()
409         Вызывает RigsToToggle.AddUnique(Rig)
414   Если (!RigsToToggle.IsEmpty())
416     Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ToggleControlsVisibility", "Toggle Controls Visibility"), !GIsTransacting);
417     Перебор — for (UControlRig* Rig : RigsToToggle)
419       Вызывает Rig->Modify()
420       Вызывает Rig->SetControlsVisible(bSetControlsVisible.GetValue())
422     Возвращает FReply::Handled()
425 Возвращает FReply::Unhandled()
```

<a id="sym-46772"></a>

## SMultiRigHierarchyItem::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 428 · function

```
FText SMultiRigHierarchyItem::GetDisplayName() const
```

AST · строки 428–432

```
430 Объявляет — const FRigHierarchyTreeDisplaySettings Settings = Delegates.GetDisplaySettings();
431 Возвращает (WeakRigTreeElement.Pin()->Data.GetDisplayName(Settings))
```

<a id="sym-46773"></a>

## SMultiRigHierarchyItem::GetToolTipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 434 · function

```
FText SMultiRigHierarchyItem::GetToolTipText() const
```

AST · строки 434–438

```
436 Объявляет — const FRigHierarchyTreeDisplaySettings Settings = Delegates.GetDisplaySettings();
437 Возвращает (WeakRigTreeElement.Pin()->Data.GetToolTipText(Settings))
```

<a id="sym-46774"></a>

## SMultiRigHierarchyItem::GetBrushForElementType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 440 · function

```
TPair<const FSlateBrush *,FSlateColor> SMultiRigHierarchyItem::GetBrushForElementType(const URigHierarchy * InHierarchy,const FMultiRigData & InData)
```

AST · строки 440–451

```
442 Объявляет — const FSlateBrush* Brush = nullptr;
443 Объявляет — FSlateColor Color = FSlateColor::UseForeground();
444 Если (InData.IsControlElement())
446   Объявляет — const FRigElementKey Key = InData.GetElementKey();
447   Возвращает SRigHierarchyItem::GetBrushForElementType(InHierarchy, Key)
450 Возвращает TPair<const FSlateBrush*, FSlateColor>(Brush, Color)
```

<a id="sym-46775"></a>

## SMultiRigHierarchyItem::GetBorder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 453 · function

```
const FSlateBrush * SMultiRigHierarchyItem::GetBorder() const
```

AST · строки 453–490

```
455 Если (!TreeView.IsValid())
457   Возвращает STableRow<TSharedPtr<FMultiRigTreeElement>>::GetBorder()
460 Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> SelectedElements = TreeView->GetSelectedItems();
461 Если (SelectedElements.Contains(WeakRigTreeElement))
464   Возвращает &Style->ActiveBrush
467 Перебор — for (TSharedPtr<FMultiRigTreeElement> Selected : SelectedElements)
469   Объявляет — TSharedPtr<FMultiRigTreeElement> Cur = Selected;
470   Объявляет — bool bAnyDescendantSelected = false;
471   Цикл с условием — while (Cur)
473     Если (Cur == WeakRigTreeElement)
475       Записывает в bAnyDescendantSelected значение true
476       Выходит из ближайшего цикла или switch — break;
478     Иначе
480       Записывает в Cur значение TreeView->GetParentElement(Cur)
483   Если (bAnyDescendantSelected)
486     Возвращает &Style->InactiveHighlightedBrush
489 Возвращает STableRow<TSharedPtr<FMultiRigTreeElement>>::GetBorder()
```

<a id="sym-46776"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 492 · function

```
TSharedRef<SWidget> SMultiRigHierarchyItem::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 492–670

```
494 Если (InColumnName == "Visibility")
496   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SMultiRigHierarchyItem::OnToggleVisibilityClicked) .OnHovered_Lambda([this]() { if (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin()) { Element->bIsEyeballIconHovered = true; } }) .OnUnhovered_Lambda([this]() { if (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin()) { Element->bIsEyeballIconHovered = false; } }) [ SNew(SImage) .Image_Lambda([this]() -> const FSlateBrush* { if (TSharedPtr<FMultiRigTreeElement> SharedElement = WeakRigTreeElement.Pin()) { UControlRig* Rig = nullptr; // If we have a module name, we are dealing with a module, get the rig from there if (SharedElement->Data.IsModule()) { if (FRigModuleInstance* Module = SharedElement->Data.GetModuleInstance()) { Rig = Module->GetRig(); } } else if (SharedElement->Data.IsControlRig()) { Rig = SharedElement->Data.WeakControlRig.Get(); } if (Rig) { if (Rig->GetControlsVisible()) { return (FAppStyle::GetBrush("Level.VisibleIcon16x")); } else { return (FAppStyle::GetBrush("Level.NotVisibleIcon16x")); } } } return nullptr; }) .ColorAndOpacity_Lambda([this]() { if (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin()) { if (Element->AreControlsVisible() && !Element->bIsRowHovered && !Element->bIsEyeballIconHovered) { return FSlateColor(FLinearColor::Transparent); } if (Element->bIsEyeballIconHovered) { return FSlateColor::UseForeground(); } } return FSlateColor::UseSubduedForeground(); }) .DesiredSizeOverride(FVector2D(16, 16)) ]
565 Иначе
565   Если (InColumnName == "Name")
567     Возвращает SNew(SHorizontalBox) .ToolTipText(GetToolTipText()) +SHorizontalBox::Slot() .AutoWidth() .Padding(4, 2, 2, 0) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(12) .ShouldDrawWires(true) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") [ SNew(SImage) .Visibility_Lambda([this]() -> EVisibility { if (TSharedPtr<FMultiRigTreeElement> SharedElement = WeakRigTreeElement.Pin()) { if (SharedElement->Data.IsModule() || SharedElement->Data.IsControlElement()) { return EVisibility::Visible; } } return EVisibility::Collapsed; }) .Image_Lambda([this]() -> const FSlateBrush* { if (TSharedPtr<FMultiRigTreeElement> SharedElement = WeakRigTreeElement.Pin()) { // If we have a module name, we are dealing with a module, get the rig from there if (SharedElement->Data.IsModule()) { UControlRig* Rig = nullptr; if (FRigModuleInstance* Module = SharedElement->Data.GetModuleInstance()) { Rig = Module->GetRig(); } if (Rig) { const FSoftObjectPath& IconPath = Rig->GetRigModuleSettings().Icon; const TSharedPtr<FSlateBrush>* ExistingBrush = IconPathToBrush.Find(IconPath); if(ExistingBrush && ExistingBrush->IsValid()) { return ExistingBrush->Get(); } if(UTexture2D* Icon = Cast<UTexture2D>(IconPath.TryLoad())) { const TSharedPtr<FSlateBrush> NewBrush = MakeShareable(new FSlateBrush(UWidgetBlueprintLibrary::MakeBrushFromTexture(Icon, 16.0f, 16.0f))); IconPathToBrush.FindOrAdd(IconPath) = NewBrush; return NewBrush.Get(); } } } } return WeakRigTreeElement.Pin()->IconBrush; }) .ColorAndOpacity_Lambda([this]() { return WeakRigTreeElement.Pin()->IconColor; }) .DesiredSizeOverride(FVector2D(16, 16)) ] ] +SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SInlineEditableTextBlock) .Text(this, &SMultiRigHierarchyItem::GetDisplayName) .ToolTipText(this, &SMultiRigHierarchyItem::GetToolTipText) .MultiLine(false) .Font_Lambda([this]() { if (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin()) { if (!Element->Data.IsModule() && !Element->Data.IsControlElement()) { return FCoreStyle::GetDefaultFontStyle("Bold", 10); } } return FCoreStyle::GetDefaultFontStyle("Regular", 10); }) .ColorAndOpacity_Lambda([this]() { if (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin()) { bool bIsSelected = false; if (TreeView.IsValid()) { bIsSelected = TreeView->GetSelectedData().Contains(Element->Data); } return bIsSelected ? FSlateColor(FLinearColor::White) : Element->TextColor; } return FSlateColor::UseForeground(); }) ]
669 Возвращает SNullWidget::NullWidget
```

<a id="sym-46777"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 500 · function

```
SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0102()
```

Лямбда AST · строки 500–505

```
499 Захват лямбды — [this]
501 Если (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin())
503   Записывает в Element->bIsEyeballIconHovered значение true
```

<a id="sym-46778"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 507 · function

```
SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0202()
```

Лямбда AST · строки 507–512

```
506 Захват лямбды — [this]
508 Если (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin())
510   Записывает в Element->bIsEyeballIconHovered значение false
```

<a id="sym-46779"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 516 · function

```
const FSlateBrush * SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0302()
```

Лямбда AST · строки 516–546

```
515 Захват лямбды — [this]
517 Если (TSharedPtr<FMultiRigTreeElement> SharedElement = WeakRigTreeElement.Pin())
519   Объявляет — UControlRig* Rig = nullptr;
521   Если (SharedElement->Data.IsModule())
523     Если (FRigModuleInstance* Module = SharedElement->Data.GetModuleInstance())
525       Записывает в Rig значение Module->GetRig()
528   Иначе
528     Если (SharedElement->Data.IsControlRig())
530       Записывает в Rig значение SharedElement->Data.WeakControlRig.Get()
533   Если (Rig)
535     Если (Rig->GetControlsVisible())
537       Возвращает (FAppStyle::GetBrush("Level.VisibleIcon16x"))
539     Иначе
541       Возвращает (FAppStyle::GetBrush("Level.NotVisibleIcon16x"))
545 Возвращает nullptr
```

<a id="sym-46780"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 548 · function

```
SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0402()
```

Лямбда AST · строки 548–561

```
547 Захват лямбды — [this]
549 Если (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin())
551   Если (Element->AreControlsVisible() && !Element->bIsRowHovered && !Element->bIsEyeballIconHovered)
553     Возвращает FSlateColor(FLinearColor::Transparent)
555   Если (Element->bIsEyeballIconHovered)
557     Возвращает FSlateColor::UseForeground()
560 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-46781"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 587 · function

```
EVisibility SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0502()
```

Лямбда AST · строки 587–596

```
586 Захват лямбды — [this]
588 Если (TSharedPtr<FMultiRigTreeElement> SharedElement = WeakRigTreeElement.Pin())
590   Если (SharedElement->Data.IsModule() || SharedElement->Data.IsControlElement())
592     Возвращает EVisibility::Visible
595 Возвращает EVisibility::Collapsed
```

<a id="sym-46782"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 598 · function

```
const FSlateBrush * SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0602()
```

Лямбда AST · строки 598–628

```
597 Захват лямбды — [this]
599 Если (TSharedPtr<FMultiRigTreeElement> SharedElement = WeakRigTreeElement.Pin())
602   Если (SharedElement->Data.IsModule())
604     Объявляет — UControlRig* Rig = nullptr;
605     Если (FRigModuleInstance* Module = SharedElement->Data.GetModuleInstance())
607       Записывает в Rig значение Module->GetRig()
610     Если (Rig)
612       Объявляет — const FSoftObjectPath& IconPath = Rig->GetRigModuleSettings().Icon;
613       Объявляет — const TSharedPtr<FSlateBrush>* ExistingBrush = IconPathToBrush.Find(IconPath);
614       Если (ExistingBrush && ExistingBrush->IsValid())
616         Возвращает ExistingBrush->Get()
618       Если (UTexture2D* Icon = Cast<UTexture2D>(IconPath.TryLoad()))
620         Объявляет — const TSharedPtr<FSlateBrush> NewBrush = MakeShareable(new FSlateBrush(UWidgetBlueprintLibrary::MakeBrushFromTexture(Icon, 16.0f, 16.0f)));
621         Записывает в IconPathToBrush.FindOrAdd(IconPath) значение NewBrush
622         Возвращает NewBrush.Get()
627 Возвращает WeakRigTreeElement.Pin()->IconBrush
```

<a id="sym-46783"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 630 · function

```
SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0702()
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [this]
631 Возвращает WeakRigTreeElement.Pin()->IconColor
```

<a id="sym-46784"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 644 · function

```
SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0802()
```

Лямбда AST · строки 644–653

```
643 Захват лямбды — [this]
645 Если (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin())
647   Если (!Element->Data.IsModule() && !Element->Data.IsControlElement())
649     Возвращает FCoreStyle::GetDefaultFontStyle("Bold", 10)
652 Возвращает FCoreStyle::GetDefaultFontStyle("Regular", 10)
```

<a id="sym-46785"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 655 · function

```
SMultiRigHierarchyItem::GenerateWidgetForColumn::__anon472d162d0902()
```

Лямбда AST · строки 655–666

```
654 Захват лямбды — [this]
656 Если (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin())
658   Объявляет — bool bIsSelected = false;
659   Если (TreeView.IsValid())
661     Записывает в bIsSelected значение TreeView->GetSelectedData().Contains(Element->Data)
663   Возвращает bIsSelected ? FSlateColor(FLinearColor::White) : Element->TextColor
665 Возвращает FSlateColor::UseForeground()
```

<a id="sym-46786"></a>

## SMultiRigHierarchyItem::OnMouseEnter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 672 · function

```
void SMultiRigHierarchyItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 672–678

```
674 Если (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin())
676   Записывает в Element->bIsRowHovered значение true
```

<a id="sym-46787"></a>

## SMultiRigHierarchyItem::OnMouseLeave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 680 · function

```
void SMultiRigHierarchyItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 680–686

```
682 Если (TSharedPtr<FMultiRigTreeElement> Element = WeakRigTreeElement.Pin())
684   Записывает в Element->bIsRowHovered значение false
```

<a id="sym-46788"></a>

## SMultiRigHierarchyTreeView::~SMultiRigHierarchyTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 692 · function

```
SMultiRigHierarchyTreeView::~SMultiRigHierarchyTreeView()
```

Передаёт управление UnregisterPendingRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает UnregisterPendingRefresh()
```

<a id="sym-46789"></a>

## SMultiRigHierarchyTreeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 697 · function

```
void SMultiRigHierarchyTreeView::Construct(const FArguments & InArgs)
```

AST · строки 697–740

```
699 Записывает в Delegates значение InArgs._RigTreeDelegates
701 Объявляет — STreeView<TSharedPtr<FMultiRigTreeElement>>::FArguments SuperArgs;
702 Вызывает SuperArgs.TreeItemsSource(&RootElements)
703 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
704 Вызывает SuperArgs.OnGenerateRow(this, &SMultiRigHierarchyTreeView::MakeTableRowWidget, false)
705 Вызывает SuperArgs.OnGetChildren(this, &SMultiRigHierarchyTreeView::HandleGetChildrenForTree)
706 Вызывает SuperArgs.HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(FName(TEXT("Visibility"))) .DefaultLabel(FText::GetEmpty()) .FixedWidth(30) .HAlignCell(HAlign_Left) .HAlignHeader(HAlign_Left) .VAlignCell(VAlign_Top) + SHeaderRow::Column(FName(TEXT("Name"))) .DefaultLabel(LOCTEXT("ElementName", "Name")) .HAlignCell(HAlign_Fill) .HAlignHeader(HAlign_Fill) )
722 Вызывает SuperArgs.OnSelectionChanged(FOnMultiRigTreeSelectionChanged::CreateRaw(&Delegates, &FMultiRigTreeDelegates::HandleSelectionChanged))
723 Вызывает SuperArgs.OnContextMenuOpening(Delegates.OnContextMenuOpening)
724 Вызывает SuperArgs.OnMouseButtonClick(FOnMouseButtonClick::CreateSP(this, &SMultiRigHierarchyTreeView::HandleMouseClicked))
725 Вызывает SuperArgs.OnMouseButtonDoubleClick(Delegates.OnMouseButtonDoubleClick)
726 Вызывает SuperArgs.OnSetExpansionRecursive(FOnMultiRigTreeSetExpansionRecursive::CreateSP(this, &SMultiRigHierarchyTreeView::SetExpansionRecursive))
727 Вызывает SuperArgs.HighlightParentNodesForSelection(true)
728 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
730 Вызывает SuperArgs.ShouldStackHierarchyHeaders_Lambda([]() -> bool { return UControlRigEditorSettings::Get()->bShowStackedHierarchy; })
733 Вызывает SuperArgs.OnGeneratePinnedRow(this, &SMultiRigHierarchyTreeView::MakeTableRowWidget, true)
734 Вызывает SuperArgs.MaxPinnedItems_Lambda([]() -> int32 { return FMath::Max<int32>(1, UControlRigEditorSettings::Get()->MaxStackSize); })
739 Вызывает STreeView<TSharedPtr<FMultiRigTreeElement>>::Construct(SuperArgs)
```

<a id="sym-46790"></a>

## SMultiRigHierarchyTreeView::Construct::__anon472d162d0a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 730 · function

```
bool SMultiRigHierarchyTreeView::Construct::__anon472d162d0a02()
```

Лямбда AST · строки 730–732

```
730 Захват лямбды — []
731 Возвращает UControlRigEditorSettings::Get()->bShowStackedHierarchy
```

<a id="sym-46791"></a>

## SMultiRigHierarchyTreeView::Construct::__anon472d162d0b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 735 · function

```
int32 SMultiRigHierarchyTreeView::Construct::__anon472d162d0b02()
```

Лямбда AST · строки 735–737

```
734 Захват лямбды — []
736 Возвращает FMath::Max<int32>(1, UControlRigEditorSettings::Get()->MaxStackSize)
```

<a id="sym-46792"></a>

## SMultiRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 742 · function

```
TSharedPtr<FMultiRigTreeElement> SMultiRigHierarchyTreeView::FindElement(const FMultiRigData & InElementData,TSharedPtr<FMultiRigTreeElement> CurrentItem)
```

AST · строки 742–759

```
744 Если (CurrentItem->Data == InElementData)
746   Возвращает CurrentItem
749 Цикл — for (int32 ChildIndex = 0; ChildIndex < CurrentItem->Children.Num(); ++ChildIndex)
751   Объявляет — TSharedPtr<FMultiRigTreeElement> Found = FindElement(InElementData, CurrentItem->Children[ChildIndex]);
752   Если (Found.IsValid())
754     Возвращает Found
758 Возвращает TSharedPtr<FMultiRigTreeElement>()
```

<a id="sym-46793"></a>

## SMultiRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 761 · function

```
bool SMultiRigHierarchyTreeView::AddElement(const FMultiRigData & InData,const FMultiRigData & InParentData)
```

AST · строки 761–839

```
763 Если (ElementMap.Contains(InData))
765   Возвращает false
768 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
770 Объявляет — const FString FilteredString = Settings.FilterText.ToString();
771 Если (FilteredString.IsEmpty() || !InData.IsValid())
773   Объявляет — TSharedPtr<FMultiRigTreeElement> NewItem = MakeShared<FMultiRigTreeElement>(InData, SharedThis(this), ERigTreeFilterResult::Shown);
775   Если (InData.IsValid())
777     Вызывает ElementMap.Add(InData, NewItem)
778     Если (InParentData.IsValid())
780       Вызывает ParentMap.Add(InData, InParentData)
781       Объявляет — TSharedPtr<FMultiRigTreeElement>* FoundItem = ElementMap.Find(InParentData);
782       Вызывает check(FoundItem)
783       Вызывает FoundItem->Get()->Children.Add(NewItem)
785     Иначе
787       Вызывает RootElements.Add(NewItem)
790   Иначе
792     Вызывает RootElements.Add(NewItem)
795 Иначе
797   Объявляет — FString FilteredStringUnderScores = FilteredString.Replace(TEXT(" "), TEXT("_"));
798   Если (InData.GetName().ToString().Contains(FilteredString) || InData.GetName().ToString().Contains(FilteredStringUnderScores))
800     Объявляет — TSharedPtr<FMultiRigTreeElement> NewItem = MakeShared<FMultiRigTreeElement>(InData, SharedThis(this), ERigTreeFilterResult::Shown);
801     Вызывает ElementMap.Add(InData, NewItem)
802     Вызывает RootElements.Add(NewItem)
804     Если (!Settings.bFlattenHierarchyOnFilter && !Settings.bHideParentsOnFilter)
806       Если (const URigHierarchy* Hierarchy = InData.GetHierarchy())
808         Если (InData.IsControlElement())
810           Объявляет — TSharedPtr<FMultiRigTreeElement> ChildItem = NewItem;
811           Объявляет — FRigElementKey ParentKey = Hierarchy->GetFirstParent(InData.GetElementKey());
812           Цикл с условием — while (ParentKey.IsValid())
814             Объявляет — FMultiRigData ParentData(InData.WeakControlRig.Get(), ParentKey);
815             Если (!ElementMap.Contains(ParentData))
817               Объявляет — TSharedPtr<FMultiRigTreeElement> ParentItem = MakeShared<FMultiRigTreeElement>(ParentData, SharedThis(this), ERigTreeFilterResult::ShownDescendant);
818               Вызывает ElementMap.Add(ParentData, ParentItem)
819               Вызывает RootElements.Add(ParentItem)
821               Вызывает ReparentElement(ChildItem->Data, ParentData)
823               Записывает в ChildItem значение ParentItem
824               Записывает в ParentKey значение Hierarchy->GetFirstParent(ParentKey)
826             Иначе
828               Вызывает ReparentElement(ChildItem->Data, ParentData)
829               Выходит из ближайшего цикла или switch — break;
838 Возвращает true
```

<a id="sym-46794"></a>

## SMultiRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 841 · function

```
bool SMultiRigHierarchyTreeView::AddElement(UControlRig * InControlRig,const FRigBaseElement * InElement)
```

AST · строки 841–1093

```
843 Вызывает check(InControlRig)
844 Вызывает check(InElement)
846 Объявляет — FMultiRigData Data(InControlRig, InElement->GetKey());
848 Если (ElementMap.Contains(Data))
850   Возвращает false
853 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
855 Объявляет — auto IsElementShown = [Settings](const FRigBaseElement* InElement) -> bool { switch (InElement->GetType()) { case ERigElementType::Bone: { if (!Settings.bShowBones) { return false; } const FRigBoneElement* BoneElement = CastChecked<FRigBoneElement>(InElement); if (!Settings.bShowImportedBones && BoneElement->BoneType == ERigBoneType::Imported) { return false; } break; } case ERigElementType::Null: { if (!Settings.bShowNulls) { return false; } break; } case ERigElementType::Control: { const FRigControlElement* ControlElement = CastChecked<FRigControlElement>(InElement); if (!Settings.bShowControls || ControlElement->Settings.AnimationType == ERigControlAnimationType::VisualCue) { return false; } if (ControlElement->Settings.AnimationType == ERigControlAnimationType::AnimationChannel) { return false; } break; } case ERigElementType::Physics: { return false; } case ERigElementType::Reference: { if (!Settings.bShowReferences) { return false; } break; } case ERigElementType::Socket: { if (!Settings.bShowSockets) { return false; } break; } case ERigElementType::Connector: { if (!Settings.bShowConnectors) { return false; } break; } case ERigElementType::Curve: { return false; } default: { break; } } return true; };
934 Если (!IsElementShown(InElement))
936   Возвращает false
939 Объявляет — FMultiRigData ParentData;
940 Записывает в ParentData.WeakControlRig значение InControlRig
943 Если (InControlRig->IsModularRig() && Settings.bArrangeByModules)
945   Если (Settings.OutlinerDisplayMode == EMultiRigTreeDisplayMode::SelectedModules)
947     Если (const URigHierarchy* Hierarchy = InControlRig->GetHierarchy())
949       Вызывает ParentData.SetItemName(FMultiRigData::EMultiRigDataType_Module, *Hierarchy->GetModuleName(InElement->GetKey()))
950       Если (!ElementMap.Contains(ParentData))
952         Возвращает false
958 Если (!AddElement(Data, ParentData))
960   Возвращает false
963 Объявляет — UFKControlRig* FKControlRig = Cast<UFKControlRig>(InControlRig);
965 Если (ElementMap.Contains(Data))
967   Если (const URigHierarchy* Hierarchy = InControlRig->GetHierarchy())
969     Если (InControlRig->IsModularRig() && Settings.bArrangeByModules)
971       Вызывает ParentData.SetItemName(FMultiRigData::EMultiRigDataType_Module, *Hierarchy->GetModuleName(InElement->GetKey()))
973       Если (TSharedPtr<FMultiRigTreeElement>* ParentElementPtr = ElementMap.Find(ParentData))
975         Если (Settings.FilterText.IsEmpty() || !Settings.bFlattenHierarchyOnFilter)
977           Если (ReparentElement(Data, ParentData))
981             Объявляет — TSharedPtr<FMultiRigTreeElement> Parent = *ParentElementPtr;
982             Объявляет — int32 InsertIndex = INDEX_NONE;
983             Цикл — for (int32 i=Parent->Children.Num()-2; i >= 0; i--)
985               Если (!Parent->Children[i]->Data.IsModule())
987                 Записывает в InsertIndex значение i
988                 Выходит из ближайшего цикла или switch — break;
991             Если (InsertIndex+1 != Parent->Children.Num() - 1)
993               Объявляет — TSharedPtr<FMultiRigTreeElement> Element = Parent->Children.Last();
994               Вызывает Parent->Children.RemoveAt(Parent->Children.Num() - 1)
995               Вызывает Parent->Children.Insert(Element, InsertIndex+1)
1002     Иначе
1004       Объявляет — FRigElementKey ParentKey = Hierarchy->GetFirstParent(InElement->GetKey());
1005       Если (FKControlRig && ParentKey != URigHierarchy::GetWorldSpaceReferenceKey())
1009         Объявляет — TArray<FRigElementWeight> ParentWeights = Hierarchy->GetParentWeightArray(InElement->GetKey());
1010         Если (ParentWeights.Num() > 0)
1012           Объявляет — TArray<FRigElementKey> ParentKeys = Hierarchy->GetParents(InElement->GetKey());
1013           Вызывает check(ParentKeys.Num() == ParentWeights.Num())
1014           Цикл — for (int32 ParentIndex = 0; ParentIndex < ParentKeys.Num(); ParentIndex++)
1016             Если (ParentWeights[ParentIndex].IsAlmostZero())
1018               Переходит к следующей итерации — continue;
1020             Записывает в ParentKey значение ParentKeys[ParentIndex]
1021             Выходит из ближайшего цикла или switch — break;
1025         Если (const FRigControlElement* ControlElement = Cast<FRigControlElement>(InElement))
1027           Если (ControlElement->Settings.AnimationType == ERigControlAnimationType::AnimationControl && (ParentKey.Type == ERigElementType::Bone || ParentKey.Type == ERigElementType::Curve))
1030             Объявляет — const FRigElementKey& ElementKey = InElement->GetKey();
1031             Объявляет — const FName BoneName = FKControlRig->GetControlTargetName(ElementKey.Name, ParentKey.Type);
1032             Объявляет — const FRigElementKey ParentBoneKey = Hierarchy->GetFirstParent(FRigElementKey(BoneName, ERigElementType::Bone));
1033             Если (ParentBoneKey.IsValid())
1035               Записывает в ParentKey значение FRigElementKey(FKControlRig->GetControlName(ParentBoneKey.Name, ParentKey.Type), ElementKey.Type)
1040       Иначе
1043         Объявляет — const TFunction<FRigElementKey(const FRigBaseElement*)> GetParentInTreeRecursive = [&](const FRigBaseElement* Element) -> FRigElementKey { if (FRigBaseElementParentArray Parents = Hierarchy->GetActiveParents(Element); Parents.Num() > 0) { const FRigBaseElement* ParentElement = Parents[0]; const bool bIsVisibleInOutliner = Algo::AnyOf(ElementMap, [ParentElement, InControlRig](const TTuple<FMultiRigData, TSharedPtr<FMultiRigTreeElement>>& DataToElementPair) { return DataToElementPair.Key.WeakControlRig == InControlRig && DataToElementPair.Key.GetElementKey() == ParentElement->GetKey(); }); if (ParentElement && bIsVisibleInOutliner) { return ParentElement->GetKey(); } else { return GetParentInTreeRecursive(ParentElement); } } return FRigElementKey(); };
1071         Записывает в ParentKey значение GetParentInTreeRecursive(InElement)
1075       Если (ParentKey.IsValid())
1077         Если (const FRigBaseElement* ParentElement = Hierarchy->Find(ParentKey))
1079           Вызывает AddElement(InControlRig,ParentElement)
1081           Объявляет — FMultiRigData NewParentData(InControlRig, ParentKey);
1082           Если (ElementMap.Contains(NewParentData))
1084             Вызывает ReparentElement(Data, NewParentData)
1092 Возвращает true
```

<a id="sym-46795"></a>

## SMultiRigHierarchyTreeView::AddElement::__anon472d162d0c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 856 · function

```
bool SMultiRigHierarchyTreeView::AddElement::__anon472d162d0c02(const FRigBaseElement* InElement)
```

Лямбда AST · строки 856–932

```
855 Захват лямбды — [Settings]
857 Выбор ветви — switch (InElement->GetType())
859   Ветка ERigElementType::Bone
861     Если (!Settings.bShowBones)
863       Возвращает false
866     Объявляет — const FRigBoneElement* BoneElement = CastChecked<FRigBoneElement>(InElement);
867     Если (!Settings.bShowImportedBones && BoneElement->BoneType == ERigBoneType::Imported)
869       Возвращает false
871     Выходит из ближайшего цикла или switch — break;
873   Ветка ERigElementType::Null
875     Если (!Settings.bShowNulls)
877       Возвращает false
879     Выходит из ближайшего цикла или switch — break;
881   Ветка ERigElementType::Control
883     Объявляет — const FRigControlElement* ControlElement = CastChecked<FRigControlElement>(InElement);
884     Если (!Settings.bShowControls || ControlElement->Settings.AnimationType == ERigControlAnimationType::VisualCue)
886       Возвращает false
888     Если (ControlElement->Settings.AnimationType == ERigControlAnimationType::AnimationChannel)
890       Возвращает false
892     Выходит из ближайшего цикла или switch — break;
894   Ветка ERigElementType::Physics
896     Возвращает false
898   Ветка ERigElementType::Reference
900     Если (!Settings.bShowReferences)
902       Возвращает false
904     Выходит из ближайшего цикла или switch — break;
906   Ветка ERigElementType::Socket
908     Если (!Settings.bShowSockets)
910       Возвращает false
912     Выходит из ближайшего цикла или switch — break;
914   Ветка ERigElementType::Connector
916     Если (!Settings.bShowConnectors)
918       Возвращает false
920     Выходит из ближайшего цикла или switch — break;
922   Ветка ERigElementType::Curve
924     Возвращает false
926   Ветка default
928     Выходит из ближайшего цикла или switch — break;
931 Возвращает true
```

<a id="sym-46796"></a>

## SMultiRigHierarchyTreeView::AddElement::__anon472d162d0d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1045 · function

```
FRigElementKey SMultiRigHierarchyTreeView::AddElement::__anon472d162d0d02(const FRigBaseElement* Element)
```

Лямбда AST · строки 1045–1069

```
1044 Захват лямбды — [&]
1046 Если (FRigBaseElementParentArray Parents = Hierarchy->GetActiveParents(Element); Parents.Num() > 0)
1048   Объявляет — const FRigBaseElement* ParentElement = Parents[0];
1049   Объявляет — const bool bIsVisibleInOutliner = Algo::AnyOf(ElementMap, [ParentElement, InControlRig](const TTuple<FMultiRigData, TSharedPtr<FMultiRigTreeElement>>& DataToElementPair) { return DataToElementPair.Key.WeakControlRig == InControlRig && DataToElementPair.Key.GetElementKey() == ParentElement->GetKey(); });
1057   Если (ParentElement && bIsVisibleInOutliner)
1060     Возвращает ParentElement->GetKey()
1062   Иначе
1064     Возвращает GetParentInTreeRecursive(ParentElement)
1068 Возвращает FRigElementKey()
```

<a id="sym-46797"></a>

## SMultiRigHierarchyTreeView::AddElement::__anon472d162d0d02::__anon472d162d0e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1051 · function

```
SMultiRigHierarchyTreeView::AddElement::__anon472d162d0d02::__anon472d162d0e02(const TTuple<FMultiRigData, TSharedPtr<FMultiRigTreeElement>>& DataToElementPair)
```

Лямбда AST · строки 1051–1055

```
1050 Захват лямбды — [ParentElement, InControlRig]
1052 Возвращает DataToElementPair.Key.WeakControlRig == InControlRig && DataToElementPair.Key.GetElementKey() == ParentElement->GetKey()
```

<a id="sym-46798"></a>

## SMultiRigHierarchyTreeView::ReparentElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1096 · function

```
bool SMultiRigHierarchyTreeView::ReparentElement(const FMultiRigData & InData,const FMultiRigData & InParentData)
```

AST · строки 1096–1154

```
1098 Если (!InData.IsValid() || InData == InParentData)
1100   Возвращает false
1103 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
1105 Объявляет — TSharedPtr<FMultiRigTreeElement>* FoundItem = ElementMap.Find(InData);
1106 Если (FoundItem == nullptr)
1108   Возвращает false
1111 Если (!Settings.FilterText.IsEmpty() && Settings.bFlattenHierarchyOnFilter)
1113   Возвращает false
1116 Если (const FMultiRigData* ExistingParentKey = ParentMap.Find(InData))
1118   Если (*ExistingParentKey == InParentData)
1120     Возвращает false
1123   Если (TSharedPtr<FMultiRigTreeElement>* ExistingParent = ElementMap.Find(*ExistingParentKey))
1125     Вызывает (*ExistingParent)->Children.Remove(*FoundItem)
1128   Вызывает ParentMap.Remove(InData)
1130 Иначе
1132   Если (!InParentData.IsValid())
1134     Возвращает false
1137   Вызывает RootElements.Remove(*FoundItem)
1140 Если (InParentData.IsValid())
1142   Вызывает ParentMap.Add(InData, InParentData)
1144   Объявляет — TSharedPtr<FMultiRigTreeElement>* FoundParent = ElementMap.Find(InParentData);
1145   Вызывает check(FoundParent)
1146   Вызывает FoundParent->Get()->Children.Add(*FoundItem)
1148 Иначе
1150   Вызывает RootElements.Add(*FoundItem)
1153 Возвращает true
```

<a id="sym-46799"></a>

## SMultiRigHierarchyTreeView::RemoveElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1156 · function

```
bool SMultiRigHierarchyTreeView::RemoveElement(const FMultiRigData & InData)
```

AST · строки 1156–1169

```
1158 Объявляет — TSharedPtr<FMultiRigTreeElement>* FoundItem = ElementMap.Find(InData);
1159 Если (FoundItem == nullptr)
1161   Возвращает false
1164 Объявляет — FMultiRigData EmptyParent(nullptr, FRigElementKey());
1165 Вызывает ReparentElement(InData, EmptyParent)
1167 Вызывает RootElements.Remove(*FoundItem)
1168 Возвращает ElementMap.Remove(InData) > 0
```

<a id="sym-46800"></a>

## SMultiRigHierarchyTreeView::GetParentElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1171 · function

```
TSharedPtr<FMultiRigTreeElement> SMultiRigHierarchyTreeView::GetParentElement(TSharedPtr<FMultiRigTreeElement> InElement) const
```

AST · строки 1171–1187

```
1173 Если (!InElement.IsValid())
1175   Возвращает nullptr
1178 Если (const FMultiRigData* Parent = ParentMap.Find(InElement->Data))
1180   Если (const TSharedPtr<FMultiRigTreeElement>* ParentElement = ElementMap.Find(*Parent))
1182     Возвращает *ParentElement
1186 Возвращает nullptr
```

<a id="sym-46801"></a>

## SMultiRigHierarchyTreeView::ScrollToElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1189 · function

```
void SMultiRigHierarchyTreeView::ScrollToElement(const FMultiRigData & InElement)
```

AST · строки 1189–1210

```
1191 Если (bRefreshPending)
1193   Записывает в ScrollToElementAfterRefresh значение InElement
1195 Иначе
1197   Если (TSharedPtr<FMultiRigTreeElement>* Element = ElementMap.Find(InElement))
1200     Объявляет — TSharedPtr<FMultiRigTreeElement> Parent = GetParentElement(*Element);
1201     Цикл с условием — while (Parent)
1203       Вызывает SetItemExpansion(Parent, true)
1204       Записывает в Parent значение GetParentElement(Parent)
1207     Вызывает RequestScrollIntoView(*Element)
```

<a id="sym-46802"></a>

## SMultiRigHierarchyTreeView::RequestTreeViewRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1212 · function

```
void SMultiRigHierarchyTreeView::RequestTreeViewRefresh()
```

AST · строки 1212–1230

```
1214 Если (bRefreshPending)
1216   Завершает вызов без значения
1219 Вызывает UnregisterPendingRefresh()
1221 Записывает в bRefreshPending значение true
1223 Записывает в PendingTreeViewRefreshHandle значение RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double, float) { RefreshTreeView(); return EActiveTimerReturnType::Stop; }) )
```

<a id="sym-46803"></a>

## SMultiRigHierarchyTreeView::RequestTreeViewRefresh::__anon472d162d0f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1225 · function

```
SMultiRigHierarchyTreeView::RequestTreeViewRefresh::__anon472d162d0f02(double, float)
```

Лямбда AST · строки 1225–1228

```
1224 Захват лямбды — [this]
1226 Вызывает RefreshTreeView()
1227 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-46804"></a>

## SMultiRigHierarchyTreeView::UnregisterPendingRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1232 · function

```
void SMultiRigHierarchyTreeView::UnregisterPendingRefresh()
```

AST · строки 1232–1242

```
1234 Если (PendingTreeViewRefreshHandle.IsValid())
1236   Если (TSharedPtr<FActiveTimerHandle> ActiveTimerHandle = PendingTreeViewRefreshHandle.Pin())
1238     Вызывает UnRegisterActiveTimer(ActiveTimerHandle.ToSharedRef())
1240   Вызывает PendingTreeViewRefreshHandle.Reset()
```

<a id="sym-46805"></a>

## SMultiRigHierarchyTreeView::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1244 · function

```
void SMultiRigHierarchyTreeView::RefreshTreeView()
```

AST · строки 1244–1589

```
1246 Записывает в bRefreshPending значение false
1249 Объявляет — TMap<FMultiRigData, bool> ExpansionState;
1250 Перебор — for (TPair<FMultiRigData, TSharedPtr<FMultiRigTreeElement>> Pair : ElementMap)
1252   Записывает в ExpansionState.FindOrAdd(Pair.Key) значение IsItemExpanded(Pair.Value)
1256 Вызывает SaveAndClearSparseItemInfos()
1258 Вызывает RootElements.Reset()
1259 Вызывает ElementMap.Reset()
1260 Вызывает ParentMap.Reset()
1263 Объявляет — static FMultiRigData EmptyParentData(nullptr, FRigElementKey());
1265 Объявляет — FControlRigEditMode* EditMode = Delegates.GetEditMode();
1266 Объявляет — const TWeakPtr<ISequencer>& WeakSequencer = EditMode->GetWeakSequencer();
1268 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
1270 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
1272 Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> SelectedControls;
1273 Объявляет — TArray<FRigModuleInstance*> SelectedModules;
1274 Если (Settings.OutlinerDisplayMode != EMultiRigTreeDisplayMode::All)
1276   Вызывает EditMode->GetAllSelectedControls(SelectedControls)
1277   Если (Settings.OutlinerDisplayMode == EMultiRigTreeDisplayMode::SelectedModules)
1280     Вызывает ExpansionState.Reset()
1282     Перебор — for (TTuple<UControlRig*, TArray<FRigElementKey>> RigControls : SelectedControls)
1284       Если (UModularRig* ModularRig = Cast<UModularRig>(RigControls.Key))
1286         Объявляет — URigHierarchy* Hierarchy = RigControls.Key->GetHierarchy();
1287         Перебор — for (FRigElementKey& Control : RigControls.Value)
1290           Если (FRigControlElement* ControlElement = Cast<FRigControlElement>(Hierarchy->Find(Control)))
1292             Объявляет — const ERigControlAnimationType& Type = ControlElement->Settings.AnimationType;
1293             Если (Type == ERigControlAnimationType::AnimationChannel || Type == ERigControlAnimationType::VisualCue)
1295               Переходит к следующей итерации — continue;
1299           Объявляет — FString ModuleName = Hierarchy->GetModuleName(Control);
1300           Если (FRigModuleInstance* Module = ModularRig->FindModule(*ModuleName))
1302             Вызывает SelectedModules.AddUnique(Module)
1310 Объявляет — auto GetAscestorName = [Sequencer](UObject* Object, FString& InOutName) { if (Sequencer && Object) { FGuid Id = Sequencer->FindCachedObjectId(*Object, Sequencer->GetFocusedTemplateID()); if (UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()) { InOutName = MovieScene->GetObjectDisplayName(Id).ToString(); } } };
1322 Перебор — for (const TWeakObjectPtr<UControlRig>& ControlRigPtr : ControlRigs)
1324   Если (UControlRig* ControlRig = ControlRigPtr.Get())
1326     Если (Settings.OutlinerDisplayMode != EMultiRigTreeDisplayMode::All)
1328       Если (!SelectedControls.Contains(ControlRig))
1330         Переходит к следующей итерации — continue;
1334     Если (TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRigPtr->GetObjectBinding())
1336       Объявляет — TArray<FMultiRigData> DataHierarchy;
1337       Объявляет — UObject* ParentObject = ObjectBinding->GetBoundObject();
1338       Цикл с условием — while (ParentObject)
1340         Если (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(ParentObject))
1342           Если (!Component->HasAnyFlags(RF_DefaultSubObject))
1344             Объявляет — FMultiRigData Data;
1346             Объявляет — FString ComponentName = Component->GetName();
1347             Вызывает GetAscestorName(Component, ComponentName)
1349             Вызывает Data.SetItemName(FMultiRigData::EMultiRigDataType_Component, *ComponentName)
1350             Вызывает Data.SetUniqueID(Component->GetUniqueID())
1351             Вызывает DataHierarchy.Add(Data)
1354         Иначе
1354           Если (AActor* Actor = Cast<AActor>(ParentObject))
1356             Объявляет — FMultiRigData Data;
1358             Объявляет — FString ActorName = Actor->GetActorLabel();
1359             Вызывает GetAscestorName(Actor, ActorName)
1361             Вызывает Data.SetItemName(FMultiRigData::EMultiRigDataType_Actor, *ActorName)
1362             Вызывает Data.SetUniqueID(Actor->GetUniqueID())
1363             Вызывает DataHierarchy.Add(Data)
1365         Записывает в ParentObject значение ParentObject->GetOuter()
1368       Объявляет — FMultiRigData* ParentData = &EmptyParentData;
1369       Цикл — for (int32 i=DataHierarchy.Num()-1; i>=0; --i)
1371         Вызывает AddElement(DataHierarchy[i], *ParentData)
1372         Записывает в ParentData значение &DataHierarchy[i]
1375       Объявляет — FMultiRigData CRData;
1376       Записывает в CRData.Type значение FMultiRigData::EMultiRigDataType_ControlRig
1377       Записывает в CRData.WeakControlRig значение ControlRig
1380       Вызывает AddElement(CRData, *ParentData)
1382       Если (ControlRig->IsModularRig() && Settings.bArrangeByModules)
1384         Если (UModularRig* ModularRig = Cast<UModularRig>(ControlRig))
1386           Вызывает ModularRig->ForEachModule([&](FRigModuleInstance* Module) { if (Settings.OutlinerDisplayMode == EMultiRigTreeDisplayMode::SelectedModules) { if (!SelectedModules.Contains(Module)) { return true; } } FMultiRigData ParentData; ParentData.WeakControlRig = ControlRig; if (Settings.bFlattenModules || Module->ParentModuleName.IsNone() || Settings.OutlinerDisplayMode == EMultiRigTreeDisplayMode::SelectedModules) { ParentData = CRData; } else { ParentData.SetItemName(FMultiRigData::EMultiRigDataType_Module, Module->ParentModuleName); } FMultiRigData NewData; NewData.WeakControlRig = ControlRig; NewData.SetItemName(FMultiRigData::EMultiRigDataType_Module, Module->Name); AddElement(NewData, ParentData); return true; })
1417       Если (const URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
1419         Объявляет — constexpr bool bTowardsChildren = true;
1420         Объявляет — constexpr bool bIngoreInactiveRelations = true;
1422         Вызывает Hierarchy->Traverse([&](FRigBaseElement* Element, bool& bContinue) { AddElement(ControlRig, Element); bContinue = true; }, bTowardsChildren, bIngoreInactiveRelations)
1430       Если (ControlRig->IsModularRig() && Settings.bArrangeByModules)
1432         Объявляет — TArray<FMultiRigData> ToRemove;
1433         Перебор — for (const TPair<FMultiRigData, TSharedPtr<FMultiRigTreeElement>>& Pair : ElementMap)
1435           Если (Pair.Key.IsModule() && Pair.Value->Children.IsEmpty())
1437             Вызывает ToRemove.Add(Pair.Key)
1441         Цикл — for (int32 i=0; i<ToRemove.Num(); i++)
1443           Объявляет — FMultiRigData Parent;
1444           Если (FMultiRigData* ParentDataPtr = ParentMap.Find(ToRemove[i]))
1446             Записывает в Parent значение *ParentDataPtr
1449           Вызывает RemoveElement(ToRemove[i])
1452           Если (Parent.IsModule())
1454             Если (TSharedPtr<FMultiRigTreeElement>* ParentElement = ElementMap.Find(Parent))
1456               Если ((*ParentElement)->Children.IsEmpty())
1458                 Вызывает ToRemove.AddUnique(Parent)
1469 Если (ExpansionState.Num() == 0)
1471   Перебор — for (TSharedPtr<FMultiRigTreeElement> RootElement : RootElements)
1473     Вызывает SetExpansionRecursive(RootElement, false, true)
1476 Иначе
1476   Если (ExpansionState.Num() < ElementMap.Num())
1478     Перебор — for (const TPair<FMultiRigData, TSharedPtr<FMultiRigTreeElement>>& Element : ElementMap)
1480       Если (!ExpansionState.Contains(Element.Key))
1482         Вызывает SetItemExpansion(Element.Value, true)
1488 Перебор — for (const auto& Pair : ElementMap)
1490   Вызывает RestoreSparseItemInfos(Pair.Value)
1493 Вызывает RequestTreeRefresh()
1497 Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> RigAndSelection;
1498 Перебор — for (const TWeakObjectPtr<UControlRig>& ControlRigPtr : ControlRigs)
1500   Если (UControlRig* ControlRig = ControlRigPtr.Get())
1502     Если (const URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
1504       Объявляет — TArray<FRigElementKey> Selection = Hierarchy->GetSelectedKeys();
1505       Если (!Selection.IsEmpty())
1507         Вызывает RigAndSelection.Emplace(ControlRig, MoveTemp(Selection))
1513 Объявляет — TGuardValue<bool> Guard(Delegates.bIsChangingRigHierarchy, true);
1514 Вызывает ClearSelection()
1516 Перебор — for (const TPair<UControlRig*, TArray<FRigElementKey>>& RigAndKeys : RigAndSelection)
1518   Объявляет — UControlRig* ControlRig = RigAndKeys.Key;
1521   Объявляет — TSharedPtr<FMultiRigTreeElement> RootElement = nullptr;
1522   Перебор — for (TSharedPtr<FMultiRigTreeElement> Element : RootElements)
1524     Если (!RootElement.IsValid())
1526       Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> Descendants = Element->Children;
1527       Цикл — for (int32 i=0; i<Descendants.Num(); ++i)
1529         Объявляет — TSharedPtr<FMultiRigTreeElement>& Child = Descendants[i];
1530         Если (Child->Data.IsControlRig())
1532           Если (Child->Data.WeakControlRig == ControlRig)
1534             Записывает в RootElement значение Child
1535             Выходит из ближайшего цикла или switch — break;
1538         Иначе
1541           Вызывает Descendants.Append(Child->Children)
1546     Если (RootElement.IsValid())
1548       Выходит из ближайшего цикла или switch — break;
1552   Если (RootElement)
1555     Перебор — for (const FRigElementKey& Key : RigAndKeys.Value)
1557       Объявляет — const FMultiRigData Data(ControlRig, Key);
1558       Объявляет — const TSharedPtr<FMultiRigTreeElement> Found = FindElement(Data, RootElement);
1559       Если (Found.IsValid())
1561         Вызывает SetItemSelection(Found, true, ESelectInfo::OnNavigation)
1565   Иначе
1568     Объявляет — const FString FilteredString = Settings.FilterText.ToString();
1569     Если (!FilteredString.IsEmpty())
1571       Перебор — for (const FRigElementKey& Key : RigAndKeys.Value)
1573         Объявляет — const FMultiRigData Data(ControlRig, Key);
1574         Объявляет — TSharedPtr<FMultiRigTreeElement>* Found = ElementMap.Find(Data);
1575         Если (Found && Found->IsValid())
1577           Вызывает SetItemSelection(*Found, true, ESelectInfo::OnNavigation)
1584 Если (ScrollToElementAfterRefresh.IsValid())
1586   Вызывает ScrollToElement(ScrollToElementAfterRefresh)
1587   Вызывает ScrollToElementAfterRefresh.Reset()
```

<a id="sym-46806"></a>

## SMultiRigHierarchyTreeView::RefreshTreeView::__anon472d162d1002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1311 · function

```
SMultiRigHierarchyTreeView::RefreshTreeView::__anon472d162d1002(UObject* Object, FString& InOutName)
```

Лямбда AST · строки 1311–1320

```
1310 Захват лямбды — [Sequencer]
1312 Если (Sequencer && Object)
1314   Объявляет — FGuid Id = Sequencer->FindCachedObjectId(*Object, Sequencer->GetFocusedTemplateID());
1315   Если (UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene())
1317     Записывает в InOutName значение MovieScene->GetObjectDisplayName(Id).ToString()
```

<a id="sym-46807"></a>

## SMultiRigHierarchyTreeView::RefreshTreeView::__anon472d162d1102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1387 · function

```
SMultiRigHierarchyTreeView::RefreshTreeView::__anon472d162d1102(FRigModuleInstance* Module)
```

Лямбда AST · строки 1387–1412

```
1386 Захват лямбды — [&]
1388 Если (Settings.OutlinerDisplayMode == EMultiRigTreeDisplayMode::SelectedModules)
1390   Если (!SelectedModules.Contains(Module))
1392     Возвращает true
1395 Объявляет — FMultiRigData ParentData;
1396 Записывает в ParentData.WeakControlRig значение ControlRig
1397 Если (Settings.bFlattenModules || Module->ParentModuleName.IsNone() || Settings.OutlinerDisplayMode == EMultiRigTreeDisplayMode::SelectedModules)
1400   Записывает в ParentData значение CRData
1402 Иначе
1404   Вызывает ParentData.SetItemName(FMultiRigData::EMultiRigDataType_Module, Module->ParentModuleName)
1407 Объявляет — FMultiRigData NewData;
1408 Записывает в NewData.WeakControlRig значение ControlRig
1409 Вызывает NewData.SetItemName(FMultiRigData::EMultiRigDataType_Module, Module->Name)
1410 Вызывает AddElement(NewData, ParentData)
1411 Возвращает true
```

<a id="sym-46808"></a>

## SMultiRigHierarchyTreeView::RefreshTreeView::__anon472d162d1202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1423 · function

```
SMultiRigHierarchyTreeView::RefreshTreeView::__anon472d162d1202(FRigBaseElement* Element, bool& bContinue)
```

Лямбда AST · строки 1423–1426

```
1422 Захват лямбды — [&]
1424 Вызывает AddElement(ControlRig, Element)
1425 Записывает в bContinue значение true
```

<a id="sym-46809"></a>

## SMultiRigHierarchyTreeView::SetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1591 · function

```
void SMultiRigHierarchyTreeView::SetExpansionRecursive(TSharedPtr<FMultiRigTreeElement> InElement,bool bShouldBeExpanded)
```

Передаёт управление SetExpansionRecursive с аргументами InElement, false, bShouldBeExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 1591–1594

```
1593 Вызывает SetExpansionRecursive(InElement, false, bShouldBeExpanded)
```

<a id="sym-46810"></a>

## SMultiRigHierarchyTreeView::SetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1596 · function

```
void SMultiRigHierarchyTreeView::SetExpansionRecursive(TSharedPtr<FMultiRigTreeElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

AST · строки 1596–1618

```
1599 Вызывает SetItemExpansion(InElement, bShouldBeExpanded)
1601 Если (bTowardsParent)
1603   Если (const FMultiRigData* ParentKey = ParentMap.Find(InElement->Data))
1605     Если (TSharedPtr<FMultiRigTreeElement>* ParentItem = ElementMap.Find(*ParentKey))
1607       Вызывает SetExpansionRecursive(*ParentItem, bTowardsParent, bShouldBeExpanded)
1611 Иначе
1613   Цикл — for (int32 ChildIndex = 0; ChildIndex < InElement->Children.Num(); ++ChildIndex)
1615     Вызывает SetExpansionRecursive(InElement->Children[ChildIndex], bTowardsParent, bShouldBeExpanded)
```

<a id="sym-46811"></a>

## SMultiRigHierarchyTreeView::MakeTableRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1620 · function

```
TSharedRef<ITableRow> SMultiRigHierarchyTreeView::MakeTableRowWidget(TSharedPtr<FMultiRigTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bPinned)
```

AST · строки 1620–1625

```
1623 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
1624 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this), Settings, bPinned)
```

<a id="sym-46812"></a>

## SMultiRigHierarchyTreeView::HandleGetChildrenForTree

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1627 · function

```
void SMultiRigHierarchyTreeView::HandleGetChildrenForTree(TSharedPtr<FMultiRigTreeElement> InItem,TArray<TSharedPtr<FMultiRigTreeElement>> & OutChildren)
```

AST · строки 1627–1631

```
1630 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-46813"></a>

## SMultiRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1633 · function

```
TSharedPtr<FMultiRigTreeElement> SMultiRigHierarchyTreeView::FindElement(const FMultiRigData & InData)
```

AST · строки 1633–1640

```
1635 Если (TSharedPtr<FMultiRigTreeElement>* Element = ElementMap.Find(InData))
1637   Возвращает *Element
1639 Возвращает nullptr
```

<a id="sym-46814"></a>

## SMultiRigHierarchyTreeView::HandleMouseClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1642 · function

```
void SMultiRigHierarchyTreeView::HandleMouseClicked(TSharedPtr<FMultiRigTreeElement> InElement)
```

AST · строки 1642–1650

```
1646 Если (FSlateApplication::Get().GetModifierKeys().IsAltDown())
1648   Вызывает Delegates.HandleSelectionChanged(InElement, ESelectInfo::Type::OnMouseClick)
```

<a id="sym-46815"></a>

## SMultiRigHierarchyTreeView::GetSelectedData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1652 · function

```
TArray<FMultiRigData> SMultiRigHierarchyTreeView::GetSelectedData() const
```

AST · строки 1652–1664

```
1654 Объявляет — TArray<FMultiRigData> Keys;
1655 Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> SelectedElements = GetSelectedItems();
1656 Перебор — for (const TSharedPtr<FMultiRigTreeElement>& SelectedElement : SelectedElements)
1658   Если (SelectedElement)
1660     Вызывает Keys.Add(SelectedElement->Data)
1663 Возвращает Keys
```

<a id="sym-46816"></a>

## SMultiRigHierarchyTreeView::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1666 · function

```
TArray<URigHierarchy * > SMultiRigHierarchyTreeView::GetHierarchy() const
```

AST · строки 1666–1677

```
1668 Объявляет — TArray<URigHierarchy*> RigHierarchy;
1669 Перебор — for (const TWeakObjectPtr<UControlRig>& ControlRig : ControlRigs)
1671   Если (ControlRig.IsValid())
1673     Вызывает RigHierarchy.Add(ControlRig.Get()->GetHierarchy())
1676 Возвращает RigHierarchy
```

<a id="sym-46817"></a>

## SMultiRigHierarchyTreeView::SetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1679 · function

```
void SMultiRigHierarchyTreeView::SetControlRigs(const TArrayView<TWeakObjectPtr<UControlRig>> & InControlRigs)
```

AST · строки 1679–1691

```
1681 Вызывает ControlRigs.SetNum(0)
1682 Перебор — for (TWeakObjectPtr<UControlRig>& ControlRig : InControlRigs)
1684   Если (ControlRig.IsValid())
1686     Вызывает ControlRigs.AddUnique(ControlRig)
1690 Вызывает RequestTreeViewRefresh()
```

<a id="sym-46818"></a>

## SSearchableMultiRigHierarchyTreeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1697 · function

```
void SSearchableMultiRigHierarchyTreeView::Construct(const FArguments & InArgs)
```

AST · строки 1697–1761

```
1699 Объявляет — FMultiRigTreeDelegates TreeDelegates = InArgs._RigTreeDelegates;
1700 Записывает в SuperGetRigTreeDisplaySettings значение TreeDelegates.OnGetDisplaySettings
1701 Записывает в GetEditMode значение TreeDelegates.OnGetEditMode
1703 Записывает в CommandList значение MakeShared<FUICommandList>()
1704 Вызывает BindCommands()
1706 Вызывает TreeDelegates.OnGetDisplaySettings.BindSP(this, &SSearchableMultiRigHierarchyTreeView::GetDisplaySettings)
1707 Вызывает GetMutableDefault<UControlRigEditorSettings>()->OnSettingChanged().AddSP(this, &SSearchableMultiRigHierarchyTreeView::OnSettingChanged)
1709 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 0.0f) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButtonWithIcon")) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText(LOCTEXT("OptionsToolTip", "Open the Options Menu .")) .OnGetMenuContent(this, &SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() [ SNew(SSearchBox) .InitialText(InArgs._InitialFilterText) .OnTextChanged(this, &SSearchableMultiRigHierarchyTreeView::OnFilterTextChanged) ] ] + SVerticalBox::Slot() .FillHeight(1.f) .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(TreeView, SMultiRigHierarchyTreeView) .RigTreeDelegates(TreeDelegates) ] ] ]
```

<a id="sym-46819"></a>

## SSearchableMultiRigHierarchyTreeView::GetDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1763 · function

```
const FRigHierarchyTreeDisplaySettings & SSearchableMultiRigHierarchyTreeView::GetDisplaySettings()
```

Границы Ctags · строки 1763–1776

```
1765 Если (SuperGetRigTreeDisplaySettings.IsBound())
1767   Записывает в Settings значение SuperGetRigTreeDisplaySettings.Execute()
1769 Записывает в Settings.FilterText значение FilterText
1770 Записывает в Settings.bArrangeByModules значение UControlRigEditorSettings::Get()->bArrangeByModules
1771 Записывает в Settings.bFlattenModules значение UControlRigEditorSettings::Get()->bFlattenModules
1772 Записывает в Settings.bFocusOnSelection значение UControlRigEditorSettings::Get()->bFocusOnSelection
1773 Записывает в Settings.NameDisplayMode значение UControlRigEditorSettings::Get()->ElementNameDisplayMode
1774 Записывает в Settings.OutlinerDisplayMode значение UControlRigEditorSettings::Get()->OutlinerMultiRigDisplayMode
1775 Возвращает Settings
```

<a id="sym-46820"></a>

## SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1778 · function

```
TSharedRef<SWidget> SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu()
```

AST · строки 1778–1879

```
1781 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
1783 Вызывает MenuBuilder.BeginSection("FilterOptions", LOCTEXT("FilterOptions", "Filter Options"))
1785 Объявляет — const FControlRigHierarchyCommands& Actions = FControlRigHierarchyCommands::Get();
1786 Объявляет — const FControlRigEditModeCommands& EditModeActions = FControlRigEditModeCommands::Get();
1787 Вызывает MenuBuilder.AddMenuEntry(Actions.ArrangeByModules)
1788 Вызывает MenuBuilder.AddMenuEntry(Actions.FlattenModules)
1790 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SEnumComboBox, StaticEnum<EMultiRigTreeDisplayMode>()) .CurrentValue_Lambda([this]() -> int32 { return static_cast<int32>(GetMultiRigMode()); }) .OnEnumSelectionChanged_Lambda([this](int32 InEnumValue, ESelectInfo::Type) { SetMultiRigMode(static_cast<EMultiRigTreeDisplayMode>(InEnumValue)); }) ] , LOCTEXT("MultiRigMode", "MultiRig Display Mode") )
1811 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0) [ SNew(SEnumComboBox, StaticEnum<EElementNameDisplayMode>()) .CurrentValue_Lambda([this]() -> int32 { return static_cast<int32>(GetElementNameDisplayMode()); }) .OnEnumSelectionChanged_Lambda([this](int32 InEnumValue, ESelectInfo::Type) { SetElementNameDisplayMode(static_cast<EElementNameDisplayMode>(InEnumValue)); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 0, 0) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SOverrideStatusWidget) .Status_Lambda([this]() -> EOverrideWidgetStatus::Type { return GetElementNameDisplayMode() == EElementNameDisplayMode::AssetDefault ? EOverrideWidgetStatus::None : EOverrideWidgetStatus::ChangedHere; }) .MenuContent_Lambda([this]() -> TSharedRef<SWidget> { if(GetElementNameDisplayMode() != EElementNameDisplayMode::AssetDefault) { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.AddMenuEntry( LOCTEXT("RemoveOverride", "Remove Override"), LOCTEXT("RemoveElementNameOverrideTooltip", "Removes the override from the element name mode and uses the AssetDefault option."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { SetElementNameDisplayMode(EElementNameDisplayMode::AssetDefault); }) ) ); return MenuBuilder.MakeWidget(); } return SNullWidget::NullWidget; }) ] ] , LOCTEXT("ElementNameDisplayMode", "Name Mode") )
1873 Вызывает MenuBuilder.AddMenuEntry(Actions.FocusOnSelection)
1874 Вызывает MenuBuilder.AddMenuEntry(EditModeActions.ToggleModuleManipulators)
1876 Вызывает MenuBuilder.EndSection()
1878 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-46821"></a>

## SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1799 · function

```
int32 SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1302()
```

Лямбда AST · строки 1799–1801

```
1798 Захват лямбды — [this]
1800 Возвращает static_cast<int32>(GetMultiRigMode())
```

<a id="sym-46822"></a>

## SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1803 · function

```
SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1402(int32 InEnumValue, ESelectInfo::Type)
```

Лямбда AST · строки 1803–1805

```
1802 Захват лямбды — [this]
1804 Вызывает SetMultiRigMode(static_cast<EMultiRigTreeDisplayMode>(InEnumValue))
```

<a id="sym-46823"></a>

## SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1826 · function

```
int32 SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1502()
```

Лямбда AST · строки 1826–1828

```
1825 Захват лямбды — [this]
1827 Возвращает static_cast<int32>(GetElementNameDisplayMode())
```

<a id="sym-46824"></a>

## SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1830 · function

```
SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1602(int32 InEnumValue, ESelectInfo::Type)
```

Лямбда AST · строки 1830–1832

```
1829 Захват лямбды — [this]
1831 Вызывает SetElementNameDisplayMode(static_cast<EElementNameDisplayMode>(InEnumValue))
```

<a id="sym-46825"></a>

## SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1843 · function

```
EOverrideWidgetStatus::Type SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1702()
```

Лямбда AST · строки 1843–1846

```
1842 Захват лямбды — [this]
1844 Возвращает GetElementNameDisplayMode() == EElementNameDisplayMode::AssetDefault ? EOverrideWidgetStatus::None : EOverrideWidgetStatus::ChangedHere
```

<a id="sym-46826"></a>

## SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1848 · function

```
TSharedRef<SWidget> SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1802()
```

Лямбда AST · строки 1848–1866

```
1847 Захват лямбды — [this]
1849 Если (GetElementNameDisplayMode() != EElementNameDisplayMode::AssetDefault)
1851   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1852   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveOverride", "Remove Override"), LOCTEXT("RemoveElementNameOverrideTooltip", "Removes the override from the element name mode and uses the AssetDefault option."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { SetElementNameDisplayMode(EElementNameDisplayMode::AssetDefault); }) ) )
1863   Возвращает MenuBuilder.MakeWidget()
1865 Возвращает SNullWidget::NullWidget
```

<a id="sym-46827"></a>

## SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1802::__anon472d162d1902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1858 · function

```
SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu::__anon472d162d1802::__anon472d162d1902()
```

Лямбда AST · строки 1858–1860

```
1857 Захват лямбды — [this]
1859 Вызывает SetElementNameDisplayMode(EElementNameDisplayMode::AssetDefault)
```

<a id="sym-46828"></a>

## SSearchableMultiRigHierarchyTreeView::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1881 · function

```
void SSearchableMultiRigHierarchyTreeView::BindCommands()
```

AST · строки 1881–1907

```
1883 Объявляет — const FControlRigHierarchyCommands& Commands = FControlRigHierarchyCommands::Get();
1885 Вызывает CommandList->MapAction( Commands.ArrangeByModules, FExecuteAction::CreateSP(this, &SSearchableMultiRigHierarchyTreeView::ToggleArrangeByModules), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SSearchableMultiRigHierarchyTreeView::IsArrangedByModules))
1891 Вызывает CommandList->MapAction( Commands.FlattenModules, FExecuteAction::CreateSP(this, &SSearchableMultiRigHierarchyTreeView::ToggleFlattenModules), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SSearchableMultiRigHierarchyTreeView::IsShowingFlatModules))
1897 Вызывает CommandList->MapAction( Commands.FocusOnSelection, FExecuteAction::CreateSP(this, &SSearchableMultiRigHierarchyTreeView::ToggleFocusOnSelection), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SSearchableMultiRigHierarchyTreeView::IsFocusingOnSelection))
1903 Вызывает CommandList->MapAction( FControlRigEditModeCommands::Get().ToggleModuleManipulators, FExecuteAction::CreateSP(this, &SSearchableMultiRigHierarchyTreeView::ToggleModuleManipulators), FCanExecuteAction::CreateSP(this, &SSearchableMultiRigHierarchyTreeView::CanToggleModuleManipulators))
```

<a id="sym-46829"></a>

## SSearchableMultiRigHierarchyTreeView::OnSettingChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1909 · function

```
void SSearchableMultiRigHierarchyTreeView::OnSettingChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление TreeView->RequestTreeViewRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1909–1912

```
1911 Вызывает TreeView->RequestTreeViewRefresh()
```

<a id="sym-46830"></a>

## SSearchableMultiRigHierarchyTreeView::IsArrangedByModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1914 · function

```
bool SSearchableMultiRigHierarchyTreeView::IsArrangedByModules() const
```

AST · строки 1914–1917

```
1916 Возвращает UControlRigEditorSettings::Get()->bArrangeByModules
```

<a id="sym-46831"></a>

## SSearchableMultiRigHierarchyTreeView::ToggleArrangeByModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1919 · function

```
void SSearchableMultiRigHierarchyTreeView::ToggleArrangeByModules()
```

AST · строки 1919–1930

```
1921 Объявляет — UControlRigEditorSettings* EditorSettings = UControlRigEditorSettings::Get();
1922 Записывает в EditorSettings->bArrangeByModules значение !EditorSettings->bArrangeByModules
1924 Если (FProperty* Property = UControlRigEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UControlRigEditorSettings, bArrangeByModules)))
1926   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
1927   Вызывает EditorSettings->PostEditChangeProperty(PropertyChangedEvent)
1929 Вызывает TreeView->RequestTreeViewRefresh()
```

<a id="sym-46832"></a>

## SSearchableMultiRigHierarchyTreeView::IsShowingFlatModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1932 · function

```
bool SSearchableMultiRigHierarchyTreeView::IsShowingFlatModules() const
```

AST · строки 1932–1935

```
1934 Возвращает UControlRigEditorSettings::Get()->bFlattenModules
```

<a id="sym-46833"></a>

## SSearchableMultiRigHierarchyTreeView::ToggleFlattenModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1937 · function

```
void SSearchableMultiRigHierarchyTreeView::ToggleFlattenModules()
```

AST · строки 1937–1948

```
1939 Объявляет — UControlRigEditorSettings* EditorSettings = UControlRigEditorSettings::Get();
1940 Записывает в EditorSettings->bFlattenModules значение !EditorSettings->bFlattenModules
1942 Если (FProperty* Property = UControlRigEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UControlRigEditorSettings, bFlattenModules)))
1944   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
1945   Вызывает EditorSettings->PostEditChangeProperty(PropertyChangedEvent)
1947 Вызывает TreeView->RequestTreeViewRefresh()
```

<a id="sym-46834"></a>

## SSearchableMultiRigHierarchyTreeView::GetElementNameDisplayMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1950 · function

```
EElementNameDisplayMode SSearchableMultiRigHierarchyTreeView::GetElementNameDisplayMode() const
```

AST · строки 1950–1954

```
1952 Объявляет — UControlRigEditorSettings* EditorSettings = UControlRigEditorSettings::Get();
1953 Возвращает EditorSettings->ElementNameDisplayMode
```

<a id="sym-46835"></a>

## SSearchableMultiRigHierarchyTreeView::SetElementNameDisplayMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1956 · function

```
void SSearchableMultiRigHierarchyTreeView::SetElementNameDisplayMode(EElementNameDisplayMode InElementNameDisplayMode)
```

AST · строки 1956–1967

```
1958 Объявляет — UControlRigEditorSettings* EditorSettings = UControlRigEditorSettings::Get();
1959 Записывает в EditorSettings->ElementNameDisplayMode значение InElementNameDisplayMode
1961 Если (FProperty* Property = UControlRigEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UControlRigEditorSettings, ElementNameDisplayMode)))
1963   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
1964   Вызывает EditorSettings->PostEditChangeProperty(PropertyChangedEvent)
1966 Вызывает TreeView->RequestTreeViewRefresh()
```

<a id="sym-46836"></a>

## SSearchableMultiRigHierarchyTreeView::ToggleModuleManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1969 · function

```
void SSearchableMultiRigHierarchyTreeView::ToggleModuleManipulators()
```

AST · строки 1969–1975

```
1971 Если (FControlRigEditMode* EditMode = GetEditMode.Execute())
1973   Вызывает EditMode->ToggleModuleManipulators()
```

<a id="sym-46837"></a>

## SSearchableMultiRigHierarchyTreeView::CanToggleModuleManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1977 · function

```
bool SSearchableMultiRigHierarchyTreeView::CanToggleModuleManipulators() const
```

AST · строки 1977–1989

```
1979 Объявляет — const TArray<FMultiRigData> Selection = TreeView->GetSelectedData();
1980 Перебор — for (const FMultiRigData& Data : Selection)
1982   Объявляет — const UControlRig* ControlRig = Data.WeakControlRig.Get();
1983   Если (ControlRig && ControlRig->IsModularRig())
1985     Возвращает true
1988 Возвращает false
```

<a id="sym-46838"></a>

## SSearchableMultiRigHierarchyTreeView::IsFocusingOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1991 · function

```
bool SSearchableMultiRigHierarchyTreeView::IsFocusingOnSelection() const
```

AST · строки 1991–1994

```
1993 Возвращает UControlRigEditorSettings::Get()->bFocusOnSelection
```

<a id="sym-46839"></a>

## SSearchableMultiRigHierarchyTreeView::ToggleFocusOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 1996 · function

```
void SSearchableMultiRigHierarchyTreeView::ToggleFocusOnSelection()
```

AST · строки 1996–2006

```
1998 Объявляет — UControlRigEditorSettings* EditorSettings = UControlRigEditorSettings::Get();
1999 Записывает в EditorSettings->bFocusOnSelection значение !EditorSettings->bFocusOnSelection
2001 Если (FProperty* Property = UControlRigEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UControlRigEditorSettings, bFocusOnSelection)))
2003   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
2004   Вызывает EditorSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-46840"></a>

## SSearchableMultiRigHierarchyTreeView::SetMultiRigMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2008 · function

```
void SSearchableMultiRigHierarchyTreeView::SetMultiRigMode(const EMultiRigTreeDisplayMode InMode)
```

AST · строки 2008–2020

```
2010 Объявляет — UControlRigEditorSettings* EditorSettings = UControlRigEditorSettings::Get();
2011 Записывает в EditorSettings->OutlinerMultiRigDisplayMode значение InMode
2013 Если (FProperty* Property = UControlRigEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UControlRigEditorSettings, bFocusOnSelection)))
2015   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
2016   Вызывает EditorSettings->PostEditChangeProperty(PropertyChangedEvent)
2019 Вызывает GetTreeView()->RequestTreeViewRefresh()
```

<a id="sym-46841"></a>

## SSearchableMultiRigHierarchyTreeView::IsMultiRigMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2022 · function

```
bool SSearchableMultiRigHierarchyTreeView::IsMultiRigMode(const EMultiRigTreeDisplayMode InMode)
```

AST · строки 2022–2025

```
2024 Возвращает UControlRigEditorSettings::Get()->OutlinerMultiRigDisplayMode == InMode
```

<a id="sym-46842"></a>

## SSearchableMultiRigHierarchyTreeView::GetMultiRigMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2027 · function

```
EMultiRigTreeDisplayMode SSearchableMultiRigHierarchyTreeView::GetMultiRigMode()
```

AST · строки 2027–2030

```
2029 Возвращает UControlRigEditorSettings::Get()->OutlinerMultiRigDisplayMode
```

<a id="sym-46843"></a>

## SSearchableMultiRigHierarchyTreeView::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2032 · function

```
void SSearchableMultiRigHierarchyTreeView::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 2032–2036

```
2034 Записывает в FilterText значение SearchText
2035 Вызывает GetTreeView()->RequestTreeViewRefresh()
```

<a id="sym-46844"></a>

## SControlRigOutliner::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2042 · function

```
void SControlRigOutliner::Construct(const FArguments & InArgs,FControlRigEditMode & InEditMode)
```

AST · строки 2042–2082

```
2044 Записывает в bIsChangingRigHierarchy значение false
2046 Записывает в DisplaySettings.bShowBones значение false
2047 Записывает в DisplaySettings.bShowControls значение true
2048 Записывает в DisplaySettings.bShowNulls значение false
2049 Записывает в DisplaySettings.bShowReferences значение false
2050 Записывает в DisplaySettings.bShowSockets значение false
2051 Записывает в DisplaySettings.bShowComponents значение false
2052 Записывает в DisplaySettings.bHideParentsOnFilter значение true
2053 Записывает в DisplaySettings.bFlattenHierarchyOnFilter значение true
2054 Записывает в DisplaySettings.bShowConnectors значение false
2055 Записывает в DisplaySettings.bArrangeByModules значение true
2056 Записывает в DisplaySettings.bFlattenModules значение false
2057 Записывает в DisplaySettings.bFocusOnSelection значение true
2058 Записывает в DisplaySettings.NameDisplayMode значение EElementNameDisplayMode::AssetDefault
2059 Записывает в DisplaySettings.OutlinerDisplayMode значение EMultiRigTreeDisplayMode::All
2061 Объявляет — FMultiRigTreeDelegates RigTreeDelegates;
2062 Записывает в RigTreeDelegates.OnGetDisplaySettings значение FOnGetRigTreeDisplaySettings::CreateSP(this, &SControlRigOutliner::GetDisplaySettings)
2063 Записывает в RigTreeDelegates.OnSelectionChanged значение FOnMultiRigTreeSelectionChanged::CreateSP(this, &SControlRigOutliner::HandleSelectionChanged)
2064 Записывает в RigTreeDelegates.OnGetEditMode значение FOnMultiRigTreeGetEditMode::CreateSP(this, &SControlRigOutliner::GetEditMode)
2066 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(HierarchyTreeView, SSearchableMultiRigHierarchyTreeView) .RigTreeDelegates(RigTreeDelegates) ] ]
2076 Вызывает SetEditMode(InEditMode)
2078 Если (TSharedPtr<ISequencer> Sequencer = InEditMode.GetWeakSequencer().Pin())
2080   Вызывает Sequencer->OnMovieSceneDataChanged().AddSP(this, &SControlRigOutliner::OnSequencerTreeViewChanged)
```

<a id="sym-46845"></a>

## SControlRigOutliner::OnObjectsReplaced

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2084 · function

```
void SControlRigOutliner::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 2084–2103

```
2087 Объявляет — bool bNewControlRig = false;
2088 Перебор — for (const TPair<UObject*, UObject*>& Pair : OldToNewInstanceMap)
2090   Если (Pair.Key && Pair.Value)
2092     Если (Pair.Key->IsA<UControlRig>() && Pair.Value->IsA<UControlRig>())
2094       Записывает в bNewControlRig значение false
2095       Выходит из ближайшего цикла или switch — break;
2099 Если (bNewControlRig)
2101   Вызывает HierarchyTreeView->GetTreeView()->RequestTreeViewRefresh()
```

<a id="sym-46846"></a>

## SControlRigOutliner::OnSequencerTreeViewChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2105 · function

```
void SControlRigOutliner::OnSequencerTreeViewChanged(EMovieSceneDataChangeType MovieSceneDataChange)
```

AST · строки 2105–2113

```
2107 Если (MovieSceneDataChange == EMovieSceneDataChangeType::MovieSceneStructureItemAdded || MovieSceneDataChange == EMovieSceneDataChangeType::MovieSceneStructureItemRemoved || MovieSceneDataChange == EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
2111   Вызывает HierarchyTreeView->GetTreeView()->RequestTreeViewRefresh()
```

<a id="sym-46847"></a>

## SControlRigOutliner::SControlRigOutliner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2115 · function

```
SControlRigOutliner::SControlRigOutliner()
```

Передаёт управление FCoreUObjectDelegates::OnObjectsReplaced.AddRaw с аргументами this, &SControlRigOutliner::OnObjectsReplaced. Сам вызов записан как отдельная инструкция.

AST · строки 2115–2118

```
2117 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &SControlRigOutliner::OnObjectsReplaced)
```

<a id="sym-46848"></a>

## SControlRigOutliner::~SControlRigOutliner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2120 · function

```
SControlRigOutliner::~SControlRigOutliner()
```

AST · строки 2120–2141

```
2122 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
2123 Перебор — for(TWeakObjectPtr<UControlRig>& ControlRig: BoundControlRigs)
2125   Если (ControlRig.IsValid())
2127     Вызывает ControlRig.Get()->ControlRigBound().RemoveAll(this)
2128     Вызывает ControlRig.Get()->OnPostConstruction_AnyThread().RemoveAll(this)
2129     Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig.Get()->GetObjectBinding();
2130     Если (Binding)
2132       Вызывает Binding->OnControlRigBind().RemoveAll(this)
2134     Если (URigHierarchy* Hierarchy = ControlRig.Get()->GetHierarchy())
2136       Вызывает Hierarchy->OnModified().RemoveAll(this)
2140 Вызывает BoundControlRigs.SetNum(0)
```

<a id="sym-46849"></a>

## SControlRigOutliner::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2143 · function

```
void SControlRigOutliner::HandleControlSelected(UControlRig * Subject,FRigControlElement * ControlElement,bool bSelected)
```

AST · строки 2143–2207

```
2145 Вызывает FControlRigBaseDockableView::HandleControlSelected(Subject, ControlElement, bSelected)
2147 Если (ControlElement->IsAnimationChannel())
2150   Завершает вызов без значения
2153 Если (bIsChangingRigHierarchy)
2156   Завершает вызов без значения
2158 Объявляет — const EMultiRigTreeDisplayMode Mode = HierarchyTreeView->GetDisplaySettings().OutlinerDisplayMode;
2159 Если (Mode != EMultiRigTreeDisplayMode::All)
2161   Если (!bSelected)
2163     Вызывает HierarchyTreeView->GetTreeView()->RequestTreeViewRefresh()
2164     Завершает вызов без значения
2167   Объявляет — FMultiRigData RigData;
2168   Записывает в RigData.WeakControlRig значение Subject
2169   Записывает в RigData.Type значение FMultiRigData::EMultiRigDataType_ControlRig
2170   Объявляет — TSharedPtr<FMultiRigTreeElement> Element = HierarchyTreeView->GetTreeView()->FindElement(RigData);
2171   Если (!Element.IsValid())
2173     Вызывает HierarchyTreeView->GetTreeView()->RequestTreeViewRefresh()
2175   Иначе
2175     Если (Mode == EMultiRigTreeDisplayMode::SelectedModules)
2177       Если (UModularRig* ModularRig = Cast<UModularRig>(Subject))
2179         Объявляет — FMultiRigData ModuleData;
2180         Записывает в ModuleData.WeakControlRig значение Subject
2181         Вызывает ModuleData.SetItemName(FMultiRigData::EMultiRigDataType_Module, *ModularRig->GetHierarchy()->GetModuleName(ControlElement->GetKey()))
2182         Объявляет — TSharedPtr<FMultiRigTreeElement> ModuleElement = HierarchyTreeView->GetTreeView()->FindElement(ModuleData);
2183         Если (!ModuleElement.IsValid())
2185           Вызывает HierarchyTreeView->GetTreeView()->RequestTreeViewRefresh()
2191 Объявляет — const FRigElementKey Key = ControlElement->GetKey();
2192 Объявляет — FMultiRigData Data(Subject, Key);
2194 Объявляет — bool bScrollToElement = UControlRigEditorSettings::Get()->bFocusOnSelection;
2196 Объявляет — TSharedPtr<FMultiRigTreeElement> Found = HierarchyTreeView->GetTreeView()->FindElement(Data);
2197 Если (Found.IsValid())
2199   Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2200   Вызывает HierarchyTreeView->GetTreeView()->SetItemSelection(Found, bSelected, ESelectInfo::Direct)
2203 Если (bSelected && bScrollToElement)
2205   Вызывает HierarchyTreeView->GetTreeView()->ScrollToElement(Data)
```

<a id="sym-46850"></a>

## SControlRigOutliner::HandleRigVisibilityChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2209 · function

```
void SControlRigOutliner::HandleRigVisibilityChanged(TArray<UControlRig * > InControlRigs)
```

AST · строки 2209–2229

```
2211 Вызывает FControlRigBaseDockableView::HandleRigVisibilityChanged(InControlRigs)
2214 Объявляет — TArray<FMultiRigData> Selected = HierarchyTreeView->GetTreeView()->GetSelectedData();
2216 Перебор — for (const FMultiRigData& Data : Selected)
2218   Если (Data.IsModule())
2220     Если (FRigModuleInstance* Module = Data.GetModuleInstance())
2222       Если (!InControlRigs.Contains(Module->GetRig()))
2224         Вызывает Module->GetRig()->ToggleControlsVisible()
```

<a id="sym-46851"></a>

## SControlRigOutliner::HandleHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2231 · function

```
void SControlRigOutliner::HandleHierarchyModified(ERigHierarchyNotification InNotification,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 2231–2262

```
2234 Если (InHierarchy == nullptr)
2236   Завершает вызов без значения
2239 Объявляет — UControlRig* ControlRig = InHierarchy->GetTypedOuter<UControlRig>();
2240 Если (ControlRig == nullptr)
2242   Завершает вызов без значения
2245 Если (InNotification == ERigHierarchyNotification::ControlSettingChanged)
2247   Если (const FRigControlElement* ControlElement = Cast<FRigControlElement>(InSubject.Element))
2249     Объявляет — const FRigElementKey Key = ControlElement->GetKey();
2250     Объявляет — const FMultiRigData Data(ControlRig, Key);
2252     Цикл — for (int32 RootIndex = 0; RootIndex < HierarchyTreeView->GetTreeView()->GetRootElements().Num(); ++RootIndex)
2254       Объявляет — TSharedPtr<FMultiRigTreeElement> Found = HierarchyTreeView->GetTreeView()->FindElement(Data, HierarchyTreeView->GetTreeView()->GetRootElements()[RootIndex]);
2255       Если (Found.IsValid())
2257         Вызывает Found->RefreshDisplaySettings(InHierarchy, GetDisplaySettings())
```

<a id="sym-46852"></a>

## SControlRigOutliner::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2264 · function

```
void SControlRigOutliner::HandleSelectionChanged(TSharedPtr<FMultiRigTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 2264–2426

```
2266 Если (bIsChangingRigHierarchy)
2268   Завершает вызов без значения
2271 Объявляет — const TArray<FMultiRigData> NewSelection = HierarchyTreeView->GetTreeView()->GetSelectedData();
2272 Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> SelectedRigAndKeys;
2273 Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> AddToSelection;
2274 Объявляет — auto SelectRigDescendants = [this, &SelectedRigAndKeys, &AddToSelection](const FMultiRigData& Data) { if (!Data.IsControlElement()) { TArray<FRigElementKey>& Keys = SelectedRigAndKeys.FindOrAdd(Data.WeakControlRig.Get()); const FRigHierarchyTreeDisplaySettings& Settings = HierarchyTreeView->GetDisplaySettings(); if (Settings.FilterText.IsEmpty() || !Settings.bFlattenHierarchyOnFilter) { TSharedPtr<FMultiRigTreeElement> Element = HierarchyTreeView->GetTreeView()->FindElement(Data); TArray<TSharedPtr<FMultiRigTreeElement>> Descendants = Element->Children; for (int32 i=0; i<Descendants.Num(); ++i) { TSharedPtr<FMultiRigTreeElement>& Child = Descendants[i]; if (Child->Data.IsControlElement()) { Keys.AddUnique(Child->Data.GetElementKey()); } AddToSelection.AddUnique(Child); Descendants.Append(Child->Children); } } else if (Data.IsModule()) { // If we have flatten the hierarchy due to a search, we cannot rely on the children of the module Data.GetHierarchy()->ForEach<FRigControlElement>([&](FRigControlElement* ControlElement) { if (Data.GetHierarchy()->GetModuleName(ControlElement->GetKey()) == Data.GetItemName()) { Keys.AddUnique(ControlElement->GetKey()); FMultiRigData ChildData(Data.WeakControlRig.Get(), ControlElement->GetKey()); TSharedPtr<FMultiRigTreeElement> ChildElement = HierarchyTreeView->GetTreeView()->FindElement(ChildData); AddToSelection.AddUnique(ChildElement); } return true; }); } else { // If the key is not set, and the module name is not set, we are selecting the root of the rig. Select all controls for (const FRigElementKey ControlKey : Data.GetHierarchy()->GetControlKeys()) { Keys.AddUnique(ControlKey); FMultiRigData ChildData(Data.WeakControlRig.Get(), ControlKey); TSharedPtr<FMultiRigTreeElement> ChildElement = HierarchyTreeView->GetTreeView()->FindElement(ChildData); AddToSelection.AddUnique(ChildElement); } } } };
2328 Перебор — for (const FMultiRigData& Data : NewSelection)
2330   Если (Data.IsControlElement() && Data.IsValid())
2332     Вызывает SelectedRigAndKeys.FindOrAdd(Data.WeakControlRig.Get()).AddUnique(Data.GetElementKey())
2335   Если (FSlateApplication::Get().GetModifierKeys().IsAltDown())
2337     Если (Data.IsActor() || Data.IsComponent())
2339       Объявляет — TSharedPtr<FMultiRigTreeElement> Element = HierarchyTreeView->GetTreeView()->FindElement(Data);
2340       Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> Descendants = Element->Children;
2341       Цикл — for (int32 i=0; i<Descendants.Num(); ++i)
2343         Объявляет — TSharedPtr<FMultiRigTreeElement> Child = Descendants[i];
2344         Если (Child->Data.IsControlRig())
2346           Вызывает SelectRigDescendants(Child->Data)
2348         Иначе
2350           Вызывает Descendants.Append(Child->Children)
2352         Вызывает AddToSelection.AddUnique(Child)
2355     Иначе
2357       Вызывает SelectRigDescendants(Data)
2362 Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2364 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(ModeTools->GetActiveMode(FControlRigEditMode::ModeName));
2365 Объявляет — bool bEndTransaction = false;
2366 Если (GEditor && !GIsTransacting && EditMode && EditMode->IsInLevelEditor())
2368   Вызывает GEditor->BeginTransaction(LOCTEXT("SelectControl", "Select Control"))
2369   Записывает в bEndTransaction значение true
2372 Если (!AddToSelection.IsEmpty())
2374   Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> NewSelectedElements = HierarchyTreeView->GetTreeView()->GetSelectedItems();
2375   Вызывает NewSelectedElements.Append(AddToSelection)
2376   Вызывает HierarchyTreeView->GetTreeView()->SetItemSelection(AddToSelection, true)
2379 Объявляет — const bool bSetupUndo = bEndTransaction;
2381 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown() == false || FSlateApplication::Get().GetModifierKeys().IsControlDown() == false)
2383   Если (EditMode)
2385     Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> SelectedControls;
2386     Вызывает EditMode->GetAllSelectedControls(SelectedControls)
2387     Перебор — for (TPair<UControlRig*, TArray<FRigElementKey>>& CurrentSelection : SelectedControls)
2389       Если (CurrentSelection.Key)
2391         Вызывает CurrentSelection.Key->ClearControlSelection(bSetupUndo)
2394     Если (GEditor)
2397       Вызывает GEditor->SelectNone(true, true)
2398       Вызывает GEditor->RedrawLevelEditingViewports()
2400     Объявляет — const TWeakPtr<ISequencer>& WeakSequencer = EditMode->GetWeakSequencer();
2402     Если (WeakSequencer.IsValid())
2404       Если (ISequencer* SequencerPtr = WeakSequencer.Pin().Get())
2406         Вызывает SequencerPtr->GetViewModel()->GetSelection()->Empty()
2412 Перебор — for(TPair<UControlRig*, TArray<FRigElementKey>>& RigAndKeys: SelectedRigAndKeys)
2414   Объявляет — const URigHierarchy* Hierarchy = RigAndKeys.Key->GetHierarchy();
2415   Если (Hierarchy)
2417     Объявляет — URigHierarchyController* Controller = ((URigHierarchy*)Hierarchy)->GetController(true);
2418     Вызывает check(Controller)
2419     Вызывает Controller->SetSelection(RigAndKeys.Value, false, bSetupUndo)
2422 Если (bEndTransaction)
2424   Вызывает GEditor->EndTransaction()
```

<a id="sym-46853"></a>

## SControlRigOutliner::HandleSelectionChanged::__anon472d162d1a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2275 · function

```
SControlRigOutliner::HandleSelectionChanged::__anon472d162d1a02(const FMultiRigData& Data)
```

Лямбда AST · строки 2275–2325

```
2274 Захват лямбды — [this, &SelectedRigAndKeys, &AddToSelection]
2276 Если (!Data.IsControlElement())
2278   Объявляет — TArray<FRigElementKey>& Keys = SelectedRigAndKeys.FindOrAdd(Data.WeakControlRig.Get());
2279   Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = HierarchyTreeView->GetDisplaySettings();
2280   Если (Settings.FilterText.IsEmpty() || !Settings.bFlattenHierarchyOnFilter)
2282     Объявляет — TSharedPtr<FMultiRigTreeElement> Element = HierarchyTreeView->GetTreeView()->FindElement(Data);
2283     Объявляет — TArray<TSharedPtr<FMultiRigTreeElement>> Descendants = Element->Children;
2284     Цикл — for (int32 i=0; i<Descendants.Num(); ++i)
2286       Объявляет — TSharedPtr<FMultiRigTreeElement>& Child = Descendants[i];
2287       Если (Child->Data.IsControlElement())
2289         Вызывает Keys.AddUnique(Child->Data.GetElementKey())
2292       Вызывает AddToSelection.AddUnique(Child)
2293       Вызывает Descendants.Append(Child->Children)
2296   Иначе
2296     Если (Data.IsModule())
2299       Вызывает Data.GetHierarchy()->ForEach<FRigControlElement>([&](FRigControlElement* ControlElement) { if (Data.GetHierarchy()->GetModuleName(ControlElement->GetKey()) == Data.GetItemName()) { Keys.AddUnique(ControlElement->GetKey()); FMultiRigData ChildData(Data.WeakControlRig.Get(), ControlElement->GetKey()); TSharedPtr<FMultiRigTreeElement> ChildElement = HierarchyTreeView->GetTreeView()->FindElement(ChildData); AddToSelection.AddUnique(ChildElement); } return true; })
2312     Иначе
2315       Перебор — for (const FRigElementKey ControlKey : Data.GetHierarchy()->GetControlKeys())
2317         Вызывает Keys.AddUnique(ControlKey)
2319         Объявляет — FMultiRigData ChildData(Data.WeakControlRig.Get(), ControlKey);
2320         Объявляет — TSharedPtr<FMultiRigTreeElement> ChildElement = HierarchyTreeView->GetTreeView()->FindElement(ChildData);
2321         Вызывает AddToSelection.AddUnique(ChildElement)
```

<a id="sym-46854"></a>

## SControlRigOutliner::HandleSelectionChanged::__anon472d162d1a02::__anon472d162d1b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2300 · function

```
SControlRigOutliner::HandleSelectionChanged::__anon472d162d1a02::__anon472d162d1b02(FRigControlElement* ControlElement)
```

Лямбда AST · строки 2300–2310

```
2299 Захват лямбды — [&]
2301 Если (Data.GetHierarchy()->GetModuleName(ControlElement->GetKey()) == Data.GetItemName())
2303   Вызывает Keys.AddUnique(ControlElement->GetKey())
2305   Объявляет — FMultiRigData ChildData(Data.WeakControlRig.Get(), ControlElement->GetKey());
2306   Объявляет — TSharedPtr<FMultiRigTreeElement> ChildElement = HierarchyTreeView->GetTreeView()->FindElement(ChildData);
2307   Вызывает AddToSelection.AddUnique(ChildElement)
2309 Возвращает true
```

<a id="sym-46855"></a>

## SControlRigOutliner::SetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2428 · function

```
void SControlRigOutliner::SetEditMode(FControlRigEditMode & InEditMode)
```

AST · строки 2428–2461

```
2430 Вызывает FControlRigBaseDockableView::SetEditMode(InEditMode)
2431 Записывает в ModeTools значение InEditMode.GetModeManager()
2432 Если (FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(ModeTools->GetActiveMode(FControlRigEditMode::ModeName)))
2434   Объявляет — TArrayView<TWeakObjectPtr<UControlRig>> ControlRigs = EditMode->GetControlRigs();
2435   Перебор — for (TWeakObjectPtr<UControlRig>& ControlRig : ControlRigs)
2437     Если (ControlRig.IsValid())
2439       Если (!ControlRig.Get()->ControlRigBound().IsBoundToObject(this))
2441         Вызывает ControlRig.Get()->ControlRigBound().AddRaw(this, &SControlRigOutliner::HandleOnControlRigBound)
2442         Вызывает BoundControlRigs.Add(ControlRig)
2444       Если (!ControlRig.Get()->OnPostConstruction_AnyThread().IsBoundToObject(this))
2446         Вызывает ControlRig.Get()->OnPostConstruction_AnyThread().AddRaw(this, &SControlRigOutliner::HandlePostConstruction)
2448       Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig.Get()->GetObjectBinding();
2449       Если (Binding && !Binding->OnControlRigBind().IsBoundToObject(this))
2451         Вызывает Binding->OnControlRigBind().AddRaw(this, &SControlRigOutliner::HandleOnObjectBoundToControlRig)
2453       Если (URigHierarchy* Hierarchy = ControlRig.Get()->GetHierarchy())
2455         Вызывает Hierarchy->OnModified().AddRaw(this, &SControlRigOutliner::HandleHierarchyModified)
2459   Вызывает HierarchyTreeView->GetTreeView()->SetControlRigs(ControlRigs)
```

<a id="sym-46856"></a>

## SControlRigOutliner::HandleControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2463 · function

```
void SControlRigOutliner::HandleControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

AST · строки 2463–2506

```
2465 Вызывает FControlRigBaseDockableView::HandleControlAdded(ControlRig, bIsAdded)
2466 Если (ControlRig)
2468   Если (bIsAdded == true )
2470     Если (!ControlRig->ControlRigBound().IsBoundToObject(this))
2472       Вызывает ControlRig->ControlRigBound().AddRaw(this, &SControlRigOutliner::HandleOnControlRigBound)
2473       Вызывает BoundControlRigs.Add(ControlRig)
2475     Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig->GetObjectBinding();
2476     Если (Binding && !Binding->OnControlRigBind().IsBoundToObject(this))
2478       Вызывает Binding->OnControlRigBind().AddRaw(this, &SControlRigOutliner::HandleOnObjectBoundToControlRig)
2480     Если (!ControlRig->OnPostConstruction_AnyThread().IsBoundToObject(this))
2482       Вызывает ControlRig->OnPostConstruction_AnyThread().AddRaw(this, &SControlRigOutliner::HandlePostConstruction)
2485   Иначе
2487     Вызывает BoundControlRigs.Remove(ControlRig)
2488     Вызывает ControlRig->ControlRigBound().RemoveAll(this)
2489     Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig->GetObjectBinding();
2490     Если (Binding)
2492       Вызывает Binding->OnControlRigBind().RemoveAll(this)
2494     Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
2496       Вызывает Hierarchy->OnModified().RemoveAll(this)
2498     Вызывает ControlRig->OnPostConstruction_AnyThread().RemoveAll(this)
2501 Если (FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(ModeTools->GetActiveMode(FControlRigEditMode::ModeName)))
2503   Объявляет — TArrayView<TWeakObjectPtr<UControlRig>> ControlRigs = EditMode->GetControlRigs();
2504   Вызывает HierarchyTreeView->GetTreeView()->SetControlRigs(ControlRigs)
```

<a id="sym-46857"></a>

## SControlRigOutliner::HandleOnControlRigBound

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2508 · function

```
void SControlRigOutliner::HandleOnControlRigBound(UControlRig * InControlRig)
```

AST · строки 2508–2521

```
2510 Если (!InControlRig)
2512   Завершает вызов без значения
2515 Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = InControlRig->GetObjectBinding();
2517 Если (Binding && !Binding->OnControlRigBind().IsBoundToObject(this))
2519   Вызывает Binding->OnControlRigBind().AddRaw(this, &SControlRigOutliner::HandleOnObjectBoundToControlRig)
```

<a id="sym-46858"></a>

## SControlRigOutliner::HandleOnObjectBoundToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2524 · function

```
void SControlRigOutliner::HandleOnObjectBoundToControlRig(UObject * InObject)
```

AST · строки 2524–2547

```
2528 Объявляет — TWeakPtr<SControlRigOutliner> WeakPtr = StaticCastSharedRef<SControlRigOutliner>(AsShared()).ToWeakPtr();
2529 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakPtr]() { if (WeakPtr.IsValid()) { TSharedPtr<SControlRigOutliner> StrongThis = WeakPtr.Pin(); if(StrongThis) { if (FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(StrongThis->ModeTools->GetActiveMode(FControlRigEditMode::ModeName))) { TArrayView<TWeakObjectPtr<UControlRig>> ControlRigs = EditMode->GetControlRigs(); if(StrongThis->HierarchyTreeView) { StrongThis->HierarchyTreeView->GetTreeView()->SetControlRigs(ControlRigs); //will refresh tree } } } } })
```

<a id="sym-46859"></a>

## SControlRigOutliner::HandleOnObjectBoundToControlRig::__anon472d162d1c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2530 · function

```
SControlRigOutliner::HandleOnObjectBoundToControlRig::__anon472d162d1c02()
```

Лямбда AST · строки 2530–2546

```
2529 Захват лямбды — [WeakPtr]
2531 Если (WeakPtr.IsValid())
2533   Объявляет — TSharedPtr<SControlRigOutliner> StrongThis = WeakPtr.Pin();
2534   Если (StrongThis)
2536     Если (FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(StrongThis->ModeTools->GetActiveMode(FControlRigEditMode::ModeName)))
2538       Объявляет — TArrayView<TWeakObjectPtr<UControlRig>> ControlRigs = EditMode->GetControlRigs();
2539       Если (StrongThis->HierarchyTreeView)
2541         Вызывает StrongThis->HierarchyTreeView->GetTreeView()->SetControlRigs(ControlRigs)
```

<a id="sym-46860"></a>

## SControlRigOutliner::HandlePostConstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.cpp, строка 2549 · function

```
void SControlRigOutliner::HandlePostConstruction(UControlRig * InControlRig,const FName & InEventName)
```

Передаёт управление HandleOnObjectBoundToControlRig с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 2549–2553

```
2552 Вызывает HandleOnObjectBoundToControlRig(nullptr)
```

<a id="sym-46861"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 29 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnMultiRigTreeCompareKeys,const FMultiRigData &,const FMultiRigData &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnMultiRigTreeCompareKeys,const FMultiRigData &,const FMultiRigData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-46862"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 30 · prototype

```
DECLARE_DELEGATE_RetVal(FControlRigEditMode *,FOnMultiRigTreeGetEditMode)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FControlRigEditMode *,FOnMultiRigTreeGetEditMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-46863"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 37 · prototype

```
uint32 GetTypeHash(const FMultiRigData & Data)
```

[Разбор связанной реализации](symbols-0047.md#sym-46756)

<a id="sym-46864"></a>

## FMultiRigTreeDelegates::FMultiRigTreeDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 50 · function

```
FMultiRigTreeDelegates::FMultiRigTreeDelegates()
```

Выполняет присваивание bIsChangingRigHierarchy из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в bIsChangingRigHierarchy значение false
```

<a id="sym-46865"></a>

## FMultiRigTreeDelegates::GetDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 56 · function

```
const FRigHierarchyTreeDisplaySettings & FMultiRigTreeDelegates::GetDisplaySettings() const
```

Границы Ctags · строки 56–63

```
58 Если (OnGetDisplaySettings.IsBound())
60   Возвращает OnGetDisplaySettings.Execute()
62 Возвращает DefaultDisplaySettings
```

<a id="sym-46866"></a>

## FMultiRigTreeDelegates::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 65 · function

```
FControlRigEditMode * FMultiRigTreeDelegates::GetEditMode() const
```

AST · строки 65–72

```
67 Если (OnGetEditMode.IsBound())
69   Возвращает OnGetEditMode.Execute()
71 Возвращает nullptr
```

<a id="sym-46867"></a>

## FMultiRigTreeDelegates::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 74 · function

```
void FMultiRigTreeDelegates::HandleSelectionChanged(TSharedPtr<FMultiRigTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 74–82

```
76 Если (bIsChangingRigHierarchy)
78   Завершает вызов без значения
80 Объявляет — TGuardValue<bool> Guard(bIsChangingRigHierarchy, true);
81 Вызывает OnSelectionChanged.ExecuteIfBound(Selection, SelectInfo)
```

<a id="sym-46868"></a>

## FMultiRigData::FMultiRigData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 105 · function

```
FMultiRigData::FMultiRigData()
```

Выполняет присваивание Type из EMultiRigDataType_ControlRig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в Type значение EMultiRigDataType_ControlRig
```

<a id="sym-46869"></a>

## FMultiRigData::FMultiRigData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 106 · function

```
FMultiRigData::FMultiRigData(UControlRig * InControlRig,FRigElementKey InKey)
```

AST · строки 106–106

```
106 Инициализирует — : WeakControlRig(InControlRig), Type(EMultiRigDataType_Element), Key(InKey)
106 Пустое тело функции.
```

<a id="sym-46870"></a>

## FMultiRigData::FMultiRigData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 107 · function

```
FMultiRigData::FMultiRigData(UControlRig * InControlRig,EMultiRigDataType InType,FName InName)
```

AST · строки 107–107

```
107 Инициализирует — : WeakControlRig(InControlRig), Type(InType), Name(InName)
107 Пустое тело функции.
```

<a id="sym-46871"></a>

## FMultiRigData::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 108 · prototype

```
FText FMultiRigData::GetName() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46757)

<a id="sym-46872"></a>

## FMultiRigData::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 109 · prototype

```
FText FMultiRigData::GetDisplayName(const FRigHierarchyTreeDisplaySettings & DisplaySettings) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46758)

<a id="sym-46873"></a>

## FMultiRigData::InvalidateDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 110 · prototype

```
void FMultiRigData::InvalidateDisplayName() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46759)

<a id="sym-46874"></a>

## FMultiRigData::GetToolTipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 111 · prototype

```
FText FMultiRigData::GetToolTipText(const FRigHierarchyTreeDisplaySettings & Settings) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46760)

<a id="sym-46875"></a>

## FMultiRigData::operator ==

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 112 · prototype

```
bool FMultiRigData::operator ==(const FMultiRigData & Other) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46761)

<a id="sym-46876"></a>

## FMultiRigData::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 113 · prototype

```
bool FMultiRigData::IsValid() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46762)

<a id="sym-46877"></a>

## FMultiRigData::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 114 · function

```
void FMultiRigData::Reset()
```

Выполняет присваивание Type из EMultiRigDataType_Invalid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в Type значение EMultiRigDataType_Invalid
```

<a id="sym-46878"></a>

## FMultiRigData::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 115 · prototype

```
URigHierarchy * FMultiRigData::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46763)

<a id="sym-46879"></a>

## FMultiRigData::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 116 · prototype

```
bool FMultiRigData::IsModularRig() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46764)

<a id="sym-46880"></a>

## FMultiRigData::GetModuleInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 117 · prototype

```
FRigModuleInstance * FMultiRigData::GetModuleInstance() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46765)

<a id="sym-46881"></a>

## FMultiRigData::IsControlElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 119 · function

```
bool FMultiRigData::IsControlElement() const
```

AST · строки 119–119

```
119 Возвращает Type == EMultiRigDataType_Element && Key.IsSet() && Key.GetValue().IsValid()
```

<a id="sym-46882"></a>

## FMultiRigData::IsModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 120 · function

```
bool FMultiRigData::IsModule() const
```

AST · строки 120–120

```
120 Возвращает Type == EMultiRigDataType_Module && Name.IsSet() && !Name.GetValue().IsNone()
```

<a id="sym-46883"></a>

## FMultiRigData::IsControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 121 · function

```
bool FMultiRigData::IsControlRig() const
```

AST · строки 121–121

```
121 Возвращает Type == EMultiRigDataType_ControlRig && WeakControlRig.IsValid()
```

<a id="sym-46884"></a>

## FMultiRigData::IsActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 122 · function

```
bool FMultiRigData::IsActor() const
```

AST · строки 122–122

```
122 Возвращает Type == EMultiRigDataType_Actor && !Name->IsNone()
```

<a id="sym-46885"></a>

## FMultiRigData::IsComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 123 · function

```
bool FMultiRigData::IsComponent() const
```

AST · строки 123–123

```
123 Возвращает Type == EMultiRigDataType_Component && !Name->IsNone()
```

<a id="sym-46886"></a>

## FMultiRigData::GetElementKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 125 · function

```
FRigElementKey FMultiRigData::GetElementKey() const
```

AST · строки 125–125

```
125 Возвращает Key.IsSet() ? Key.GetValue() : FRigElementKey()
```

<a id="sym-46887"></a>

## FMultiRigData::GetItemName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 126 · function

```
FName FMultiRigData::GetItemName() const
```

AST · строки 126–126

```
126 Возвращает Name.IsSet() ? Name.GetValue() : NAME_None
```

<a id="sym-46888"></a>

## FMultiRigData::SetElementKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 128 · function

```
void FMultiRigData::SetElementKey(const FRigElementKey & InKey)
```

AST · строки 128–128

```
128 Записывает в Type значение EMultiRigDataType_Element
128 Записывает в Key значение InKey
```

<a id="sym-46889"></a>

## FMultiRigData::SetItemName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 129 · function

```
void FMultiRigData::SetItemName(EMultiRigDataType InType,const FName & InName)
```

AST · строки 129–129

```
129 Записывает в Type значение InType
129 Записывает в Name значение InName
```

<a id="sym-46890"></a>

## FMultiRigData::SetUniqueID

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 130 · function

```
void FMultiRigData::SetUniqueID(const uint32 InID)
```

Выполняет присваивание UniqueID из InID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в UniqueID значение InID
```

<a id="sym-46891"></a>

## FMultiRigTreeElement::FMultiRigTreeElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 148 · prototype

```
FMultiRigTreeElement::FMultiRigTreeElement(const FMultiRigData & InData,TWeakPtr<SMultiRigHierarchyTreeView> InTreeView,ERigTreeFilterResult InFilterResult)
```

[Разбор связанной реализации](symbols-0047.md#sym-46766)

<a id="sym-46892"></a>

## FMultiRigTreeElement::MakeTreeRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 154 · prototype

```
TSharedRef<ITableRow> FMultiRigTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMultiRigTreeElement> InRigTreeElement,TSharedPtr<SMultiRigHierarchyTreeView> InTreeView,const FRigHierarchyTreeDisplaySettings & InSettings,bool bPinned)
```

[Разбор связанной реализации](symbols-0047.md#sym-46767)

<a id="sym-46893"></a>

## FMultiRigTreeElement::RefreshDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 156 · prototype

```
void FMultiRigTreeElement::RefreshDisplaySettings(const URigHierarchy * InHierarchy,const FRigHierarchyTreeDisplaySettings & InSettings)
```

[Разбор связанной реализации](symbols-0047.md#sym-46768)

<a id="sym-46894"></a>

## FMultiRigTreeElement::AreControlsVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 157 · prototype

```
bool FMultiRigTreeElement::AreControlsVisible() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46769)

<a id="sym-46895"></a>

## SMultiRigHierarchyItem::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 183 · prototype

```
void SMultiRigHierarchyItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMultiRigTreeElement> InRigTreeElement,TSharedPtr<SMultiRigHierarchyTreeView> InTreeView,const FRigHierarchyTreeDisplaySettings & InSettings,bool bPinned)
```

[Разбор связанной реализации](symbols-0047.md#sym-46770)

<a id="sym-46896"></a>

## SMultiRigHierarchyItem::GetBrushForElementType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 184 · prototype

```
TPair<const FSlateBrush *,FSlateColor> SMultiRigHierarchyItem::GetBrushForElementType(const URigHierarchy * InHierarchy,const FMultiRigData & InData)
```

[Разбор связанной реализации](symbols-0047.md#sym-46774)

<a id="sym-46897"></a>

## SMultiRigHierarchyItem::GetBorder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 185 · prototype

```
const FSlateBrush * SMultiRigHierarchyItem::GetBorder() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46775)

<a id="sym-46898"></a>

## SMultiRigHierarchyItem::GenerateWidgetForColumn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 186 · prototype

```
TSharedRef<SWidget> SMultiRigHierarchyItem::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0047.md#sym-46776)

<a id="sym-46899"></a>

## SMultiRigHierarchyItem::OnMouseEnter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 187 · prototype

```
void SMultiRigHierarchyItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46786)

<a id="sym-46900"></a>

## SMultiRigHierarchyItem::OnMouseLeave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 188 · prototype

```
void SMultiRigHierarchyItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46787)

<a id="sym-46901"></a>

## SMultiRigHierarchyItem::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 195 · prototype

```
FText SMultiRigHierarchyItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46772)

<a id="sym-46902"></a>

## SMultiRigHierarchyItem::GetToolTipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 196 · prototype

```
FText SMultiRigHierarchyItem::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46773)

<a id="sym-46903"></a>

## SMultiRigHierarchyItem::OnToggleVisibilityClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 197 · prototype

```
FReply SMultiRigHierarchyItem::OnToggleVisibilityClicked()
```

[Разбор связанной реализации](symbols-0047.md#sym-46771)

<a id="sym-46904"></a>

## SMultiRigHierarchyTreeView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 207 · function

```
SMultiRigHierarchyTreeView::SLATE_BEGIN_ARGS(SMultiRigHierarchyTreeView)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-46905"></a>

## SMultiRigHierarchyTreeView::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 208 · prototype

```
SMultiRigHierarchyTreeView::SLATE_ARGUMENT(FMultiRigTreeDelegates,RigTreeDelegates)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-46906"></a>

## SMultiRigHierarchyTreeView::~SMultiRigHierarchyTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 212 · prototype

```
SMultiRigHierarchyTreeView::~SMultiRigHierarchyTreeView()
```

[Разбор связанной реализации](symbols-0047.md#sym-46788)

<a id="sym-46907"></a>

## SMultiRigHierarchyTreeView::OnFocusReceived

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 214 · function

```
FReply SMultiRigHierarchyTreeView::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 214–218

```
216 Объявляет — FReply Reply = STreeView<TSharedPtr<FMultiRigTreeElement>>::OnFocusReceived(MyGeometry, InFocusEvent);
217 Возвращает Reply
```

<a id="sym-46908"></a>

## SMultiRigHierarchyTreeView::SaveAndClearSparseItemInfos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 221 · function

```
void SMultiRigHierarchyTreeView::SaveAndClearSparseItemInfos()
```

AST · строки 221–229

```
224 Если (!SparseItemInfos.IsEmpty())
226   Записывает в OldSparseItemInfos значение SparseItemInfos
228 Вызывает ClearExpandedItems()
```

<a id="sym-46909"></a>

## SMultiRigHierarchyTreeView::RestoreSparseItemInfos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 232 · function

```
void SMultiRigHierarchyTreeView::RestoreSparseItemInfos(TSharedPtr<FMultiRigTreeElement> ItemPtr)
```

AST · строки 232–243

```
234 Перебор — for (const auto& Pair : OldSparseItemInfos)
236   Если (Pair.Key->Data == ItemPtr->Data)
239     Вызывает SparseItemInfos.Add(ItemPtr, Pair.Value)
240     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-46910"></a>

## SMultiRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 245 · prototype

```
TSharedPtr<FMultiRigTreeElement> SMultiRigHierarchyTreeView::FindElement(const FMultiRigData & InData,TSharedPtr<FMultiRigTreeElement> CurrentItem)
```

[Разбор связанной реализации](symbols-0047.md#sym-46792)

<a id="sym-46911"></a>

## SMultiRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 247 · prototype

```
bool SMultiRigHierarchyTreeView::AddElement(const FMultiRigData & InData,const FMultiRigData & InParentData)
```

[Разбор связанной реализации](symbols-0047.md#sym-46793)

<a id="sym-46912"></a>

## SMultiRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 248 · prototype

```
bool SMultiRigHierarchyTreeView::AddElement(UControlRig * InControlRig,const FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0047.md#sym-46794)

<a id="sym-46913"></a>

## SMultiRigHierarchyTreeView::ReparentElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 249 · prototype

```
bool SMultiRigHierarchyTreeView::ReparentElement(const FMultiRigData & InData,const FMultiRigData & InParentData)
```

[Разбор связанной реализации](symbols-0047.md#sym-46798)

<a id="sym-46914"></a>

## SMultiRigHierarchyTreeView::RemoveElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 250 · prototype

```
bool SMultiRigHierarchyTreeView::RemoveElement(const FMultiRigData & InData)
```

[Разбор связанной реализации](symbols-0047.md#sym-46799)

<a id="sym-46915"></a>

## SMultiRigHierarchyTreeView::SetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 251 · prototype

```
void SMultiRigHierarchyTreeView::SetExpansionRecursive(TSharedPtr<FMultiRigTreeElement> InElement,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0047.md#sym-46809)

<a id="sym-46916"></a>

## SMultiRigHierarchyTreeView::SetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 252 · prototype

```
void SMultiRigHierarchyTreeView::SetExpansionRecursive(TSharedPtr<FMultiRigTreeElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0047.md#sym-46810)

<a id="sym-46917"></a>

## SMultiRigHierarchyTreeView::MakeTableRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 253 · prototype

```
TSharedRef<ITableRow> SMultiRigHierarchyTreeView::MakeTableRowWidget(TSharedPtr<FMultiRigTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bPinned)
```

[Разбор связанной реализации](symbols-0047.md#sym-46811)

<a id="sym-46918"></a>

## SMultiRigHierarchyTreeView::HandleGetChildrenForTree

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 254 · prototype

```
void SMultiRigHierarchyTreeView::HandleGetChildrenForTree(TSharedPtr<FMultiRigTreeElement> InItem,TArray<TSharedPtr<FMultiRigTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0047.md#sym-46812)

<a id="sym-46919"></a>

## SMultiRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 255 · prototype

```
TSharedPtr<FMultiRigTreeElement> SMultiRigHierarchyTreeView::FindElement(const FMultiRigData & InData)
```

[Разбор связанной реализации](symbols-0047.md#sym-46813)

<a id="sym-46920"></a>

## SMultiRigHierarchyTreeView::HandleMouseClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 256 · prototype

```
void SMultiRigHierarchyTreeView::HandleMouseClicked(TSharedPtr<FMultiRigTreeElement> InElement)
```

[Разбор связанной реализации](symbols-0047.md#sym-46814)

<a id="sym-46921"></a>

## SMultiRigHierarchyTreeView::GetSelectedData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 258 · prototype

```
TArray<FMultiRigData> SMultiRigHierarchyTreeView::GetSelectedData() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46815)

<a id="sym-46922"></a>

## SMultiRigHierarchyTreeView::GetRootElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 259 · function

```
const TArray<TSharedPtr<FMultiRigTreeElement>> & SMultiRigHierarchyTreeView::GetRootElements() const
```

Границы Ctags · строки 259–259

```
259 Возвращает RootElements
```

<a id="sym-46923"></a>

## SMultiRigHierarchyTreeView::GetTreeDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 260 · function

```
FMultiRigTreeDelegates & SMultiRigHierarchyTreeView::GetTreeDelegates()
```

Границы Ctags · строки 260–260

```
260 Возвращает Delegates
```

<a id="sym-46924"></a>

## SMultiRigHierarchyTreeView::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 262 · prototype

```
TArray<URigHierarchy * > SMultiRigHierarchyTreeView::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46816)

<a id="sym-46925"></a>

## SMultiRigHierarchyTreeView::SetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 263 · prototype

```
void SMultiRigHierarchyTreeView::SetControlRigs(const TArrayView<TWeakObjectPtr<UControlRig>> & InControlRigs)
```

[Разбор связанной реализации](symbols-0047.md#sym-46817)

<a id="sym-46926"></a>

## SMultiRigHierarchyTreeView::RequestTreeViewRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 266 · prototype

```
void SMultiRigHierarchyTreeView::RequestTreeViewRefresh()
```

[Разбор связанной реализации](symbols-0047.md#sym-46802)

Комментарий исходника

```
Requests a tree view refresh. The actual refresh will be done lazily.
```

<a id="sym-46927"></a>

## SMultiRigHierarchyTreeView::GetParentElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 268 · prototype

```
TSharedPtr<FMultiRigTreeElement> SMultiRigHierarchyTreeView::GetParentElement(TSharedPtr<FMultiRigTreeElement> InElement) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46800)

<a id="sym-46928"></a>

## SMultiRigHierarchyTreeView::ScrollToElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 270 · prototype

```
void SMultiRigHierarchyTreeView::ScrollToElement(const FMultiRigData & InElement)
```

[Разбор связанной реализации](symbols-0047.md#sym-46801)

<a id="sym-46929"></a>

## SMultiRigHierarchyTreeView::UnregisterPendingRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 296 · prototype

```
void SMultiRigHierarchyTreeView::UnregisterPendingRefresh()
```

[Разбор связанной реализации](symbols-0047.md#sym-46804)

<a id="sym-46930"></a>

## SMultiRigHierarchyTreeView::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 297 · prototype

```
void SMultiRigHierarchyTreeView::RefreshTreeView()
```

[Разбор связанной реализации](symbols-0047.md#sym-46805)

<a id="sym-46931"></a>

## SSearchableMultiRigHierarchyTreeView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 304 · function

```
SSearchableMultiRigHierarchyTreeView::SLATE_BEGIN_ARGS(SSearchableMultiRigHierarchyTreeView)
```

AST · строки 304–305

```
305 Пустое тело функции.
```

<a id="sym-46932"></a>

## SSearchableMultiRigHierarchyTreeView::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 306 · prototype

```
SSearchableMultiRigHierarchyTreeView::SLATE_ARGUMENT(FMultiRigTreeDelegates,RigTreeDelegates)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-46933"></a>

## SSearchableMultiRigHierarchyTreeView::~SSearchableMultiRigHierarchyTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 311 · prototype

```
SSearchableMultiRigHierarchyTreeView::~SSearchableMultiRigHierarchyTreeView()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-46934"></a>

## SSearchableMultiRigHierarchyTreeView::GetTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 312 · function

```
TSharedRef<SMultiRigHierarchyTreeView> SSearchableMultiRigHierarchyTreeView::GetTreeView() const
```

Возвращает результат TreeView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает TreeView.ToSharedRef()
```

<a id="sym-46935"></a>

## SSearchableMultiRigHierarchyTreeView::GetDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 313 · prototype

```
const FRigHierarchyTreeDisplaySettings & SSearchableMultiRigHierarchyTreeView::GetDisplaySettings()
```

[Разбор связанной реализации](symbols-0047.md#sym-46819)

<a id="sym-46936"></a>

## SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 314 · prototype

```
TSharedRef<SWidget> SSearchableMultiRigHierarchyTreeView::OnGetOptionsMenu()
```

[Разбор связанной реализации](symbols-0047.md#sym-46820)

<a id="sym-46937"></a>

## SSearchableMultiRigHierarchyTreeView::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 315 · prototype

```
void SSearchableMultiRigHierarchyTreeView::BindCommands()
```

[Разбор связанной реализации](symbols-0047.md#sym-46828)

<a id="sym-46938"></a>

## SSearchableMultiRigHierarchyTreeView::OnSettingChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 316 · prototype

```
void SSearchableMultiRigHierarchyTreeView::OnSettingChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46829)

<a id="sym-46939"></a>

## SSearchableMultiRigHierarchyTreeView::IsArrangedByModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 318 · prototype

```
bool SSearchableMultiRigHierarchyTreeView::IsArrangedByModules() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46830)

<a id="sym-46940"></a>

## SSearchableMultiRigHierarchyTreeView::ToggleArrangeByModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 319 · prototype

```
void SSearchableMultiRigHierarchyTreeView::ToggleArrangeByModules()
```

[Разбор связанной реализации](symbols-0047.md#sym-46831)

<a id="sym-46941"></a>

## SSearchableMultiRigHierarchyTreeView::IsShowingFlatModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 320 · prototype

```
bool SSearchableMultiRigHierarchyTreeView::IsShowingFlatModules() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46832)

<a id="sym-46942"></a>

## SSearchableMultiRigHierarchyTreeView::ToggleFlattenModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 321 · prototype

```
void SSearchableMultiRigHierarchyTreeView::ToggleFlattenModules()
```

[Разбор связанной реализации](symbols-0047.md#sym-46833)

<a id="sym-46943"></a>

## SSearchableMultiRigHierarchyTreeView::GetElementNameDisplayMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 322 · prototype

```
EElementNameDisplayMode SSearchableMultiRigHierarchyTreeView::GetElementNameDisplayMode() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46834)

<a id="sym-46944"></a>

## SSearchableMultiRigHierarchyTreeView::SetElementNameDisplayMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 323 · prototype

```
void SSearchableMultiRigHierarchyTreeView::SetElementNameDisplayMode(EElementNameDisplayMode InElementNameDisplayMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46835)

<a id="sym-46945"></a>

## SSearchableMultiRigHierarchyTreeView::ToggleModuleManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 324 · prototype

```
void SSearchableMultiRigHierarchyTreeView::ToggleModuleManipulators()
```

[Разбор связанной реализации](symbols-0047.md#sym-46836)

<a id="sym-46946"></a>

## SSearchableMultiRigHierarchyTreeView::CanToggleModuleManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 325 · prototype

```
bool SSearchableMultiRigHierarchyTreeView::CanToggleModuleManipulators() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46837)

<a id="sym-46947"></a>

## SSearchableMultiRigHierarchyTreeView::IsFocusingOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 326 · prototype

```
bool SSearchableMultiRigHierarchyTreeView::IsFocusingOnSelection() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46838)

<a id="sym-46948"></a>

## SSearchableMultiRigHierarchyTreeView::ToggleFocusOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 327 · prototype

```
void SSearchableMultiRigHierarchyTreeView::ToggleFocusOnSelection()
```

[Разбор связанной реализации](symbols-0047.md#sym-46839)

<a id="sym-46949"></a>

## SSearchableMultiRigHierarchyTreeView::SetMultiRigMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 328 · prototype

```
void SSearchableMultiRigHierarchyTreeView::SetMultiRigMode(const EMultiRigTreeDisplayMode InMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46840)

<a id="sym-46950"></a>

## SSearchableMultiRigHierarchyTreeView::IsMultiRigMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 329 · prototype

```
bool SSearchableMultiRigHierarchyTreeView::IsMultiRigMode(const EMultiRigTreeDisplayMode InMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46841)

<a id="sym-46951"></a>

## SSearchableMultiRigHierarchyTreeView::GetMultiRigMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 330 · prototype

```
EMultiRigTreeDisplayMode SSearchableMultiRigHierarchyTreeView::GetMultiRigMode()
```

[Разбор связанной реализации](symbols-0047.md#sym-46842)

<a id="sym-46952"></a>

## SSearchableMultiRigHierarchyTreeView::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 334 · prototype

```
void SSearchableMultiRigHierarchyTreeView::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0047.md#sym-46843)

<a id="sym-46953"></a>

## SControlRigOutliner::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 348 · function

```
SControlRigOutliner::SLATE_BEGIN_ARGS(SControlRigOutliner)
```

AST · строки 348–348

```
348 Пустое тело функции.
```

<a id="sym-46954"></a>

## SControlRigOutliner::SControlRigOutliner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 350 · prototype

```
SLATE_END_ARGS () SControlRigOutliner::SControlRigOutliner()
```

Реализация для этой записи пока не установлена.

<a id="sym-46955"></a>

## SControlRigOutliner::~SControlRigOutliner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 351 · prototype

```
SControlRigOutliner::~SControlRigOutliner()
```

[Разбор связанной реализации](symbols-0047.md#sym-46848)

<a id="sym-46956"></a>

## SControlRigOutliner::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 353 · prototype

```
void SControlRigOutliner::Construct(const FArguments & InArgs,FControlRigEditMode & InEditMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46844)

<a id="sym-46957"></a>

## SControlRigOutliner::AsSharedWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 356 · function

```
TSharedRef<FControlRigBaseDockableView> SControlRigOutliner::AsSharedWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает SharedThis(this)
```

<a id="sym-46958"></a>

## SControlRigOutliner::SetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 357 · prototype

```
void SControlRigOutliner::SetEditMode(FControlRigEditMode & InEditMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46855)

<a id="sym-46959"></a>

## SControlRigOutliner::HandleControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 359 · prototype

```
void SControlRigOutliner::HandleControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

[Разбор связанной реализации](symbols-0047.md#sym-46856)

<a id="sym-46960"></a>

## SControlRigOutliner::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 360 · prototype

```
void SControlRigOutliner::HandleControlSelected(UControlRig * Subject,FRigControlElement * InControl,bool bSelected)
```

[Разбор связанной реализации](symbols-0047.md#sym-46849)

<a id="sym-46961"></a>

## SControlRigOutliner::HandleRigVisibilityChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 361 · prototype

```
void SControlRigOutliner::HandleRigVisibilityChanged(TArray<UControlRig * > InControlRigs)
```

[Разбор связанной реализации](symbols-0047.md#sym-46850)

<a id="sym-46962"></a>

## SControlRigOutliner::HandleHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 362 · prototype

```
void SControlRigOutliner::HandleHierarchyModified(ERigHierarchyNotification InNotification,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0047.md#sym-46851)

<a id="sym-46963"></a>

## SControlRigOutliner::HandleOnControlRigBound

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 365 · prototype

```
void SControlRigOutliner::HandleOnControlRigBound(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46857)

Комментарий исходника

```
control rig delegates
```

<a id="sym-46964"></a>

## SControlRigOutliner::HandleOnObjectBoundToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 366 · prototype

```
void SControlRigOutliner::HandleOnObjectBoundToControlRig(UObject * InObject)
```

[Разбор связанной реализации](symbols-0047.md#sym-46858)

<a id="sym-46965"></a>

## SControlRigOutliner::HandlePostConstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 367 · prototype

```
void SControlRigOutliner::HandlePostConstruction(UControlRig * InControlRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0047.md#sym-46860)

<a id="sym-46966"></a>

## SControlRigOutliner::OnObjectsReplaced

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 369 · prototype

```
void SControlRigOutliner::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0047.md#sym-46845)

<a id="sym-46967"></a>

## SControlRigOutliner::OnSequencerTreeViewChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 370 · prototype

```
void SControlRigOutliner::OnSequencerTreeViewChanged(EMovieSceneDataChangeType MovieSceneDataChange)
```

[Разбор связанной реализации](symbols-0047.md#sym-46846)

<a id="sym-46968"></a>

## SControlRigOutliner::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 372 · prototype

```
void SControlRigOutliner::HandleSelectionChanged(TSharedPtr<FMultiRigTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0047.md#sym-46852)

<a id="sym-46969"></a>

## SControlRigOutliner::GetDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigOutliner.h, строка 377 · function

```
const FRigHierarchyTreeDisplaySettings & SControlRigOutliner::GetDisplaySettings() const
```

Границы Ctags · строки 377–377

```
377 Возвращает DisplaySettings
```

<a id="sym-46970"></a>

## SControlRigRenamePoseControls::SControlRenameListRow::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 42 · function

```
SControlRigRenamePoseControls::SControlRenameListRow::SLATE_BEGIN_ARGS(SControlRenameListRow)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-46971"></a>

## SControlRigRenamePoseControls::SControlRenameListRow::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 43 · prototype

```
SControlRigRenamePoseControls::SControlRenameListRow::SLATE_ARGUMENT(TSharedPtr<FListItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-46972"></a>

## SControlRigRenamePoseControls::SControlRenameListRow::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 51 · function

```
void SControlRigRenamePoseControls::SControlRenameListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 51–57

```
53 Записывает в Item значение InArgs._Item
55 Объявляет — FSuperRowType::FArguments SuperArgs = FSuperRowType::FArguments();
56 Вызывает FSuperRowType::Construct(SuperArgs, OwnerTable)
```

<a id="sym-46973"></a>

## SControlRigRenamePoseControls::SControlRenameListRow::GenerateWidgetForColumn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 59 · function

```
TSharedRef<SWidget> SControlRigRenamePoseControls::SControlRenameListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 59–89

```
62 Если (ColumnName == NAME_Original)
64   Возвращает SNew(SBox) .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Item->OriginalName)) ]
73 Иначе
75   Возвращает SNew(SBox) .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(Item->NewName)) .OnTextCommitted_Lambda([this](const FText& Val, ETextCommit::Type TextCommitType) { Item->NewName = Val.ToString(); }) .ToolTipText(LOCTEXT("NewControlName", "New control name")) ]
```

<a id="sym-46974"></a>

## SControlRigRenamePoseControls::SControlRenameListRow::GenerateWidgetForColumn::__anon6b82a4de0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 83 · function

```
SControlRigRenamePoseControls::SControlRenameListRow::GenerateWidgetForColumn::__anon6b82a4de0102(const FText& Val, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Записывает в Item->NewName значение Val.ToString()
```

<a id="sym-46975"></a>

## SControlRigRenamePoseControls::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 92 · function

```
SControlRigRenamePoseControls::SLATE_BEGIN_ARGS(SControlRigRenamePoseControls)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-46976"></a>

## SControlRigRenamePoseControls::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 93 · function

```
SControlRigRenamePoseControls::SLATE_END_ARGS()
```

Границы Ctags · строки 93–188

```
97 Записывает в bResult значение false
98 Вызывает SetPoseAssets(InPoseAssets)
100 Перебор — for (const FName& Name: CommonControlNames)
102   Объявляет — TSharedRef<SControlRigRenamePoseControls::FListItem> Item = MakeShared<SControlRigRenamePoseControls::FListItem>();
103   Записывает в Item->OriginalName значение Name.ToString()
104   Записывает в Item->NewName значение Name.ToString()
105   Вызывает Items.Add(Item)
108 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(20.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("RenamePrompt", "Enter a new name for the Controls you wish to rename.")) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, 8.0f) .FillHeight(1.0f) [ SNew(SBorder) [ SAssignNew(RenameList, SListView<TSharedPtr<FListItem>>) .ListItemsSource(&Items) .OnGenerateRow(this, &SControlRigRenamePoseControls::OnGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SControlRenameListRow::NAME_Original) .FillWidth(0.4) .DefaultLabel(LOCTEXT("Original", "Original")) + SHeaderRow::Column(SControlRenameListRow::NAME_New) .FillWidth(0.6) .DefaultLabel(LOCTEXT("New", "New")) ) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(5.0f, 0.0f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .Padding(5.0f, 0.0f) .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(10.0f, 2.0f, 10.0f, 2.0f)) .OnClicked(this, &SControlRigRenamePoseControls::OnButtonClick_Continue) [ SNew(STextBlock) .Text(LOCTEXT("Rename", "Rename")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(10.0f, 2.0f, 10.0f, 2.0f)) .OnClicked(this, &SControlRigRenamePoseControls::OnButtonClick_Cancel) [ SNew(STextBlock) .Text(LOCTEXT("Cancel", "Cancel")) ] ] ] ] ]
```

<a id="sym-46977"></a>

## SControlRigRenamePoseControls::OnGenerateRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 190 · function

```
TSharedRef<ITableRow> SControlRigRenamePoseControls::OnGenerateRow(TSharedPtr<FListItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 190–194

```
192 Возвращает SNew(SControlRenameListRow, OwnerTable) .Item(Item)
```

<a id="sym-46978"></a>

## SControlRigRenamePoseControls::OnButtonClick_Continue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 196 · function

```
FReply SControlRigRenamePoseControls::OnButtonClick_Continue()
```

AST · строки 196–218

```
198 Записывает в bResult значение true
199 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
201 Перебор — for (TWeakObjectPtr<UControlRigPoseAsset>& PoseAsset : PoseAssets)
203   Если (PoseAsset.IsValid() )
205     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ControlRig", "RenameControls", "Rename Controls"));
206     Вызывает PoseAsset->Modify()
207     Перебор — for (TSharedPtr<FListItem>&Item : Items)
209       Вызывает PoseAsset->ReplaceControlName(FName(*Item->OriginalName),FName(*Item->NewName))
212   Если (Window.IsValid())
214     Вызывает Window->RequestDestroyWindow()
217 Возвращает FReply::Handled()
```

<a id="sym-46979"></a>

## SControlRigRenamePoseControls::OnButtonClick_Cancel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 220 · function

```
FReply SControlRigRenamePoseControls::OnButtonClick_Cancel()
```

AST · строки 220–225

```
222 Записывает в bResult значение false
223 Вызывает FSlateApplication::Get().FindWidgetWindow(AsShared())->RequestDestroyWindow()
224 Возвращает FReply::Handled()
```

<a id="sym-46980"></a>

## SControlRigRenamePoseControls::SetPoseAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 227 · function

```
void SControlRigRenamePoseControls::SetPoseAssets(const TArray<UControlRigPoseAsset * > & InPoseAssets)
```

AST · строки 227–263

```
229 Вызывает CommonControlNames.Reset()
230 Вызывает PoseAssets.Reset()
232 Перебор — for (UControlRigPoseAsset* PoseAsset : InPoseAssets)
234   Если (PoseAsset)
236     Вызывает PoseAssets.Add(PoseAsset)
239 Если (PoseAssets.Num() == 1)
241   Записывает в CommonControlNames значение PoseAssets[0].Get()->Pose.GetControlNames()
243 Иначе
245   Объявляет — TArray<FName> PossibleControlNames = PoseAssets[0].Get()->Pose.GetControlNames();
247   Перебор — for (FName& ControlName : PossibleControlNames)
249     Объявляет — int32 Index = 1;
250     Цикл — for (; Index < PoseAssets.Num(); ++Index)
252       Если (PoseAssets[Index].Get()->Pose.ContainsName(ControlName) == false)
254         Выходит из ближайшего цикла или switch — break;
257     Если (Index == PoseAssets.Num())
259       Вызывает CommonControlNames.Add(ControlName)
```

<a id="sym-46981"></a>

## FControlRigRenameControlsDialog::RenameControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.cpp, строка 278 · function

```
void FControlRigRenameControlsDialog::RenameControls(const TArray<UControlRigPoseAsset * > & PoseAssets)
```

AST · строки 278–295

```
280 Объявляет — const FText TitleText = NSLOCTEXT("ControlRig", "RenameControlsOnSelectedAssets", "Rename Controls On Selected Assets");
283 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(TitleText) .HasCloseButton(true) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(500.0f, 600.0f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false);
291 Объявляет — TSharedRef<SControlRigRenamePoseControls> DialogWidget = SNew(SControlRigRenamePoseControls, PoseAssets);
292 Вызывает Window->SetContent(DialogWidget)
294 Вызывает FSlateApplication::Get().AddWindow(Window)
```

<a id="sym-46982"></a>

## FControlRigRenameControlsDialog::RenameControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigRenamePoseControls.h, строка 10 · prototype

```
void FControlRigRenameControlsDialog::RenameControls(const TArray<UControlRigPoseAsset * > & PoseAssets)
```

[Разбор связанной реализации](symbols-0047.md#sym-46981)

<a id="sym-46983"></a>

## KeepFrameInRange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 40 · function

```
void KeepFrameInRange(TSharedPtr<ISequencer> & SequencerPtr,FFrameNumber & KeepFrameInRange,UMovieScene * MovieScene)
```

AST · строки 40–65

```
42 Если (MovieScene && SequencerPtr.IsValid())
45   Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = SequencerPtr->GetSubSequenceRange();
46   Объявляет — FFrameNumber StartFrame = OptionalRange.IsSet() ? OptionalRange.GetValue().GetLowerBoundValue() : MovieScene->GetPlaybackRange().GetLowerBoundValue();
47   Объявляет — FFrameNumber EndFrame = OptionalRange.IsSet() ? OptionalRange.GetValue().GetUpperBoundValue() : MovieScene->GetPlaybackRange().GetUpperBoundValue();
49   Если (EndFrame < StartFrame)
51     Объявляет — FFrameNumber Temp = StartFrame;
52     Записывает в StartFrame значение EndFrame
53     Записывает в EndFrame значение Temp
55   Объявляет — const FFrameNumber Max = (EndFrame - StartFrame) * 10;
56   Если (KeepFrameInRange < (StartFrame - Max))
58     Записывает в KeepFrameInRange значение (StartFrame - Max)
60   Иначе
60     Если (KeepFrameInRange > (EndFrame + Max))
62       Записывает в KeepFrameInRange значение (EndFrame + Max)
```

<a id="sym-46984"></a>

## SControlRigSnapper::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 67 · function

```
void SControlRigSnapper::Construct(const FArguments & InArgs)
```

AST · строки 67–283

```
69 Вызывает ClearActors()
70 Вызывает SetStartEndFrames()
73 Объявляет — UControlRigSnapSettings* SnapperSettings = GetMutableDefault<UControlRigSnapSettings>();
74 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
76 Объявляет — FDetailsViewArgs DetailsViewArgs;
77 Записывает в DetailsViewArgs.bShowOptions значение false
78 Записывает в DetailsViewArgs.bAllowSearch значение false
79 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
80 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
81 Записывает в DetailsViewArgs.bLockable значение false
82 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
83 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
84 Записывает в DetailsViewArgs.ViewIdentifier значение "ControlRigSnapper"
86 Записывает в SnapperDetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
87 Вызывает SnapperDetailsView->SetObject(SnapperSettings)
90 Операция — ChildSlot [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .Padding(0.0f) [ SNew(STextBlock) .Text(LOCTEXT("Children", "Children")) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FMargin(10.0f, 2.0f, 10.0f, 2.0f)) .OnClicked(this, &SControlRigSnapper::OnActorToSnapClicked) [ SNew(STextBlock) .ToolTipText(LOCTEXT("ActorToSnapTooltip","Select child object(s) you want to snap over the interval range")) .Text_Lambda([this]() { return GetActorToSnapText(); }) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(10.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .Padding(0.0f) [ SNew(STextBlock) .Text(LOCTEXT("Parent", "Parent")) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FMargin(10.0f, 2.0f, 10.0f, 2.0f)) .OnClicked(this, &SControlRigSnapper::OnParentToSnapToClicked) [ SNew(STextBlock) .ToolTipText(LOCTEXT("ParentToSnapTooltip", "Select parent object you want children to snap to. If one is not selected it will snap to World Location at the start.")) .Text_Lambda([this]() { return GetParentToSnapText(); }) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f) .VAlign(VAlign_Center) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FMargin(10.0f, 2.0f, 10.0f, 2.0f)) .OnClicked(this, &SControlRigSnapper::OnStartFrameClicked) [ SNew(SEditableTextBox) .ToolTipText(LOCTEXT("GetStartFrameTooltip", "Set first frame to snap")) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type TextCommitType) { TSharedPtr<ISequencer> SequencerPtr = Snapper.GetSequencer().Pin(); if (SequencerPtr.IsValid() && SequencerPtr->GetFocusedMovieSceneSequence()) { TOptional<double> NewFrameTime = SequencerPtr->GetNumericTypeInterface()->FromString(InText.ToString(), 0); if (NewFrameTime.IsSet()) { StartFrame = FFrameNumber((int32)NewFrameTime.GetValue()); KeepFrameInRange(SequencerPtr, StartFrame, SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene()); } } }) .Text_Lambda([this]() { return GetStartFrameToSnapText(); }) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f) .VAlign(VAlign_Center) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FMargin(10.0f, 2.0f, 10.0f, 2.0f)) .OnClicked(this, &SControlRigSnapper::OnEndFrameClicked) [ SNew(SEditableTextBox) .ToolTipText(LOCTEXT("GetEndFrameTooltip", "Set end frame to snap")) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type TextCommitType) { TWeakPtr<ISequencer> Sequencer = Snapper.GetSequencer(); if (Sequencer.IsValid() && Sequencer.Pin()->GetFocusedMovieSceneSequence()) { TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); TOptional<double> NewFrameTime = SequencerPtr->GetNumericTypeInterface()->FromString(InText.ToString(), 0); if (NewFrameTime.IsSet()) { EndFrame = FFrameNumber((int32)NewFrameTime.GetValue()); KeepFrameInRange(SequencerPtr, EndFrame, SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene()); } } }) .Text_Lambda([this]() { return GetEndFrameToSnapText(); }) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SnapperDetailsView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(5.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SActionButton) .Text(LOCTEXT("SnapAnimation", "Snap Animation")) .ButtonContentPadding(FMargin(10.0f, 2.0f, 10.0f, 2.0f)) .OnClicked(this, &SControlRigSnapper::OnSnapAnimationClicked) ] ] ] ]
278 Объявляет — TWeakPtr<ISequencer> Sequencer = Snapper.GetSequencer();
279 Если (Sequencer.IsValid())
281   Вызывает Sequencer.Pin()->OnActivateSequence().AddRaw(this, &SControlRigSnapper::OnActivateSequenceChanged)
```

<a id="sym-46985"></a>

## SControlRigSnapper::Construct::__anonb866b3340102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 132 · function

```
SControlRigSnapper::Construct::__anonb866b3340102()
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [this]
133 Возвращает GetActorToSnapText()
```

<a id="sym-46986"></a>

## SControlRigSnapper::Construct::__anonb866b3340202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 170 · function

```
SControlRigSnapper::Construct::__anonb866b3340202()
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Возвращает GetParentToSnapText()
```

<a id="sym-46987"></a>

## SControlRigSnapper::Construct::__anonb866b3340302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 197 · function

```
SControlRigSnapper::Construct::__anonb866b3340302(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 197–208

```
196 Захват лямбды — [this]
198 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Snapper.GetSequencer().Pin();
199 Если (SequencerPtr.IsValid() && SequencerPtr->GetFocusedMovieSceneSequence())
201   Объявляет — TOptional<double> NewFrameTime = SequencerPtr->GetNumericTypeInterface()->FromString(InText.ToString(), 0);
202   Если (NewFrameTime.IsSet())
204     Записывает в StartFrame значение FFrameNumber((int32)NewFrameTime.GetValue())
205     Вызывает KeepFrameInRange(SequencerPtr, StartFrame, SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
```

<a id="sym-46988"></a>

## SControlRigSnapper::Construct::__anonb866b3340402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 210 · function

```
SControlRigSnapper::Construct::__anonb866b3340402()
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [this]
211 Возвращает GetStartFrameToSnapText()
```

<a id="sym-46989"></a>

## SControlRigSnapper::Construct::__anonb866b3340502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 230 · function

```
SControlRigSnapper::Construct::__anonb866b3340502(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 230–242

```
229 Захват лямбды — [this]
231 Объявляет — TWeakPtr<ISequencer> Sequencer = Snapper.GetSequencer();
232 Если (Sequencer.IsValid() && Sequencer.Pin()->GetFocusedMovieSceneSequence())
234   Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
235   Объявляет — TOptional<double> NewFrameTime = SequencerPtr->GetNumericTypeInterface()->FromString(InText.ToString(), 0);
236   Если (NewFrameTime.IsSet())
238     Записывает в EndFrame значение FFrameNumber((int32)NewFrameTime.GetValue())
239     Вызывает KeepFrameInRange(SequencerPtr, EndFrame, SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
```

<a id="sym-46990"></a>

## SControlRigSnapper::Construct::__anonb866b3340602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 244 · function

```
SControlRigSnapper::Construct::__anonb866b3340602()
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [this]
245 Возвращает GetEndFrameToSnapText()
```

<a id="sym-46991"></a>

## SControlRigSnapper::~SControlRigSnapper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 285 · function

```
SControlRigSnapper::~SControlRigSnapper()
```

AST · строки 285–292

```
287 Объявляет — TWeakPtr<ISequencer> Sequencer = Snapper.GetSequencer();
288 Если (Sequencer.IsValid())
290   Вызывает Sequencer.Pin()->OnActivateSequence().RemoveAll(this)
```

<a id="sym-46992"></a>

## SControlRigSnapper::OnActivateSequenceChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 294 · function

```
void SControlRigSnapper::OnActivateSequenceChanged(FMovieSceneSequenceIDRef ID)
```

AST · строки 294–300

```
296 Если (!GIsTransacting)
298   Вызывает ClearActors()
```

<a id="sym-46993"></a>

## SControlRigSnapper::OnActorToSnapClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 303 · function

```
FReply SControlRigSnapper::OnActorToSnapClicked()
```

AST · строки 303–307

```
305 Записывает в ActorToSnap значение GetSelection(true)
306 Возвращает FReply::Handled()
```

<a id="sym-46994"></a>

## SControlRigSnapper::OnParentToSnapToClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 309 · function

```
FReply SControlRigSnapper::OnParentToSnapToClicked()
```

AST · строки 309–313

```
311 Записывает в ParentToSnap значение GetSelection(false)
312 Возвращает FReply::Handled()
```

<a id="sym-46995"></a>

## SControlRigSnapper::GetActorToSnapText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 315 · function

```
FText SControlRigSnapper::GetActorToSnapText()
```

AST · строки 315–323

```
317 Если (ActorToSnap.IsValid())
319   Возвращает (ActorToSnap.GetName())
322 Возвращает LOCTEXT("SelectActor", "Select Actor")
```

<a id="sym-46996"></a>

## SControlRigSnapper::GetParentToSnapText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 325 · function

```
FText SControlRigSnapper::GetParentToSnapText()
```

AST · строки 325–333

```
327 Если (ParentToSnap.IsValid())
329   Возвращает (ParentToSnap.GetName())
332 Возвращает LOCTEXT("World", "World")
```

<a id="sym-46997"></a>

## SControlRigSnapper::OnStartFrameClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 336 · function

```
FReply SControlRigSnapper::OnStartFrameClicked()
```

AST · строки 336–346

```
338 Объявляет — TWeakPtr<ISequencer> Sequencer = Snapper.GetSequencer();
339 Если (Sequencer.IsValid())
341   Объявляет — const FFrameRate TickResolution = Sequencer.Pin()->GetFocusedTickResolution();
342   Объявляет — const FFrameTime FrameTime = Sequencer.Pin()->GetLocalTime().ConvertTo(TickResolution);
343   Записывает в StartFrame значение FrameTime.GetFrame()
345 Возвращает FReply::Handled()
```

<a id="sym-46998"></a>

## SControlRigSnapper::OnEndFrameClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 348 · function

```
FReply SControlRigSnapper::OnEndFrameClicked()
```

AST · строки 348–358

```
350 Объявляет — TWeakPtr<ISequencer> Sequencer = Snapper.GetSequencer();
351 Если (Sequencer.IsValid())
353   Объявляет — const FFrameRate TickResolution = Sequencer.Pin()->GetFocusedTickResolution();
354   Объявляет — const FFrameTime FrameTime = Sequencer.Pin()->GetLocalTime().ConvertTo(TickResolution);
355   Записывает в EndFrame значение FrameTime.GetFrame()
357 Возвращает FReply::Handled()
```

<a id="sym-46999"></a>

## SControlRigSnapper::OnSnapAnimationClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 360 · function

```
FReply SControlRigSnapper::OnSnapAnimationClicked()
```

AST · строки 360–365

```
362 Объявляет — const UControlRigSnapSettings* SnapSettings = GetDefault<UControlRigSnapSettings>();
363 Вызывает Snapper.SnapIt(StartFrame, EndFrame, ActorToSnap, ParentToSnap,SnapSettings)
364 Возвращает FReply::Handled()
```

<a id="sym-47000"></a>

## SControlRigSnapper::GetStartFrameToSnapText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 367 · function

```
FText SControlRigSnapper::GetStartFrameToSnapText()
```

AST · строки 367–376

```
369 Объявляет — FText Value;
370 Объявляет — TWeakPtr<ISequencer> Sequencer = Snapper.GetSequencer();
371 Если (Sequencer.IsValid() && Sequencer.Pin()->GetFocusedMovieSceneSequence())
373   Записывает в Value значение FText::FromString(Sequencer.Pin()->GetNumericTypeInterface()->ToString(StartFrame.Value))
375 Возвращает Value
```

