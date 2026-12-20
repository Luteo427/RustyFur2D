# Записи 1075001–1076000

[По модулям](README.md) · [Предыдущий том](symbols-1075.md) · [Следующий том](symbols-1077.md)

<a id="sym-1075001"></a>

## FAnimAttributeEntry::FAnimAttributeEntry

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 38 · prototype

```
FAnimAttributeEntry::FAnimAttributeEntry(const FAnimationAttributeIdentifier & InIdentifier,const FName & InSnapshotDisplayName)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070927)

<a id="sym-1075002"></a>

## FAnimAttributeEntry::MakeTableRowWidget

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 40 · prototype

```
TSharedRef<ITableRow> FAnimAttributeEntry::MakeTableRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070928)

<a id="sym-1075003"></a>

## FAnimAttributeEntry::GetName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 42 · function

```
FName FAnimAttributeEntry::GetName() const
```

Возвращает результат Identifier.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает Identifier.GetName()
```

<a id="sym-1075004"></a>

## FAnimAttributeEntry::GetBoneName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 43 · function

```
FName FAnimAttributeEntry::GetBoneName() const
```

Возвращает результат Identifier.GetBoneName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает Identifier.GetBoneName()
```

<a id="sym-1075005"></a>

## FAnimAttributeEntry::GetBoneIndex

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 44 · function

```
int32 FAnimAttributeEntry::GetBoneIndex() const
```

Возвращает результат Identifier.GetBoneIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает Identifier.GetBoneIndex()
```

<a id="sym-1075006"></a>

## FAnimAttributeEntry::GetTypeName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 45 · function

```
FName FAnimAttributeEntry::GetTypeName() const
```

AST · строки 45–45

```
45 Возвращает CachedTypeName
```

<a id="sym-1075007"></a>

## FAnimAttributeEntry::GetScriptStruct

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 46 · function

```
UScriptStruct * FAnimAttributeEntry::GetScriptStruct() const
```

Возвращает результат Identifier.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает Identifier.GetType()
```

<a id="sym-1075008"></a>

## FAnimAttributeEntry::GetSnapshotDisplayName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 47 · function

```
FName FAnimAttributeEntry::GetSnapshotDisplayName() const
```

AST · строки 47–47

```
47 Возвращает SnapshotDisplayName
```

<a id="sym-1075009"></a>

## FAnimAttributeEntry::GetDisplayName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 49 · prototype

```
FName FAnimAttributeEntry::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070929)

<a id="sym-1075010"></a>

## FAnimAttributeEntry::GetAttributeId

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 51 · function

```
UE::Anim::FAttributeId FAnimAttributeEntry::GetAttributeId() const
```

AST · строки 51–54

```
53 Возвращает UE::Anim::FAttributeId(GetName(), FCompactPoseBoneIndex(GetBoneIndex()))
```

<a id="sym-1075011"></a>

## FAnimAttributeEntry::GetAnimationAttributeIdentifier

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 56 · function

```
const FAnimationAttributeIdentifier & FAnimAttributeEntry::GetAnimationAttributeIdentifier() const
```

Границы Ctags · строки 56–59

```
58 Возвращает Identifier
```

<a id="sym-1075012"></a>

## FAnimAttributeEntry::operator ==

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 61 · function

```
bool FAnimAttributeEntry::operator ==(const FAnimAttributeEntry & InOther) const
```

AST · строки 61–64

```
63 Возвращает Identifier == InOther.Identifier && SnapshotDisplayName == InOther.SnapshotDisplayName
```

<a id="sym-1075013"></a>

## FAnimAttributeEntry::operator !=

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 66 · function

```
bool FAnimAttributeEntry::operator !=(const FAnimAttributeEntry & InOther) const
```

AST · строки 66–69

```
68 Возвращает !(*this == InOther)
```

<a id="sym-1075014"></a>

## SAnimAttributeEntry::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 82 · function

```
SAnimAttributeEntry::SLATE_BEGIN_ARGS(SAnimAttributeEntry)
```

AST · строки 82–83

```
83 Пустое тело функции.
```

<a id="sym-1075015"></a>

## SAnimAttributeEntry::SLATE_END_ARGS

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 85 · prototype

```
SAnimAttributeEntry::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1075016"></a>

## SAnimAttributeEntry::GenerateWidgetForColumn

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 90 · prototype

```
TSharedRef<SWidget> SAnimAttributeEntry::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070931)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-1075017"></a>

## SAnimAttributeEntry::GetEntryName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 92 · prototype

```
FText SAnimAttributeEntry::GetEntryName() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070932)

<a id="sym-1075018"></a>

## SAnimAttributeEntry::GetEntryBoneName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 93 · prototype

```
FText SAnimAttributeEntry::GetEntryBoneName() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070933)

<a id="sym-1075019"></a>

## SAnimAttributeEntry::GetEntryTypeName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 94 · prototype

```
FText SAnimAttributeEntry::GetEntryTypeName() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070934)

<a id="sym-1075020"></a>

## SAnimAttributeEntry::GetEntrySnapshotDisplayName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 95 · prototype

```
FText SAnimAttributeEntry::GetEntrySnapshotDisplayName() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070935)

<a id="sym-1075021"></a>

## SAnimAttributeView::CreateValueViewWidget

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 103 · prototype

```
UE_API TSharedRef<IStructureDetailsView> SAnimAttributeView::CreateValueViewWidget()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070922)

<a id="sym-1075022"></a>

## SAnimAttributeView::MakeTableRowWidget

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 105 · prototype

```
UE_API TSharedRef<ITableRow> SAnimAttributeView::MakeTableRowWidget(TSharedPtr<FAnimAttributeEntry> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070924)

<a id="sym-1075023"></a>

## SAnimAttributeView::GetSnapshotColumnDisplayName

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 109 · prototype

```
UE_API FName SAnimAttributeView::GetSnapshotColumnDisplayName(const TArray<FName> & InSnapshotNames)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070926)

<a id="sym-1075024"></a>

## SAnimAttributeView::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 112 · function

```
SAnimAttributeView::DECLARE_DELEGATE_RetVal_OneParam(FName,FOnGetAttributeSnapshotColumnDisplayName,const TArray<FName> &)
```

Границы Ctags · строки 112–116

```
116 Пустое тело функции.
```

<a id="sym-1075025"></a>

## SAnimAttributeView::SLATE_EVENT

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 118 · prototype

```
SAnimAttributeView::SLATE_EVENT(FOnGetAttributeSnapshotColumnDisplayName,OnGetAttributeSnapshotColumnDisplayName)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
override what is displayed in the snapshot column, given a set of snapshots that contains the attribute
```

<a id="sym-1075026"></a>

## SAnimAttributeView::Construct

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 126 · prototype

```
UE_API void SAnimAttributeView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070937)

<a id="sym-1075027"></a>

## SAnimAttributeView::DisplayNewAttributeContainerSnapshots

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 128 · function

```
void SAnimAttributeView::DisplayNewAttributeContainerSnapshots(const TArray<TTuple<FName,const UE::Anim::FMeshAttributeContainer &>> & InSnapshots,const USkeletalMeshComponent * InOwningComponent)
```

AST · строки 128–215

```
132 Если (!ensure(InSnapshots.Num() != 0))
134   Вызывает ClearListView()
135   Завершает вызов без значения
139 Если (!InOwningComponent || !InOwningComponent->GetSkeletalMeshAsset())
141   Вызывает ClearListView()
142   Завершает вызов без значения
145 Если (ShouldInvalidateListViewCache(InSnapshots, InOwningComponent))
147   Записывает в CachedNumSnapshots значение InSnapshots.Num()
148   Вызывает CachedSnapshotNameIndexMap.Reset()
150   Вызывает CachedAttributeIdentifierLists.Reset(InSnapshots.Num())
151   Вызывает CachedAttributeSnapshotMap.Reset()
153   Вызывает CachedAttributeIdentifierLists.AddDefaulted( InSnapshots.Num())
155   Цикл — for (int32 SnapshotIndex = 0; SnapshotIndex < InSnapshots.Num(); SnapshotIndex++)
157     Объявляет — const TTuple<FName, const UE::Anim::FMeshAttributeContainer&> Snapshot = InSnapshots[SnapshotIndex];
158     Записывает в CachedSnapshotNameIndexMap.FindOrAdd(Snapshot.Key) значение SnapshotIndex
160     Объявляет — TTuple<FName, TArray<FAnimationAttributeIdentifier>>& CachedIdentifierList = CachedAttributeIdentifierLists[SnapshotIndex];
161     Записывает в CachedIdentifierList.Key значение Snapshot.Key
163     Объявляет — const UE::Anim::FMeshAttributeContainer& AttributeContainer = Snapshot.Value;
164     Объявляет — TArray<FAnimationAttributeIdentifier>& CachedIdentifiers = CachedIdentifierList.Value;
166     Вызывает CachedIdentifiers.AddDefaulted(AttributeContainer.Num())
168     Объявляет — const TArray<TWeakObjectPtr<UScriptStruct>>& Types = AttributeContainer.GetUniqueTypes();
170     Объявляет — int32 CachedListIdentifierIndex = 0;
171     Цикл — for (int32 TypeIndex = 0; TypeIndex < Types.Num(); TypeIndex++)
173       Объявляет — const TArray<UE::Anim::FAttributeId>& Ids = AttributeContainer.GetKeys(TypeIndex);
175       Цикл — for (int32 IdIndex = 0; IdIndex < Ids.Num(); IdIndex++)
177         Объявляет — const UE::Anim::FAttributeId& Id = Ids[IdIndex];
178         Объявляет — const FName BoneName = InOwningComponent->GetSkeletalMeshAsset()->GetRefSkeleton().GetBoneName(Id.GetIndex());
180         Объявляет — const FAnimationAttributeIdentifier Identifier( Id.GetName(), Id.GetIndex() ,BoneName, Types[TypeIndex].Get());
183         Записывает в CachedIdentifiers[CachedListIdentifierIndex] значение Identifier
185         Вызывает CachedAttributeSnapshotMap.FindOrAdd(Identifier).Add(Snapshot.Key)
187         Операция — CachedListIdentifierIndex++
193   Вызывает RefreshFilteredAttributeEntries()
196   Записывает в bShouldRefreshValueView значение true
198   Завершает вызов без значения
201 Если (SelectedAttribute.IsSet())
203   Перебор — for (const FAttributeValueView& ValueView : SelectedAttributeSnapshotValueViews)
205     Объявляет — const int32* SnapshotIndex = CachedSnapshotNameIndexMap.Find(ValueView.SnapshotName);
206     Если (ensure(SnapshotIndex) && ensure(InSnapshots.IsValidIndex(*SnapshotIndex)))
208       Объявляет — const TTuple<FName, const UE::Anim::FMeshAttributeContainer&> Snapshot = InSnapshots[*SnapshotIndex];
209       Объявляет — const UE::Anim::FMeshAttributeContainer& AttributeContainer = Snapshot.Value;
211       Вызывает ValueView.UpdateValue(AttributeContainer)
```

<a id="sym-1075028"></a>

## SAnimAttributeView::ClearListView

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 217 · prototype

```
void SAnimAttributeView::ClearListView()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075040)

<a id="sym-1075029"></a>

## SAnimAttributeView::Tick

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 219 · prototype

```
UE_API void SAnimAttributeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070946)

<a id="sym-1075030"></a>

## SAnimAttributeView::ShouldInvalidateListViewCache

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 224 · function

```
bool SAnimAttributeView::ShouldInvalidateListViewCache(const TArray<TTuple<FName,const ContainerType &>> & InSnapshots,const USkeletalMeshComponent * InOwningComponent)
```

AST · строки 224–287

```
230 Вызывает check(InOwningComponent)
232 Если (InSnapshots.Num() != CachedAttributeIdentifierLists.Num())
234   Возвращает true
237 Цикл — for (int32 SnapshotIndex = 0; SnapshotIndex < InSnapshots.Num(); SnapshotIndex++)
239   Объявляет — const TTuple<FName, const ContainerType&> Snapshot = InSnapshots[SnapshotIndex];
240   Объявляет — const TTuple<FName, TArray<FAnimationAttributeIdentifier>>& CachedIdList = CachedAttributeIdentifierLists[SnapshotIndex];
242   Если (Snapshot.Key != CachedIdList.Key)
244     Возвращает true
247   Если (Snapshot.Value.Num() != CachedIdList.Value.Num())
249     Возвращает true
253 Цикл — for (int32 SnapshotIndex = 0; SnapshotIndex < InSnapshots.Num(); SnapshotIndex++)
255   Объявляет — const TTuple<FName, const ContainerType&> Snapshot = InSnapshots[SnapshotIndex];
256   Объявляет — const TTuple<FName, TArray<FAnimationAttributeIdentifier>> CachedIdentifierList = CachedAttributeIdentifierLists[SnapshotIndex];
258   Объявляет — const ContainerType& AttributeContainer = Snapshot.Value;
259   Объявляет — const TArray<FAnimationAttributeIdentifier>& CachedIdentifiers = CachedIdentifierList.Value;
261   Объявляет — const TArray<TWeakObjectPtr<UScriptStruct>>& Types = AttributeContainer.GetUniqueTypes();
263   Объявляет — int32 CachedListIdentifierIndex = 0;
264   Цикл — for (int32 TypeIndex = 0; TypeIndex < Types.Num(); TypeIndex++)
266     Объявляет — const TArray<UE::Anim::FAttributeId>& Ids = AttributeContainer.GetKeys(TypeIndex);
268     Цикл — for (int32 IdIndex = 0; IdIndex < Ids.Num(); IdIndex++)
270       Объявляет — const UE::Anim::FAttributeId& Id = Ids[IdIndex];
271       Объявляет — const FName BoneName = InOwningComponent->GetSkeletalMeshAsset()->GetRefSkeleton().GetBoneName(Id.GetIndex());
273       Объявляет — FAnimationAttributeIdentifier Identifier( Id.GetName(), Id.GetIndex() ,BoneName, Types[TypeIndex].Get());
276       Если (!(Identifier == CachedIdentifiers[CachedListIdentifierIndex]))
278         Возвращает true
281       Операция — CachedListIdentifierIndex++
286 Возвращает false
```

<a id="sym-1075031"></a>

## SAnimAttributeView::OnSelectionChanged

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 290 · prototype

```
UE_API void SAnimAttributeView::OnSelectionChanged(TSharedPtr<FAnimAttributeEntry> InEntry,ESelectInfo::Type InSelectType)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070938)

<a id="sym-1075032"></a>

## SAnimAttributeView::OnFilterTextChanged

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 292 · prototype

```
UE_API void SAnimAttributeView::OnFilterTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070939)

<a id="sym-1075033"></a>

## SAnimAttributeView::GetSortModeForColumn

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 294 · prototype

```
UE_API EColumnSortMode::Type SAnimAttributeView::GetSortModeForColumn(FName InColumnId) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070940)

<a id="sym-1075034"></a>

## SAnimAttributeView::OnSortAttributeEntries

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 296 · prototype

```
UE_API void SAnimAttributeView::OnSortAttributeEntries(EColumnSortPriority::Type InPriority,const FName & InColumnId,EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070941)

<a id="sym-1075035"></a>

## SAnimAttributeView::ExecuteSort

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 301 · prototype

```
UE_API void SAnimAttributeView::ExecuteSort()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070942)

<a id="sym-1075036"></a>

## SAnimAttributeView::RefreshFilteredAttributeEntries

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 303 · prototype

```
UE_API void SAnimAttributeView::RefreshFilteredAttributeEntries()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070944)

<a id="sym-1075037"></a>

## SAnimAttributeView::RefreshValueView

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 305 · prototype

```
UE_API void SAnimAttributeView::RefreshValueView()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070945)

<a id="sym-1075038"></a>

## SAnimAttributeView::FAttributeValueView::FAttributeValueView

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 343 · prototype

```
SAnimAttributeView::FAttributeValueView::FAttributeValueView(FName InSnapshotName,const FAnimAttributeEntry & InSelectedAttribute)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070947)

<a id="sym-1075039"></a>

## SAnimAttributeView::FAttributeValueView::UpdateValue

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 346 · function

```
void SAnimAttributeView::FAttributeValueView::UpdateValue(const ContainerType & InAttributeContainer) const
```

AST · строки 346–357

```
348 Объявляет — const uint8* ValuePtr = InAttributeContainer.Find(SubjectAttribute.GetScriptStruct(), SubjectAttribute.GetAttributeId());
350 Если (ensure(ValuePtr))
352   Вызывает FMemory::Memcpy( StructData->GetStructMemory(), ValuePtr, StructData->GetStruct()->GetStructureSize())
```

<a id="sym-1075040"></a>

## SAnimAttributeView::ClearListView

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 370 · function

```
void SAnimAttributeView::ClearListView()
```

AST · строки 370–379

```
372 Записывает в CachedNumSnapshots значение 0
373 Вызывает CachedAttributeIdentifierLists.Reset()
374 Вызывает CachedAttributeSnapshotMap.Reset()
375 Вызывает CachedSnapshotNameIndexMap.Reset()
376 Вызывает FilteredAttributeEntries.Reset()
378 Записывает в bShouldRefreshListView значение true
```

<a id="sym-1075041"></a>

## SAnimAttributeViewer::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 383 · function

```
SAnimAttributeViewer::SLATE_BEGIN_ARGS(SAnimAttributeViewer)
```

AST · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-1075042"></a>

## SAnimAttributeViewer::SLATE_END_ARGS

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 384 · prototype

```
SAnimAttributeViewer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1075043"></a>

## SAnimAttributeViewer::~SAnimAttributeViewer

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 387 · prototype

```
SAnimAttributeViewer::~SAnimAttributeViewer()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1075044"></a>

## SAnimAttributeViewer::Tick

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 388 · prototype

```
UE_API void SAnimAttributeViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070951)

<a id="sym-1075045"></a>

## SAnimAttributeViewer::GetAnimInstance

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 391 · prototype

```
UE_API UAnimInstance * SAnimAttributeViewer::GetAnimInstance() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070950)

<a id="sym-1075046"></a>

## SAnimNotifyNode::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 39 · function

```
SAnimNotifyNode::SLATE_BEGIN_ARGS(SAnimNotifyNode)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1075047"></a>

## SAnimNotifyNode::SLATE_END_ARGS

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 40 · prototype

```
SAnimNotifyNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1075048"></a>

## SAnimNotifyNode::SetSequence

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 45 · prototype

```
UE_API void SAnimNotifyNode::SetSequence(class UAnimSequenceBase * InSequence)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071522)

Комментарий исходника

```
Set the owning Sequence
```

<a id="sym-1075049"></a>

## SAnimNotifyNode::SetAnimNotify

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 48 · prototype

```
UE_API void SAnimNotifyNode::SetAnimNotify(FAnimNotifyEvent * InAnimNotifyEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071523)

Комментарий исходника

```
Set the owning Anim Notify Event
```

<a id="sym-1075050"></a>

## SAnimNotifyNode::SetAnimSyncMarker

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 51 · prototype

```
UE_API void SAnimNotifyNode::SetAnimSyncMarker(FAnimSyncMarker * InMarker)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071524)

Комментарий исходника

```
Set the AnimSyncMarker
```

<a id="sym-1075051"></a>

## SAnimNotifyNode::SetOnNotifyNodeDragStarted

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 54 · prototype

```
UE_API void SAnimNotifyNode::SetOnNotifyNodeDragStarted(FOnNotifyNodeDragStarted InDragStarted)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071525)

Комментарий исходника

```
Set event when Drag Started
```

<a id="sym-1075052"></a>

## SAnimNotifyNode::SetOnNotifyStateHandleBeingDragged

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 57 · prototype

```
UE_API void SAnimNotifyNode::SetOnNotifyStateHandleBeingDragged(FOnNotifyStateHandleBeingDragged InHandleBeingDragged)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071526)

Комментарий исходника

```
Set event when notify state handle being dragged
```

<a id="sym-1075053"></a>

## SAnimNotifyNode::SetOnUpdatePanel

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 60 · prototype

```
UE_API void SAnimNotifyNode::SetOnUpdatePanel(FOnUpdatePanel InOnUpdatePanel)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071527)

Комментарий исходника

```
Set event when update panel
```

<a id="sym-1075054"></a>

## SAnimNotifyNode::SetPanTrackRequest

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 63 · prototype

```
UE_API void SAnimNotifyNode::SetPanTrackRequest(FPanTrackRequest InPanTrackRequest)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071528)

Комментарий исходника

```
Set event when pan track request
```

<a id="sym-1075055"></a>

## SAnimNotifyNode::SetOnTrackSelectionChanged

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 66 · prototype

```
UE_API void SAnimNotifyNode::SetOnTrackSelectionChanged(FOnTrackSelectionChanged InOnTrackSelectionChanged)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071529)

Комментарий исходника

```
Set event when track selection changes
```

<a id="sym-1075056"></a>

## SAnimNotifyNode::SetViewInputMin

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 69 · prototype

```
UE_API void SAnimNotifyNode::SetViewInputMin(TAttribute<float> InViewInputMin)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071530)

Комментарий исходника

```
Set the view input min
```

<a id="sym-1075057"></a>

## SAnimNotifyNode::SetViewInputMax

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 72 · prototype

```
UE_API void SAnimNotifyNode::SetViewInputMax(TAttribute<float> InViewInputMax)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071531)

Комментарий исходника

```
Set the view input max
```

<a id="sym-1075058"></a>

## SAnimNotifyNode::SetStateEndTimingNode

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 75 · prototype

```
UE_API void SAnimNotifyNode::SetStateEndTimingNode(TSharedPtr<SAnimTimingNode> InStateEndTimingNode)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071532)

Комментарий исходника

```
Set the state end timing node
```

<a id="sym-1075059"></a>

## SAnimNotifyNode::SetOnSnapPosition

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 78 · prototype

```
UE_API void SAnimNotifyNode::SetOnSnapPosition(FOnSnapPosition InOnSnapPosition)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071533)

Комментарий исходника

```
Set event when snapping position
```

<a id="sym-1075060"></a>

## SAnimNotifyNode::OnDragDetected

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 81 · prototype

```
UE_API FReply SAnimNotifyNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071534)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1075061"></a>

## SAnimNotifyNode::OnMouseMove

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 82 · prototype

```
UE_API FReply SAnimNotifyNode::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071549)

<a id="sym-1075062"></a>

## SAnimNotifyNode::OnMouseButtonUp

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 83 · prototype

```
UE_API FReply SAnimNotifyNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071550)

<a id="sym-1075063"></a>

## SAnimNotifyNode::Tick

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 84 · prototype

```
UE_API void SAnimNotifyNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071556)

<a id="sym-1075064"></a>

## SAnimNotifyNode::OnFocusLost

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 85 · prototype

```
UE_API void SAnimNotifyNode::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071557)

<a id="sym-1075065"></a>

## SAnimNotifyNode::SupportsKeyboardFocus

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 86 · prototype

```
UE_API bool SAnimNotifyNode::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071558)

<a id="sym-1075066"></a>

## SAnimNotifyNode::OnCursorQuery

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 87 · prototype

```
UE_API FCursorReply SAnimNotifyNode::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071559)

<a id="sym-1075067"></a>

## SAnimNotifyNode::UpdateSizeAndPosition

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 91 · prototype

```
void SAnimNotifyNode::UpdateSizeAndPosition(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071543)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1075068"></a>

## SAnimNotifyNode::GetWidgetPosition

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 92 · prototype

```
FVector2D SAnimNotifyNode::GetWidgetPosition() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071544)

<a id="sym-1075069"></a>

## SAnimNotifyNode::GetNotifyPosition

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 93 · prototype

```
FVector2D SAnimNotifyNode::GetNotifyPosition() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071545)

<a id="sym-1075070"></a>

## SAnimNotifyNode::GetNotifyPositionOffset

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 94 · prototype

```
FVector2D SAnimNotifyNode::GetNotifyPositionOffset() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071546)

<a id="sym-1075071"></a>

## SAnimNotifyNode::GetSize

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 95 · prototype

```
FVector2D SAnimNotifyNode::GetSize() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071547)

<a id="sym-1075072"></a>

## SAnimNotifyNode::HitTest

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 96 · prototype

```
bool SAnimNotifyNode::HitTest(const FGeometry & AllottedGeometry,FVector2D MouseLocalPose) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071541)

<a id="sym-1075073"></a>

## SAnimNotifyNode::DurationHandleHitTest

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 99 · prototype

```
ENotifyStateHandleHit::Type SAnimNotifyNode::DurationHandleHitTest(const FVector2D & CursorScreenPosition) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071542)

Комментарий исходника

```
Extra hit testing to decide whether or not the duration handles were hit on a state node
```

<a id="sym-1075074"></a>

## SAnimNotifyNode::GetObjectBeingDisplayed

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 101 · prototype

```
UObject * SAnimNotifyNode::GetObjectBeingDisplayed() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071538)

<a id="sym-1075075"></a>

## SAnimNotifyNode::ComputeDesiredSize

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 104 · prototype

```
UE_API FVector2D SAnimNotifyNode::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071540)

<a id="sym-1075076"></a>

## SAnimNotifyNode::OnPaint

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 105 · prototype

```
UE_API int32 SAnimNotifyNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071548)

<a id="sym-1075077"></a>

## SAnimNotifyNode::DrawHandleOffset

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 108 · prototype

```
void SAnimNotifyNode::DrawHandleOffset(const float & Offset,const float & HandleCentre,FSlateWindowElementList & OutDrawElements,int32 MarkerLayer,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FLinearColor NodeColour) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071555)

Комментарий исходника

```
Helpers to draw scrub handles and snap offsets
```

<a id="sym-1075078"></a>

## SAnimNotifyNode::DrawScrubHandle

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 109 · prototype

```
void SAnimNotifyNode::DrawScrubHandle(float ScrubHandleCentre,FSlateWindowElementList & OutDrawElements,int32 ScrubHandleID,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FLinearColor NodeColour) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071554)

<a id="sym-1075079"></a>

## SAnimNotifyNode::GetNotifyColor

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 111 · prototype

```
FLinearColor SAnimNotifyNode::GetNotifyColor() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071535)

<a id="sym-1075080"></a>

## SAnimNotifyNode::GetNotifyText

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 112 · prototype

```
FText SAnimNotifyNode::GetNotifyText() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071536)

<a id="sym-1075081"></a>

## SAnimNotifyNode::MakeNodeInterface

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 122 · function

```
void SAnimNotifyNode::MakeNodeInterface(ParamType & InParam)
```

AST · строки 122–126

```
124 Вызывает check(sizeof(InterfaceType) <= MAX_NOTIFY_NODE_OBJECT_INTERFACE_SIZE)
125 Записывает в NodeObjectInterface значение new(NodeObjectInterfaceStorage)InterfaceType(InParam)
```

<a id="sym-1075082"></a>

## SAnimNotifyNode::DropCancelled

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 128 · prototype

```
void SAnimNotifyNode::DropCancelled()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071539)

<a id="sym-1075083"></a>

## SAnimNotifyNode::GetDurationSize

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 131 · function

```
float SAnimNotifyNode::GetDurationSize() const
```

AST · строки 131–131

```
131 Возвращает NotifyDurationSizeX
```

<a id="sym-1075084"></a>

## SAnimNotifyNode::SetLastMouseDownPosition

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 134 · function

```
void SAnimNotifyNode::SetLastMouseDownPosition(const FVector2D & CursorPosition)
```

Выполняет присваивание LastMouseDownPosition из CursorPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в LastMouseDownPosition значение CursorPosition
```

<a id="sym-1075085"></a>

## SAnimNotifyNode::GetScreenPosition

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 139 · function

```
const FVector2D & SAnimNotifyNode::GetScreenPosition() const
```

Границы Ctags · строки 139–142

```
141 Возвращает ScreenPosition
```

<a id="sym-1075086"></a>

## SAnimNotifyNode::GetLastSnappedTime

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 144 · function

```
const float SAnimNotifyNode::GetLastSnappedTime() const
```

AST · строки 144–147

```
146 Возвращает LastSnappedTime
```

<a id="sym-1075087"></a>

## SAnimNotifyNode::ClearLastSnappedTime

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 149 · function

```
void SAnimNotifyNode::ClearLastSnappedTime()
```

Выполняет присваивание LastSnappedTime из -1.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в LastSnappedTime значение -1.0f
```

<a id="sym-1075088"></a>

## SAnimNotifyNode::SetLastSnappedTime

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 154 · function

```
void SAnimNotifyNode::SetLastSnappedTime(float NewSnapTime)
```

Выполняет присваивание LastSnappedTime из NewSnapTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в LastSnappedTime значение NewSnapTime
```

<a id="sym-1075089"></a>

## SAnimNotifyNode::GetNodeTooltip

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 160 · prototype

```
FText SAnimNotifyNode::GetNodeTooltip() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071537)

<a id="sym-1075090"></a>

## SAnimNotifyNode::HandleOverflowPan

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 163 · prototype

```
float SAnimNotifyNode::HandleOverflowPan(const FVector2D & ScreenCursorPos,float TrackScreenSpaceXPosition,float TrackScreenSpaceMin,float TrackScreenSpaceMax)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071553)

Комментарий исходника

```
Detects any overflow on the anim notify track and requests a track pan
```

<a id="sym-1075091"></a>

## SAnimNotifyNode::GetScrubHandleSnapPosition

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 166 · prototype

```
float SAnimNotifyNode::GetScrubHandleSnapPosition(float NotifyInputX,ENotifyStateHandleHit::Type HandleToCheck,TOptional<EAnimEventTriggerOffsets::Type> & OffsetForSnap)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071551)

Комментарий исходника

```
Finds a snap position if possible for the provided scrub handle, if it is not possible, returns -1.0f
```

<a id="sym-1075092"></a>

## SAnimNotifyNode::OnFocusReceived

Source/Editor/Persona/Public/SAnimNotifyNode.h, строка 168 · prototype

```
UE_API FReply SAnimNotifyNode::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071552)

<a id="sym-1075093"></a>

## INotifyNodeObjectInterface::MakeTooltipFromTime

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 44 · function

```
FText INotifyNodeObjectInterface::MakeTooltipFromTime(const UAnimSequenceBase * InSequence,float InSeconds,float InDuration)
```

AST · строки 44–58

```
46 Объявляет — const FText Frame = FText::AsNumber(InSequence->GetFrameAtTime(InSeconds));
47 Объявляет — const FText Seconds = FText::AsNumber(InSeconds);
49 Если (InDuration > 0.0f)
51   Объявляет — const FText Duration = FText::AsNumber(InDuration);
52   Возвращает FText::Format(LOCTEXT("NodeToolTipLong", "@ {0} sec (frame {1}) for {2} sec"), Seconds, Frame, Duration)
54 Иначе
56   Возвращает FText::Format(LOCTEXT("NodeToolTipShort", "@ {0} sec (frame {1})"), Seconds, Frame)
```

<a id="sym-1075094"></a>

## INotifyNodeObjectInterface::GetType

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 60 · prototype

```
ENotifyNodeObjectTypes::Type INotifyNodeObjectInterface::GetType() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075095"></a>

## INotifyNodeObjectInterface::GetNotifyEvent

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 61 · prototype

```
FAnimNotifyEvent * INotifyNodeObjectInterface::GetNotifyEvent()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075096"></a>

## INotifyNodeObjectInterface::GetTrackIndex

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 62 · prototype

```
int INotifyNodeObjectInterface::GetTrackIndex() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075097"></a>

## INotifyNodeObjectInterface::GetTime

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 63 · prototype

```
float INotifyNodeObjectInterface::GetTime(EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075098"></a>

## INotifyNodeObjectInterface::GetDuration

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 64 · prototype

```
float INotifyNodeObjectInterface::GetDuration()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075099"></a>

## INotifyNodeObjectInterface::GetName

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 65 · prototype

```
FName INotifyNodeObjectInterface::GetName()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075100"></a>

## INotifyNodeObjectInterface::GetEditorColor

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 66 · prototype

```
TOptional<FLinearColor> INotifyNodeObjectInterface::GetEditorColor()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075101"></a>

## INotifyNodeObjectInterface::GetNodeTooltip

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 67 · prototype

```
FText INotifyNodeObjectInterface::GetNodeTooltip(const UAnimSequenceBase * Sequence)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075102"></a>

## INotifyNodeObjectInterface::GetObjectBeingDisplayed

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 68 · prototype

```
TOptional<UObject * > INotifyNodeObjectInterface::GetObjectBeingDisplayed()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075103"></a>

## INotifyNodeObjectInterface::IsBranchingPoint

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 69 · prototype

```
bool INotifyNodeObjectInterface::IsBranchingPoint()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075104"></a>

## INotifyNodeObjectInterface::operator <

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 70 · function

```
bool INotifyNodeObjectInterface::operator <(const INotifyNodeObjectInterface & Rhs) const
```

AST · строки 70–70

```
70 Возвращает GetTime() < Rhs.GetTime()
```

<a id="sym-1075105"></a>

## INotifyNodeObjectInterface::SetTime

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 72 · prototype

```
void INotifyNodeObjectInterface::SetTime(float Time,EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075106"></a>

## INotifyNodeObjectInterface::SetDuration

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 73 · prototype

```
void INotifyNodeObjectInterface::SetDuration(float Duration)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075107"></a>

## INotifyNodeObjectInterface::HandleDrop

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 75 · prototype

```
void INotifyNodeObjectInterface::HandleDrop(class UAnimSequenceBase * Sequence,float Time,int32 TrackIndex)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075108"></a>

## INotifyNodeObjectInterface::CacheName

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 76 · prototype

```
void INotifyNodeObjectInterface::CacheName()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075109"></a>

## INotifyNodeObjectInterface::Delete

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 78 · prototype

```
void INotifyNodeObjectInterface::Delete(UAnimSequenceBase * Seq)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075110"></a>

## INotifyNodeObjectInterface::MarkForDelete

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 79 · prototype

```
void INotifyNodeObjectInterface::MarkForDelete(UAnimSequenceBase * Seq)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075111"></a>

## INotifyNodeObjectInterface::ExportForCopy

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 81 · prototype

```
void INotifyNodeObjectInterface::ExportForCopy(UAnimSequenceBase * Seq,FString & StrValue) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075112"></a>

## INotifyNodeObjectInterface::GetGuid

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 83 · prototype

```
FGuid INotifyNodeObjectInterface::GetGuid() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1075113"></a>

## FNotifyNodeInterface::FNotifyNodeInterface

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 96 · function

```
FNotifyNodeInterface::FNotifyNodeInterface(FAnimNotifyEvent * InAnimNotifyEvent)
```

AST · строки 96–96

```
96 Инициализирует — : NotifyEvent(InAnimNotifyEvent), Guid(NotifyEvent->Guid)
96 Пустое тело функции.
```

<a id="sym-1075114"></a>

## FNotifyNodeInterface::GetType

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 97 · function

```
ENotifyNodeObjectTypes::Type FNotifyNodeInterface::GetType() const
```

AST · строки 97–97

```
97 Возвращает ENotifyNodeObjectTypes::NOTIFY
```

<a id="sym-1075115"></a>

## FNotifyNodeInterface::GetNotifyEvent

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 98 · function

```
FAnimNotifyEvent * FNotifyNodeInterface::GetNotifyEvent()
```

AST · строки 98–98

```
98 Возвращает NotifyEvent
```

<a id="sym-1075116"></a>

## FNotifyNodeInterface::GetTrackIndex

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 99 · function

```
int FNotifyNodeInterface::GetTrackIndex() const
```

AST · строки 99–99

```
99 Возвращает NotifyEvent->TrackIndex
```

<a id="sym-1075117"></a>

## FNotifyNodeInterface::GetTime

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 100 · function

```
float FNotifyNodeInterface::GetTime(EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute) const
```

Возвращает результат NotifyEvent->GetTime с аргументами ReferenceFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает NotifyEvent->GetTime(ReferenceFrame)
```

<a id="sym-1075118"></a>

## FNotifyNodeInterface::GetDuration

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 101 · function

```
float FNotifyNodeInterface::GetDuration()
```

Возвращает результат NotifyEvent->GetDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает NotifyEvent->GetDuration()
```

<a id="sym-1075119"></a>

## FNotifyNodeInterface::GetName

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 102 · function

```
FName FNotifyNodeInterface::GetName()
```

AST · строки 102–102

```
102 Возвращает CachedNotifyName
```

<a id="sym-1075120"></a>

## FNotifyNodeInterface::IsBranchingPoint

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 103 · function

```
bool FNotifyNodeInterface::IsBranchingPoint()
```

Возвращает результат NotifyEvent->IsBranchingPoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает NotifyEvent->IsBranchingPoint()
```

<a id="sym-1075121"></a>

## FNotifyNodeInterface::GetEditorColor

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 104 · function

```
TOptional<FLinearColor> FNotifyNodeInterface::GetEditorColor()
```

AST · строки 104–116

```
106 Объявляет — TOptional<FLinearColor> ReturnColour;
107 Если (NotifyEvent->Notify)
109   Записывает в ReturnColour значение NotifyEvent->Notify->GetEditorColor()
111 Иначе
111   Если (NotifyEvent->NotifyStateClass)
113     Записывает в ReturnColour значение NotifyEvent->NotifyStateClass->GetEditorColor()
115 Возвращает ReturnColour
```

<a id="sym-1075122"></a>

## FNotifyNodeInterface::GetNodeTooltip

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 118 · function

```
FText FNotifyNodeInterface::GetNodeTooltip(const UAnimSequenceBase * Sequence)
```

AST · строки 118–139

```
120 Объявляет — FText ToolTipText = MakeTooltipFromTime(Sequence, NotifyEvent->GetTime(), NotifyEvent->GetDuration());
122 Если (NotifyEvent->IsBranchingPoint())
124   Записывает в ToolTipText значение FText::Format(LOCTEXT("AnimNotify_ToolTipBranchingPoint", "{0} (BranchingPoint)"), ToolTipText)
127 Объявляет — UObject* NotifyToDisplayClassOf = NotifyEvent->Notify;
128 Если (NotifyToDisplayClassOf == nullptr)
130   Записывает в NotifyToDisplayClassOf значение NotifyEvent->NotifyStateClass
133 Если (NotifyToDisplayClassOf != nullptr)
135   Записывает в ToolTipText значение FText::Format(LOCTEXT("AnimNotify_ToolTipNotifyClass", "{0}\nClass: {1}"), ToolTipText, NotifyToDisplayClassOf->GetClass()->GetDisplayNameText())
138 Возвращает ToolTipText
```

<a id="sym-1075123"></a>

## FNotifyNodeInterface::GetObjectBeingDisplayed

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 141 · function

```
TOptional<UObject * > FNotifyNodeInterface::GetObjectBeingDisplayed()
```

AST · строки 141–153

```
143 Если (NotifyEvent->Notify)
145   Возвращает TOptional<UObject*>(NotifyEvent->Notify)
148 Если (NotifyEvent->NotifyStateClass)
150   Возвращает TOptional<UObject*>(NotifyEvent->NotifyStateClass)
152 Возвращает TOptional<UObject*>()
```

<a id="sym-1075124"></a>

## FNotifyNodeInterface::SetTime

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 155 · function

```
void FNotifyNodeInterface::SetTime(float Time,EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute)
```

Передаёт управление NotifyEvent->SetTime с аргументами Time, ReferenceFrame. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает NotifyEvent->SetTime(Time, ReferenceFrame)
```

<a id="sym-1075125"></a>

## FNotifyNodeInterface::SetDuration

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 156 · function

```
void FNotifyNodeInterface::SetDuration(float Duration)
```

Передаёт управление NotifyEvent->SetDuration с аргументами Duration. Сам вызов записан как отдельная инструкция.

AST · строки 156–156

```
156 Вызывает NotifyEvent->SetDuration(Duration)
```

<a id="sym-1075126"></a>

## FNotifyNodeInterface::HandleDrop

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 158 · function

```
void FNotifyNodeInterface::HandleDrop(class UAnimSequenceBase * Sequence,float Time,int32 TrackIndex)
```

AST · строки 158–176

```
160 Объявляет — float EventDuration = NotifyEvent->GetDuration();
162 Вызывает NotifyEvent->Link(Sequence, Time, NotifyEvent->GetSlotIndex())
163 Вызывает NotifyEvent->RefreshTriggerOffset(Sequence->CalculateOffsetForNotify(NotifyEvent->GetTime()))
165 Если (EventDuration > 0.0f)
167   Вызывает NotifyEvent->EndLink.Link(Sequence, NotifyEvent->GetTime() + EventDuration, NotifyEvent->GetSlotIndex())
168   Вызывает NotifyEvent->RefreshEndTriggerOffset(Sequence->CalculateOffsetForNotify(NotifyEvent->EndLink.GetTime()))
170 Иначе
172   Записывает в NotifyEvent->EndTriggerTimeOffset значение 0.0f
175 Записывает в NotifyEvent->TrackIndex значение TrackIndex
```

<a id="sym-1075127"></a>

## FNotifyNodeInterface::CacheName

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 178 · function

```
void FNotifyNodeInterface::CacheName()
```

AST · строки 178–192

```
180 Если (NotifyEvent->Notify)
182   Записывает в CachedNotifyName значение FName(*NotifyEvent->Notify->GetNotifyName())
184 Иначе
184   Если (NotifyEvent->NotifyStateClass)
186     Записывает в CachedNotifyName значение FName(*NotifyEvent->NotifyStateClass->GetNotifyName())
188   Иначе
190     Записывает в CachedNotifyName значение NotifyEvent->NotifyName
```

<a id="sym-1075128"></a>

## FNotifyNodeInterface::Delete

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 194 · function

```
void FNotifyNodeInterface::Delete(UAnimSequenceBase * Seq)
```

AST · строки 194–206

```
196 Цикл — for (int32 I = 0; I < Seq->Notifies.Num(); ++I)
198   Если (NotifyEvent == &(Seq->Notifies[I]))
200     Вызывает Seq->Notifies.RemoveAt(I)
201     Вызывает Seq->PostEditChange()
202     Вызывает Seq->MarkPackageDirty()
203     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1075129"></a>

## FNotifyNodeInterface::MarkForDelete

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 209 · function

```
void FNotifyNodeInterface::MarkForDelete(UAnimSequenceBase * Seq)
```

AST · строки 209–219

```
211 Цикл — for (int32 I = 0; I < Seq->Notifies.Num(); ++I)
213   Если (NotifyEvent == &(Seq->Notifies[I]))
215     Записывает в Seq->Notifies[I].Guid значение FGuid()
216     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1075130"></a>

## FNotifyNodeInterface::ExportForCopy

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 221 · function

```
void FNotifyNodeInterface::ExportForCopy(UAnimSequenceBase * Seq,FString & StrValue) const
```

AST · строки 221–241

```
223 Объявляет — int32 Index = INDEX_NONE;
224 Цикл — for (int32 NotifyIdx = 0; NotifyIdx < Seq->Notifies.Num(); ++NotifyIdx)
226   Если (NotifyEvent == &Seq->Notifies[NotifyIdx])
228     Записывает в Index значение NotifyIdx
229     Выходит из ближайшего цикла или switch — break;
233 Вызывает check(Index != INDEX_NONE)
235 Объявляет — FArrayProperty* ArrayProperty = NULL;
236 Объявляет — uint8* PropertyData = Seq->FindNotifyPropertyData(Index, ArrayProperty);
237 Если (PropertyData && ArrayProperty)
239   Вызывает ArrayProperty->Inner->ExportTextItem_Direct(StrValue, PropertyData, PropertyData, Seq, PPF_Copy)
```

<a id="sym-1075131"></a>

## FNotifyNodeInterface::GetGuid

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 243 · function

```
FGuid FNotifyNodeInterface::GetGuid() const
```

AST · строки 243–246

```
245 Возвращает Guid
```

<a id="sym-1075132"></a>

## FNotifyNodeInterface::RemoveInvalidNotifies

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 248 · function

```
void FNotifyNodeInterface::RemoveInvalidNotifies(UAnimSequenceBase * SeqBase)
```

AST · строки 248–253

```
250 Вызывает SeqBase->Notifies.RemoveAll([](const FAnimNotifyEvent& InNotifyEvent) { return !InNotifyEvent.Guid.IsValid(); })
251 Вызывает SeqBase->PostEditChange()
252 Вызывает SeqBase->MarkPackageDirty()
```

<a id="sym-1075133"></a>

## FNotifyNodeInterface::RemoveInvalidNotifies::__anonc943632e0102

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 250 · function

```
FNotifyNodeInterface::RemoveInvalidNotifies::__anonc943632e0102(const FAnimNotifyEvent& InNotifyEvent)
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — []
250 Возвращает !InNotifyEvent.Guid.IsValid()
```

<a id="sym-1075134"></a>

## FSyncMarkerNodeInterface::FSyncMarkerNodeInterface

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 263 · function

```
FSyncMarkerNodeInterface::FSyncMarkerNodeInterface(FAnimSyncMarker * InSyncMarker)
```

AST · строки 263–263

```
263 Инициализирует — : SyncMarker(InSyncMarker), Guid(SyncMarker->Guid)
263 Пустое тело функции.
```

<a id="sym-1075135"></a>

## FSyncMarkerNodeInterface::GetType

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 264 · function

```
ENotifyNodeObjectTypes::Type FSyncMarkerNodeInterface::GetType() const
```

AST · строки 264–264

```
264 Возвращает ENotifyNodeObjectTypes::SYNC_MARKER
```

<a id="sym-1075136"></a>

## FSyncMarkerNodeInterface::GetNotifyEvent

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 265 · function

```
FAnimNotifyEvent * FSyncMarkerNodeInterface::GetNotifyEvent()
```

AST · строки 265–265

```
265 Возвращает NULL
```

<a id="sym-1075137"></a>

## FSyncMarkerNodeInterface::GetTrackIndex

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 266 · function

```
int FSyncMarkerNodeInterface::GetTrackIndex() const
```

AST · строки 266–266

```
266 Возвращает SyncMarker->TrackIndex
```

<a id="sym-1075138"></a>

## FSyncMarkerNodeInterface::GetTime

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 267 · function

```
float FSyncMarkerNodeInterface::GetTime(EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute) const
```

AST · строки 267–267

```
267 Возвращает SyncMarker->Time
```

<a id="sym-1075139"></a>

## FSyncMarkerNodeInterface::GetDuration

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 268 · function

```
float FSyncMarkerNodeInterface::GetDuration()
```

AST · строки 268–268

```
268 Возвращает 0.f
```

<a id="sym-1075140"></a>

## FSyncMarkerNodeInterface::GetName

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 269 · function

```
FName FSyncMarkerNodeInterface::GetName()
```

AST · строки 269–269

```
269 Возвращает SyncMarker->MarkerName
```

<a id="sym-1075141"></a>

## FSyncMarkerNodeInterface::IsBranchingPoint

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 270 · function

```
bool FSyncMarkerNodeInterface::IsBranchingPoint()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–270

```
270 Возвращает false
```

<a id="sym-1075142"></a>

## FSyncMarkerNodeInterface::GetEditorColor

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 271 · function

```
TOptional<FLinearColor> FSyncMarkerNodeInterface::GetEditorColor()
```

AST · строки 271–281

```
277 Объявляет — const uint8 Saturation = 255;
278 Объявляет — const uint8 Luminosity = 255;
279 Объявляет — const uint8 Hue = (uint8)GetTypeHash(SyncMarker->MarkerName.ToString()) * 157;
280 Возвращает FLinearColor::MakeFromHSV8(Hue, Saturation, Luminosity)
```

<a id="sym-1075143"></a>

## FSyncMarkerNodeInterface::GetNodeTooltip

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 283 · function

```
FText FSyncMarkerNodeInterface::GetNodeTooltip(const UAnimSequenceBase * Sequence)
```

Возвращает результат MakeTooltipFromTime с аргументами Sequence, SyncMarker->Time, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает MakeTooltipFromTime(Sequence, SyncMarker->Time, 0.f)
```

<a id="sym-1075144"></a>

## FSyncMarkerNodeInterface::GetObjectBeingDisplayed

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 288 · function

```
TOptional<UObject * > FSyncMarkerNodeInterface::GetObjectBeingDisplayed()
```

AST · строки 288–291

```
290 Возвращает TOptional<UObject*>()
```

<a id="sym-1075145"></a>

## FSyncMarkerNodeInterface::SetTime

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 293 · function

```
void FSyncMarkerNodeInterface::SetTime(float Time,EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute)
```

Выполняет присваивание SyncMarker->Time из Time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 293–293

```
293 Записывает в SyncMarker->Time значение Time
```

<a id="sym-1075146"></a>

## FSyncMarkerNodeInterface::SetDuration

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 294 · function

```
void FSyncMarkerNodeInterface::SetDuration(float Duration)
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-1075147"></a>

## FSyncMarkerNodeInterface::HandleDrop

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 296 · function

```
void FSyncMarkerNodeInterface::HandleDrop(class UAnimSequenceBase * Sequence,float Time,int32 TrackIndex)
```

AST · строки 296–300

```
298 Записывает в SyncMarker->Time значение Time
299 Записывает в SyncMarker->TrackIndex значение TrackIndex
```

<a id="sym-1075148"></a>

## FSyncMarkerNodeInterface::CacheName

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 302 · function

```
void FSyncMarkerNodeInterface::CacheName()
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-1075149"></a>

## FSyncMarkerNodeInterface::Delete

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 304 · function

```
void FSyncMarkerNodeInterface::Delete(UAnimSequenceBase * SeqBase)
```

AST · строки 304–319

```
306 Если (UAnimSequence* Seq = Cast<UAnimSequence>(SeqBase))
308   Цикл — for (int32 I = 0; I < Seq->AuthoredSyncMarkers.Num(); ++I)
310     Если (SyncMarker == &(Seq->AuthoredSyncMarkers[I]))
312       Вызывает Seq->AuthoredSyncMarkers.RemoveAt(I)
313       Вызывает Seq->PostEditChange()
314       Вызывает Seq->MarkPackageDirty()
315       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1075150"></a>

## FSyncMarkerNodeInterface::MarkForDelete

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 321 · function

```
void FSyncMarkerNodeInterface::MarkForDelete(UAnimSequenceBase * SeqBase)
```

AST · строки 321–334

```
323 Если (UAnimSequence* Seq = Cast<UAnimSequence>(SeqBase))
325   Цикл — for (int32 I = 0; I < Seq->AuthoredSyncMarkers.Num(); ++I)
327     Если (SyncMarker == &(Seq->AuthoredSyncMarkers[I]))
329       Записывает в Seq->AuthoredSyncMarkers[I].Guid значение FGuid()
330       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1075151"></a>

## FSyncMarkerNodeInterface::ExportForCopy

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 336 · function

```
void FSyncMarkerNodeInterface::ExportForCopy(UAnimSequenceBase * SeqBase,FString & StrValue) const
```

AST · строки 336–359

```
338 Если (UAnimSequence* Seq = Cast<UAnimSequence>(SeqBase))
340   Объявляет — int32 Index = INDEX_NONE;
341   Цикл — for (int32 SyncMarkerIdx = 0; SyncMarkerIdx < Seq->AuthoredSyncMarkers.Num(); ++SyncMarkerIdx)
343     Если (SyncMarker == &Seq->AuthoredSyncMarkers[SyncMarkerIdx])
345       Записывает в Index значение SyncMarkerIdx
346       Выходит из ближайшего цикла или switch — break;
350   Вызывает check(Index != INDEX_NONE)
352   Объявляет — FArrayProperty* ArrayProperty = NULL;
353   Объявляет — uint8* PropertyData = Seq->FindSyncMarkerPropertyData(Index, ArrayProperty);
354   Если (PropertyData && ArrayProperty)
356     Вызывает ArrayProperty->Inner->ExportTextItem_Direct(StrValue, PropertyData, PropertyData, Seq, PPF_Copy)
```

<a id="sym-1075152"></a>

## FSyncMarkerNodeInterface::GetGuid

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 361 · function

```
FGuid FSyncMarkerNodeInterface::GetGuid() const
```

AST · строки 361–364

```
363 Возвращает Guid
```

<a id="sym-1075153"></a>

## FSyncMarkerNodeInterface::RemoveInvalidSyncMarkers

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 366 · function

```
void FSyncMarkerNodeInterface::RemoveInvalidSyncMarkers(UAnimSequenceBase * SeqBase)
```

AST · строки 366–374

```
368 Если (UAnimSequence* Seq = Cast<UAnimSequence>(SeqBase))
370   Вызывает Seq->AuthoredSyncMarkers.RemoveAll([](const FAnimSyncMarker& InSyncMarker) { return !InSyncMarker.Guid.IsValid(); })
371   Вызывает Seq->PostEditChange()
372   Вызывает Seq->MarkPackageDirty()
```

<a id="sym-1075154"></a>

## FSyncMarkerNodeInterface::RemoveInvalidSyncMarkers::__anonc943632e0202

Source/Editor/Persona/Public/SAnimNotifyShared.h, строка 370 · function

```
FSyncMarkerNodeInterface::RemoveInvalidSyncMarkers::__anonc943632e0202(const FAnimSyncMarker& InSyncMarker)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — []
370 Возвращает !InSyncMarker.Guid.IsValid()
```

<a id="sym-1075155"></a>

## FTimingRelevantElementBase::~FTimingRelevantElementBase

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 23 · prototype

```
FTimingRelevantElementBase::~FTimingRelevantElementBase()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1075156"></a>

## FTimingRelevantElementBase::GetTypeName

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 25 · function

```
FName FTimingRelevantElementBase::GetTypeName()
```

AST · строки 25–28

```
27 Возвращает FName(TEXT("BASE"))
```

<a id="sym-1075157"></a>

## FTimingRelevantElementBase::GetElementTime

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 30 · function

```
float FTimingRelevantElementBase::GetElementTime() const
```

AST · строки 30–33

```
32 Возвращает -1.0f
```

<a id="sym-1075158"></a>

## FTimingRelevantElementBase::GetElementSortPriority

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 35 · function

```
int32 FTimingRelevantElementBase::GetElementSortPriority() const
```

AST · строки 35–38

```
37 Возвращает 0
```

<a id="sym-1075159"></a>

## FTimingRelevantElementBase::GetType

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 40 · function

```
ENotifyTimingElementType::Type FTimingRelevantElementBase::GetType()
```

AST · строки 40–43

```
42 Возвращает ENotifyTimingElementType::Max
```

<a id="sym-1075160"></a>

## FTimingRelevantElementBase::GetDescriptionItems

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 47 · function

```
void FTimingRelevantElementBase::GetDescriptionItems(TMap<FString,FText> & Items)
```

AST · строки 47–50

```
48 Пустое тело функции.
```

<a id="sym-1075161"></a>

## FTimingRelevantElementBase::Compare

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 53 · function

```
bool FTimingRelevantElementBase::Compare(const FTimingRelevantElementBase & Other)
```

AST · строки 53–61

```
55 Если (FMath::IsNearlyEqual(GetElementTime(), Other.GetElementTime(), SMALL_NUMBER))
57   Возвращает GetElementSortPriority() < Other.GetElementSortPriority()
60 Возвращает GetElementTime() < Other.GetElementTime()
```

<a id="sym-1075162"></a>

## SAnimTimingNode::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 73 · function

```
SAnimTimingNode::SLATE_BEGIN_ARGS(SAnimTimingNode)
```

AST · строки 73–77

```
74 Инициализирует — : _InElement() , _bUseTooltip(true)
76 Пустое тело функции.
```

<a id="sym-1075163"></a>

## SAnimTimingNode::SLATE_ARGUMENT

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 79 · prototype

```
SAnimTimingNode::SLATE_ARGUMENT(TSharedPtr<FTimingRelevantElementBase>,InElement)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1075164"></a>

## SAnimTimingNode::ComputeDesiredSize

Source/Editor/Persona/Public/SAnimTimingPanelShared.h, строка 85 · prototype

```
FVector2D SAnimTimingNode::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071965)

<a id="sym-1075165"></a>

## FDisplayedBoneMappingInfo::Make

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 33 · function

```
TSharedRef<FDisplayedBoneMappingInfo> FDisplayedBoneMappingInfo::Make(const FName NodeName,const FString DisplayName)
```

AST · строки 33–36

```
35 Возвращает MakeShareable(new FDisplayedBoneMappingInfo(NodeName, DisplayName))
```

<a id="sym-1075166"></a>

## FDisplayedBoneMappingInfo::GetNodeName

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 38 · function

```
FName FDisplayedBoneMappingInfo::GetNodeName() const
```

AST · строки 38–41

```
40 Возвращает Name
```

<a id="sym-1075167"></a>

## FDisplayedBoneMappingInfo::GetDisplayName

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 43 · function

```
FString FDisplayedBoneMappingInfo::GetDisplayName() const
```

AST · строки 43–46

```
45 Возвращает DisplayName
```

<a id="sym-1075168"></a>

## FDisplayedBoneMappingInfo::FDisplayedBoneMappingInfo

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 50 · function

```
FDisplayedBoneMappingInfo::FDisplayedBoneMappingInfo(const FName InNodeName,const FString InDisplayName)
```

AST · строки 50–53

```
51 Инициализирует — : Name( InNodeName ) , DisplayName( InDisplayName )
53 Пустое тело функции.
```

<a id="sym-1075169"></a>

## FDisplayedBoneMappingInfo::FDisplayedBoneMappingInfo

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 56 · function

```
FDisplayedBoneMappingInfo::FDisplayedBoneMappingInfo()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1075170"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 66 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnBoneMappingChanged,FName,FName)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBoneMappingChanged,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1075171"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 67 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FName,FOnGetBoneMapping,FName)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FOnGetBoneMapping,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1075172"></a>

## SBoneMappingListRow::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 76 · function

```
SBoneMappingListRow::SLATE_BEGIN_ARGS(SBoneMappingListRow)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1075173"></a>

## SBoneMappingListRow::SLATE_ARGUMENT

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 79 · prototype

```
SBoneMappingListRow::SLATE_ARGUMENT(FDisplayedBoneMappingInfoPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item for this row *
```

<a id="sym-1075174"></a>

## SBoneMappingListRow::GenerateWidgetForColumn

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 97 · prototype

```
TSharedRef<SWidget> SBoneMappingListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072955)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-1075175"></a>

## SBoneMappingListRow::OnBoneSelectionChanged

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 108 · prototype

```
void SBoneMappingListRow::OnBoneSelectionChanged(FName Name)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072957)

Комментарий исходника

```
Bone tree widget delegates
```

<a id="sym-1075176"></a>

## SBoneMappingListRow::OnClearButtonClicked

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 109 · prototype

```
FReply SBoneMappingListRow::OnClearButtonClicked()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072956)

<a id="sym-1075177"></a>

## SBoneMappingListRow::GetSelectedBone

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 110 · prototype

```
FName SBoneMappingListRow::GetSelectedBone(bool & bMultipleValues) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072958)

<a id="sym-1075178"></a>

## SBoneMappingListRow::GetFilterText

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 111 · prototype

```
FText SBoneMappingListRow::GetFilterText() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072959)

<a id="sym-1075179"></a>

## SBoneMappingBase::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 125 · function

```
SBoneMappingBase::SLATE_BEGIN_ARGS(SBoneMappingBase)
```

AST · строки 125–126

```
126 Пустое тело функции.
```

<a id="sym-1075180"></a>

## SBoneMappingBase::SLATE_EVENT

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 128 · prototype

```
SBoneMappingBase::SLATE_EVENT(FOnBoneMappingChanged,OnBoneMappingChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1075181"></a>

## SBoneMappingBase::OnFilterTextChanged

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 149 · prototype

```
UE_API void SBoneMappingBase::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072961)

Комментарий исходника

```
Filters the SListView when the user changes the search text box (NameFilterBox)

@param SearchText - The text the user has typed
```

<a id="sym-1075182"></a>

## SBoneMappingBase::OnFilterTextCommitted

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 159 · prototype

```
UE_API void SBoneMappingBase::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072962)

Комментарий исходника

```
Filters the SListView when the user hits enter or clears the search box
Simply calls OnFilterTextChanged

@param SearchText - The text the user has typed
@param CommitInfo - Not used
```

<a id="sym-1075183"></a>

## SBoneMappingBase::GenerateBoneMappingRow

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 169 · prototype

```
UE_API TSharedRef<ITableRow> SBoneMappingBase::GenerateBoneMappingRow(TSharedPtr<FDisplayedBoneMappingInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072963)

Комментарий исходника

```
Create a widget for an entry in the tree from an info

@param InInfo - Shared pointer to the morph target we're generating a row for
@param OwnerTable - The table that owns this row

@return A new Slate widget, containing the UI for this row
```

<a id="sym-1075184"></a>

## SBoneMappingBase::RefreshBoneMappingList

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 174 · prototype

```
UE_API void SBoneMappingBase::RefreshBoneMappingList()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072964)

Комментарий исходника

```
Handler for the delete of retarget source
```

<a id="sym-1075185"></a>

## SBoneMappingBase::GetFilterText

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 181 · function

```
FText & SBoneMappingBase::GetFilterText()
```

Границы Ctags · строки 181–181

```
181 Возвращает FilterText
```

<a id="sym-1075186"></a>

## SBoneMappingBase::PostUndo

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 196 · prototype

```
UE_API void SBoneMappingBase::PostUndo()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072965)

Комментарий исходника

```
Delegate for undo/redo transaction *
```

<a id="sym-1075187"></a>

## SBoneMappingBase::OnBoneMappingChanged

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 198 · prototype

```
UE_API void SBoneMappingBase::OnBoneMappingChanged(FName NodeName,FName BoneName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1075188"></a>

## SBoneMappingBase::GetBoneMapping

Source/Editor/Persona/Public/SBoneMappingBase.h, строка 199 · prototype

```
UE_API FName SBoneMappingBase::GetBoneMapping(FName NodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1075189"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCreateClothingRequested,FSkeletalMeshClothBuildParams &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateClothingRequested,FSkeletalMeshClothBuildParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1075190"></a>

## FClothCreateSettingsCustomization::FClothCreateSettingsCustomization

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 19 · function

```
FClothCreateSettingsCustomization::FClothCreateSettingsCustomization(TWeakObjectPtr<USkeletalMesh> InMeshPtr,bool bInIsSubImport)
```

AST · строки 19–23

```
20 Инициализирует — : bIsSubImport(bInIsSubImport) , MeshPtr(InMeshPtr) , ParamsStruct(nullptr)
23 Пустое тело функции.
```

<a id="sym-1075191"></a>

## FClothCreateSettingsCustomization::MakeInstance

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 25 · function

```
TSharedRef<IDetailCustomization> FClothCreateSettingsCustomization::MakeInstance(TWeakObjectPtr<USkeletalMesh> MeshPtr,bool bIsSubImport)
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FClothCreateSettingsCustomization(MeshPtr, bIsSubImport))
```

<a id="sym-1075192"></a>

## FClothCreateSettingsCustomization::CustomizeDetails

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 30 · prototype

```
void FClothCreateSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072977)

<a id="sym-1075193"></a>

## FClothCreateSettingsCustomization::OnGetTargetAssetMenu

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 34 · prototype

```
TSharedRef<SWidget> FClothCreateSettingsCustomization::OnGetTargetAssetMenu()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072970)

<a id="sym-1075194"></a>

## FClothCreateSettingsCustomization::GetTargetAssetText

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 35 · prototype

```
FText FClothCreateSettingsCustomization::GetTargetAssetText() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072971)

<a id="sym-1075195"></a>

## FClothCreateSettingsCustomization::OnAssetSelected

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 36 · prototype

```
void FClothCreateSettingsCustomization::OnAssetSelected(int32 InMeshClothingIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072972)

<a id="sym-1075196"></a>

## FClothCreateSettingsCustomization::OnGetTargetLodMenu

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 38 · prototype

```
TSharedRef<SWidget> FClothCreateSettingsCustomization::OnGetTargetLodMenu()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072973)

<a id="sym-1075197"></a>

## FClothCreateSettingsCustomization::GetTargetLodText

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 39 · prototype

```
FText FClothCreateSettingsCustomization::GetTargetLodText() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072974)

<a id="sym-1075198"></a>

## FClothCreateSettingsCustomization::OnLodSelected

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 40 · prototype

```
void FClothCreateSettingsCustomization::OnLodSelected(int32 InLodIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072975)

<a id="sym-1075199"></a>

## FClothCreateSettingsCustomization::CanSelectLod

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 41 · prototype

```
bool FClothCreateSettingsCustomization::CanSelectLod() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072976)

<a id="sym-1075200"></a>

## SCreateClothingSettingsPanel::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 51 · function

```
SCreateClothingSettingsPanel::SLATE_BEGIN_ARGS(SCreateClothingSettingsPanel)
```

AST · строки 51–55

```
52 Инициализирует — : _LodIndex(INDEX_NONE) , _SectionIndex(INDEX_NONE) , _bIsSubImport(false)
55 Пустое тело функции.
```

<a id="sym-1075201"></a>

## SCreateClothingSettingsPanel::SLATE_ARGUMENT

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 58 · prototype

```
SCreateClothingSettingsPanel::SLATE_ARGUMENT(FString,MeshName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Name of the mesh we're operating on
```

<a id="sym-1075202"></a>

## SCreateClothingSettingsPanel::GetCreateButtonTooltip

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 83 · prototype

```
UE_API FText SCreateClothingSettingsPanel::GetCreateButtonTooltip() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072967)

Комментарий исходника

```
Create button functionality
```

<a id="sym-1075203"></a>

## SCreateClothingSettingsPanel::CanCreateClothing

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 84 · prototype

```
UE_API bool SCreateClothingSettingsPanel::CanCreateClothing() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072968)

<a id="sym-1075204"></a>

## SCreateClothingSettingsPanel::OnCreateClicked

Source/Editor/Persona/Public/SCreateClothingSettingsPanel.h, строка 87 · prototype

```
UE_API FReply SCreateClothingSettingsPanel::OnCreateClicked()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072969)

Комментарий исходника

```
Handlers for panel buttons
```

<a id="sym-1075205"></a>

## FToolBoxSummoner::FToolBoxSummoner

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 29 · prototype

```
FToolBoxSummoner::FToolBoxSummoner(TSharedPtr<FPersonaAssetEditorToolkit> InPersonaEditorToolkit)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073076)

<a id="sym-1075206"></a>

## FToolBoxSummoner::SpawnTab

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 31 · prototype

```
TSharedRef<SDockTab> FToolBoxSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073077)

<a id="sym-1075207"></a>

## FToolBoxSummoner::CreateTabBody

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 32 · prototype

```
TSharedRef<SWidget> FToolBoxSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073079)

<a id="sym-1075208"></a>

## FToolBoxSummoner::CanSpawnTab

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 33 · prototype

```
bool FToolBoxSummoner::CanSpawnTab(const FSpawnTabArgs & SpawnArgs,TWeakPtr<FTabManager> WeakTabManager) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073080)

<a id="sym-1075209"></a>

## SPersonaToolbox::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 43 · function

```
SPersonaToolbox::SLATE_BEGIN_ARGS(SPersonaToolbox)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1075210"></a>

## SPersonaToolbox::SLATE_END_ARGS

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 44 · prototype

```
SPersonaToolbox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1075211"></a>

## SPersonaToolbox::Construct

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 48 · prototype

```
UE_API void SPersonaToolbox::Construct(const FArguments & InArgs,const TSharedRef<FPersonaAssetEditorToolkit> & InOwningEditor)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073082)

<a id="sym-1075212"></a>

## SPersonaToolbox::AttachToolkit

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 51 · prototype

```
UE_API void SPersonaToolbox::AttachToolkit(const TSharedRef<IToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073083)

Комментарий исходника

```
Called to attach a toolkit to this toolbox widget (e.g. when the mode changes).
```

<a id="sym-1075213"></a>

## SPersonaToolbox::DetachToolkit

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 54 · prototype

```
UE_API void SPersonaToolbox::DetachToolkit(const TSharedRef<IToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073084)

Комментарий исходника

```
Called to detach a toolkit from this toolbox widget (e.g. when the mode changes).
```

<a id="sym-1075214"></a>

## SPersonaToolbox::SetOwningTab

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 57 · prototype

```
UE_API void SPersonaToolbox::SetOwningTab(const TSharedRef<SDockTab> & InOwningTab)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073085)

Комментарий исходника

```
Sets the owning tab so that we can update the tab icon based on what the toolkit provides.
```

<a id="sym-1075215"></a>

## SPersonaToolbox::UpdateInlineContent

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 60 · prototype

```
UE_API void SPersonaToolbox::UpdateInlineContent(const TSharedPtr<IToolkit> & Toolkit,TSharedPtr<SWidget> InlineContent)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073086)

<a id="sym-1075216"></a>

## SPersonaToolbox::UpdatePalette

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 62 · prototype

```
UE_API void SPersonaToolbox::UpdatePalette(const TWeakPtr<FModeToolkit> & InWeakToolkit) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073087)

<a id="sym-1075217"></a>

## SPersonaToolbox::GetInlineContentHolderVisibility

Source/Editor/Persona/Public/SPersonaToolBox.h, строка 65 · prototype

```
UE_API EVisibility SPersonaToolbox::GetInlineContentHolderVisibility() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073092)

Комментарий исходника

```
Whether to show the inline content or not.
```

<a id="sym-1075218"></a>

## FSkinWeightImportOptionsCustomization::FSkinWeightImportOptionsCustomization

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 48 · function

```
FSkinWeightImportOptionsCustomization::FSkinWeightImportOptionsCustomization(USkeletalMesh * InSkeletalMesh)
```

AST · строки 48–48

```
48 Инициализирует — : WeakSkeletalMesh(InSkeletalMesh)
48 Пустое тело функции.
```

<a id="sym-1075219"></a>

## FSkinWeightImportOptionsCustomization::MakeInstance

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 49 · function

```
TSharedRef<IDetailCustomization> FSkinWeightImportOptionsCustomization::MakeInstance(USkeletalMesh * InSkeletalMesh)
```

AST · строки 49–49

```
49 Возвращает MakeShareable(new FSkinWeightImportOptionsCustomization(InSkeletalMesh))
```

<a id="sym-1075220"></a>

## FSkinWeightImportOptionsCustomization::CustomizeDetails

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 50 · prototype

```
void FSkinWeightImportOptionsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073701)

<a id="sym-1075221"></a>

## FSkinWeightImportOptionsCustomization::OnGetProfileName

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 52 · prototype

```
FText FSkinWeightImportOptionsCustomization::OnGetProfileName() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073703)

<a id="sym-1075222"></a>

## FSkinWeightImportOptionsCustomization::IsProfileNameValid

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 53 · prototype

```
const bool FSkinWeightImportOptionsCustomization::IsProfileNameValid(const FString & NewName) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073706)

<a id="sym-1075223"></a>

## FSkinWeightImportOptionsCustomization::UpdateNameRestriction

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 60 · prototype

```
void FSkinWeightImportOptionsCustomization::UpdateNameRestriction()
```

[Разбор связанной реализации](symbols-1074.md#sym-1073702)

<a id="sym-1075224"></a>

## FSkinWeightImportOptionsCustomization::OnProfileNameChanged

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 62 · prototype

```
void FSkinWeightImportOptionsCustomization::OnProfileNameChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073704)

<a id="sym-1075225"></a>

## FSkinWeightImportOptionsCustomization::OnProfileNameCommitted

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 63 · prototype

```
void FSkinWeightImportOptionsCustomization::OnProfileNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073705)

<a id="sym-1075226"></a>

## SSkinWeightProfileImportOptions::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 69 · function

```
SSkinWeightProfileImportOptions::SLATE_BEGIN_ARGS(SSkinWeightProfileImportOptions)
```

AST · строки 69–73

```
70 Инициализирует — : _ImportSettings(nullptr) , _WidgetWindow() , _SkeletalMesh()
73 Пустое тело функции.
```

<a id="sym-1075227"></a>

## SSkinWeightProfileImportOptions::Construct

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 80 · prototype

```
void SSkinWeightProfileImportOptions::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073707)

<a id="sym-1075228"></a>

## SSkinWeightProfileImportOptions::SupportsKeyboardFocus

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 81 · function

```
bool SSkinWeightProfileImportOptions::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-1075229"></a>

## SSkinWeightProfileImportOptions::OnImport

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 83 · function

```
FReply SSkinWeightProfileImportOptions::OnImport()
```

AST · строки 83–91

```
85 Записывает в bShouldImport значение true
86 Если (WidgetWindow.IsValid())
88   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
90 Возвращает FReply::Handled()
```

<a id="sym-1075230"></a>

## SSkinWeightProfileImportOptions::OnCancel

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 93 · function

```
FReply SSkinWeightProfileImportOptions::OnCancel()
```

AST · строки 93–101

```
95 Записывает в bShouldImport значение false
96 Если (WidgetWindow.IsValid())
98   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
100 Возвращает FReply::Handled()
```

<a id="sym-1075231"></a>

## SSkinWeightProfileImportOptions::OnKeyDown

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 103 · function

```
FReply SSkinWeightProfileImportOptions::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 103–111

```
105 Если (InKeyEvent.GetKey() == EKeys::Escape)
107   Возвращает OnCancel()
110 Возвращает FReply::Unhandled()
```

<a id="sym-1075232"></a>

## SSkinWeightProfileImportOptions::ShouldImport

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 113 · function

```
bool SSkinWeightProfileImportOptions::ShouldImport() const
```

AST · строки 113–116

```
115 Возвращает bShouldImport
```

<a id="sym-1075233"></a>

## SSkinWeightProfileImportOptions::SSkinWeightProfileImportOptions

Source/Editor/Persona/Public/SSkinWeightProfileImportOptions.h, строка 119 · function

```
SSkinWeightProfileImportOptions::SSkinWeightProfileImportOptions()
```

AST · строки 119–122

```
120 Инициализирует — : ImportSettings(nullptr) , bShouldImport(false)
122 Пустое тело функции.
```

<a id="sym-1075234"></a>

## FSkeletonSelectionEditMode::FSkeletonSelectionEditMode

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 26 · prototype

```
FSkeletonSelectionEditMode::FSkeletonSelectionEditMode()
```

[Разбор связанной реализации](symbols-1074.md#sym-1073936)

<a id="sym-1075235"></a>

## FSkeletonSelectionEditMode::GetCameraTarget

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 29 · prototype

```
bool FSkeletonSelectionEditMode::GetCameraTarget(FSphere & OutTarget) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073938)

Комментарий исходника

```
IPersonaEditMode interface
```

<a id="sym-1075236"></a>

## FSkeletonSelectionEditMode::GetAnimPreviewScene

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 30 · prototype

```
class:IPersonaPreviewScene & FSkeletonSelectionEditMode::GetAnimPreviewScene() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073939)

<a id="sym-1075237"></a>

## FSkeletonSelectionEditMode::GetOnScreenDebugInfo

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 31 · prototype

```
void FSkeletonSelectionEditMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073940)

<a id="sym-1075238"></a>

## FSkeletonSelectionEditMode::StartTracking

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 34 · prototype

```
bool FSkeletonSelectionEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073944)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-1075239"></a>

## FSkeletonSelectionEditMode::EndTracking

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 35 · prototype

```
bool FSkeletonSelectionEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073945)

<a id="sym-1075240"></a>

## FSkeletonSelectionEditMode::InputDelta

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 36 · prototype

```
bool FSkeletonSelectionEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073946)

<a id="sym-1075241"></a>

## FSkeletonSelectionEditMode::DrawHUD

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 37 · prototype

```
void FSkeletonSelectionEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073948)

<a id="sym-1075242"></a>

## FSkeletonSelectionEditMode::AllowWidgetMove

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 38 · prototype

```
bool FSkeletonSelectionEditMode::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-1074.md#sym-1073949)

<a id="sym-1075243"></a>

## FSkeletonSelectionEditMode::ShouldDrawWidget

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 39 · prototype

```
bool FSkeletonSelectionEditMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073951)

<a id="sym-1075244"></a>

## FSkeletonSelectionEditMode::UsesTransformWidget

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 40 · prototype

```
bool FSkeletonSelectionEditMode::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073952)

<a id="sym-1075245"></a>

## FSkeletonSelectionEditMode::UsesTransformWidget

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 41 · prototype

```
bool FSkeletonSelectionEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073953)

<a id="sym-1075246"></a>

## FSkeletonSelectionEditMode::GetWidgetLocation

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 42 · prototype

```
FVector FSkeletonSelectionEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073959)

<a id="sym-1075247"></a>

## FSkeletonSelectionEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 43 · prototype

```
bool FSkeletonSelectionEditMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073957)

<a id="sym-1075248"></a>

## FSkeletonSelectionEditMode::GetCustomInputCoordinateSystem

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 44 · prototype

```
bool FSkeletonSelectionEditMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073958)

<a id="sym-1075249"></a>

## FSkeletonSelectionEditMode::HandleClick

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 45 · prototype

```
bool FSkeletonSelectionEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073960)

<a id="sym-1075250"></a>

## FSkeletonSelectionEditMode::CanCycleWidgetMode

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 46 · prototype

```
bool FSkeletonSelectionEditMode::CanCycleWidgetMode() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073961)

<a id="sym-1075251"></a>

## FSkeletonSelectionEditMode::FrustumSelect

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 47 · prototype

```
bool FSkeletonSelectionEditMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect=true)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073962)

<a id="sym-1075252"></a>

## FSkeletonSelectionEditMode::BeginTransform

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 49 · prototype

```
bool FSkeletonSelectionEditMode::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073942)

<a id="sym-1075253"></a>

## FSkeletonSelectionEditMode::EndTransform

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 50 · prototype

```
bool FSkeletonSelectionEditMode::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073943)

<a id="sym-1075254"></a>

## FSkeletonSelectionEditMode::GetBoneTransform

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 53 · prototype

```
FTransform FSkeletonSelectionEditMode::GetBoneTransform(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073955)

<a id="sym-1075255"></a>

## FSkeletonSelectionEditMode::GetSocketTransform

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 54 · prototype

```
FTransform FSkeletonSelectionEditMode::GetSocketTransform(const USkeletalMeshSocket * Socket) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073956)

<a id="sym-1075256"></a>

## FSkeletonSelectionEditMode::GetWorldSpaceBoneTransform

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 55 · prototype

```
FTransform FSkeletonSelectionEditMode::GetWorldSpaceBoneTransform(const FReferenceSkeleton & ReferenceSkeleton,const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073954)

<a id="sym-1075257"></a>

## FSkeletonSelectionEditMode::GetReferenceSkeletonForComponent

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 56 · prototype

```
const FReferenceSkeleton & FSkeletonSelectionEditMode::GetReferenceSkeletonForComponent(const USkeletalMeshComponent * Component) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073937)

<a id="sym-1075258"></a>

## FSkeletonSelectionEditMode::DuplicateAndSelectSocket

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 60 · prototype

```
FSelectedSocketInfo FSkeletonSelectionEditMode::DuplicateAndSelectSocket(const FSelectedSocketInfo & SocketInfoToDuplicate)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073941)

Комментарий исходника

```
Duplicates and selects a socket when we alt-drag
```

<a id="sym-1075259"></a>

## FSkeletonSelectionEditMode::IsSelectedBoneRequired

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 63 · prototype

```
bool FSkeletonSelectionEditMode::IsSelectedBoneRequired() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073950)

Комментарий исходника

```
Check whether the currently selected bone is in the required bones list
```

<a id="sym-1075260"></a>

## FSkeletonSelectionEditMode::GetDPIUnscaledSize

Source/Editor/Persona/Public/SkeletonSelectionEditMode.h, строка 66 · prototype

```
FIntPoint FSkeletonSelectionEditMode::GetDPIUnscaledSize(FViewport * Viewport,FViewportClient * Client)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073947)

Комментарий исходника

```
Unscale a viewport's size by its DPI factor
```

<a id="sym-1075261"></a>

## FSkinWeightProfileHelpers::ImportSkinWeightProfile

Source/Editor/Persona/Public/SkinWeightProfileHelpers.h, строка 14 · prototype

```
void FSkinWeightProfileHelpers::ImportSkinWeightProfile(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073998)

Комментарий исходника

```
Tries to import a new set of Skin Weights for the given Skeletal Mesh from an FBX file
```

<a id="sym-1075262"></a>

## FSkinWeightProfileHelpers::ImportSkinWeightProfileLOD

Source/Editor/Persona/Public/SkinWeightProfileHelpers.h, строка 17 · prototype

```
void FSkinWeightProfileHelpers::ImportSkinWeightProfileLOD(USkeletalMesh * InSkeletalMesh,FName ProfileName,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073999)

Комментарий исходника

```
Tries to import a new set of Skin Weights for the given Skeletal Mesh at the given LOD index from an FBX file
```

<a id="sym-1075263"></a>

## FSkinWeightProfileHelpers::ReimportSkinWeightProfileLOD

Source/Editor/Persona/Public/SkinWeightProfileHelpers.h, строка 20 · prototype

```
void FSkinWeightProfileHelpers::ReimportSkinWeightProfileLOD(USkeletalMesh * InSkeletalMesh,const FName & InProfileName,const int32 LODIndex)
```

[Разбор связанной реализации](symbols-1074.md#sym-1074000)

Комментарий исходника

```
Tries to re import the previously imported skin weights for the given Skeletal Mesh, Profile name and LOD Index
```

<a id="sym-1075264"></a>

## FSkinWeightProfileHelpers::RemoveSkinWeightProfile

Source/Editor/Persona/Public/SkinWeightProfileHelpers.h, строка 23 · prototype

```
void FSkinWeightProfileHelpers::RemoveSkinWeightProfile(USkeletalMesh * InSkeletalMesh,const FName & InProfileName)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074002)

Комментарий исходника

```
Tries to remove the previously imported skin weights for all LODs from the given Skeletal Mesh and Profile name
```

<a id="sym-1075265"></a>

## FSkinWeightProfileHelpers::RemoveSkinWeightProfileLOD

Source/Editor/Persona/Public/SkinWeightProfileHelpers.h, строка 26 · prototype

```
void FSkinWeightProfileHelpers::RemoveSkinWeightProfileLOD(USkeletalMesh * InSkeletalMesh,const FName & InProfileName,const int32 LODIndex)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074004)

Комментарий исходника

```
Tries to remove the previously imported skin weights for all LODs from the given Skeletal Mesh, Profile name and LOD index
```

<a id="sym-1075266"></a>

## FSkinWeightProfileHelpers::ClearSkinWeightProfileInstanceOverrides

Source/Editor/Persona/Public/SkinWeightProfileHelpers.h, строка 29 · prototype

```
void FSkinWeightProfileHelpers::ClearSkinWeightProfileInstanceOverrides(USkeletalMesh * InSkeletalMesh,FName InProfileName)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074006)

Комментарий исходника

```
Goes through every component using the given Skeletal Mesh and checks whether or not it currently has the Skin Weight Profile set (for either preview or at runtime)
```

<a id="sym-1075267"></a>

## FSkinWeightProfileHelpers::CopySkinWeightsToProfile

Source/Editor/Persona/Public/SkinWeightProfileHelpers.h, строка 33 · prototype

```
bool FSkinWeightProfileHelpers::CopySkinWeightsToProfile(USkeletalMesh * SourceMesh,USkeletalMesh * TargetMesh,const int32 LODIndex,const FName ProfileName)
```

Комментарий исходника

```
Creates a copy of the skin weights from SourceMesh into a Skin Weight profile as part of TargetMesh
```

<a id="sym-1075268"></a>

## FSocketDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Persona/Public/SocketDragDropOp.h, строка 21 · function

```
FSocketDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSocketDragDropOp,FDragDropOperation)
```

Границы Ctags · строки 21–45

```
26 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(this, &FSocketDragDropOp::GetIcon) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( this, &FSocketDragDropOp::GetHoverText ) ] ]
```

<a id="sym-1075269"></a>

## FSocketDragDropOp::GetHoverText

Source/Editor/Persona/Public/SocketDragDropOp.h, строка 48 · function

```
FText FSocketDragDropOp::GetHoverText() const
```

AST · строки 48–51

```
50 Возвращает FText::Format(NSLOCTEXT("SocketDragDrop", "SocketNameFmt", "Socket {0}"), FText::FromName(SocketInfo.Socket->SocketName))
```

<a id="sym-1075270"></a>

## FSocketDragDropOp::GetIcon

Source/Editor/Persona/Public/SocketDragDropOp.h, строка 54 · function

```
const FSlateBrush * FSocketDragDropOp::GetIcon() const
```

AST · строки 54–57

```
56 Возвращает CurrentIconBrush
```

<a id="sym-1075271"></a>

## FSocketDragDropOp::SetIcon

Source/Editor/Persona/Public/SocketDragDropOp.h, строка 60 · function

```
void FSocketDragDropOp::SetIcon(const FSlateBrush * InIcon)
```

Выполняет присваивание CurrentIconBrush из InIcon. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в CurrentIconBrush значение InIcon
```

<a id="sym-1075272"></a>

## FSocketDragDropOp::GetSocketInfo

Source/Editor/Persona/Public/SocketDragDropOp.h, строка 66 · function

```
FSelectedSocketInfo & FSocketDragDropOp::GetSocketInfo()
```

Границы Ctags · строки 66–66

```
66 Возвращает SocketInfo
```

<a id="sym-1075273"></a>

## FSocketDragDropOp::IsAltDrag

Source/Editor/Persona/Public/SocketDragDropOp.h, строка 69 · function

```
bool FSocketDragDropOp::IsAltDrag() const
```

Возвращает результат ModifierKeysState.IsAltDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает ModifierKeysState.IsAltDown()
```

<a id="sym-1075274"></a>

## FSocketDragDropOp::IsShiftDrag

Source/Editor/Persona/Public/SocketDragDropOp.h, строка 72 · function

```
bool FSocketDragDropOp::IsShiftDrag() const
```

Возвращает результат ModifierKeysState.IsShiftDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает ModifierKeysState.IsShiftDown()
```

<a id="sym-1075275"></a>

## FSocketDragDropOp::New

Source/Editor/Persona/Public/SocketDragDropOp.h, строка 75 · function

```
TSharedRef<FSocketDragDropOp> FSocketDragDropOp::New(FSelectedSocketInfo InSocketInfo,FModifierKeysState InModifierKeysState)
```

AST · строки 75–84

```
77 Вызывает check( InSocketInfo.Socket )
78 Объявляет — TSharedRef<FSocketDragDropOp> Operation = MakeShareable(new FSocketDragDropOp);
79 Записывает в Operation->SocketInfo значение InSocketInfo
80 Записывает в Operation->ModifierKeysState значение InModifierKeysState
81 Вызывает Operation->SetIcon( FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")) )
82 Вызывает Operation->Construct()
83 Возвращает Operation
```

<a id="sym-1075276"></a>

## FPhysicsAssetDetailsCustomization::MakeInstance

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 32 · function

```
TSharedRef<IDetailCustomization> FPhysicsAssetDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsAssetEditor> InPhysicsAssetEditor)
```

AST · строки 32–35

```
34 Возвращает MakeShared<FPhysicsAssetDetailsCustomization>(InPhysicsAssetEditor)
```

<a id="sym-1075277"></a>

## FPhysicsAssetDetailsCustomization::CustomizeDetails

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 37 · function

```
void FPhysicsAssetDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 37–61

```
39 Вызывает BindCommands()
41 Вызывает DetailLayout.HideCategory(TEXT("Profiles"))
43 Записывает в PhysicalAnimationProfilesHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPhysicsAsset, PhysicalAnimationProfiles))
44 Записывает в ConstraintProfilesHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UPhysicsAsset, ConstraintProfiles))
46 Операция — DetailLayout.EditCategory(TEXT("Physical Animation Profiles")) .AddProperty(PhysicalAnimationProfilesHandle) .CustomWidget() .WholeRowContent() [ MakePhysicalAnimationProfilesWidget() ]
54 Операция — DetailLayout.EditCategory(TEXT("Constraint Profiles")) .AddProperty(ConstraintProfilesHandle) .CustomWidget() .WholeRowContent() [ MakeConstraintProfilesWidget() ]
```

<a id="sym-1075278"></a>

## FPhysicsAssetDetailsCustomization::BindCommands

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 63 · function

```
void FPhysicsAssetDetailsCustomization::BindCommands()
```

AST · строки 63–140

```
65 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
67 Объявляет — TSharedPtr<FUICommandList> CommandList = PhysicsAssetEditorPtr.Pin()->GetToolkitCommands();
69 Вызывает CommandList->MapAction( Commands.NewPhysicalAnimationProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::NewPhysicalAnimationProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanCreateNewPhysicalAnimationProfile) )
75 Вызывает CommandList->MapAction( Commands.DuplicatePhysicalAnimationProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::DuplicatePhysicalAnimationProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanDuplicatePhysicalAnimationProfile) )
81 Вызывает CommandList->MapAction( Commands.DeleteCurrentPhysicalAnimationProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::DeleteCurrentPhysicalAnimationProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanDeleteCurrentPhysicalAnimationProfile) )
87 Вызывает CommandList->MapAction( Commands.AddBodyToPhysicalAnimationProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::AddBodyToPhysicalAnimationProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanAddBodyToPhysicalAnimationProfile) )
93 Вызывает CommandList->MapAction( Commands.RemoveBodyFromPhysicalAnimationProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::RemoveBodyFromPhysicalAnimationProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanRemoveBodyFromPhysicalAnimationProfile) )
99 Вызывает CommandList->MapAction( Commands.SelectAllBodiesInCurrentPhysicalAnimationProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentPhysicalAnimationProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentPhysicalAnimationProfile) )
105 Вызывает CommandList->MapAction( Commands.NewConstraintProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::NewConstraintProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanCreateNewConstraintProfile) )
111 Вызывает CommandList->MapAction( Commands.DuplicateConstraintProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::DuplicateConstraintProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanDuplicateConstraintProfile) )
117 Вызывает CommandList->MapAction( Commands.DeleteCurrentConstraintProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::DeleteCurrentConstraintProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanDeleteCurrentConstraintProfile) )
123 Вызывает CommandList->MapAction( Commands.AddConstraintToCurrentConstraintProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::AddConstraintToCurrentConstraintProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanAddConstraintToCurrentConstraintProfile) )
129 Вызывает CommandList->MapAction( Commands.RemoveConstraintFromCurrentConstraintProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::RemoveConstraintFromCurrentConstraintProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanRemoveConstraintFromCurrentConstraintProfile) )
135 Вызывает CommandList->MapAction( Commands.SelectAllBodiesInCurrentConstraintProfile, FExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentConstraintProfile), FCanExecuteAction::CreateSP(this, &FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentConstraintProfile) )
```

<a id="sym-1075279"></a>

## FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 142 · function

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions()
```

AST · строки 142–233

```
144 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
145 Объявляет — TSharedPtr<FUICommandList> CommandList = PhysicsAssetEditorPtr.Pin()->GetToolkitCommands();
147 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
148 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
150 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
152 Объявляет — const float MenuIconSize = FCoreStyle::Get().GetFloat("Menu.MenuIconSize", nullptr, 16.f);
154 Если (SharedData->PhysicsAsset)
156   Вызывает MenuBuilder.BeginSection("NewPhysicalAnimationProfile", LOCTEXT("PhysicsAssetEditor_NewPhysicalAnimationMenu", "New"))
158   Вызывает MenuBuilder.AddMenuEntry(Commands.NewPhysicalAnimationProfile)
160   Вызывает MenuBuilder.EndSection()
162   Вызывает MenuBuilder.BeginSection("CurrentPhysicalAnimationProfile", LOCTEXT("PhysicsAssetEditor_CurrentPhysicalAnimationMenu", "Current Profile"))
164   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PhysicsAssetEditor_RenamePhysicalAnimationMenu", "Rename"), LOCTEXT("PhysicsAssetEditor_RenamePhysicalAnimationTooltip", "Rename the Current Physical Animation Profile"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { bIsRenamePending = true; FSlateApplication::Get().SetKeyboardFocus(PhysicalAnimationProfileNameTextBox); FSlateApplication::Get().SetUserFocus(0, PhysicalAnimationProfileNameTextBox); }), FCanExecuteAction::CreateLambda([this] { return PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentPhysicalAnimationProfileName != NAME_None; })) )
180   Вызывает MenuBuilder.AddMenuEntry(Commands.DuplicatePhysicalAnimationProfile)
181   Вызывает MenuBuilder.AddMenuEntry(Commands.DeleteCurrentPhysicalAnimationProfile)
183   Вызывает MenuBuilder.EndSection()
185   Вызывает MenuBuilder.BeginSection("PhysicalAnimationProfile", LOCTEXT("PhysicsAssetEditor_PhysicalAnimationMenu", "Animation Profiles"))
187   Объявляет — TArray<FName> ProfileNames;
188   Вызывает ProfileNames.Add(NAME_None)
189   Вызывает ProfileNames.Append(SharedData->PhysicsAsset->GetPhysicalAnimationProfileNames())
192   Цикл — for(int32 ProfileIdx = ProfileNames.Num()-1; ProfileIdx > 0; --ProfileIdx)
194     Если (ProfileNames[ProfileIdx] == NAME_None)
196       Вызывает ProfileNames.RemoveAtSwap(ProfileIdx)
200   Перебор — for(FName ProfileName : ProfileNames)
202     Объявляет — FUIAction Action;
203     Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [SharedData, ProfileName]() { FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly); //Ensure focus is removed because the menu has already closed and the cached value (the one the user has typed) is going to apply to the new profile SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName = ProfileName; for(USkeletalBodySetup* BS : SharedData->PhysicsAsset->SkeletalBodySetups) { if(FPhysicalAnimationProfile* Profile = BS->FindPhysicalAnimationProfile(ProfileName)) { BS->CurrentPhysicalAnimationProfile = *Profile; } } })
216     Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda([SharedData, ProfileName]() { return (SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName == ProfileName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
221     Объявляет — TSharedRef<SWidget> PhysAnimProfileButton = SNew(STextBlock) .Text(FText::FromString(ProfileName.ToString()));
224     Вызывает MenuBuilder.AddMenuEntry(Action, PhysAnimProfileButton, NAME_None, TAttribute<FText>(), EUserInterfaceActionType::RadioButton)
228   Вызывает MenuBuilder.EndSection()
232 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1075280"></a>

## FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions::__anonf7ee32910102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 170 · function

```
FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions::__anonf7ee32910102
```

Лямбда AST · строки 170–174

```
169 Захват лямбды — [this]
171 Записывает в bIsRenamePending значение true
172 Вызывает FSlateApplication::Get().SetKeyboardFocus(PhysicalAnimationProfileNameTextBox)
173 Вызывает FSlateApplication::Get().SetUserFocus(0, PhysicalAnimationProfileNameTextBox)
```

<a id="sym-1075281"></a>

## FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions::__anonf7ee32910202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 176 · function

```
FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions::__anonf7ee32910202
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this]
177 Возвращает PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentPhysicalAnimationProfileName != NAME_None
```

<a id="sym-1075282"></a>

## FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions::__anonf7ee32910302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 204 · function

```
FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions::__anonf7ee32910302()
```

Лямбда AST · строки 204–214

```
203 Захват лямбды — [SharedData, ProfileName]
205 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly)
206 Записывает в SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName значение ProfileName
207 Перебор — for(USkeletalBodySetup* BS : SharedData->PhysicsAsset->SkeletalBodySetups)
209   Если (FPhysicalAnimationProfile* Profile = BS->FindPhysicalAnimationProfile(ProfileName))
211     Записывает в BS->CurrentPhysicalAnimationProfile значение *Profile
```

<a id="sym-1075283"></a>

## FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions::__anonf7ee32910402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 217 · function

```
FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions::__anonf7ee32910402()
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — [SharedData, ProfileName]
218 Возвращает (SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName == ProfileName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075284"></a>

## FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 235 · function

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions()
```

AST · строки 235–324

```
237 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
238 Объявляет — TSharedPtr<FUICommandList> CommandList = PhysicsAssetEditorPtr.Pin()->GetToolkitCommands();
240 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
241 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
243 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
245 Объявляет — const float MenuIconSize = FCoreStyle::Get().GetFloat("Menu.MenuIconSize", nullptr, 16.f);
247 Если (SharedData->PhysicsAsset)
249   Вызывает MenuBuilder.BeginSection("NewConstraintProfile", LOCTEXT("PhysicsAssetEditor_NewConstraintProfileMenu", "New"))
251   Вызывает MenuBuilder.AddMenuEntry(Commands.NewConstraintProfile)
253   Вызывает MenuBuilder.EndSection()
255   Вызывает MenuBuilder.BeginSection("CurrentConstraintProfile", LOCTEXT("PhysicsAssetEditor_CurrentConstraintProfileMenu", "Current Profile"))
257   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PhysicsAssetEditor_RenameConstraintMenu", "Rename"), LOCTEXT("PhysicsAssetEditor_RenameConstraintTooltip", "Rename the Current Constraint Profile"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { bIsRenamePending = true; FSlateApplication::Get().SetKeyboardFocus(ConstraintProfileNameTextBox); FSlateApplication::Get().SetUserFocus(0, ConstraintProfileNameTextBox); }), FCanExecuteAction::CreateLambda([this] { return PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentConstraintProfileName != NAME_None; })) )
274   Вызывает MenuBuilder.AddMenuEntry(Commands.DuplicateConstraintProfile)
275   Вызывает MenuBuilder.AddMenuEntry(Commands.DeleteCurrentConstraintProfile)
277   Вызывает MenuBuilder.EndSection()
279   Вызывает MenuBuilder.BeginSection("ConstraintProfiles", LOCTEXT("PhysicsAssetEditor_ConstraintProfileMenu", "Constraint Profiles"))
281   Объявляет — TArray<FName> ProfileNames;
282   Вызывает ProfileNames.Add(NAME_None)
283   Вызывает ProfileNames.Append(SharedData->PhysicsAsset->GetConstraintProfileNames())
286   Цикл — for (int32 ProfileIdx = ProfileNames.Num() - 1; ProfileIdx > 0; --ProfileIdx)
288     Если (ProfileNames[ProfileIdx] == NAME_None)
290       Вызывает ProfileNames.RemoveAtSwap(ProfileIdx)
294   Перебор — for (FName ProfileName : ProfileNames)
296     Объявляет — FUIAction Action;
297     Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda([SharedData, ProfileName]() { FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly); //Ensure focus is removed because the menu has already closed and the cached value (the one the user has typed) is going to apply to the new profile SharedData->PhysicsAsset->CurrentConstraintProfileName = ProfileName; for (UPhysicsConstraintTemplate* CS : SharedData->PhysicsAsset->ConstraintSetup) { CS->ApplyConstraintProfile(ProfileName, CS->DefaultInstance, /*DefaultIfNotFound=*/ false); //keep settings as they currently are if user wants to add to profile } SharedData->EditorSkelComp->SetConstraintProfileForAll(ProfileName, /*bDefaultIfNotFound=*/ true); })
309     Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda([SharedData, ProfileName]() { return (SharedData->PhysicsAsset->CurrentConstraintProfileName == ProfileName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
314     Объявляет — TSharedRef<SWidget> ConstraintProfileButton = SNew(STextBlock) .Text(FText::FromString(ProfileName.ToString()));
317     Вызывает MenuBuilder.AddMenuEntry(Action, ConstraintProfileButton, NAME_None, TAttribute<FText>(), EUserInterfaceActionType::RadioButton)
320   Вызывает MenuBuilder.EndSection()
323 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1075285"></a>

## FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions::__anonf7ee32910502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 263 · function

```
FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions::__anonf7ee32910502
```

Лямбда AST · строки 263–267

```
262 Захват лямбды — [this]
264 Записывает в bIsRenamePending значение true
265 Вызывает FSlateApplication::Get().SetKeyboardFocus(ConstraintProfileNameTextBox)
266 Вызывает FSlateApplication::Get().SetUserFocus(0, ConstraintProfileNameTextBox)
```

<a id="sym-1075286"></a>

## FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions::__anonf7ee32910602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 269 · function

```
FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions::__anonf7ee32910602
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [this]
270 Возвращает PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentConstraintProfileName != NAME_None
```

<a id="sym-1075287"></a>

## FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions::__anonf7ee32910702

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 298 · function

```
FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions::__anonf7ee32910702()
```

Лямбда AST · строки 298–307

```
297 Захват лямбды — [SharedData, ProfileName]
299 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly)
300 Записывает в SharedData->PhysicsAsset->CurrentConstraintProfileName значение ProfileName
301 Перебор — for (UPhysicsConstraintTemplate* CS : SharedData->PhysicsAsset->ConstraintSetup)
303   Вызывает CS->ApplyConstraintProfile(ProfileName, CS->DefaultInstance, /*DefaultIfNotFound=*/ false)
306 Вызывает SharedData->EditorSkelComp->SetConstraintProfileForAll(ProfileName, /*bDefaultIfNotFound=*/ true)
```

<a id="sym-1075288"></a>

## FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions::__anonf7ee32910802

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 310 · function

```
FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions::__anonf7ee32910802()
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [SharedData, ProfileName]
311 Возвращает (SharedData->PhysicsAsset->CurrentConstraintProfileName == ProfileName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075289"></a>

## FPhysicsAssetDetailsCustomization::HandlePhysicalAnimationProfileNameCommitted

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 326 · function

```
void FPhysicsAssetDetailsCustomization::HandlePhysicalAnimationProfileNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 326–354

```
328 Вызывает PhysicalAnimationProfileNameTextBox->SetError(FText::GetEmpty())
329 Записывает в bIsRenamePending значение false
331 Если (InCommitType != ETextCommit::OnCleared)
333   Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
335   Объявляет — int32 PhysicalAnimationProfileIndex = INDEX_NONE;
336   Вызывает SharedData->PhysicsAsset->PhysicalAnimationProfiles.Find(SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName, PhysicalAnimationProfileIndex)
337   Если (PhysicalAnimationProfileIndex != INDEX_NONE)
339     Объявляет — FName NewName = *InText.ToString();
340     Если (!SharedData->PhysicsAsset->GetPhysicalAnimationProfileNames().Contains(NewName))
342       Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PhysicalAnimationProfilesHandle->GetChildHandle(PhysicalAnimationProfileIndex);
344       Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenamePhysicalAnimationProfile", "Rename Physical Animation Profile"));
346       Объявляет — const FName OldProfileName = SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName;
348       Вызывает SharedData->PhysicsAsset->Modify()
349       Записывает в SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName значение NewName
350       Вызывает ChildHandle->SetValue( SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName)
```

<a id="sym-1075290"></a>

## FPhysicsAssetDetailsCustomization::HandleConstraintProfileNameCommitted

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 356 · function

```
void FPhysicsAssetDetailsCustomization::HandleConstraintProfileNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 356–384

```
358 Вызывает ConstraintProfileNameTextBox->SetError(FText::GetEmpty())
359 Записывает в bIsRenamePending значение false
361 Если (InCommitType != ETextCommit::OnCleared)
363   Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
365   Объявляет — int32 ConstraintProfileIndex = INDEX_NONE;
366   Вызывает SharedData->PhysicsAsset->ConstraintProfiles.Find(SharedData->PhysicsAsset->CurrentConstraintProfileName, ConstraintProfileIndex)
367   Если (ConstraintProfileIndex != INDEX_NONE)
369     Объявляет — FName NewName = *InText.ToString();
370     Если (!SharedData->PhysicsAsset->GetConstraintProfileNames().Contains(NewName))
372       Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ConstraintProfilesHandle->GetChildHandle(ConstraintProfileIndex);
374       Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameConstraintProfile", "Rename Constraint Profile"));
376       Объявляет — const FName OldProfileName = SharedData->PhysicsAsset->CurrentConstraintProfileName;
378       Вызывает SharedData->PhysicsAsset->Modify()
379       Записывает в SharedData->PhysicsAsset->CurrentConstraintProfileName значение NewName
380       Вызывает ChildHandle->SetValue(SharedData->PhysicsAsset->CurrentConstraintProfileName)
```

<a id="sym-1075291"></a>

## FPhysicsAssetDetailsCustomization::CreateProfileButton

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 386 · function

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::CreateProfileButton(const FName & InIconName,TSharedPtr<FUICommandInfo> InCommand)
```

AST · строки 386–411

```
388 Вызывает check(InCommand.IsValid())
390 Объявляет — TWeakPtr<FUICommandInfo> LocalCommandPtr = InCommand;
392 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(InCommand->GetDescription()) .IsEnabled_Lambda([this, LocalCommandPtr]() { TSharedPtr<FUICommandList> CommandList = PhysicsAssetEditorPtr.Pin()->GetToolkitCommands(); return CommandList->CanExecuteAction(LocalCommandPtr.Pin().ToSharedRef()); }) .OnClicked(FOnClicked::CreateLambda([this, LocalCommandPtr]() { TSharedPtr<FUICommandList> CommandList = PhysicsAssetEditorPtr.Pin()->GetToolkitCommands(); return CommandList->ExecuteAction(LocalCommandPtr.Pin().ToSharedRef()) ? FReply::Handled() : FReply::Unhandled(); })) .ContentPadding(0) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(InIconName)) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-1075292"></a>

## FPhysicsAssetDetailsCustomization::CreateProfileButton::__anonf7ee32910902

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 396 · function

```
FPhysicsAssetDetailsCustomization::CreateProfileButton::__anonf7ee32910902()
```

Лямбда AST · строки 396–399

```
395 Захват лямбды — [this, LocalCommandPtr]
397 Объявляет — TSharedPtr<FUICommandList> CommandList = PhysicsAssetEditorPtr.Pin()->GetToolkitCommands();
398 Возвращает CommandList->CanExecuteAction(LocalCommandPtr.Pin().ToSharedRef())
```

<a id="sym-1075293"></a>

## FPhysicsAssetDetailsCustomization::CreateProfileButton::__anonf7ee32910a02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 401 · function

```
FPhysicsAssetDetailsCustomization::CreateProfileButton::__anonf7ee32910a02()
```

Лямбда AST · строки 401–404

```
400 Захват лямбды — [this, LocalCommandPtr]
402 Объявляет — TSharedPtr<FUICommandList> CommandList = PhysicsAssetEditorPtr.Pin()->GetToolkitCommands();
403 Возвращает CommandList->ExecuteAction(LocalCommandPtr.Pin().ToSharedRef()) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1075294"></a>

## FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 413 · function

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget()
```

AST · строки 413–510

```
415 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
417 Объявляет — TWeakPtr<FPhysicsAssetEditor> LocalPhysicsAssetEditorPtr = PhysicsAssetEditorPtr;
419 Возвращает SNew(SHorizontalBox) .ToolTipText(LOCTEXT("CurrentPhysicalAnimationProfileWidgetTooltip", "Select and edit the current physical animation profile.")) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 3.0f) [ SNew(STextBlock) .Text(LOCTEXT("CurrentPhysicalAnimationProfile", "Current Profile")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0, 6, 8, 0) [ SNew(SBox) .WidthOverride(125.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions) .ButtonContent() [ SAssignNew(PhysicalAnimationProfileNameTextBox, SEditableTextBox) .Style(FAppStyle::Get(), "PhysicsAssetEditor.Profiles.EditableTextBoxStyle") .Text_Lambda([LocalPhysicsAssetEditorPtr]() { return FText::FromName(LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentPhysicalAnimationProfileName); }) .ForegroundColor_Lambda([LocalPhysicsAssetEditorPtr]() -> FSlateColor { FName ProfileName = LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentPhysicalAnimationProfileName; return (ProfileName == NAME_None) ? FStyleColors::Foreground : FStyleColors::White; }) .IsEnabled_Lambda([this]() { return bIsRenamePending; }) .OnTextChanged_Lambda([this, LocalPhysicsAssetEditorPtr](const FText& InText) { FName ProfileAsName = *InText.ToString(); if(LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentPhysicalAnimationProfileName != ProfileAsName && LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->GetPhysicalAnimationProfileNames().Contains(ProfileAsName)) { PhysicalAnimationProfileNameTextBox->SetError(FText::Format(LOCTEXT("PhysicalAnimationProfileExists", "Profile '{0}' already exists"), InText)); } else { PhysicalAnimationProfileNameTextBox->SetError(FText::GetEmpty()); } }) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &FPhysicsAssetDetailsCustomization::HandlePhysicalAnimationProfileNameCommitted)) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 7) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(0) .AutoWidth() [ CreateProfileButton("PhysicsAssetEditor.BoneAssign", Commands.AddBodyToPhysicalAnimationProfile) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(0) .AutoWidth() [ CreateProfileButton("PhysicsAssetEditor.BoneUnassign", Commands.RemoveBodyFromPhysicalAnimationProfile) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(0) .AutoWidth() [ CreateProfileButton("PhysicsAssetEditor.BoneLocate", Commands.SelectAllBodiesInCurrentPhysicalAnimationProfile) ] ] ]
```

<a id="sym-1075295"></a>

## FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget::__anonf7ee32910b02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 452 · function

```
FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget::__anonf7ee32910b02()
```

Лямбда AST · строки 452–454

```
451 Захват лямбды — [LocalPhysicsAssetEditorPtr]
453 Возвращает FText::FromName(LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentPhysicalAnimationProfileName)
```

<a id="sym-1075296"></a>

## FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget::__anonf7ee32910c02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 456 · function

```
FSlateColor FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget::__anonf7ee32910c02()
```

Лямбда AST · строки 456–460

```
455 Захват лямбды — [LocalPhysicsAssetEditorPtr]
457 Объявляет — FName ProfileName = LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentPhysicalAnimationProfileName;
459 Возвращает (ProfileName == NAME_None) ? FStyleColors::Foreground : FStyleColors::White
```

<a id="sym-1075297"></a>

## FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget::__anonf7ee32910d02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 462 · function

```
FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget::__anonf7ee32910d02()
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [this]
463 Возвращает bIsRenamePending
```

<a id="sym-1075298"></a>

## FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget::__anonf7ee32910e02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 466 · function

```
FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget::__anonf7ee32910e02(const FText& InText)
```

Лямбда AST · строки 466–477

```
465 Захват лямбды — [this, LocalPhysicsAssetEditorPtr]
467 Объявляет — FName ProfileAsName = *InText.ToString();
468 Если (LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentPhysicalAnimationProfileName != ProfileAsName && LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->GetPhysicalAnimationProfileNames().Contains(ProfileAsName))
471   Вызывает PhysicalAnimationProfileNameTextBox->SetError(FText::Format(LOCTEXT("PhysicalAnimationProfileExists", "Profile '{0}' already exists"), InText))
473 Иначе
475   Вызывает PhysicalAnimationProfileNameTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1075299"></a>

## FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 512 · function

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget()
```

AST · строки 512–609

```
514 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
516 Объявляет — TWeakPtr<FPhysicsAssetEditor> LocalPhysicsAssetEditorPtr = PhysicsAssetEditorPtr;
518 Возвращает SNew(SHorizontalBox) .ToolTipText(LOCTEXT("CurrentConstraintProfileWidgetTooltip", "Select and edit the current constraint profile.")) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 3.0f) [ SNew(STextBlock) .Text(LOCTEXT("CurrentConstraintProfile", "Current Profile")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0, 6, 8, 0) [ SNew(SBox) .WidthOverride(125.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions) .ButtonContent() [ SAssignNew(ConstraintProfileNameTextBox, SEditableTextBox) .Style(FAppStyle::Get(), "PhysicsAssetEditor.Profiles.EditableTextBoxStyle") .ForegroundColor_Lambda([LocalPhysicsAssetEditorPtr]() -> FSlateColor { FName ProfileName = LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentConstraintProfileName; return (ProfileName == NAME_None) ? FStyleColors::Foreground : FStyleColors::White; }) .Text_Lambda([LocalPhysicsAssetEditorPtr]() { return FText::FromName(LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentConstraintProfileName); }) .IsEnabled_Lambda([this]() { return bIsRenamePending; }) .OnTextChanged_Lambda([this, LocalPhysicsAssetEditorPtr](const FText& InText) { FName ProfileAsName = *InText.ToString(); if(LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentConstraintProfileName != ProfileAsName && LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->GetConstraintProfileNames().Contains(ProfileAsName)) { ConstraintProfileNameTextBox->SetError(FText::Format(LOCTEXT("ConstraintProfileExists", "Profile '{0}' already exists"), InText)); } else { ConstraintProfileNameTextBox->SetError(FText::GetEmpty()); } }) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &FPhysicsAssetDetailsCustomization::HandleConstraintProfileNameCommitted)) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 7) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(0) .AutoWidth() [ CreateProfileButton("PhysicsAssetEditor.BoneAssign", Commands.AddConstraintToCurrentConstraintProfile) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(0) .AutoWidth() [ CreateProfileButton("PhysicsAssetEditor.BoneUnassign", Commands.RemoveConstraintFromCurrentConstraintProfile) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(0) .AutoWidth() [ CreateProfileButton("PhysicsAssetEditor.BoneLocate", Commands.SelectAllBodiesInCurrentConstraintProfile) ] ] ]
```

<a id="sym-1075300"></a>

## FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget::__anonf7ee32910f02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 551 · function

```
FSlateColor FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget::__anonf7ee32910f02()
```

Лямбда AST · строки 551–555

```
550 Захват лямбды — [LocalPhysicsAssetEditorPtr]
552 Объявляет — FName ProfileName = LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentConstraintProfileName;
554 Возвращает (ProfileName == NAME_None) ? FStyleColors::Foreground : FStyleColors::White
```

<a id="sym-1075301"></a>

## FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget::__anonf7ee32911002

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 557 · function

```
FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget::__anonf7ee32911002()
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — [LocalPhysicsAssetEditorPtr]
558 Возвращает FText::FromName(LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentConstraintProfileName)
```

<a id="sym-1075302"></a>

## FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget::__anonf7ee32911102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 561 · function

```
FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget::__anonf7ee32911102()
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — [this]
562 Возвращает bIsRenamePending
```

<a id="sym-1075303"></a>

## FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget::__anonf7ee32911202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 565 · function

```
FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget::__anonf7ee32911202(const FText& InText)
```

Лямбда AST · строки 565–576

```
564 Захват лямбды — [this, LocalPhysicsAssetEditorPtr]
566 Объявляет — FName ProfileAsName = *InText.ToString();
567 Если (LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->CurrentConstraintProfileName != ProfileAsName && LocalPhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset->GetConstraintProfileNames().Contains(ProfileAsName))
570   Вызывает ConstraintProfileNameTextBox->SetError(FText::Format(LOCTEXT("ConstraintProfileExists", "Profile '{0}' already exists"), InText))
572 Иначе
574   Вызывает ConstraintProfileNameTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1075304"></a>

## FPhysicsAssetDetailsCustomization::ApplyPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 611 · function

```
void FPhysicsAssetDetailsCustomization::ApplyPhysicalAnimationProfile(FName InName)
```

AST · строки 611–623

```
613 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
614 Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
615 Записывает в SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName значение InName
616 Перебор — for(USkeletalBodySetup* BodySetup : SharedData->PhysicsAsset->SkeletalBodySetups)
618   Если (FPhysicalAnimationProfile* Profile = BodySetup->FindPhysicalAnimationProfile(InName))
620     Записывает в BodySetup->CurrentPhysicalAnimationProfile значение *Profile
```

<a id="sym-1075305"></a>

## FPhysicsAssetDetailsCustomization::NewPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 625 · function

```
void FPhysicsAssetDetailsCustomization::NewPhysicalAnimationProfile()
```

AST · строки 625–635

```
627 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddPhysicalAnimationProfile", "Add Physical Animation Profile"));
628 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PhysicalAnimationProfilesHandle->AsArray();
629 Вызывает ArrayHandle->AddItem()
632 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
633 Объявляет — FName ProfileName = SharedData->PhysicsAsset->PhysicalAnimationProfiles.Last();
634 Вызывает ApplyPhysicalAnimationProfile(ProfileName)
```

<a id="sym-1075306"></a>

## FPhysicsAssetDetailsCustomization::CanCreateNewPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 637 · function

```
bool FPhysicsAssetDetailsCustomization::CanCreateNewPhysicalAnimationProfile() const
```

AST · строки 637–640

```
639 Возвращает PhysicsAssetEditorPtr.Pin()->IsNotSimulation()
```

<a id="sym-1075307"></a>

## FPhysicsAssetDetailsCustomization::DuplicatePhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 642 · function

```
void FPhysicsAssetDetailsCustomization::DuplicatePhysicalAnimationProfile()
```

AST · строки 642–659

```
644 Объявляет — int32 PhysicalAnimationProfileIndex = INDEX_NONE;
645 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
646 Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
647 Вызывает PhysicsAsset->PhysicalAnimationProfiles.Find(PhysicsAsset->CurrentPhysicalAnimationProfileName, PhysicalAnimationProfileIndex)
648 Если (PhysicalAnimationProfileIndex != INDEX_NONE)
650   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicatePhysicalAnimationProfile", "Duplicate Physical Animation Profile"));
651   Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PhysicalAnimationProfilesHandle->AsArray();
652   Вызывает ArrayHandle->DuplicateItem(PhysicalAnimationProfileIndex)
656   Объявляет — FName ProfileName = PhysicsAsset->PhysicalAnimationProfiles[PhysicalAnimationProfileIndex];
657   Вызывает ApplyPhysicalAnimationProfile(ProfileName)
```

<a id="sym-1075308"></a>

## FPhysicsAssetDetailsCustomization::CanDuplicatePhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 661 · function

```
bool FPhysicsAssetDetailsCustomization::CanDuplicatePhysicalAnimationProfile() const
```

AST · строки 661–665

```
663 Объявляет — UPhysicsAsset* PhysicsAsset = PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset;
664 Возвращает PhysicsAssetEditorPtr.Pin()->IsNotSimulation() && PhysicsAsset->CurrentPhysicalAnimationProfileName != NAME_None
```

<a id="sym-1075309"></a>

## FPhysicsAssetDetailsCustomization::DeleteCurrentPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 667 · function

```
void FPhysicsAssetDetailsCustomization::DeleteCurrentPhysicalAnimationProfile()
```

AST · строки 667–678

```
669 Объявляет — int32 PhysicalAnimationProfileIndex = INDEX_NONE;
670 Объявляет — UPhysicsAsset* PhysicsAsset = PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset;
671 Вызывает PhysicsAsset->PhysicalAnimationProfiles.Find(PhysicsAsset->CurrentPhysicalAnimationProfileName, PhysicalAnimationProfileIndex)
672 Если (PhysicalAnimationProfileIndex != INDEX_NONE)
674   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeletePhysicalAnimationProfile", "Delete Physical Animation Profile"));
675   Вызывает PhysicalAnimationProfilesHandle->AsArray()->DeleteItem(PhysicalAnimationProfileIndex)
676   Вызывает ApplyPhysicalAnimationProfile(NAME_None)
```

<a id="sym-1075310"></a>

## FPhysicsAssetDetailsCustomization::CanDeleteCurrentPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 680 · function

```
bool FPhysicsAssetDetailsCustomization::CanDeleteCurrentPhysicalAnimationProfile() const
```

AST · строки 680–684

```
682 Объявляет — UPhysicsAsset* PhysicsAsset = PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset;
683 Возвращает PhysicsAssetEditorPtr.Pin()->IsNotSimulation() && PhysicsAsset->CurrentPhysicalAnimationProfileName != NAME_None
```

<a id="sym-1075311"></a>

## FPhysicsAssetDetailsCustomization::AddBodyToPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 686 · function

```
void FPhysicsAssetDetailsCustomization::AddBodyToPhysicalAnimationProfile()
```

AST · строки 686–706

```
688 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AssignToPhysicalAnimationProfile", "Assign To Physical Animation Profile"));
690 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
691 Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
693 Перебор — for(const FPhysicsAssetEditorSharedData::FSelection& SelectedElement : SharedData->UniqueSelectionReferencingBodies())
695   Если (USkeletalBodySetup* const BodySetup = PhysicsAsset->SkeletalBodySetups[SelectedElement.Index])
697     Вызывает BodySetup->Modify()
698     Объявляет — FName ProfileName = BodySetup->GetCurrentPhysicalAnimationProfileName();
699     Если (!BodySetup->FindPhysicalAnimationProfile(ProfileName))
701       Записывает в BodySetup->CurrentPhysicalAnimationProfile значение FPhysicalAnimationProfile()
702       Вызывает BodySetup->AddPhysicalAnimationProfile(ProfileName)
```

<a id="sym-1075312"></a>

## FPhysicsAssetDetailsCustomization::CanAddBodyToPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 708 · function

```
bool FPhysicsAssetDetailsCustomization::CanAddBodyToPhysicalAnimationProfile() const
```

AST · строки 708–743

```
710 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
711 Объявляет — TWeakPtr<FPhysicsAssetEditorSharedData> WeakSharedData = SharedData;
712 Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
714 Объявляет — auto PhysicalAnimationProfileExistsForAll = [WeakSharedData]() { if (TSharedPtr<FPhysicsAssetEditorSharedData> LocalSharedData = WeakSharedData.Pin()) { for (const FPhysicsAssetEditorSharedData::FSelection& SelectedElement : LocalSharedData->UniqueSelectionReferencingBodies()) { const int32 BodySetupIndex = SelectedElement.Index; check(LocalSharedData->PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodySetupIndex)); if (const USkeletalBodySetup* const BodySetup = LocalSharedData->PhysicsAsset->SkeletalBodySetups[BodySetupIndex]) { if (!BodySetup->FindPhysicalAnimationProfile(BodySetup->GetCurrentPhysicalAnimationProfileName())) { return false; } } else { return false; } } } return true; };
741 Объявляет — const bool bSelectedBodies = !SharedData->UniqueSelectionReferencingBodies().IsEmpty();
742 Возвращает (PhysicsAssetEditorPtr.Pin()->IsNotSimulation() && bSelectedBodies && !PhysicalAnimationProfileExistsForAll() && PhysicsAsset->CurrentPhysicalAnimationProfileName != NAME_None)
```

<a id="sym-1075313"></a>

## FPhysicsAssetDetailsCustomization::CanAddBodyToPhysicalAnimationProfile::__anonf7ee32911302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 715 · function

```
FPhysicsAssetDetailsCustomization::CanAddBodyToPhysicalAnimationProfile::__anonf7ee32911302()
```

Лямбда AST · строки 715–739

```
714 Захват лямбды — [WeakSharedData]
716 Если (TSharedPtr<FPhysicsAssetEditorSharedData> LocalSharedData = WeakSharedData.Pin())
718   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedElement : LocalSharedData->UniqueSelectionReferencingBodies())
720     Объявляет — const int32 BodySetupIndex = SelectedElement.Index;
722     Вызывает check(LocalSharedData->PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodySetupIndex))
724     Если (const USkeletalBodySetup* const BodySetup = LocalSharedData->PhysicsAsset->SkeletalBodySetups[BodySetupIndex])
726       Если (!BodySetup->FindPhysicalAnimationProfile(BodySetup->GetCurrentPhysicalAnimationProfileName()))
728         Возвращает false
731     Иначе
733       Возвращает false
738 Возвращает true
```

<a id="sym-1075314"></a>

## FPhysicsAssetDetailsCustomization::RemoveBodyFromPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 745 · function

```
void FPhysicsAssetDetailsCustomization::RemoveBodyFromPhysicalAnimationProfile()
```

AST · строки 745–760

```
747 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnassignFromPhysicalAnimationProfile", "Unassign From Physical Animation Profile"));
749 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
750 Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
752 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedElement : SharedData->UniqueSelectionReferencingBodies())
754   Если (USkeletalBodySetup* const BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedElement.Index])
756     Объявляет — FName ProfileName = BodySetup->GetCurrentPhysicalAnimationProfileName();
757     Вызывает BodySetup->RemovePhysicalAnimationProfile(ProfileName)
```

<a id="sym-1075315"></a>

## FPhysicsAssetDetailsCustomization::CanRemoveBodyFromPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 762 · function

```
bool FPhysicsAssetDetailsCustomization::CanRemoveBodyFromPhysicalAnimationProfile() const
```

AST · строки 762–787

```
764 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
765 Объявляет — TWeakPtr<FPhysicsAssetEditorSharedData> WeakSharedData = SharedData;
766 Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
768 Объявляет — auto PhysicalAnimationProfileExistsForAny = [WeakSharedData]() { if (TSharedPtr<FPhysicsAssetEditorSharedData> LocalSharedData = WeakSharedData.Pin()) { for (const FPhysicsAssetEditorSharedData::FSelection& SelectedElement : LocalSharedData->UniqueSelectionReferencingBodies()) { USkeletalBodySetup* const BodySetup = LocalSharedData->PhysicsAsset->SkeletalBodySetups[SelectedElement.Index]; if (BodySetup && BodySetup->FindPhysicalAnimationProfile(BodySetup->GetCurrentPhysicalAnimationProfileName())) { return true; } } } return false; };
785 Объявляет — const bool bSelectedBodies = !SharedData->UniqueSelectionReferencingBodies().IsEmpty();
786 Возвращает (PhysicsAssetEditorPtr.Pin()->IsNotSimulation() && bSelectedBodies && PhysicalAnimationProfileExistsForAny() && PhysicsAsset->CurrentPhysicalAnimationProfileName != NAME_None)
```

<a id="sym-1075316"></a>

## FPhysicsAssetDetailsCustomization::CanRemoveBodyFromPhysicalAnimationProfile::__anonf7ee32911402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 769 · function

```
FPhysicsAssetDetailsCustomization::CanRemoveBodyFromPhysicalAnimationProfile::__anonf7ee32911402()
```

Лямбда AST · строки 769–783

```
768 Захват лямбды — [WeakSharedData]
770 Если (TSharedPtr<FPhysicsAssetEditorSharedData> LocalSharedData = WeakSharedData.Pin())
772   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedElement : LocalSharedData->UniqueSelectionReferencingBodies())
774     Объявляет — USkeletalBodySetup* const BodySetup = LocalSharedData->PhysicsAsset->SkeletalBodySetups[SelectedElement.Index];
775     Если (BodySetup && BodySetup->FindPhysicalAnimationProfile(BodySetup->GetCurrentPhysicalAnimationProfileName()))
777       Возвращает true
782 Возвращает false
```

<a id="sym-1075317"></a>

## FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 789 · function

```
void FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentPhysicalAnimationProfile()
```

AST · строки 789–808

```
791 Объявляет — TArray<int32> NewBodiesSelection;
792 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
794 Цикл — for (int32 BSIndex = 0; BSIndex < SharedData->PhysicsAsset->SkeletalBodySetups.Num(); ++BSIndex)
796   Объявляет — const USkeletalBodySetup* BS = SharedData->PhysicsAsset->SkeletalBodySetups[BSIndex];
797   Объявляет — FName ProfileName = BS->GetCurrentPhysicalAnimationProfileName();
799   Если (BS->FindPhysicalAnimationProfile(ProfileName))
801     Вызывает NewBodiesSelection.Add(BSIndex)
805 Вызывает SharedData->SetSelectedBodies(NewBodiesSelection)
807 Завершает вызов без значения
```

<a id="sym-1075318"></a>

## FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 810 · function

```
bool FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentPhysicalAnimationProfile() const
```

AST · строки 810–814

```
812 Объявляет — UPhysicsAsset* PhysicsAsset = PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset;
813 Возвращает PhysicsAsset->CurrentPhysicalAnimationProfileName != NAME_None
```

<a id="sym-1075319"></a>

## FPhysicsAssetDetailsCustomization::ApplyConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 816 · function

```
void FPhysicsAssetDetailsCustomization::ApplyConstraintProfile(FName InName)
```

AST · строки 816–827

```
818 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
820 Записывает в SharedData->PhysicsAsset->CurrentConstraintProfileName значение InName
821 Перебор — for (UPhysicsConstraintTemplate* CS : SharedData->PhysicsAsset->ConstraintSetup)
823   Вызывает CS->ApplyConstraintProfile(InName, CS->DefaultInstance, /*DefaultIfNotFound=*/ false)
826 Вызывает SharedData->EditorSkelComp->SetConstraintProfileForAll(InName, /*bDefaultIfNotFound=*/ true)
```

<a id="sym-1075320"></a>

## FPhysicsAssetDetailsCustomization::ConstraintProfileExistsForAny

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 829 · function

```
bool FPhysicsAssetDetailsCustomization::ConstraintProfileExistsForAny() const
```

AST · строки 829–844

```
831 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
832 Объявляет — const FName ProfileName = SharedData->PhysicsAsset->CurrentConstraintProfileName;
834 Перебор — for(const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : SharedData->SelectedConstraints())
836   Объявляет — const UPhysicsConstraintTemplate* const ConstraintSetup = SharedData->PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
837   Если (ConstraintSetup && ConstraintSetup->ContainsConstraintProfile(ProfileName))
839     Возвращает true
843 Возвращает false
```

<a id="sym-1075321"></a>

## FPhysicsAssetDetailsCustomization::NewConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 846 · function

```
void FPhysicsAssetDetailsCustomization::NewConstraintProfile()
```

AST · строки 846–857

```
848 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddConstraintProfile", "Add Constraint Profile"));
849 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = ConstraintProfilesHandle->AsArray();
850 Вызывает ArrayHandle->AddItem()
853 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
854 Объявляет — FName ProfileName = SharedData->PhysicsAsset->ConstraintProfiles.Last();
856 Вызывает ApplyConstraintProfile(ProfileName)
```

<a id="sym-1075322"></a>

## FPhysicsAssetDetailsCustomization::CanCreateNewConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 859 · function

```
bool FPhysicsAssetDetailsCustomization::CanCreateNewConstraintProfile() const
```

AST · строки 859–862

```
861 Возвращает PhysicsAssetEditorPtr.Pin()->IsNotSimulation()
```

<a id="sym-1075323"></a>

## FPhysicsAssetDetailsCustomization::DuplicateConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 864 · function

```
void FPhysicsAssetDetailsCustomization::DuplicateConstraintProfile()
```

AST · строки 864–880

```
866 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
867 Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
868 Объявляет — int32 ConstraintProfileIndex = INDEX_NONE;
869 Вызывает PhysicsAsset->ConstraintProfiles.Find(PhysicsAsset->CurrentConstraintProfileName, ConstraintProfileIndex)
870 Если (ConstraintProfileIndex != INDEX_NONE)
872   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateConstraintProfile", "Duplicate Constraint Profile"));
873   Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = ConstraintProfilesHandle->AsArray();
874   Вызывает ArrayHandle->DuplicateItem(ConstraintProfileIndex)
877   Объявляет — FName ProfileName = PhysicsAsset->ConstraintProfiles[ConstraintProfileIndex];
878   Вызывает ApplyConstraintProfile(ProfileName)
```

<a id="sym-1075324"></a>

## FPhysicsAssetDetailsCustomization::CanDuplicateConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 882 · function

```
bool FPhysicsAssetDetailsCustomization::CanDuplicateConstraintProfile() const
```

AST · строки 882–886

```
884 Объявляет — UPhysicsAsset* PhysicsAsset = PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset;
885 Возвращает PhysicsAssetEditorPtr.Pin()->IsNotSimulation() && PhysicsAsset->CurrentConstraintProfileName != NAME_None
```

<a id="sym-1075325"></a>

## FPhysicsAssetDetailsCustomization::DeleteCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 888 · function

```
void FPhysicsAssetDetailsCustomization::DeleteCurrentConstraintProfile()
```

AST · строки 888–899

```
890 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
891 Объявляет — int32 ConstraintProfileIndex = INDEX_NONE;
892 Вызывает SharedData->PhysicsAsset->ConstraintProfiles.Find(SharedData->PhysicsAsset->CurrentConstraintProfileName, ConstraintProfileIndex)
893 Если (ConstraintProfileIndex != INDEX_NONE)
895   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteConstraintProfile", "Delete Constraint Profile"));
896   Вызывает ConstraintProfilesHandle->AsArray()->DeleteItem(ConstraintProfileIndex)
897   Вызывает ApplyConstraintProfile(NAME_None)
```

<a id="sym-1075326"></a>

## FPhysicsAssetDetailsCustomization::CanDeleteCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 901 · function

```
bool FPhysicsAssetDetailsCustomization::CanDeleteCurrentConstraintProfile() const
```

AST · строки 901–905

```
903 Объявляет — UPhysicsAsset* PhysicsAsset = PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset;
904 Возвращает PhysicsAssetEditorPtr.Pin()->IsNotSimulation() && PhysicsAsset->CurrentConstraintProfileName != NAME_None
```

<a id="sym-1075327"></a>

## FPhysicsAssetDetailsCustomization::AddConstraintToCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 907 · function

```
void FPhysicsAssetDetailsCustomization::AddConstraintToCurrentConstraintProfile()
```

AST · строки 907–922

```
909 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AssignToConstraintProfile", "Assign To Constraint Profile"));
910 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
912 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : SharedData->SelectedConstraints())
914   Объявляет — UPhysicsConstraintTemplate* const ConstraintSetup = SharedData->PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
915   Объявляет — FName ProfileName = ConstraintSetup->GetCurrentConstraintProfileName();
916   Если (!ConstraintSetup->ContainsConstraintProfile(ProfileName))
918     Вызывает ConstraintSetup->Modify()
919     Вызывает ConstraintSetup->AddConstraintProfile(ProfileName)
```

<a id="sym-1075328"></a>

## FPhysicsAssetDetailsCustomization::CanAddConstraintToCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 924 · function

```
bool FPhysicsAssetDetailsCustomization::CanAddConstraintToCurrentConstraintProfile() const
```

AST · строки 924–957

```
926 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
927 Объявляет — TWeakPtr<FPhysicsAssetEditorSharedData> WeakSharedData = SharedData;
928 Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
930 Объявляет — auto ConstraintProfileExistsForAll = [WeakSharedData]() { if (TSharedPtr<FPhysicsAssetEditorSharedData> LocalSharedData = WeakSharedData.Pin()) { const FName ProfileName = LocalSharedData->PhysicsAsset->CurrentConstraintProfileName; for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : LocalSharedData->SelectedConstraints()) { UPhysicsConstraintTemplate* ConstraintSetup = LocalSharedData->PhysicsAsset->ConstraintSetup[SelectedConstraint.Index]; if (ConstraintSetup) { if (!ConstraintSetup->ContainsConstraintProfile(ProfileName)) { return false; } } else { return false; } } } return true; };
955 Объявляет — const bool bSelectedConstraints = !SharedData->SelectedConstraints().IsEmpty();
956 Возвращает (PhysicsAssetEditorPtr.Pin()->IsNotSimulation() && bSelectedConstraints && PhysicsAsset->CurrentConstraintProfileName != NAME_None && !ConstraintProfileExistsForAll())
```

<a id="sym-1075329"></a>

## FPhysicsAssetDetailsCustomization::CanAddConstraintToCurrentConstraintProfile::__anonf7ee32911502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 931 · function

```
FPhysicsAssetDetailsCustomization::CanAddConstraintToCurrentConstraintProfile::__anonf7ee32911502()
```

Лямбда AST · строки 931–953

```
930 Захват лямбды — [WeakSharedData]
932 Если (TSharedPtr<FPhysicsAssetEditorSharedData> LocalSharedData = WeakSharedData.Pin())
934   Объявляет — const FName ProfileName = LocalSharedData->PhysicsAsset->CurrentConstraintProfileName;
935   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : LocalSharedData->SelectedConstraints())
937     Объявляет — UPhysicsConstraintTemplate* ConstraintSetup = LocalSharedData->PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
938     Если (ConstraintSetup)
940       Если (!ConstraintSetup->ContainsConstraintProfile(ProfileName))
942         Возвращает false
945     Иначе
947       Возвращает false
952 Возвращает true
```

<a id="sym-1075330"></a>

## FPhysicsAssetDetailsCustomization::RemoveConstraintFromCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 959 · function

```
void FPhysicsAssetDetailsCustomization::RemoveConstraintFromCurrentConstraintProfile()
```

AST · строки 959–971

```
961 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnassignFromConstraintProfile", "Unassign From Constraint Profile"));
962 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
963 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : SharedData->SelectedConstraints())
965   Объявляет — UPhysicsConstraintTemplate* const ConstraintSetup = SharedData->PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
967   Вызывает ConstraintSetup->Modify()
968   Объявляет — FName ProfileName = ConstraintSetup->GetCurrentConstraintProfileName();
969   Вызывает ConstraintSetup->RemoveConstraintProfile(ProfileName)
```

<a id="sym-1075331"></a>

## FPhysicsAssetDetailsCustomization::CanRemoveConstraintFromCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 973 · function

```
bool FPhysicsAssetDetailsCustomization::CanRemoveConstraintFromCurrentConstraintProfile() const
```

AST · строки 973–999

```
975 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
976 Объявляет — TWeakPtr<FPhysicsAssetEditorSharedData> WeakSharedData = SharedData;
977 Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
979 Объявляет — auto ConstraintProfileExistsForAny = [WeakSharedData]() { if (TSharedPtr<FPhysicsAssetEditorSharedData> LocalSharedData = WeakSharedData.Pin()) { const FName ProfileName = LocalSharedData->PhysicsAsset->CurrentConstraintProfileName; for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : LocalSharedData->SelectedConstraints()) { const UPhysicsConstraintTemplate* const ConstraintSetup = LocalSharedData->PhysicsAsset->ConstraintSetup[SelectedConstraint.Index]; if (ConstraintSetup && ConstraintSetup->ContainsConstraintProfile(ProfileName)) { return true; } } } return false; };
997 Объявляет — const bool bSelectedConstraints = !SharedData->SelectedConstraints().IsEmpty();
998 Возвращает (PhysicsAssetEditorPtr.Pin()->IsNotSimulation() && bSelectedConstraints && PhysicsAsset->CurrentConstraintProfileName != NAME_None && ConstraintProfileExistsForAny())
```

<a id="sym-1075332"></a>

## FPhysicsAssetDetailsCustomization::CanRemoveConstraintFromCurrentConstraintProfile::__anonf7ee32911602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 980 · function

```
FPhysicsAssetDetailsCustomization::CanRemoveConstraintFromCurrentConstraintProfile::__anonf7ee32911602()
```

Лямбда AST · строки 980–995

```
979 Захват лямбды — [WeakSharedData]
981 Если (TSharedPtr<FPhysicsAssetEditorSharedData> LocalSharedData = WeakSharedData.Pin())
983   Объявляет — const FName ProfileName = LocalSharedData->PhysicsAsset->CurrentConstraintProfileName;
984   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : LocalSharedData->SelectedConstraints())
986     Объявляет — const UPhysicsConstraintTemplate* const ConstraintSetup = LocalSharedData->PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
987     Если (ConstraintSetup && ConstraintSetup->ContainsConstraintProfile(ProfileName))
989       Возвращает true
994 Возвращает false
```

<a id="sym-1075333"></a>

## FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 1001 · function

```
void FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentConstraintProfile()
```

AST · строки 1001–1021

```
1003 Объявляет — TArray<int32> NewSelectedConstraints;
1004 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
1006 Цикл — for (int32 CSIndex = 0; CSIndex < SharedData->PhysicsAsset->ConstraintSetup.Num(); ++CSIndex)
1008   Объявляет — const UPhysicsConstraintTemplate* CS = SharedData->PhysicsAsset->ConstraintSetup[CSIndex];
1009   Объявляет — FName ProfileName = CS->GetCurrentConstraintProfileName();
1011   Если (CS->ContainsConstraintProfile(ProfileName))
1013     Вызывает NewSelectedConstraints.AddUnique(CSIndex)
1017 Вызывает SharedData->ClearSelectedConstraints()
1018 Вызывает SharedData->ModifySelectedConstraints(NewSelectedConstraints, true)
1020 Завершает вызов без значения
```

<a id="sym-1075334"></a>

## FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.cpp, строка 1023 · function

```
bool FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentConstraintProfile() const
```

AST · строки 1023–1027

```
1025 Объявляет — UPhysicsAsset* PhysicsAsset = PhysicsAssetEditorPtr.Pin()->GetSharedData()->PhysicsAsset;
1026 Возвращает PhysicsAsset->CurrentConstraintProfileName != NAME_None
```

<a id="sym-1075335"></a>

## FPhysicsAssetDetailsCustomization::MakeInstance

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FPhysicsAssetDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsAssetEditor> InPhysicsAssetEditor)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075276)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1075336"></a>

## FPhysicsAssetDetailsCustomization::FPhysicsAssetDetailsCustomization

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 23 · function

```
FPhysicsAssetDetailsCustomization::FPhysicsAssetDetailsCustomization(TWeakPtr<FPhysicsAssetEditor> InPhysicsAssetEditor)
```

AST · строки 23–26

```
24 Инициализирует — : PhysicsAssetEditorPtr(InPhysicsAssetEditor), bIsRenamePending(false)
26 Пустое тело функции.
```

<a id="sym-1075337"></a>

## FPhysicsAssetDetailsCustomization::CustomizeDetails

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 29 · prototype

```
void FPhysicsAssetDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075277)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1075338"></a>

## FPhysicsAssetDetailsCustomization::BindCommands

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 32 · prototype

```
void FPhysicsAssetDetailsCustomization::BindCommands()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075278)

<a id="sym-1075339"></a>

## FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 34 · prototype

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::FillPhysicalAnimationProfileOptions()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075279)

<a id="sym-1075340"></a>

## FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 36 · prototype

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::FillConstraintProfilesOptions()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075284)

<a id="sym-1075341"></a>

## FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 38 · prototype

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::MakePhysicalAnimationProfilesWidget()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075294)

<a id="sym-1075342"></a>

## FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 40 · prototype

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::MakeConstraintProfilesWidget()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075299)

<a id="sym-1075343"></a>

## FPhysicsAssetDetailsCustomization::CreateProfileButton

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 42 · prototype

```
TSharedRef<SWidget> FPhysicsAssetDetailsCustomization::CreateProfileButton(const FName & InIconName,TSharedPtr<FUICommandInfo> InCommand)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075291)

<a id="sym-1075344"></a>

## FPhysicsAssetDetailsCustomization::HandlePhysicalAnimationProfileNameCommitted

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 44 · prototype

```
void FPhysicsAssetDetailsCustomization::HandlePhysicalAnimationProfileNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075289)

<a id="sym-1075345"></a>

## FPhysicsAssetDetailsCustomization::HandleConstraintProfileNameCommitted

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 46 · prototype

```
void FPhysicsAssetDetailsCustomization::HandleConstraintProfileNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075290)

<a id="sym-1075346"></a>

## FPhysicsAssetDetailsCustomization::ApplyPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 48 · prototype

```
void FPhysicsAssetDetailsCustomization::ApplyPhysicalAnimationProfile(FName InName)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075304)

<a id="sym-1075347"></a>

## FPhysicsAssetDetailsCustomization::NewPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 50 · prototype

```
void FPhysicsAssetDetailsCustomization::NewPhysicalAnimationProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075305)

<a id="sym-1075348"></a>

## FPhysicsAssetDetailsCustomization::CanCreateNewPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 52 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanCreateNewPhysicalAnimationProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075306)

<a id="sym-1075349"></a>

## FPhysicsAssetDetailsCustomization::DuplicatePhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 54 · prototype

```
void FPhysicsAssetDetailsCustomization::DuplicatePhysicalAnimationProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075307)

<a id="sym-1075350"></a>

## FPhysicsAssetDetailsCustomization::CanDuplicatePhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 56 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanDuplicatePhysicalAnimationProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075308)

<a id="sym-1075351"></a>

## FPhysicsAssetDetailsCustomization::DeleteCurrentPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 58 · prototype

```
void FPhysicsAssetDetailsCustomization::DeleteCurrentPhysicalAnimationProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075309)

<a id="sym-1075352"></a>

## FPhysicsAssetDetailsCustomization::CanDeleteCurrentPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 60 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanDeleteCurrentPhysicalAnimationProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075310)

<a id="sym-1075353"></a>

## FPhysicsAssetDetailsCustomization::AddBodyToPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 62 · prototype

```
void FPhysicsAssetDetailsCustomization::AddBodyToPhysicalAnimationProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075311)

<a id="sym-1075354"></a>

## FPhysicsAssetDetailsCustomization::CanAddBodyToPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 64 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanAddBodyToPhysicalAnimationProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075312)

<a id="sym-1075355"></a>

## FPhysicsAssetDetailsCustomization::RemoveBodyFromPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 66 · prototype

```
void FPhysicsAssetDetailsCustomization::RemoveBodyFromPhysicalAnimationProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075314)

<a id="sym-1075356"></a>

## FPhysicsAssetDetailsCustomization::CanRemoveBodyFromPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 68 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanRemoveBodyFromPhysicalAnimationProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075315)

<a id="sym-1075357"></a>

## FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 70 · prototype

```
void FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentPhysicalAnimationProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075317)

<a id="sym-1075358"></a>

## FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentPhysicalAnimationProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 72 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentPhysicalAnimationProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075318)

<a id="sym-1075359"></a>

## FPhysicsAssetDetailsCustomization::ApplyConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 74 · prototype

```
void FPhysicsAssetDetailsCustomization::ApplyConstraintProfile(FName InName)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075319)

<a id="sym-1075360"></a>

## FPhysicsAssetDetailsCustomization::ConstraintProfileExistsForAny

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 76 · prototype

```
bool FPhysicsAssetDetailsCustomization::ConstraintProfileExistsForAny() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075320)

<a id="sym-1075361"></a>

## FPhysicsAssetDetailsCustomization::NewConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 78 · prototype

```
void FPhysicsAssetDetailsCustomization::NewConstraintProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075321)

<a id="sym-1075362"></a>

## FPhysicsAssetDetailsCustomization::CanCreateNewConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 80 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanCreateNewConstraintProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075322)

<a id="sym-1075363"></a>

## FPhysicsAssetDetailsCustomization::DuplicateConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 82 · prototype

```
void FPhysicsAssetDetailsCustomization::DuplicateConstraintProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075323)

<a id="sym-1075364"></a>

## FPhysicsAssetDetailsCustomization::CanDuplicateConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 84 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanDuplicateConstraintProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075324)

<a id="sym-1075365"></a>

## FPhysicsAssetDetailsCustomization::DeleteCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 86 · prototype

```
void FPhysicsAssetDetailsCustomization::DeleteCurrentConstraintProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075325)

<a id="sym-1075366"></a>

## FPhysicsAssetDetailsCustomization::CanDeleteCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 88 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanDeleteCurrentConstraintProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075326)

<a id="sym-1075367"></a>

## FPhysicsAssetDetailsCustomization::AddConstraintToCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 90 · prototype

```
void FPhysicsAssetDetailsCustomization::AddConstraintToCurrentConstraintProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075327)

<a id="sym-1075368"></a>

## FPhysicsAssetDetailsCustomization::CanAddConstraintToCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 92 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanAddConstraintToCurrentConstraintProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075328)

<a id="sym-1075369"></a>

## FPhysicsAssetDetailsCustomization::RemoveConstraintFromCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 94 · prototype

```
void FPhysicsAssetDetailsCustomization::RemoveConstraintFromCurrentConstraintProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075330)

<a id="sym-1075370"></a>

## FPhysicsAssetDetailsCustomization::CanRemoveConstraintFromCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 96 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanRemoveConstraintFromCurrentConstraintProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075331)

<a id="sym-1075371"></a>

## FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 98 · prototype

```
void FPhysicsAssetDetailsCustomization::SelectAllBodiesInCurrentConstraintProfile()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075333)

<a id="sym-1075372"></a>

## FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentConstraintProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetDetailsCustomization.h, строка 100 · prototype

```
bool FPhysicsAssetDetailsCustomization::CanSelectAllBodiesInCurrentConstraintProfile() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075334)

<a id="sym-1075373"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 102 · prototype

```
DEFINE_LOG_CATEGORY(LogPhysicsAssetEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1075374"></a>

## PhysicsAssetEditor::FShapeData::FShapeData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 124 · function

```
PhysicsAssetEditor::FShapeData::FShapeData(int32 Index,int32 PrimitiveIndex,EAggCollisionShape::Type PrimitiveType)
```

AST · строки 124–129

```
125 Инициализирует — : Index(Index) , PrimitiveIndex(PrimitiveIndex) , PrimitiveType(PrimitiveType)
128 Пустое тело функции.
```

<a id="sym-1075375"></a>

## PhysicsAssetEditor::FShapeData::operator ==

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 131 · function

```
bool PhysicsAssetEditor::FShapeData::operator ==(const FShapeData & rhs) const
```

AST · строки 131–134

```
133 Возвращает Index == rhs.Index && PrimitiveIndex == rhs.PrimitiveIndex && PrimitiveType == rhs.PrimitiveType
```

<a id="sym-1075376"></a>

## PhysicsAssetEditor::GetTypeHash

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 136 · function

```
uint32 PhysicsAssetEditor::GetTypeHash(const FShapeData & ShapeData)
```

AST · строки 136–143

```
138 Возвращает HashCombine( HashCombine( ::GetTypeHash(ShapeData.Index), ::GetTypeHash(ShapeData.PrimitiveIndex)), ::GetTypeHash(ShapeData.PrimitiveType))
```

<a id="sym-1075377"></a>

## PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 146 · function

```
TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(const FToolMenuContext & InMenuContext)
```

AST · строки 146–154

```
148 Если (UPhysicsAssetEditorToolMenuContext* Context = InMenuContext.FindContext<UPhysicsAssetEditorToolMenuContext>())
150   Возвращает Context->PhysicsAssetEditor.Pin()
153 Возвращает TSharedPtr<FPhysicsAssetEditor>()
```

<a id="sym-1075378"></a>

## PhysicsAssetEditor::RecreatePhysicsAssetConvexMeshes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 156 · function

```
void PhysicsAssetEditor::RecreatePhysicsAssetConvexMeshes(UPhysicsAsset * PhysicsAsset)
```

AST · строки 156–176

```
158 Если (PhysicsAsset)
160   Перебор — for (TObjectPtr<USkeletalBodySetup>& SkeletalBodySetup : PhysicsAsset->SkeletalBodySetups)
162     Если (SkeletalBodySetup)
164       Перебор — for (const FKConvexElem& Element : SkeletalBodySetup->AggGeom.ConvexElems)
166         Если (!Element.GetChaosConvexMesh())
168           Вызывает SkeletalBodySetup->InvalidatePhysicsData()
169           Вызывает SkeletalBodySetup->CreatePhysicsMeshes()
170           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1075379"></a>

## FPhysicsAssetEditor::RegisterTabSpawners

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 179 · function

```
void FPhysicsAssetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 179–184

```
181 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_PhysicsAssetEditor", "PhysicsAssetEditor"))
183 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-1075380"></a>

## FPhysicsAssetEditor::~FPhysicsAssetEditor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 186 · function

```
FPhysicsAssetEditor::~FPhysicsAssetEditor()
```

AST · строки 186–206

```
188 Если ( SharedData->bRunningSimulation )
191   Вызывает ImpToggleSimulation()
194 Вызывает PhysicsAssetEditor::CVarUseITFViewportInteractions->OnChangedDelegate().RemoveAll(this)
196 Вызывает GEditor->UnregisterForUndo(this)
197 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.Remove(OnAssetReimportDelegateHandle)
198 Если (PersonaToolkit.IsValid())
200   Объявляет — constexpr bool bSetPreviewMeshInAsset = false;
201   Вызывает PersonaToolkit->SetPreviewMesh(nullptr, bSetPreviewMeshInAsset)
204   Вызывает PhysicsAssetEditor::RecreatePhysicsAssetConvexMeshes(SharedData->PhysicsAsset)
```

<a id="sym-1075381"></a>

## FillAddPrimitiveMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 208 · function

```
void FillAddPrimitiveMenu(FMenuBuilder & InSubMenuBuilder)
```

AST · строки 208–218

```
210 Объявляет — const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get();
212 Вызывает InSubMenuBuilder.BeginSection("PrimitiveTypeHeader", LOCTEXT("PrimitiveTypeHeader", "Primitive Type"))
213 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.AddBox )
214 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.AddSphere )
215 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.AddSphyl )
216 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.AddTaperedCapsule )
217 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-1075382"></a>

## FillCreateBodiesConstraintsMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 220 · function

```
void FillCreateBodiesConstraintsMenu(FMenuBuilder & InSubMenuBuilder)
```

AST · строки 220–242

```
222 Объявляет — const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get();
226 Вызывает InSubMenuBuilder.BeginSection("PrimitiveTypeHeader", LOCTEXT("PrimitiveTypeHeader", "Primitive Type"))
227 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.CreateBodyWithBox )
228 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.CreateBodyWithSphere )
229 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.CreateBodyWithSphyl )
230 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.CreateBodyWithSingleConvex )
231 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.CreateBodyWithMultiConvex )
232 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.CreateBodyWithTaperedCapsule )
233 Вызывает InSubMenuBuilder.EndSection()
238 Вызывает InSubMenuBuilder.BeginSection("AdvancedHeader", LOCTEXT("AdvancedHeader", "Advanced"))
239 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.CreateBodyShouldCreateConstraints)
240 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-1075383"></a>

## FPhysicsAssetEditor::InitPhysicsAssetEditor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 244 · function

```
void FPhysicsAssetEditor::InitPhysicsAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UPhysicsAsset * ObjectToEdit)
```

AST · строки 244–349

```
246 Записывает в SelectedSimulation значение false
248 Записывает в SharedData значение MakeShareable(new FPhysicsAssetEditorSharedData())
250 Вызывает SharedData->SelectionChangedEvent.AddRaw(this, &FPhysicsAssetEditor::HandleViewportSelectionChanged)
251 Вызывает SharedData->HierarchyChangedEvent.AddRaw(this, &FPhysicsAssetEditor::RefreshHierarchyTree)
252 Вызывает SharedData->PreviewChangedEvent.AddRaw(this, &FPhysicsAssetEditor::RefreshPreviewViewport)
253 Записывает в SharedData->PhysicsAsset значение ObjectToEdit
255 Вызывает SharedData->CachePreviewMesh()
257 Объявляет — FPersonaToolkitArgs PersonaToolkitArgs;
258 Записывает в PersonaToolkitArgs.OnPreviewSceneCreated значение FOnPreviewSceneCreated::FDelegate::CreateSP(this, &FPhysicsAssetEditor::HandlePreviewSceneCreated)
259 Записывает в PersonaToolkitArgs.OnPreviewSceneSettingsCustomized значение FOnPreviewSceneSettingsCustomized::FDelegate::CreateSP(this, &FPhysicsAssetEditor::HandleOnPreviewSceneSettingsCustomized)
260 Записывает в PersonaToolkitArgs.bPreviewMeshCanUseDifferentSkeleton значение true
262 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
263 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(SharedData->PhysicsAsset, PersonaToolkitArgs)
265 Вызывает PersonaModule.RecordAssetOpened(FAssetData(ObjectToEdit))
267 Вызывает SharedData->InitializeOverlappingBodyPairs()
269 Объявляет — FSkeletonTreeArgs SkeletonTreeArgs;
270 Записывает в SkeletonTreeArgs.OnSelectionChanged значение FOnSkeletonTreeSelectionChanged::CreateSP(this, &FPhysicsAssetEditor::HandleSelectionChanged)
271 Записывает в SkeletonTreeArgs.PreviewScene значение PersonaToolkit->GetPreviewScene()
272 Записывает в SkeletonTreeArgs.bShowBlendProfiles значение false
273 Записывает в SkeletonTreeArgs.bShowDebugVisualizationOptions значение true
274 Записывает в SkeletonTreeArgs.bAllowMeshOperations значение false
275 Записывает в SkeletonTreeArgs.bAllowSkeletonOperations значение false
276 Записывает в SkeletonTreeArgs.bHideBonesByDefault значение true
277 Записывает в SkeletonTreeArgs.OnGetFilterText значение FOnGetFilterText::CreateSP(this, &FPhysicsAssetEditor::HandleGetFilterLabel)
278 Записывает в SkeletonTreeArgs.Extenders значение MakeShared<FExtender>()
279 Вызывает SkeletonTreeArgs.Extenders->AddMenuExtension("FilterOptions", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateSP(this, &FPhysicsAssetEditor::HandleExtendFilterMenu))
280 Вызывает SkeletonTreeArgs.Extenders->AddMenuExtension("SkeletonTreeContextMenu", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateSP(this, &FPhysicsAssetEditor::HandleExtendContextMenu))
281 Вызывает SkeletonTreeArgs.Extenders->AddMenuExtension("CreateNew", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateStatic( &FillAddPrimitiveMenu))
282 Записывает в SkeletonTreeArgs.Builder значение SkeletonTreeBuilder = MakeShared<FPhysicsAssetEditorSkeletonTreeBuilder>(ObjectToEdit)
283 Записывает в SkeletonTreeArgs.ContextName значение GetToolkitFName()
285 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
287 Записывает в GetMutableDefault<UPersonaOptions>()->bFlattenSkeletonHierarchyWhenFiltering значение false
288 Записывает в GetMutableDefault<UPersonaOptions>()->bHideParentsWhenFiltering значение true
290 Записывает в SkeletonTree значение SkeletonEditorModule.CreateSkeletonTree(PersonaToolkit->GetSkeleton(), SkeletonTreeArgs)
292 Записывает в bSelecting значение false
294 Вызывает GEditor->RegisterForUndo(this)
297 Записывает в OnAssetReimportDelegateHandle значение GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddSP(this, &FPhysicsAssetEditor::OnAssetReimport)
300 Вызывает FPhysicsAssetEditorCommands::Register()
302 Вызывает BindCommands()
304 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
305 Объявляет — const bool bCreateDefaultToolbar = true;
306 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, PhysicsAssetEditorAppIdentifier, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectToEdit)
308 Вызывает PhysicsAssetEditor::CVarUseITFViewportInteractions->OnChangedDelegate().AddSPLambda(this, [WeakModeTools = TWeakPtr<FEditorModeTools>(GetEditorModeManager().AsShared())](IConsoleVariable*) { if (TSharedPtr<FEditorModeTools> StrongModeTools = WeakModeTools.Pin()) { const bool bEnabled = PhysicsAssetEditor::CVarUseITFViewportInteractions->GetBool(); if (UModeManagerInteractiveToolsContext* ToolsContext = StrongModeTools->GetInteractiveToolsContext()) { ToolsContext->SetViewportInteractionsEnabled(bEnabled); } StrongModeTools->SetSupportsViewportITF(bEnabled); } })
322 Объявляет — const bool bEnabled = PhysicsAssetEditor::CVarUseITFViewportInteractions->GetBool();
323 Если (UModeManagerInteractiveToolsContext* ToolsContext = GetEditorModeManager().GetInteractiveToolsContext())
325   Вызывает ToolsContext->SetViewportInteractionsEnabled(bEnabled)
327 Вызывает GetEditorModeManager().SetSupportsViewportITF(bEnabled)
330 Вызывает AddApplicationMode( PhysicsAssetEditorModes::PhysicsAssetEditorMode, MakeShareable(new FPhysicsAssetEditorMode(SharedThis(this), SkeletonTree.ToSharedRef(), PersonaToolkit->GetPreviewScene())))
334 Вызывает SetCurrentMode(PhysicsAssetEditorModes::PhysicsAssetEditorMode)
337 Вызывает SharedData->EnableSimulation(false)
339 Вызывает GetEditorModeManager().SetDefaultMode(FPhysicsAssetEditorEditMode::ModeName)
340 Вызывает GetEditorModeManager().ActivateMode(FPersonaEditModes::SkeletonSelection)
341 Вызывает GetEditorModeManager().ActivateMode(FPhysicsAssetEditorEditMode::ModeName)
342 Вызывает static_cast<FPhysicsAssetEditorEditMode*>(GetEditorModeManager().GetActiveMode(FPhysicsAssetEditorEditMode::ModeName))->SetSharedData(SharedThis(this), *SharedData.Get())
344 Объявляет — IPhysicsAssetEditorModule* PhysicsAssetEditorModule = &FModuleManager::LoadModuleChecked<IPhysicsAssetEditorModule>( "PhysicsAssetEditor" );
345 Вызывает ExtendMenu()
346 Вызывает ExtendToolbar()
347 Вызывает ExtendViewportMenus()
348 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-1075384"></a>

## FPhysicsAssetEditor::InitPhysicsAssetEditor::__anon40537b390102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 309 · function

```
FPhysicsAssetEditor::InitPhysicsAssetEditor::__anon40537b390102(IConsoleVariable*)
```

Лямбда AST · строки 309–319

```
308 Захват лямбды — [WeakModeTools = TWeakPtr<FEditorModeTools>(GetEditorModeManager().AsShared())]
310 Если (TSharedPtr<FEditorModeTools> StrongModeTools = WeakModeTools.Pin())
312   Объявляет — const bool bEnabled = PhysicsAssetEditor::CVarUseITFViewportInteractions->GetBool();
313   Если (UModeManagerInteractiveToolsContext* ToolsContext = StrongModeTools->GetInteractiveToolsContext())
315     Вызывает ToolsContext->SetViewportInteractionsEnabled(bEnabled)
317   Вызывает StrongModeTools->SetSupportsViewportITF(bEnabled)
```

<a id="sym-1075385"></a>

## FPhysicsAssetEditor::GetSharedData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 351 · function

```
TSharedPtr<FPhysicsAssetEditorSharedData> FPhysicsAssetEditor::GetSharedData() const
```

AST · строки 351–354

```
353 Возвращает SharedData
```

<a id="sym-1075386"></a>

## FPhysicsAssetEditor::HandleViewportCreated

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 356 · function

```
void FPhysicsAssetEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InViewport)
```

Выполняет присваивание Viewport из InViewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–359

```
358 Записывает в Viewport значение InViewport
```

<a id="sym-1075387"></a>

## FPhysicsAssetEditor::AddViewportOverlayWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 361 · function

```
void FPhysicsAssetEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder)
```

AST · строки 361–367

```
363 Если (Viewport.IsValid())
365   Вызывает Viewport->AddOverlayWidget(InOverlaidWidget, ZOrder)
```

<a id="sym-1075388"></a>

## FPhysicsAssetEditor::RemoveViewportOverlayWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 369 · function

```
void FPhysicsAssetEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

AST · строки 369–375

```
371 Если (Viewport.IsValid())
373   Вызывает Viewport->RemoveOverlayWidget(InOverlaidWidget)
```

<a id="sym-1075389"></a>

## FPhysicsAssetEditor::HandleViewportSelectionChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 377 · function

```
void FPhysicsAssetEditor::HandleViewportSelectionChanged(const TArray<FPhysicsAssetEditorSelectedElement> & InSelectedElements)
```

AST · строки 377–481

```
379 Если (!bSelecting)
381   Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
383   Если (SkeletonTree.IsValid())
385     Вызывает SkeletonTree->DeselectAll()
388   Если (InSelectedElements.IsEmpty())
390     Если (PhysAssetProperties.IsValid())
392       Вызывает PhysAssetProperties->SetObject(nullptr)
395     Если (PhysicsAssetGraph.IsValid())
397       Вызывает PhysicsAssetGraph.Pin()->SelectObjects(TArray<USkeletalBodySetup*>(), TArray<UPhysicsConstraintTemplate*>())
400   Иначе
405     Объявляет — TSet<UObject*> Objects;
406     Объявляет — TSet<USkeletalBodySetup*> Bodies;
407     Объявляет — TSet<UPhysicsConstraintTemplate*> Constraints;
408     Объявляет — TSet<PhysicsAssetEditor::FShapeData> Shapes;
410     Перебор — for (const FPhysicsAssetEditorSelectedElement& SelectedElement : InSelectedElements)
412       Если (SelectedElement.HasType(FPhysicsAssetEditorSelectedElement::Body | FPhysicsAssetEditorSelectedElement::Primitive))
414         Объявляет — USkeletalBodySetup* const SelectedBodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedElement.GetIndex()];
415         Вызывает Bodies.Add(SelectedBodySetup)
416         Вызывает Shapes.Add(PhysicsAssetEditor::FShapeData(SelectedElement.GetIndex(), SelectedElement.GetPrimitiveIndex(), SelectedElement.GetPrimitiveType()))
417         Вызывает Objects.Add(SelectedBodySetup)
419       Иначе
419         Если (SelectedElement.HasType(FPhysicsAssetEditorSelectedElement::Constraint))
421           Объявляет — UPhysicsConstraintTemplate* const SelectedConstraint = SharedData->PhysicsAsset->ConstraintSetup[SelectedElement.GetIndex()];
422           Вызывает Constraints.Add(SelectedConstraint)
423           Вызывает Shapes.Add(PhysicsAssetEditor::FShapeData(SelectedElement.GetIndex(), SelectedElement.GetPrimitiveIndex(), SelectedElement.GetPrimitiveType()))
424           Вызывает Objects.Add(SelectedConstraint)
426         Иначе
426           Если (SelectedElement.HasType(FPhysicsAssetEditorSelectedElement::CenterOfMass))
428             Объявляет — USkeletalBodySetup* const SelectedBodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedElement.GetIndex()];
429             Вызывает Objects.Add(SelectedBodySetup)
433     Если (PhysAssetProperties.IsValid())
435       Вызывает PhysAssetProperties->SetObjects(Objects.Array())
438     Если (SkeletonTree.IsValid())
440       Вызывает SkeletonTree->SelectItemsBy([this, &Objects, &Constraints, &Bodies, &Shapes](const TSharedRef<ISkeletonTreeItem>& InItem, bool& bInOutExpand) { if (InItem->IsOfType<FSkeletonTreePhysicsBodyItem>()) { const USkeletalBodySetup* BodySetup = Cast<USkeletalBodySetup>(InItem->GetObject()); if (Bodies.Contains(BodySetup)) { bInOutExpand = true; return true; } } else if (InItem->IsOfType<FSkeletonTreePhysicsShapeItem>()) { TSharedRef<FSkeletonTreePhysicsShapeItem> ShapeItem = StaticCastSharedRef<FSkeletonTreePhysicsShapeItem>(InItem); PhysicsAssetEditor::FShapeData ShapeData(ShapeItem->GetBodySetupIndex(), ShapeItem->GetShapeIndex(), ShapeItem->GetShapeType()); if (Shapes.Contains(ShapeData)) { bInOutExpand = true; return true; } } else if (InItem->IsOfType<FSkeletonTreePhysicsConstraintItem>()) { const UPhysicsConstraintTemplate* Constraint = Cast<UPhysicsConstraintTemplate>(InItem->GetObject()); if (Constraints.Contains(Constraint)) { bInOutExpand = true; return true; } } return false; }, ESelectInfo::OnMouseClick)
475     Если (PhysicsAssetGraph.IsValid())
477       Вызывает PhysicsAssetGraph.Pin()->SelectObjects(Bodies.Array(), Constraints.Array())
```

<a id="sym-1075390"></a>

## FPhysicsAssetEditor::HandleViewportSelectionChanged::__anon40537b390202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 441 · function

```
FPhysicsAssetEditor::HandleViewportSelectionChanged::__anon40537b390202(const TSharedRef<ISkeletonTreeItem>& InItem, bool& bInOutExpand)
```

Лямбда AST · строки 441–471

```
440 Захват лямбды — [this, &Objects, &Constraints, &Bodies, &Shapes]
442 Если (InItem->IsOfType<FSkeletonTreePhysicsBodyItem>())
444   Объявляет — const USkeletalBodySetup* BodySetup = Cast<USkeletalBodySetup>(InItem->GetObject());
445   Если (Bodies.Contains(BodySetup))
447     Записывает в bInOutExpand значение true
448     Возвращает true
451 Иначе
451   Если (InItem->IsOfType<FSkeletonTreePhysicsShapeItem>())
453     Объявляет — TSharedRef<FSkeletonTreePhysicsShapeItem> ShapeItem = StaticCastSharedRef<FSkeletonTreePhysicsShapeItem>(InItem);
454     Объявляет — PhysicsAssetEditor::FShapeData ShapeData(ShapeItem->GetBodySetupIndex(), ShapeItem->GetShapeIndex(), ShapeItem->GetShapeType());
455     Если (Shapes.Contains(ShapeData))
457       Записывает в bInOutExpand значение true
458       Возвращает true
461   Иначе
461     Если (InItem->IsOfType<FSkeletonTreePhysicsConstraintItem>())
463       Объявляет — const UPhysicsConstraintTemplate* Constraint = Cast<UPhysicsConstraintTemplate>(InItem->GetObject());
464       Если (Constraints.Contains(Constraint))
466         Записывает в bInOutExpand значение true
467         Возвращает true
470 Возвращает false
```

<a id="sym-1075391"></a>

## FPhysicsAssetEditor::RefreshHierarchyTree

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 483 · function

```
void FPhysicsAssetEditor::RefreshHierarchyTree()
```

AST · строки 483–489

```
485 Если (SkeletonTree.IsValid())
487   Вызывает SkeletonTree->Refresh()
```

<a id="sym-1075392"></a>

## FPhysicsAssetEditor::RefreshPreviewViewport

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 491 · function

```
void FPhysicsAssetEditor::RefreshPreviewViewport()
```

AST · строки 491–497

```
493 Если (PersonaToolkit.IsValid())
495   Вызывает PersonaToolkit->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1075393"></a>

## FPhysicsAssetEditor::GetToolkitFName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 499 · function

```
FName FPhysicsAssetEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "PhysicsAssetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает FName("PhysicsAssetEditor")
```

<a id="sym-1075394"></a>

## FPhysicsAssetEditor::GetBaseToolkitName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 504 · function

```
FText FPhysicsAssetEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Physics Asset Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает LOCTEXT("AppLabel", "Physics Asset Editor")
```

<a id="sym-1075395"></a>

## FPhysicsAssetEditor::GetWorldCentricTabPrefix

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 509 · function

```
FString FPhysicsAssetEditor::GetWorldCentricTabPrefix() const
```

AST · строки 509–512

```
511 Возвращает LOCTEXT( "WorldCentricTabPrefix", "Physics Asset Editor ").ToString()
```

<a id="sym-1075396"></a>

## FPhysicsAssetEditor::GetWorldCentricTabColorScale

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 514 · function

```
FLinearColor FPhysicsAssetEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-1075397"></a>

## FPhysicsAssetEditor::InitToolMenuContext

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 519 · function

```
void FPhysicsAssetEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 519–532

```
521 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
523 Объявляет — UPhysicsAssetEditorToolMenuContext* PhysicsAssetEditorContext = NewObject<UPhysicsAssetEditorToolMenuContext>();
524 Записывает в PhysicsAssetEditorContext->PhysicsAssetEditor значение SharedThis(this)
525 Вызывает MenuContext.AddObject(PhysicsAssetEditorContext)
527 Объявляет — UPersonaToolMenuContext* PersonaContext = NewObject<UPersonaToolMenuContext>();
528 Вызывает PersonaContext->SetToolkit(GetPersonaToolkit())
529 Вызывает MenuContext.AddObject(PersonaContext)
531 Вызывает MenuContext.AppendCommandList(ViewportCommandList)
```

<a id="sym-1075398"></a>

## FPhysicsAssetEditor::OnClose

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 534 · function

```
void FPhysicsAssetEditor::OnClose()
```

AST · строки 534–549

```
538 Если (FPhysicsAssetRenderSettings* const RenderSettings = UPhysicsAssetRenderUtilities::GetSettings(SharedData->PhysicsAsset))
540   Вызывает RenderSettings->ResetEditorViewportOptions()
543 Если (UPhysicsAssetRenderUtilities* PhysicsAssetRenderUtilities = GetMutableDefault<UPhysicsAssetRenderUtilities>())
545   Вызывает PhysicsAssetRenderUtilities->SaveConfig()
548 Вызывает IPhysicsAssetEditor::OnClose()
```

<a id="sym-1075399"></a>

## FPhysicsAssetEditor::AddReferencedObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 551 · function

```
void FPhysicsAssetEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление SharedData->AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 551–554

```
553 Вызывает SharedData->AddReferencedObjects(Collector)
```

<a id="sym-1075400"></a>

## FPhysicsAssetEditor::PostUndo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 556 · function

```
void FPhysicsAssetEditor::PostUndo(bool bSuccess)
```

AST · строки 556–564

```
558 Вызывает OnPostUndo.Broadcast()
560 Вызывает SharedData->PostUndo()
561 Вызывает RefreshHierarchyTree()
563 Вызывает SharedData->RefreshPhysicsAssetChange(SharedData->PhysicsAsset)
```

<a id="sym-1075401"></a>

## FPhysicsAssetEditor::PostRedo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 567 · function

```
void FPhysicsAssetEditor::PostRedo(bool bSuccess)
```

AST · строки 567–574

```
569 Вызывает OnPostUndo.Broadcast()
571 Вызывает PhysicsAssetEditor::RecreatePhysicsAssetConvexMeshes(SharedData->PhysicsAsset)
573 Вызывает PostUndo(bSuccess)
```

<a id="sym-1075402"></a>

## FPhysicsAssetEditor::OnAssetReimport

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 576 · function

```
void FPhysicsAssetEditor::OnAssetReimport(UObject * Object)
```

AST · строки 576–589

```
578 Вызывает RecreatePhysicsState()
579 Вызывает RefreshHierarchyTree()
580 Вызывает RefreshPreviewViewport()
582 Если (SharedData->EditorSkelComp && SharedData->EditorSkelComp->GetSkeletalMeshAsset())
584   Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
586   Вызывает MeshUtilities.CalcBoneVertInfos(SharedData->EditorSkelComp->GetSkeletalMeshAsset(), SharedData->DominantWeightBoneInfos, true)
587   Вызывает MeshUtilities.CalcBoneVertInfos(SharedData->EditorSkelComp->GetSkeletalMeshAsset(), SharedData->AnyWeightBoneInfos, false)
```

<a id="sym-1075403"></a>

## FPhysicsAssetEditor::OnFinishedChangingProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 591 · function

```
void FPhysicsAssetEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 591–631

```
594 Если (SharedData->bRunningSimulation)
596   Завершает вызов без значения
599 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
602 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UBodySetup, bConsiderForBounds))
604   Вызывает SharedData->PhysicsAsset->UpdateBoundsBodiesArray()
605   Вызывает SharedData->PhysicsAsset->UpdateBodySetupIndexMap()
609 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UBodySetup, AggGeom))
612   Объявляет — TArray<FPhysicsAssetEditorSharedData::FSelection> ReselectedPrimitives;
613   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedPrimitive : SharedData->SelectedPrimitives())
615     Вызывает ReselectedPrimitives.AddUnique(MakeSelectionAnyPrimitiveInBody(SharedData->PhysicsAsset, SelectedPrimitive.Index))
618   Объявляет — FScopedBulkSelection BulkSelection(SharedData);
619   Вызывает SharedData->SetSelectedPrimitives(ReselectedPrimitives)
623 Если (UPhysicsAssetRenderUtilities* PhysicsAssetRenderUtilities = GetMutableDefault<UPhysicsAssetRenderUtilities>())
625   Вызывает PhysicsAssetRenderUtilities->SaveConfig()
628 Вызывает RecreatePhysicsState()
630 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075404"></a>

## FPhysicsAssetEditor::GetRepeatLastSimulationToolTip

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 633 · function

```
FText FPhysicsAssetEditor::GetRepeatLastSimulationToolTip() const
```

AST · строки 633–650

```
635 Если (SelectedSimulation)
637   Возвращает FPhysicsAssetEditorCommands::Get().SelectedSimulation->GetDescription()
639 Иначе
641   Если (SharedData->bNoGravitySimulation)
643     Возвращает FPhysicsAssetEditorCommands::Get().SimulationNoGravity->GetDescription()
645   Иначе
647     Возвращает FPhysicsAssetEditorCommands::Get().SimulationAll->GetDescription()
```

<a id="sym-1075405"></a>

## FPhysicsAssetEditor::GetRepeatLastSimulationIcon

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 652 · function

```
FSlateIcon FPhysicsAssetEditor::GetRepeatLastSimulationIcon() const
```

AST · строки 652–669

```
654 Если (SelectedSimulation)
656   Возвращает FPhysicsAssetEditorCommands::Get().SelectedSimulation->GetIcon()
658 Иначе
660   Если (SharedData->bNoGravitySimulation)
662     Возвращает FPhysicsAssetEditorCommands::Get().SimulationNoGravity->GetIcon()
664   Иначе
666     Возвращает FPhysicsAssetEditorCommands::Get().SimulationAll->GetIcon()
```

<a id="sym-1075406"></a>

## FPhysicsAssetEditor::BuildMenuWidgetBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 671 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetBone(FMenuBuilder & InMenuBuilder,const TArray<TSharedPtr<ISkeletonTreeItem>> & SelectedBones)
```

AST · строки 671–749

```
673 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
675 Объявляет — TSharedPtr< const FUICommandInfo > MenuEntryCommand = Commands.CreateOrRegenerateBodies;
678 Объявляет — uint32 WithBodyBoneCount = 0;
679 Объявляет — uint32 SelectedBoneCount = 0;
681 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& SkeletonTreeItem : SelectedBones)
683   Операция — ++SelectedBoneCount
685   Перебор — for (const TSharedPtr<ISkeletonTreeItem>& ChildTreeItem : SkeletonTreeItem->GetChildren())
687     Если (ChildTreeItem->IsOfType<FSkeletonTreePhysicsBodyItem>())
689       Операция — ++WithBodyBoneCount
690       Выходит из ближайшего цикла или switch — break;
695 Объявляет — static const FText AddPrimitiveMenuText = LOCTEXT("AddPrimitiveMenu", "Add Primitive");
696 Объявляет — static const FText CreateBodiesConstraintsMenuText = LOCTEXT("CreateBodiesConstraintsMenu", "Create Bodies / Constraints");
699 Вызывает InMenuBuilder.PushCommandList(GetToolkitCommands())
700 Вызывает InMenuBuilder.BeginSection("BodyActions", LOCTEXT("BodyHeader", "Body"))
703 Если (WithBodyBoneCount == 0)
706   Вызывает InMenuBuilder.AddSubMenu(CreateBodiesConstraintsMenuText, LOCTEXT("CreateBodiesConstraintsMenu_ToolTip", "Create new bodies and potentially constraints for the selected bones."), FNewMenuDelegate::CreateStatic(&FillCreateBodiesConstraintsMenu))
709 Иначе
709   Если (WithBodyBoneCount == SelectedBoneCount)
712     Вызывает InMenuBuilder.AddMenuEntry(Commands.RegenerateBodies)
713     Вызывает InMenuBuilder.AddSubMenu(AddPrimitiveMenuText, LOCTEXT("AddPrimitiveMenu_ToolTip", "Add Primitives to this body"), FNewMenuDelegate::CreateStatic(&FillAddPrimitiveMenu))
716   Иначе
719     Объявляет — const FText InconsistentSelectionForNoBodyCommandsToolTip = LOCTEXT("InconsistentBoneSelectionForNoBodyCommandsToolTip", "This option is only available when none of the selected bones have an associated body.");
720     Объявляет — const FText InconsistentSelectionForWithBodyCommandsToolTip = LOCTEXT("InconsistentBoneSelectionForWithBodyCommandsToolTip", "This option is only available when all of the selected bones have an associated body.");
722     Объявляет — const TSharedRef< SWidget > CreateBodiesConstraintsWidget = SNew(STextBlock) .Text(CreateBodiesConstraintsMenuText) .TextStyle(FAppStyle::Get(), "NormalText.Subdued") .ToolTipText(InconsistentSelectionForNoBodyCommandsToolTip);
728     Объявляет — const TSharedRef< SWidget > AddPrimitiveWidget = SNew(STextBlock) .Text(AddPrimitiveMenuText) .TextStyle(FAppStyle::Get(), "NormalText.Subdued") .ToolTipText(InconsistentSelectionForWithBodyCommandsToolTip);
734     Объявляет — const TSharedRef< SWidget > RegenerateBodiesWidget = SNew(STextBlock) .Text(Commands.RegenerateBodies->GetLabel()) .TextStyle(FAppStyle::Get(), "NormalText.Subdued") .ToolTipText(InconsistentSelectionForWithBodyCommandsToolTip);
741     Вызывает InMenuBuilder.AddMenuEntry(FUIAction(), RegenerateBodiesWidget)
742     Вызывает InMenuBuilder.AddMenuEntry(FUIAction(), AddPrimitiveWidget)
743     Вызывает InMenuBuilder.AddMenuEntry(FUIAction(), CreateBodiesConstraintsWidget)
746 Вызывает InMenuBuilder.EndSection()
747 Вызывает AddAdvancedMenuWidget(InMenuBuilder)
748 Вызывает InMenuBuilder.PopCommandList()
```

<a id="sym-1075407"></a>

## FPhysicsAssetEditor::ExtendToolbar

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 751 · function

```
void FPhysicsAssetEditor::ExtendToolbar()
```

AST · строки 751–877

```
753 Операция — struct Local { static TSharedRef< SWidget > FillSimulateOptions(TSharedRef<FUICommandList> InCommandList) { const bool bShouldCloseWindowAfterMenuSelection = true; FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, InCommandList ); const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); //selected simulation MenuBuilder.BeginSection("Simulation", LOCTEXT("SimulationHeader", "Simulation")); { MenuBuilder.AddMenuEntry(Commands.SimulationAll); MenuBuilder.AddMenuEntry(Commands.SelectedSimulation); } MenuBuilder.EndSection(); MenuBuilder.BeginSection("SimulationOptions", LOCTEXT("SimulationOptionsHeader", "Simulation Options")); { MenuBuilder.AddMenuEntry(Commands.SimulationNoGravity); MenuBuilder.AddMenuEntry(Commands.SimulationFloorCollision); } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); } }
781 Объявляет — FName ParentName;
782 Объявляет — static const FName MenuName = GetToolMenuToolbarName(ParentName);
784 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
785 Объявляет — const FToolMenuInsert SectionInsertLocation("Asset", EToolMenuInsertType::After);
787 Вызывает ToolMenu->AddDynamicSection("Persona", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); FPersonaModule::FCommonToolbarExtensionArgs Args; Args.bReferencePose = true; PersonaModule.AddCommonToolbarExtensions(InToolMenu, Args); }), SectionInsertLocation)
795 Вызывает ToolMenu->AddDynamicSection("BodyTools", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(InToolMenu->Context); if (PhysicsAssetEditor) { FToolMenuSection& Section = InToolMenu->AddSection("BodyTools", FText()); Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.EnableCollision)); Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.DisableCollision)); Section.AddEntry(FToolMenuEntry::InitComboButton("ApplyPhysicalMaterial", FUIAction(FExecuteAction(), FCanExecuteAction::CreateSP(PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::IsNotSimulation)), FOnGetContent::CreateLambda([WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]() { return WeakPhysicsAssetEditor.Pin()->BuildPhysicalMaterialAssetPicker(true); }), Commands.ApplyPhysicalMaterial->GetLabel(), Commands.ApplyPhysicalMaterial->GetDescription(), Commands.ApplyPhysicalMaterial->GetIcon())); } }), SectionInsertLocation)
816 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
817 Объявляет — FToolMenuSection& Section = ToolMenu->AddSection("ConstraintTools", FText(), SectionInsertLocation);
818 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ConvertToBallAndSocket))
819 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ConvertToHinge))
820 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ConvertToPrismatic))
821 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ConvertToSkeletal))
824 Вызывает ToolMenu->AddDynamicSection("Simulation", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(InToolMenu->Context); if (PhysicsAssetEditor) { FToolMenuSection& Section = InToolMenu->AddSection("Simulation", FText()); // Simulate Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.RepeatLastSimulation, LOCTEXT("RepeatLastSimulation", "Simulate"), TAttribute< FText >::Create(TAttribute< FText >::FGetter::CreateSP(PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::GetRepeatLastSimulationToolTip)), TAttribute< FSlateIcon >::Create(TAttribute< FSlateIcon >::FGetter::CreateSP(PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::GetRepeatLastSimulationIcon)))); Section.AddEntry(FToolMenuEntry::InitComboButton("SimulationMode", FUIAction(FExecuteAction(), FCanExecuteAction::CreateSP(PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::IsNotSimulation)), FOnGetContent::CreateLambda([WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]() { return Local::FillSimulateOptions(WeakPhysicsAssetEditor.Pin()->GetToolkitCommands()); }), LOCTEXT("SimulateCombo_Label", "Simulate Options"), LOCTEXT("SimulateComboToolTip", "Options for Simulation"), FSlateIcon(), true)); } }), SectionInsertLocation)
853 Если ( ToolbarExtender.IsValid() )
855   Вызывает RemoveToolbarExtender( ToolbarExtender )
856   Вызывает ToolbarExtender.Reset()
859 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
861 Вызывает AddToolbarExtender(ToolbarExtender)
863 Объявляет — IPhysicsAssetEditorModule* PhysicsAssetEditorModule = &FModuleManager::LoadModuleChecked<IPhysicsAssetEditorModule>( "PhysicsAssetEditor" );
864 Вызывает AddToolbarExtender(PhysicsAssetEditorModule->GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
866 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ParentToolbarBuilder) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(SharedData->PhysicsAsset); AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily)); } ))
```

<a id="sym-1075408"></a>

## FPhysicsAssetEditor::ExtendToolbar::Local::FillSimulateOptions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 755 · function

```
TSharedRef<SWidget> FPhysicsAssetEditor::ExtendToolbar::Local::FillSimulateOptions(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 755–777

```
757 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
758 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, InCommandList );
760 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
763 Вызывает MenuBuilder.BeginSection("Simulation", LOCTEXT("SimulationHeader", "Simulation"))
765 Вызывает MenuBuilder.AddMenuEntry(Commands.SimulationAll)
766 Вызывает MenuBuilder.AddMenuEntry(Commands.SelectedSimulation)
768 Вызывает MenuBuilder.EndSection()
769 Вызывает MenuBuilder.BeginSection("SimulationOptions", LOCTEXT("SimulationOptionsHeader", "Simulation Options"))
771 Вызывает MenuBuilder.AddMenuEntry(Commands.SimulationNoGravity)
772 Вызывает MenuBuilder.AddMenuEntry(Commands.SimulationFloorCollision)
774 Вызывает MenuBuilder.EndSection()
776 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1075409"></a>

## FPhysicsAssetEditor::ExtendToolbar::__anon40537b390302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 788 · function

```
FPhysicsAssetEditor::ExtendToolbar::__anon40537b390302(UToolMenu* InToolMenu)
```

Лямбда AST · строки 788–793

```
787 Захват лямбды — []
789 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
790 Объявляет — FPersonaModule::FCommonToolbarExtensionArgs Args;
791 Записывает в Args.bReferencePose значение true
792 Вызывает PersonaModule.AddCommonToolbarExtensions(InToolMenu, Args)
```

<a id="sym-1075410"></a>

## FPhysicsAssetEditor::ExtendToolbar::__anon40537b390402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 796 · function

```
FPhysicsAssetEditor::ExtendToolbar::__anon40537b390402(UToolMenu* InToolMenu)
```

Лямбда AST · строки 796–814

```
795 Захват лямбды — []
797 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
798 Объявляет — TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(InToolMenu->Context);
799 Если (PhysicsAssetEditor)
801   Объявляет — FToolMenuSection& Section = InToolMenu->AddSection("BodyTools", FText());
802   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.EnableCollision))
803   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.DisableCollision))
804   Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton("ApplyPhysicalMaterial", FUIAction(FExecuteAction(), FCanExecuteAction::CreateSP(PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::IsNotSimulation)), FOnGetContent::CreateLambda([WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]() { return WeakPhysicsAssetEditor.Pin()->BuildPhysicalMaterialAssetPicker(true); }), Commands.ApplyPhysicalMaterial->GetLabel(), Commands.ApplyPhysicalMaterial->GetDescription(), Commands.ApplyPhysicalMaterial->GetIcon()))
```

<a id="sym-1075411"></a>

## FPhysicsAssetEditor::ExtendToolbar::__anon40537b390402::__anon40537b390502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 807 · function

```
FPhysicsAssetEditor::ExtendToolbar::__anon40537b390402::__anon40537b390502()
```

Лямбда AST · строки 807–809

```
806 Захват лямбды — [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]
808 Возвращает WeakPhysicsAssetEditor.Pin()->BuildPhysicalMaterialAssetPicker(true)
```

<a id="sym-1075412"></a>

## FPhysicsAssetEditor::ExtendToolbar::__anon40537b390602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 825 · function

```
FPhysicsAssetEditor::ExtendToolbar::__anon40537b390602(UToolMenu* InToolMenu)
```

Лямбда AST · строки 825–850

```
824 Захват лямбды — []
826 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
827 Объявляет — TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(InToolMenu->Context);
828 Если (PhysicsAssetEditor)
830   Объявляет — FToolMenuSection& Section = InToolMenu->AddSection("Simulation", FText());
832   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.RepeatLastSimulation, LOCTEXT("RepeatLastSimulation", "Simulate"), TAttribute< FText >::Create(TAttribute< FText >::FGetter::CreateSP(PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::GetRepeatLastSimulationToolTip)), TAttribute< FSlateIcon >::Create(TAttribute< FSlateIcon >::FGetter::CreateSP(PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::GetRepeatLastSimulationIcon))))
838   Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton("SimulationMode", FUIAction(FExecuteAction(), FCanExecuteAction::CreateSP(PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::IsNotSimulation)), FOnGetContent::CreateLambda([WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]() { return Local::FillSimulateOptions(WeakPhysicsAssetEditor.Pin()->GetToolkitCommands()); }), LOCTEXT("SimulateCombo_Label", "Simulate Options"), LOCTEXT("SimulateComboToolTip", "Options for Simulation"), FSlateIcon(), true))
```

<a id="sym-1075413"></a>

## FPhysicsAssetEditor::ExtendToolbar::__anon40537b390602::__anon40537b390702

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 841 · function

```
FPhysicsAssetEditor::ExtendToolbar::__anon40537b390602::__anon40537b390702()
```

Лямбда AST · строки 841–843

```
840 Захват лямбды — [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]
842 Возвращает Local::FillSimulateOptions(WeakPhysicsAssetEditor.Pin()->GetToolkitCommands())
```

<a id="sym-1075414"></a>

## FPhysicsAssetEditor::ExtendToolbar::__anon40537b390802

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 871 · function

```
FPhysicsAssetEditor::ExtendToolbar::__anon40537b390802(FToolBarBuilder& ParentToolbarBuilder)
```

Лямбда AST · строки 871–875

```
870 Захват лямбды — [this]
872 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
873 Объявляет — TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(SharedData->PhysicsAsset);
874 Вызывает AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily))
```

<a id="sym-1075415"></a>

## FPhysicsAssetEditor::ExtendMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 879 · function

```
void FPhysicsAssetEditor::ExtendMenu()
```

AST · строки 879–931

```
881 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
883 Записывает в MenuExtender значение MakeShareable(new FExtender)
885 Вызывает AddMenuExtender(MenuExtender)
887 Объявляет — IPhysicsAssetEditorModule* PhysicsAssetEditorModule = &FModuleManager::LoadModuleChecked<IPhysicsAssetEditorModule>( "PhysicsAssetEditor" );
888 Вызывает AddMenuExtender(PhysicsAssetEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
890 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
891 Объявляет — static const FName EditMenuName = UToolMenus::JoinMenuPaths(GetToolMenuName(), TEXT("Edit"));
892 Если (UToolMenu* EditMenu = UToolMenus::Get()->ExtendMenu(EditMenuName))
895   Объявляет — FToolMenuSection& Section = EditMenu->AddSection("Selection", LOCTEXT("PhatEditSelection", "Selection"));
896   Вызывает Section.AddMenuEntry(Commands.ShowSelected)
897   Вызывает Section.AddMenuEntry(Commands.HideSelected)
898   Вызывает Section.AddMenuEntry(Commands.ToggleShowOnlySelected)
899   Вызывает Section.AddMenuEntry(Commands.ToggleShowOnlyColliding)
900   Вызывает Section.AddMenuEntry(Commands.ToggleShowOnlyConstrained)
901   Вызывает Section.AddMenuEntry(Commands.ShowAll)
902   Вызывает Section.AddMenuEntry(Commands.HideAll)
903   Вызывает Section.AddMenuEntry(Commands.DeselectAll)
904   Вызывает Section.AddMenuEntry(Commands.ToggleShowSelected)
907   Объявляет — FToolMenuSection& Section = EditMenu->AddSection("Bodies & Constraints", LOCTEXT("PhatEditSelectionBodies", "Bodies & Constraints"));
908   Вызывает Section.AddMenuEntry(Commands.SelectAllBodies)
909   Вызывает Section.AddMenuEntry(Commands.SelectSimulatedBodies)
910   Вызывает Section.AddMenuEntry(Commands.SelectKinematicBodies)
911   Вызывает Section.AddMenuEntry(Commands.SelectAllConstraints)
912   Вызывает Section.AddMenuEntry(Commands.ToggleSelectionType)
913   Вызывает Section.AddMenuEntry(Commands.ToggleSelectionTypeWithUserConstraints)
914   Вызывает Section.AddMenuEntry(Commands.GenerateSkinnedTriangleMesh)
917   Объявляет — FToolMenuSection& Section = EditMenu->AddSection("Shapes", LOCTEXT("PhatEditSelectionShapes", "Shapes"));
918   Вызывает Section.AddMenuEntry(Commands.SelectShapesQueryOnly)
919   Вызывает Section.AddMenuEntry(Commands.SelectShapesQueryAndPhysics)
920   Вызывает Section.AddMenuEntry(Commands.SelectShapesPhysicsOnly)
921   Вызывает Section.AddMenuEntry(Commands.SelectShapesQueryAndProbe)
922   Вызывает Section.AddMenuEntry(Commands.SelectShapesProbeOnly)
925   Если (bEnableMLLevelSet)
927     Объявляет — FToolMenuSection& Section = EditMenu->AddSection("Import", LOCTEXT("PhatEditImport", "Import"));
928     Вызывает Section.AddMenuEntry(Commands.ImportMLLevelSet)
```

<a id="sym-1075416"></a>

## FPhysicsAssetEditor::ExtendViewportMenus

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 933 · function

```
void FPhysicsAssetEditor::ExtendViewportMenus()
```

AST · строки 933–1156

```
935 Объявляет — auto ExtendMenuWithPhysicsRenderingSection = [MenuOwner = this](FName InMenuName) -> void { FToolMenuOwnerScoped OwnerScoped(MenuOwner); UToolMenu* ExtendableCharacterMenu = UToolMenus::Get()->ExtendMenu(InMenuName); ExtendableCharacterMenu->AddDynamicSection( "PhysicsCharacterMenu", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* CharacterMenu) { TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(CharacterMenu->Context); if (PhysicsAssetEditor) { FToolMenuSection& Section = CharacterMenu->AddSection( "PhysicsAssetShowCommands", LOCTEXT("PhysicsShowCommands", "Physics Rendering"), FToolMenuInsert("AnimViewportSceneElements", EToolMenuInsertType::Before) ); Section.AddSubMenu( TEXT("MassPropertiesSubMenu"), LOCTEXT("MassPropertiesSubMenu", "Mass Properties"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderSettings", LOCTEXT("CenterOfMassRenderSettingsHeader", "Center of Mass Drawing") ); Section.AddMenuEntry(Commands.DrawBodyMass); Section.AddMenuEntry(Commands.HideCenterOfMassForKinematicBodies); Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("CoMMarkerScale"), WeakPhysicsAssetEditor.Pin()->MakeCoMMarkerScaleWidget(), LOCTEXT("CoMMarkerScaleLabel", "Marker Scale") )); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderingMode", LOCTEXT("CenterOfMassRenderingModeHeader", "Center of Mass Drawing (Edit)") ); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_All); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Selected); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderingModeSim", LOCTEXT("CenterOfMassRenderingModeSimHeader", "Center of Mass Drawing (Simulation)") ); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_All); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_Selected); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_None); } } ) ); Section.AddSubMenu( TEXT("MeshRenderModeSubMenu"), LOCTEXT("MeshRenderModeSubMenu", "Mesh"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorRenderingMode", LOCTEXT("MeshRenderModeHeader", "Mesh Drawing (Edit)") ); Section.AddMenuEntry(Commands.MeshRenderingMode_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorRenderingModeSim", LOCTEXT("MeshRenderModeSimHeader", "Mesh Drawing (Simulation)") ); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_None); } } ) ); Section.AddSubMenu( TEXT("CollisionRenderModeSubMenu"), LOCTEXT("CollisionRenderModeSubMenu", "Bodies"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionRenderSettings", LOCTEXT("CollisionRenderSettingsHeader", "Body Drawing") ); Section.AddMenuEntry(Commands.RenderOnlySelectedSolid); Section.AddMenuEntry(Commands.HideSimulatedBodies); Section.AddMenuEntry(Commands.HideKinematicBodies); Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("CollisionOpacity"), WeakPhysicsAssetEditor.Pin()->MakeCollisionOpacityWidget(), LOCTEXT("CollisionOpacityLabel", "Collision Opacity") )); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionMode", LOCTEXT("CollisionRenderModeHeader", "Body Drawing (Edit)") ); Section.AddMenuEntry(Commands.CollisionRenderingMode_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_None); Section.AddMenuEntry(Commands.HighlightOverlappingBodies); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionModeSim", LOCTEXT("CollisionRenderModeSimHeader", "Body Drawing (Simulation)") ); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_None); } } ) ); Section.AddSubMenu( TEXT("ConstraintConstraintModeSubMenu"), LOCTEXT("ConstraintConstraintModeSubMenu", "Constraints"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraints", LOCTEXT("ConstraintHeader", "Constraints") ); Section.AddMenuEntry(Commands.DrawConstraintsAsPoints); Section.AddMenuEntry(Commands.DrawViolatedLimits); Section.AddMenuEntry(Commands.RenderOnlySelectedConstraints); Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("ConstraintScale"), WeakPhysicsAssetEditor.Pin()->MakeConstraintScaleWidget(), LOCTEXT("ConstraintScaleLabel", "Constraint Scale") )); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraintMode", LOCTEXT("ConstraintRenderModeHeader", "Constraint Drawing (Edit)") ); Section.AddMenuEntry(Commands.ConstraintRenderingMode_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllLimits); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraintModeSim", LOCTEXT("ConstraintRenderModeSimHeader", "Constraint Drawing (Simulation)") ); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllLimits); } } ) ); } } ) ); };
1131 Вызывает ExtendMenuWithPhysicsRenderingSection("Persona.AnimViewportCharacterMenu")
1133 Вызывает ExtendMenuWithPhysicsRenderingSection("AnimationEditor.ViewportToolbar.Show")
1135 Объявляет — static const FName PhysicsMenuName("Persona.AnimViewportPhysicsMenu");
1136 Объявляет — UToolMenu* ExtendablePhysicsMenu = UToolMenus::Get()->ExtendMenu(PhysicsMenuName);
1137 Вызывает ExtendablePhysicsMenu->AddDynamicSection("AnimViewportPhysicsMenu", FNewToolMenuDelegate::CreateLambda([](UToolMenu* PhysicsMenu) { TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(PhysicsMenu->Context); if (PhysicsAssetEditor) { FToolMenuSection& Section = PhysicsMenu->AddSection("AnimViewportPhysicsMenu", LOCTEXT("ViewMenu_AnimViewportPhysicsMenu", "Physics Menu")); FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor"); FDetailsViewArgs DetailsViewArgs; DetailsViewArgs.bAllowSearch = false; DetailsViewArgs.NameAreaSettings = FDetailsViewArgs::HideNameArea; TSharedPtr<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs); DetailsView->SetObject(PhysicsAssetEditor->GetSharedData()->EditorOptions); DetailsView->OnFinishedChangingProperties().AddLambda([WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](const FPropertyChangedEvent& InEvent) { WeakPhysicsAssetEditor.Pin()->GetSharedData()->EditorOptions->SaveConfig(); }); Section.AddEntry(FToolMenuEntry::InitWidget("PhysicsEditorOptions", DetailsView.ToSharedRef(), FText())); } }))
```

<a id="sym-1075417"></a>

## FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 936 · function

```
void FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902(FName InMenuName)
```

Лямбда AST · строки 936–1128

```
935 Захват лямбды — [MenuOwner = this]
937 Объявляет — FToolMenuOwnerScoped OwnerScoped(MenuOwner);
939 Объявляет — UToolMenu* ExtendableCharacterMenu = UToolMenus::Get()->ExtendMenu(InMenuName);
940 Вызывает ExtendableCharacterMenu->AddDynamicSection( "PhysicsCharacterMenu", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* CharacterMenu) { TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(CharacterMenu->Context); if (PhysicsAssetEditor) { FToolMenuSection& Section = CharacterMenu->AddSection( "PhysicsAssetShowCommands", LOCTEXT("PhysicsShowCommands", "Physics Rendering"), FToolMenuInsert("AnimViewportSceneElements", EToolMenuInsertType::Before) ); Section.AddSubMenu( TEXT("MassPropertiesSubMenu"), LOCTEXT("MassPropertiesSubMenu", "Mass Properties"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderSettings", LOCTEXT("CenterOfMassRenderSettingsHeader", "Center of Mass Drawing") ); Section.AddMenuEntry(Commands.DrawBodyMass); Section.AddMenuEntry(Commands.HideCenterOfMassForKinematicBodies); Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("CoMMarkerScale"), WeakPhysicsAssetEditor.Pin()->MakeCoMMarkerScaleWidget(), LOCTEXT("CoMMarkerScaleLabel", "Marker Scale") )); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderingMode", LOCTEXT("CenterOfMassRenderingModeHeader", "Center of Mass Drawing (Edit)") ); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_All); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Selected); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderingModeSim", LOCTEXT("CenterOfMassRenderingModeSimHeader", "Center of Mass Drawing (Simulation)") ); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_All); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_Selected); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_None); } } ) ); Section.AddSubMenu( TEXT("MeshRenderModeSubMenu"), LOCTEXT("MeshRenderModeSubMenu", "Mesh"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorRenderingMode", LOCTEXT("MeshRenderModeHeader", "Mesh Drawing (Edit)") ); Section.AddMenuEntry(Commands.MeshRenderingMode_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorRenderingModeSim", LOCTEXT("MeshRenderModeSimHeader", "Mesh Drawing (Simulation)") ); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_None); } } ) ); Section.AddSubMenu( TEXT("CollisionRenderModeSubMenu"), LOCTEXT("CollisionRenderModeSubMenu", "Bodies"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionRenderSettings", LOCTEXT("CollisionRenderSettingsHeader", "Body Drawing") ); Section.AddMenuEntry(Commands.RenderOnlySelectedSolid); Section.AddMenuEntry(Commands.HideSimulatedBodies); Section.AddMenuEntry(Commands.HideKinematicBodies); Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("CollisionOpacity"), WeakPhysicsAssetEditor.Pin()->MakeCollisionOpacityWidget(), LOCTEXT("CollisionOpacityLabel", "Collision Opacity") )); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionMode", LOCTEXT("CollisionRenderModeHeader", "Body Drawing (Edit)") ); Section.AddMenuEntry(Commands.CollisionRenderingMode_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_None); Section.AddMenuEntry(Commands.HighlightOverlappingBodies); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionModeSim", LOCTEXT("CollisionRenderModeSimHeader", "Body Drawing (Simulation)") ); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_None); } } ) ); Section.AddSubMenu( TEXT("ConstraintConstraintModeSubMenu"), LOCTEXT("ConstraintConstraintModeSubMenu", "Constraints"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraints", LOCTEXT("ConstraintHeader", "Constraints") ); Section.AddMenuEntry(Commands.DrawConstraintsAsPoints); Section.AddMenuEntry(Commands.DrawViolatedLimits); Section.AddMenuEntry(Commands.RenderOnlySelectedConstraints); Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("ConstraintScale"), WeakPhysicsAssetEditor.Pin()->MakeConstraintScaleWidget(), LOCTEXT("ConstraintScaleLabel", "Constraint Scale") )); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraintMode", LOCTEXT("ConstraintRenderModeHeader", "Constraint Drawing (Edit)") ); Section.AddMenuEntry(Commands.ConstraintRenderingMode_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllLimits); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraintModeSim", LOCTEXT("ConstraintRenderModeSimHeader", "Constraint Drawing (Simulation)") ); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllLimits); } } ) ); } } ) )
```

<a id="sym-1075418"></a>

## FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 944 · function

```
FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02(UToolMenu* CharacterMenu)
```

Лямбда AST · строки 944–1125

```
943 Захват лямбды — []
945 Объявляет — TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(CharacterMenu->Context);
947 Если (PhysicsAssetEditor)
949   Объявляет — FToolMenuSection& Section = CharacterMenu->AddSection( "PhysicsAssetShowCommands", LOCTEXT("PhysicsShowCommands", "Physics Rendering"), FToolMenuInsert("AnimViewportSceneElements", EToolMenuInsertType::Before) );
955   Вызывает Section.AddSubMenu( TEXT("MassPropertiesSubMenu"), LOCTEXT("MassPropertiesSubMenu", "Mass Properties"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderSettings", LOCTEXT("CenterOfMassRenderSettingsHeader", "Center of Mass Drawing") ); Section.AddMenuEntry(Commands.DrawBodyMass); Section.AddMenuEntry(Commands.HideCenterOfMassForKinematicBodies); Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("CoMMarkerScale"), WeakPhysicsAssetEditor.Pin()->MakeCoMMarkerScaleWidget(), LOCTEXT("CoMMarkerScaleLabel", "Marker Scale") )); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderingMode", LOCTEXT("CenterOfMassRenderingModeHeader", "Center of Mass Drawing (Edit)") ); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_All); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Selected); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderingModeSim", LOCTEXT("CenterOfMassRenderingModeSimHeader", "Center of Mass Drawing (Simulation)") ); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_All); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_Selected); Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_None); } } ) )
1001   Вызывает Section.AddSubMenu( TEXT("MeshRenderModeSubMenu"), LOCTEXT("MeshRenderModeSubMenu", "Mesh"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorRenderingMode", LOCTEXT("MeshRenderModeHeader", "Mesh Drawing (Edit)") ); Section.AddMenuEntry(Commands.MeshRenderingMode_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorRenderingModeSim", LOCTEXT("MeshRenderModeSimHeader", "Mesh Drawing (Simulation)") ); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_None); } } ) )
1032   Вызывает Section.AddSubMenu( TEXT("CollisionRenderModeSubMenu"), LOCTEXT("CollisionRenderModeSubMenu", "Bodies"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionRenderSettings", LOCTEXT("CollisionRenderSettingsHeader", "Body Drawing") ); Section.AddMenuEntry(Commands.RenderOnlySelectedSolid); Section.AddMenuEntry(Commands.HideSimulatedBodies); Section.AddMenuEntry(Commands.HideKinematicBodies); Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("CollisionOpacity"), WeakPhysicsAssetEditor.Pin()->MakeCollisionOpacityWidget(), LOCTEXT("CollisionOpacityLabel", "Collision Opacity") )); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionMode", LOCTEXT("CollisionRenderModeHeader", "Body Drawing (Edit)") ); Section.AddMenuEntry(Commands.CollisionRenderingMode_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_None); Section.AddMenuEntry(Commands.HighlightOverlappingBodies); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionModeSim", LOCTEXT("CollisionRenderModeSimHeader", "Body Drawing (Simulation)") ); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_None); } } ) )
1081   Вызывает Section.AddSubMenu( TEXT("ConstraintConstraintModeSubMenu"), LOCTEXT("ConstraintConstraintModeSubMenu", "Constraints"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraints", LOCTEXT("ConstraintHeader", "Constraints") ); Section.AddMenuEntry(Commands.DrawConstraintsAsPoints); Section.AddMenuEntry(Commands.DrawViolatedLimits); Section.AddMenuEntry(Commands.RenderOnlySelectedConstraints); Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("ConstraintScale"), WeakPhysicsAssetEditor.Pin()->MakeConstraintScaleWidget(), LOCTEXT("ConstraintScaleLabel", "Constraint Scale") )); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraintMode", LOCTEXT("ConstraintRenderModeHeader", "Constraint Drawing (Edit)") ); Section.AddMenuEntry(Commands.ConstraintRenderingMode_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllLimits); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraintModeSim", LOCTEXT("ConstraintRenderModeSimHeader", "Constraint Drawing (Simulation)") ); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllLimits); } } ) )
```

<a id="sym-1075419"></a>

## FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02::__anon40537b390b02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 961 · function

```
FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02::__anon40537b390b02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 961–997

```
960 Захват лямбды — [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]
962 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
965 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderSettings", LOCTEXT("CenterOfMassRenderSettingsHeader", "Center of Mass Drawing") );
969 Вызывает Section.AddMenuEntry(Commands.DrawBodyMass)
970 Вызывает Section.AddMenuEntry(Commands.HideCenterOfMassForKinematicBodies)
971 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("CoMMarkerScale"), WeakPhysicsAssetEditor.Pin()->MakeCoMMarkerScaleWidget(), LOCTEXT("CoMMarkerScaleLabel", "Marker Scale") ))
979 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderingMode", LOCTEXT("CenterOfMassRenderingModeHeader", "Center of Mass Drawing (Edit)") );
983 Вызывает Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_All)
984 Вызывает Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Selected)
985 Вызывает Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_None)
989 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCenterOfMassRenderingModeSim", LOCTEXT("CenterOfMassRenderingModeSimHeader", "Center of Mass Drawing (Simulation)") );
993 Вызывает Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_All)
994 Вызывает Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_Selected)
995 Вызывает Section.AddMenuEntry(Commands.CenterOfMassRenderingMode_Simulation_None)
```

<a id="sym-1075420"></a>

## FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02::__anon40537b390c02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1007 · function

```
FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02::__anon40537b390c02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1007–1028

```
1006 Захват лямбды — []
1008 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
1010 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorRenderingMode", LOCTEXT("MeshRenderModeHeader", "Mesh Drawing (Edit)") );
1014 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Solid)
1015 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Wireframe)
1016 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_None)
1020 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorRenderingModeSim", LOCTEXT("MeshRenderModeSimHeader", "Mesh Drawing (Simulation)") );
1024 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Solid)
1025 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Wireframe)
1026 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_None)
```

<a id="sym-1075421"></a>

## FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02::__anon40537b390d02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1038 · function

```
FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02::__anon40537b390d02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1038–1077

```
1037 Захват лямбды — [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]
1039 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
1041 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionRenderSettings", LOCTEXT("CollisionRenderSettingsHeader", "Body Drawing") );
1045 Вызывает Section.AddMenuEntry(Commands.RenderOnlySelectedSolid)
1046 Вызывает Section.AddMenuEntry(Commands.HideSimulatedBodies)
1047 Вызывает Section.AddMenuEntry(Commands.HideKinematicBodies)
1048 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("CollisionOpacity"), WeakPhysicsAssetEditor.Pin()->MakeCollisionOpacityWidget(), LOCTEXT("CollisionOpacityLabel", "Collision Opacity") ))
1056 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionMode", LOCTEXT("CollisionRenderModeHeader", "Body Drawing (Edit)") );
1060 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Solid)
1061 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Wireframe)
1062 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_SolidWireframe)
1063 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_None)
1064 Вызывает Section.AddMenuEntry(Commands.HighlightOverlappingBodies)
1068 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorCollisionModeSim", LOCTEXT("CollisionRenderModeSimHeader", "Body Drawing (Simulation)") );
1072 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Solid)
1073 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Wireframe)
1074 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_SolidWireframe)
1075 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_None)
```

<a id="sym-1075422"></a>

## FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02::__anon40537b390e02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1087 · function

```
FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390902::__anon40537b390a02::__anon40537b390e02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1087–1121

```
1086 Захват лямбды — [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]
1088 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
1090 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraints", LOCTEXT("ConstraintHeader", "Constraints") );
1093 Вызывает Section.AddMenuEntry(Commands.DrawConstraintsAsPoints)
1094 Вызывает Section.AddMenuEntry(Commands.DrawViolatedLimits)
1095 Вызывает Section.AddMenuEntry(Commands.RenderOnlySelectedConstraints)
1096 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( TEXT("ConstraintScale"), WeakPhysicsAssetEditor.Pin()->MakeConstraintScaleWidget(), LOCTEXT("ConstraintScaleLabel", "Constraint Scale") ))
1103 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraintMode", LOCTEXT("ConstraintRenderModeHeader", "Constraint Drawing (Edit)") );
1107 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_None)
1108 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllPositions)
1109 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllLimits)
1113 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsAssetEditorConstraintModeSim", LOCTEXT("ConstraintRenderModeSimHeader", "Constraint Drawing (Simulation)") );
1117 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_None)
1118 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllPositions)
1119 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllLimits)
```

<a id="sym-1075423"></a>

## FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390f02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1138 · function

```
FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390f02(UToolMenu* PhysicsMenu)
```

Лямбда AST · строки 1138–1155

```
1137 Захват лямбды — []
1139 Объявляет — TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditor::GetPhysicsAssetEditorFromToolContext(PhysicsMenu->Context);
1140 Если (PhysicsAssetEditor)
1142   Объявляет — FToolMenuSection& Section = PhysicsMenu->AddSection("AnimViewportPhysicsMenu", LOCTEXT("ViewMenu_AnimViewportPhysicsMenu", "Physics Menu"));
1144   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
1146   Объявляет — FDetailsViewArgs DetailsViewArgs;
1147   Записывает в DetailsViewArgs.bAllowSearch значение false
1148   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
1149   Объявляет — TSharedPtr<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
1150   Вызывает DetailsView->SetObject(PhysicsAssetEditor->GetSharedData()->EditorOptions)
1151   Вызывает DetailsView->OnFinishedChangingProperties().AddLambda([WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()](const FPropertyChangedEvent& InEvent) { WeakPhysicsAssetEditor.Pin()->GetSharedData()->EditorOptions->SaveConfig(); })
1153   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("PhysicsEditorOptions", DetailsView.ToSharedRef(), FText()))
```

<a id="sym-1075424"></a>

## FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390f02::__anon40537b391002

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1151 · function

```
FPhysicsAssetEditor::ExtendViewportMenus::__anon40537b390f02::__anon40537b391002(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 1151–1151

```
1151 Захват лямбды — [WeakPhysicsAssetEditor = PhysicsAssetEditor.ToWeakPtr()]
1151 Вызывает WeakPhysicsAssetEditor.Pin()->GetSharedData()->EditorOptions->SaveConfig()
```

<a id="sym-1075425"></a>

## FPhysicsAssetEditor::BindCommands

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1158 · function

```
void FPhysicsAssetEditor::BindCommands()
```

AST · строки 1158–1932

```
1160 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
1162 Вызывает ToolkitCommands->MapAction( Commands.RegenerateBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ResetBoneCollision), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1167 Вызывает ToolkitCommands->MapAction( Commands.CreateBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ResetBoneCollision), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1172 Вызывает ToolkitCommands->MapAction( Commands.CreateBodyWithBox, FExecuteAction::CreateSPLambda(this, [this]() { this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_Box, this->ShouldCreateConstraintsWhenCreatingBodies()); }), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1177 Вызывает ToolkitCommands->MapAction( Commands.CreateBodyWithSphere, FExecuteAction::CreateSPLambda(this, [this]() { this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_Sphere, this->ShouldCreateConstraintsWhenCreatingBodies()); }), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1182 Вызывает ToolkitCommands->MapAction( Commands.CreateBodyWithSphyl, FExecuteAction::CreateSPLambda(this, [this]() { this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_Sphyl, this->ShouldCreateConstraintsWhenCreatingBodies()); }), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1187 Вызывает ToolkitCommands->MapAction( Commands.CreateBodyWithSingleConvex, FExecuteAction::CreateSPLambda(this, [this]() { this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_SingleConvexHull, this->ShouldCreateConstraintsWhenCreatingBodies()); }), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1192 Вызывает ToolkitCommands->MapAction( Commands.CreateBodyWithMultiConvex, FExecuteAction::CreateSPLambda(this, [this]() { this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_MultiConvexHull, this->ShouldCreateConstraintsWhenCreatingBodies()); }), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1197 Вызывает ToolkitCommands->MapAction( Commands.CreateBodyWithTaperedCapsule, FExecuteAction::CreateSPLambda(this, [this]() { this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_TaperedCapsule, this->ShouldCreateConstraintsWhenCreatingBodies()); }), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1202 Вызывает ToolkitCommands->MapAction( Commands.CreateBodyShouldCreateConstraints, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleCreateConstraintsWhenCreatingBodies), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::ShouldCreateConstraintsWhenCreatingBodies))
1208 Вызывает ToolkitCommands->MapAction( Commands.CreateOrRegenerateBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ResetBoneCollision), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1213 Вызывает ToolkitCommands->MapAction( Commands.CopyProperties, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCopyProperties), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanCopyProperties), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCopyProperties))
1219 Вызывает ToolkitCommands->MapAction( Commands.PasteProperties, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnPasteProperties), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanPasteProperties))
1224 Вызывает ToolkitCommands->MapAction( Commands.CopyBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCopyBodies), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanCopyBodies), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCopyBodies))
1230 Вызывает ToolkitCommands->MapAction( Commands.PasteBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnPasteBodies), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanPasteBodies))
1235 Вызывает ToolkitCommands->MapAction( Commands.CopyShapes, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCopyShapes), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanCopyShapes))
1240 Вызывает ToolkitCommands->MapAction( Commands.PasteShapes, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnPasteShapes), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanPasteShapes))
1245 Вызывает ToolkitCommands->MapAction( Commands.CopyBodyName, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCopyBodyName), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanCopyBodyName))
1250 Вызывает ToolkitCommands->MapAction( Commands.RepeatLastSimulation, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnRepeatLastSimulation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsToggleSimulation))
1256 Вызывает ToolkitCommands->MapAction( Commands.SimulationNoGravity, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleSimulationNoGravity), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsNoGravitySimulationEnabled))
1262 Вызывает ToolkitCommands->MapAction( Commands.SimulationFloorCollision, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleSimulationFloorCollision), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsSimulationFloorCollisionEnabled))
1268 Вызывает ToolkitCommands->MapAction( Commands.SelectedSimulation, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleSimulation, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsSelectedSimulation))
1274 Вызывает ToolkitCommands->MapAction( Commands.SimulationAll, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleSimulation, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsFullSimulation))
1280 Вызывает ToolkitCommands->MapAction( Commands.DisableCollision, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetCollision, false), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetCollision, false))
1285 Вызывает ToolkitCommands->MapAction( Commands.DisableCollisionAll, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetCollisionAll, false), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetCollisionAll, false))
1290 Вызывает ToolkitCommands->MapAction( Commands.EnableCollision, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetCollision, true), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetCollision, true))
1295 Вызывает ToolkitCommands->MapAction( Commands.EnableCollisionAll, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetCollisionAll, true), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetCollisionAll, true))
1300 Вызывает ToolkitCommands->MapAction( Commands.PrimitiveQueryAndPhysics, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetPrimitiveCollision, ECollisionEnabled::QueryAndPhysics), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetPrimitiveCollision, ECollisionEnabled::QueryAndPhysics), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsPrimitiveCollisionChecked, ECollisionEnabled::QueryAndPhysics))
1306 Вызывает ToolkitCommands->MapAction( Commands.PrimitiveQueryAndProbe, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetPrimitiveCollision, ECollisionEnabled::QueryAndProbe), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetPrimitiveCollision, ECollisionEnabled::QueryAndProbe), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsPrimitiveCollisionChecked, ECollisionEnabled::QueryAndProbe))
1312 Вызывает ToolkitCommands->MapAction( Commands.PrimitiveQueryOnly, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetPrimitiveCollision, ECollisionEnabled::QueryOnly), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetPrimitiveCollision, ECollisionEnabled::QueryOnly), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsPrimitiveCollisionChecked, ECollisionEnabled::QueryOnly))
1318 Вызывает ToolkitCommands->MapAction( Commands.PrimitivePhysicsOnly, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetPrimitiveCollision, ECollisionEnabled::PhysicsOnly), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetPrimitiveCollision, ECollisionEnabled::PhysicsOnly), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsPrimitiveCollisionChecked, ECollisionEnabled::PhysicsOnly))
1324 Вызывает ToolkitCommands->MapAction( Commands.PrimitiveProbeOnly, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetPrimitiveCollision, ECollisionEnabled::ProbeOnly), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetPrimitiveCollision, ECollisionEnabled::ProbeOnly), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsPrimitiveCollisionChecked, ECollisionEnabled::ProbeOnly))
1330 Вызывает ToolkitCommands->MapAction( Commands.PrimitiveNoCollision, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetPrimitiveCollision, ECollisionEnabled::NoCollision), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetPrimitiveCollision, ECollisionEnabled::NoCollision), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsPrimitiveCollisionChecked, ECollisionEnabled::NoCollision))
1336 Вызывает ToolkitCommands->MapAction( Commands.PrimitiveContributeToMass, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetPrimitiveContributeToMass), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanSetPrimitiveContributeToMass), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::GetPrimitiveContributeToMass))
1342 Вызывает ToolkitCommands->MapAction( Commands.WeldToBody, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnWeldToBody), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanWeldToBody))
1347 Вызывает ToolkitCommands->MapAction( Commands.AddSphere, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnAddSphere), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanAddPrimitive, EAggCollisionShape::Sphere))
1352 Вызывает ToolkitCommands->MapAction( Commands.AddSphyl, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnAddSphyl), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanAddPrimitive, EAggCollisionShape::Sphyl))
1357 Вызывает ToolkitCommands->MapAction( Commands.AddBox, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnAddBox), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanAddPrimitive, EAggCollisionShape::Box))
1362 Вызывает ToolkitCommands->MapAction( Commands.AddTaperedCapsule, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnAddTaperedCapsule), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanAddPrimitive, EAggCollisionShape::TaperedCapsule))
1367 Вызывает ToolkitCommands->MapAction( Commands.DeletePrimitive, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnDeletePrimitive), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasSelectedBodyAndIsNotSimulation))
1372 Вызывает ToolkitCommands->MapAction( Commands.DuplicatePrimitive, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnDuplicatePrimitive), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanDuplicatePrimitive))
1377 Вызывает ToolkitCommands->MapAction( Commands.ConstrainChildBodiesToParentBody, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConstrainChildBodiesToParentBody), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasMoreThanOneSelectedBodyAndIsNotSimulation))
1382 Вызывает ToolkitCommands->MapAction( Commands.ResetConstraint, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnResetConstraint), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation))
1387 Вызывает ToolkitCommands->MapAction( Commands.SnapConstraint, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSnapConstraint, EConstraintTransformComponentFlags::All), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation))
1392 Вызывает ToolkitCommands->MapAction( Commands.SnapConstraintChildPosition, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSnapConstraint, EConstraintTransformComponentFlags::ChildPosition), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation))
1397 Вызывает ToolkitCommands->MapAction( Commands.SnapConstraintChildOrientation, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSnapConstraint, EConstraintTransformComponentFlags::ChildRotation), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation))
1402 Вызывает ToolkitCommands->MapAction( Commands.SnapConstraintParentPosition, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSnapConstraint, EConstraintTransformComponentFlags::ParentPosition), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation))
1407 Вызывает ToolkitCommands->MapAction( Commands.SnapConstraintParentOrientation, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSnapConstraint, EConstraintTransformComponentFlags::ParentRotation), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation))
1412 Вызывает ToolkitCommands->MapAction( Commands.ConvertToBallAndSocket, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConvertToBallAndSocket), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanEditConstraintProperties))
1417 Вызывает ToolkitCommands->MapAction( Commands.ConvertToHinge, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConvertToHinge), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanEditConstraintProperties))
1422 Вызывает ToolkitCommands->MapAction( Commands.ConvertToPrismatic, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConvertToPrismatic), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanEditConstraintProperties))
1427 Вызывает ToolkitCommands->MapAction( Commands.ConvertToSkeletal, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConvertToSkeletal), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::CanEditConstraintProperties))
1432 Вызывает ToolkitCommands->MapAction( Commands.DeleteConstraint, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnDeleteConstraint), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation))
1437 Вызывает ToolkitCommands->MapAction( Commands.MakeBodyKinematic, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetBodyPhysicsType, EPhysicsType::PhysType_Kinematic ), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsBodyPhysicsType, EPhysicsType::PhysType_Kinematic ) )
1443 Вызывает ToolkitCommands->MapAction( Commands.MakeBodySimulated, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetBodyPhysicsType, EPhysicsType::PhysType_Simulated ), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsBodyPhysicsType, EPhysicsType::PhysType_Simulated ) )
1449 Вызывает ToolkitCommands->MapAction( Commands.MakeBodyDefault, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSetBodyPhysicsType, EPhysicsType::PhysType_Default ), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsBodyPhysicsType, EPhysicsType::PhysType_Default ) )
1455 Вызывает ToolkitCommands->MapAction( Commands.KinematicAllBodiesBelow, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::SetBodiesBelowSelectedPhysicsType, EPhysicsType::PhysType_Kinematic, true), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1460 Вызывает ToolkitCommands->MapAction( Commands.SimulatedAllBodiesBelow, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::SetBodiesBelowSelectedPhysicsType, EPhysicsType::PhysType_Simulated, true), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1465 Вызывает ToolkitCommands->MapAction( Commands.MakeAllBodiesBelowDefault, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::SetBodiesBelowSelectedPhysicsType, EPhysicsType::PhysType_Default, true), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1470 Вызывает ToolkitCommands->MapAction( Commands.DeleteBody, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnDeleteBody), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1475 Вызывает ToolkitCommands->MapAction( Commands.DeleteAllBodiesBelow, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnDeleteAllBodiesBelow), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1480 Вызывает ToolkitCommands->MapAction( Commands.DeleteSelected, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnDeleteSelection), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1485 Вызывает ToolkitCommands->MapAction( Commands.CycleConstraintOrientation, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCycleConstraintOrientation), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1490 Вызывает ToolkitCommands->MapAction( Commands.CycleConstraintActive, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCycleConstraintActive), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1495 Вызывает ToolkitCommands->MapAction( Commands.ToggleSwing1, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleSwing1), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsSwing1Locked))
1501 Вызывает ToolkitCommands->MapAction( Commands.ToggleSwing2, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleSwing2), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsSwing2Locked))
1507 Вызывает ToolkitCommands->MapAction( Commands.ToggleTwist, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleTwist), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsTwistLocked))
1513 Вызывает ToolkitCommands->MapAction( Commands.SelectAllBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSelectAllBodies), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1518 Вызывает ToolkitCommands->MapAction( Commands.SelectSimulatedBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSelectSimulatedBodies), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1523 Вызывает ToolkitCommands->MapAction( Commands.SelectKinematicBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSelectKinematicBodies), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1528 Вызывает ToolkitCommands->MapAction( Commands.SelectShapesQueryOnly, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSelectShapes, ECollisionEnabled::QueryOnly), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1533 Вызывает ToolkitCommands->MapAction( Commands.SelectShapesQueryAndPhysics, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSelectShapes, ECollisionEnabled::QueryAndPhysics), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1538 Вызывает ToolkitCommands->MapAction( Commands.SelectShapesPhysicsOnly, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSelectShapes, ECollisionEnabled::PhysicsOnly), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1543 Вызывает ToolkitCommands->MapAction( Commands.SelectShapesQueryAndProbe, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSelectShapes, ECollisionEnabled::QueryAndProbe), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1548 Вызывает ToolkitCommands->MapAction( Commands.SelectShapesProbeOnly, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSelectShapes, ECollisionEnabled::ProbeOnly), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1553 Вызывает ToolkitCommands->MapAction( Commands.ImportMLLevelSet, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ImportMLLevelSetFromDataTable), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1558 Вызывает ToolkitCommands->MapAction( Commands.GenerateSkinnedTriangleMesh, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::GenerateSkinnedTriangleMesh), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1563 Вызывает ToolkitCommands->MapAction( Commands.SelectAllConstraints, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnSelectAllConstraints), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1568 Вызывает ToolkitCommands->MapAction( Commands.ToggleSelectionType, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleSelectionType, true), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1573 Вызывает ToolkitCommands->MapAction( Commands.ToggleSelectionTypeWithUserConstraints, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleSelectionType, false), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1578 Вызывает ToolkitCommands->MapAction( Commands.ToggleShowSelected, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleShowSelected), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1583 Вызывает ToolkitCommands->MapAction( Commands.ShowSelected, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnShowSelected), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1588 Вызывает ToolkitCommands->MapAction( Commands.HideSelected, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnHideSelected), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1593 Вызывает ToolkitCommands->MapAction( Commands.ToggleShowOnlyColliding, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleShowOnlyColliding), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasOneSelectedBodyAndIsNotSimulation))
1598 Вызывает ToolkitCommands->MapAction( Commands.ToggleShowOnlyConstrained, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleShowOnlyConstrained), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HasSelectedBodyOrConstraintAndIsNotSimulation))
1603 Вызывает ToolkitCommands->MapAction( Commands.ToggleShowOnlySelected, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnToggleShowOnlySelected), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1608 Вызывает ToolkitCommands->MapAction( Commands.ShowAll, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnShowAll), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1613 Вызывает ToolkitCommands->MapAction( Commands.HideAll, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnHideAll), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1618 Вызывает ToolkitCommands->MapAction( Commands.DeselectAll, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnDeselectAll), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation))
1623 Вызывает ToolkitCommands->MapAction( Commands.Mirror, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::Mirror), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation) )
1629 Записывает в ViewportCommandList значение MakeShared<FUICommandList_Pinnable>()
1631 Вызывает ViewportCommandList->BeginGroup(TEXT("MeshRenderingMode"))
1633 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Solid, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Solid, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Solid, false))
1639 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Wireframe, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Wireframe, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Wireframe, false))
1645 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_None, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::None, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::None, false))
1651 Вызывает ViewportCommandList->EndGroup()
1653 Вызывает ViewportCommandList->BeginGroup(TEXT("CenterOfMassRenderingMode"))
1655 Вызывает ViewportCommandList->MapAction( Commands.CenterOfMassRenderingMode_All, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::All, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::All, false))
1661 Вызывает ViewportCommandList->MapAction( Commands.CenterOfMassRenderingMode_Selected, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::Selected, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::Selected, false))
1667 Вызывает ViewportCommandList->MapAction( Commands.CenterOfMassRenderingMode_None, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::None, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::None, false))
1673 Вызывает ViewportCommandList->EndGroup()
1675 Вызывает ViewportCommandList->BeginGroup(TEXT("CollisionRenderingMode"))
1677 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Solid, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Solid, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Solid, false))
1683 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Wireframe, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Wireframe, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Wireframe, false))
1689 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_SolidWireframe, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::SolidWireframe, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::SolidWireframe, false))
1695 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_None, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::None, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::None, false))
1701 Вызывает ViewportCommandList->EndGroup()
1703 Вызывает ViewportCommandList->BeginGroup(TEXT("ConstraintRenderingMode"))
1705 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_None, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::None, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::None, false))
1711 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_AllPositions, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllPositions, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllPositions, false))
1717 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_AllLimits, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllLimits, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllLimits, false))
1723 Вызывает ViewportCommandList->EndGroup()
1725 Вызывает ViewportCommandList->BeginGroup(TEXT("MeshRenderingMode_Simulation"))
1727 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Simulation_Solid, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Solid, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Solid, true))
1733 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Simulation_Wireframe, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Wireframe, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Wireframe, true))
1739 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Simulation_None, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::None, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::None, true))
1745 Вызывает ViewportCommandList->EndGroup()
1747 Вызывает ViewportCommandList->BeginGroup(TEXT("CenterOfMassRenderingMode_Simulation"))
1749 Вызывает ViewportCommandList->MapAction( Commands.CenterOfMassRenderingMode_Simulation_All, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::All, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::All, true))
1755 Вызывает ViewportCommandList->MapAction( Commands.CenterOfMassRenderingMode_Simulation_Selected, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::Selected, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::Selected, true))
1761 Вызывает ViewportCommandList->MapAction( Commands.CenterOfMassRenderingMode_Simulation_None, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::None, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCenterOfMassRenderingMode, EPhysicsAssetEditorCenterOfMassViewMode::None, true))
1767 Вызывает ViewportCommandList->EndGroup()
1769 Вызывает ViewportCommandList->BeginGroup(TEXT("CollisionRenderingMode_Simulation"))
1771 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Simulation_Solid, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Solid, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Solid, true))
1777 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Simulation_Wireframe, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Wireframe, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Wireframe, true))
1783 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Simulation_SolidWireframe, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::SolidWireframe, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::SolidWireframe, true))
1789 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Simulation_None, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::None, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::None, true))
1795 Вызывает ViewportCommandList->EndGroup()
1797 Вызывает ViewportCommandList->BeginGroup(TEXT("ConstraintRenderingMode_Simulation"))
1799 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_Simulation_None, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::None, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::None, true))
1805 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_Simulation_AllPositions, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllPositions, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllPositions, true))
1811 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_Simulation_AllLimits, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllLimits, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllLimits, true))
1817 Вызывает ViewportCommandList->EndGroup()
1819 Вызывает ViewportCommandList->MapAction( Commands.RenderOnlySelectedSolid, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ToggleRenderOnlySelectedSolid), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsRenderingOnlySelectedSolid))
1825 Вызывает ViewportCommandList->MapAction( Commands.HideSimulatedBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ToggleHideSimulatedBodies), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsHidingSimulatedBodies))
1831 Вызывает ViewportCommandList->MapAction( Commands.HideKinematicBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ToggleHideKinematicBodies), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsHidingKinematicBodies))
1837 Вызывает ViewportCommandList->MapAction( Commands.HighlightOverlappingBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ToggleHighlightOverlappingBodies), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsHighlightOverlappingBodies))
1843 Вызывает ViewportCommandList->MapAction( Commands.DrawBodyMass, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ToggleHideBodyMass), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsDrawingBodyMass))
1849 Вызывает ViewportCommandList->MapAction( Commands.HideCenterOfMassForKinematicBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ToggleHideCenterOfMassForKinematicBodies), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsHidingCenterOfMassForKinematicBodies))
1855 Вызывает ViewportCommandList->MapAction( Commands.DrawConstraintsAsPoints, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ToggleDrawConstraintsAsPoints), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsDrawingConstraintsAsPoints))
1861 Вызывает ViewportCommandList->MapAction( Commands.DrawViolatedLimits, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ToggleDrawViolatedLimits), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsDrawingViolatedLimits))
1867 Вызывает ViewportCommandList->MapAction( Commands.RenderOnlySelectedConstraints, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::ToggleRenderOnlySelectedConstraints), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsAssetEditor::IsRenderingOnlySelectedConstraints))
1873 Записывает в SkeletonTreeCommandList значение MakeShared<FUICommandList_Pinnable>()
1875 Вызывает SkeletonTreeCommandList->MapAction( Commands.ShowBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HandleToggleShowBodies), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FPhysicsAssetEditor::GetShowBodiesChecked) )
1882 Вызывает SkeletonTreeCommandList->MapAction( Commands.ShowSimulatedBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HandleToggleShowSimulatedBodies), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsShowBodiesChecked), FGetActionCheckState::CreateSP(this, &FPhysicsAssetEditor::GetShowSimulatedBodiesChecked) )
1889 Вызывает SkeletonTreeCommandList->MapAction( Commands.ShowKinematicBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HandleToggleShowKinematicBodies), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsShowBodiesChecked), FGetActionCheckState::CreateSP(this, &FPhysicsAssetEditor::GetShowKinematicBodiesChecked) )
1896 Вызывает SkeletonTreeCommandList->MapAction( Commands.ShowConstraints, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HandleToggleShowConstraints), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FPhysicsAssetEditor::GetShowConstraintsChecked) )
1903 Вызывает SkeletonTreeCommandList->MapAction( Commands.ShowCrossConstraints, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HandleToggleShowCrossConstraints), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsShowConstraintsChecked), FGetActionCheckState::CreateSP(this, &FPhysicsAssetEditor::GetShowCrossConstraintsChecked) )
1910 Вызывает SkeletonTreeCommandList->MapAction( Commands.ShowParentChildConstraints, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HandleToggleShowParentChildConstraints), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsShowConstraintsChecked), FGetActionCheckState::CreateSP(this, &FPhysicsAssetEditor::GetShowParentChildConstraintsChecked) )
1917 Вызывает SkeletonTreeCommandList->MapAction( Commands.ShowConstraintsOnParentBodies, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HandleToggleShowConstraintsOnParentBodies), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsShowConstraintsChecked), FGetActionCheckState::CreateSP(this, &FPhysicsAssetEditor::GetShowConstraintsOnParentBodiesChecked) )
1924 Вызывает SkeletonTreeCommandList->MapAction( Commands.ShowPrimitives, FExecuteAction::CreateSP(this, &FPhysicsAssetEditor::HandleToggleShowPrimitives), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FPhysicsAssetEditor::GetShowPrimitivesChecked) )
1931 Вызывает SkeletonTree->GetPinnedCommandList()->BindCommandList(SkeletonTreeCommandList.ToSharedRef())
```

<a id="sym-1075426"></a>

## FPhysicsAssetEditor::BindCommands::__anon40537b391102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1174 · function

```
FPhysicsAssetEditor::BindCommands::__anon40537b391102()
```

Лямбда AST · строки 1174–1174

```
1174 Захват лямбды — [this]
1174 Вызывает this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_Box, this->ShouldCreateConstraintsWhenCreatingBodies())
```

<a id="sym-1075427"></a>

## FPhysicsAssetEditor::BindCommands::__anon40537b391202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1179 · function

```
FPhysicsAssetEditor::BindCommands::__anon40537b391202()
```

Лямбда AST · строки 1179–1179

```
1179 Захват лямбды — [this]
1179 Вызывает this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_Sphere, this->ShouldCreateConstraintsWhenCreatingBodies())
```

<a id="sym-1075428"></a>

## FPhysicsAssetEditor::BindCommands::__anon40537b391302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1184 · function

```
FPhysicsAssetEditor::BindCommands::__anon40537b391302()
```

Лямбда AST · строки 1184–1184

```
1184 Захват лямбды — [this]
1184 Вызывает this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_Sphyl, this->ShouldCreateConstraintsWhenCreatingBodies())
```

<a id="sym-1075429"></a>

## FPhysicsAssetEditor::BindCommands::__anon40537b391402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1189 · function

```
FPhysicsAssetEditor::BindCommands::__anon40537b391402()
```

Лямбда AST · строки 1189–1189

```
1189 Захват лямбды — [this]
1189 Вызывает this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_SingleConvexHull, this->ShouldCreateConstraintsWhenCreatingBodies())
```

<a id="sym-1075430"></a>

## FPhysicsAssetEditor::BindCommands::__anon40537b391502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1194 · function

```
FPhysicsAssetEditor::BindCommands::__anon40537b391502()
```

Лямбда AST · строки 1194–1194

```
1194 Захват лямбды — [this]
1194 Вызывает this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_MultiConvexHull, this->ShouldCreateConstraintsWhenCreatingBodies())
```

<a id="sym-1075431"></a>

## FPhysicsAssetEditor::BindCommands::__anon40537b391602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1199 · function

```
FPhysicsAssetEditor::BindCommands::__anon40537b391602()
```

Лямбда AST · строки 1199–1199

```
1199 Захват лямбды — [this]
1199 Вызывает this->CreateBodiesAndConstraintsForSelectedBones(EPhysAssetFitGeomType::EFG_TaperedCapsule, this->ShouldCreateConstraintsWhenCreatingBodies())
```

<a id="sym-1075432"></a>

## FPhysicsAssetEditor::Mirror

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1934 · function

```
void FPhysicsAssetEditor::Mirror()
```

AST · строки 1934–1941

```
1936 Вызывает SharedData->Mirror()
1938 Вызывает RecreatePhysicsState()
1939 Вызывает RefreshHierarchyTree()
1940 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075433"></a>

## FPhysicsAssetEditor::AddAdvancedMenuWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1943 · function

```
void FPhysicsAssetEditor::AddAdvancedMenuWidget(FMenuBuilder & InMenuBuilder)
```

AST · строки 1943–1955

```
1945 Вызывает InMenuBuilder.BeginSection("Advanced", LOCTEXT("AdvancedHeading", "Advanced"))
1946 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("AddCollisionfromStaticMesh", "Copy Collision From StaticMesh"), LOCTEXT("AddCollisionfromStaticMesh_Tooltip", "Copy convex collision from a specified static mesh"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.AddWidget(BuildStaticMeshAssetPicker(), FText(), true); }) )
1954 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1075434"></a>

## FPhysicsAssetEditor::AddAdvancedMenuWidget::__anon40537b391702

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1950 · function

```
FPhysicsAssetEditor::AddAdvancedMenuWidget::__anon40537b391702(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 1950–1952

```
1949 Захват лямбды — [this]
1951 Вызывает InSubMenuBuilder.AddWidget(BuildStaticMeshAssetPicker(), FText(), true)
```

<a id="sym-1075435"></a>

## FPhysicsAssetEditor::BuildMenuWidgetBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1957 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetBody(FMenuBuilder & InMenuBuilder)
```

AST · строки 1957–2079

```
1959 Вызывает InMenuBuilder.PushCommandList(GetToolkitCommands())
1961 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
1963 Операция — struct FLocal { static void FillPhysicsTypeMenu(FMenuBuilder& InSubMenuBuilder) { const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get(); const bool bExposeSimulationControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuSimulationControls; InSubMenuBuilder.BeginSection("BodyPhysicsTypeActions", LOCTEXT("BodyPhysicsTypeHeader", "Body Physics Type")); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.MakeBodyKinematic); if (bExposeSimulationControls) { InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.MakeBodySimulated); } InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.MakeBodyDefault); InSubMenuBuilder.EndSection(); InSubMenuBuilder.BeginSection("BodiesBelowPhysicsTypeActions", LOCTEXT("BodiesBelowPhysicsTypeHeader", "Bodies Below Physics Type")); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.KinematicAllBodiesBelow); if (bExposeSimulationControls) { InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SimulatedAllBodiesBelow); } InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.MakeAllBodiesBelowDefault); InSubMenuBuilder.EndSection(); } static void FillCollisionMenu(FMenuBuilder& InSubMenuBuilder) { const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get(); const bool bExposeSimulationControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuSimulationControls; InSubMenuBuilder.BeginSection("CollisionHeader", LOCTEXT("CollisionHeader", "Collision")); InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.WeldToBody ); InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.EnableCollision ); InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.EnableCollisionAll ); InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.DisableCollision ); InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.DisableCollisionAll ); InSubMenuBuilder.EndSection(); InSubMenuBuilder.BeginSection("CollisionFilteringHeader", LOCTEXT("CollisionFilteringHeader", "Collision Filtering")); if (bExposeSimulationControls) { InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveQueryAndPhysics); } InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveQueryOnly); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveQueryAndProbe); if (bExposeSimulationControls) { InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitivePhysicsOnly); } InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveProbeOnly); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveNoCollision); InSubMenuBuilder.EndSection(); if (bExposeSimulationControls) { InSubMenuBuilder.BeginSection("MassHeader", LOCTEXT("MassHeader", "Mass")); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveContributeToMass); InSubMenuBuilder.EndSection(); } } }
2028 Объявляет — const bool bExposeSimulationControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuSimulationControls;
2029 Объявляет — const bool bExposeConstraintControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuConstraintControls;
2031 Вызывает InMenuBuilder.BeginSection( "BodyActions", LOCTEXT( "BodyHeader", "Body" ) )
2032 Вызывает InMenuBuilder.AddMenuEntry( Commands.RegenerateBodies )
2033 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("AddPrimitiveMenu", "Add Primitive"), LOCTEXT("AddPrimitiveMenu_ToolTip", "Add Primitives to this body"), FNewMenuDelegate::CreateStatic( &FillAddPrimitiveMenu ) )
2035 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("CollisionMenu", "Collision"), LOCTEXT("CollisionMenu_ToolTip", "Adjust body/body collision"), FNewMenuDelegate::CreateStatic( &FLocal::FillCollisionMenu ) )
2037 Если (bExposeConstraintControls)
2039   Вызывает InMenuBuilder.AddMenuEntry(Commands.ConstrainChildBodiesToParentBody)
2040   Вызывает InMenuBuilder.AddSubMenu(LOCTEXT("ConstraintMenu", "Constraints"), LOCTEXT("ConstraintMenu_ToolTip", "Constraint Operations"), FNewMenuDelegate::CreateSP(this, &FPhysicsAssetEditor::BuildMenuWidgetNewConstraint))
2044 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("BodyPhysicsTypeMenu", "Physics Type"), LOCTEXT("BodyPhysicsTypeMenu_ToolTip", "Physics Type"), FNewMenuDelegate::CreateStatic( &FLocal::FillPhysicsTypeMenu ) )
2047 Вызывает InMenuBuilder.AddSubMenu( Commands.ApplyPhysicalMaterial->GetLabel(), LOCTEXT("ApplyPhysicalMaterialSelected", "Apply a physical material to the selected bodies"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.AddWidget(BuildPhysicalMaterialAssetPicker(false), FText(), true); }), FUIAction(FExecuteAction(), FCanExecuteAction::CreateSP(this, &FPhysicsAssetEditor::IsNotSimulation)), NAME_None, EUserInterfaceActionType::Button )
2059 Вызывает InMenuBuilder.AddMenuEntry(Commands.CopyBodies)
2060 Вызывает InMenuBuilder.AddMenuEntry(Commands.PasteBodies)
2061 Вызывает InMenuBuilder.AddMenuEntry(Commands.CopyShapes)
2062 Вызывает InMenuBuilder.AddMenuEntry(Commands.PasteShapes)
2063 Вызывает InMenuBuilder.AddMenuEntry(Commands.CopyProperties)
2064 Вызывает InMenuBuilder.AddMenuEntry(Commands.PasteProperties)
2065 Вызывает InMenuBuilder.AddMenuEntry(Commands.CopyBodyName)
2066 Вызывает InMenuBuilder.AddMenuEntry( Commands.DeleteBody )
2067 Вызывает InMenuBuilder.AddMenuEntry( Commands.DeleteAllBodiesBelow )
2068 Вызывает InMenuBuilder.AddMenuEntry( Commands.Mirror )
2069 Вызывает InMenuBuilder.EndSection()
2071 Вызывает InMenuBuilder.BeginSection( "PhysicalAnimationProfile", LOCTEXT( "PhysicalAnimationProfileHeader", "Physical Animation Profile" ) )
2072 Вызывает InMenuBuilder.AddMenuEntry( Commands.AddBodyToPhysicalAnimationProfile )
2073 Вызывает InMenuBuilder.AddMenuEntry( Commands.RemoveBodyFromPhysicalAnimationProfile )
2074 Вызывает InMenuBuilder.EndSection()
2076 Вызывает AddAdvancedMenuWidget(InMenuBuilder)
2078 Вызывает InMenuBuilder.PopCommandList()
```

<a id="sym-1075436"></a>

## FPhysicsAssetEditor::BuildMenuWidgetBody::FLocal::FillPhysicsTypeMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1965 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetBody::FLocal::FillPhysicsTypeMenu(FMenuBuilder & InSubMenuBuilder)
```

AST · строки 1965–1987

```
1967 Объявляет — const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get();
1968 Объявляет — const bool bExposeSimulationControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuSimulationControls;
1970 Вызывает InSubMenuBuilder.BeginSection("BodyPhysicsTypeActions", LOCTEXT("BodyPhysicsTypeHeader", "Body Physics Type"))
1971 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.MakeBodyKinematic)
1972 Если (bExposeSimulationControls)
1974   Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.MakeBodySimulated)
1976 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.MakeBodyDefault)
1977 Вызывает InSubMenuBuilder.EndSection()
1979 Вызывает InSubMenuBuilder.BeginSection("BodiesBelowPhysicsTypeActions", LOCTEXT("BodiesBelowPhysicsTypeHeader", "Bodies Below Physics Type"))
1980 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.KinematicAllBodiesBelow)
1981 Если (bExposeSimulationControls)
1983   Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SimulatedAllBodiesBelow)
1985 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.MakeAllBodiesBelowDefault)
1986 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-1075437"></a>

## FPhysicsAssetEditor::BuildMenuWidgetBody::FLocal::FillCollisionMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 1991 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetBody::FLocal::FillCollisionMenu(FMenuBuilder & InSubMenuBuilder)
```

AST · строки 1991–2025

```
1993 Объявляет — const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get();
1994 Объявляет — const bool bExposeSimulationControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuSimulationControls;
1996 Вызывает InSubMenuBuilder.BeginSection("CollisionHeader", LOCTEXT("CollisionHeader", "Collision"))
1997 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.WeldToBody )
1998 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.EnableCollision )
1999 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.EnableCollisionAll )
2000 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.DisableCollision )
2001 Вызывает InSubMenuBuilder.AddMenuEntry( PhysicsAssetEditorCommands.DisableCollisionAll )
2002 Вызывает InSubMenuBuilder.EndSection()
2004 Вызывает InSubMenuBuilder.BeginSection("CollisionFilteringHeader", LOCTEXT("CollisionFilteringHeader", "Collision Filtering"))
2005 Если (bExposeSimulationControls)
2007   Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveQueryAndPhysics)
2009 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveQueryOnly)
2010 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveQueryAndProbe)
2011 Если (bExposeSimulationControls)
2013   Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitivePhysicsOnly)
2015 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveProbeOnly)
2016 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveNoCollision)
2017 Вызывает InSubMenuBuilder.EndSection()
2019 Если (bExposeSimulationControls)
2021   Вызывает InSubMenuBuilder.BeginSection("MassHeader", LOCTEXT("MassHeader", "Mass"))
2022   Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.PrimitiveContributeToMass)
2023   Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-1075438"></a>

## FPhysicsAssetEditor::BuildMenuWidgetBody::__anon40537b391802

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2051 · function

```
FPhysicsAssetEditor::BuildMenuWidgetBody::__anon40537b391802(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 2051–2053

```
2050 Захват лямбды — [this]
2052 Вызывает InSubMenuBuilder.AddWidget(BuildPhysicalMaterialAssetPicker(false), FText(), true)
```

<a id="sym-1075439"></a>

## FPhysicsAssetEditor::BuildMenuWidgetPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2082 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetPrimitives(FMenuBuilder & InMenuBuilder)
```

AST · строки 2082–2095

```
2084 Вызывает InMenuBuilder.PushCommandList(GetToolkitCommands())
2086 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
2088 Вызывает InMenuBuilder.BeginSection("PrimitiveActions", LOCTEXT("PrimitivesHeader", "Primitives"))
2089 Вызывает InMenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
2090 Вызывает InMenuBuilder.AddMenuEntry(Commands.DuplicatePrimitive)
2091 Вызывает InMenuBuilder.AddMenuEntry(Commands.DeletePrimitive)
2092 Вызывает InMenuBuilder.EndSection()
2094 Вызывает InMenuBuilder.PopCommandList()
```

<a id="sym-1075440"></a>

## FPhysicsAssetEditor::BuildMenuWidgetConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2097 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetConstraint(FMenuBuilder & InMenuBuilder)
```

AST · строки 2097–2175

```
2099 Если (!GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuConstraintControls)
2101   Завершает вызов без значения
2104 Вызывает InMenuBuilder.PushCommandList(GetToolkitCommands())
2106 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
2108 Операция — struct FLocal { static void FillAxesAndLimitsMenu(FMenuBuilder& InSubMenuBuilder) { const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get(); InSubMenuBuilder.BeginSection("AxesAndLimitsHeader", LOCTEXT("AxesAndLimitsHeader", "Axes and Limits")); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.CycleConstraintOrientation); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.CycleConstraintActive); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ToggleSwing1); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ToggleSwing2); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ToggleTwist); InSubMenuBuilder.EndSection(); } static void FillConvertMenu(FMenuBuilder& InSubMenuBuilder) { const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get(); InSubMenuBuilder.BeginSection("ConvertHeader", LOCTEXT("ConvertHeader", "Convert")); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ConvertToBallAndSocket); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ConvertToHinge); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ConvertToPrismatic); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ConvertToSkeletal); InSubMenuBuilder.EndSection(); } static void FillSnapMenu(FMenuBuilder& InSubMenuBuilder) { const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get(); InSubMenuBuilder.BeginSection("SnapHeader", LOCTEXT("SnapHeader", "Snap")); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraint); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraintChildPosition); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraintChildOrientation); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraintParentPosition); InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraintParentOrientation); InSubMenuBuilder.EndSection(); } }
2149 Вызывает InMenuBuilder.BeginSection("EditTypeActions", LOCTEXT("ConstraintEditTypeHeader", "Edit"))
2151 Вызывает InMenuBuilder.AddSubMenu(LOCTEXT("SnapMenu", "Snap"), LOCTEXT("SnapMenu_ToolTip", "Set constraint transforms to defaults"), FNewMenuDelegate::CreateStatic(&FLocal::FillSnapMenu))
2154 Вызывает InMenuBuilder.AddMenuEntry(Commands.ResetConstraint)
2156 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("AxesAndLimitsMenu", "Axes and Limits"), LOCTEXT("AxesAndLimitsMenu_ToolTip", "Edit axes and limits of this constraint"), FNewMenuDelegate::CreateStatic( &FLocal::FillAxesAndLimitsMenu ) )
2158 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("ConvertMenu", "Convert"), LOCTEXT("ConvertMenu_ToolTip", "Convert constraint to various presets"), FNewMenuDelegate::CreateStatic( &FLocal::FillConvertMenu ) )
2160 Вызывает InMenuBuilder.AddMenuEntry(Commands.CopyBodies)
2161 Вызывает InMenuBuilder.AddMenuEntry(Commands.PasteBodies)
2162 Вызывает InMenuBuilder.AddMenuEntry(Commands.CopyShapes)
2163 Вызывает InMenuBuilder.AddMenuEntry(Commands.PasteShapes)
2164 Вызывает InMenuBuilder.AddMenuEntry(Commands.CopyProperties)
2165 Вызывает InMenuBuilder.AddMenuEntry(Commands.PasteProperties)
2166 Вызывает InMenuBuilder.AddMenuEntry(Commands.DeleteConstraint)
2167 Вызывает InMenuBuilder.EndSection()
2169 Вызывает InMenuBuilder.BeginSection("ConstraintProfile", LOCTEXT( "ConstraintProfileHeader", "Constraint Profile"))
2170 Вызывает InMenuBuilder.AddMenuEntry(Commands.AddConstraintToCurrentConstraintProfile)
2171 Вызывает InMenuBuilder.AddMenuEntry(Commands.RemoveConstraintFromCurrentConstraintProfile)
2172 Вызывает InMenuBuilder.EndSection()
2174 Вызывает InMenuBuilder.PopCommandList()
```

<a id="sym-1075441"></a>

## FPhysicsAssetEditor::BuildMenuWidgetConstraint::FLocal::FillAxesAndLimitsMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2110 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetConstraint::FLocal::FillAxesAndLimitsMenu(FMenuBuilder & InSubMenuBuilder)
```

AST · строки 2110–2121

```
2112 Объявляет — const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get();
2114 Вызывает InSubMenuBuilder.BeginSection("AxesAndLimitsHeader", LOCTEXT("AxesAndLimitsHeader", "Axes and Limits"))
2115 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.CycleConstraintOrientation)
2116 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.CycleConstraintActive)
2117 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ToggleSwing1)
2118 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ToggleSwing2)
2119 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ToggleTwist)
2120 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-1075442"></a>

## FPhysicsAssetEditor::BuildMenuWidgetConstraint::FLocal::FillConvertMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2123 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetConstraint::FLocal::FillConvertMenu(FMenuBuilder & InSubMenuBuilder)
```

AST · строки 2123–2133

```
2125 Объявляет — const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get();
2127 Вызывает InSubMenuBuilder.BeginSection("ConvertHeader", LOCTEXT("ConvertHeader", "Convert"))
2128 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ConvertToBallAndSocket)
2129 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ConvertToHinge)
2130 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ConvertToPrismatic)
2131 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.ConvertToSkeletal)
2132 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-1075443"></a>

## FPhysicsAssetEditor::BuildMenuWidgetConstraint::FLocal::FillSnapMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2135 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetConstraint::FLocal::FillSnapMenu(FMenuBuilder & InSubMenuBuilder)
```

AST · строки 2135–2146

```
2137 Объявляет — const FPhysicsAssetEditorCommands& PhysicsAssetEditorCommands = FPhysicsAssetEditorCommands::Get();
2139 Вызывает InSubMenuBuilder.BeginSection("SnapHeader", LOCTEXT("SnapHeader", "Snap"))
2140 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraint)
2141 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraintChildPosition)
2142 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraintChildOrientation)
2143 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraintParentPosition)
2144 Вызывает InSubMenuBuilder.AddMenuEntry(PhysicsAssetEditorCommands.SnapConstraintParentOrientation)
2145 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-1075444"></a>

## FPhysicsAssetEditor::BuildMenuWidgetSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2177 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetSelection(FMenuBuilder & InMenuBuilder)
```

AST · строки 2177–2226

```
2179 Вызывает InMenuBuilder.PushCommandList(GetToolkitCommands())
2181 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
2182 Объявляет — const bool bExposeSimulationControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuSimulationControls;
2183 Объявляет — const bool bExposeConstraintControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuConstraintControls;
2185 Вызывает InMenuBuilder.BeginSection("Selection", LOCTEXT("Selection", "Selection"))
2186 Вызывает InMenuBuilder.AddMenuEntry(Commands.SelectAllBodies)
2187 Если (bExposeSimulationControls)
2189   Вызывает InMenuBuilder.AddMenuEntry(Commands.SelectSimulatedBodies)
2191 Вызывает InMenuBuilder.AddMenuEntry(Commands.SelectKinematicBodies)
2192 Если (bExposeConstraintControls)
2194   Вызывает InMenuBuilder.AddMenuEntry(Commands.SelectAllConstraints)
2196 Вызывает InMenuBuilder.AddMenuEntry( Commands.ToggleSelectionType )
2197 Вызывает InMenuBuilder.AddMenuEntry( Commands.ToggleSelectionTypeWithUserConstraints)
2198 Вызывает InMenuBuilder.AddMenuEntry( Commands.ToggleShowSelected )
2199 Вызывает InMenuBuilder.AddMenuEntry( Commands.ShowSelected )
2200 Вызывает InMenuBuilder.AddMenuEntry( Commands.HideSelected )
2201 Вызывает InMenuBuilder.AddMenuEntry( Commands.ToggleShowOnlySelected )
2202 Вызывает InMenuBuilder.AddMenuEntry( Commands.ToggleShowOnlyColliding )
2203 Если (bExposeConstraintControls)
2205   Вызывает InMenuBuilder.AddMenuEntry(Commands.ToggleShowOnlyConstrained)
2207 Вызывает InMenuBuilder.AddMenuEntry( Commands.ShowAll )
2208 Вызывает InMenuBuilder.AddMenuEntry( Commands.HideAll )
2209 Вызывает InMenuBuilder.AddMenuEntry( Commands.SelectShapesQueryOnly)
2210 Если (bExposeSimulationControls)
2212   Вызывает InMenuBuilder.AddMenuEntry(Commands.SelectShapesQueryAndPhysics)
2213   Вызывает InMenuBuilder.AddMenuEntry(Commands.SelectShapesPhysicsOnly)
2215 Вызывает InMenuBuilder.AddMenuEntry( Commands.SelectShapesQueryAndProbe)
2216 Вызывает InMenuBuilder.AddMenuEntry( Commands.SelectShapesProbeOnly)
2217 Вызывает InMenuBuilder.EndSection()
2220 Вызывает InMenuBuilder.BeginSection("CreateAdvancedPrimitives", LOCTEXT("CreateAdvancedPrimitives", "Create Advanced Primitives"))
2221 Вызывает InMenuBuilder.AddMenuEntry( Commands.ImportMLLevelSet)
2222 Вызывает InMenuBuilder.AddMenuEntry( Commands.GenerateSkinnedTriangleMesh )
2223 Вызывает InMenuBuilder.EndSection()
2225 Вызывает InMenuBuilder.PopCommandList()
```

<a id="sym-1075445"></a>

## FPhysicsAssetEditor::BuildMenuWidgetNewConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2228 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetNewConstraint(FMenuBuilder & InMenuBuilder)
```

Передаёт управление BuildMenuWidgetNewConstraintForBody с аргументами InMenuBuilder, INDEX_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 2228–2231

```
2230 Вызывает BuildMenuWidgetNewConstraintForBody(InMenuBuilder, INDEX_NONE)
```

<a id="sym-1075446"></a>

## FPhysicsAssetEditor::BuildMenuWidgetNewConstraintForBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2233 · function

```
TSharedRef<ISkeletonTree> FPhysicsAssetEditor::BuildMenuWidgetNewConstraintForBody(FMenuBuilder & InMenuBuilder,int32 InSourceBodyIndex,SGraphEditor::FActionMenuClosed InOnActionMenuClosed)
```

AST · строки 2233–2312

```
2235 Объявляет — FSkeletonTreeBuilderArgs SkeletonTreeBuilderArgs(false, false, false, false);
2237 Объявляет — TSharedRef<FPhysicsAssetEditorSkeletonTreeBuilder> Builder = MakeShared<FPhysicsAssetEditorSkeletonTreeBuilder>(SharedData->PhysicsAsset, SkeletonTreeBuilderArgs);
2238 Записывает в Builder->bShowBodies значение true
2239 Записывает в Builder->bShowSimulatedBodies значение true
2240 Записывает в Builder->bShowKinematicBodies значение true
2241 Записывает в Builder->bShowConstraints значение false
2242 Записывает в Builder->bShowCrossConstraints значение true
2243 Записывает в Builder->bShowParentChildConstraints значение true
2244 Записывает в Builder->bShowPrimitives значение false
2246 Объявляет — FSkeletonTreeArgs SkeletonTreeArgs;
2247 Записывает в SkeletonTreeArgs.Mode значение ESkeletonTreeMode::Picker
2248 Записывает в SkeletonTreeArgs.bAllowMeshOperations значение false
2249 Записывает в SkeletonTreeArgs.bAllowSkeletonOperations значение false
2250 Записывает в SkeletonTreeArgs.bShowBlendProfiles значение false
2251 Записывает в SkeletonTreeArgs.bShowFilterMenu значение false
2252 Записывает в SkeletonTreeArgs.bShowDebugVisualizationOptions значение true
2253 Записывает в SkeletonTreeArgs.bHideBonesByDefault значение true
2254 Записывает в SkeletonTreeArgs.Builder значение Builder
2255 Записывает в SkeletonTreeArgs.PreviewScene значение GetPersonaToolkit()->GetPreviewScene()
2256 Записывает в SkeletonTreeArgs.OnSelectionChanged значение FOnSkeletonTreeSelectionChanged::CreateLambda([this, InSourceBodyIndex, InOnActionMenuClosed](const TArrayView<TSharedPtr<ISkeletonTreeItem>>& InSelectedItems, ESelectInfo::Type SelectInfo) { if(InSelectedItems.Num() > 0) { TSharedPtr<ISkeletonTreeItem> SelectedItem = InSelectedItems[0]; check(SelectedItem->IsOfType<FSkeletonTreePhysicsBodyItem>()); TSharedPtr<FSkeletonTreePhysicsBodyItem> SelectedBody = StaticCastSharedPtr<FSkeletonTreePhysicsBodyItem>(SelectedItem); if(InSourceBodyIndex != INDEX_NONE) { HandleCreateNewConstraint(InSourceBodyIndex, SelectedBody->GetBodySetupIndex()); } else { const FPhysicsAssetEditorSharedData::SelectionUniqueRange SelectionRange = SharedData->UniqueSelectionReferencingBodies(); if (!SelectionRange.IsEmpty()) { // make a copy to avoid changing SelectedBodies while iterating SelectedBodies TArray<int32> SourceBodyIndices; for (const FPhysicsAssetEditorSharedData::FSelection& SourceBody : SelectionRange) { SourceBodyIndices.Add(SourceBody.Index); } // create constraints for (const int32 SourceBodyIndex : SourceBodyIndices) { HandleCreateNewConstraint(SourceBodyIndex, SelectedBody->GetBodySetupIndex()); } } } } FSlateApplication::Get().DismissAllMenus(); InOnActionMenuClosed.ExecuteIfBound(); })
2294 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
2295 Объявляет — TSharedRef<ISkeletonTree> SkeletonPicker = SkeletonEditorModule.CreateSkeletonTree(SkeletonTree->GetEditableSkeleton(), SkeletonTreeArgs);
2297 Вызывает InMenuBuilder.BeginSection(TEXT("CreateNewConstraint"), LOCTEXT("CreateNewConstraint", "Create New Constraint With..."))
2299 Вызывает InMenuBuilder.AddWidget( SNew(SBox) .IsEnabled(this, &FPhysicsAssetEditor::IsNotSimulation) .WidthOverride(300.0f) .HeightOverride(400.0f) [ SkeletonPicker ], FText(), true, false)
2309 Вызывает InMenuBuilder.EndSection()
2311 Возвращает SkeletonPicker
```

<a id="sym-1075447"></a>

## FPhysicsAssetEditor::BuildMenuWidgetNewConstraintForBody::__anon40537b391902

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2257 · function

```
FPhysicsAssetEditor::BuildMenuWidgetNewConstraintForBody::__anon40537b391902(const TArrayView<TSharedPtr<ISkeletonTreeItem>>& InSelectedItems, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 2257–2292

```
2256 Захват лямбды — [this, InSourceBodyIndex, InOnActionMenuClosed]
2258 Если (InSelectedItems.Num() > 0)
2260   Объявляет — TSharedPtr<ISkeletonTreeItem> SelectedItem = InSelectedItems[0];
2261   Вызывает check(SelectedItem->IsOfType<FSkeletonTreePhysicsBodyItem>())
2262   Объявляет — TSharedPtr<FSkeletonTreePhysicsBodyItem> SelectedBody = StaticCastSharedPtr<FSkeletonTreePhysicsBodyItem>(SelectedItem);
2264   Если (InSourceBodyIndex != INDEX_NONE)
2266     Вызывает HandleCreateNewConstraint(InSourceBodyIndex, SelectedBody->GetBodySetupIndex())
2268   Иначе
2270     Объявляет — const FPhysicsAssetEditorSharedData::SelectionUniqueRange SelectionRange = SharedData->UniqueSelectionReferencingBodies();
2272     Если (!SelectionRange.IsEmpty())
2275       Объявляет — TArray<int32> SourceBodyIndices;
2276       Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SourceBody : SelectionRange)
2278         Вызывает SourceBodyIndices.Add(SourceBody.Index)
2281       Перебор — for (const int32 SourceBodyIndex : SourceBodyIndices)
2283         Вызывает HandleCreateNewConstraint(SourceBodyIndex, SelectedBody->GetBodySetupIndex())
2289 Вызывает FSlateApplication::Get().DismissAllMenus()
2291 Вызывает InOnActionMenuClosed.ExecuteIfBound()
```

<a id="sym-1075448"></a>

## FPhysicsAssetEditor::BuildMenuWidgetBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2314 · function

```
void FPhysicsAssetEditor::BuildMenuWidgetBone(FMenuBuilder & InMenuBuilder)
```

AST · строки 2314–2324

```
2316 Вызывает InMenuBuilder.PushCommandList(GetToolkitCommands())
2317 Вызывает InMenuBuilder.BeginSection("BodyActions", LOCTEXT("BodyHeader", "Body"))
2319 Вызывает InMenuBuilder.AddMenuEntry(FPhysicsAssetEditorCommands::Get().CreateBodies)
2321 Вызывает InMenuBuilder.EndSection()
2322 Вызывает AddAdvancedMenuWidget(InMenuBuilder)
2323 Вызывает InMenuBuilder.PopCommandList()
```

<a id="sym-1075449"></a>

## FPhysicsAssetEditor::ShouldFilterAssetBasedOnSkeleton

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2326 · function

```
bool FPhysicsAssetEditor::ShouldFilterAssetBasedOnSkeleton(const FAssetData & AssetData)
```

AST · строки 2326–2346

```
2329 Объявляет — const FString SkeletonName = AssetData.GetTagValueRef<FString>("Skeleton");
2331 Если ( !SkeletonName.IsEmpty() )
2333   Объявляет — USkeletalMesh* EditorSkelMesh = SharedData->PhysicsAsset->GetPreviewMesh();
2334   Если (EditorSkelMesh != nullptr)
2336     Объявляет — USkeleton* Skeleton = EditorSkelMesh->GetSkeleton();
2338     Если ( Skeleton && (*SkeletonName) == FObjectPropertyBase::GetExportPath(Skeleton) )
2340       Возвращает false
2345 Возвращает true
```

<a id="sym-1075450"></a>

## FPhysicsAssetEditor::SnapConstraintToBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2348 · function

```
void FPhysicsAssetEditor::SnapConstraintToBone(const FPhysicsAssetEditorSharedData::FSelection * Constraint)
```

Передаёт управление SharedData->SnapConstraintToBone с аргументами Constraint->Index. Сам вызов записан как отдельная инструкция.

AST · строки 2348–2351

```
2350 Вызывает SharedData->SnapConstraintToBone(Constraint->Index)
```

<a id="sym-1075451"></a>

## FPhysicsAssetEditor::CreateOrConvertConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2353 · function

```
void FPhysicsAssetEditor::CreateOrConvertConstraint(EPhysicsAssetEditorConstraintType ConstraintType)
```

AST · строки 2353–2389

```
2356 Объявляет — FProperty* DefaultInstanceProperty = FindFProperty<FProperty>(UPhysicsConstraintTemplate::StaticClass(), GET_MEMBER_NAME_CHECKED(UPhysicsConstraintTemplate, DefaultInstance));
2358 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "CreateConvertConstraint", "Create Or Convert Constraint" ) );
2360 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : SharedData->SelectedConstraints())
2362   Объявляет — UPhysicsConstraintTemplate* const ConstraintSetup = SharedData->PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
2363   Вызывает ConstraintSetup->PreEditChange(DefaultInstanceProperty)
2365   Если (ConstraintType == EPCT_BSJoint)
2367     Вызывает ConstraintUtils::ConfigureAsBallAndSocket(ConstraintSetup->DefaultInstance)
2369   Иначе
2369     Если (ConstraintType == EPCT_Hinge)
2371       Вызывает ConstraintUtils::ConfigureAsHinge(ConstraintSetup->DefaultInstance)
2373     Иначе
2373       Если (ConstraintType == EPCT_Prismatic)
2375         Вызывает ConstraintUtils::ConfigureAsPrismatic(ConstraintSetup->DefaultInstance)
2377       Иначе
2377         Если (ConstraintType == EPCT_SkelJoint)
2379           Вызывает ConstraintUtils::ConfigureAsSkelJoint(ConstraintSetup->DefaultInstance)
2382   Объявляет — FPropertyChangedEvent PropertyChangedEvent(DefaultInstanceProperty);
2383   Вызывает ConstraintSetup->PostEditChangeProperty(PropertyChangedEvent)
2386 Вызывает RecreatePhysicsState()
2387 Вызывает RefreshHierarchyTree()
2388 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075452"></a>

## FPhysicsAssetEditor::AddNewPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2391 · function

```
void FPhysicsAssetEditor::AddNewPrimitive(EAggCollisionShape::Type InPrimitiveType,bool bCopySelected)
```

AST · строки 2391–2576

```
2393 Объявляет — TArray<FPhysicsAssetEditorSharedData::FSelection> NewSelection = SharedData->UniqueSelectionReferencingBodies().ToArray();
2395 Вызывает check(!bCopySelected || NewSelection.Num() == 1)
2396 Объявляет — int32 NewPrimIndex = 0;
2400 Вызывает FlushRenderingCommands()
2402 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "AddNewPrimitive", "Add New Primitive") );
2405 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> Items = SkeletonTree->GetSelectedItems();
2406 Объявляет — FSkeletonTreeSelection Selection(Items);
2407 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> BoneItems = Selection.GetSelectedItemsByTypeId("FSkeletonTreeBoneItem");
2409 Перебор — for(TSharedPtr<ISkeletonTreeItem> BoneItem : BoneItems)
2411   Объявляет — UBoneProxy* BoneProxy = CastChecked<UBoneProxy>(BoneItem->GetObject());
2413   Объявляет — int32 BoneIndex = SharedData->EditorSkelComp->GetBoneIndex(BoneProxy->BoneName);
2414   Если (BoneIndex != INDEX_NONE)
2416     Объявляет — const FPhysAssetCreateParams& NewBodyData = GetDefault<UPhysicsAssetGenerationSettings>()->CreateParams;
2417     Объявляет — int32 NewBodyIndex = FPhysicsAssetUtils::CreateNewBody(SharedData->PhysicsAsset, BoneProxy->BoneName, NewBodyData);
2418     Вызывает NewSelection.AddUnique(MakePrimitiveSelection(NewBodyIndex, EAggCollisionShape::Unknown, 0))
2422 Цикл — for(int32 i=0; i<NewSelection.Num(); ++i)
2424   Объявляет — const int32 BodyIndex = NewSelection[i].Index;
2425   Объявляет — UBodySetup* BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex];
2426   Объявляет — EAggCollisionShape::Type PrimitiveType;
2427   Если (bCopySelected)
2429     Записывает в PrimitiveType значение SharedData->GetSelectedBodyOrPrimitive()->GetPrimitiveType()
2431   Иначе
2433     Записывает в PrimitiveType значение InPrimitiveType
2436   Вызывает BodySetup->Modify()
2438   Если (PrimitiveType == EAggCollisionShape::Sphere)
2440     Записывает в NewPrimIndex значение BodySetup->AggGeom.SphereElems.Add(FKSphereElem())
2441     Записывает в NewSelection[i].PrimitiveType значение EAggCollisionShape::Sphere
2442     Записывает в NewSelection[i].PrimitiveIndex значение NewPrimIndex
2443     Объявляет — FKSphereElem* SphereElem = &BodySetup->AggGeom.SphereElems[NewPrimIndex];
2445     Если (!bCopySelected)
2447       Записывает в SphereElem->Center значение FVector::ZeroVector
2449       Записывает в SphereElem->Radius значение PhysicsAssetEditor::DefaultPrimSize
2451     Иначе
2453       Записывает в SphereElem->Center значение BodySetup->AggGeom.SphereElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].Center
2454       Обновляет SphereElem->Center.X операцией += с PhysicsAssetEditor::DuplicateXOffset
2456       Записывает в SphereElem->Radius значение BodySetup->AggGeom.SphereElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].Radius
2458     Вызывает SharedData->AutoNamePrimitive(BodyIndex, PrimitiveType)
2460   Иначе
2460     Если (PrimitiveType == EAggCollisionShape::Box)
2462       Записывает в NewPrimIndex значение BodySetup->AggGeom.BoxElems.Add(FKBoxElem())
2463       Записывает в NewSelection[i].PrimitiveType значение EAggCollisionShape::Box
2464       Записывает в NewSelection[i].PrimitiveIndex значение NewPrimIndex
2465       Объявляет — FKBoxElem* BoxElem = &BodySetup->AggGeom.BoxElems[NewPrimIndex];
2467       Если (!bCopySelected)
2469         Вызывает BoxElem->SetTransform( FTransform::Identity )
2471         Записывает в BoxElem->X значение 0.5f * PhysicsAssetEditor::DefaultPrimSize
2472         Записывает в BoxElem->Y значение 0.5f * PhysicsAssetEditor::DefaultPrimSize
2473         Записывает в BoxElem->Z значение 0.5f * PhysicsAssetEditor::DefaultPrimSize
2475       Иначе
2477         Вызывает BoxElem->SetTransform( BodySetup->AggGeom.BoxElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].GetTransform() )
2478         Обновляет BoxElem->Center.X операцией += с PhysicsAssetEditor::DuplicateXOffset
2480         Записывает в BoxElem->X значение BodySetup->AggGeom.BoxElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].X
2481         Записывает в BoxElem->Y значение BodySetup->AggGeom.BoxElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].Y
2482         Записывает в BoxElem->Z значение BodySetup->AggGeom.BoxElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].Z
2484       Вызывает SharedData->AutoNamePrimitive(BodyIndex, PrimitiveType)
2486     Иначе
2486       Если (PrimitiveType == EAggCollisionShape::Sphyl)
2488         Записывает в NewPrimIndex значение BodySetup->AggGeom.SphylElems.Add(FKSphylElem())
2489         Записывает в NewSelection[i].PrimitiveType значение EAggCollisionShape::Sphyl
2490         Записывает в NewSelection[i].PrimitiveIndex значение NewPrimIndex
2491         Объявляет — FKSphylElem* SphylElem = &BodySetup->AggGeom.SphylElems[NewPrimIndex];
2493         Если (!bCopySelected)
2495           Вызывает SphylElem->SetTransform( FTransform::Identity )
2497           Записывает в SphylElem->Length значение PhysicsAssetEditor::DefaultPrimSize
2498           Записывает в SphylElem->Radius значение PhysicsAssetEditor::DefaultPrimSize
2500         Иначе
2502           Вызывает SphylElem->SetTransform( BodySetup->AggGeom.SphylElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].GetTransform() )
2503           Обновляет SphylElem->Center.X операцией += с PhysicsAssetEditor::DuplicateXOffset
2505           Записывает в SphylElem->Length значение BodySetup->AggGeom.SphylElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].Length
2506           Записывает в SphylElem->Radius значение BodySetup->AggGeom.SphylElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].Radius
2508         Вызывает SharedData->AutoNamePrimitive(BodyIndex, PrimitiveType)
2510       Иначе
2510         Если (PrimitiveType == EAggCollisionShape::Convex)
2512           Вызывает check(bCopySelected)
2514           Записывает в NewPrimIndex значение BodySetup->AggGeom.ConvexElems.Add(FKConvexElem())
2515           Записывает в NewSelection[i].PrimitiveType значение EAggCollisionShape::Convex
2516           Записывает в NewSelection[i].PrimitiveIndex значение NewPrimIndex
2517           Объявляет — FKConvexElem* ConvexElem = &BodySetup->AggGeom.ConvexElems[NewPrimIndex];
2519           Вызывает ConvexElem->SetTransform(BodySetup->AggGeom.ConvexElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].GetTransform())
2522           Перебор — for (FVector v : BodySetup->AggGeom.ConvexElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].VertexData)
2524             Обновляет v.X операцией += с PhysicsAssetEditor::DuplicateXOffset
2525             Вызывает ConvexElem->VertexData.Add(v)
2527           Вызывает ConvexElem->UpdateElemBox()
2529           Вызывает SharedData->AutoNamePrimitive(BodyIndex, PrimitiveType)
2531           Вызывает BodySetup->InvalidatePhysicsData()
2532           Вызывает BodySetup->CreatePhysicsMeshes()
2534         Иначе
2534           Если (PrimitiveType == EAggCollisionShape::TaperedCapsule)
2536             Записывает в NewPrimIndex значение BodySetup->AggGeom.TaperedCapsuleElems.Add(FKTaperedCapsuleElem())
2537             Записывает в NewSelection[i].PrimitiveType значение EAggCollisionShape::TaperedCapsule
2538             Записывает в NewSelection[i].PrimitiveIndex значение NewPrimIndex
2539             Объявляет — FKTaperedCapsuleElem* TaperedCapsuleElem = &BodySetup->AggGeom.TaperedCapsuleElems[NewPrimIndex];
2541             Если (!bCopySelected)
2543               Вызывает TaperedCapsuleElem->SetTransform( FTransform::Identity )
2545               Записывает в TaperedCapsuleElem->Length значение PhysicsAssetEditor::DefaultPrimSize
2546               Записывает в TaperedCapsuleElem->Radius0 значение PhysicsAssetEditor::DefaultPrimSize
2547               Записывает в TaperedCapsuleElem->Radius1 значение PhysicsAssetEditor::DefaultPrimSize
2549             Иначе
2551               Вызывает TaperedCapsuleElem->SetTransform( BodySetup->AggGeom.TaperedCapsuleElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].GetTransform() )
2552               Обновляет TaperedCapsuleElem->Center.X операцией += с PhysicsAssetEditor::DuplicateXOffset
2554               Записывает в TaperedCapsuleElem->Length значение BodySetup->AggGeom.TaperedCapsuleElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].Length
2555               Записывает в TaperedCapsuleElem->Radius0 значение BodySetup->AggGeom.TaperedCapsuleElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].Radius0
2556               Записывает в TaperedCapsuleElem->Radius1 значение BodySetup->AggGeom.TaperedCapsuleElems[SharedData->GetSelectedBodyOrPrimitive()->PrimitiveIndex].Radius1
2559             Вызывает SharedData->AutoNamePrimitive(BodyIndex, PrimitiveType)
2561           Иначе
2563             Вызывает check(0)
2566   Вызывает SharedData->UpdateOverlappingBodyPairs(BodyIndex)
2571 Вызывает SharedData->SetSelectedPrimitives(NewSelection)
2573 Вызывает RecreatePhysicsState()
2574 Вызывает RefreshHierarchyTree()
2575 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075453"></a>

## FPhysicsAssetEditor::SetBodiesBelowSelectedPhysicsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2578 · function

```
void FPhysicsAssetEditor::SetBodiesBelowSelectedPhysicsType(EPhysicsType InPhysicsType,bool bMarkAsDirty)
```

AST · строки 2578–2587

```
2580 Объявляет — TArray<int32> Indices;
2581 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
2583   Вызывает Indices.Add(SelectedBody.Index)
2586 Вызывает SetBodiesBelowPhysicsType(InPhysicsType, Indices, bMarkAsDirty)
```

<a id="sym-1075454"></a>

## FPhysicsAssetEditor::SetBodiesBelowPhysicsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2589 · function

```
void FPhysicsAssetEditor::SetBodiesBelowPhysicsType(EPhysicsType InPhysicsType,const TArray<int32> & Indices,bool bMarkAsDirty)
```

AST · строки 2589–2623

```
2591 Объявляет — USkeletalMesh* EditorSkelMesh = SharedData->PhysicsAsset->GetPreviewMesh();
2592 Если (EditorSkelMesh != nullptr)
2594   Объявляет — TArray<int32> BelowBodies;
2596   Цикл — for(int32 i=0; i<Indices.Num(); ++i)
2599     Объявляет — UBodySetup* BaseSetup = SharedData->PhysicsAsset->SkeletalBodySetups[Indices[i]];
2600     Вызывает SharedData->PhysicsAsset->GetBodyIndicesBelow(BelowBodies, BaseSetup->BoneName, EditorSkelMesh)
2603     Объявляет — bool bSimulate = InPhysicsType == PhysType_Simulated || (InPhysicsType == EPhysicsType::PhysType_Default && SharedData->EditorSkelComp->BodyInstance.bSimulatePhysics);
2604     Вызывает SharedData->EditorSkelComp->SetAllBodiesBelowSimulatePhysics(BaseSetup->BoneName, bSimulate, true)
2608   Цикл — for (int32 i = 0; i < BelowBodies.Num(); ++i)
2610     Объявляет — int32 BodyIndex = BelowBodies[i];
2611     Объявляет — UBodySetup* BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex];
2612     Если (bMarkAsDirty)
2614       Вызывает BodySetup->Modify()
2617     Записывает в BodySetup->PhysicsType значение InPhysicsType
2621 Вызывает RecreatePhysicsState()
2622 Вызывает RefreshHierarchyTree()
```

<a id="sym-1075455"></a>

## FPhysicsAssetEditor::IsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2625 · function

```
bool FPhysicsAssetEditor::IsNotSimulation() const
```

Возвращает результат применения оператора ! к SharedData->bRunningSimulation.

AST · строки 2625–2628

```
2627 Возвращает !SharedData->bRunningSimulation
```

<a id="sym-1075456"></a>

## FPhysicsAssetEditor::HasSelectedBodyAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2630 · function

```
bool FPhysicsAssetEditor::HasSelectedBodyAndIsNotSimulation() const
```

AST · строки 2630–2633

```
2632 Возвращает IsNotSimulation() && (SharedData->GetSelectedBodyOrPrimitive())
```

<a id="sym-1075457"></a>

## FPhysicsAssetEditor::HasOneSelectedBodyAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2635 · function

```
bool FPhysicsAssetEditor::HasOneSelectedBodyAndIsNotSimulation() const
```

AST · строки 2635–2638

```
2637 Возвращает IsNotSimulation() && (SharedData->UniqueSelectionReferencingBodies().Num() == 1)
```

<a id="sym-1075458"></a>

## FPhysicsAssetEditor::HasMoreThanOneSelectedBodyAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2640 · function

```
bool FPhysicsAssetEditor::HasMoreThanOneSelectedBodyAndIsNotSimulation() const
```

AST · строки 2640–2643

```
2642 Возвращает IsNotSimulation() && (SharedData->UniqueSelectionReferencingBodies().Num() > 1)
```

<a id="sym-1075459"></a>

## FPhysicsAssetEditor::HasSelectedBodyOrConstraintAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2645 · function

```
bool FPhysicsAssetEditor::HasSelectedBodyOrConstraintAndIsNotSimulation() const
```

AST · строки 2645–2648

```
2647 Возвращает IsNotSimulation() && (!SharedData->UniqueSelectionReferencingBodies().IsEmpty() || !SharedData->SelectedConstraints().IsEmpty())
```

<a id="sym-1075460"></a>

## FPhysicsAssetEditor::CanEditConstraintProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2650 · function

```
bool FPhysicsAssetEditor::CanEditConstraintProperties() const
```

AST · строки 2650–2673

```
2652 Если (IsNotSimulation() && SharedData->PhysicsAsset && SharedData->GetSelectedConstraint())
2655   Если (SharedData->PhysicsAsset->CurrentConstraintProfileName != NAME_None)
2657     Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& Selection : SharedData->SelectedConstraints())
2659       Объявляет — UPhysicsConstraintTemplate* CS = SharedData->PhysicsAsset->ConstraintSetup[Selection.Index];
2660       Если (!CS || !CS->ContainsConstraintProfile(SharedData->PhysicsAsset->CurrentConstraintProfileName))
2663         Возвращает false
2669   Возвращает true
2672 Возвращает false
```

<a id="sym-1075461"></a>

## FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2675 · function

```
bool FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation() const
```

AST · строки 2675–2678

```
2677 Возвращает IsNotSimulation() && (SharedData->GetSelectedConstraint())
```

<a id="sym-1075462"></a>

## FPhysicsAssetEditor::OnCopyBodyName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2680 · function

```
void FPhysicsAssetEditor::OnCopyBodyName()
```

AST · строки 2680–2688

```
2682 Если (SharedData->UniqueSelectionReferencingBodies().Num() == 1)
2684   Вызывает SharedData->CopyBodyName()
2687 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075463"></a>

## FPhysicsAssetEditor::CanCopyBodyName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2690 · function

```
bool FPhysicsAssetEditor::CanCopyBodyName() const
```

AST · строки 2690–2693

```
2692 Возвращает IsSelectedEditMode() && SharedData->UniqueSelectionReferencingBodies().Num() == 1 && SharedData->SelectedConstraints().IsEmpty()
```

<a id="sym-1075464"></a>

## FPhysicsAssetEditor::IsSelectedEditMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2695 · function

```
bool FPhysicsAssetEditor::IsSelectedEditMode() const
```

AST · строки 2695–2698

```
2697 Возвращает HasSelectedBodyAndIsNotSimulation() || HasSelectedConstraintAndIsNotSimulation()
```

<a id="sym-1075465"></a>

## FPhysicsAssetEditor::OnChangeDefaultMesh

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2700 · function

```
void FPhysicsAssetEditor::OnChangeDefaultMesh(USkeletalMesh * OldPreviewMesh,USkeletalMesh * NewPreviewMesh)
```

AST · строки 2700–2713

```
2702 Если (NewPreviewMesh != nullptr)
2704   Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
2706   Вызывает MeshUtilities.CalcBoneVertInfos(NewPreviewMesh, SharedData->DominantWeightBoneInfos, true)
2707   Вызывает MeshUtilities.CalcBoneVertInfos(NewPreviewMesh, SharedData->AnyWeightBoneInfos, false)
2709   Вызывает RefreshHierarchyTree()
2711   Вызывает SharedData->EditorSkelComp->SetDisablePostProcessBlueprint(true)
```

<a id="sym-1075466"></a>

## FPhysicsAssetEditor::CreateBodiesAndConstraintsForSelectedBones

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2715 · function

```
void FPhysicsAssetEditor::CreateBodiesAndConstraintsForSelectedBones(const EPhysAssetFitGeomType InGeomType,const bool bInShouldCreateConstraints)
```

AST · строки 2715–2723

```
2717 Объявляет — FPhysAssetCreateParams NewBodyData = GetDefault<UPhysicsAssetGenerationSettings>()->CreateParams;
2719 Записывает в NewBodyData.GeomType значение InGeomType
2720 Записывает в NewBodyData.bCreateConstraints значение bInShouldCreateConstraints
2722 Вызывает CreateBodiesAndConstraintsForSelectedBones(NewBodyData)
```

<a id="sym-1075467"></a>

## FPhysicsAssetEditor::ResetBoneCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2725 · function

```
void FPhysicsAssetEditor::ResetBoneCollision()
```

AST · строки 2725–2728

```
2727 Вызывает CreateBodiesAndConstraintsForSelectedBones(GetDefault<UPhysicsAssetGenerationSettings>()->CreateParams)
```

<a id="sym-1075468"></a>

## FPhysicsAssetEditor::CreateBodiesAndConstraintsForSelectedBones

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2730 · function

```
void FPhysicsAssetEditor::CreateBodiesAndConstraintsForSelectedBones(const FPhysAssetCreateParams & NewBodyData)
```

AST · строки 2730–2843

```
2732 Объявляет — USkeletalMesh* EditorSkelMesh = SharedData->PhysicsAsset->GetPreviewMesh();
2733 Если (EditorSkelMesh == nullptr)
2735   Завершает вызов без значения
2738 Вызывает FlushRenderingCommands()
2740 Если (!SharedData->UniqueSelectionReferencingBodies().IsEmpty())
2742   Объявляет — TArray<int32> SelectedBodyIndices;
2743   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ResetBoneCollision", "Reset Bone Collision") );
2745   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
2747     Объявляет — int32 SelectedBodyIndex = SelectedBody.Index;
2748     Если (SharedData->PhysicsAsset->SkeletalBodySetups.IsValidIndex(SelectedBodyIndex) == false)
2750       Переходит к следующей итерации — continue;
2753     Вызывает SelectedBodyIndices.Add(SelectedBodyIndex)
2756   Объявляет — TArray<int32> BodyIndices;
2757   Вызывает FPhysicsAssetUtils::CreateCollisionsFromBones(SharedData->PhysicsAsset, EditorSkelMesh, SelectedBodyIndices, NewBodyData, NewBodyData.VertWeight == EVW_DominantWeight ? SharedData->DominantWeightBoneInfos : SharedData->AnyWeightBoneInfos, BodyIndices)
2760   Перебор — for(const int32 BodyIndex : BodyIndices)
2762     Вызывает SharedData->AutoNameAllPrimitives(BodyIndex, NewBodyData.GeomType)
2768   Вызывает SharedData->ClearSelectedBody()
2769   Вызывает SharedData->SetSelectedBodies(BodyIndices)
2771 Иначе
2773   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> Items = SkeletonTree->GetSelectedItems();
2774   Объявляет — FSkeletonTreeSelection Selection(Items);
2775   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> BoneItems = Selection.GetSelectedItemsByTypeId("FSkeletonTreeBoneItem");
2778   Если (BoneItems.Num() > 0)
2780     Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddNewPrimitive", "Add New Bodies") );
2782     Объявляет — FScopedSlowTask SlowTask((float)BoneItems.Num());
2783     Вызывает SlowTask.MakeDialog()
2785     Объявляет — TArray<int32> BoneIndices;
2786     Объявляет — TArray<FName> BoneNames;
2788     Вызывает BoneIndices.Reserve(BoneItems.Num())
2789     Вызывает BoneNames.Reserve(BoneItems.Num())
2791     Объявляет — const FReferenceSkeleton& RefSkeleton = EditorSkelMesh->GetRefSkeleton();
2792     Перебор — for (TSharedPtr<ISkeletonTreeItem> BoneItem : BoneItems)
2794       Объявляет — UBoneProxy* BoneProxy = CastChecked<UBoneProxy>(BoneItem->GetObject());
2795       Объявляет — const int32 BoneIndex = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(BoneProxy->BoneName);
2796       Если (BoneIndex != INDEX_NONE)
2798         Вызывает BoneIndices.Add(BoneIndex)
2799         Вызывает BoneNames.Add(BoneItem->GetRowItemName())
2803     Цикл — for (int32 Index = 0 ; Index != BoneIndices.Num() ; ++Index)
2805       Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT( "ResetCollsionStepInfo", "Generating collision for {0}"), FText::FromName(BoneNames[Index])))
2807       Вызывает SharedData->MakeNewBody(NewBodyData, BoneIndices[Index], true, BoneIndices)
2810   Иначе
2812     Объявляет — const FScopedTransaction Transaction( LOCTEXT("ResetAllBoneCollision", "Reset All Collision") );
2814     Вызывает SharedData->PhysicsAsset->Modify()
2817     Вызывает SharedData->ClearSelectedBody()
2818     Вызывает SharedData->ClearSelectedConstraints()
2821     Вызывает SharedData->PhysicsAsset->SkeletalBodySetups.Empty()
2822     Вызывает SharedData->PhysicsAsset->BodySetupIndexMap.Empty()
2823     Вызывает SharedData->PhysicsAsset->ConstraintSetup.Empty()
2825     Объявляет — FText ErrorMessage;
2826     Если (FPhysicsAssetUtils::CreateFromSkeletalMesh(SharedData->PhysicsAsset, EditorSkelMesh, NewBodyData, ErrorMessage, /*bSetToMesh=*/false) == false)
2829       Цикл — for (int32 BodyIndex = 0; BodyIndex < SharedData->PhysicsAsset->SkeletalBodySetups.Num(); BodyIndex++)
2831         Вызывает SharedData->AutoNameAllPrimitives(BodyIndex, NewBodyData.GeomType)
2834       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
2839 Вызывает RecreatePhysicsState()
2840 Вызывает SharedData->RefreshPhysicsAssetChange(SharedData->PhysicsAsset)
2841 Вызывает RefreshPreviewViewport()
2842 Вызывает RefreshHierarchyTree()
```

<a id="sym-1075469"></a>

## FPhysicsAssetEditor::ShowNotificationMessage

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2845 · function

```
void FPhysicsAssetEditor::ShowNotificationMessage(const FText & Message,const SNotificationItem::ECompletionState CompletionState)
```

AST · строки 2845–2857

```
2847 Объявляет — FNotificationInfo Info(Message);
2848 Записывает в Info.ExpireDuration значение 5.0f
2849 Записывает в Info.bUseLargeFont значение false
2850 Записывает в Info.bUseThrobber значение false
2851 Записывает в Info.bUseSuccessFailIcons значение false
2852 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
2853 Если (Notification.IsValid())
2855   Вызывает Notification->SetCompletionState(CompletionState)
```

<a id="sym-1075470"></a>

## FPhysicsAssetEditor::OnCopyBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2859 · function

```
void FPhysicsAssetEditor::OnCopyBodies()
```

AST · строки 2859–2868

```
2861 Объявляет — int32 NumCopiedBodies;
2862 Объявляет — int32 NumCopiedConstraints;
2863 Объявляет — int32 NumCopiedDisabledCollisionPairs;
2864 Вызывает SharedData->CopySelectedBodiesAndConstraintsToClipboard(NumCopiedBodies, NumCopiedConstraints, NumCopiedDisabledCollisionPairs)
2866 Объявляет — const FText MessageFormat = LOCTEXT("CopiedBodiesAndConstraintsToClipboard", "{0} {0}|plural(one=body,other=bodies), {1} {1}|plural(one=constraints,other=constraints) and {2} disabled collision {2}|plural(one=pair,other=pairs) copied to clipboard");
2867 Вызывает ShowNotificationMessage(FText::Format(MessageFormat, NumCopiedBodies, NumCopiedConstraints, NumCopiedDisabledCollisionPairs), SNotificationItem::CS_Success)
```

<a id="sym-1075471"></a>

## FPhysicsAssetEditor::IsCopyBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2870 · function

```
bool FPhysicsAssetEditor::IsCopyBodies() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2870–2874

```
2873 Возвращает true
```

<a id="sym-1075472"></a>

## FPhysicsAssetEditor::CanCopyBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2876 · function

```
bool FPhysicsAssetEditor::CanCopyBodies() const
```

AST · строки 2876–2883

```
2878 Если (IsSelectedEditMode())
2880   Возвращает !SharedData->UniqueSelectionReferencingBodies().IsEmpty() || !SharedData->SelectedConstraints().IsEmpty()
2882 Возвращает false
```

<a id="sym-1075473"></a>

## FPhysicsAssetEditor::OnPasteBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2885 · function

```
void FPhysicsAssetEditor::OnPasteBodies()
```

AST · строки 2885–2894

```
2887 Объявляет — int32 NumPastedBodies;
2888 Объявляет — int32 NumPastedConstraints;
2889 Объявляет — int32 NumCopiedDisabledCollisionPairs;
2890 Вызывает SharedData->PasteBodiesAndConstraintsFromClipboard(NumPastedBodies, NumPastedConstraints, NumCopiedDisabledCollisionPairs)
2892 Объявляет — const FText MessageFormat = LOCTEXT("PastedBodiesAndConstraintsToClipboard", "{0} {0}|plural(one=body,other=bodies), {1} {1}|plural(one=constraints,other=constraints) and {2} disabled collision {2}|plural(one=pair,other=pairs) pasted from clipboard");
2893 Вызывает ShowNotificationMessage(FText::Format(MessageFormat, NumPastedBodies, NumPastedConstraints, NumCopiedDisabledCollisionPairs), SNotificationItem::CS_Success)
```

<a id="sym-1075474"></a>

## FPhysicsAssetEditor::CanPasteBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2896 · function

```
bool FPhysicsAssetEditor::CanPasteBodies() const
```

Возвращает результат SharedData->CanPasteBodiesAndConstraintsFromClipboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2896–2899

```
2898 Возвращает SharedData->CanPasteBodiesAndConstraintsFromClipboard()
```

<a id="sym-1075475"></a>

## FPhysicsAssetEditor::OnCopyShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2901 · function

```
void FPhysicsAssetEditor::OnCopyShapes()
```

AST · строки 2901–2908

```
2903 Объявляет — int32 NumCopiedShapes;
2904 Объявляет — int32 NumBodiesCopiedFrom;
2905 Вызывает SharedData->CopySelectedShapesToClipboard(NumCopiedShapes, NumBodiesCopiedFrom)
2906 Объявляет — const FText MessageFormat = LOCTEXT("CopiedShapesToClipboard", "{0} shapes copied to clipboard from {1} selected bodies");
2907 Вызывает ShowNotificationMessage(FText::Format(MessageFormat, NumCopiedShapes, NumBodiesCopiedFrom), SNotificationItem::CS_Success)
```

<a id="sym-1075476"></a>

## FPhysicsAssetEditor::CanCopyShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2910 · function

```
bool FPhysicsAssetEditor::CanCopyShapes() const
```

AST · строки 2910–2917

```
2912 Если (IsSelectedEditMode())
2914   Возвращает !SharedData->UniqueSelectionReferencingBodies().IsEmpty()
2916 Возвращает false
```

<a id="sym-1075477"></a>

## FPhysicsAssetEditor::OnPasteShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2919 · function

```
void FPhysicsAssetEditor::OnPasteShapes()
```

AST · строки 2919–2926

```
2921 Объявляет — int32 NumPastedShapes;
2922 Объявляет — int32 NumBodiesPastedInto;
2923 Вызывает SharedData->PasteShapesFromClipboard(NumPastedShapes, NumBodiesPastedInto)
2924 Объявляет — const FText MessageFormat = LOCTEXT("PastedShapesFromClipboard", "{0} shapes pasted from clipboard into {1} selected bodies");
2925 Вызывает ShowNotificationMessage(FText::Format(MessageFormat, NumPastedShapes, NumBodiesPastedInto), SNotificationItem::CS_Success)
```

<a id="sym-1075478"></a>

## FPhysicsAssetEditor::CanPasteShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2928 · function

```
bool FPhysicsAssetEditor::CanPasteShapes() const
```

Возвращает результат SharedData->CanPasteShapesFromClipboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2928–2931

```
2930 Возвращает SharedData->CanPasteShapesFromClipboard()
```

<a id="sym-1075479"></a>

## FPhysicsAssetEditor::OnCopyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2933 · function

```
void FPhysicsAssetEditor::OnCopyProperties()
```

AST · строки 2933–2945

```
2935 Если (SharedData->UniqueSelectionReferencingBodies().Num() == 1)
2937   Вызывает SharedData->CopyBodyProperties()
2939 Иначе
2939   Если (SharedData->SelectedConstraints().Num() == 1)
2941     Вызывает SharedData->CopyConstraintProperties()
2944 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075480"></a>

## FPhysicsAssetEditor::OnPasteProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2947 · function

```
void FPhysicsAssetEditor::OnPasteProperties()
```

AST · строки 2947–2962

```
2949 Если (!SharedData->UniqueSelectionReferencingBodies().IsEmpty())
2951   Вызывает SharedData->PasteBodyProperties()
2953 Иначе
2953   Если (!SharedData->SelectedConstraints().IsEmpty())
2955     Вызывает SharedData->PasteConstraintProperties()
2958 Вызывает RecreatePhysicsState()
2959 Вызывает SharedData->RefreshPhysicsAssetChange(SharedData->PhysicsAsset)
2960 Вызывает RefreshPreviewViewport()
2961 Вызывает RefreshHierarchyTree()
```

<a id="sym-1075481"></a>

## FPhysicsAssetEditor::CanCopyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2964 · function

```
bool FPhysicsAssetEditor::CanCopyProperties() const
```

AST · строки 2964–2979

```
2966 Если (IsSelectedEditMode())
2968   Если (SharedData->UniqueSelectionReferencingBodies().Num() == 1 && SharedData->SelectedConstraints().IsEmpty())
2970     Возвращает true
2972   Иначе
2972     Если (SharedData->SelectedConstraints().Num() == 1 && SharedData->UniqueSelectionReferencingBodies().IsEmpty())
2974       Возвращает true
2978 Возвращает false
```

<a id="sym-1075482"></a>

## FPhysicsAssetEditor::CanPasteProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2981 · function

```
bool FPhysicsAssetEditor::CanPasteProperties() const
```

AST · строки 2981–2984

```
2983 Возвращает IsSelectedEditMode() && IsCopyProperties() && (!SharedData->UniqueSelectionReferencingBodies().IsEmpty() || !SharedData->SelectedConstraints().IsEmpty())
```

<a id="sym-1075483"></a>

## FPhysicsAssetEditor::IsCopyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2986 · function

```
bool FPhysicsAssetEditor::IsCopyProperties() const
```

Возвращает результат FPhysicsAssetEditorSharedData::ClipboardHasCompatibleData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2986–2989

```
2988 Возвращает FPhysicsAssetEditorSharedData::ClipboardHasCompatibleData()
```

<a id="sym-1075484"></a>

## FPhysicsAssetEditor::FixPhysicsState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 2992 · function

```
void FPhysicsAssetEditor::FixPhysicsState()
```

AST · строки 2992–3011

```
2994 Объявляет — UPhysicsAsset * PhysicsAsset = SharedData->PhysicsAsset;
2995 Объявляет — TArray<TObjectPtr<USkeletalBodySetup>>& BodySetup = PhysicsAsset->SkeletalBodySetups;
2997 Если (!SharedData->bRunningSimulation)
2999   Вызывает PhysicsTypeState.Reset()
3000   Цикл — for(int32 i=0; i<SharedData->PhysicsAsset->SkeletalBodySetups.Num(); ++i)
3002     Вызывает PhysicsTypeState.Add(BodySetup[i]->PhysicsType)
3004 Иначе
3006   Цикл — for(int32 i=0; i<PhysicsTypeState.Num(); ++i)
3008     Записывает в BodySetup[i]->PhysicsType значение PhysicsTypeState[i]
```

<a id="sym-1075485"></a>

## FPhysicsAssetEditor::ImpToggleSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3013 · function

```
void FPhysicsAssetEditor::ImpToggleSimulation()
```

AST · строки 3013–3030

```
3015 Объявляет — static const int32 PrevMaxFPS = GEngine->GetMaxFPS();
3017 Если (!SharedData->bRunningSimulation)
3019   Вызывает GEngine->SetMaxFPS(SharedData->EditorOptions->MaxFPS)
3021 Иначе
3023   Вызывает GEngine->SetMaxFPS(PrevMaxFPS)
3026 Вызывает SharedData->ToggleSimulation()
3029 Вызывает OnAddPhatRecord(TEXT("ToggleSimulate"), true, true)
```

<a id="sym-1075486"></a>

## FPhysicsAssetEditor::OnRepeatLastSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3032 · function

```
void FPhysicsAssetEditor::OnRepeatLastSimulation()
```

Передаёт управление OnToggleSimulation с аргументами SelectedSimulation. Сам вызов записан как отдельная инструкция.

AST · строки 3032–3035

```
3034 Вызывает OnToggleSimulation(SelectedSimulation)
```

<a id="sym-1075487"></a>

## FPhysicsAssetEditor::OnToggleSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3037 · function

```
void FPhysicsAssetEditor::OnToggleSimulation(bool bInSelected)
```

AST · строки 3037–3050

```
3039 Записывает в SelectedSimulation значение bInSelected
3044 Вызывает FixPhysicsState()
3045 Если (IsSelectedSimulation())
3047   Вызывает SetupSelectedSimulation()
3049 Вызывает ImpToggleSimulation()
```

<a id="sym-1075488"></a>

## FPhysicsAssetEditor::OnToggleSimulationNoGravity

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3052 · function

```
void FPhysicsAssetEditor::OnToggleSimulationNoGravity()
```

AST · строки 3052–3055

```
3054 Записывает в SharedData->bNoGravitySimulation значение !SharedData->bNoGravitySimulation
```

<a id="sym-1075489"></a>

## FPhysicsAssetEditor::IsNoGravitySimulationEnabled

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3057 · function

```
bool FPhysicsAssetEditor::IsNoGravitySimulationEnabled() const
```

AST · строки 3057–3060

```
3059 Возвращает SharedData->bNoGravitySimulation
```

<a id="sym-1075490"></a>

## FPhysicsAssetEditor::OnToggleSimulationFloorCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3062 · function

```
void FPhysicsAssetEditor::OnToggleSimulationFloorCollision()
```

AST · строки 3062–3086

```
3064 Если (SharedData && SharedData->EditorOptions)
3066   Записывает в SharedData->EditorOptions->bSimulationFloorCollisionEnabled значение !SharedData->EditorOptions->bSimulationFloorCollisionEnabled
3069   Если (PersonaToolkit)
3071     Объявляет — TSharedRef<IPersonaPreviewScene> PersonaPreviewScene = PersonaToolkit->GetPreviewScene();
3073     Если (UStaticMeshComponent* FloorMeshComponent = const_cast<UStaticMeshComponent*>(PersonaPreviewScene->GetFloorMeshComponent()))
3075       Если (SharedData->EditorOptions->bSimulationFloorCollisionEnabled)
3077         Вызывает FloorMeshComponent->SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics)
3079       Иначе
3081         Вызывает FloorMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
```

<a id="sym-1075491"></a>

## FPhysicsAssetEditor::IsSimulationFloorCollisionEnabled

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3088 · function

```
bool FPhysicsAssetEditor::IsSimulationFloorCollisionEnabled() const
```

AST · строки 3088–3091

```
3090 Возвращает SharedData && SharedData->EditorOptions && SharedData->EditorOptions->bSimulationFloorCollisionEnabled
```

<a id="sym-1075492"></a>

## FPhysicsAssetEditor::IsFullSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3093 · function

```
bool FPhysicsAssetEditor::IsFullSimulation() const
```

Возвращает результат применения оператора ! к SelectedSimulation.

AST · строки 3093–3096

```
3095 Возвращает !SelectedSimulation
```

<a id="sym-1075493"></a>

## FPhysicsAssetEditor::IsSelectedSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3098 · function

```
bool FPhysicsAssetEditor::IsSelectedSimulation() const
```

AST · строки 3098–3101

```
3100 Возвращает SelectedSimulation
```

<a id="sym-1075494"></a>

## FPhysicsAssetEditor::SetupSelectedSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3103 · function

```
void FPhysicsAssetEditor::SetupSelectedSimulation()
```

AST · строки 3103–3139

```
3106 Если (SharedData->bRunningSimulation == false)
3108   Объявляет — UPhysicsAsset * PhysicsAsset = SharedData->PhysicsAsset;
3109   Объявляет — TArray<TObjectPtr<USkeletalBodySetup>>& BodySetup = PhysicsAsset->SkeletalBodySetups;
3112   Цикл — for(int32 i=0; i<SharedData->PhysicsAsset->SkeletalBodySetups.Num(); ++i)
3114     Записывает в BodySetup[i]->PhysicsType значение PhysType_Kinematic
3118   Вызывает SetBodiesBelowSelectedPhysicsType(PhysType_Simulated, false)
3121   Объявляет — TArray<int32> BodyIndices;
3122   Объявляет — TArray<TObjectPtr<UPhysicsConstraintTemplate>> & ConstraintSetup = PhysicsAsset->ConstraintSetup;
3123   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : SharedData->SelectedConstraints())
3125     Объявляет — const int32 ConstraintIndex = SelectedConstraint.Index;
3126     Объявляет — const FName ConstraintBone1 = ConstraintSetup[ConstraintIndex]->DefaultInstance.ConstraintBone1;
3128     Цикл — for(int32 j=0; j<BodySetup.Num(); ++j)
3130       Если (BodySetup[j]->BoneName == ConstraintBone1)
3132         Вызывает BodyIndices.Add(j)
3137   Вызывает SetBodiesBelowPhysicsType(PhysType_Simulated, BodyIndices, false)
```

<a id="sym-1075495"></a>

## FPhysicsAssetEditor::IsToggleSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3142 · function

```
bool FPhysicsAssetEditor::IsToggleSimulation() const
```

AST · строки 3142–3145

```
3144 Возвращает SharedData->bRunningSimulation
```

<a id="sym-1075496"></a>

## FPhysicsAssetEditor::OnMeshRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3147 · function

```
void FPhysicsAssetEditor::OnMeshRenderingMode(EPhysicsAssetEditorMeshViewMode Mode,bool bSimulation)
```

AST · строки 3147–3163

```
3149 Если (bSimulation)
3151   Записывает в SharedData->EditorOptions->SimulationMeshViewMode значение Mode
3153 Иначе
3155   Записывает в SharedData->EditorOptions->MeshViewMode значение Mode
3158 Вызывает SharedData->EditorOptions->SaveConfig()
3162 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075497"></a>

## FPhysicsAssetEditor::IsMeshRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3165 · function

```
bool FPhysicsAssetEditor::IsMeshRenderingMode(EPhysicsAssetEditorMeshViewMode Mode,bool bSimulation) const
```

AST · строки 3165–3168

```
3167 Возвращает Mode == SharedData->GetCurrentMeshViewMode(bSimulation)
```

<a id="sym-1075498"></a>

## FPhysicsAssetEditor::OnCenterOfMassRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3170 · function

```
void FPhysicsAssetEditor::OnCenterOfMassRenderingMode(EPhysicsAssetEditorCenterOfMassViewMode Mode,bool bSimulation)
```

AST · строки 3170–3185

```
3172 Если (bSimulation)
3174   Записывает в SharedData->EditorOptions->SimulationCenterOfMassViewMode значение Mode
3176 Иначе
3178   Записывает в SharedData->EditorOptions->CenterOfMassViewMode значение Mode
3181 Вызывает SharedData->EditorOptions->SaveConfig()
3183 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075499"></a>

## FPhysicsAssetEditor::IsCenterOfMassRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3187 · function

```
bool FPhysicsAssetEditor::IsCenterOfMassRenderingMode(EPhysicsAssetEditorCenterOfMassViewMode Mode,bool bSimulation) const
```

AST · строки 3187–3190

```
3189 Возвращает Mode == SharedData->GetCurrentCenterOfMassViewMode(bSimulation)
```

<a id="sym-1075500"></a>

## FPhysicsAssetEditor::OnCollisionRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3192 · function

```
void FPhysicsAssetEditor::OnCollisionRenderingMode(EPhysicsAssetEditorCollisionViewMode Mode,bool bSimulation)
```

AST · строки 3192–3206

```
3194 Если (bSimulation)
3196   Записывает в SharedData->EditorOptions->SimulationCollisionViewMode значение Mode
3198 Иначе
3200   Записывает в SharedData->EditorOptions->CollisionViewMode значение Mode
3203 Вызывает SharedData->EditorOptions->SaveConfig()
3205 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075501"></a>

## FPhysicsAssetEditor::IsCollisionRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3208 · function

```
bool FPhysicsAssetEditor::IsCollisionRenderingMode(EPhysicsAssetEditorCollisionViewMode Mode,bool bSimulation) const
```

AST · строки 3208–3211

```
3210 Возвращает Mode == SharedData->GetCurrentCollisionViewMode(bSimulation)
```

<a id="sym-1075502"></a>

## FPhysicsAssetEditor::OnConstraintRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3213 · function

```
void FPhysicsAssetEditor::OnConstraintRenderingMode(EPhysicsAssetEditorConstraintViewMode Mode,bool bSimulation)
```

AST · строки 3213–3227

```
3215 Если (bSimulation)
3217   Записывает в SharedData->EditorOptions->SimulationConstraintViewMode значение Mode
3219 Иначе
3221   Записывает в SharedData->EditorOptions->ConstraintViewMode значение Mode
3224 Вызывает SharedData->EditorOptions->SaveConfig()
3226 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075503"></a>

## FPhysicsAssetEditor::ToggleDrawConstraintsAsPoints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3229 · function

```
void FPhysicsAssetEditor::ToggleDrawConstraintsAsPoints()
```

AST · строки 3229–3233

```
3231 Записывает в SharedData->EditorOptions->bShowConstraintsAsPoints значение !SharedData->EditorOptions->bShowConstraintsAsPoints
3232 Вызывает SharedData->EditorOptions->SaveConfig()
```

<a id="sym-1075504"></a>

## FPhysicsAssetEditor::IsDrawingConstraintsAsPoints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3235 · function

```
bool FPhysicsAssetEditor::IsDrawingConstraintsAsPoints() const
```

AST · строки 3235–3238

```
3237 Возвращает SharedData->EditorOptions->bShowConstraintsAsPoints
```

<a id="sym-1075505"></a>

## FPhysicsAssetEditor::ToggleDrawViolatedLimits

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3240 · function

```
void FPhysicsAssetEditor::ToggleDrawViolatedLimits()
```

AST · строки 3240–3244

```
3242 Записывает в SharedData->EditorOptions->bDrawViolatedLimits значение !SharedData->EditorOptions->bDrawViolatedLimits
3243 Вызывает SharedData->EditorOptions->SaveConfig()
```

<a id="sym-1075506"></a>

## FPhysicsAssetEditor::IsDrawingViolatedLimits

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3246 · function

```
bool FPhysicsAssetEditor::IsDrawingViolatedLimits() const
```

AST · строки 3246–3249

```
3248 Возвращает SharedData->EditorOptions->bDrawViolatedLimits
```

<a id="sym-1075507"></a>

## FPhysicsAssetEditor::ToggleHideCenterOfMassForKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3251 · function

```
void FPhysicsAssetEditor::ToggleHideCenterOfMassForKinematicBodies()
```

AST · строки 3251–3255

```
3253 Записывает в SharedData->EditorOptions->bHideCenterOfMassForKinematicBodies значение !SharedData->EditorOptions->bHideCenterOfMassForKinematicBodies
3254 Вызывает SharedData->EditorOptions->SaveConfig()
```

<a id="sym-1075508"></a>

## FPhysicsAssetEditor::IsHidingCenterOfMassForKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3257 · function

```
bool FPhysicsAssetEditor::IsHidingCenterOfMassForKinematicBodies() const
```

AST · строки 3257–3260

```
3259 Возвращает SharedData->EditorOptions->bHideCenterOfMassForKinematicBodies
```

<a id="sym-1075509"></a>

## FPhysicsAssetEditor::ToggleRenderOnlySelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3262 · function

```
void FPhysicsAssetEditor::ToggleRenderOnlySelectedConstraints()
```

AST · строки 3262–3266

```
3264 Записывает в SharedData->EditorOptions->bRenderOnlySelectedConstraints значение !SharedData->EditorOptions->bRenderOnlySelectedConstraints
3265 Вызывает SharedData->EditorOptions->SaveConfig()
```

<a id="sym-1075510"></a>

## FPhysicsAssetEditor::IsRenderingOnlySelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3268 · function

```
bool FPhysicsAssetEditor::IsRenderingOnlySelectedConstraints() const
```

AST · строки 3268–3271

```
3270 Возвращает SharedData->EditorOptions->bRenderOnlySelectedConstraints
```

<a id="sym-1075511"></a>

## FPhysicsAssetEditor::ToggleRenderOnlySelectedSolid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3273 · function

```
void FPhysicsAssetEditor::ToggleRenderOnlySelectedSolid()
```

AST · строки 3273–3277

```
3275 Записывает в SharedData->EditorOptions->bSolidRenderingForSelectedOnly значение !SharedData->EditorOptions->bSolidRenderingForSelectedOnly
3276 Вызывает SharedData->EditorOptions->SaveConfig()
```

<a id="sym-1075512"></a>

## FPhysicsAssetEditor::ToggleHideSimulatedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3279 · function

```
void FPhysicsAssetEditor::ToggleHideSimulatedBodies()
```

AST · строки 3279–3283

```
3281 Записывает в SharedData->EditorOptions->bHideSimulatedBodies значение !SharedData->EditorOptions->bHideSimulatedBodies
3282 Вызывает SharedData->EditorOptions->SaveConfig()
```

<a id="sym-1075513"></a>

## FPhysicsAssetEditor::ToggleHideKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3285 · function

```
void FPhysicsAssetEditor::ToggleHideKinematicBodies()
```

AST · строки 3285–3289

```
3287 Записывает в SharedData->EditorOptions->bHideKinematicBodies значение !SharedData->EditorOptions->bHideKinematicBodies
3288 Вызывает SharedData->EditorOptions->SaveConfig()
```

<a id="sym-1075514"></a>

## FPhysicsAssetEditor::ToggleHighlightOverlappingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3291 · function

```
void FPhysicsAssetEditor::ToggleHighlightOverlappingBodies()
```

Передаёт управление SharedData->ToggleHighlightOverlapingBodies без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3291–3294

```
3293 Вызывает SharedData->ToggleHighlightOverlapingBodies()
```

<a id="sym-1075515"></a>

## FPhysicsAssetEditor::ToggleHideBodyMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3296 · function

```
void FPhysicsAssetEditor::ToggleHideBodyMass()
```

AST · строки 3296–3300

```
3298 Записывает в SharedData->EditorOptions->bHideBodyMass значение !SharedData->EditorOptions->bHideBodyMass
3299 Вызывает SharedData->EditorOptions->SaveConfig()
```

<a id="sym-1075516"></a>

## FPhysicsAssetEditor::IsRenderingOnlySelectedSolid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3302 · function

```
bool FPhysicsAssetEditor::IsRenderingOnlySelectedSolid() const
```

AST · строки 3302–3305

```
3304 Возвращает SharedData->EditorOptions->bSolidRenderingForSelectedOnly
```

<a id="sym-1075517"></a>

## FPhysicsAssetEditor::IsHidingSimulatedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3307 · function

```
bool FPhysicsAssetEditor::IsHidingSimulatedBodies() const
```

AST · строки 3307–3310

```
3309 Возвращает SharedData->EditorOptions->bHideSimulatedBodies
```

<a id="sym-1075518"></a>

## FPhysicsAssetEditor::IsHidingKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3312 · function

```
bool FPhysicsAssetEditor::IsHidingKinematicBodies() const
```

AST · строки 3312–3315

```
3314 Возвращает SharedData->EditorOptions->bHideKinematicBodies
```

<a id="sym-1075519"></a>

## FPhysicsAssetEditor::IsHighlightOverlappingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3317 · function

```
bool FPhysicsAssetEditor::IsHighlightOverlappingBodies() const
```

Возвращает результат SharedData->IsHighlightingOverlapingBodies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3317–3320

```
3319 Возвращает SharedData->IsHighlightingOverlapingBodies()
```

<a id="sym-1075520"></a>

## FPhysicsAssetEditor::IsHidingBodyMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3322 · function

```
bool FPhysicsAssetEditor::IsHidingBodyMass() const
```

AST · строки 3322–3325

```
3324 Возвращает SharedData->EditorOptions->bHideBodyMass
```

<a id="sym-1075521"></a>

## FPhysicsAssetEditor::IsDrawingBodyMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3327 · function

```
bool FPhysicsAssetEditor::IsDrawingBodyMass() const
```

AST · строки 3327–3330

```
3329 Возвращает !IsHidingBodyMass()
```

<a id="sym-1075522"></a>

## FPhysicsAssetEditor::IsConstraintRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3332 · function

```
bool FPhysicsAssetEditor::IsConstraintRenderingMode(EPhysicsAssetEditorConstraintViewMode Mode,bool bSimulation) const
```

AST · строки 3332–3335

```
3334 Возвращает Mode == SharedData->GetCurrentConstraintViewMode(bSimulation)
```

<a id="sym-1075523"></a>

## FPhysicsAssetEditor::OnToggleMassProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3337 · function

```
void FPhysicsAssetEditor::OnToggleMassProperties()
```

AST · строки 3337–3342

```
3339 Вызывает SharedData->ToggleShowCom()
3341 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075524"></a>

## FPhysicsAssetEditor::IsToggleMassProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3344 · function

```
bool FPhysicsAssetEditor::IsToggleMassProperties() const
```

Возвращает результат SharedData->GetShowCom без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3344–3347

```
3346 Возвращает SharedData->GetShowCom()
```

<a id="sym-1075525"></a>

## FPhysicsAssetEditor::OnSetCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3349 · function

```
void FPhysicsAssetEditor::OnSetCollision(bool bEnable)
```

AST · строки 3349–3354

```
3351 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCollision", "Set Collision"));
3353 Вызывает SharedData->SetCollisionBetweenSelected(bEnable)
```

<a id="sym-1075526"></a>

## FPhysicsAssetEditor::CanSetCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3356 · function

```
bool FPhysicsAssetEditor::CanSetCollision(bool bEnable) const
```

Возвращает результат SharedData->CanSetCollisionBetweenSelected с аргументами bEnable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3356–3359

```
3358 Возвращает SharedData->CanSetCollisionBetweenSelected(bEnable)
```

<a id="sym-1075527"></a>

## FPhysicsAssetEditor::OnSetCollisionAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3361 · function

```
void FPhysicsAssetEditor::OnSetCollisionAll(bool bEnable)
```

AST · строки 3361–3366

```
3363 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCollision", "Set Collision"));
3365 Вызывает SharedData->SetCollisionBetweenSelectedAndAll(bEnable)
```

<a id="sym-1075528"></a>

## FPhysicsAssetEditor::CanSetCollisionAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3368 · function

```
bool FPhysicsAssetEditor::CanSetCollisionAll(bool bEnable) const
```

Возвращает результат SharedData->CanSetCollisionBetweenSelectedAndAll с аргументами bEnable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3368–3371

```
3370 Возвращает SharedData->CanSetCollisionBetweenSelectedAndAll(bEnable)
```

<a id="sym-1075529"></a>

## FPhysicsAssetEditor::OnSetPrimitiveCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3373 · function

```
void FPhysicsAssetEditor::OnSetPrimitiveCollision(ECollisionEnabled::Type CollisionEnabled)
```

AST · строки 3373–3378

```
3375 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPrimitiveCollision", "Set Primitive Collision"));
3377 Вызывает SharedData->SetPrimitiveCollision(CollisionEnabled)
```

<a id="sym-1075530"></a>

## FPhysicsAssetEditor::CanSetPrimitiveCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3380 · function

```
bool FPhysicsAssetEditor::CanSetPrimitiveCollision(ECollisionEnabled::Type CollisionEnabled) const
```

Возвращает результат SharedData->CanSetPrimitiveCollision с аргументами CollisionEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3380–3383

```
3382 Возвращает SharedData->CanSetPrimitiveCollision(CollisionEnabled)
```

<a id="sym-1075531"></a>

## FPhysicsAssetEditor::IsPrimitiveCollisionChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3385 · function

```
bool FPhysicsAssetEditor::IsPrimitiveCollisionChecked(ECollisionEnabled::Type CollisionEnabled) const
```

Возвращает результат SharedData->GetIsPrimitiveCollisionEnabled с аргументами CollisionEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3385–3388

```
3387 Возвращает SharedData->GetIsPrimitiveCollisionEnabled(CollisionEnabled)
```

<a id="sym-1075532"></a>

## FPhysicsAssetEditor::OnSetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3390 · function

```
void FPhysicsAssetEditor::OnSetPrimitiveContributeToMass()
```

AST · строки 3390–3393

```
3392 Вызывает SharedData->SetPrimitiveContributeToMass(!SharedData->GetPrimitiveContributeToMass())
```

<a id="sym-1075533"></a>

## FPhysicsAssetEditor::CanSetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3395 · function

```
bool FPhysicsAssetEditor::CanSetPrimitiveContributeToMass() const
```

Возвращает результат SharedData->CanSetPrimitiveContributeToMass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3395–3398

```
3397 Возвращает SharedData->CanSetPrimitiveContributeToMass()
```

<a id="sym-1075534"></a>

## FPhysicsAssetEditor::GetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3400 · function

```
bool FPhysicsAssetEditor::GetPrimitiveContributeToMass() const
```

Возвращает результат SharedData->GetPrimitiveContributeToMass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3400–3403

```
3402 Возвращает SharedData->GetPrimitiveContributeToMass()
```

<a id="sym-1075535"></a>

## FPhysicsAssetEditor::OnWeldToBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3405 · function

```
void FPhysicsAssetEditor::OnWeldToBody()
```

Передаёт управление SharedData->WeldSelectedBodies без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3405–3408

```
3407 Вызывает SharedData->WeldSelectedBodies()
```

<a id="sym-1075536"></a>

## FPhysicsAssetEditor::CanWeldToBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3410 · function

```
bool FPhysicsAssetEditor::CanWeldToBody()
```

AST · строки 3410–3413

```
3412 Возвращает HasSelectedBodyAndIsNotSimulation() && SharedData->WeldSelectedBodies(false)
```

<a id="sym-1075537"></a>

## FPhysicsAssetEditor::OnAddSphere

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3415 · function

```
void FPhysicsAssetEditor::OnAddSphere()
```

Передаёт управление AddNewPrimitive с аргументами EAggCollisionShape::Sphere. Сам вызов записан как отдельная инструкция.

AST · строки 3415–3418

```
3417 Вызывает AddNewPrimitive(EAggCollisionShape::Sphere)
```

<a id="sym-1075538"></a>

## FPhysicsAssetEditor::OnAddSphyl

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3420 · function

```
void FPhysicsAssetEditor::OnAddSphyl()
```

Передаёт управление AddNewPrimitive с аргументами EAggCollisionShape::Sphyl. Сам вызов записан как отдельная инструкция.

AST · строки 3420–3423

```
3422 Вызывает AddNewPrimitive(EAggCollisionShape::Sphyl)
```

<a id="sym-1075539"></a>

## FPhysicsAssetEditor::OnAddBox

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3425 · function

```
void FPhysicsAssetEditor::OnAddBox()
```

Передаёт управление AddNewPrimitive с аргументами EAggCollisionShape::Box. Сам вызов записан как отдельная инструкция.

AST · строки 3425–3428

```
3427 Вызывает AddNewPrimitive(EAggCollisionShape::Box)
```

<a id="sym-1075540"></a>

## FPhysicsAssetEditor::OnAddTaperedCapsule

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3430 · function

```
void FPhysicsAssetEditor::OnAddTaperedCapsule()
```

Передаёт управление AddNewPrimitive с аргументами EAggCollisionShape::TaperedCapsule. Сам вызов записан как отдельная инструкция.

AST · строки 3430–3433

```
3432 Вызывает AddNewPrimitive(EAggCollisionShape::TaperedCapsule)
```

<a id="sym-1075541"></a>

## FPhysicsAssetEditor::CanAddPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3435 · function

```
bool FPhysicsAssetEditor::CanAddPrimitive(EAggCollisionShape::Type InPrimitiveType) const
```

Возвращает результат IsNotSimulation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3435–3438

```
3437 Возвращает IsNotSimulation()
```

<a id="sym-1075542"></a>

## FPhysicsAssetEditor::OnDeletePrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3440 · function

```
void FPhysicsAssetEditor::OnDeletePrimitive()
```

AST · строки 3440–3444

```
3442 Вызывает SharedData->DeleteCurrentPrim()
3443 Вызывает RecreatePhysicsState()
```

<a id="sym-1075543"></a>

## FPhysicsAssetEditor::OnDuplicatePrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3446 · function

```
void FPhysicsAssetEditor::OnDuplicatePrimitive()
```

Передаёт управление AddNewPrimitive с аргументами EAggCollisionShape::Unknown, true. Сам вызов записан как отдельная инструкция.

AST · строки 3446–3449

```
3448 Вызывает AddNewPrimitive(EAggCollisionShape::Unknown, true)
```

<a id="sym-1075544"></a>

## FPhysicsAssetEditor::CanDuplicatePrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3451 · function

```
bool FPhysicsAssetEditor::CanDuplicatePrimitive() const
```

AST · строки 3451–3454

```
3453 Возвращает HasSelectedBodyAndIsNotSimulation() && SharedData->UniqueSelectionReferencingBodies().Num() == 1
```

<a id="sym-1075545"></a>

## FPhysicsAssetEditor::OnConstrainChildBodiesToParentBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3456 · function

```
void FPhysicsAssetEditor::OnConstrainChildBodiesToParentBody()
```

AST · строки 3456–3473

```
3458 Объявляет — const FPhysicsAssetEditorSharedData::FSelection* const LastSelectedBody = SharedData->GetSelectedBodyOrPrimitive();
3460 Если (LastSelectedBody && (SharedData->UniqueSelectionReferencingBodies().Num() > 1))
3462   Объявляет — const int32 ParentBodyIndex = LastSelectedBody->Index;
3463   Объявляет — TArray<int32> ChildBodyIndices;
3464   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& Selection : SharedData->UniqueSelectionReferencingBodies())
3466     Если (Selection.Index != ParentBodyIndex)
3468       Вызывает ChildBodyIndices.AddUnique(Selection.Index)
3471   Вызывает SharedData->MakeNewConstraints(ParentBodyIndex, ChildBodyIndices)
```

<a id="sym-1075546"></a>

## FPhysicsAssetEditor::OnResetConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3475 · function

```
void FPhysicsAssetEditor::OnResetConstraint()
```

AST · строки 3475–3479

```
3477 Вызывает SharedData->SetSelectedConstraintRelTM(FTransform::Identity)
3478 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075547"></a>

## FPhysicsAssetEditor::OnSnapConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3481 · function

```
void FPhysicsAssetEditor::OnSnapConstraint(const EConstraintTransformComponentFlags ComponentFlags)
```

AST · строки 3481–3491

```
3483 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "SnapConstraints", "Snap Constraints" ) );
3485 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : SharedData->SelectedConstraints())
3487   Вызывает SharedData->SnapConstraintToBone(SelectedConstraint.Index, ComponentFlags)
3490 Вызывает RefreshPreviewViewport()
```

<a id="sym-1075548"></a>

## FPhysicsAssetEditor::OnConvertToBallAndSocket

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3493 · function

```
void FPhysicsAssetEditor::OnConvertToBallAndSocket()
```

Передаёт управление CreateOrConvertConstraint с аргументами EPCT_BSJoint. Сам вызов записан как отдельная инструкция.

AST · строки 3493–3496

```
3495 Вызывает CreateOrConvertConstraint(EPCT_BSJoint)
```

<a id="sym-1075549"></a>

## FPhysicsAssetEditor::OnConvertToHinge

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3498 · function

```
void FPhysicsAssetEditor::OnConvertToHinge()
```

Передаёт управление CreateOrConvertConstraint с аргументами EPCT_Hinge. Сам вызов записан как отдельная инструкция.

AST · строки 3498–3501

```
3500 Вызывает CreateOrConvertConstraint(EPCT_Hinge)
```

<a id="sym-1075550"></a>

## FPhysicsAssetEditor::OnConvertToPrismatic

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3503 · function

```
void FPhysicsAssetEditor::OnConvertToPrismatic()
```

Передаёт управление CreateOrConvertConstraint с аргументами EPCT_Prismatic. Сам вызов записан как отдельная инструкция.

AST · строки 3503–3506

```
3505 Вызывает CreateOrConvertConstraint(EPCT_Prismatic)
```

<a id="sym-1075551"></a>

## FPhysicsAssetEditor::OnConvertToSkeletal

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3508 · function

```
void FPhysicsAssetEditor::OnConvertToSkeletal()
```

Передаёт управление CreateOrConvertConstraint с аргументами EPCT_SkelJoint. Сам вызов записан как отдельная инструкция.

AST · строки 3508–3511

```
3510 Вызывает CreateOrConvertConstraint(EPCT_SkelJoint)
```

<a id="sym-1075552"></a>

## FPhysicsAssetEditor::OnDeleteConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3513 · function

```
void FPhysicsAssetEditor::OnDeleteConstraint()
```

AST · строки 3513–3517

```
3515 Вызывает SharedData->DeleteCurrentConstraint()
3516 Вызывает RecreatePhysicsState()
```

<a id="sym-1075553"></a>

## FPhysicsAssetEditor::OnSetBodyPhysicsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3519 · function

```
void FPhysicsAssetEditor::OnSetBodyPhysicsType(EPhysicsType InPhysicsType)
```

AST · строки 3519–3535

```
3521 Объявляет — FPhysicsAssetEditorSharedData::SelectionUniqueRange SelectionRange = SharedData->UniqueSelectionReferencingBodies();
3523 Если (!SelectionRange.IsEmpty())
3525   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedElement : SelectionRange)
3527     Объявляет — UBodySetup* const BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedElement.Index];
3528     Вызывает BodySetup->Modify()
3529     Записывает в BodySetup->PhysicsType значение InPhysicsType
3532   Вызывает RecreatePhysicsState()
3533   Вызывает RefreshPreviewViewport()
```

<a id="sym-1075554"></a>

## FPhysicsAssetEditor::IsBodyPhysicsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3537 · function

```
bool FPhysicsAssetEditor::IsBodyPhysicsType(EPhysicsType InPhysicsType)
```

AST · строки 3537–3550

```
3539 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
3541   Объявляет — UBodySetup* const BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedBody.Index];
3542   Если (BodySetup->PhysicsType == InPhysicsType)
3544     Возвращает true
3549 Возвращает false
```

<a id="sym-1075555"></a>

## FPhysicsAssetEditor::OnDeleteBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3552 · function

```
void FPhysicsAssetEditor::OnDeleteBody()
```

AST · строки 3552–3581

```
3554 Объявляет — FPhysicsAssetEditorSharedData::SelectionUniqueRange SelectionRange = SharedData->UniqueSelectionReferencingBodies();
3556 Если (!SelectionRange.IsEmpty())
3559   Объявляет — TArray<UBodySetup*> BodySetups;
3560   Вызывает BodySetups.Reserve(SelectionRange.Num())
3562   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SelectionRange)
3564     Вызывает BodySetups.Add( SharedData->PhysicsAsset->SkeletalBodySetups[SelectedBody.Index] )
3567   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "DeleteBodies", "Delete Bodies" ) );
3569   Цикл — for(int32 i=0; i<BodySetups.Num(); ++i)
3571     Объявляет — int32 BodyIndex = SharedData->PhysicsAsset->FindBodyIndex(BodySetups[i]->BoneName);
3572     Если (BodyIndex != INDEX_NONE)
3575       Вызывает SharedData->DeleteBody(BodyIndex, false)
3579   Вызывает SharedData->RefreshPhysicsAssetChange(SharedData->PhysicsAsset)
```

<a id="sym-1075556"></a>

## FPhysicsAssetEditor::OnDeleteAllBodiesBelow

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3583 · function

```
void FPhysicsAssetEditor::OnDeleteAllBodiesBelow()
```

AST · строки 3583–3626

```
3585 Объявляет — USkeletalMesh* EditorSkelMesh = SharedData->PhysicsAsset->GetPreviewMesh();
3586 Если (EditorSkelMesh == nullptr)
3588   Завершает вызов без значения
3591 Объявляет — TArray<UBodySetup*> BodySetups;
3593 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
3595   Объявляет — UBodySetup* BaseSetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedBody.Index];
3598   Объявляет — TArray<int32> BelowBodies;
3599   Вызывает SharedData->PhysicsAsset->GetBodyIndicesBelow(BelowBodies, BaseSetup->BoneName, EditorSkelMesh)
3601   Перебор — for (const int32 BodyIndex : BelowBodies)
3603     Объявляет — UBodySetup* BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex];
3604     Вызывает BodySetups.Add(BodySetup)
3608 Если (BodySetups.Num())
3610   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "DeleteBodiesBelow", "Delete Bodies Below" ) );
3613   Перебор — for (UBodySetup* BodySetup : BodySetups)
3616     Объявляет — int32 Index = SharedData->PhysicsAsset->FindBodyIndex(BodySetup->BoneName);
3617     Если (Index != INDEX_NONE)
3619       Вызывает SharedData->DeleteBody(Index, false)
3623   Вызывает SharedData->RefreshPhysicsAssetChange(SharedData->PhysicsAsset)
```

<a id="sym-1075557"></a>

## FPhysicsAssetEditor::OnDeleteSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3628 · function

```
void FPhysicsAssetEditor::OnDeleteSelection()
```

AST · строки 3628–3633

```
3630 Вызывает SharedData->DeleteCurrentSelection()
3632 Вызывает RecreatePhysicsState()
```

<a id="sym-1075558"></a>

## FPhysicsAssetEditor::OnCycleConstraintOrientation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3635 · function

```
void FPhysicsAssetEditor::OnCycleConstraintOrientation()
```

AST · строки 3635–3641

```
3637 Если (SharedData->GetSelectedConstraint())
3639   Вызывает SharedData->CycleCurrentConstraintOrientation()
```

<a id="sym-1075559"></a>

## FPhysicsAssetEditor::OnCycleConstraintActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3643 · function

```
void FPhysicsAssetEditor::OnCycleConstraintActive()
```

AST · строки 3643–3649

```
3645 Если (SharedData->GetSelectedConstraint())
3647   Вызывает SharedData->CycleCurrentConstraintActive()
```

<a id="sym-1075560"></a>

## FPhysicsAssetEditor::OnToggleSwing1

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3651 · function

```
void FPhysicsAssetEditor::OnToggleSwing1()
```

AST · строки 3651–3657

```
3653 Если (SharedData->GetSelectedConstraint())
3655   Вызывает SharedData->ToggleConstraint(FPhysicsAssetEditorSharedData::PCT_Swing1)
```

<a id="sym-1075561"></a>

## FPhysicsAssetEditor::OnToggleSwing2

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3659 · function

```
void FPhysicsAssetEditor::OnToggleSwing2()
```

AST · строки 3659–3665

```
3661 Если (SharedData->GetSelectedConstraint())
3663   Вызывает SharedData->ToggleConstraint(FPhysicsAssetEditorSharedData::PCT_Swing2)
```

<a id="sym-1075562"></a>

## FPhysicsAssetEditor::OnToggleTwist

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3667 · function

```
void FPhysicsAssetEditor::OnToggleTwist()
```

AST · строки 3667–3673

```
3669 Если (SharedData->GetSelectedConstraint())
3671   Вызывает SharedData->ToggleConstraint(FPhysicsAssetEditorSharedData::PCT_Twist)
```

<a id="sym-1075563"></a>

## FPhysicsAssetEditor::IsSwing1Locked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3675 · function

```
bool FPhysicsAssetEditor::IsSwing1Locked() const
```

Возвращает результат SharedData->IsAngularConstraintLocked с аргументами FPhysicsAssetEditorSharedData::PCT_Swing1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3675–3678

```
3677 Возвращает SharedData->IsAngularConstraintLocked(FPhysicsAssetEditorSharedData::PCT_Swing1)
```

<a id="sym-1075564"></a>

## FPhysicsAssetEditor::IsSwing2Locked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3680 · function

```
bool FPhysicsAssetEditor::IsSwing2Locked() const
```

Возвращает результат SharedData->IsAngularConstraintLocked с аргументами FPhysicsAssetEditorSharedData::PCT_Swing2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3680–3683

```
3682 Возвращает SharedData->IsAngularConstraintLocked(FPhysicsAssetEditorSharedData::PCT_Swing2)
```

<a id="sym-1075565"></a>

## FPhysicsAssetEditor::IsTwistLocked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3685 · function

```
bool FPhysicsAssetEditor::IsTwistLocked() const
```

Возвращает результат SharedData->IsAngularConstraintLocked с аргументами FPhysicsAssetEditorSharedData::PCT_Twist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3685–3688

```
3687 Возвращает SharedData->IsAngularConstraintLocked(FPhysicsAssetEditorSharedData::PCT_Twist)
```

<a id="sym-1075566"></a>

## FPhysicsAssetEditor::BuildStaticMeshAssetPicker

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3690 · function

```
TSharedRef<SWidget> FPhysicsAssetEditor::BuildStaticMeshAssetPicker()
```

AST · строки 3690–3710

```
3692 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
3694 Объявляет — FAssetPickerConfig AssetPickerConfig;
3695 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UStaticMesh::StaticClass()->GetClassPathName())
3696 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &FPhysicsAssetEditor::OnAssetSelectedFromStaticMeshAssetPicker)
3697 Записывает в AssetPickerConfig.bAllowNullSelection значение true
3698 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
3699 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
3700 Записывает в AssetPickerConfig.bShowBottomToolbar значение false
3701 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
3703 Возвращает SNew(SBox) .IsEnabled(this, &FPhysicsAssetEditor::IsNotSimulation) .WidthOverride(300) .HeightOverride(400) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-1075567"></a>

## FPhysicsAssetEditor::OnAssetSelectedFromStaticMeshAssetPicker

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3712 · function

```
void FPhysicsAssetEditor::OnAssetSelectedFromStaticMeshAssetPicker(const FAssetData & AssetData)
```

AST · строки 3712–3774

```
3714 Вызывает FSlateApplication::Get().DismissAllMenus()
3716 Объявляет — const FScopedTransaction Transaction( LOCTEXT("Import Convex", "Import Convex") );
3718 Вызывает FlushRenderingCommands()
3721 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> Items = SkeletonTree->GetSelectedItems();
3722 Объявляет — FSkeletonTreeSelection Selection(Items);
3723 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> BoneItems = Selection.GetSelectedItemsByTypeId("FSkeletonTreeBoneItem");
3727 Объявляет — TSet<int32> BodyIndicesToUpdate;
3728 Если (SharedData->GetSelectedBodyOrPrimitive() || BoneItems.Num() > 0)
3730   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
3732     Вызывает BodyIndicesToUpdate.Add(SelectedBody.Index)
3735   Перебор — for (TSharedPtr<ISkeletonTreeItem> BoneItem : BoneItems)
3737     Объявляет — UBoneProxy* BoneProxy = CastChecked<UBoneProxy>(BoneItem->GetObject());
3738     Объявляет — int32 BodyIndex = SharedData->PhysicsAsset->FindBodyIndex(BoneProxy->BoneName);
3739     Если (BodyIndex == INDEX_NONE)
3742       Объявляет — const FPhysAssetCreateParams& NewBodyData = GetDefault<UPhysicsAssetGenerationSettings>()->CreateParams;
3743       Записывает в BodyIndex значение FPhysicsAssetUtils::CreateNewBody(SharedData->PhysicsAsset, BoneProxy->BoneName, NewBodyData)
3745     Вызывает BodyIndicesToUpdate.Add(BodyIndex)
3749 Если (BodyIndicesToUpdate.Num() > 0)
3751   Объявляет — UStaticMesh* SM = Cast<UStaticMesh>(AssetData.GetAsset());
3753   Если (SM && SM->GetBodySetup() && SM->GetBodySetup()->AggGeom.GetElementCount() > 0)
3755     Вызывает SharedData->PhysicsAsset->Modify()
3757     Перебор — for (int32 BodyIndex: BodyIndicesToUpdate)
3759       Объявляет — UBodySetup* BaseSetup = SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex];
3760       Вызывает BaseSetup->Modify()
3761       Вызывает BaseSetup->AddCollisionFrom(SM->GetBodySetup())
3762       Вызывает BaseSetup->InvalidatePhysicsData()
3763       Вызывает BaseSetup->CreatePhysicsMeshes()
3766     Вызывает SharedData->RefreshPhysicsAssetChange(SharedData->PhysicsAsset)
3767     Вызывает RefreshHierarchyTree()
3769   Иначе
3771     Вызывает UE_LOGF(LogPhysics, Warning, "Failed to import body from static mesh %ls. Mesh probably has no collision setup.", *AssetData.AssetName.ToString())
```

<a id="sym-1075568"></a>

## FPhysicsAssetEditor::BuildPhysicalMaterialAssetPicker

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3776 · function

```
TSharedRef<SWidget> FPhysicsAssetEditor::BuildPhysicalMaterialAssetPicker(bool bForAllBodies)
```

AST · строки 3776–3835

```
3778 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
3780 Объявляет — FAssetPickerConfig AssetPickerConfig;
3781 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UPhysicalMaterial::StaticClass()->GetClassPathName())
3782 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &FPhysicsAssetEditor::OnAssetSelectedFromPhysicalMaterialAssetPicker, bForAllBodies)
3783 Записывает в AssetPickerConfig.bAllowNullSelection значение true
3784 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
3785 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
3786 Записывает в AssetPickerConfig.bShowBottomToolbar значение false
3787 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
3790 Объявляет — UPhysicalMaterial* SelectedPhysicalMaterial = nullptr;
3791 Если (bForAllBodies)
3793   Если (SharedData->PhysicsAsset->SkeletalBodySetups.Num() > 0)
3795     Записывает в SelectedPhysicalMaterial значение SharedData->PhysicsAsset->SkeletalBodySetups[0]->PhysMaterial
3796     Цикл — for (int32 SelectedBodyIndex = 0; SelectedBodyIndex < SharedData->PhysicsAsset->SkeletalBodySetups.Num(); ++SelectedBodyIndex)
3798       Объявляет — USkeletalBodySetup* BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedBodyIndex];
3799       Если (BodySetup->PhysMaterial != SelectedPhysicalMaterial)
3801         Записывает в SelectedPhysicalMaterial значение nullptr
3802         Выходит из ближайшего цикла или switch — break;
3807 Иначе
3809   Если (UPhysicsAssetEditorSelection::UniqueIterator SelectedBodyItr = SharedData->UniqueSelectionReferencingBodies().CreateConstIterator())
3811     Записывает в SelectedPhysicalMaterial значение SharedData->PhysicsAsset->SkeletalBodySetups[SelectedBodyItr->Index]->PhysMaterial
3813     Цикл — for ( ; SelectedBodyItr; ++SelectedBodyItr)
3815       Объявляет — const FPhysicsAssetEditorSharedData::FSelection& SelectedBody = *SelectedBodyItr;
3816       Объявляет — const USkeletalBodySetup* const BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedBody.Index];
3817       Если (BodySetup->PhysMaterial != SelectedPhysicalMaterial)
3819         Записывает в SelectedPhysicalMaterial значение nullptr
3820         Выходит из ближайшего цикла или switch — break;
3826 Записывает в AssetPickerConfig.InitialAssetSelection значение FAssetData(SelectedPhysicalMaterial)
3828 Возвращает SNew(SBox) .IsEnabled(this, &FPhysicsAssetEditor::IsNotSimulation) .WidthOverride(300) .HeightOverride(400) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-1075569"></a>

## FPhysicsAssetEditor::OnAssetSelectedFromPhysicalMaterialAssetPicker

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3837 · function

```
void FPhysicsAssetEditor::OnAssetSelectedFromPhysicalMaterialAssetPicker(const FAssetData & AssetData,bool bForAllBodies)
```

AST · строки 3837–3868

```
3839 Вызывает FSlateApplication::Get().DismissAllMenus()
3841 Если (SharedData->GetSelectedBodyOrPrimitive() || bForAllBodies)
3843   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetPhysicalMaterial", "Set Physical Material"));
3845   Объявляет — UPhysicalMaterial* PhysicalMaterial = Cast<UPhysicalMaterial>(AssetData.GetAsset());
3846   Если (PhysicalMaterial)
3848     Если (bForAllBodies)
3850       Цикл — for (int32 SelectedBodyIndex = 0; SelectedBodyIndex < SharedData->PhysicsAsset->SkeletalBodySetups.Num(); ++SelectedBodyIndex)
3852         Объявляет — USkeletalBodySetup* BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedBodyIndex];
3853         Вызывает BodySetup->Modify()
3854         Записывает в BodySetup->PhysMaterial значение PhysicalMaterial
3857     Иначе
3859       Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
3861         Объявляет — USkeletalBodySetup* BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedBody.Index];
3862         Вызывает BodySetup->Modify()
3863         Записывает в BodySetup->PhysMaterial значение PhysicalMaterial
```

<a id="sym-1075570"></a>

## FPhysicsAssetEditor::OnSelectAllBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3870 · function

```
void FPhysicsAssetEditor::OnSelectAllBodies()
```

AST · строки 3870–3888

```
3872 Объявляет — UPhysicsAsset * const PhysicsAsset = SharedData->EditorSkelComp->GetPhysicsAsset();
3875 Объявляет — FScopedBulkSelection BulkSelection(SharedData);
3878 Объявляет — TArray<int32> NewSelectedBodies;
3879 Цикл — for (int32 i = 0; i < PhysicsAsset->SkeletalBodySetups.Num(); ++i)
3881   Вызывает NewSelectedBodies.Add(i)
3885 Вызывает SharedData->ClearSelectedBody()
3886 Вызывает SharedData->SetSelectedBodiesAllPrimitive(NewSelectedBodies, true)
```

<a id="sym-1075571"></a>

## FPhysicsAssetEditor::OnSelectKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3890 · function

```
void FPhysicsAssetEditor::OnSelectKinematicBodies()
```

Передаёт управление OnSelectBodies с аргументами EPhysicsType::PhysType_Kinematic. Сам вызов записан как отдельная инструкция.

AST · строки 3890–3893

```
3892 Вызывает OnSelectBodies(EPhysicsType::PhysType_Kinematic)
```

<a id="sym-1075572"></a>

## FPhysicsAssetEditor::OnSelectSimulatedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3895 · function

```
void FPhysicsAssetEditor::OnSelectSimulatedBodies()
```

Передаёт управление OnSelectBodies с аргументами EPhysicsType::PhysType_Simulated. Сам вызов записан как отдельная инструкция.

AST · строки 3895–3898

```
3897 Вызывает OnSelectBodies(EPhysicsType::PhysType_Simulated)
```

<a id="sym-1075573"></a>

## FPhysicsAssetEditor::OnSelectBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3900 · function

```
void FPhysicsAssetEditor::OnSelectBodies(EPhysicsType PhysicsType)
```

AST · строки 3900–3921

```
3902 Объявляет — UPhysicsAsset * const PhysicsAsset = SharedData->EditorSkelComp->GetPhysicsAsset();
3905 Объявляет — FScopedBulkSelection BulkSelection(SharedData);
3908 Объявляет — TArray<int32> NewSelectedBodies;
3909 Цикл — for (int32 i = 0; i < PhysicsAsset->SkeletalBodySetups.Num(); ++i)
3911   Объявляет — int32 BoneIndex = SharedData->EditorSkelComp->GetBoneIndex(PhysicsAsset->SkeletalBodySetups[i]->BoneName);
3912   Если (PhysicsAsset->SkeletalBodySetups[i]->PhysicsType == PhysicsType)
3914     Вызывает NewSelectedBodies.Add(i)
3919 Вызывает SharedData->ClearSelectedBody()
3920 Вызывает SharedData->SetSelectedBodiesAllPrimitive(NewSelectedBodies, true)
```

<a id="sym-1075574"></a>

## FPhysicsAssetEditor::OnSelectShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3923 · function

```
void FPhysicsAssetEditor::OnSelectShapes(const ECollisionEnabled::Type CollisionEnabled)
```

AST · строки 3923–3933

```
3925 Объявляет — UPhysicsAsset * const PhysicsAsset = SharedData->EditorSkelComp->GetPhysicsAsset();
3926 Объявляет — TSet<int32> SelectedBodyIndices;
3927 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
3929   Вызывает SelectedBodyIndices.Add(SelectedBody.Index)
3931 Вызывает SharedData->ClearSelectedBody()
3932 Вызывает SharedData->SetSelectedBodiesPrimitivesWithCollisionType(SelectedBodyIndices.Array(), CollisionEnabled, true)
```

<a id="sym-1075575"></a>

## FPhysicsAssetEditor::LoadMLLevelSetFromDataTable

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 3935 · function

```
bool FPhysicsAssetEditor::LoadMLLevelSetFromDataTable(UDataTable * DataTableMLLevelSetModelBoneBinningInfo,TArray<FString> & ErrorMessages)
```

AST · строки 3935–4193

```
3937 Объявляет — USkeletalMesh* EditorSkelMesh = GetSharedData()->PhysicsAsset->GetPreviewMesh();
3938 Объявляет — bool bCanLoadAll=true;
3939 Если (DataTableMLLevelSetModelBoneBinningInfo && EditorSkelMesh != nullptr)
3941   Перебор — for (FName RowName : DataTableMLLevelSetModelBoneBinningInfo->GetRowNames())
3943     Объявляет — bool bCanLoadRow = true;
3944     Объявляет — FMLLevelSetModelAndBonesBinningInfo* Row = DataTableMLLevelSetModelBoneBinningInfo->FindRow<FMLLevelSetModelAndBonesBinningInfo>(RowName, TEXT("GENERAL"));
3945     Если (Row)
3947       Объявляет — const FName ParentBoneName = FName(*(Row->ParentBoneName));
3948       Объявляет — const FString ActiveBoneNamesStringUnited = (*(Row->ActiveBoneNames));
3949       Объявляет — TArray<FString> ActiveBoneNamesStringArray;
3950       Вызывает ActiveBoneNamesStringUnited.ParseIntoArray(ActiveBoneNamesStringArray, TEXT(","), true)
3951       Объявляет — TArray<FName> ActiveBoneNames;
3952       Цикл — for (int32 i = 0; i < ActiveBoneNamesStringArray.Num(); i++)
3954         Вызывает ActiveBoneNames.Add(FName(ActiveBoneNamesStringArray[i]))
3956       Объявляет — const int NumberOfActiveJoints = ActiveBoneNames.Num();
3958       Если (NumberOfActiveJoints == 0)
3960         Записывает в bCanLoadRow значение false
3961         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". There must be at least one Active Joint");
3962         Вызывает ErrorMessages.Add(ErrorMessage)
3965       Если (Row->DebugGridResolution.Num() != 3)
3967         Записывает в bCanLoadRow значение false
3968         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". DebugGridResolution must be TArray of 3 int values.");
3969         Вызывает ErrorMessages.Add(ErrorMessage)
3972       Если (Row->DebugGridResolution[0] < 5 || Row->DebugGridResolution[1] < 5 || Row->DebugGridResolution[2] < 5)
3974         Записывает в bCanLoadRow значение false
3975         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". DebugGridResolution must be at least 5 in each component.");
3976         Вызывает ErrorMessages.Add(ErrorMessage)
3979       Если (Row->SignedDistanceScaling <= 0.0)
3981         Записывает в bCanLoadRow значение false
3982         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". SignedDistanceScaling must be a positive number.");
3983         Вызывает ErrorMessages.Add(ErrorMessage)
3986       Если (Row->TrainingGridOrigin.Num() != 3)
3988         Записывает в bCanLoadRow значение false
3989         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". TrainingGridOrigin cannot be imported. It must contain exactly 3 values.");
3990         Вызывает ErrorMessages.Add(ErrorMessage)
3993       Если (Row->TrainingGridAxisX.Num() != 3)
3995         Записывает в bCanLoadRow значение false
3996         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". TrainingGridAxisX cannot be imported. It must contain exactly 3 values.");
3997         Вызывает ErrorMessages.Add(ErrorMessage)
4000       Если (Row->TrainingGridAxisY.Num() != 3)
4002         Записывает в bCanLoadRow значение false
4003         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". TrainingGridAxisY cannot be imported. It must contain exactly 3 values.");
4004         Вызывает ErrorMessages.Add(ErrorMessage)
4007       Если (Row->TrainingGridAxisZ.Num() != 3)
4009         Записывает в bCanLoadRow значение false
4010         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". TrainingGridAxisZ cannot be imported. It must contain exactly 3 values.");
4011         Вызывает ErrorMessages.Add(ErrorMessage)
4015       Если (NumberOfActiveJoints * 3 != Row->ReferenceBoneRotations.Num())
4017         Записывает в bCanLoadRow значение false
4018         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". ReferenceBoneRotations cannot be imported. It must contain exactly 3 values per active joint.");
4019         Вызывает ErrorMessages.Add(ErrorMessage)
4022       Если (NumberOfActiveJoints * 3 != Row->ReferenceBoneTranslations.Num())
4024         Записывает в bCanLoadRow значение false
4025         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". ReferenceBoneTranslations cannot be imported. It must contain exactly 3 values per active joint.");
4026         Вызывает ErrorMessages.Add(ErrorMessage)
4029       Если (NumberOfActiveJoints != Row->NumberOfRotationComponentsPerBone.Num())
4031         Записывает в bCanLoadRow значение false
4032         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". NumberOfRotationComponentsPerBone cannot be imported. It must contain exactly 1 value per active joint.");
4033         Вызывает ErrorMessages.Add(ErrorMessage)
4036       Объявляет — int32 TotalNumberOfActiveRotationComponents = 0;
4037       Цикл — for (int32 i = 0; i < Row->NumberOfRotationComponentsPerBone.Num(); i++)
4039         Обновляет TotalNumberOfActiveRotationComponents операцией += с Row->NumberOfRotationComponentsPerBone[i]
4042       Если (TotalNumberOfActiveRotationComponents != Row->RotationComponentIndexes.Num())
4044         Записывает в bCanLoadRow значение false
4045         Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". RotationComponentIndexes does not match with NumberOfRotationComponentsPerBone.");
4046         Вызывает ErrorMessages.Add(ErrorMessage)
4049       Если (bCanLoadRow)
4051         Объявляет — const double SignedDistanceScaling = Row->SignedDistanceScaling;
4052         Объявляет — FIntVector DebugGridResolution = { Row->DebugGridResolution[0],Row->DebugGridResolution[1], Row->DebugGridResolution[2] };
4053         Объявляет — const FVector3f TrainingGridMin = { Row->TrainingGridOrigin[0], Row->TrainingGridOrigin[1], Row->TrainingGridOrigin[2] };
4054         Объявляет — TArray<FVector3f> TrainingGridAxes;
4055         Вызывает TrainingGridAxes.SetNum(3)
4056         Записывает в TrainingGridAxes[0] значение FVector3f(Row->TrainingGridAxisX[0], Row->TrainingGridAxisX[1], Row->TrainingGridAxisX[2])
4057         Записывает в TrainingGridAxes[1] значение FVector3f(Row->TrainingGridAxisY[0], Row->TrainingGridAxisY[1], Row->TrainingGridAxisY[2])
4058         Записывает в TrainingGridAxes[2] значение FVector3f(Row->TrainingGridAxisZ[0], Row->TrainingGridAxisZ[1], Row->TrainingGridAxisZ[2])
4060         Объявляет — TArray<FVector3f> ReferenceBoneRotations;
4061         Объявляет — TArray<FVector3f> ReferenceBoneTranslations;
4062         Вызывает ReferenceBoneRotations.SetNum(NumberOfActiveJoints)
4063         Вызывает ReferenceBoneTranslations.SetNum(NumberOfActiveJoints)
4064         Цикл — for (int32 i = 0; i < NumberOfActiveJoints; i++)
4066           Записывает в ReferenceBoneRotations[i] значение FVector3f(Row->ReferenceBoneRotations[3 * i], Row->ReferenceBoneRotations[3 * i + 1], Row->ReferenceBoneRotations[3 * i + 2])
4067           Записывает в ReferenceBoneTranslations[i] значение FVector3f(Row->ReferenceBoneTranslations[3 * i], Row->ReferenceBoneTranslations[3 * i + 1], Row->ReferenceBoneTranslations[3 * i + 2])
4070         Объявляет — TArray<TArray<int32>> ActiveBonesJointRotationComponents;
4071         Вызывает ActiveBonesJointRotationComponents.SetNum(NumberOfActiveJoints)
4073         Объявляет — int32 ActiveRotationComponentIndexHelper = 0;
4074         Цикл — for (int32 i = 0; i < NumberOfActiveJoints; i++)
4076           Вызывает ActiveBonesJointRotationComponents[i].SetNum(Row->NumberOfRotationComponentsPerBone[i])
4077           Цикл — for (int32 j = 0; j < ActiveBonesJointRotationComponents[i].Num(); j++)
4079             Записывает в ActiveBonesJointRotationComponents[i][j] значение Row->RotationComponentIndexes[ActiveRotationComponentIndexHelper + j]
4081           Обновляет ActiveRotationComponentIndexHelper операцией += с Row->NumberOfRotationComponentsPerBone[i]
4084         Объявляет — UDataTable* MLLevelSetModelInferenceInfo = LoadObject<UDataTable>(nullptr, *(Row->MLModelInferenceInfoDataTablePath));
4085         Если (MLLevelSetModelInferenceInfo)
4087           Объявляет — FMLLevelSetModelInferenceInfo* RowModelInferenceInfo = MLLevelSetModelInferenceInfo->FindRow<FMLLevelSetModelInferenceInfo>(FName(Row->MLModelInferenceInfoDataTableIndex), TEXT("GENERAL"));
4088           Если (RowModelInferenceInfo)
4090             Объявляет — const FString NNIModelDir = RowModelInferenceInfo->NNEModelPath;
4091             Объявляет — const FString MLModelWeightsString = RowModelInferenceInfo->MLModelWeights;
4093             Объявляет — const int32 ParentBoneIndex = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(ParentBoneName);
4094             Если (ParentBoneIndex == INDEX_NONE)
4096               Вызывает UE_LOGF(LogChaos, Error, "(Parent) Bone Index index with name %ls is not found for the MLLevelSet.", *ParentBoneName.ToString())
4097               Записывает в bCanLoadRow значение false
4098               Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". ParentBoneIndex is not found.");
4099               Вызывает ErrorMessages.Add(ErrorMessage)
4101             Иначе
4103               Объявляет — int32 ParentBodyIndex = GetSharedData()->PhysicsAsset->FindBodyIndex(ParentBoneName);
4106               Если (ParentBodyIndex == INDEX_NONE)
4108                 Объявляет — FPhysAssetCreateParams NewBodyData = GetDefault<UPhysicsAssetGenerationSettings>()->CreateParams;
4109                 Записывает в NewBodyData.GeomType значение EPhysAssetFitGeomType::EFG_MLLevelSet
4110                 Записывает в ParentBodyIndex значение FPhysicsAssetUtils::CreateNewBody(SharedData->PhysicsAsset,ParentBoneName, NewBodyData)
4113               Если (ParentBodyIndex == INDEX_NONE)
4115                 Вызывает UE_LOGF(LogChaos, Error, "Controlling Body with index %d is not found or cannot be created for MLLevelSet.", ParentBodyIndex)
4116                 Записывает в bCanLoadRow значение false
4117                 Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". Controlling Body is not found or cannot be created for MLLevelSet.");
4118                 Вызывает ErrorMessages.Add(ErrorMessage)
4120               Иначе
4122                 Объявляет — const FReferenceSkeleton& RefSkeleton = EditorSkelMesh->GetRefSkeleton();
4123                 Вызывает UE_LOGF(LogChaos, Display, "MLLevelSet is imported and attached to ParentBone =%ls with index %d", *ParentBoneName.ToString(), ParentBoneIndex)
4124                 Объявляет — UBodySetup* DestBody = GetSharedData()->PhysicsAsset->SkeletalBodySetups[ParentBodyIndex];
4125                 Вызывает DestBody->Modify()
4126                 Объявляет — FKMLLevelSetElem MLLevelsetElem;
4128                 Объявляет — FMLLevelSetModelInferenceInfo* RowModelInferenceForIncorrectZoneInfo = MLLevelSetModelInferenceInfo->FindRow<FMLLevelSetModelInferenceInfo>(FName(Row->MLModelInferenceForIncorrectZoneInfoDataTableIndex), TEXT("GENERAL"));
4129                 Если (RowModelInferenceForIncorrectZoneInfo)
4131                   Объявляет — TArray<Chaos::FMLLevelSetNNEModelData> NNEModelDataArr;
4132                   Вызывает NNEModelDataArr.Add({ RowModelInferenceInfo->ModelArchitectureActivationNodeSizes, MLModelWeightsString, NNIModelDir, nullptr})
4133                   Объявляет — const FString NNIModelIncorrectZoneDir = RowModelInferenceForIncorrectZoneInfo->NNEModelPath;
4134                   Объявляет — const FString MLModelIncorrectZoneWeightsString = RowModelInferenceForIncorrectZoneInfo->MLModelWeights;
4135                   Вызывает NNEModelDataArr.Add({ RowModelInferenceForIncorrectZoneInfo->ModelArchitectureActivationNodeSizes, MLModelIncorrectZoneWeightsString, NNIModelIncorrectZoneDir, nullptr })
4137                   Объявляет — Chaos::FMLLevelSetImportData MLLevelSetImportData = { ActiveBoneNames, MoveTemp(NNEModelDataArr), MoveTemp(ReferenceBoneRotations), MoveTemp(ReferenceBoneTranslations), SignedDistanceScaling, MoveTemp(ActiveBonesJointRotationComponents),TrainingGridMin, TrainingGridAxes, DebugGridResolution };
4141                   Вызывает MLLevelsetElem.BuildMLLevelSet(MoveTemp(MLLevelSetImportData))
4144                 Иначе
4146                   Объявляет — TArray<Chaos::FMLLevelSetNNEModelData> NNEModelDataArr;
4147                   Вызывает NNEModelDataArr.Add({ RowModelInferenceInfo->ModelArchitectureActivationNodeSizes, MLModelWeightsString, NNIModelDir, nullptr })
4149                   Объявляет — Chaos::FMLLevelSetImportData MLLevelSetImportData = { ActiveBoneNames, MoveTemp(NNEModelDataArr), MoveTemp(ReferenceBoneRotations), MoveTemp(ReferenceBoneTranslations), SignedDistanceScaling, MoveTemp(ActiveBonesJointRotationComponents),TrainingGridMin, TrainingGridAxes, DebugGridResolution };
4153                   Вызывает MLLevelsetElem.BuildMLLevelSet(MoveTemp(MLLevelSetImportData))
4155                 Вызывает DestBody->AggGeom.MLLevelSetElems.Add(MLLevelsetElem)
4156                 Вызывает RecreatePhysicsState()
4157                 Вызывает RefreshHierarchyTree()
4158                 Вызывает RefreshPreviewViewport()
4162           Иначе
4164             Записывает в bCanLoadRow значение false
4165             Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". Data Table for MLModelInferenceInfo could not be loaded.");
4166             Вызывает ErrorMessages.Add(ErrorMessage)
4169         Иначе
4171           Записывает в bCanLoadRow значение false
4172           Объявляет — FString ErrorMessage = FString("Error in Row ") + RowName.ToString() + FString(". Data Table for MLModelInferenceInfo could not be loaded. See MLModelInferenceInfoDataTablePath.");
4173           Вызывает ErrorMessages.Add(ErrorMessage)
4177     Иначе
4179       Записывает в bCanLoadRow значение false
4180       Объявляет — FString ErrorMessage = FString("Row ") + RowName.ToString() + FString(" cannot be imported. Wrong Data Table type imported. Data Table has to be FMLLevelSetModelAndBonesBinningInfo");
4181       Вызывает ErrorMessages.Add(ErrorMessage)
4183     Записывает в bCanLoadAll значение bCanLoadAll ? bCanLoadRow : false
4186 Иначе
4188   Вызывает ErrorMessages.Add(FString("EditorSkelMesh could not be loaded."))
4189   Записывает в bCanLoadAll значение false
4192 Возвращает bCanLoadAll
```

<a id="sym-1075576"></a>

## FPhysicsAssetEditor::GenerateSkinnedTriangleMesh

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4195 · function

```
void FPhysicsAssetEditor::GenerateSkinnedTriangleMesh()
```

AST · строки 4195–4237

```
4197 Объявляет — USkeletalMesh* const EditorSkelMesh = SharedData->PhysicsAsset->GetPreviewMesh();
4198 Если (EditorSkelMesh == nullptr)
4200   Завершает вызов без значения
4203 Объявляет — int32 LODIndex = 0;
4204 Если (SharedData->EditorSkelComp)
4206   Записывает в LODIndex значение SharedData->EditorSkelComp->GetPredictedLODLevel()
4208 Если (!ensure(EditorSkelMesh->IsValidLODIndex(LODIndex)))
4210   Завершает вызов без значения
4214 Вызывает FlushRenderingCommands()
4216 Объявляет — const FPhysAssetCreateParams& NewBodyData = GetDefault<UPhysicsAssetGenerationSettings>()->CreateParams;
4218 Объявляет — const FScopedTransaction Transaction(LOCTEXT("GenerateSkinnedTriangleMesh", "Generate Skinned Triangle Mesh"));
4219 Вызывает SharedData->PhysicsAsset->Modify()
4221 Объявляет — FText ErrorMessage;
4222 Объявляет — const int32 BodyIndex = FPhysicsAssetUtils::GenerateSkinnedTriangleMesh(SharedData->PhysicsAsset, EditorSkelMesh, LODIndex, NewBodyData, ErrorMessage);
4223 Если (BodyIndex == INDEX_NONE)
4225   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
4227 Иначе
4229   Вызывает SharedData->AutoNamePrimitive(BodyIndex, EAggCollisionShape::SkinnedTriangleMesh)
4230   Вызывает SharedData->ModifySelectedBodies(BodyIndex, true)
4233 Вызывает RecreatePhysicsState()
4234 Вызывает SharedData->RefreshPhysicsAssetChange(SharedData->PhysicsAsset)
4235 Вызывает RefreshPreviewViewport()
4236 Вызывает RefreshHierarchyTree()
```

<a id="sym-1075577"></a>

## FPhysicsAssetEditor::ImportMLLevelSetFromDataTable

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4239 · function

```
void FPhysicsAssetEditor::ImportMLLevelSetFromDataTable()
```

AST · строки 4239–4284

```
4241 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
4242 Объявляет — FOpenAssetDialogConfig OpenAssetDialogConfig;
4243 Записывает в OpenAssetDialogConfig.DialogTitleOverride значение FText::FromString(TEXT("Select DataTable for MLLevelSet Import"))
4244 Вызывает OpenAssetDialogConfig.AssetClassNames.Add(UDataTable::StaticClass()->GetClassPathName())
4245 Записывает в OpenAssetDialogConfig.bAllowMultipleSelection значение false
4247 Объявляет — TArray<FAssetData> SelectedDataTable = ContentBrowserModule.Get().CreateModalOpenAssetDialog(OpenAssetDialogConfig);
4248 Объявляет — TArray<FString> ErrorMessages;
4250 Если (SelectedDataTable.Num() > 0)
4252   Объявляет — FAssetData SelectedAsset = SelectedDataTable[0];
4253   Если (SelectedDataTable[0].IsValid())
4255     Объявляет — UDataTable* DataTableMLLevelSetModelBoneBinningInfo = LoadObject<UDataTable>(nullptr, *SelectedDataTable[0].GetObjectPathString());
4256     Если (DataTableMLLevelSetModelBoneBinningInfo)
4258       Вызывает LoadMLLevelSetFromDataTable(DataTableMLLevelSetModelBoneBinningInfo, ErrorMessages)
4260     Иначе
4262       Вызывает ErrorMessages.Add(FString("Data Table could not be loaded."))
4265   Иначе
4267     Вызывает ErrorMessages.Add(FString("Selected Data Table is not valid."))
4270 Иначе
4272   Вызывает ErrorMessages.Add(FString("Data Table could not be selected."))
4275 Если (ErrorMessages.Num() >= 1)
4277   Объявляет — FString ErrorMessagesStr = "";
4278   Перебор — for (FString ErrorMessage : ErrorMessages)
4280     Обновляет ErrorMessagesStr операцией += с ErrorMessage + FString("\n")
4282   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("MLLevelSetDataTableErrorMessage", "{0}"), FText::FromString(ErrorMessagesStr)))
```

<a id="sym-1075578"></a>

## FPhysicsAssetEditor::OnSelectAllConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4286 · function

```
void FPhysicsAssetEditor::OnSelectAllConstraints()
```

AST · строки 4286–4310

```
4288 Объявляет — UPhysicsAsset * const PhysicsAsset = SharedData->EditorSkelComp->GetPhysicsAsset();
4291 Объявляет — FScopedBulkSelection BulkSelection(SharedData);
4294 Объявляет — TArray<int32> NewSelectedConstraints;
4295 Цикл — for (int32 i = 0; i < PhysicsAsset->ConstraintSetup.Num(); ++i)
4297   Объявляет — int32 BoneIndex1 = SharedData->EditorSkelComp->GetBoneIndex(PhysicsAsset->ConstraintSetup[i]->DefaultInstance.ConstraintBone1);
4298   Объявляет — int32 BoneIndex2 = SharedData->EditorSkelComp->GetBoneIndex(PhysicsAsset->ConstraintSetup[i]->DefaultInstance.ConstraintBone2);
4300   Если (BoneIndex1 != INDEX_NONE && BoneIndex2 != INDEX_NONE)
4302     Вызывает NewSelectedConstraints.Add(i)
4307 Вызывает SharedData->ClearSelectedConstraints()
4308 Вызывает SharedData->ModifySelectedConstraints(NewSelectedConstraints, true)
```

<a id="sym-1075579"></a>

## FPhysicsAssetEditor::OnToggleCreateConstraintsWhenCreatingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4312 · function

```
void FPhysicsAssetEditor::OnToggleCreateConstraintsWhenCreatingBodies()
```

AST · строки 4312–4316

```
4314 Записывает в SharedData->EditorOptions->bCreateConstraintsWhenCreatingBodiesFromSkeletonTree значение !SharedData->EditorOptions->bCreateConstraintsWhenCreatingBodiesFromSkeletonTree
4315 Вызывает SharedData->EditorOptions->SaveConfig()
```

<a id="sym-1075580"></a>

## FPhysicsAssetEditor::OnToggleSelectionType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4318 · function

```
void FPhysicsAssetEditor::OnToggleSelectionType(bool bIgnoreUserConstraints)
```

Передаёт управление SharedData->ToggleSelectionType с аргументами bIgnoreUserConstraints. Сам вызов записан как отдельная инструкция.

AST · строки 4318–4321

```
4320 Вызывает SharedData->ToggleSelectionType(bIgnoreUserConstraints)
```

<a id="sym-1075581"></a>

## FPhysicsAssetEditor::OnToggleShowSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4323 · function

```
void FPhysicsAssetEditor::OnToggleShowSelected()
```

Передаёт управление SharedData->ToggleShowSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4323–4326

```
4325 Вызывает SharedData->ToggleShowSelected()
```

<a id="sym-1075582"></a>

## FPhysicsAssetEditor::OnShowSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4328 · function

```
void FPhysicsAssetEditor::OnShowSelected()
```

Передаёт управление SharedData->ShowSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4328–4331

```
4330 Вызывает SharedData->ShowSelected()
```

<a id="sym-1075583"></a>

## FPhysicsAssetEditor::OnHideSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4333 · function

```
void FPhysicsAssetEditor::OnHideSelected()
```

Передаёт управление SharedData->HideSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4333–4336

```
4335 Вызывает SharedData->HideSelected()
```

<a id="sym-1075584"></a>

## FPhysicsAssetEditor::OnToggleShowOnlyColliding

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4338 · function

```
void FPhysicsAssetEditor::OnToggleShowOnlyColliding()
```

Передаёт управление SharedData->ToggleShowOnlyColliding без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4338–4341

```
4340 Вызывает SharedData->ToggleShowOnlyColliding()
```

<a id="sym-1075585"></a>

## FPhysicsAssetEditor::OnToggleShowOnlyConstrained

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4343 · function

```
void FPhysicsAssetEditor::OnToggleShowOnlyConstrained()
```

Передаёт управление SharedData->ToggleShowOnlyConstrained без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4343–4346

```
4345 Вызывает SharedData->ToggleShowOnlyConstrained()
```

<a id="sym-1075586"></a>

## FPhysicsAssetEditor::OnToggleShowOnlySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4348 · function

```
void FPhysicsAssetEditor::OnToggleShowOnlySelected()
```

Передаёт управление SharedData->ToggleShowOnlySelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4348–4351

```
4350 Вызывает SharedData->ToggleShowOnlySelected()
```

<a id="sym-1075587"></a>

## FPhysicsAssetEditor::OnShowAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4353 · function

```
void FPhysicsAssetEditor::OnShowAll()
```

Передаёт управление SharedData->ShowAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4353–4356

```
4355 Вызывает SharedData->ShowAll()
```

<a id="sym-1075588"></a>

## FPhysicsAssetEditor::OnHideAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4358 · function

```
void FPhysicsAssetEditor::OnHideAll()
```

Передаёт управление SharedData->HideAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4358–4361

```
4360 Вызывает SharedData->HideAll()
```

<a id="sym-1075589"></a>

## FPhysicsAssetEditor::OnDeselectAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4364 · function

```
void FPhysicsAssetEditor::OnDeselectAll()
```

AST · строки 4364–4368

```
4366 Вызывает SharedData->ClearSelectedBody()
4367 Вызывает SharedData->ClearSelectedConstraints()
```

<a id="sym-1075590"></a>

## FPhysicsAssetEditor::ShouldCreateConstraintsWhenCreatingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4370 · function

```
bool FPhysicsAssetEditor::ShouldCreateConstraintsWhenCreatingBodies() const
```

AST · строки 4370–4373

```
4372 Возвращает SharedData->EditorOptions->bCreateConstraintsWhenCreatingBodiesFromSkeletonTree
```

<a id="sym-1075591"></a>

## FPhysicsAssetEditor::OnAddPhatRecord

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4376 · function

```
void FPhysicsAssetEditor::OnAddPhatRecord(const FString & Action,bool bRecordSimulate,bool bRecordMode)
```

AST · строки 4376–4395

```
4379 Если ( Action.IsEmpty() == false && SharedData.IsValid() && FEngineAnalytics::IsAvailable())
4381   Объявляет — TArray<FAnalyticsEventAttribute> Attribs;
4382   Если (bRecordSimulate)
4384     Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("Simulation"), SharedData->bRunningSimulation? TEXT("ON") : TEXT("OFF")))
4385     Если ( SharedData->bRunningSimulation )
4387       Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("Selected"), IsSelectedSimulation()? TEXT("ON") : TEXT("OFF")))
4388       Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("Gravity"), SharedData->bNoGravitySimulation ? TEXT("ON") : TEXT("OFF")))
4392   Объявляет — FString EventString = FString::Printf(TEXT("Editor.Usage.PHAT.%s"), *Action);
4393   Вызывает FEngineAnalytics::GetProvider().RecordEvent(EventString, Attribs)
```

<a id="sym-1075592"></a>

## FPhysicsAssetEditor::Tick

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4397 · function

```
void FPhysicsAssetEditor::Tick(float DeltaTime)
```

AST · строки 4397–4400

```
4399 Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1075593"></a>

## FPhysicsAssetEditor::GetStatId

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4402 · function

```
TStatId FPhysicsAssetEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPhysicsAssetEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 4402–4405

```
4404 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPhysicsAssetEditor, STATGROUP_Tickables)
```

<a id="sym-1075594"></a>

## FPhysicsAssetEditor::HandleDetailsCreated

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4407 · function

```
void FPhysicsAssetEditor::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

AST · строки 4407–4414

```
4409 Записывает в PhysAssetProperties значение InDetailsView
4411 Вызывает PhysAssetProperties->SetObject(nullptr)
4412 Вызывает PhysAssetProperties->OnFinishedChangingProperties().AddSP(this, &FPhysicsAssetEditor::OnFinishedChangingProperties)
4413 Вызывает PhysAssetProperties->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this](){ return !SharedData->bRunningSimulation; })))
```

<a id="sym-1075595"></a>

## FPhysicsAssetEditor::HandleDetailsCreated::__anon40537b391a02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4413 · function

```
FPhysicsAssetEditor::HandleDetailsCreated::__anon40537b391a02()
```

Лямбда AST · строки 4413–4413

```
4413 Захват лямбды — [this]
4413 Возвращает !SharedData->bRunningSimulation
```

<a id="sym-1075596"></a>

## FPhysicsAssetEditor::HandlePhysicsAssetGraphCreated

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4416 · function

```
void FPhysicsAssetEditor::HandlePhysicsAssetGraphCreated(const TSharedRef<SPhysicsAssetGraph> & InPhysicsAssetGraph)
```

Выполняет присваивание PhysicsAssetGraph из InPhysicsAssetGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4416–4419

```
4418 Записывает в PhysicsAssetGraph значение InPhysicsAssetGraph
```

<a id="sym-1075597"></a>

## FPhysicsAssetEditor::HandleGraphObjectsSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4421 · function

```
void FPhysicsAssetEditor::HandleGraphObjectsSelected(const TArrayView<UObject * > & InObjects)
```

AST · строки 4421–4507

```
4423 Если (!bSelecting)
4425   Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
4427   Вызывает SkeletonTree->DeselectAll()
4429   Объявляет — TArray<UObject*> Objects;
4430   Вызывает Algo::TransformIf(InObjects, Objects, [](UObject* InItem) { return InItem != nullptr; }, [](UObject* InItem) { return InItem; })
4432   Если (PhysAssetProperties.IsValid())
4434     Вызывает PhysAssetProperties->SetObjects(Objects)
4438   Объявляет — FScopedBulkSelection BulkSelection(SharedData);
4441   Вызывает SharedData->ClearSelected()
4443   Объявляет — TArray<USkeletalBodySetup*> SelectedBodySetups;
4444   Объявляет — TArray<UPhysicsConstraintTemplate*> SelectedConstraintTemplates;
4445   Объявляет — TArray<int32> SelectedBodyIndices;
4446   Объявляет — TArray<int32> SelectedConstraintIndices;
4447   Перебор — for (UObject* SelectedObject : Objects)
4449     Если (USkeletalBodySetup* BodySetup = Cast<USkeletalBodySetup>(SelectedObject))
4451       Вызывает SelectedBodySetups.Add(BodySetup)
4452       Цикл — for (int32 BodySetupIndex = 0; BodySetupIndex < SharedData->PhysicsAsset->SkeletalBodySetups.Num(); ++BodySetupIndex)
4454         Если (SharedData->PhysicsAsset->SkeletalBodySetups[BodySetupIndex] == BodySetup)
4456           Вызывает SelectedBodyIndices.AddUnique(BodySetupIndex)
4460     Иначе
4460       Если (UPhysicsConstraintTemplate* Constraint = Cast<UPhysicsConstraintTemplate>(SelectedObject))
4462         Вызывает SelectedConstraintTemplates.Add(Constraint)
4463         Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < SharedData->PhysicsAsset->ConstraintSetup.Num(); ++ConstraintIndex)
4465           Если (SharedData->PhysicsAsset->ConstraintSetup[ConstraintIndex] == Constraint)
4467             Вызывает SelectedConstraintIndices.AddUnique(ConstraintIndex)
4473   Объявляет — TArray<FPhysicsAssetEditorSharedData::FSelection> SelectedObjects;
4474   Вызывает SelectedObjects.Append(MakeBodySelection(SharedData->PhysicsAsset, SelectedBodyIndices))
4475   Вызывает SelectedObjects.Append(MakeConstraintSelection(SelectedConstraintIndices))
4476   Вызывает SharedData->ModifySelected(SelectedObjects, true)
4478   Вызывает SkeletonTree->SelectItemsBy([&SelectedBodySetups, &SelectedConstraintTemplates](const TSharedRef<ISkeletonTreeItem>& InItem, bool& bInOutExpand) { if(InItem->IsOfType<FSkeletonTreePhysicsBodyItem>()) { for (USkeletalBodySetup* SelectedBodySetup : SelectedBodySetups) { if (SelectedBodySetup == Cast<USkeletalBodySetup>(InItem->GetObject())) { bInOutExpand = true; return true; } } } else if(InItem->IsOfType<FSkeletonTreePhysicsConstraintItem>()) { for (UPhysicsConstraintTemplate* SelectedConstraintTemplate : SelectedConstraintTemplates) { if (SelectedConstraintTemplate == Cast<UPhysicsConstraintTemplate>(InItem->GetObject())) { bInOutExpand = true; return true; } } } bInOutExpand = false; return false; })
```

<a id="sym-1075598"></a>

## FPhysicsAssetEditor::HandleGraphObjectsSelected::__anon40537b391b02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4430 · function

```
FPhysicsAssetEditor::HandleGraphObjectsSelected::__anon40537b391b02(UObject* InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1075598)

<a id="sym-1075599"></a>

## FPhysicsAssetEditor::HandleGraphObjectsSelected::__anon40537b391c02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4430 · function

```
FPhysicsAssetEditor::HandleGraphObjectsSelected::__anon40537b391c02(UObject* InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1075599)

<a id="sym-1075600"></a>

## FPhysicsAssetEditor::HandleGraphObjectsSelected::__anon40537b391d02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4479 · function

```
FPhysicsAssetEditor::HandleGraphObjectsSelected::__anon40537b391d02(const TSharedRef<ISkeletonTreeItem>& InItem, bool& bInOutExpand)
```

Лямбда AST · строки 4479–4505

```
4478 Захват лямбды — [&SelectedBodySetups, &SelectedConstraintTemplates]
4480 Если (InItem->IsOfType<FSkeletonTreePhysicsBodyItem>())
4482   Перебор — for (USkeletalBodySetup* SelectedBodySetup : SelectedBodySetups)
4484     Если (SelectedBodySetup == Cast<USkeletalBodySetup>(InItem->GetObject()))
4486       Записывает в bInOutExpand значение true
4487       Возвращает true
4491 Иначе
4491   Если (InItem->IsOfType<FSkeletonTreePhysicsConstraintItem>())
4493     Перебор — for (UPhysicsConstraintTemplate* SelectedConstraintTemplate : SelectedConstraintTemplates)
4495       Если (SelectedConstraintTemplate == Cast<UPhysicsConstraintTemplate>(InItem->GetObject()))
4497         Записывает в bInOutExpand значение true
4498         Возвращает true
4503 Записывает в bInOutExpand значение false
4504 Возвращает false
```

<a id="sym-1075601"></a>

## FPhysicsAssetEditor::HandleSelectionChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4509 · function

```
void FPhysicsAssetEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

AST · строки 4509–4592

```
4511 Если (!bSelecting)
4513   Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
4517   Объявляет — TArray<UObject*> Objects;
4518   Вызывает Algo::TransformIf(InSelectedItems, Objects, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject() != nullptr; }, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject(); })
4520   Если (PhysAssetProperties.IsValid())
4522     Вызывает PhysAssetProperties->SetObjects(Objects)
4532   Объявляет — FScopedBulkSelection BulkSelection(SharedData);
4534   Объявляет — bool bBoneSelected = false;
4535   Объявляет — TArray<FPhysicsAssetEditorSharedData::FSelection> SelectedElements;
4537   Перебор — for (const TSharedPtr<ISkeletonTreeItem>& Item : InSelectedItems)
4539     Если (Item->IsOfType<FSkeletonTreePhysicsBodyItem>())
4541       Объявляет — TSharedPtr<FSkeletonTreePhysicsBodyItem> SkeletonTreePhysicsBodyItem = StaticCastSharedPtr<FSkeletonTreePhysicsBodyItem>(Item);
4542       Объявляет — const FPhysicsAssetEditorSharedData::FSelection BodySelection = MakeBodySelection(SharedData->PhysicsAsset, SkeletonTreePhysicsBodyItem->GetBodySetupIndex());
4543       Вызывает SelectedElements.Add(BodySelection)
4544       Вызывает SelectedElements.Add(MakePrimitiveSelection(BodySelection.GetIndex(), BodySelection.GetPrimitiveType(), BodySelection.GetPrimitiveIndex()))
4546     Иначе
4546       Если (Item->IsOfType<FSkeletonTreePhysicsShapeItem>())
4548         Объявляет — TSharedPtr<FSkeletonTreePhysicsShapeItem> SkeletonTreePhysicsShapeItem = StaticCastSharedPtr<FSkeletonTreePhysicsShapeItem>(Item);
4549         Вызывает SelectedElements.Add(MakePrimitiveSelection(SkeletonTreePhysicsShapeItem->GetBodySetupIndex(), SkeletonTreePhysicsShapeItem->GetShapeType(), SkeletonTreePhysicsShapeItem->GetShapeIndex()))
4552       Иначе
4552         Если (Item->IsOfType<FSkeletonTreePhysicsConstraintItem>())
4554           Объявляет — TSharedPtr<FSkeletonTreePhysicsConstraintItem> SkeletonTreePhysicsConstraintItem = StaticCastSharedPtr<FSkeletonTreePhysicsConstraintItem>(Item);
4555           Вызывает SelectedElements.Add(MakeConstraintSelection(SkeletonTreePhysicsConstraintItem->GetConstraintIndex()))
4557         Иначе
4557           Если (Item->IsOfTypeByName(TEXT("FSkeletonTreeBoneItem")))
4559             Записывает в bBoneSelected значение true
4563   Если (SharedData->IsGroupSelectionActive())
4565     Вызывает SharedData->ModifySelected(SelectedElements, true)
4567   Иначе
4569     Вызывает SharedData->SetSelected(SelectedElements)
4572   Если (!bBoneSelected)
4574     Вызывает GetPersonaToolkit()->GetPreviewScene()->ClearSelectedBone()
4579   Вызывает RouteTreeSelectionToModeManager(InSelectedItems)
4582   Если (InSelectInfo != ESelectInfo::Direct && PhysicsAssetGraph.IsValid())
4584     Объявляет — TSet<USkeletalBodySetup*> Bodies;
4585     Объявляет — TSet<UPhysicsConstraintTemplate*> Constraints;
4586     Вызывает Algo::TransformIf(InSelectedItems, Bodies, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject() && InItem->GetObject()->IsA<USkeletalBodySetup>(); }, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return Cast<USkeletalBodySetup>(InItem->GetObject()); })
4587     Вызывает Algo::TransformIf(InSelectedItems, Constraints, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject() && InItem->GetObject()->IsA<UPhysicsConstraintTemplate>(); }, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return Cast<UPhysicsConstraintTemplate>(InItem->GetObject()); })
4588     Вызывает PhysicsAssetGraph.Pin()->SelectObjects(Bodies.Array(), Constraints.Array())
```

<a id="sym-1075602"></a>

## FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b391e02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4518 · function

```
FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b391e02(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1075602)

<a id="sym-1075603"></a>

## FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b391f02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4518 · function

```
FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b391f02(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1075603)

<a id="sym-1075604"></a>

## FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b392002

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4586 · function

```
FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b392002(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1075604)

<a id="sym-1075605"></a>

## FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b392102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4586 · function

```
FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b392102(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1075605)

<a id="sym-1075606"></a>

## FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b392202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4587 · function

```
FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b392202(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1075606)

<a id="sym-1075607"></a>

## FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b392302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4587 · function

```
FPhysicsAssetEditor::HandleSelectionChanged::__anon40537b392302(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1075607)

<a id="sym-1075608"></a>

## FPhysicsAssetEditor::HandlePreviewSceneCreated

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4594 · function

```
void FPhysicsAssetEditor::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

AST · строки 4594–4643

```
4596 Вызывает InPersonaPreviewScene->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(this, &FPhysicsAssetEditor::OnChangeDefaultMesh))
4598 Вызывает SharedData->Initialize(InPersonaPreviewScene)
4600 Объявляет — AAnimationEditorPreviewActor* Actor = InPersonaPreviewScene->GetWorld()->SpawnActor<AAnimationEditorPreviewActor>(AAnimationEditorPreviewActor::StaticClass(), FTransform::Identity);
4601 Вызывает InPersonaPreviewScene->SetActor(Actor)
4604 Записывает в SharedData->EditorSkelComp значение NewObject<UPhysicsAssetEditorSkeletalMeshComponent>(Actor)
4606 Вызывает SharedData->EditorSkelComp->SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics)
4607 Записывает в SharedData->EditorSkelComp->SharedData значение SharedData.Get()
4608 Вызывает SharedData->EditorSkelComp->SetSkeletalMesh(SharedData->PhysicsAsset->GetPreviewMesh())
4609 Вызывает SharedData->EditorSkelComp->SetPhysicsAsset(SharedData->PhysicsAsset, true)
4610 Вызывает SharedData->EditorSkelComp->SetDisablePostProcessBlueprint(true)
4611 Вызывает InPersonaPreviewScene->SetPreviewMeshComponent(SharedData->EditorSkelComp)
4612 Вызывает InPersonaPreviewScene->AddComponent(SharedData->EditorSkelComp, FTransform::Identity)
4613 Вызывает InPersonaPreviewScene->SetAdditionalMeshesSelectable(false)
4615 Вызывает Actor->SetRootComponent(SharedData->EditorSkelComp)
4617 Вызывает SharedData->EditorSkelComp->Stop()
4619 Записывает в SharedData->PhysicalAnimationComponent значение NewObject<UPhysicalAnimationComponent>(Actor)
4620 Вызывает SharedData->PhysicalAnimationComponent->SetSkeletalMeshComponent(SharedData->EditorSkelComp)
4621 Вызывает InPersonaPreviewScene->AddComponent(SharedData->PhysicalAnimationComponent, FTransform::Identity)
4623 Записывает в SharedData->ResetTM значение SharedData->EditorSkelComp->GetComponentToWorld()
4626 Вызывает SharedData->MouseHandle->RegisterComponentWithWorld(InPersonaPreviewScene->GetWorld())
4628 Вызывает SharedData->EnableSimulation(false)
4632 Вызывает SharedData->EditorSkelComp->RegisterOnPhysicsCreatedDelegate(FOnSkelMeshPhysicsCreated::CreateLambda([this]() { // let's make sure nothing is simulating and that all necessary state are in proper order SharedData->EnableSimulation(false); }))
4639 Объявляет — static FName CollisionProfileName(TEXT("PhysicsActor"));
4640 Объявляет — UStaticMeshComponent* FloorMeshComponent = const_cast<UStaticMeshComponent*>(InPersonaPreviewScene->GetFloorMeshComponent());
4641 Вызывает FloorMeshComponent->SetCollisionProfileName(CollisionProfileName)
4642 Вызывает FloorMeshComponent->RecreatePhysicsState()
```

<a id="sym-1075609"></a>

## FPhysicsAssetEditor::HandlePreviewSceneCreated::__anon40537b392402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4633 · function

```
FPhysicsAssetEditor::HandlePreviewSceneCreated::__anon40537b392402()
```

Лямбда AST · строки 4633–4636

```
4632 Захват лямбды — [this]
4635 Вызывает SharedData->EnableSimulation(false)
```

<a id="sym-1075610"></a>

## FPhysicsAssetEditor::HandleOnPreviewSceneSettingsCustomized

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4645 · function

```
void FPhysicsAssetEditor::HandleOnPreviewSceneSettingsCustomized(IDetailLayoutBuilder & DetailBuilder) const
```

Передаёт управление DetailBuilder.HideCategory с аргументами "Animation Blueprint". Сам вызов записан как отдельная инструкция.

AST · строки 4645–4648

```
4647 Вызывает DetailBuilder.HideCategory("Animation Blueprint")
```

<a id="sym-1075611"></a>

## FPhysicsAssetEditor::HandleExtendContextMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4650 · function

```
void FPhysicsAssetEditor::HandleExtendContextMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 4650–4678

```
4652 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTree->GetSelectedItems();
4653 Объявляет — FSkeletonTreeSelection Selection(SelectedItems);
4655 Объявляет — TArray<TSharedPtr<FSkeletonTreePhysicsBodyItem>> SelectedBodies = Selection.GetSelectedItems<FSkeletonTreePhysicsBodyItem>();
4656 Объявляет — TArray<TSharedPtr<FSkeletonTreePhysicsConstraintItem>> SelectedConstraints = Selection.GetSelectedItems<FSkeletonTreePhysicsConstraintItem>();
4657 Объявляет — TArray<TSharedPtr<FSkeletonTreePhysicsShapeItem>> SelectedShapes = Selection.GetSelectedItems<FSkeletonTreePhysicsShapeItem>();
4658 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedBones = Selection.GetSelectedItemsByTypeId("FSkeletonTreeBoneItem");
4660 Если (SelectedBodies.Num() > 0)
4662   Вызывает BuildMenuWidgetBody(InMenuBuilder)
4664 Иначе
4664   Если (SelectedShapes.Num() > 0)
4666     Вызывает BuildMenuWidgetPrimitives(InMenuBuilder)
4668   Иначе
4668     Если (SelectedConstraints.Num() > 0)
4670       Вызывает BuildMenuWidgetConstraint(InMenuBuilder)
4672     Иначе
4672       Если (SelectedBones.Num() > 0)
4674         Вызывает BuildMenuWidgetBone(InMenuBuilder, SelectedBones)
4677 Вызывает BuildMenuWidgetSelection(InMenuBuilder)
```

<a id="sym-1075612"></a>

## FPhysicsAssetEditor::HandleExtendFilterMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4680 · function

```
void FPhysicsAssetEditor::HandleExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 4680–4711

```
4682 Объявляет — const FPhysicsAssetEditorCommands& Commands = FPhysicsAssetEditorCommands::Get();
4684 Объявляет — const bool bExposeSimulationControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuSimulationControls;
4685 Объявляет — const bool bExposeConstraintControls = GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuConstraintControls;
4687 Вызывает InMenuBuilder.PushCommandList(SkeletonTreeCommandList.ToSharedRef())
4688 Вызывает InMenuBuilder.BeginSection(TEXT("PhysicsAssetFilters"), LOCTEXT("PhysicsAssetFiltersHeader", "Physics Asset Filters"))
4690 Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowBodies)
4691 Если (bExposeSimulationControls)
4693   Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowSimulatedBodies)
4695 Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowKinematicBodies)
4696 Если (bExposeConstraintControls)
4698   Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowConstraints)
4699   Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowParentChildConstraints)
4700   Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowCrossConstraints)
4702 Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowPrimitives)
4703 Если (bExposeConstraintControls)
4705   Вызывает InMenuBuilder.AddSeparator()
4706   Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowConstraintsOnParentBodies)
4709 Вызывает InMenuBuilder.EndSection()
4710 Вызывает InMenuBuilder.PopCommandList()
```

<a id="sym-1075613"></a>

## FPhysicsAssetEditor::HandleToggleShowBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4713 · function

```
void FPhysicsAssetEditor::HandleToggleShowBodies()
```

AST · строки 4713–4717

```
4715 Записывает в SkeletonTreeBuilder->bShowBodies значение !SkeletonTreeBuilder->bShowBodies
4716 Вызывает RefreshFilter()
```

<a id="sym-1075614"></a>

## FPhysicsAssetEditor::HandleToggleShowSimulatedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4719 · function

```
void FPhysicsAssetEditor::HandleToggleShowSimulatedBodies()
```

AST · строки 4719–4723

```
4721 Записывает в SkeletonTreeBuilder->bShowSimulatedBodies значение !SkeletonTreeBuilder->bShowSimulatedBodies
4722 Вызывает RefreshFilter()
```

<a id="sym-1075615"></a>

## FPhysicsAssetEditor::HandleToggleShowKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4725 · function

```
void FPhysicsAssetEditor::HandleToggleShowKinematicBodies()
```

AST · строки 4725–4729

```
4727 Записывает в SkeletonTreeBuilder->bShowKinematicBodies значение !SkeletonTreeBuilder->bShowKinematicBodies
4728 Вызывает RefreshFilter()
```

<a id="sym-1075616"></a>

## FPhysicsAssetEditor::HandleToggleShowConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4731 · function

```
void FPhysicsAssetEditor::HandleToggleShowConstraints()
```

AST · строки 4731–4735

```
4733 Записывает в SkeletonTreeBuilder->bShowConstraints значение !SkeletonTreeBuilder->bShowConstraints
4734 Вызывает RefreshFilter()
```

<a id="sym-1075617"></a>

## FPhysicsAssetEditor::HandleToggleShowCrossConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4737 · function

```
void FPhysicsAssetEditor::HandleToggleShowCrossConstraints()
```

AST · строки 4737–4741

```
4739 Записывает в SkeletonTreeBuilder->bShowCrossConstraints значение !SkeletonTreeBuilder->bShowCrossConstraints
4740 Вызывает RefreshFilter()
```

<a id="sym-1075618"></a>

## FPhysicsAssetEditor::HandleToggleShowParentChildConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4743 · function

```
void FPhysicsAssetEditor::HandleToggleShowParentChildConstraints()
```

AST · строки 4743–4747

```
4745 Записывает в SkeletonTreeBuilder->bShowParentChildConstraints значение !SkeletonTreeBuilder->bShowParentChildConstraints
4746 Вызывает RefreshFilter()
```

<a id="sym-1075619"></a>

## FPhysicsAssetEditor::HandleToggleShowConstraintsOnParentBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4749 · function

```
void FPhysicsAssetEditor::HandleToggleShowConstraintsOnParentBodies()
```

AST · строки 4749–4753

```
4751 Записывает в SkeletonTreeBuilder->bShowConstraintsOnParentBodies значение !SkeletonTreeBuilder->bShowConstraintsOnParentBodies
4752 Вызывает RefreshFilter()
```

<a id="sym-1075620"></a>

## FPhysicsAssetEditor::HandleToggleShowPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4755 · function

```
void FPhysicsAssetEditor::HandleToggleShowPrimitives()
```

AST · строки 4755–4759

```
4757 Записывает в SkeletonTreeBuilder->bShowPrimitives значение !SkeletonTreeBuilder->bShowPrimitives
4758 Вызывает RefreshFilter()
```

<a id="sym-1075621"></a>

## FPhysicsAssetEditor::GetShowBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4761 · function

```
ECheckBoxState FPhysicsAssetEditor::GetShowBodiesChecked() const
```

Выбирает возвращаемое выражение по условию SkeletonTreeBuilder->bShowBodies. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 4761–4764

```
4763 Возвращает SkeletonTreeBuilder->bShowBodies ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075622"></a>

## FPhysicsAssetEditor::GetShowSimulatedBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4766 · function

```
ECheckBoxState FPhysicsAssetEditor::GetShowSimulatedBodiesChecked() const
```

Выбирает возвращаемое выражение по условию SkeletonTreeBuilder->bShowSimulatedBodies. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 4766–4769

```
4768 Возвращает SkeletonTreeBuilder->bShowSimulatedBodies ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075623"></a>

## FPhysicsAssetEditor::GetShowKinematicBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4771 · function

```
ECheckBoxState FPhysicsAssetEditor::GetShowKinematicBodiesChecked() const
```

Выбирает возвращаемое выражение по условию SkeletonTreeBuilder->bShowKinematicBodies. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 4771–4774

```
4773 Возвращает SkeletonTreeBuilder->bShowKinematicBodies ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075624"></a>

## FPhysicsAssetEditor::GetShowCrossConstraintsChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4776 · function

```
ECheckBoxState FPhysicsAssetEditor::GetShowCrossConstraintsChecked() const
```

Выбирает возвращаемое выражение по условию SkeletonTreeBuilder->bShowCrossConstraints. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 4776–4779

```
4778 Возвращает SkeletonTreeBuilder->bShowCrossConstraints ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075625"></a>

## FPhysicsAssetEditor::GetShowParentChildConstraintsChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4781 · function

```
ECheckBoxState FPhysicsAssetEditor::GetShowParentChildConstraintsChecked() const
```

Выбирает возвращаемое выражение по условию SkeletonTreeBuilder->bShowParentChildConstraints. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 4781–4784

```
4783 Возвращает SkeletonTreeBuilder->bShowParentChildConstraints ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075626"></a>

## FPhysicsAssetEditor::IsShowBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4786 · function

```
bool FPhysicsAssetEditor::IsShowBodiesChecked() const
```

AST · строки 4786–4789

```
4788 Возвращает SkeletonTreeBuilder->bShowBodies
```

<a id="sym-1075627"></a>

## FPhysicsAssetEditor::IsShowConstraintsChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4791 · function

```
bool FPhysicsAssetEditor::IsShowConstraintsChecked() const
```

AST · строки 4791–4794

```
4793 Возвращает SkeletonTreeBuilder->bShowConstraints
```

<a id="sym-1075628"></a>

## FPhysicsAssetEditor::GetShowConstraintsOnParentBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4796 · function

```
ECheckBoxState FPhysicsAssetEditor::GetShowConstraintsOnParentBodiesChecked() const
```

Выбирает возвращаемое выражение по условию SkeletonTreeBuilder->bShowConstraintsOnParentBodies. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 4796–4799

```
4798 Возвращает SkeletonTreeBuilder->bShowConstraintsOnParentBodies ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075629"></a>

## FPhysicsAssetEditor::GetShowConstraintsChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4801 · function

```
ECheckBoxState FPhysicsAssetEditor::GetShowConstraintsChecked() const
```

Выбирает возвращаемое выражение по условию SkeletonTreeBuilder->bShowConstraints. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 4801–4804

```
4803 Возвращает SkeletonTreeBuilder->bShowConstraints ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075630"></a>

## FPhysicsAssetEditor::GetShowPrimitivesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4806 · function

```
ECheckBoxState FPhysicsAssetEditor::GetShowPrimitivesChecked() const
```

Выбирает возвращаемое выражение по условию SkeletonTreeBuilder->bShowPrimitives. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 4806–4809

```
4808 Возвращает SkeletonTreeBuilder->bShowPrimitives ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1075631"></a>

## FPhysicsAssetEditor::HandleGetFilterLabel

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4811 · function

```
void FPhysicsAssetEditor::HandleGetFilterLabel(TArray<FText> & InOutItems) const
```

AST · строки 4811–4827

```
4813 Если (SkeletonTreeBuilder->bShowBodies)
4815   Вызывает InOutItems.Add(LOCTEXT("BodiesFilterLabel", "Bodies"))
4818 Если (SkeletonTreeBuilder->bShowConstraints)
4820   Вызывает InOutItems.Add(LOCTEXT("ConstraintsFilterLabel", "Constraints"))
4823 Если (SkeletonTreeBuilder->bShowPrimitives)
4825   Вызывает InOutItems.Add(LOCTEXT("PrimitivesFilterLabel", "Primitives"))
```

<a id="sym-1075632"></a>

## FPhysicsAssetEditor::RefreshFilter

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4829 · function

```
void FPhysicsAssetEditor::RefreshFilter()
```

AST · строки 4829–4834

```
4831 Вызывает SkeletonTree->RefreshFilter()
4833 Вызывает HandleViewportSelectionChanged(SharedData->SelectedObjects->SelectedElements())
```

<a id="sym-1075633"></a>

## FPhysicsAssetEditor::HandleCreateNewConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4836 · function

```
void FPhysicsAssetEditor::HandleCreateNewConstraint(int32 BodyIndex0,int32 BodyIndex1)
```

AST · строки 4836–4842

```
4838 Если (BodyIndex0 != BodyIndex1)
4840   Вызывает SharedData->MakeNewConstraint(BodyIndex0, BodyIndex1)
```

<a id="sym-1075634"></a>

## FPhysicsAssetEditor::RecreatePhysicsState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4844 · function

```
void FPhysicsAssetEditor::RecreatePhysicsState()
```

AST · строки 4844–4853

```
4847 Вызывает SharedData->PhysicsAsset->InvalidateAllPhysicsMeshes()
4848 Вызывает SharedData->EditorSkelComp->RecreatePhysicsState()
4849 Вызывает SharedData->EditorSkelComp->RecreateClothingActors()
4852 Вызывает SharedData->EnableSimulation(false)
```

<a id="sym-1075635"></a>

## FPhysicsAssetEditor::MakeScaleWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4855 · function

```
TSharedRef<SWidget> FPhysicsAssetEditor::MakeScaleWidget(const float MinValue,const float MaxValue,TValueAccessor ValueAccessorFunction,const FName WidgetInteractionText)
```

AST · строки 4855–4880

```
4857 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinSliderValue(MinValue) .MaxSliderValue(MaxValue) .Value_Lambda([ValueAccessorFunction]() { return ValueAccessorFunction(); }) .OnValueChanged_Lambda([ValueAccessorFunction](float InValue) { ValueAccessorFunction() = InValue; }) .OnValueCommitted_Lambda([this, ValueAccessorFunction, WidgetInteractionText](float InValue, ETextCommit::Type InCommitType) { ValueAccessorFunction() = InValue; SharedData->EditorOptions->SaveConfig(); ViewportCommandList->WidgetInteraction(WidgetInteractionText); }) ] ]
```

<a id="sym-1075636"></a>

## FPhysicsAssetEditor::MakeScaleWidget::__anon40537b392502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4870 · function

```
FPhysicsAssetEditor::MakeScaleWidget::__anon40537b392502()
```

Лямбда AST · строки 4870–4870

```
4870 Захват лямбды — [ValueAccessorFunction]
4870 Возвращает ValueAccessorFunction()
```

<a id="sym-1075637"></a>

## FPhysicsAssetEditor::MakeScaleWidget::__anon40537b392602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4871 · function

```
FPhysicsAssetEditor::MakeScaleWidget::__anon40537b392602(float InValue)
```

Лямбда AST · строки 4871–4871

```
4871 Захват лямбды — [ValueAccessorFunction]
4871 Записывает в ValueAccessorFunction() значение InValue
```

<a id="sym-1075638"></a>

## FPhysicsAssetEditor::MakeScaleWidget::__anon40537b392702

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4873 · function

```
FPhysicsAssetEditor::MakeScaleWidget::__anon40537b392702(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 4873–4877

```
4872 Захват лямбды — [this, ValueAccessorFunction, WidgetInteractionText]
4874 Записывает в ValueAccessorFunction() значение InValue
4875 Вызывает SharedData->EditorOptions->SaveConfig()
4876 Вызывает ViewportCommandList->WidgetInteraction(WidgetInteractionText)
```

<a id="sym-1075639"></a>

## FPhysicsAssetEditor::MakeConstraintScaleWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4882 · function

```
TSharedRef<SWidget> FPhysicsAssetEditor::MakeConstraintScaleWidget()
```

AST · строки 4882–4885

```
4884 Возвращает MakeScaleWidget(0.0f, 4.0f, [this]() -> float& { return SharedData->EditorOptions->ConstraintDrawSize; }, TEXT("ConstraintScaleWidget"))
```

<a id="sym-1075640"></a>

## FPhysicsAssetEditor::MakeConstraintScaleWidget::__anon40537b392802

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4884 · function

```
float & FPhysicsAssetEditor::MakeConstraintScaleWidget::__anon40537b392802()
```

Лямбда AST · строки 4884–4884

```
4884 Захват лямбды — [this]
4884 Возвращает SharedData->EditorOptions->ConstraintDrawSize
```

<a id="sym-1075641"></a>

## FPhysicsAssetEditor::MakeCoMMarkerScaleWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4887 · function

```
TSharedRef<SWidget> FPhysicsAssetEditor::MakeCoMMarkerScaleWidget()
```

AST · строки 4887–4890

```
4889 Возвращает MakeScaleWidget(0.0f, 4.0f, [this]() -> float& { return SharedData->EditorOptions->COMRenderSize; }, TEXT("CoMMarkerScaleWidget"))
```

<a id="sym-1075642"></a>

## FPhysicsAssetEditor::MakeCoMMarkerScaleWidget::__anon40537b392902

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4889 · function

```
float & FPhysicsAssetEditor::MakeCoMMarkerScaleWidget::__anon40537b392902()
```

Лямбда AST · строки 4889–4889

```
4889 Захват лямбды — [this]
4889 Возвращает SharedData->EditorOptions->COMRenderSize
```

<a id="sym-1075643"></a>

## FPhysicsAssetEditor::MakeCollisionOpacityWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4892 · function

```
TSharedRef<SWidget> FPhysicsAssetEditor::MakeCollisionOpacityWidget()
```

AST · строки 4892–4919

```
4894 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .Value_Lambda([this]() { return SharedData->EditorOptions->CollisionOpacity; }) .OnValueChanged_Lambda([this](float InValue) { SharedData->EditorOptions->CollisionOpacity = InValue; }) .OnValueCommitted_Lambda([this](float InValue, ETextCommit::Type InCommitType) { SharedData->EditorOptions->CollisionOpacity = InValue; SharedData->EditorOptions->SaveConfig(); ViewportCommandList->WidgetInteraction(TEXT("CollisionOpacityWidget")); }) ] ]
```

<a id="sym-1075644"></a>

## FPhysicsAssetEditor::MakeCollisionOpacityWidget::__anon40537b392a02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4909 · function

```
FPhysicsAssetEditor::MakeCollisionOpacityWidget::__anon40537b392a02()
```

Лямбда AST · строки 4909–4909

```
4909 Захват лямбды — [this]
4909 Возвращает SharedData->EditorOptions->CollisionOpacity
```

<a id="sym-1075645"></a>

## FPhysicsAssetEditor::MakeCollisionOpacityWidget::__anon40537b392b02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4910 · function

```
FPhysicsAssetEditor::MakeCollisionOpacityWidget::__anon40537b392b02(float InValue)
```

Лямбда AST · строки 4910–4910

```
4910 Захват лямбды — [this]
4910 Записывает в SharedData->EditorOptions->CollisionOpacity значение InValue
```

<a id="sym-1075646"></a>

## FPhysicsAssetEditor::MakeCollisionOpacityWidget::__anon40537b392c02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4912 · function

```
FPhysicsAssetEditor::MakeCollisionOpacityWidget::__anon40537b392c02(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 4912–4916

```
4911 Захват лямбды — [this]
4913 Записывает в SharedData->EditorOptions->CollisionOpacity значение InValue
4914 Вызывает SharedData->EditorOptions->SaveConfig()
4915 Вызывает ViewportCommandList->WidgetInteraction(TEXT("CollisionOpacityWidget"))
```

<a id="sym-1075647"></a>

## FPhysicsAssetEditor::GetSelectedBodyIndices

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4921 · function

```
TArray<int32> FPhysicsAssetEditor::GetSelectedBodyIndices() const
```

AST · строки 4921–4928

```
4923 Объявляет — TArray<int32> Result;
4924 Объявляет — const FPhysicsAssetEditorSharedData::SelectionUniqueRange SelectionRange = SharedData->UniqueSelectionReferencingBodies();
4925 Вызывает Result.Reserve(SelectionRange.Num())
4926 Вызывает Algo::Transform(SelectionRange, Result, [](const FPhysicsAssetEditorSharedData::FSelection& Selection) { return Selection.Index; })
4927 Возвращает Result
```

<a id="sym-1075648"></a>

## FPhysicsAssetEditor::GetSelectedBodyIndices::__anon40537b392d02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4926 · function

```
FPhysicsAssetEditor::GetSelectedBodyIndices::__anon40537b392d02(const FPhysicsAssetEditorSharedData::FSelection& Selection)
```

Лямбда AST · строки 4926–4926

```
4926 Захват лямбды — []
4926 Возвращает Selection.Index
```

<a id="sym-1075649"></a>

## FPhysicsAssetEditor::GetSelectedConstraintIndices

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4930 · function

```
TArray<int32> FPhysicsAssetEditor::GetSelectedConstraintIndices() const
```

AST · строки 4930–4937

```
4932 Объявляет — TArray<int32> Result;
4933 Объявляет — const FPhysicsAssetEditorSharedData::SelectionFilterRange SelectionRange = SharedData->SelectedConstraints();
4934 Вызывает Result.Reserve(SelectionRange.Num())
4935 Вызывает Algo::Transform(SelectionRange, Result, [](const FPhysicsAssetEditorSharedData::FSelection& Selection) { return Selection.Index; })
4936 Возвращает Result
```

<a id="sym-1075650"></a>

## FPhysicsAssetEditor::GetSelectedConstraintIndices::__anon40537b392e02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4935 · function

```
FPhysicsAssetEditor::GetSelectedConstraintIndices::__anon40537b392e02(const FPhysicsAssetEditorSharedData::FSelection& Selection)
```

Лямбда AST · строки 4935–4935

```
4935 Захват лямбды — []
4935 Возвращает Selection.Index
```

<a id="sym-1075651"></a>

## PhysicsAssetEditorSelectionPrivate::SelectionTypeToShapeType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4943 · function

```
EAggCollisionShape::Type PhysicsAssetEditorSelectionPrivate::SelectionTypeToShapeType(const EPhysicsAssetEditorSelection InType)
```

AST · строки 4943–4956

```
4945 Выбор ветви — switch (InType)
4947   Ветка EPhysicsAssetEditorSelection::PrimitiveSphere
4947     Возвращает EAggCollisionShape::Sphere
4948   Ветка EPhysicsAssetEditorSelection::PrimitiveBox
4948     Возвращает EAggCollisionShape::Box
4949   Ветка EPhysicsAssetEditorSelection::PrimitiveCapsule
4949     Возвращает EAggCollisionShape::Sphyl
4950   Ветка EPhysicsAssetEditorSelection::PrimitiveConvex
4950     Возвращает EAggCollisionShape::Convex
4951   Ветка EPhysicsAssetEditorSelection::PrimitiveTaperedCapsule
4951     Возвращает EAggCollisionShape::TaperedCapsule
4952   Ветка EPhysicsAssetEditorSelection::PrimitiveLevelSet
4952     Возвращает EAggCollisionShape::LevelSet
4953   Ветка EPhysicsAssetEditorSelection::PrimitiveSkinnedLevelSet
4953     Возвращает EAggCollisionShape::SkinnedLevelSet
4954   Ветка default
4954     Возвращает EAggCollisionShape::Unknown
```

<a id="sym-1075652"></a>

## PhysicsAssetEditorSelectionPrivate::SelectionTypeIncludesShape

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4959 · function

```
bool PhysicsAssetEditorSelectionPrivate::SelectionTypeIncludesShape(const int32 InSelectionFlags,const EAggCollisionShape::Type InShapeType)
```

AST · строки 4959–4972

```
4961 Выбор ветви — switch (InShapeType)
4963   Ветка EAggCollisionShape::Sphere
4963     Возвращает (InSelectionFlags & UnderlyingType(EPhysicsAssetEditorSelection::PrimitiveSphere)) != 0
4964   Ветка EAggCollisionShape::Box
4964     Возвращает (InSelectionFlags & UnderlyingType(EPhysicsAssetEditorSelection::PrimitiveBox)) != 0
4965   Ветка EAggCollisionShape::Sphyl
4965     Возвращает (InSelectionFlags & UnderlyingType(EPhysicsAssetEditorSelection::PrimitiveCapsule)) != 0
4966   Ветка EAggCollisionShape::Convex
4966     Возвращает (InSelectionFlags & UnderlyingType(EPhysicsAssetEditorSelection::PrimitiveConvex)) != 0
4967   Ветка EAggCollisionShape::TaperedCapsule
4967     Возвращает (InSelectionFlags & UnderlyingType(EPhysicsAssetEditorSelection::PrimitiveTaperedCapsule)) != 0
4968   Ветка EAggCollisionShape::LevelSet
4968     Возвращает (InSelectionFlags & UnderlyingType(EPhysicsAssetEditorSelection::PrimitiveLevelSet)) != 0
4969   Ветка EAggCollisionShape::SkinnedLevelSet
4969     Возвращает (InSelectionFlags & UnderlyingType(EPhysicsAssetEditorSelection::PrimitiveSkinnedLevelSet)) != 0
4970   Ветка default
4970     Возвращает false
```

<a id="sym-1075653"></a>

## FPhysicsAssetEditor::ModifySelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 4975 · function

```
void FPhysicsAssetEditor::ModifySelection(EPhysicsAssetEditorSelection ElementType,const TArray<int32> & Indices,bool bAddToSelection)
```

AST · строки 4975–5120

```
4978 Если (Indices.Num() == 0)
4980   Завершает вызов без значения
4983 Объявляет — FScopedBulkSelection BulkSelection(SharedData);
4985 Если (ElementType == EPhysicsAssetEditorSelection::Body)
4987   Вызывает SharedData->SetSelectedBodiesAllPrimitive(Indices, bAddToSelection)
4989 Иначе
4989   Если (ElementType == EPhysicsAssetEditorSelection::Constraint)
4991     Вызывает SharedData->ModifySelectedConstraints(Indices, bAddToSelection)
4993   Иначе
4993     Если (ElementType == EPhysicsAssetEditorSelection::CenterOfMass)
4995       Объявляет — TArray<FPhysicsAssetEditorSelectedElement> CoMSelections;
4996       Вызывает CoMSelections.Reserve(Indices.Num())
4997       Перебор — for (const int32 BodyIndex : Indices)
4999         Вызывает CoMSelections.Add(MakeCoMSelection(BodyIndex))
5001       Вызывает SharedData->ModifySelectedCoMs(CoMSelections, bAddToSelection)
5003     Иначе
5003       Если (ElementType == EPhysicsAssetEditorSelection::Bone)
5005         Объявляет — USkeletalMesh* PreviewMesh = GetPersonaToolkit()->GetPreviewScene()->GetPreviewMesh();
5006         Если (!PreviewMesh)
5008           Завершает вызов без значения
5011         Объявляет — const FReferenceSkeleton& RefSkeleton = PreviewMesh->GetRefSkeleton();
5012         Объявляет — TArray<FName> BoneNames;
5013         Вызывает BoneNames.Reserve(Indices.Num())
5014         Перебор — for (const int32 BoneIndex : Indices)
5016           Если (RefSkeleton.IsValidIndex(BoneIndex))
5018             Вызывает BoneNames.Add(RefSkeleton.GetBoneName(BoneIndex))
5022         Если (BoneNames.Num() > 0)
5024           Если (bAddToSelection)
5027             Объявляет — UDebugSkelMeshComponent* MeshComp = GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent();
5028             Если (MeshComp)
5030               Перебор — for (const int32 ExistingBoneIdx : MeshComp->BonesOfInterest)
5032                 Если (RefSkeleton.IsValidIndex(ExistingBoneIdx))
5034                   Объявляет — FName ExistingName = RefSkeleton.GetBoneName(ExistingBoneIdx);
5035                   Вызывает BoneNames.AddUnique(ExistingName)
5039             Вызывает GetPersonaToolkit()->GetPreviewScene()->SetSelectedBones(BoneNames, ESelectInfo::Direct)
5041           Иначе
5044             Объявляет — UDebugSkelMeshComponent* MeshComp = GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent();
5045             Если (MeshComp)
5047               Объявляет — TSet<int32> BoneIndicesToRemove(Indices);
5048               Объявляет — TArray<FName> RemainingBones;
5049               Перебор — for (const int32 ExistingBoneIdx : MeshComp->BonesOfInterest)
5051                 Если (!BoneIndicesToRemove.Contains(ExistingBoneIdx) && RefSkeleton.IsValidIndex(ExistingBoneIdx))
5053                   Вызывает RemainingBones.Add(RefSkeleton.GetBoneName(ExistingBoneIdx))
5056               Если (RemainingBones.Num() > 0)
5058                 Вызывает GetPersonaToolkit()->GetPreviewScene()->SetSelectedBones(RemainingBones, ESelectInfo::Direct)
5060               Иначе
5062                 Вызывает GetPersonaToolkit()->GetPreviewScene()->ClearSelectedBone()
5068       Иначе
5068         Если ((ElementType == EPhysicsAssetEditorSelection::Primitive) || (ElementType == EPhysicsAssetEditorSelection::AllPrimitive))
5071           Вызывает SharedData->SetSelectedBodiesAllPrimitive(Indices, bAddToSelection)
5073         Иначе
5073           Если (UnderlyingType(ElementType) & UnderlyingType(EPhysicsAssetEditorSelection::AllPrimitive))
5076             Объявляет — const int32 SelectionFlags = UnderlyingType(ElementType);
5077             Объявляет — UPhysicsAsset* PhysicsAsset = SharedData->PhysicsAsset;
5078             Объявляет — TArray<FPhysicsAssetEditorSelectedElement> PrimSelections;
5080             Перебор — for (const int32 BodyIndex : Indices)
5082               Если (!PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodyIndex))
5084                 Переходит к следующей итерации — continue;
5087               Объявляет — UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex];
5088               Если (!BodySetup)
5090                 Переходит к следующей итерации — continue;
5093               Объявляет — auto AddPrimitivesOfType = [&PrimSelections, SelectionFlags, BodyIndex](const auto& ShapeElems) { for (int32 PrimIdx = 0; PrimIdx < ShapeElems.Num(); ++PrimIdx) { if (PhysicsAssetEditorSelectionPrivate::SelectionTypeIncludesShape(SelectionFlags, ShapeElems[PrimIdx].GetShapeType())) { PrimSelections.Add(MakePrimitiveSelection(BodyIndex, ShapeElems[PrimIdx].GetShapeType(), PrimIdx)); } } };
5104               Объявляет — const FKAggregateGeom& AggGeom = BodySetup->AggGeom;
5106               Вызывает AddPrimitivesOfType(AggGeom.SphereElems)
5107               Вызывает AddPrimitivesOfType(AggGeom.BoxElems)
5108               Вызывает AddPrimitivesOfType(AggGeom.SphylElems)
5109               Вызывает AddPrimitivesOfType(AggGeom.ConvexElems)
5110               Вызывает AddPrimitivesOfType(AggGeom.TaperedCapsuleElems)
5111               Вызывает AddPrimitivesOfType(AggGeom.LevelSetElems)
5112               Вызывает AddPrimitivesOfType(AggGeom.SkinnedLevelSetElems)
5115             Если (PrimSelections.Num() > 0)
5117               Вызывает SharedData->ModifySelectedPrimitives(PrimSelections, bAddToSelection)
```

<a id="sym-1075654"></a>

## FPhysicsAssetEditor::ModifySelection::__anon40537b392f02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 5094 · function

```
FPhysicsAssetEditor::ModifySelection::__anon40537b392f02(const auto& ShapeElems)
```

Лямбда AST · строки 5094–5102

```
5093 Захват лямбды — [&PrimSelections, SelectionFlags, BodyIndex]
5095 Цикл — for (int32 PrimIdx = 0; PrimIdx < ShapeElems.Num(); ++PrimIdx)
5097   Если (PhysicsAssetEditorSelectionPrivate::SelectionTypeIncludesShape(SelectionFlags, ShapeElems[PrimIdx].GetShapeType()))
5099     Вызывает PrimSelections.Add(MakePrimitiveSelection(BodyIndex, ShapeElems[PrimIdx].GetShapeType(), PrimIdx))
```

<a id="sym-1075655"></a>

## FPhysicsAssetEditor::ClearSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.cpp, строка 5122 · function

```
void FPhysicsAssetEditor::ClearSelection()
```

AST · строки 5122–5126

```
5124 Вызывает SharedData->ClearSelected()
5125 Вызывает GetPersonaToolkit()->GetPreviewScene()->ClearSelectedBone()
```

<a id="sym-1075656"></a>

## FPhysicsAssetEditor::RegisterTabSpawners

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 66 · prototype

```
void FPhysicsAssetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075379)

<a id="sym-1075657"></a>

## FPhysicsAssetEditor::~FPhysicsAssetEditor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 69 · prototype

```
FPhysicsAssetEditor::~FPhysicsAssetEditor()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075380)

Комментарий исходника

```
Destructor
```

<a id="sym-1075658"></a>

## FPhysicsAssetEditor::InitPhysicsAssetEditor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 72 · prototype

```
void FPhysicsAssetEditor::InitPhysicsAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UPhysicsAsset * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075383)

Комментарий исходника

```
Edits the specified PhysicsAsset object
```

<a id="sym-1075659"></a>

## FPhysicsAssetEditor::GetSharedData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 75 · prototype

```
TSharedPtr<FPhysicsAssetEditorSharedData> FPhysicsAssetEditor::GetSharedData() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075385)

Комментарий исходника

```
Shared data accessor
```

<a id="sym-1075660"></a>

## FPhysicsAssetEditor::HandleViewportSelectionChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 78 · prototype

```
void FPhysicsAssetEditor::HandleViewportSelectionChanged(const TArray<FPhysicsAssetEditorSelectedElement> & InSelectedElements)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075389)

Комментарий исходника

```
Handles a group selection change... assigns the proper object to the properties widget and the hierarchy tree view
```

<a id="sym-1075661"></a>

## FPhysicsAssetEditor::RefreshHierarchyTree

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 81 · prototype

```
void FPhysicsAssetEditor::RefreshHierarchyTree()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075391)

Комментарий исходника

```
Repopulates the hierarchy tree view
```

<a id="sym-1075662"></a>

## FPhysicsAssetEditor::RefreshPreviewViewport

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 84 · prototype

```
void FPhysicsAssetEditor::RefreshPreviewViewport()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075392)

Комментарий исходника

```
Refreshes the preview viewport
```

<a id="sym-1075663"></a>

## FPhysicsAssetEditor::BuildMenuWidgetBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 87 · prototype

```
void FPhysicsAssetEditor::BuildMenuWidgetBody(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075435)

Комментарий исходника

```
Methods for building the various context menus
```

<a id="sym-1075664"></a>

## FPhysicsAssetEditor::BuildMenuWidgetPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 88 · prototype

```
void FPhysicsAssetEditor::BuildMenuWidgetPrimitives(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075439)

<a id="sym-1075665"></a>

## FPhysicsAssetEditor::BuildMenuWidgetConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 89 · prototype

```
void FPhysicsAssetEditor::BuildMenuWidgetConstraint(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075440)

<a id="sym-1075666"></a>

## FPhysicsAssetEditor::BuildMenuWidgetSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 90 · prototype

```
void FPhysicsAssetEditor::BuildMenuWidgetSelection(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075444)

<a id="sym-1075667"></a>

## FPhysicsAssetEditor::BuildMenuWidgetNewConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 91 · prototype

```
void FPhysicsAssetEditor::BuildMenuWidgetNewConstraint(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075445)

<a id="sym-1075668"></a>

## FPhysicsAssetEditor::BuildMenuWidgetNewConstraintForBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 92 · prototype

```
TSharedRef<ISkeletonTree> FPhysicsAssetEditor::BuildMenuWidgetNewConstraintForBody(FMenuBuilder & InMenuBuilder,int32 InSourceBodyIndex,SGraphEditor::FActionMenuClosed InOnActionMenuClosed=SGraphEditor::FActionMenuClosed ())
```

[Разбор связанной реализации](symbols-1076.md#sym-1075446)

<a id="sym-1075669"></a>

## FPhysicsAssetEditor::BuildMenuWidgetBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 93 · prototype

```
void FPhysicsAssetEditor::BuildMenuWidgetBone(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075448)

<a id="sym-1075670"></a>

## FPhysicsAssetEditor::BuildStaticMeshAssetPicker

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 94 · prototype

```
TSharedRef<SWidget> FPhysicsAssetEditor::BuildStaticMeshAssetPicker()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075566)

<a id="sym-1075671"></a>

## FPhysicsAssetEditor::AddAdvancedMenuWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 95 · prototype

```
void FPhysicsAssetEditor::AddAdvancedMenuWidget(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075433)

<a id="sym-1075672"></a>

## FPhysicsAssetEditor::GetToolkitFName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 98 · prototype

```
FName FPhysicsAssetEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075393)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1075673"></a>

## FPhysicsAssetEditor::GetBaseToolkitName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 99 · prototype

```
FText FPhysicsAssetEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075394)

<a id="sym-1075674"></a>

## FPhysicsAssetEditor::GetWorldCentricTabPrefix

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 100 · prototype

```
FString FPhysicsAssetEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075395)

<a id="sym-1075675"></a>

## FPhysicsAssetEditor::GetWorldCentricTabColorScale

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 101 · prototype

```
FLinearColor FPhysicsAssetEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075396)

<a id="sym-1075676"></a>

## FPhysicsAssetEditor::InitToolMenuContext

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 102 · prototype

```
void FPhysicsAssetEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075397)

<a id="sym-1075677"></a>

## FPhysicsAssetEditor::GetDocumentationLink

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 105 · function

```
FString FPhysicsAssetEditor::GetDocumentationLink() const
```

AST · строки 105–108

```
107 Возвращает FString(TEXT("Engine/Physics/PhysicsAssetEditor"))
```

<a id="sym-1075678"></a>

## FPhysicsAssetEditor::GetSelectedBodyIndices

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 111 · prototype

```
TArray<int32> FPhysicsAssetEditor::GetSelectedBodyIndices() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075647)

Комментарий исходника

```
IPhysicsAssetEditor interface
```

<a id="sym-1075679"></a>

## FPhysicsAssetEditor::GetSelectedConstraintIndices

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 112 · prototype

```
TArray<int32> FPhysicsAssetEditor::GetSelectedConstraintIndices() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075649)

<a id="sym-1075680"></a>

## FPhysicsAssetEditor::ModifySelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 114 · prototype

```
void FPhysicsAssetEditor::ModifySelection(EPhysicsAssetEditorSelection ElementType,const TArray<int32> & Indices,bool bAddToSelection)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075653)

<a id="sym-1075681"></a>

## FPhysicsAssetEditor::ClearSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 115 · prototype

```
void FPhysicsAssetEditor::ClearSelection()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075655)

<a id="sym-1075682"></a>

## FPhysicsAssetEditor::GetPersonaToolkit

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 118 · function

```
TSharedRef<IPersonaToolkit> FPhysicsAssetEditor::GetPersonaToolkit() const
```

Возвращает результат PersonaToolkit.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает PersonaToolkit.ToSharedRef()
```

<a id="sym-1075683"></a>

## FPhysicsAssetEditor::OnClose

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 119 · prototype

```
void FPhysicsAssetEditor::OnClose()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075398)

<a id="sym-1075684"></a>

## FPhysicsAssetEditor::AddViewportOverlayWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 122 · prototype

```
void FPhysicsAssetEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075387)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1075685"></a>

## FPhysicsAssetEditor::RemoveViewportOverlayWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 123 · prototype

```
void FPhysicsAssetEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075388)

<a id="sym-1075686"></a>

## FPhysicsAssetEditor::HandleViewportCreated

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 126 · prototype

```
void FPhysicsAssetEditor::HandleViewportCreated(const TSharedRef<class IPersonaViewport> & InViewport)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075386)

Комментарий исходника

```
Store the viewport reference for overlay widget forwarding.
```

<a id="sym-1075687"></a>

## FPhysicsAssetEditor::AddReferencedObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 129 · prototype

```
void FPhysicsAssetEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075399)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1075688"></a>

## FPhysicsAssetEditor::GetReferencerName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 130 · function

```
FString FPhysicsAssetEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPhysicsAssetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает TEXT("FPhysicsAssetEditor")
```

<a id="sym-1075689"></a>

## FPhysicsAssetEditor::Tick

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 136 · prototype

```
void FPhysicsAssetEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075592)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-1075690"></a>

## FPhysicsAssetEditor::GetTickableTickType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 137 · function

```
ETickableTickType FPhysicsAssetEditor::GetTickableTickType() const
```

AST · строки 137–137

```
137 Возвращает ETickableTickType::Always
```

<a id="sym-1075691"></a>

## FPhysicsAssetEditor::GetStatId

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 138 · prototype

```
TStatId FPhysicsAssetEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075593)

<a id="sym-1075692"></a>

## FPhysicsAssetEditor::HandleDetailsCreated

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 141 · prototype

```
void FPhysicsAssetEditor::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075594)

<a id="sym-1075693"></a>

## FPhysicsAssetEditor::HandlePhysicsAssetGraphCreated

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 143 · prototype

```
void FPhysicsAssetEditor::HandlePhysicsAssetGraphCreated(const TSharedRef<SPhysicsAssetGraph> & InPhysicsAssetGraph)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075596)

<a id="sym-1075694"></a>

## FPhysicsAssetEditor::HandleGraphObjectsSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 145 · prototype

```
void FPhysicsAssetEditor::HandleGraphObjectsSelected(const TArrayView<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075597)

<a id="sym-1075695"></a>

## FPhysicsAssetEditor::HandleSelectionChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 147 · prototype

```
void FPhysicsAssetEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075601)

<a id="sym-1075696"></a>

## FPhysicsAssetEditor::HandleCreateNewConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 149 · prototype

```
void FPhysicsAssetEditor::HandleCreateNewConstraint(int32 BodyIndex0,int32 BodyIndex1)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075633)

<a id="sym-1075697"></a>

## FPhysicsAssetEditor::GetSkeletonTree

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 151 · function

```
TSharedPtr<ISkeletonTree> FPhysicsAssetEditor::GetSkeletonTree() const
```

Возвращает результат SkeletonTree.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает SkeletonTree.ToSharedRef()
```

<a id="sym-1075698"></a>

## FPhysicsAssetEditor::CreateBodiesAndConstraintsForSelectedBones

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 153 · prototype

```
void FPhysicsAssetEditor::CreateBodiesAndConstraintsForSelectedBones(const EPhysAssetFitGeomType InGeomType,const bool bInShouldCreateConstraints)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075466)

<a id="sym-1075699"></a>

## FPhysicsAssetEditor::CreateBodiesAndConstraintsForSelectedBones

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 154 · prototype

```
void FPhysicsAssetEditor::CreateBodiesAndConstraintsForSelectedBones(const FPhysAssetCreateParams & InBodyData)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075468)

<a id="sym-1075700"></a>

## FPhysicsAssetEditor::ResetBoneCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 157 · prototype

```
void FPhysicsAssetEditor::ResetBoneCollision()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075467)

Комментарий исходника

```
Reset bone collision for selected or regenerate all bodies if no bodies are selected
```

<a id="sym-1075701"></a>

## FPhysicsAssetEditor::IsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 160 · prototype

```
bool FPhysicsAssetEditor::IsNotSimulation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075455)

Комментарий исходника

```
Check whether we are out of simulation mode
```

<a id="sym-1075702"></a>

## FPhysicsAssetEditor::GetViewportCommandList

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 163 · function

```
TSharedPtr<FUICommandList_Pinnable> FPhysicsAssetEditor::GetViewportCommandList() const
```

AST · строки 163–163

```
163 Возвращает ViewportCommandList
```

<a id="sym-1075703"></a>

## FPhysicsAssetEditor::MakeConstraintScaleWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 166 · prototype

```
TSharedRef<SWidget> FPhysicsAssetEditor::MakeConstraintScaleWidget()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075639)

Комментарий исходника

```
Make the constraint scale widget
```

<a id="sym-1075704"></a>

## FPhysicsAssetEditor::MakeCoMMarkerScaleWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 169 · prototype

```
TSharedRef<SWidget> FPhysicsAssetEditor::MakeCoMMarkerScaleWidget()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075641)

Комментарий исходника

```
Make the Center of Mass marker scale widget
```

<a id="sym-1075705"></a>

## FPhysicsAssetEditor::MakeCollisionOpacityWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 172 · prototype

```
TSharedRef<SWidget> FPhysicsAssetEditor::MakeCollisionOpacityWidget()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075643)

Комментарий исходника

```
Make the collision opacity widget
```

<a id="sym-1075706"></a>

## FPhysicsAssetEditor::PostUndo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 187 · prototype

```
void FPhysicsAssetEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075400)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1075707"></a>

## FPhysicsAssetEditor::PostRedo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 188 · prototype

```
void FPhysicsAssetEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075401)

<a id="sym-1075708"></a>

## FPhysicsAssetEditor::OnAssetReimport

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 192 · prototype

```
void FPhysicsAssetEditor::OnAssetReimport(UObject * Object)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075402)

Комментарий исходника

```
Called when an asset has just been imported
```

<a id="sym-1075709"></a>

## FPhysicsAssetEditor::ExtendMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 195 · prototype

```
void FPhysicsAssetEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075415)

Комментарий исходника

```
Builds the menu for the PhysicsAsset editor
```

<a id="sym-1075710"></a>

## FPhysicsAssetEditor::ExtendToolbar

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 198 · prototype

```
void FPhysicsAssetEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075407)

Комментарий исходника

```
Builds the toolbar widget for the PhysicsAsset editor
```

<a id="sym-1075711"></a>

## FPhysicsAssetEditor::ExtendViewportMenus

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 201 · prototype

```
void FPhysicsAssetEditor::ExtendViewportMenus()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075416)

Комментарий исходника

```
Extends the viewport menus for the PhysicsAsset editor
```

<a id="sym-1075712"></a>

## FPhysicsAssetEditor::BindCommands

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 204 · prototype

```
void FPhysicsAssetEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075425)

Комментарий исходника

```
Binds our UI commands to delegates
```

<a id="sym-1075713"></a>

## FPhysicsAssetEditor::OnAssetSelectedFromStaticMeshAssetPicker

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 206 · prototype

```
void FPhysicsAssetEditor::OnAssetSelectedFromStaticMeshAssetPicker(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075567)

<a id="sym-1075714"></a>

## FPhysicsAssetEditor::BuildPhysicalMaterialAssetPicker

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 208 · prototype

```
TSharedRef<SWidget> FPhysicsAssetEditor::BuildPhysicalMaterialAssetPicker(bool bForAllBodies)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075568)

<a id="sym-1075715"></a>

## FPhysicsAssetEditor::OnAssetSelectedFromPhysicalMaterialAssetPicker

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 210 · prototype

```
void FPhysicsAssetEditor::OnAssetSelectedFromPhysicalMaterialAssetPicker(const FAssetData & AssetData,bool bForAllBodies)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075569)

<a id="sym-1075716"></a>

## FPhysicsAssetEditor::OnFinishedChangingProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 213 · prototype

```
void FPhysicsAssetEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075403)

Комментарий исходника

```
Call back for when bone/body properties are changed
```

<a id="sym-1075717"></a>

## FPhysicsAssetEditor::ShouldFilterAssetBasedOnSkeleton

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 216 · prototype

```
bool FPhysicsAssetEditor::ShouldFilterAssetBasedOnSkeleton(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075449)

Комментарий исходника

```
Helper function for SContentReference which tells it whether a particular asset is valid for the current skeleton
```

<a id="sym-1075718"></a>

## FPhysicsAssetEditor::SnapConstraintToBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 219 · prototype

```
void FPhysicsAssetEditor::SnapConstraintToBone(const FPhysicsAssetEditorSharedData::FSelection * Constraint)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075450)

Комментарий исходника

```
Constraint editing helper methods
```

<a id="sym-1075719"></a>

## FPhysicsAssetEditor::CreateOrConvertConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 221 · prototype

```
void FPhysicsAssetEditor::CreateOrConvertConstraint(EPhysicsAssetEditorConstraintType ConstraintType)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075451)

<a id="sym-1075720"></a>

## FPhysicsAssetEditor::AddNewPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 224 · prototype

```
void FPhysicsAssetEditor::AddNewPrimitive(EAggCollisionShape::Type PrimitiveType,bool bCopySelected=false)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075452)

Комментарий исходника

```
Collision editing helper methods
```

<a id="sym-1075721"></a>

## FPhysicsAssetEditor::SetBodiesBelowSelectedPhysicsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 225 · prototype

```
void FPhysicsAssetEditor::SetBodiesBelowSelectedPhysicsType(EPhysicsType InPhysicsType,bool bMarkAsDirty)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075453)

<a id="sym-1075722"></a>

## FPhysicsAssetEditor::SetBodiesBelowPhysicsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 226 · prototype

```
void FPhysicsAssetEditor::SetBodiesBelowPhysicsType(EPhysicsType InPhysicsType,const TArray<int32> & Indices,bool bMarkAsDirty)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075454)

<a id="sym-1075723"></a>

## FPhysicsAssetEditor::HasSelectedBodyAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 229 · prototype

```
bool FPhysicsAssetEditor::HasSelectedBodyAndIsNotSimulation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075456)

Комментарий исходника

```
Toolbar/menu command methods
```

<a id="sym-1075724"></a>

## FPhysicsAssetEditor::HasOneSelectedBodyAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 230 · prototype

```
bool FPhysicsAssetEditor::HasOneSelectedBodyAndIsNotSimulation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075457)

<a id="sym-1075725"></a>

## FPhysicsAssetEditor::HasMoreThanOneSelectedBodyAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 231 · prototype

```
bool FPhysicsAssetEditor::HasMoreThanOneSelectedBodyAndIsNotSimulation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075458)

<a id="sym-1075726"></a>

## FPhysicsAssetEditor::HasSelectedBodyOrConstraintAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 232 · prototype

```
bool FPhysicsAssetEditor::HasSelectedBodyOrConstraintAndIsNotSimulation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075459)

<a id="sym-1075727"></a>

## FPhysicsAssetEditor::CanEditConstraintProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 233 · prototype

```
bool FPhysicsAssetEditor::CanEditConstraintProperties() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075460)

<a id="sym-1075728"></a>

## FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 234 · prototype

```
bool FPhysicsAssetEditor::HasSelectedConstraintAndIsNotSimulation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075461)

<a id="sym-1075729"></a>

## FPhysicsAssetEditor::OnChangeDefaultMesh

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 235 · prototype

```
void FPhysicsAssetEditor::OnChangeDefaultMesh(USkeletalMesh * OldPreviewMesh,USkeletalMesh * NewPreviewMesh)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075465)

<a id="sym-1075730"></a>

## FPhysicsAssetEditor::OnCopyBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 236 · prototype

```
void FPhysicsAssetEditor::OnCopyBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075470)

<a id="sym-1075731"></a>

## FPhysicsAssetEditor::IsCopyBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 237 · prototype

```
bool FPhysicsAssetEditor::IsCopyBodies() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075471)

<a id="sym-1075732"></a>

## FPhysicsAssetEditor::CanCopyBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 238 · prototype

```
bool FPhysicsAssetEditor::CanCopyBodies() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075472)

<a id="sym-1075733"></a>

## FPhysicsAssetEditor::OnPasteBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 239 · prototype

```
void FPhysicsAssetEditor::OnPasteBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075473)

<a id="sym-1075734"></a>

## FPhysicsAssetEditor::CanPasteBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 240 · prototype

```
bool FPhysicsAssetEditor::CanPasteBodies() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075474)

<a id="sym-1075735"></a>

## FPhysicsAssetEditor::OnCopyShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 241 · prototype

```
void FPhysicsAssetEditor::OnCopyShapes()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075475)

<a id="sym-1075736"></a>

## FPhysicsAssetEditor::CanCopyShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 242 · prototype

```
bool FPhysicsAssetEditor::CanCopyShapes() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075476)

<a id="sym-1075737"></a>

## FPhysicsAssetEditor::OnPasteShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 243 · prototype

```
void FPhysicsAssetEditor::OnPasteShapes()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075477)

<a id="sym-1075738"></a>

## FPhysicsAssetEditor::CanPasteShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 244 · prototype

```
bool FPhysicsAssetEditor::CanPasteShapes() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075478)

<a id="sym-1075739"></a>

## FPhysicsAssetEditor::OnCopyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 245 · prototype

```
void FPhysicsAssetEditor::OnCopyProperties()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075479)

<a id="sym-1075740"></a>

## FPhysicsAssetEditor::IsCopyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 246 · prototype

```
bool FPhysicsAssetEditor::IsCopyProperties() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075483)

<a id="sym-1075741"></a>

## FPhysicsAssetEditor::CanCopyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 247 · prototype

```
bool FPhysicsAssetEditor::CanCopyProperties() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075481)

<a id="sym-1075742"></a>

## FPhysicsAssetEditor::OnPasteProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 248 · prototype

```
void FPhysicsAssetEditor::OnPasteProperties()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075480)

<a id="sym-1075743"></a>

## FPhysicsAssetEditor::CanPasteProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 249 · prototype

```
bool FPhysicsAssetEditor::CanPasteProperties() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075482)

<a id="sym-1075744"></a>

## FPhysicsAssetEditor::OnCopyBodyName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 250 · prototype

```
void FPhysicsAssetEditor::OnCopyBodyName()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075462)

<a id="sym-1075745"></a>

## FPhysicsAssetEditor::CanCopyBodyName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 251 · prototype

```
bool FPhysicsAssetEditor::CanCopyBodyName() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075463)

<a id="sym-1075746"></a>

## FPhysicsAssetEditor::IsSelectedEditMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 252 · prototype

```
bool FPhysicsAssetEditor::IsSelectedEditMode() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075464)

<a id="sym-1075747"></a>

## FPhysicsAssetEditor::OnRepeatLastSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 253 · prototype

```
void FPhysicsAssetEditor::OnRepeatLastSimulation()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075486)

<a id="sym-1075748"></a>

## FPhysicsAssetEditor::OnToggleSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 254 · prototype

```
void FPhysicsAssetEditor::OnToggleSimulation(bool bInSelected)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075487)

<a id="sym-1075749"></a>

## FPhysicsAssetEditor::OnToggleSimulationNoGravity

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 255 · prototype

```
void FPhysicsAssetEditor::OnToggleSimulationNoGravity()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075488)

<a id="sym-1075750"></a>

## FPhysicsAssetEditor::IsNoGravitySimulationEnabled

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 256 · prototype

```
bool FPhysicsAssetEditor::IsNoGravitySimulationEnabled() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075489)

<a id="sym-1075751"></a>

## FPhysicsAssetEditor::OnToggleSimulationFloorCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 257 · prototype

```
void FPhysicsAssetEditor::OnToggleSimulationFloorCollision()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075490)

<a id="sym-1075752"></a>

## FPhysicsAssetEditor::IsSimulationFloorCollisionEnabled

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 258 · prototype

```
bool FPhysicsAssetEditor::IsSimulationFloorCollisionEnabled() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075491)

<a id="sym-1075753"></a>

## FPhysicsAssetEditor::SetupSelectedSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 259 · prototype

```
void FPhysicsAssetEditor::SetupSelectedSimulation()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075494)

<a id="sym-1075754"></a>

## FPhysicsAssetEditor::IsFullSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 260 · prototype

```
bool FPhysicsAssetEditor::IsFullSimulation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075492)

<a id="sym-1075755"></a>

## FPhysicsAssetEditor::IsSelectedSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 261 · prototype

```
bool FPhysicsAssetEditor::IsSelectedSimulation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075493)

<a id="sym-1075756"></a>

## FPhysicsAssetEditor::IsToggleSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 262 · prototype

```
bool FPhysicsAssetEditor::IsToggleSimulation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075495)

<a id="sym-1075757"></a>

## FPhysicsAssetEditor::OnMeshRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 263 · prototype

```
void FPhysicsAssetEditor::OnMeshRenderingMode(EPhysicsAssetEditorMeshViewMode Mode,bool bSimulation)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075496)

<a id="sym-1075758"></a>

## FPhysicsAssetEditor::IsMeshRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 264 · prototype

```
bool FPhysicsAssetEditor::IsMeshRenderingMode(EPhysicsAssetEditorMeshViewMode Mode,bool bSimulation) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075497)

<a id="sym-1075759"></a>

## FPhysicsAssetEditor::OnCenterOfMassRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 265 · prototype

```
void FPhysicsAssetEditor::OnCenterOfMassRenderingMode(EPhysicsAssetEditorCenterOfMassViewMode Mode,bool bSimulation)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075498)

<a id="sym-1075760"></a>

## FPhysicsAssetEditor::IsCenterOfMassRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 266 · prototype

```
bool FPhysicsAssetEditor::IsCenterOfMassRenderingMode(EPhysicsAssetEditorCenterOfMassViewMode Mode,bool bSimulation) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075499)

<a id="sym-1075761"></a>

## FPhysicsAssetEditor::OnCollisionRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 267 · prototype

```
void FPhysicsAssetEditor::OnCollisionRenderingMode(EPhysicsAssetEditorCollisionViewMode Mode,bool bSimulation)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075500)

<a id="sym-1075762"></a>

## FPhysicsAssetEditor::IsCollisionRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 268 · prototype

```
bool FPhysicsAssetEditor::IsCollisionRenderingMode(EPhysicsAssetEditorCollisionViewMode Mode,bool bSimulation) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075501)

<a id="sym-1075763"></a>

## FPhysicsAssetEditor::OnConstraintRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 269 · prototype

```
void FPhysicsAssetEditor::OnConstraintRenderingMode(EPhysicsAssetEditorConstraintViewMode Mode,bool bSimulation)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075502)

<a id="sym-1075764"></a>

## FPhysicsAssetEditor::IsConstraintRenderingMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 270 · prototype

```
bool FPhysicsAssetEditor::IsConstraintRenderingMode(EPhysicsAssetEditorConstraintViewMode Mode,bool bSimulation) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075522)

<a id="sym-1075765"></a>

## FPhysicsAssetEditor::ToggleDrawConstraintsAsPoints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 271 · prototype

```
void FPhysicsAssetEditor::ToggleDrawConstraintsAsPoints()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075503)

<a id="sym-1075766"></a>

## FPhysicsAssetEditor::IsDrawingConstraintsAsPoints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 272 · prototype

```
bool FPhysicsAssetEditor::IsDrawingConstraintsAsPoints() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075504)

<a id="sym-1075767"></a>

## FPhysicsAssetEditor::ToggleDrawViolatedLimits

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 273 · prototype

```
void FPhysicsAssetEditor::ToggleDrawViolatedLimits()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075505)

<a id="sym-1075768"></a>

## FPhysicsAssetEditor::IsDrawingViolatedLimits

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 274 · prototype

```
bool FPhysicsAssetEditor::IsDrawingViolatedLimits() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075506)

<a id="sym-1075769"></a>

## FPhysicsAssetEditor::ToggleHideCenterOfMassForKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 275 · prototype

```
void FPhysicsAssetEditor::ToggleHideCenterOfMassForKinematicBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075507)

<a id="sym-1075770"></a>

## FPhysicsAssetEditor::IsHidingCenterOfMassForKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 276 · prototype

```
bool FPhysicsAssetEditor::IsHidingCenterOfMassForKinematicBodies() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075508)

<a id="sym-1075771"></a>

## FPhysicsAssetEditor::ToggleRenderOnlySelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 277 · prototype

```
void FPhysicsAssetEditor::ToggleRenderOnlySelectedConstraints()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075509)

<a id="sym-1075772"></a>

## FPhysicsAssetEditor::IsRenderingOnlySelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 278 · prototype

```
bool FPhysicsAssetEditor::IsRenderingOnlySelectedConstraints() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075510)

<a id="sym-1075773"></a>

## FPhysicsAssetEditor::ToggleRenderOnlySelectedSolid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 279 · prototype

```
void FPhysicsAssetEditor::ToggleRenderOnlySelectedSolid()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075511)

<a id="sym-1075774"></a>

## FPhysicsAssetEditor::ToggleHideSimulatedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 280 · prototype

```
void FPhysicsAssetEditor::ToggleHideSimulatedBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075512)

<a id="sym-1075775"></a>

## FPhysicsAssetEditor::ToggleHideKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 281 · prototype

```
void FPhysicsAssetEditor::ToggleHideKinematicBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075513)

<a id="sym-1075776"></a>

## FPhysicsAssetEditor::ToggleHighlightOverlappingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 282 · prototype

```
void FPhysicsAssetEditor::ToggleHighlightOverlappingBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075514)

<a id="sym-1075777"></a>

## FPhysicsAssetEditor::ToggleHideBodyMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 283 · prototype

```
void FPhysicsAssetEditor::ToggleHideBodyMass()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075515)

<a id="sym-1075778"></a>

## FPhysicsAssetEditor::IsRenderingOnlySelectedSolid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 284 · prototype

```
bool FPhysicsAssetEditor::IsRenderingOnlySelectedSolid() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075516)

<a id="sym-1075779"></a>

## FPhysicsAssetEditor::IsHidingSimulatedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 285 · prototype

```
bool FPhysicsAssetEditor::IsHidingSimulatedBodies() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075517)

<a id="sym-1075780"></a>

## FPhysicsAssetEditor::IsHidingKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 286 · prototype

```
bool FPhysicsAssetEditor::IsHidingKinematicBodies() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075518)

<a id="sym-1075781"></a>

## FPhysicsAssetEditor::IsHighlightOverlappingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 287 · prototype

```
bool FPhysicsAssetEditor::IsHighlightOverlappingBodies() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075519)

<a id="sym-1075782"></a>

## FPhysicsAssetEditor::IsHidingBodyMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 288 · prototype

```
bool FPhysicsAssetEditor::IsHidingBodyMass() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075520)

<a id="sym-1075783"></a>

## FPhysicsAssetEditor::IsDrawingBodyMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 289 · prototype

```
bool FPhysicsAssetEditor::IsDrawingBodyMass() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075521)

<a id="sym-1075784"></a>

## FPhysicsAssetEditor::OnToggleMassProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 290 · prototype

```
void FPhysicsAssetEditor::OnToggleMassProperties()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075523)

<a id="sym-1075785"></a>

## FPhysicsAssetEditor::IsToggleMassProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 291 · prototype

```
bool FPhysicsAssetEditor::IsToggleMassProperties() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075524)

<a id="sym-1075786"></a>

## FPhysicsAssetEditor::OnSetCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 292 · prototype

```
void FPhysicsAssetEditor::OnSetCollision(bool bEnable)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075525)

<a id="sym-1075787"></a>

## FPhysicsAssetEditor::CanSetCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 293 · prototype

```
bool FPhysicsAssetEditor::CanSetCollision(bool bEnable) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075526)

<a id="sym-1075788"></a>

## FPhysicsAssetEditor::OnSetCollisionAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 294 · prototype

```
void FPhysicsAssetEditor::OnSetCollisionAll(bool bEnable)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075527)

<a id="sym-1075789"></a>

## FPhysicsAssetEditor::CanSetCollisionAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 295 · prototype

```
bool FPhysicsAssetEditor::CanSetCollisionAll(bool bEnable) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075528)

<a id="sym-1075790"></a>

## FPhysicsAssetEditor::OnSetPrimitiveCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 296 · prototype

```
void FPhysicsAssetEditor::OnSetPrimitiveCollision(ECollisionEnabled::Type CollisionEnabled)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075529)

<a id="sym-1075791"></a>

## FPhysicsAssetEditor::CanSetPrimitiveCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 297 · prototype

```
bool FPhysicsAssetEditor::CanSetPrimitiveCollision(ECollisionEnabled::Type CollisionEnabled) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075530)

<a id="sym-1075792"></a>

## FPhysicsAssetEditor::IsPrimitiveCollisionChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 298 · prototype

```
bool FPhysicsAssetEditor::IsPrimitiveCollisionChecked(ECollisionEnabled::Type CollisionEnabled) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075531)

<a id="sym-1075793"></a>

## FPhysicsAssetEditor::OnSetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 299 · prototype

```
void FPhysicsAssetEditor::OnSetPrimitiveContributeToMass()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075532)

<a id="sym-1075794"></a>

## FPhysicsAssetEditor::CanSetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 300 · prototype

```
bool FPhysicsAssetEditor::CanSetPrimitiveContributeToMass() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075533)

<a id="sym-1075795"></a>

## FPhysicsAssetEditor::GetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 301 · prototype

```
bool FPhysicsAssetEditor::GetPrimitiveContributeToMass() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075534)

<a id="sym-1075796"></a>

## FPhysicsAssetEditor::OnWeldToBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 302 · prototype

```
void FPhysicsAssetEditor::OnWeldToBody()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075535)

<a id="sym-1075797"></a>

## FPhysicsAssetEditor::CanWeldToBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 303 · prototype

```
bool FPhysicsAssetEditor::CanWeldToBody()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075536)

<a id="sym-1075798"></a>

## FPhysicsAssetEditor::OnAddSphere

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 304 · prototype

```
void FPhysicsAssetEditor::OnAddSphere()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075537)

<a id="sym-1075799"></a>

## FPhysicsAssetEditor::OnAddSphyl

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 305 · prototype

```
void FPhysicsAssetEditor::OnAddSphyl()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075538)

<a id="sym-1075800"></a>

## FPhysicsAssetEditor::OnAddBox

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 306 · prototype

```
void FPhysicsAssetEditor::OnAddBox()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075539)

<a id="sym-1075801"></a>

## FPhysicsAssetEditor::OnAddTaperedCapsule

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 307 · prototype

```
void FPhysicsAssetEditor::OnAddTaperedCapsule()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075540)

<a id="sym-1075802"></a>

## FPhysicsAssetEditor::CanAddPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 308 · prototype

```
bool FPhysicsAssetEditor::CanAddPrimitive(EAggCollisionShape::Type InPrimitiveType) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075541)

<a id="sym-1075803"></a>

## FPhysicsAssetEditor::OnDeletePrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 309 · prototype

```
void FPhysicsAssetEditor::OnDeletePrimitive()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075542)

<a id="sym-1075804"></a>

## FPhysicsAssetEditor::OnDuplicatePrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 310 · prototype

```
void FPhysicsAssetEditor::OnDuplicatePrimitive()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075543)

<a id="sym-1075805"></a>

## FPhysicsAssetEditor::CanDuplicatePrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 311 · prototype

```
bool FPhysicsAssetEditor::CanDuplicatePrimitive() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075544)

<a id="sym-1075806"></a>

## FPhysicsAssetEditor::OnResetConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 312 · prototype

```
void FPhysicsAssetEditor::OnResetConstraint()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075546)

<a id="sym-1075807"></a>

## FPhysicsAssetEditor::OnConstrainChildBodiesToParentBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 313 · prototype

```
void FPhysicsAssetEditor::OnConstrainChildBodiesToParentBody()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075545)

<a id="sym-1075808"></a>

## FPhysicsAssetEditor::OnSnapConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 314 · prototype

```
void FPhysicsAssetEditor::OnSnapConstraint(const EConstraintTransformComponentFlags ComponentFlags)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075547)

<a id="sym-1075809"></a>

## FPhysicsAssetEditor::OnConvertToBallAndSocket

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 315 · prototype

```
void FPhysicsAssetEditor::OnConvertToBallAndSocket()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075548)

<a id="sym-1075810"></a>

## FPhysicsAssetEditor::OnConvertToHinge

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 316 · prototype

```
void FPhysicsAssetEditor::OnConvertToHinge()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075549)

<a id="sym-1075811"></a>

## FPhysicsAssetEditor::OnConvertToPrismatic

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 317 · prototype

```
void FPhysicsAssetEditor::OnConvertToPrismatic()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075550)

<a id="sym-1075812"></a>

## FPhysicsAssetEditor::OnConvertToSkeletal

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 318 · prototype

```
void FPhysicsAssetEditor::OnConvertToSkeletal()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075551)

<a id="sym-1075813"></a>

## FPhysicsAssetEditor::OnDeleteConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 319 · prototype

```
void FPhysicsAssetEditor::OnDeleteConstraint()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075552)

<a id="sym-1075814"></a>

## FPhysicsAssetEditor::OnViewType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 320 · prototype

```
void FPhysicsAssetEditor::OnViewType(ELevelViewportType ViewType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1075815"></a>

## FPhysicsAssetEditor::OnSetBodyPhysicsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 321 · prototype

```
void FPhysicsAssetEditor::OnSetBodyPhysicsType(EPhysicsType InPhysicsType)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075553)

<a id="sym-1075816"></a>

## FPhysicsAssetEditor::IsBodyPhysicsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 322 · prototype

```
bool FPhysicsAssetEditor::IsBodyPhysicsType(EPhysicsType InPhysicsType)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075554)

<a id="sym-1075817"></a>

## FPhysicsAssetEditor::OnDeleteBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 323 · prototype

```
void FPhysicsAssetEditor::OnDeleteBody()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075555)

<a id="sym-1075818"></a>

## FPhysicsAssetEditor::OnDeleteAllBodiesBelow

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 324 · prototype

```
void FPhysicsAssetEditor::OnDeleteAllBodiesBelow()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075556)

<a id="sym-1075819"></a>

## FPhysicsAssetEditor::OnDeleteSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 325 · prototype

```
void FPhysicsAssetEditor::OnDeleteSelection()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075557)

<a id="sym-1075820"></a>

## FPhysicsAssetEditor::OnCycleConstraintOrientation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 326 · prototype

```
void FPhysicsAssetEditor::OnCycleConstraintOrientation()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075558)

<a id="sym-1075821"></a>

## FPhysicsAssetEditor::OnCycleConstraintActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 327 · prototype

```
void FPhysicsAssetEditor::OnCycleConstraintActive()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075559)

<a id="sym-1075822"></a>

## FPhysicsAssetEditor::OnToggleSwing1

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 328 · prototype

```
void FPhysicsAssetEditor::OnToggleSwing1()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075560)

<a id="sym-1075823"></a>

## FPhysicsAssetEditor::OnToggleSwing2

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 329 · prototype

```
void FPhysicsAssetEditor::OnToggleSwing2()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075561)

<a id="sym-1075824"></a>

## FPhysicsAssetEditor::OnToggleTwist

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 330 · prototype

```
void FPhysicsAssetEditor::OnToggleTwist()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075562)

<a id="sym-1075825"></a>

## FPhysicsAssetEditor::IsSwing1Locked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 331 · prototype

```
bool FPhysicsAssetEditor::IsSwing1Locked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075563)

<a id="sym-1075826"></a>

## FPhysicsAssetEditor::IsSwing2Locked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 332 · prototype

```
bool FPhysicsAssetEditor::IsSwing2Locked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075564)

<a id="sym-1075827"></a>

## FPhysicsAssetEditor::IsTwistLocked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 333 · prototype

```
bool FPhysicsAssetEditor::IsTwistLocked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075565)

<a id="sym-1075828"></a>

## FPhysicsAssetEditor::Mirror

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 335 · prototype

```
void FPhysicsAssetEditor::Mirror()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075432)

<a id="sym-1075829"></a>

## FPhysicsAssetEditor::OnSelectAllBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 338 · prototype

```
void FPhysicsAssetEditor::OnSelectAllBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075570)

Комментарий исходника

```
menu commands
```

<a id="sym-1075830"></a>

## FPhysicsAssetEditor::OnSelectKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 339 · prototype

```
void FPhysicsAssetEditor::OnSelectKinematicBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075571)

<a id="sym-1075831"></a>

## FPhysicsAssetEditor::OnSelectSimulatedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 340 · prototype

```
void FPhysicsAssetEditor::OnSelectSimulatedBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075572)

<a id="sym-1075832"></a>

## FPhysicsAssetEditor::OnSelectBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 341 · prototype

```
void FPhysicsAssetEditor::OnSelectBodies(EPhysicsType PhysicsType=EPhysicsType::PhysType_Simulated)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075573)

<a id="sym-1075833"></a>

## FPhysicsAssetEditor::OnSelectShapes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 342 · prototype

```
void FPhysicsAssetEditor::OnSelectShapes(const ECollisionEnabled::Type CollisionEnabled)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075574)

<a id="sym-1075834"></a>

## FPhysicsAssetEditor::OnSelectAllConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 343 · prototype

```
void FPhysicsAssetEditor::OnSelectAllConstraints()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075578)

<a id="sym-1075835"></a>

## FPhysicsAssetEditor::OnToggleCreateConstraintsWhenCreatingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 344 · prototype

```
void FPhysicsAssetEditor::OnToggleCreateConstraintsWhenCreatingBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075579)

<a id="sym-1075836"></a>

## FPhysicsAssetEditor::OnToggleSelectionType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 345 · prototype

```
void FPhysicsAssetEditor::OnToggleSelectionType(bool bIgnoreUserConstraints)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075580)

<a id="sym-1075837"></a>

## FPhysicsAssetEditor::OnToggleShowSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 346 · prototype

```
void FPhysicsAssetEditor::OnToggleShowSelected()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075581)

<a id="sym-1075838"></a>

## FPhysicsAssetEditor::OnShowSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 347 · prototype

```
void FPhysicsAssetEditor::OnShowSelected()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075582)

<a id="sym-1075839"></a>

## FPhysicsAssetEditor::OnHideSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 348 · prototype

```
void FPhysicsAssetEditor::OnHideSelected()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075583)

<a id="sym-1075840"></a>

## FPhysicsAssetEditor::OnToggleShowOnlyColliding

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 349 · prototype

```
void FPhysicsAssetEditor::OnToggleShowOnlyColliding()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075584)

<a id="sym-1075841"></a>

## FPhysicsAssetEditor::OnToggleShowOnlyConstrained

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 350 · prototype

```
void FPhysicsAssetEditor::OnToggleShowOnlyConstrained()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075585)

<a id="sym-1075842"></a>

## FPhysicsAssetEditor::OnToggleShowOnlySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 351 · prototype

```
void FPhysicsAssetEditor::OnToggleShowOnlySelected()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075586)

<a id="sym-1075843"></a>

## FPhysicsAssetEditor::OnShowAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 352 · prototype

```
void FPhysicsAssetEditor::OnShowAll()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075587)

<a id="sym-1075844"></a>

## FPhysicsAssetEditor::OnHideAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 353 · prototype

```
void FPhysicsAssetEditor::OnHideAll()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075588)

<a id="sym-1075845"></a>

## FPhysicsAssetEditor::OnDeselectAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 354 · prototype

```
void FPhysicsAssetEditor::OnDeselectAll()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075589)

<a id="sym-1075846"></a>

## FPhysicsAssetEditor::LoadMLLevelSetFromDataTable

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 355 · prototype

```
bool FPhysicsAssetEditor::LoadMLLevelSetFromDataTable(UDataTable * DataTableMLLevelSetModelBoneBinningInfo,TArray<FString> & ErrorMessages)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075575)

<a id="sym-1075847"></a>

## FPhysicsAssetEditor::ImportMLLevelSetFromDataTable

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 356 · prototype

```
void FPhysicsAssetEditor::ImportMLLevelSetFromDataTable()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075577)

<a id="sym-1075848"></a>

## FPhysicsAssetEditor::ShouldCreateConstraintsWhenCreatingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 358 · prototype

```
bool FPhysicsAssetEditor::ShouldCreateConstraintsWhenCreatingBodies() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075590)

<a id="sym-1075849"></a>

## FPhysicsAssetEditor::GenerateSkinnedTriangleMesh

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 360 · prototype

```
void FPhysicsAssetEditor::GenerateSkinnedTriangleMesh()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075576)

<a id="sym-1075850"></a>

## FPhysicsAssetEditor::GetRepeatLastSimulationToolTip

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 362 · prototype

```
FText FPhysicsAssetEditor::GetRepeatLastSimulationToolTip() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075404)

<a id="sym-1075851"></a>

## FPhysicsAssetEditor::GetRepeatLastSimulationIcon

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 363 · prototype

```
FSlateIcon FPhysicsAssetEditor::GetRepeatLastSimulationIcon() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075405)

<a id="sym-1075852"></a>

## FPhysicsAssetEditor::BuildMenuWidgetBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 366 · prototype

```
void FPhysicsAssetEditor::BuildMenuWidgetBone(FMenuBuilder & InMenuBuilder,const TArray<TSharedPtr<ISkeletonTreeItem>> & SelectedBones)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075406)

Комментарий исходника

```
Add skeleton tree context menu entries specific to the currently selected set of bones.
```

<a id="sym-1075853"></a>

## FPhysicsAssetEditor::HandlePreviewSceneCreated

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 369 · prototype

```
void FPhysicsAssetEditor::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075608)

Комментарий исходника

```
Handle initial preview scene setup
```

<a id="sym-1075854"></a>

## FPhysicsAssetEditor::HandleOnPreviewSceneSettingsCustomized

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 372 · prototype

```
void FPhysicsAssetEditor::HandleOnPreviewSceneSettingsCustomized(IDetailLayoutBuilder & DetailBuilder) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075610)

Комментарий исходника

```
Handle customization of Preview Scene Settings details
```

<a id="sym-1075855"></a>

## FPhysicsAssetEditor::HandleExtendContextMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 375 · prototype

```
void FPhysicsAssetEditor::HandleExtendContextMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075611)

Комментарий исходника

```
Build context menu for tree items
```

<a id="sym-1075856"></a>

## FPhysicsAssetEditor::HandleExtendFilterMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 378 · prototype

```
void FPhysicsAssetEditor::HandleExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075612)

Комментарий исходника

```
Extend the filter menu
```

<a id="sym-1075857"></a>

## FPhysicsAssetEditor::HandleToggleShowBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 381 · prototype

```
void FPhysicsAssetEditor::HandleToggleShowBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075613)

Комментарий исходника

```
Filter menu toggles
```

<a id="sym-1075858"></a>

## FPhysicsAssetEditor::HandleToggleShowSimulatedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 382 · prototype

```
void FPhysicsAssetEditor::HandleToggleShowSimulatedBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075614)

<a id="sym-1075859"></a>

## FPhysicsAssetEditor::HandleToggleShowKinematicBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 383 · prototype

```
void FPhysicsAssetEditor::HandleToggleShowKinematicBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075615)

<a id="sym-1075860"></a>

## FPhysicsAssetEditor::HandleToggleShowConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 384 · prototype

```
void FPhysicsAssetEditor::HandleToggleShowConstraints()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075616)

<a id="sym-1075861"></a>

## FPhysicsAssetEditor::HandleToggleShowConstraintsOnParentBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 385 · prototype

```
void FPhysicsAssetEditor::HandleToggleShowConstraintsOnParentBodies()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075619)

<a id="sym-1075862"></a>

## FPhysicsAssetEditor::HandleToggleShowCrossConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 386 · prototype

```
void FPhysicsAssetEditor::HandleToggleShowCrossConstraints()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075617)

<a id="sym-1075863"></a>

## FPhysicsAssetEditor::HandleToggleShowParentChildConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 387 · prototype

```
void FPhysicsAssetEditor::HandleToggleShowParentChildConstraints()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075618)

<a id="sym-1075864"></a>

## FPhysicsAssetEditor::HandleToggleShowPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 388 · prototype

```
void FPhysicsAssetEditor::HandleToggleShowPrimitives()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075620)

<a id="sym-1075865"></a>

## FPhysicsAssetEditor::GetShowBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 389 · prototype

```
ECheckBoxState FPhysicsAssetEditor::GetShowBodiesChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075621)

<a id="sym-1075866"></a>

## FPhysicsAssetEditor::GetShowSimulatedBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 390 · prototype

```
ECheckBoxState FPhysicsAssetEditor::GetShowSimulatedBodiesChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075622)

<a id="sym-1075867"></a>

## FPhysicsAssetEditor::GetShowKinematicBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 391 · prototype

```
ECheckBoxState FPhysicsAssetEditor::GetShowKinematicBodiesChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075623)

<a id="sym-1075868"></a>

## FPhysicsAssetEditor::GetShowConstraintsChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 392 · prototype

```
ECheckBoxState FPhysicsAssetEditor::GetShowConstraintsChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075629)

<a id="sym-1075869"></a>

## FPhysicsAssetEditor::GetShowConstraintsOnParentBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 393 · prototype

```
ECheckBoxState FPhysicsAssetEditor::GetShowConstraintsOnParentBodiesChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075628)

<a id="sym-1075870"></a>

## FPhysicsAssetEditor::GetShowCrossConstraintsChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 394 · prototype

```
ECheckBoxState FPhysicsAssetEditor::GetShowCrossConstraintsChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075624)

<a id="sym-1075871"></a>

## FPhysicsAssetEditor::GetShowParentChildConstraintsChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 395 · prototype

```
ECheckBoxState FPhysicsAssetEditor::GetShowParentChildConstraintsChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075625)

<a id="sym-1075872"></a>

## FPhysicsAssetEditor::GetShowPrimitivesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 396 · prototype

```
ECheckBoxState FPhysicsAssetEditor::GetShowPrimitivesChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075630)

<a id="sym-1075873"></a>

## FPhysicsAssetEditor::IsShowBodiesChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 397 · prototype

```
bool FPhysicsAssetEditor::IsShowBodiesChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075626)

<a id="sym-1075874"></a>

## FPhysicsAssetEditor::IsShowConstraintsChecked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 398 · prototype

```
bool FPhysicsAssetEditor::IsShowConstraintsChecked() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075627)

<a id="sym-1075875"></a>

## FPhysicsAssetEditor::HandleGetFilterLabel

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 401 · prototype

```
void FPhysicsAssetEditor::HandleGetFilterLabel(TArray<FText> & InOutItems) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075631)

Комментарий исходника

```
Customize the filter label
```

<a id="sym-1075876"></a>

## FPhysicsAssetEditor::RefreshFilter

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 404 · prototype

```
void FPhysicsAssetEditor::RefreshFilter()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075632)

Комментарий исходника

```
refresh filter after changing filter settings
```

<a id="sym-1075877"></a>

## FPhysicsAssetEditor::RecreatePhysicsState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 407 · prototype

```
void FPhysicsAssetEditor::RecreatePhysicsState()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075634)

Комментарий исходника

```
Invalidate convex meshes and recreate the physics state. Performed on property changes (etc)
```

<a id="sym-1075878"></a>

## FPhysicsAssetEditor::ShowNotificationMessage

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 410 · prototype

```
void FPhysicsAssetEditor::ShowNotificationMessage(const FText & Message,const SNotificationItem::ECompletionState CompletionState)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075469)

Комментарий исходника

```
show a notification message *
```

<a id="sym-1075879"></a>

## FPhysicsAssetEditor::MakeScaleWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 413 · prototype

```
TSharedRef<SWidget> FPhysicsAssetEditor::MakeScaleWidget(const float MinValue,const float MaxValue,TValueAccessor ValueAccessorFunction,const FName WidgetInteractionText)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075635)

Комментарий исходника

```
Helper function for creating Scale Widgets
```

<a id="sym-1075880"></a>

## FPhysicsAssetEditor::FixPhysicsState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 461 · prototype

```
void FPhysicsAssetEditor::FixPhysicsState()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075484)

<a id="sym-1075881"></a>

## FPhysicsAssetEditor::ImpToggleSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 462 · prototype

```
void FPhysicsAssetEditor::ImpToggleSimulation()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075485)

<a id="sym-1075882"></a>

## FPhysicsAssetEditor::OnAddPhatRecord

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditor.h, строка 465 · prototype

```
void FPhysicsAssetEditor::OnAddPhatRecord(const FString & Action,bool bRecordSimulate,bool bRecordMode)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075591)

Комментарий исходника

```
Records PhysicsAssetEditor related data - simulating or mode change
```

<a id="sym-1075883"></a>

## FPhysicsAssetEditorCommands::RegisterCommands

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorActions.cpp, строка 12 · function

```
void FPhysicsAssetEditorCommands::RegisterCommands()
```

AST · строки 12–171

```
14 Вызывает UI_COMMAND(RegenerateBodies, "Regenerate Bodies", "Regenerates the selected bodies using the current generation settings (see the Tools tab)", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(CreateBodies, "Create Bodies/Constraints", "Creates bodies and/or constraints for the selected bones using the current generation settings (see the Tools tab)", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(CreateBodyWithBox, "Create Bodies with Box", "Create bodies with the Box primitive type (and optionally create constraints) for the selected bones using current generation settings (see the Tools tab)", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(CreateBodyWithSphere, "Create Bodies with Sphere", "Create bodies with the Sphere primitive type (and optionally create constraints) for the selected bones using current generation settings (see the Tools tab)", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(CreateBodyWithSphyl, "Create Bodies with Capsule", "Create bodies with the Capsule primitive type (and optionally create constraints) for the selected bones using current generation settings (see the Tools tab)", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(CreateBodyWithSingleConvex, "Create Bodies with Single Convex Hull", "Create bodies with the single convex hull primitive type (and optionally create constraints) for the selected bones using current generation settings (see the Tools tab)", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(CreateBodyWithMultiConvex, "Create Bodies with Multi Convex Hull", "Create bodies with the multiple convex hull primitive type (and optionally create constraints) for the selected bones using current generation settings (see the Tools tab)", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(CreateBodyWithTaperedCapsule, "Create Bodies with Tapered Capsule (Clothing Only)", "Create bodies with the Tapered Capsule primitive type (and optionally create constraints) for the selected bones using current generation settings (see the Tools tab)", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(CreateBodyShouldCreateConstraints, "Create Constraints", "Create constraints between any newly created bodies and the bodies on adjacent bones for each of the selected bones", EUserInterfaceActionType::ToggleButton, FInputChord())
23 Вызывает UI_COMMAND(CreateOrRegenerateBodies, "Create/Regenerate Bodies", "Creates bodies and/or constraints (if none exist) or Regenerates bodies (if they do exist) for each of the selected bones using the current generation settings (see the Tools tab)", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(ApplyPhysicalMaterial, "Physical Material", "Apply a Physical Material to All Bodies", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(CopyBodies, "Copy Selected Bodies/Constraints To Clipboard", "Copy selected bodies/constraints to clipboard", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::C))
26 Вызывает UI_COMMAND(PasteBodies, "Paste Bodies/Constraints From Clipboard", "Paste bodies/constraints from clipboard", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::V))
27 Вызывает UI_COMMAND(CopyShapes, "Copy Selected Shapes To Clipboard", "Copy selected shapes to clipboard", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(PasteShapes, "Paste Selected Shapes From Clipboard", "Paste shapes from clipboard to selected bodies", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(CopyProperties, "Copy Properties", "Copy Properties: Copy Properties Of Currently Selected Object To Next Selected Object", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
30 Вызывает UI_COMMAND(PasteProperties, "Paste Properties", "Paste Properties: Copy Properties Of Currently Selected Object To Next Selected Object", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::V))
31 Вызывает UI_COMMAND(CopyBodyName, "Copy Body Name", "Copy Body Name: Copy name of currently selected body to clipboard", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(RepeatLastSimulation, "Simulate", "Previews Physics Simulation", EUserInterfaceActionType::RadioButton, FInputChord())
33 Вызывает UI_COMMAND(SimulationNoGravity, "No Gravity Simulation", "Run Physics Simulation without gravity. Use this to debug issues with your ragdoll. If the setup is correct, the asset should not move!", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(SimulationFloorCollision, "Enable Floor Collisions", "Run Physics Simulation with collisions between physics bodies and the floor enabled.", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(SelectedSimulation, "Simulate Selected", "Run Physics Simulation on selected objects. Use this to tune  specific parts of your ragdoll.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Alt | EModifierKey::Shift, EKeys::I))
36 Вызывает UI_COMMAND(SimulationAll, "Simulate", "Run Physics Simulation on all objects.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Alt, EKeys::I))
38 Вызывает UI_COMMAND(MeshRenderingMode_Solid, "Solid", "Solid Mesh Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
39 Вызывает UI_COMMAND(MeshRenderingMode_Wireframe, "Wireframe", "Wireframe Mesh Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
40 Вызывает UI_COMMAND(MeshRenderingMode_None, "None", "No Mesh Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
41 Вызывает UI_COMMAND(CenterOfMassRenderingMode_All, "All", "Show Center of Mass for all bodies (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
42 Вызывает UI_COMMAND(CenterOfMassRenderingMode_Selected, "Selected", "Show Center of Mass for all selected bodies (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
43 Вызывает UI_COMMAND(CenterOfMassRenderingMode_None, "None", "No Center of Mass Rendering (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
44 Вызывает UI_COMMAND(CollisionRenderingMode_Solid, "Solid", "Solid Collision Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
45 Вызывает UI_COMMAND(CollisionRenderingMode_Wireframe, "Wireframe", "Wireframe Collision Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
46 Вызывает UI_COMMAND(CollisionRenderingMode_SolidWireframe, "Solid + Wireframe", "Solid + Wireframe Collision Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
47 Вызывает UI_COMMAND(CollisionRenderingMode_None, "None", "No Collision Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
48 Вызывает UI_COMMAND(ConstraintRenderingMode_None, "None", "No Constraint Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
49 Вызывает UI_COMMAND(ConstraintRenderingMode_AllPositions, "All Positions", "All Positions Constraint Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
50 Вызывает UI_COMMAND(ConstraintRenderingMode_AllLimits, "All Limits", "All Limits Constraint Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
52 Вызывает UI_COMMAND(MeshRenderingMode_Simulation_Solid, "Solid", "Solid Mesh Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
53 Вызывает UI_COMMAND(MeshRenderingMode_Simulation_Wireframe, "Wireframe", "Wireframe Mesh Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
54 Вызывает UI_COMMAND(MeshRenderingMode_Simulation_None, "None", "No Mesh Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
55 Вызывает UI_COMMAND(CenterOfMassRenderingMode_Simulation_All, "All", "Show Center of Mass for all bodies (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
56 Вызывает UI_COMMAND(CenterOfMassRenderingMode_Simulation_Selected, "Selected", "Show Center of Mass for all selected bodies (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
57 Вызывает UI_COMMAND(CenterOfMassRenderingMode_Simulation_None, "None", "No Center of Mass Rendering (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
58 Вызывает UI_COMMAND(CollisionRenderingMode_Simulation_Solid, "Solid", "Solid Collision Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
59 Вызывает UI_COMMAND(CollisionRenderingMode_Simulation_Wireframe, "Wireframe", "Wireframe Collision Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
60 Вызывает UI_COMMAND(CollisionRenderingMode_Simulation_SolidWireframe, "Solid + Wireframe", "Solid + Wireframe Collision Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
61 Вызывает UI_COMMAND(CollisionRenderingMode_Simulation_None, "None", "No Collision Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
62 Вызывает UI_COMMAND(ConstraintRenderingMode_Simulation_None, "None", "No Constraint Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
63 Вызывает UI_COMMAND(ConstraintRenderingMode_Simulation_AllPositions, "All Positions", "All Positions Constraint Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
64 Вызывает UI_COMMAND(ConstraintRenderingMode_Simulation_AllLimits, "All Limits", "All Limits Constraint Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
66 Вызывает UI_COMMAND(RenderOnlySelectedSolid, "Only Selected Solid", "Only render selected collision as 'solid'", EUserInterfaceActionType::ToggleButton, FInputChord())
67 Вызывает UI_COMMAND(HideSimulatedBodies, "Hide Simulated Bodies", "Hide rendering for simulated bodies", EUserInterfaceActionType::ToggleButton, FInputChord())
68 Вызывает UI_COMMAND(HideKinematicBodies, "Hide Kinematic Bodies", "Hide rendering for kinematic bodies", EUserInterfaceActionType::ToggleButton, FInputChord())
69 Вызывает UI_COMMAND(RenderOnlySelectedConstraints, "Only Selected Constraints", "Draw only selected constraints.", EUserInterfaceActionType::ToggleButton, FInputChord())
70 Вызывает UI_COMMAND(DrawConstraintsAsPoints, "Draw Constraints As Points", "Draw Constraints As Points", EUserInterfaceActionType::ToggleButton, FInputChord())
71 Вызывает UI_COMMAND(DrawViolatedLimits, "Draw Violated Limits", "Draw Violated Limits", EUserInterfaceActionType::ToggleButton, FInputChord())
72 Вызывает UI_COMMAND(DrawBodyMass, "Mass Values", "Draw text displaying body mass next to CoM", EUserInterfaceActionType::ToggleButton, FInputChord())
73 Вызывает UI_COMMAND(HideCenterOfMassForKinematicBodies, "Hide Kinematic Bodies", "Hide CoM position and mass value for Kinematic Bodies", EUserInterfaceActionType::ToggleButton, FInputChord())
74 Вызывает UI_COMMAND(DisableCollision, "Disable Collision", "Disable collision between the currently selected bodies", EUserInterfaceActionType::Button, FInputChord(EKeys::RightBracket))
75 Вызывает UI_COMMAND(DisableCollisionAll, "Disable Collision All", "Disable collision between the currently selected bodies and all bodies", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::RightBracket))
76 Вызывает UI_COMMAND(EnableCollision, "Enable Collision", "Enable collision between the currently selected bodies", EUserInterfaceActionType::Button, FInputChord(EKeys::LeftBracket))
77 Вызывает UI_COMMAND(EnableCollisionAll, "Enable Collision All", "Enable collision between the currently selected bodies and all bodies", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::LeftBracket))
78 Вызывает UI_COMMAND(WeldToBody, "Weld", "Weld Body: Weld Currently Selected Bodies", EUserInterfaceActionType::Button, FInputChord())
79 Вызывает UI_COMMAND(AddSphere, "Add Sphere", "Add Sphere To Selected Bone", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::One))
80 Вызывает UI_COMMAND(AddSphyl, "Add Capsule", "Add Capsule To Selected Bone", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Two))
81 Вызывает UI_COMMAND(AddBox, "Add Box", "Add Box To Selected Bone", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Three))
82 Вызывает UI_COMMAND(AddTaperedCapsule, "Add Tapered Capsule (Clothing Only)", "Add Tapered Capsule To Selected Bone. This is only used by clothing, so will have no effect on rigid body collision, overlaps or bounds.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Four))
83 Вызывает UI_COMMAND(DeletePrimitive, "Delete", "Delete Selected Primitive(s)", EUserInterfaceActionType::Button, FInputChord())
84 Вызывает UI_COMMAND(PrimitiveQueryAndPhysics, "Query and Physics", "Enable all collision on selected primitive(s)", EUserInterfaceActionType::RadioButton, FInputChord())
85 Вызывает UI_COMMAND(PrimitiveQueryAndProbe, "Query and Probe", "Enable query and probe collision on selected primitive(s)", EUserInterfaceActionType::RadioButton, FInputChord())
86 Вызывает UI_COMMAND(PrimitiveQueryOnly, "Query Only", "Enable query collision only on selected primitive(s)", EUserInterfaceActionType::RadioButton, FInputChord())
87 Вызывает UI_COMMAND(PrimitivePhysicsOnly, "Physics Only", "Enable physics collision only on selected primitive(s)", EUserInterfaceActionType::RadioButton, FInputChord())
88 Вызывает UI_COMMAND(PrimitiveProbeOnly, "Probe Only", "Enable probe collision only on selected primitive(s)", EUserInterfaceActionType::RadioButton, FInputChord())
89 Вызывает UI_COMMAND(PrimitiveNoCollision, "No Collision", "Disable all collision on Selected primitive(s)", EUserInterfaceActionType::RadioButton, FInputChord())
90 Вызывает UI_COMMAND(PrimitiveContributeToMass, "Primitive Contributes To Mass", "Toggle the contribution of selected primitive's volume to the overall mass of the body", EUserInterfaceActionType::Check, FInputChord())
91 Вызывает UI_COMMAND(DuplicatePrimitive, "Duplicate", "Duplicate Selected Primitive(s)", EUserInterfaceActionType::Button, FInputChord())
92 Вызывает UI_COMMAND(ConstrainChildBodiesToParentBody, "Constrain selected bodies", "Create a constraint between all selected bodies as children and the last selected body as parent", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Y))
93 Вызывает UI_COMMAND(ResetConstraint, "Reset", "Reset Constraint", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::P))
94 Вызывает UI_COMMAND(SnapConstraint, "Snap All Transforms", "Snap Constraint Transforms To Bone", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::P))
95 Вызывает UI_COMMAND(SnapConstraintChildPosition, "Snap Child Position", "Snap Constraint Child Positions To Bone", EUserInterfaceActionType::Button, FInputChord())
96 Вызывает UI_COMMAND(SnapConstraintChildOrientation, "Snap Child Rotation", "Snap Constraint Child Rotations To Bone", EUserInterfaceActionType::Button, FInputChord())
97 Вызывает UI_COMMAND(SnapConstraintParentPosition, "Snap Parent Position", "Snap Constraint Parent Positions To Bone", EUserInterfaceActionType::Button, FInputChord())
98 Вызывает UI_COMMAND(SnapConstraintParentOrientation, "Snap Parent Rotation", "Snap Constraint Parent Rotations To Bone", EUserInterfaceActionType::Button, FInputChord())
99 Вызывает UI_COMMAND(ConvertToBallAndSocket, "To Ball & Socket", "Convert Selected Constraint To Ball-And-Socket", EUserInterfaceActionType::Button, FInputChord())
100 Вызывает UI_COMMAND(ConvertToHinge, "To Hinge", "Convert Selected Constraint To Hinge", EUserInterfaceActionType::Button, FInputChord())
101 Вызывает UI_COMMAND(ConvertToPrismatic, "To Prismatic", "Convert Selected Constraint To Prismatic", EUserInterfaceActionType::Button, FInputChord())
102 Вызывает UI_COMMAND(ConvertToSkeletal, "To Skeletal", "Convert Selected Constraint To Skeletal", EUserInterfaceActionType::Button, FInputChord())
103 Вызывает UI_COMMAND(DeleteConstraint, "Delete", "Delete Selected Constraint", EUserInterfaceActionType::Button, FInputChord())
104 Вызывает UI_COMMAND(ShowSkeleton, "Skeleton", "Show Skeleton", EUserInterfaceActionType::ToggleButton, FInputChord())
105 Вызывает UI_COMMAND(MakeBodyKinematic, "Kinematic", "Make Body Kinematic", EUserInterfaceActionType::RadioButton, FInputChord())
106 Вызывает UI_COMMAND(MakeBodySimulated, "Simulated", "Make Body Simulated", EUserInterfaceActionType::RadioButton, FInputChord())
107 Вызывает UI_COMMAND(MakeBodyDefault, "Default", "Reset This Body To Default", EUserInterfaceActionType::RadioButton, FInputChord())
108 Вызывает UI_COMMAND(KinematicAllBodiesBelow, "Set All Bodies Below To Kinematic", "Set All Bodies Below To Kinematic", EUserInterfaceActionType::Button, FInputChord())
109 Вызывает UI_COMMAND(SimulatedAllBodiesBelow, "Set All Bodies Below To Simulated", "Set All Bodies Below To Simulated", EUserInterfaceActionType::Button, FInputChord())
110 Вызывает UI_COMMAND(MakeAllBodiesBelowDefault, "Reset All Bodies Below To Default", "Reset All Bodies Below To Default", EUserInterfaceActionType::Button, FInputChord())
111 Вызывает UI_COMMAND(DeleteBody, "Delete", "Delete Selected Body", EUserInterfaceActionType::Button, FInputChord())
112 Вызывает UI_COMMAND(DeleteAllBodiesBelow, "Delete All Bodies Below", "Delete All Bodies Below", EUserInterfaceActionType::Button, FInputChord())
113 Вызывает UI_COMMAND(SelectAllBodies, "Select All Bodies", "Select All Bodies", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::A))
114 Вызывает UI_COMMAND(SelectSimulatedBodies, "Select Simulated Bodies", "Select Simulated Bodies", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::J))
115 Вызывает UI_COMMAND(SelectKinematicBodies, "Select Kinematic Bodies", "Select Kinematic Bodies", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::K))
116 Вызывает UI_COMMAND(SelectShapesQueryOnly, "Select QueryOnly Shapes", "Select Kinematic Bodies", EUserInterfaceActionType::Button, FInputChord())
117 Вызывает UI_COMMAND(SelectShapesQueryAndPhysics, "Select QueryAndPhysics Shapes", "Select Kinematic Bodies", EUserInterfaceActionType::Button, FInputChord())
118 Вызывает UI_COMMAND(SelectShapesPhysicsOnly, "Select PhysicsOnly Shapes", "Select Kinematic Bodies", EUserInterfaceActionType::Button, FInputChord())
119 Вызывает UI_COMMAND(SelectShapesQueryAndProbe, "Select QueryAndProbe Shapes", "Select Kinematic Bodies", EUserInterfaceActionType::Button, FInputChord())
120 Вызывает UI_COMMAND(SelectShapesProbeOnly, "Select ProbeOnly Shapes", "Select Kinematic Bodies", EUserInterfaceActionType::Button, FInputChord())
121 Вызывает UI_COMMAND(ImportMLLevelSet, "Import MLLevelset Data", "Import MLLevelset Physical Asset", EUserInterfaceActionType::Button, FInputChord())
122 Вызывает UI_COMMAND(GenerateSkinnedTriangleMesh, "Generate Skinned Triangle Mesh", "Generate a Skinned Triangle Mesh primitive from the current preview skeletal mesh.", EUserInterfaceActionType::Button, FInputChord())
123 Вызывает UI_COMMAND(SelectAllConstraints, "Select All Constraints", "Select All Constraints", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::A))
124 Вызывает UI_COMMAND(ToggleSelectionType, "Toggle Selection Type", "Select bodies from constraints, or constraints from bodies, depending on selection.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::T))
125 Вызывает UI_COMMAND(ToggleSelectionTypeWithUserConstraints, "Toggle Selection Type (With User Constraints)", "Select bodies from constraints, or constraints from bodies, depending on selection (account for user constraints).", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::T))
126 Вызывает UI_COMMAND(ToggleShowSelected, "Toggle Show Selected", "Show/hide selected bodies/constraints.", EUserInterfaceActionType::Button, FInputChord(EKeys::H))
127 Вызывает UI_COMMAND(ShowSelected, "Show Selected", "Show selected bodies/constraints.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::H))
128 Вызывает UI_COMMAND(HideSelected, "Hide Selected", "Hide selected bodies/constraints.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::H))
129 Вызывает UI_COMMAND(ToggleShowOnlyColliding, "Toggle Isolate Colliding Bodies", "Show only the selected body and the ones that can collide with it, hiding all others or Show all.", EUserInterfaceActionType::Button, FInputChord(EKeys::C))
130 Вызывает UI_COMMAND(ToggleShowOnlyConstrained, "Toggle Isolate Constrained Bodies", "Show only the selected body and the ones that are joint constrained to it, also works from constraints, hiding all others or Show all.", EUserInterfaceActionType::Button, FInputChord(EKeys::J))
131 Вызывает UI_COMMAND(ToggleShowOnlySelected, "Toggle Isolate Selected", "Show the selected bodies/constraints, hiding all others, or Show all.", EUserInterfaceActionType::Button, FInputChord(EKeys::G))
132 Вызывает UI_COMMAND(HighlightOverlappingBodies, "Highlight Overlapping Bodies", "Draw colliding bodies that are currently overlapping each other in red (only supports Box, Capsule and Sphere primitive types in Edit mode)", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::C))
134 Вызывает UI_COMMAND(ShowAll, "Show All", "Show all bodies/constraints.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::G))
135 Вызывает UI_COMMAND(HideAll, "Hide All", "Hide all bodies/constraints.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::G))
136 Вызывает UI_COMMAND(DeselectAll, "Deselect All Bodies", "Deselect All", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
137 Вызывает UI_COMMAND(Mirror, "Mirror", "Finds the body on the other side and duplicates constraint and body", EUserInterfaceActionType::Button, FInputChord(EKeys::M))
139 Вызывает UI_COMMAND(NewPhysicalAnimationProfile, "New", "Creates a new physical animation profile", EUserInterfaceActionType::Button, FInputChord())
140 Вызывает UI_COMMAND(DuplicatePhysicalAnimationProfile, "Duplicate", "Duplicates the current physical animation profile", EUserInterfaceActionType::Button, FInputChord())
141 Вызывает UI_COMMAND(DeleteCurrentPhysicalAnimationProfile, "Delete", "Deletes the current physical animation profile", EUserInterfaceActionType::Button, FInputChord())
142 Вызывает UI_COMMAND(AddBodyToPhysicalAnimationProfile, "Assign", "Assigns the selected bodies to the current physical animation profile", EUserInterfaceActionType::Button, FInputChord())
143 Вызывает UI_COMMAND(SelectAllBodiesInCurrentPhysicalAnimationProfile, "Select All Bodies", "Select all bodies that are assigned to the current physical animation profile", EUserInterfaceActionType::Button, FInputChord())
144 Вызывает UI_COMMAND(RemoveBodyFromPhysicalAnimationProfile, "Unassign", "Unassigns the selected bodies from the current physical animation profile", EUserInterfaceActionType::Button, FInputChord())
145 Вызывает UI_COMMAND(NewConstraintProfile, "New", "Creates a new constraint profile", EUserInterfaceActionType::Button, FInputChord())
146 Вызывает UI_COMMAND(DuplicateConstraintProfile, "Duplicate", "Duplicates the current constraint profile", EUserInterfaceActionType::Button, FInputChord())
147 Вызывает UI_COMMAND(DeleteCurrentConstraintProfile, "Delete", "Deletes the current constraint profile", EUserInterfaceActionType::Button, FInputChord())
148 Вызывает UI_COMMAND(AddConstraintToCurrentConstraintProfile, "Assign", "Assigns the selected constraints to the current constraint profile", EUserInterfaceActionType::Button, FInputChord())
149 Вызывает UI_COMMAND(RemoveConstraintFromCurrentConstraintProfile, "Unassign", "Unassigns the selected constraints from the current constraint profile", EUserInterfaceActionType::Button, FInputChord())
150 Вызывает UI_COMMAND(SelectAllBodiesInCurrentConstraintProfile, "Select All Bodies", "Select all bodies that are assigned to the current constraint profile", EUserInterfaceActionType::Button, FInputChord())
152 Вызывает UI_COMMAND(ShowBodies, "Show Bodies", "Display bodies in the tree view. Bodies are a collection of primitive shapes used for collision.", EUserInterfaceActionType::ToggleButton, FInputChord())
153 Вызывает UI_COMMAND(ShowSimulatedBodies, "Show Simulated Bodies", "Display simulated bodies in the tree view. Bodies are a collection of primitive shapes used for collision.", EUserInterfaceActionType::ToggleButton, FInputChord())
154 Вызывает UI_COMMAND(ShowKinematicBodies, "Show Kinematic Bodies", "Display kinematic bodies in the tree view. Bodies are a collection of primitive shapes used for collision.", EUserInterfaceActionType::ToggleButton, FInputChord())
155 Вызывает UI_COMMAND(ShowConstraints, "Show Constraints", "Display constraints in the tree view. Constraints are used to control how bodies can move in relation to one another.", EUserInterfaceActionType::ToggleButton, FInputChord())
156 Вызывает UI_COMMAND(ShowConstraintsOnParentBodies, "Show Constraints on Parent Bodies", "When showing constraints, display them on bothe the parent and the child body.", EUserInterfaceActionType::ToggleButton, FInputChord())
157 Вызывает UI_COMMAND(ShowCrossConstraints, "Show Cross Constraints", "Display cross constraints in the tree view. Constraints are used to control how bodies can move in relation to one another. Cross constraints connect bodies that are attached to bones that are not adjacent (parent/child) in the skeleton.", EUserInterfaceActionType::ToggleButton, FInputChord())
158 Вызывает UI_COMMAND(ShowParentChildConstraints, "Show Parent-Child Constraints", "Display Parent-Child constraints in the tree view. Constraints are used to control how bodies can move in relation to one another. Parent-Child constraints connect bodies that are attached to bones that are adjacent (parent/child) in the skeleton.", EUserInterfaceActionType::ToggleButton, FInputChord())
159 Вызывает UI_COMMAND(ShowPrimitives, "Show Primitives", "Display primitive shapes (sphere, boxes, capsules etc.) in the tree view", EUserInterfaceActionType::ToggleButton, FInputChord())
164 Вызывает UI_COMMAND(DeleteSelected, "Delete selected primitive or constraint", "", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete))
165 Вызывает UI_COMMAND(CycleConstraintOrientation, "Cycle Constraint Orientation", "Cycles constraint orientation between different cardinal axes", EUserInterfaceActionType::Button, FInputChord(EKeys::Q))
166 Вызывает UI_COMMAND(CycleConstraintActive, "Cycle Active Constraint", "Cycles whether each constraint axis is active in isolation", EUserInterfaceActionType::Button, FInputChord(EKeys::Four))
167 Вызывает UI_COMMAND(ToggleSwing1, "Lock Swing 1", "Set swing 1 to be locked or limited", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::One))
168 Вызывает UI_COMMAND(ToggleSwing2, "Lock Swing 2", "Set swing 2 to be locked or limited", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Two))
169 Вызывает UI_COMMAND(ToggleTwist, "Lock Twist", "Set twist to be locked or limited", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Three))
170 Вызывает UI_COMMAND(FocusOnSelection, "Focus the viewport on the current selection", "", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
```

<a id="sym-1075884"></a>

## FPhysicsAssetEditorCommands::FPhysicsAssetEditorCommands

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorActions.h, строка 22 · function

```
FPhysicsAssetEditorCommands::FPhysicsAssetEditorCommands()
```

AST · строки 22–25

```
23 Инициализирует — : TCommands<FPhysicsAssetEditorCommands>("PhysicsAssetEditor", NSLOCTEXT("Contexts", "PhysicsAssetEditor", "PhysicsAssetEditor"), NAME_None, FAppStyle::GetAppStyleSetName())
24 Пустое тело функции.
```

<a id="sym-1075885"></a>

## FPhysicsAssetEditorCommands::RegisterCommands

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorActions.h, строка 184 · prototype

```
void FPhysicsAssetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075883)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1075886"></a>

## UPhysicsAssetEditorAnimInstance::UPhysicsAssetEditorAnimInstance

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.cpp, строка 12 · function

```
UPhysicsAssetEditorAnimInstance::UPhysicsAssetEditorAnimInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bUseMultiThreadedAnimationUpdate значение true
```

<a id="sym-1075887"></a>

## UPhysicsAssetEditorAnimInstance::CreateAnimInstanceProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.cpp, строка 18 · function

```
FAnimInstanceProxy * UPhysicsAssetEditorAnimInstance::CreateAnimInstanceProxy()
```

AST · строки 18–21

```
20 Возвращает new FPhysicsAssetEditorAnimInstanceProxy(this)
```

<a id="sym-1075888"></a>

## UPhysicsAssetEditorAnimInstance::Grab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.cpp, строка 23 · function

```
void UPhysicsAssetEditorAnimInstance::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

AST · строки 23–27

```
25 Объявляет — FPhysicsAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsAssetEditorAnimInstanceProxy>();
26 Вызывает Proxy.Grab(InBoneName, Location, Rotation, bRotationConstrained)
```

<a id="sym-1075889"></a>

## UPhysicsAssetEditorAnimInstance::Ungrab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.cpp, строка 29 · function

```
void UPhysicsAssetEditorAnimInstance::Ungrab()
```

AST · строки 29–33

```
31 Объявляет — FPhysicsAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsAssetEditorAnimInstanceProxy>();
32 Вызывает Proxy.Ungrab()
```

<a id="sym-1075890"></a>

## UPhysicsAssetEditorAnimInstance::UpdateHandleTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.cpp, строка 35 · function

```
void UPhysicsAssetEditorAnimInstance::UpdateHandleTransform(const FTransform & NewTransform)
```

AST · строки 35–39

```
37 Объявляет — FPhysicsAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsAssetEditorAnimInstanceProxy>();
38 Вызывает Proxy.UpdateHandleTransform(NewTransform)
```

<a id="sym-1075891"></a>

## UPhysicsAssetEditorAnimInstance::UpdateDriveSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.cpp, строка 41 · function

```
void UPhysicsAssetEditorAnimInstance::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

AST · строки 41–45

```
43 Объявляет — FPhysicsAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsAssetEditorAnimInstanceProxy>();
44 Вызывает Proxy.UpdateDriveSettings(bLinearSoft, LinearStiffness, LinearDamping)
```

<a id="sym-1075892"></a>

## UPhysicsAssetEditorAnimInstance::CreateSimulationFloor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.cpp, строка 47 · function

```
void UPhysicsAssetEditorAnimInstance::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

AST · строки 47–51

```
49 Объявляет — FPhysicsAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsAssetEditorAnimInstanceProxy>();
50 Вызывает Proxy.CreateSimulationFloor(FloorBodyInstance, Transform)
```

<a id="sym-1075893"></a>

## UPhysicsAssetEditorAnimInstance::Grab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.h, строка 20 · prototype

```
void UPhysicsAssetEditorAnimInstance::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075888)

<a id="sym-1075894"></a>

## UPhysicsAssetEditorAnimInstance::Ungrab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.h, строка 21 · prototype

```
void UPhysicsAssetEditorAnimInstance::Ungrab()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075889)

<a id="sym-1075895"></a>

## UPhysicsAssetEditorAnimInstance::UpdateHandleTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.h, строка 22 · prototype

```
void UPhysicsAssetEditorAnimInstance::UpdateHandleTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075890)

<a id="sym-1075896"></a>

## UPhysicsAssetEditorAnimInstance::UpdateDriveSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.h, строка 23 · prototype

```
void UPhysicsAssetEditorAnimInstance::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075891)

<a id="sym-1075897"></a>

## UPhysicsAssetEditorAnimInstance::CreateSimulationFloor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.h, строка 24 · prototype

```
void UPhysicsAssetEditorAnimInstance::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075892)

<a id="sym-1075898"></a>

## UPhysicsAssetEditorAnimInstance::CreateAnimInstanceProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstance.h, строка 27 · prototype

```
FAnimInstanceProxy * UPhysicsAssetEditorAnimInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075887)

<a id="sym-1075899"></a>

## FPhysicsAssetEditorAnimInstanceProxy::FPhysicsAssetEditorAnimInstanceProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 15 · function

```
FPhysicsAssetEditorAnimInstanceProxy::FPhysicsAssetEditorAnimInstanceProxy()
```

AST · строки 15–21

```
16 Инициализирует — : TargetActor(nullptr) , HandleActor(nullptr) , HandleJoint(nullptr) , FloorActor(nullptr)
20 Пустое тело функции.
```

<a id="sym-1075900"></a>

## FPhysicsAssetEditorAnimInstanceProxy::FPhysicsAssetEditorAnimInstanceProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 23 · function

```
FPhysicsAssetEditorAnimInstanceProxy::FPhysicsAssetEditorAnimInstanceProxy(UAnimInstance * InAnimInstance)
```

AST · строки 23–30

```
24 Инициализирует — : FAnimPreviewInstanceProxy(InAnimInstance) , TargetActor(nullptr) , HandleActor(nullptr) , HandleJoint(nullptr) , FloorActor(nullptr)
29 Пустое тело функции.
```

<a id="sym-1075901"></a>

## FPhysicsAssetEditorAnimInstanceProxy::~FPhysicsAssetEditorAnimInstanceProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 32 · function

```
FPhysicsAssetEditorAnimInstanceProxy::~FPhysicsAssetEditorAnimInstanceProxy()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1075902"></a>

## FPhysicsAssetEditorAnimInstanceProxy::Initialize

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 36 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 36–49

```
38 Вызывает FAnimPreviewInstanceProxy::Initialize(InAnimInstance)
39 Вызывает ConstructNodes()
41 Объявляет — UPhysicsAsset* PhysicsAsset = InAnimInstance->GetSkelMeshComponent()->GetPhysicsAsset();
42 Если (PhysicsAsset != nullptr)
44   Записывает в SolverSettings значение PhysicsAsset->SolverSettings
45   Записывает в SolverIterations значение PhysicsAsset->SolverIterations
48 Записывает в FloorActor значение nullptr
```

<a id="sym-1075903"></a>

## FPhysicsAssetEditorAnimInstanceProxy::ConstructNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 51 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::ConstructNodes()
```

AST · строки 51–57

```
53 Вызывает ComponentToLocalSpace.ComponentPose.SetLinkNode(&RagdollNode)
55 Записывает в RagdollNode.SimulationSpace значение ESimulationSpace::WorldSpace
56 Записывает в RagdollNode.ActualAlpha значение 1.0f
```

<a id="sym-1075904"></a>

## FPhysicsAssetEditorAnimInstanceProxy::GetCustomRootNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 59 · function

```
FAnimNode_Base * FPhysicsAssetEditorAnimInstanceProxy::GetCustomRootNode()
```

Применяет унарный оператор & к ComponentToLocalSpace и возвращает результат.

AST · строки 59–62

```
61 Возвращает &ComponentToLocalSpace
```

<a id="sym-1075905"></a>

## FPhysicsAssetEditorAnimInstanceProxy::GetCustomNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 64 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::GetCustomNodes(TArray<FAnimNode_Base * > & OutNodes)
```

AST · строки 64–68

```
66 Вызывает OutNodes.Add(&RagdollNode)
67 Вызывает OutNodes.Add(&ComponentToLocalSpace)
```

<a id="sym-1075906"></a>

## FPhysicsAssetEditorAnimInstanceProxy::UpdateAnimationNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 70 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 70–83

```
72 Если (CurrentAsset != nullptr)
74   Если (InContext.AnimInstanceProxy && InContext.AnimInstanceProxy->IsSkeletonValid())
76     Вызывает FAnimPreviewInstanceProxy::UpdateAnimationNode(InContext)
79 Иначе
81   Вызывает ComponentToLocalSpace.Update_AnyThread(InContext)
```

<a id="sym-1075907"></a>

## FPhysicsAssetEditorAnimInstanceProxy::Evaluate_WithRoot

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 85 · function

```
bool FPhysicsAssetEditorAnimInstanceProxy::Evaluate_WithRoot(FPoseContext & Output,FAnimNode_Base * InRootNode)
```

AST · строки 85–115

```
87 Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
88 Если (Simulation != nullptr)
90   Вызывает Simulation->SetSolverSettings( SolverSettings.FixedTimeStep, SolverSettings.CullDistance, SolverSettings.MaxDepenetrationVelocity, SolverSettings.bUseLinearJointSolver, SolverSettings.PositionIterations, SolverSettings.VelocityIterations, SolverSettings.ProjectionIterations, SolverSettings.bUseManifolds)
101 Если (CurrentAsset != nullptr)
103   Возвращает FAnimPreviewInstanceProxy::Evaluate_WithRoot(Output, InRootNode)
105 Иначе
107   Если ((InRootNode != NULL) && (InRootNode == GetRootNode()))
109     Вызывает EvaluationCounter.Increment()
112   Вызывает InRootNode->Evaluate_AnyThread(Output)
113   Возвращает true
```

<a id="sym-1075908"></a>

## FPhysicsAssetEditorAnimInstanceProxy::AddImpulseAtLocation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 117 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName)
```

Передаёт управление RagdollNode.AddImpulseAtLocation с аргументами Impulse, Location, BoneName. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает RagdollNode.AddImpulseAtLocation(Impulse, Location, BoneName)
```

<a id="sym-1075909"></a>

## FPhysicsAssetEditorAnimInstanceProxy::Grab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 122 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

AST · строки 122–149

```
124 Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
126 Если (TargetActor != nullptr)
128   Вызывает Ungrab()
131 Цикл — for (int ActorIndex = 0; ActorIndex < Simulation->NumActors(); ++ActorIndex)
133   Если (Simulation->GetActorHandle(ActorIndex)->GetName() == InBoneName)
135     Записывает в TargetActor значение Simulation->GetActorHandle(ActorIndex)
136     Выходит из ближайшего цикла или switch — break;
140 Если (TargetActor != nullptr)
142   Объявляет — FTransform HandleTransform = FTransform(Rotation, Location);
143   Записывает в HandleActor значение Simulation->CreateActor(ImmediatePhysics::MakeKinematicActorSetup(nullptr, HandleTransform))
144   Вызывает HandleActor->SetWorldTransform(HandleTransform)
145   Вызывает HandleActor->SetKinematicTarget(HandleTransform)
147   Записывает в HandleJoint значение Simulation->CreateJoint(ImmediatePhysics::MakeJointSetup(nullptr, TargetActor, HandleActor))
```

<a id="sym-1075910"></a>

## FPhysicsAssetEditorAnimInstanceProxy::Ungrab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 151 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::Ungrab()
```

AST · строки 151–162

```
153 Если (TargetActor != nullptr)
155   Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
156   Вызывает Simulation->DestroyJoint(HandleJoint)
157   Вызывает Simulation->DestroyActor(HandleActor)
158   Записывает в TargetActor значение nullptr
159   Записывает в HandleActor значение nullptr
160   Записывает в HandleJoint значение nullptr
```

<a id="sym-1075911"></a>

## FPhysicsAssetEditorAnimInstanceProxy::UpdateHandleTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 164 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::UpdateHandleTransform(const FTransform & NewTransform)
```

AST · строки 164–170

```
166 Если (HandleActor != nullptr)
168   Вызывает HandleActor->SetKinematicTarget(NewTransform)
```

<a id="sym-1075912"></a>

## FPhysicsAssetEditorAnimInstanceProxy::UpdateDriveSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 172 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

AST · строки 172–179

```
174 Объявляет — using namespace Chaos;
175 Если (HandleJoint != nullptr)
177   Вызывает HandleJoint->SetSoftLinearSettings(bLinearSoft, LinearStiffness, LinearDamping)
```

<a id="sym-1075913"></a>

## FPhysicsAssetEditorAnimInstanceProxy::CreateSimulationFloor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 181 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

AST · строки 181–196

```
183 Объявляет — using namespace Chaos;
185 Вызывает DestroySimulationFloor()
187 Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
188 Если (Simulation != nullptr)
190   Записывает в FloorActor значение Simulation->CreateActor(ImmediatePhysics::MakeKinematicActorSetup(FloorBodyInstance, Transform))
191   Если (FloorActor != nullptr)
193     Вызывает Simulation->AddToCollidingPairs(FloorActor)
```

<a id="sym-1075914"></a>

## FPhysicsAssetEditorAnimInstanceProxy::DestroySimulationFloor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.cpp, строка 198 · function

```
void FPhysicsAssetEditorAnimInstanceProxy::DestroySimulationFloor()
```

AST · строки 198–207

```
200 Объявляет — using namespace Chaos;
201 Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
202 Если ((Simulation != nullptr) && (FloorActor != nullptr))
204   Вызывает Simulation->DestroyActor(FloorActor)
205   Записывает в FloorActor значение nullptr
```

<a id="sym-1075915"></a>

## FPhysicsAssetEditorAnimInstanceProxy::FPhysicsAssetEditorAnimInstanceProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 23 · prototype

```
FPhysicsAssetEditorAnimInstanceProxy::FPhysicsAssetEditorAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075899)

<a id="sym-1075916"></a>

## FPhysicsAssetEditorAnimInstanceProxy::FPhysicsAssetEditorAnimInstanceProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 25 · prototype

```
FPhysicsAssetEditorAnimInstanceProxy::FPhysicsAssetEditorAnimInstanceProxy(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075900)

<a id="sym-1075917"></a>

## FPhysicsAssetEditorAnimInstanceProxy::~FPhysicsAssetEditorAnimInstanceProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 27 · prototype

```
FPhysicsAssetEditorAnimInstanceProxy::~FPhysicsAssetEditorAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075901)

<a id="sym-1075918"></a>

## FPhysicsAssetEditorAnimInstanceProxy::Initialize

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 29 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075902)

<a id="sym-1075919"></a>

## FPhysicsAssetEditorAnimInstanceProxy::GetCustomRootNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 30 · prototype

```
FAnimNode_Base * FPhysicsAssetEditorAnimInstanceProxy::GetCustomRootNode()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075904)

<a id="sym-1075920"></a>

## FPhysicsAssetEditorAnimInstanceProxy::GetCustomNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 31 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::GetCustomNodes(TArray<FAnimNode_Base * > & OutNodes)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075905)

<a id="sym-1075921"></a>

## FPhysicsAssetEditorAnimInstanceProxy::UpdateAnimationNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 33 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075906)

<a id="sym-1075922"></a>

## FPhysicsAssetEditorAnimInstanceProxy::Evaluate_WithRoot

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 34 · prototype

```
bool FPhysicsAssetEditorAnimInstanceProxy::Evaluate_WithRoot(FPoseContext & Output,FAnimNode_Base * InRootNode)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075907)

<a id="sym-1075923"></a>

## FPhysicsAssetEditorAnimInstanceProxy::AddImpulseAtLocation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 36 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075908)

<a id="sym-1075924"></a>

## FPhysicsAssetEditorAnimInstanceProxy::Grab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 38 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075909)

<a id="sym-1075925"></a>

## FPhysicsAssetEditorAnimInstanceProxy::Ungrab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 39 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::Ungrab()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075910)

<a id="sym-1075926"></a>

## FPhysicsAssetEditorAnimInstanceProxy::UpdateHandleTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 40 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::UpdateHandleTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075911)

<a id="sym-1075927"></a>

## FPhysicsAssetEditorAnimInstanceProxy::UpdateDriveSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 41 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075912)

<a id="sym-1075928"></a>

## FPhysicsAssetEditorAnimInstanceProxy::CreateSimulationFloor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 42 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075913)

<a id="sym-1075929"></a>

## FPhysicsAssetEditorAnimInstanceProxy::DestroySimulationFloor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 43 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::DestroySimulationFloor()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075914)

<a id="sym-1075930"></a>

## FPhysicsAssetEditorAnimInstanceProxy::ConstructNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorAnimInstanceProxy.h, строка 46 · prototype

```
void FPhysicsAssetEditorAnimInstanceProxy::ConstructNodes()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075903)

<a id="sym-1075931"></a>

## OnPhysicsTypePropertyChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 25 · function

```
void OnPhysicsTypePropertyChanged(TSharedPtr<IPropertyHandle> PropertyHandle,FPhysicsAssetEditorSharedData * const SharedData)
```

AST · строки 25–31

```
27 Если (SharedData)
29   Вызывает SharedData->BroadcastHierarchyChanged()
```

<a id="sym-1075932"></a>

## OnGeometryPropertyPreChange

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 33 · function

```
void OnGeometryPropertyPreChange(TSharedPtr<IPropertyHandle> PropertyHandle,FPhysicsAssetEditorSharedData * const SharedData)
```

AST · строки 33–39

```
35 Если (SharedData)
37   Вызывает SharedData->RecordSelectedCoM()
```

<a id="sym-1075933"></a>

## OnGeometryPropertyChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 41 · function

```
void OnGeometryPropertyChanged(TSharedPtr<IPropertyHandle> PropertyHandle,FPhysicsAssetEditorSharedData * const SharedData)
```

AST · строки 41–48

```
43 Если (SharedData)
45   Вызывает SharedData->PostManipulationUpdateCoM()
46   Вызывает SharedData->RefreshPhysicsAssetChange(SharedData->PhysicsAsset, false)
```

<a id="sym-1075934"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::MakeInstance

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 52 · function

```
TSharedRef<IDetailCustomization> FPhysicsAssetEditorBodySetupDetailsCustomization::MakeInstance()
```

AST · строки 52–55

```
54 Возвращает MakeShared<FPhysicsAssetEditorBodySetupDetailsCustomization>()
```

<a id="sym-1075935"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::FPhysicsAssetEditorBodySetupDetailsCustomization

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 57 · function

```
FPhysicsAssetEditorBodySetupDetailsCustomization::FPhysicsAssetEditorBodySetupDetailsCustomization()
```

AST · строки 57–59

```
58 Инициализирует — : SharedData(nullptr)
59 Пустое тело функции.
```

<a id="sym-1075936"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 61 · function

```
void FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 61–109

```
63 Объявляет — const UPhysicsAsset* PhysicsAsset = nullptr;
67 Объявляет — TArray< TWeakObjectPtr<UObject> > ObjectsToBeCustomized;
68 Вызывает DetailLayout.GetObjectsBeingCustomized(ObjectsToBeCustomized)
70 Перебор — for (TWeakObjectPtr<UObject> ObjectPtr : ObjectsToBeCustomized)
72   Если (ObjectPtr.IsValid())
74     Если (USkeletalBodySetup* const SkeletalBodySetup = Cast<USkeletalBodySetup>(ObjectPtr.Get()))
76       Записывает в PhysicsAsset значение Cast<UPhysicsAsset>(SkeletalBodySetup->GetOuter())
77       Выходит из ближайшего цикла или switch — break;
84 Цикл — for (TObjectIterator<UPhysicsAssetEditorSkeletalMeshComponent> Itr; Itr; ++Itr)
86   Если (PhysicsAsset && (Itr->SharedData->PhysicsAsset == PhysicsAsset))
88     Записывает в SharedData значение Itr->SharedData
89     Выходит из ближайшего цикла или switch — break;
93 Вызывает FBodySetupDetails::CustomizeDetails(DetailLayout)
96 Объявляет — FPhysicsAssetEditorSharedData* const PhysicsAssetSharedData = SharedData;
98 Если (TSharedPtr<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBodySetup, PhysicsType), UBodySetupCore::StaticClass()))
100   Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([PropertyHandle, PhysicsAssetSharedData]() { OnPhysicsTypePropertyChanged(PropertyHandle, PhysicsAssetSharedData); }))
103 Если (TSharedPtr<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBodySetup, AggGeom)))
105   Вызывает PropertyHandle->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateLambda([PropertyHandle, PhysicsAssetSharedData]() { OnGeometryPropertyPreChange(PropertyHandle, PhysicsAssetSharedData); }))
106   Вызывает PropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateLambda([PropertyHandle, PhysicsAssetSharedData]() { OnGeometryPropertyChanged(PropertyHandle, PhysicsAssetSharedData); }))
```

<a id="sym-1075937"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails::__anon296cb8770102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 100 · function

```
FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails::__anon296cb8770102()
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [PropertyHandle, PhysicsAssetSharedData]
100 Вызывает OnPhysicsTypePropertyChanged(PropertyHandle, PhysicsAssetSharedData)
```

<a id="sym-1075938"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails::__anon296cb8770202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 105 · function

```
FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails::__anon296cb8770202()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [PropertyHandle, PhysicsAssetSharedData]
105 Вызывает OnGeometryPropertyPreChange(PropertyHandle, PhysicsAssetSharedData)
```

<a id="sym-1075939"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails::__anon296cb8770302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 106 · function

```
FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails::__anon296cb8770302()
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [PropertyHandle, PhysicsAssetSharedData]
106 Вызывает OnGeometryPropertyChanged(PropertyHandle, PhysicsAssetSharedData)
```

<a id="sym-1075940"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 111 · function

```
void FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

AST · строки 111–205

```
113 Объявляет — IDetailCategoryBuilder& PhysicsCategory = DetailBuilder.EditCategory("Physics");
115 Объявляет — TSharedPtr<IPropertyHandle> COMOffsetProperty = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, COMNudge));
117 Объявляет — TSharedPtr<SHorizontalBox> ValueContent = SNew(SHorizontalBox);
119 Объявляет — const FSlateIcon WorldSpaceIcon(FAppStyle::GetAppStyleSetName(), TEXT("EditorViewport.RelativeCoordinateSystem_World"));
120 Объявляет — const FSlateIcon LocalSpaceIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Transform"));
122 Объявляет — auto AddComponent = [this, ValueContent, COMOffsetProperty, WorldSpaceIcon, LocalSpaceIcon](const FName ComponentName, const EAxis::Type Axis) { if (TSharedPtr<IPropertyHandle> ComponentHandle = COMOffsetProperty->GetChildHandle(ComponentName)) { const float HorizontalPadding = 2.0f; const float VerticalPadding = 2.0f; ValueContent->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(HorizontalPadding, VerticalPadding) [ ComponentHandle->CreatePropertyNameWidget() ]; ValueContent->AddSlot() .AutoWidth() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(HorizontalPadding, VerticalPadding) [ ComponentHandle->CreatePropertyValueWidget() ]; ValueContent->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(FMargin(0.0f,2.0f)) .ContentScale(FVector2D(0.8f, 0.8f)) .OnClicked_Lambda([this, Axis]() { return this->ToggleFixCOMInComponentSpace(Axis); }) .ButtonColorAndOpacity(FSlateColor::UseForeground()) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this, Axis, WorldSpaceIcon, LocalSpaceIcon]() { return (this->IsCOMAxisFixedInComponentSpace(Axis)) ? WorldSpaceIcon.GetIcon() : LocalSpaceIcon.GetIcon(); }) .ToolTipText_Lambda([this, Axis]() { return (this->IsCOMAxisFixedInComponentSpace(Axis)) ? LOCTEXT("ToolTipDeactivateCOMFixedInComponentSpace", "Center of Mass position is currently fixed in component space on this axis. When the physics body is moved the CoM offset will automatically update to maintain the current position. This will only have an effect in the editor. Click to toggle this behavior (Shift + Click to toggle all axis).") : LOCTEXT("ToolTipActivateCOMFixedInComponentSpace", "Center of Mass position is currently fixed in local space on this axis. When the physics body is moved the CoM offset will move with it to maintain the current position relative to the body. This will only have an effect in the editor. Click to toggle this behavior (Shift + Click to toggle all axis)."); }) ] ]; } };
173 Вызывает AddComponent(GET_MEMBER_NAME_CHECKED(FVector, X), EAxis::X)
174 Вызывает AddComponent(GET_MEMBER_NAME_CHECKED(FVector, Y), EAxis::Y)
175 Вызывает AddComponent(GET_MEMBER_NAME_CHECKED(FVector, Z), EAxis::Z)
177 Операция — PhysicsCategory.AddCustomRow(COMOffsetProperty->GetPropertyDisplayName(), true) .NameContent() [ COMOffsetProperty->CreatePropertyNameWidget() ] .ValueContent() [ ValueContent.ToSharedRef() ] .ExtensionContent() [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ResetButtonTooltip", "Reset property value to its default value.")) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0) .OnClicked_Lambda([this, COMOffsetProperty]() { COMOffsetProperty->ResetToDefault(); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
202 Вызывает BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, COMNudge))->MarkHiddenByCustomization()
204 Вызывает COMOffsetProperty->MarkHiddenByCustomization()
```

<a id="sym-1075941"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 123 · function

```
FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770402(const FName ComponentName, const EAxis::Type Axis)
```

Лямбда AST · строки 123–171

```
122 Захват лямбды — [this, ValueContent, COMOffsetProperty, WorldSpaceIcon, LocalSpaceIcon]
124 Если (TSharedPtr<IPropertyHandle> ComponentHandle = COMOffsetProperty->GetChildHandle(ComponentName))
126   Объявляет — const float HorizontalPadding = 2.0f;
127   Объявляет — const float VerticalPadding = 2.0f;
129   Операция — ValueContent->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(HorizontalPadding, VerticalPadding) [ ComponentHandle->CreatePropertyNameWidget() ]
138   Операция — ValueContent->AddSlot() .AutoWidth() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(HorizontalPadding, VerticalPadding) [ ComponentHandle->CreatePropertyValueWidget() ]
148   Операция — ValueContent->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(FMargin(0.0f,2.0f)) .ContentScale(FVector2D(0.8f, 0.8f)) .OnClicked_Lambda([this, Axis]() { return this->ToggleFixCOMInComponentSpace(Axis); }) .ButtonColorAndOpacity(FSlateColor::UseForeground()) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this, Axis, WorldSpaceIcon, LocalSpaceIcon]() { return (this->IsCOMAxisFixedInComponentSpace(Axis)) ? WorldSpaceIcon.GetIcon() : LocalSpaceIcon.GetIcon(); }) .ToolTipText_Lambda([this, Axis]() { return (this->IsCOMAxisFixedInComponentSpace(Axis)) ? LOCTEXT("ToolTipDeactivateCOMFixedInComponentSpace", "Center of Mass position is currently fixed in component space on this axis. When the physics body is moved the CoM offset will automatically update to maintain the current position. This will only have an effect in the editor. Click to toggle this behavior (Shift + Click to toggle all axis).") : LOCTEXT("ToolTipActivateCOMFixedInComponentSpace", "Center of Mass position is currently fixed in local space on this axis. When the physics body is moved the CoM offset will move with it to maintain the current position relative to the body. This will only have an effect in the editor. Click to toggle this behavior (Shift + Click to toggle all axis)."); }) ] ]
```

<a id="sym-1075942"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770402::__anon296cb8770502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 157 · function

```
FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770402::__anon296cb8770502()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [this, Axis]
157 Возвращает this->ToggleFixCOMInComponentSpace(Axis)
```

<a id="sym-1075943"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770402::__anon296cb8770602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 163 · function

```
FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770402::__anon296cb8770602()
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [this, Axis, WorldSpaceIcon, LocalSpaceIcon]
163 Возвращает (this->IsCOMAxisFixedInComponentSpace(Axis)) ? WorldSpaceIcon.GetIcon() : LocalSpaceIcon.GetIcon()
```

<a id="sym-1075944"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770402::__anon296cb8770702

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 165 · function

```
FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770402::__anon296cb8770702()
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this, Axis]
165 Возвращает (this->IsCOMAxisFixedInComponentSpace(Axis)) ? LOCTEXT("ToolTipDeactivateCOMFixedInComponentSpace", "Center of Mass position is currently fixed in component space on this axis. When the physics body is moved the CoM offset will automatically update to maintain the current position. This will only have an effect in the editor. Click to toggle this behavior (Shift + Click to toggle all axis).") : LOCTEXT("ToolTipActivateCOMFixedInComponentSpace", "Center of Mass position is currently fixed in local space on this axis. When the physics body is moved the CoM offset will move with it to maintain the current position relative to the body. This will only have an effect in the editor. Click to toggle this behavior (Shift + Click to toggle all axis).")
```

<a id="sym-1075945"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770802

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 193 · function

```
FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge::__anon296cb8770802()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [this, COMOffsetProperty]
193 Вызывает COMOffsetProperty->ResetToDefault()
193 Возвращает FReply::Handled()
```

<a id="sym-1075946"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::ToggleFixCOMInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 207 · function

```
FReply FPhysicsAssetEditorBodySetupDetailsCustomization::ToggleFixCOMInComponentSpace(const EAxis::Type Axis)
```

AST · строки 207–223

```
209 Объявляет — const bool bIsCOMFixed = IsCOMAxisFixedInComponentSpace(Axis);
211 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
213   Вызывает SetCoMAxisFixedInComponentSpace(EAxis::X, !bIsCOMFixed)
214   Вызывает SetCoMAxisFixedInComponentSpace(EAxis::Y, !bIsCOMFixed)
215   Вызывает SetCoMAxisFixedInComponentSpace(EAxis::Z, !bIsCOMFixed)
217 Иначе
219   Вызывает SetCoMAxisFixedInComponentSpace(Axis, !bIsCOMFixed)
222 Возвращает FReply::Handled()
```

<a id="sym-1075947"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::IsCOMAxisFixedInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 225 · function

```
bool FPhysicsAssetEditorBodySetupDetailsCustomization::IsCOMAxisFixedInComponentSpace(const EAxis::Type Axis) const
```

AST · строки 225–238

```
227 Объявляет — bool bIsCOMFixed = true;
229 Если (SharedData)
231   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
233     Обновляет bIsCOMFixed операцией &= с SharedData->IsCoMAxisFixedInComponentSpace(SelectedBody.Index, Axis)
237 Возвращает bIsCOMFixed
```

<a id="sym-1075948"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::SetCoMAxisFixedInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.cpp, строка 240 · function

```
void FPhysicsAssetEditorBodySetupDetailsCustomization::SetCoMAxisFixedInComponentSpace(const EAxis::Type Axis,const bool bCOMFixed) const
```

AST · строки 240–249

```
242 Если (SharedData)
244   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
246     Вызывает SharedData->SetCoMAxisFixedInComponentSpace(SelectedBody.Index, Axis, bCOMFixed)
```

<a id="sym-1075949"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::MakeInstance

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.h, строка 28 · prototype

```
TSharedRef<IDetailCustomization> FPhysicsAssetEditorBodySetupDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075934)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1075950"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::FPhysicsAssetEditorBodySetupDetailsCustomization

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.h, строка 30 · prototype

```
FPhysicsAssetEditorBodySetupDetailsCustomization::FPhysicsAssetEditorBodySetupDetailsCustomization()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075935)

<a id="sym-1075951"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.h, строка 33 · prototype

```
void FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075936)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1075952"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.h, строка 35 · prototype

```
void FPhysicsAssetEditorBodySetupDetailsCustomization::CustomizeCoMNudge(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075940)

<a id="sym-1075953"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::ToggleFixCOMInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.h, строка 36 · prototype

```
FReply FPhysicsAssetEditorBodySetupDetailsCustomization::ToggleFixCOMInComponentSpace(const EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075946)

<a id="sym-1075954"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::IsCOMAxisFixedInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.h, строка 37 · prototype

```
bool FPhysicsAssetEditorBodySetupDetailsCustomization::IsCOMAxisFixedInComponentSpace(const EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075947)

<a id="sym-1075955"></a>

## FPhysicsAssetEditorBodySetupDetailsCustomization::SetCoMAxisFixedInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorBodySetupDetailsCustomization.h, строка 38 · prototype

```
void FPhysicsAssetEditorBodySetupDetailsCustomization::SetCoMAxisFixedInComponentSpace(const EAxis::Type Axis,const bool bCoMFixed) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075948)

<a id="sym-1075956"></a>

## FPhysicsAssetEditorEditMode::FPhysicsAssetEditorEditMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 40 · function

```
FPhysicsAssetEditorEditMode::FPhysicsAssetEditorEditMode()
```

AST · строки 40–54

```
41 Инициализирует — : MinPrimSize(0.5f) , PhysicsAssetEditor_TranslateSpeed(0.25f) , PhysicsAssetEditor_RotateSpeed(1.0f * (PI / 180.0f)) , PhysicsAssetEditor_LightRotSpeed(0.22f) , SimHoldDistanceChangeDelta(20.0f) , SimMinHoldDistance(10.0f) , SimGrabMoveSpeed(1.0f)
50 Записывает в bDrawGrid значение false
52 Записывает в PhysicsAssetEditorFont значение GEngine->GetSmallFont()
53 Вызывает check(PhysicsAssetEditorFont)
```

<a id="sym-1075957"></a>

## FPhysicsAssetEditorEditMode::Enter

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 56 · function

```
void FPhysicsAssetEditorEditMode::Enter()
```

AST · строки 56–68

```
58 Вызывает IPersonaEditMode::Enter()
60 Если (UModeManagerInteractiveToolsContext* Context = GetModeManager()->GetInteractiveToolsContext())
62   Вызывает Context->OnBuildViewportInteractions().AddSPLambda(this, [this](UViewportInteractionsBehaviorSource* Source) { UPhysicsAssetSimInteraction* NewSimInteraction = Source->AddInteraction<UPhysicsAssetSimInteraction>(true); NewSimInteraction->SetEditMode(this); })
```

<a id="sym-1075958"></a>

## FPhysicsAssetEditorEditMode::Enter::__anon9f055fe40102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 63 · function

```
FPhysicsAssetEditorEditMode::Enter::__anon9f055fe40102(UViewportInteractionsBehaviorSource* Source)
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [this]
64 Объявляет — UPhysicsAssetSimInteraction* NewSimInteraction = Source->AddInteraction<UPhysicsAssetSimInteraction>(true);
65 Вызывает NewSimInteraction->SetEditMode(this)
```

<a id="sym-1075959"></a>

## FPhysicsAssetEditorEditMode::Exit

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 70 · function

```
void FPhysicsAssetEditorEditMode::Exit()
```

AST · строки 70–78

```
72 Если (UModeManagerInteractiveToolsContext* Context = GetModeManager()->GetInteractiveToolsContext())
74   Вызывает Context->OnBuildViewportInteractions().RemoveAll(this)
77 Вызывает IPersonaEditMode::Exit()
```

<a id="sym-1075960"></a>

## FPhysicsAssetEditorEditMode::GetCameraTarget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 80 · function

```
bool FPhysicsAssetEditorEditMode::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 80–139

```
82 Объявляет — bool bHandled = false;
84 Объявляет — float NumSelected = 0.0f;
85 Объявляет — FBox Bounds(ForceInit);
87 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedObject : SharedData->UniqueSelectionReferencingBodies())
89   Объявляет — int32 BoneIndex = SharedData->EditorSkelComp->GetBoneIndex(SharedData->PhysicsAsset->SkeletalBodySetups[SelectedObject.GetIndex()]->BoneName);
90   Объявляет — UBodySetup* BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedObject.GetIndex()];
91   Объявляет — const FKAggregateGeom& AggGeom = BodySetup->AggGeom;
93   Объявляет — FTransform BoneTM = SharedData->EditorSkelComp->GetBoneTransform(BoneIndex);
94   Объявляет — const float Scale = BoneTM.GetScale3D().GetAbsMax();
95   Вызывает BoneTM.RemoveScaling()
97   Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::Sphere)
99     Обновляет Bounds операцией += с AggGeom.SphereElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, Scale)
101   Иначе
101     Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::Box)
103       Обновляет Bounds операцией += с AggGeom.BoxElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, Scale)
105     Иначе
105       Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::Sphyl)
107         Обновляет Bounds операцией += с AggGeom.SphylElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, Scale)
109       Иначе
109         Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::Convex)
111           Обновляет Bounds операцией += с AggGeom.ConvexElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, BoneTM.GetScale3D())
113         Иначе
113           Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::TaperedCapsule)
115             Обновляет Bounds операцией += с AggGeom.TaperedCapsuleElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, Scale)
117           Иначе
117             Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::LevelSet)
119               Обновляет Bounds операцией += с AggGeom.LevelSetElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, BoneTM.GetScale3D())
121             Иначе
121               Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::SkinnedLevelSet)
123                 Обновляет Bounds операцией += с AggGeom.SkinnedLevelSetElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, BoneTM.GetScale3D())
126   Записывает в bHandled значение true
129 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedConstraint : SharedData->SelectedConstraints())
131   Обновляет Bounds операцией += с SharedData->GetConstraintWorldTM(&SelectedConstraint, EConstraintFrame::Frame2).GetLocation()
132   Записывает в bHandled значение true
135 Записывает в OutTarget.Center значение Bounds.GetCenter()
136 Записывает в OutTarget.W значение Bounds.GetExtent().Size()
138 Возвращает bHandled
```

<a id="sym-1075961"></a>

## FPhysicsAssetEditorEditMode::GetAnimPreviewScene

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 141 · function

```
IPersonaPreviewScene & FPhysicsAssetEditorEditMode::GetAnimPreviewScene() const
```

Границы Ctags · строки 141–144

```
143 Возвращает *static_cast<IPersonaPreviewScene*>(static_cast<FAssetEditorModeManager*>(Owner)->GetPreviewScene())
```

<a id="sym-1075962"></a>

## FPhysicsAssetEditorEditMode::GetOnScreenDebugInfo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 146 · function

```
void FPhysicsAssetEditorEditMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

AST · строки 146–149

```
147 Пустое тело функции.
```

<a id="sym-1075963"></a>

## FPhysicsAssetEditorEditMode::StartTracking

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 151 · function

```
bool FPhysicsAssetEditorEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 151–160

```
153 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
154 Если (CurrentAxis == EAxisList::None)
156   Возвращает false
159 Возвращает HandleBeginTransform()
```

<a id="sym-1075964"></a>

## FPhysicsAssetEditorEditMode::EndTracking

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 162 · function

```
bool FPhysicsAssetEditorEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Возвращает результат HandleEndTransform с аргументами InViewportClient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает HandleEndTransform(InViewportClient)
```

<a id="sym-1075965"></a>

## FPhysicsAssetEditorEditMode::BeginTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 167 · function

```
bool FPhysicsAssetEditorEditMode::BeginTransform(const FGizmoState & InState)
```

Возвращает результат HandleBeginTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает HandleBeginTransform()
```

<a id="sym-1075966"></a>

## FPhysicsAssetEditorEditMode::EndTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 172 · function

```
bool FPhysicsAssetEditorEditMode::EndTransform(const FGizmoState & InState)
```

AST · строки 172–175

```
174 Возвращает HandleEndTransform(Owner->GetFocusedViewportClient())
```

<a id="sym-1075967"></a>

## FPhysicsAssetEditorEditMode::HandleBeginTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 177 · function

```
bool FPhysicsAssetEditorEditMode::HandleBeginTransform()
```

AST · строки 177–254

```
179 Если (!SharedData->bRunningSimulation && !SharedData->IsManipulating())
181   Объявляет — bool bManipulating = false;
183   Если (SharedData->GetSelectedBodyOrPrimitive() || SharedData->GetSelectedConstraint() || SharedData->GetSelectedCoM())
185     Если (SharedData->GetSelectedBodyOrPrimitive())
187       Вызывает GEditor->BeginTransaction(NSLOCTEXT("UnrealEd", "MoveElement", "Move Element"))
189     Иначе
189       Если (SharedData->GetSelectedCoM())
191         Вызывает GEditor->BeginTransaction(NSLOCTEXT("UnrealEd", "MoveCoM", "Move Center of Mass"))
193       Иначе
195         Вызывает GEditor->BeginTransaction(NSLOCTEXT("UnrealEd", "MoveConstraint", "Move Constraint"))
199   Если (SharedData->GetSelectedBodyOrPrimitive())
201     Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->SelectedPrimitives())
203       Вызывает SharedData->PhysicsAsset->SkeletalBodySetups[SelectedBody.Index]->Modify()
206     Записывает в bManipulating значение true
209   Если (SharedData->GetSelectedCoM())
211     Перебор — for(const FPhysicsAssetEditorSharedData::FSelection& SelectedCoM : SharedData->SelectedCoMs())
213       Вызывает SharedData->PhysicsAsset->SkeletalBodySetups[SelectedCoM.Index]->Modify()
216     Записывает в bManipulating значение true
219   Если (SharedData->GetSelectedConstraint())
221     Объявляет — const TArray<FPhysicsAssetEditorSharedData::FSelection> SelectedConstraints = SharedData->SelectedConstraints().ToArray();
223     Объявляет — const int32 Count = SelectedConstraints.Num();
224     Вызывает ManConTM.SetNumUninitialized(Count)
225     Вызывает StartManRelConTM.SetNumUninitialized(Count)
226     Вызывает StartManParentConTM.SetNumUninitialized(Count)
227     Вызывает StartManChildConTM.SetNumUninitialized(Count)
229     Цикл — for (int32 i = 0; i < Count; ++i)
231       Объявляет — const FPhysicsAssetEditorSharedData::FSelection& Constraint = SelectedConstraints[i];
232       Вызывает SharedData->PhysicsAsset->ConstraintSetup[Constraint.Index]->Modify()
234       Объявляет — const FTransform WParentFrame = SharedData->GetConstraintWorldTM(&Constraint, EConstraintFrame::Frame2);
235       Объявляет — const FTransform WChildFrame = SharedData->GetConstraintWorldTM(&Constraint, EConstraintFrame::Frame1);
236       Объявляет — const UPhysicsConstraintTemplate* Setup = SharedData->PhysicsAsset->ConstraintSetup[Constraint.Index];
238       Записывает в ManConTM[i] значение FTransform::Identity
239       Записывает в StartManRelConTM[i] значение WChildFrame * WParentFrame.Inverse()
240       Записывает в StartManParentConTM[i] значение Setup->DefaultInstance.GetRefFrame(EConstraintFrame::Frame2)
241       Записывает в StartManChildConTM[i] значение Setup->DefaultInstance.GetRefFrame(EConstraintFrame::Frame1)
244     Записывает в bManipulating значение true
247   Если (bManipulating)
249     Вызывает SharedData->BeginManipulation()
253 Возвращает SharedData->IsManipulating()
```

<a id="sym-1075968"></a>

## FPhysicsAssetEditorEditMode::HandleEndTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 256 · function

```
bool FPhysicsAssetEditorEditMode::HandleEndTransform(FEditorViewportClient * InViewportClient) const
```

AST · строки 256–284

```
258 Если (SharedData->IsManipulating())
260   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedObject : SharedData->SelectedPrimitives())
262     Объявляет — UBodySetup* const BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedObject.GetIndex()];
264     Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::Convex)
266       Вызывает BodySetup->InvalidatePhysicsData()
267       Вызывает BodySetup->CreatePhysicsMeshes()
271   Вызывает SharedData->EndManipulation()
273   Вызывает GEditor->EndTransaction()
275   Если (InViewportClient)
277     Вызывает InViewportClient->Invalidate()
280   Возвращает true
283 Возвращает false
```

<a id="sym-1075969"></a>

## FPhysicsAssetEditorEditMode::InputKey

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 286 · function

```
bool FPhysicsAssetEditorEditMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey Key,EInputEvent Event)
```

AST · строки 286–339

```
288 Объявляет — int32 HitX = InViewport->GetMouseX();
289 Объявляет — int32 HitY = InViewport->GetMouseY();
290 Объявляет — bool bCtrlDown = InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
291 Объявляет — bool bShiftDown = InViewport->KeyState(EKeys::LeftShift) || InViewport->KeyState(EKeys::RightShift);
293 Объявляет — bool bHandled = false;
294 Если (SharedData->bRunningSimulation)
296   Если (Key == EKeys::RightMouseButton || Key == EKeys::LeftMouseButton)
298     Если (Event == IE_Pressed)
300       Записывает в bHandled значение SimMousePress(InViewportClient, Key)
302     Иначе
302       Если (Event == IE_Released)
304         Записывает в bHandled значение SimMouseRelease()
306       Иначе
309         Записывает в bHandled значение true
312   Иначе
312     Если (Key == EKeys::MouseScrollUp)
314       Записывает в bHandled значение SimMouseWheelUp(InViewportClient)
316     Иначе
316       Если (Key == EKeys::MouseScrollDown)
318         Записывает в bHandled значение SimMouseWheelDown(InViewportClient)
320       Иначе
320         Если (InViewportClient->IsFlightCameraActive())
324           Записывает в bHandled значение true
328 Если (!bHandled)
330   Записывает в bHandled значение IPersonaEditMode::InputKey(InViewportClient, InViewport, Key, Event)
333 Если (bHandled)
335   Вызывает InViewportClient->Invalidate()
338 Возвращает bHandled
```

<a id="sym-1075970"></a>

## FPhysicsAssetEditorEditMode::InputAxis

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 341 · function

```
bool FPhysicsAssetEditorEditMode::InputAxis(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

AST · строки 341–376

```
343 Объявляет — bool bHandled = false;
345 Если (SharedData->IsManipulating())
350   Если (SharedData->bRunningSimulation)
352     Объявляет — const UModeManagerInteractiveToolsContext* Context = GetModeManager()->GetInteractiveToolsContext();
353     Если (!Context || !Context->UsesViewportInteractions())
355       Если (Key == EKeys::MouseX)
357         Вызывает SimMouseMove(InViewportClient, Delta, 0.0f)
359       Иначе
359         Если (Key == EKeys::MouseY)
361           Вызывает SimMouseMove(InViewportClient, 0.0f, Delta)
364     Записывает в bHandled значение true
368 Если (!bHandled)
370   Записывает в bHandled значение IPersonaEditMode::InputAxis(InViewportClient, InViewport, ControllerId, Key, Delta, DeltaTime)
373 Вызывает InViewportClient->Invalidate()
375 Возвращает bHandled
```

<a id="sym-1075971"></a>

## FPhysicsAssetEditorEditMode::InputDelta

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 378 · function

```
bool FPhysicsAssetEditorEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 378–612

```
380 Объявляет — auto GetLocalRotation = [this](FEditorViewportClient* InLocalViewportClient, const FRotator& InRotation, const FTransform& InWidgetTM) { FRotator Rotation = InRotation; if(InLocalViewportClient->GetWidgetCoordSystemSpace() == COORD_Local) { // When using local coords, we should rotate in EACH objects local space, not the space of the first selected. // We receive deltas in the local coord space, so we need to transform back FMatrix CoordSpace; GetCustomInputCoordinateSystem(CoordSpace, nullptr); FMatrix WidgetDeltaRotation = CoordSpace * FRotationMatrix(Rotation) * CoordSpace.Inverse(); // Now transform into this object's local space FMatrix ObjectMatrix = InWidgetTM.ToMatrixNoScale().RemoveTranslation(); Rotation = (ObjectMatrix.Inverse() * WidgetDeltaRotation * ObjectMatrix).Rotator(); } return Rotation; };
400 Объявляет — auto GetLocalTranslation = [this](FEditorViewportClient* InLocalViewportClient, const FVector& InDrag, const FTransform& InWidgetTM) { FVector Translation = InDrag; if (InLocalViewportClient->GetWidgetCoordSystemSpace() == COORD_Local) { // When using local coords, we should translate in EACH objects local space, not the space of the first selected. // We receive deltas in the local coord space, so we need to transform back FMatrix CoordSpace; GetCustomInputCoordinateSystem(CoordSpace, nullptr); // Now transform into this object's local space FMatrix ObjectMatrix = InWidgetTM.ToMatrixNoScale().RemoveTranslation(); Translation = ObjectMatrix.TransformVector(CoordSpace.Inverse().TransformVector(InDrag)); } return Translation; };
419 Объявляет — bool bHandled = false;
420 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
421 Если (!SharedData->bRunningSimulation && SharedData->IsManipulating() && CurrentAxis != EAxisList::None)
423   Перебор — for(const FPhysicsAssetEditorSharedData::FSelection& SelectedObject : SharedData->SelectedPrimitives())
425     Если (SharedData->IsManipulating())
427       Объявляет — float BoneScale = 1.f;
428       Объявляет — int32 BoneIndex = SharedData->EditorSkelComp->GetBoneIndex(SharedData->PhysicsAsset->SkeletalBodySetups[SelectedObject.GetIndex()]->BoneName);
430       Объявляет — FTransform BoneTM = SharedData->EditorSkelComp->GetBoneTransform(BoneIndex);
431       Записывает в BoneScale значение BoneTM.GetScale3D().GetAbsMax()
432       Вызывает BoneTM.RemoveScaling()
434       Объявляет — FTransform SelectedObjectWidgetTM = SharedData->EditorSkelComp->GetPrimitiveTransform(BoneTM, SelectedObject.GetIndex(), SelectedObject.GetPrimitiveType(), SelectedObject.PrimitiveIndex, BoneScale);
435       Объявляет — FTransform ManipulateTM;
437       Если (InViewportClient->GetWidgetMode() == UE::Widget::WM_Translate || InViewportClient->GetWidgetMode() == UE::Widget::WM_Rotate)
439         Если (InViewportClient->GetWidgetMode() == UE::Widget::WM_Translate)
441           Объявляет — FVector DragToUse = GetLocalTranslation(InViewportClient, InDrag, SelectedObjectWidgetTM);
442           Объявляет — FVector Dir = SelectedObjectWidgetTM.InverseTransformVector(DragToUse.GetSafeNormal());
443           Объявляет — FVector DragVec = Dir * DragToUse.Size() / BoneScale;
445           Вызывает ManipulateTM.AddToTranslation(DragVec)
447         Иначе
447           Если (InViewportClient->GetWidgetMode() == UE::Widget::WM_Rotate)
449             Объявляет — FRotator RotatorToUse = GetLocalRotation(InViewportClient, InRot, SelectedObjectWidgetTM);
451             Объявляет — FVector Axis;
452             Объявляет — float Angle;
453             Вызывает RotatorToUse.Quaternion().ToAxisAndAngle(Axis, Angle)
455             Записывает в Axis значение SelectedObjectWidgetTM.InverseTransformVectorNoScale(Axis)
457             Объявляет — const FQuat Start = ManipulateTM.GetRotation();
458             Объявляет — const FQuat Delta = FQuat(Axis, Angle);
459             Объявляет — const FQuat Result = Delta * Start;
461             Записывает в ManipulateTM значение FTransform(Result)
464         Объявляет — UBodySetup* BodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedObject.GetIndex()];
465         Объявляет — FKAggregateGeom* AggGeom = &BodySetup->AggGeom;
468         Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::Sphere)
470           Записывает в AggGeom->SphereElems[SelectedObject.PrimitiveIndex].Center значение (ManipulateTM * AggGeom->SphereElems[SelectedObject.PrimitiveIndex].GetTransform()).GetLocation()
472         Иначе
472           Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::Box)
474             Вызывает AggGeom->BoxElems[SelectedObject.PrimitiveIndex].SetTransform(ManipulateTM * AggGeom->BoxElems[SelectedObject.PrimitiveIndex].GetTransform())
476           Иначе
476             Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::Sphyl)
478               Вызывает AggGeom->SphylElems[SelectedObject.PrimitiveIndex].SetTransform(ManipulateTM * AggGeom->SphylElems[SelectedObject.PrimitiveIndex].GetTransform())
480             Иначе
480               Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::TaperedCapsule)
482                 Вызывает AggGeom->TaperedCapsuleElems[SelectedObject.PrimitiveIndex].SetTransform(ManipulateTM * AggGeom->TaperedCapsuleElems[SelectedObject.PrimitiveIndex].GetTransform())
484               Иначе
484                 Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::LevelSet)
486                   Вызывает AggGeom->LevelSetElems[SelectedObject.PrimitiveIndex].SetTransform(ManipulateTM * AggGeom->LevelSetElems[SelectedObject.PrimitiveIndex].GetTransform())
488                 Иначе
488                   Если (SelectedObject.GetPrimitiveType() == EAggCollisionShape::Convex)
490                     Вызывает AggGeom->ConvexElems[SelectedObject.PrimitiveIndex].SetTransform(ManipulateTM * AggGeom->ConvexElems[SelectedObject.PrimitiveIndex].GetTransform())
493       Иначе
493         Если (InViewportClient->GetWidgetMode() == UE::Widget::WM_Scale)
495           Вызывает ModifyPrimitiveSize(SelectedObject.GetIndex(), SelectedObject.GetPrimitiveType(), SelectedObject.GetPrimitiveIndex(), InScale)
498       Записывает в bHandled значение true
502   Если (bHandled)
504     Вызывает SharedData->UpdateClothPhysics()
507   Цикл — for (UPhysicsAssetEditorSelection::Iterator SelectedConstraintIterator = SharedData->SelectedConstraints().CreateConstIterator(); SelectedConstraintIterator; ++SelectedConstraintIterator)
509     Если (SharedData->IsManipulating())
511       Объявляет — const FPhysicsAssetEditorSharedData::FSelection& SelectedObject = *SelectedConstraintIterator;
512       Объявляет — const int32 SelectedConstraintIndex = SelectedConstraintIterator.GetIndexIntoFilteredSelection();
514       Объявляет — float BoneScale = 1.f;
515       Объявляет — FTransform SelectedObjectWidgetTM = SharedData->GetConstraintMatrix(SelectedObject.GetIndex(), GetConstraintFrameForWidget(), 1.f);
516       Объявляет — FTransform& ManipulateTM = ManConTM[SelectedConstraintIndex];
518       Если (InViewportClient->GetWidgetMode() == UE::Widget::WM_Translate)
520         Объявляет — FVector DragToUse = GetLocalTranslation(InViewportClient, InDrag, SelectedObjectWidgetTM);
521         Объявляет — FVector Dir = SelectedObjectWidgetTM.InverseTransformVector(DragToUse.GetSafeNormal());
522         Объявляет — FVector DragVec = Dir * DragToUse.Size() / BoneScale;
523         Вызывает ManipulateTM.AddToTranslation(DragVec)
525       Иначе
525         Если (InViewportClient->GetWidgetMode() == UE::Widget::WM_Rotate)
527           Объявляет — FRotator RotatorToUse = GetLocalRotation(InViewportClient, InRot, SelectedObjectWidgetTM);
529           Объявляет — FVector Axis;
530           Объявляет — float Angle;
531           Вызывает RotatorToUse.Quaternion().ToAxisAndAngle(Axis, Angle)
533           Записывает в Axis значение SelectedObjectWidgetTM.InverseTransformVectorNoScale(Axis)
535           Объявляет — const FQuat Start = ManipulateTM.GetRotation();
536           Объявляет — const FQuat Delta = FQuat(Axis, Angle);
537           Объявляет — const FQuat Result = Delta * Start;
539           Записывает в ManipulateTM значение FTransform(Result)
544       Объявляет — UPhysicsConstraintTemplate* ConstraintSetup = SharedData->PhysicsAsset->ConstraintSetup[SelectedObject.GetIndex()];
545       Объявляет — FPhysicsAssetRenderSettings* const RenderSettings = SharedData->GetRenderSettings();
547       Если (RenderSettings && !EnumHasAnyFlags(RenderSettings->ConstraintViewportManipulationFlags, EConstraintTransformComponentFlags::AllChild))
550         Вызывает ConstraintSetup->DefaultInstance.SetRefFrame(EConstraintFrame::Frame2, ManipulateTM * StartManParentConTM[SelectedConstraintIndex])
551         Вызывает ConstraintSetup->DefaultInstance.SetRefFrame(EConstraintFrame::Frame1, FTransform(StartManChildConTM[SelectedConstraintIndex]))
553       Иначе
553         Если (RenderSettings && !EnumHasAnyFlags(RenderSettings->ConstraintViewportManipulationFlags, EConstraintTransformComponentFlags::AllParent))
556           Вызывает ConstraintSetup->DefaultInstance.SetRefFrame(EConstraintFrame::Frame1, ManipulateTM * StartManChildConTM[SelectedConstraintIndex])
557           Вызывает ConstraintSetup->DefaultInstance.SetRefFrame(EConstraintFrame::Frame2, FTransform(StartManParentConTM[SelectedConstraintIndex]))
559         Иначе
562           Вызывает ConstraintSetup->DefaultInstance.SetRefFrame(EConstraintFrame::Frame2, ManipulateTM * StartManParentConTM[SelectedConstraintIndex])
563           Вызывает SharedData->SetConstraintRelTM(&SelectedObject, StartManRelConTM[SelectedConstraintIndex])
566       Записывает в bHandled значение true
571   Цикл — for(UPhysicsAssetEditorSelection::Iterator SelectedCoMIterator = SharedData->SelectedCoMs().CreateConstIterator(); SelectedCoMIterator; ++SelectedCoMIterator)
573     Если (SharedData->IsManipulating())
575       Объявляет — const FPhysicsAssetEditorSharedData::FSelection& SelectedObject = *SelectedCoMIterator;
576       Объявляет — FVector* const ManipulatedBodyCoMPosition = SharedData->FindManipulatedBodyCoMPosition(SelectedObject.GetIndex());
577       Вызывает check(ManipulatedBodyCoMPosition)
578       Если (ManipulatedBodyCoMPosition)
580         Объявляет — const int32 SelectedCoMIndex = SelectedCoMIterator.GetIndexIntoFilteredSelection();
582         Объявляет — const int32 BodyIndex = SelectedObject.GetIndex();
583         Объявляет — const int32 BoneIndex = SharedData->EditorSkelComp->GetBoneIndex(SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex]->BoneName);
584         Объявляет — FTransform BoneTM = SharedData->EditorSkelComp->GetBoneTransform(BoneIndex);
585         Объявляет — const float BoneScale = BoneTM.GetScale3D().GetAbsMax();
586         Вызывает BoneTM.RemoveScaling()
587         Объявляет — FTransform SelectedObjectWidgetTM;
588         Вызывает SelectedObjectWidgetTM.SetRotation(BoneTM.GetRotation())
589         Вызывает SelectedObjectWidgetTM.SetTranslation(*ManipulatedBodyCoMPosition)
591         Если (InViewportClient->GetWidgetMode() == UE::Widget::WM_Translate)
593           Объявляет — FVector DragToUse = GetLocalTranslation(InViewportClient, InDrag, SelectedObjectWidgetTM);
594           Объявляет — FVector Dir = DragToUse.GetSafeNormal();
595           Объявляет — FVector DragVec = Dir * DragToUse.Size() / BoneScale;
597           Обновляет *ManipulatedBodyCoMPosition операцией += с DragVec
600           Объявляет — const FVector CalculatedCoMOffset = SharedData->CalculateCoMNudgeForWorldSpacePosition(BodyIndex, *ManipulatedBodyCoMPosition);
601           Записывает в SharedData->EditorSkelComp->Bodies[BodyIndex]->COMNudge значение CalculatedCoMOffset
602           Записывает в SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex]->DefaultInstance.COMNudge значение CalculatedCoMOffset
607     Записывает в bHandled значение true
611 Возвращает bHandled
```

<a id="sym-1075972"></a>

## FPhysicsAssetEditorEditMode::InputDelta::__anon9f055fe40202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 381 · function

```
FPhysicsAssetEditorEditMode::InputDelta::__anon9f055fe40202(FEditorViewportClient* InLocalViewportClient, const FRotator& InRotation, const FTransform& InWidgetTM)
```

Лямбда AST · строки 381–398

```
380 Захват лямбды — [this]
382 Объявляет — FRotator Rotation = InRotation;
384 Если (InLocalViewportClient->GetWidgetCoordSystemSpace() == COORD_Local)
388   Объявляет — FMatrix CoordSpace;
389   Вызывает GetCustomInputCoordinateSystem(CoordSpace, nullptr)
390   Объявляет — FMatrix WidgetDeltaRotation = CoordSpace * FRotationMatrix(Rotation) * CoordSpace.Inverse();
393   Объявляет — FMatrix ObjectMatrix = InWidgetTM.ToMatrixNoScale().RemoveTranslation();
394   Записывает в Rotation значение (ObjectMatrix.Inverse() * WidgetDeltaRotation * ObjectMatrix).Rotator()
397 Возвращает Rotation
```

<a id="sym-1075973"></a>

## FPhysicsAssetEditorEditMode::InputDelta::__anon9f055fe40302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 401 · function

```
FPhysicsAssetEditorEditMode::InputDelta::__anon9f055fe40302(FEditorViewportClient* InLocalViewportClient, const FVector& InDrag, const FTransform& InWidgetTM)
```

Лямбда AST · строки 401–417

```
400 Захват лямбды — [this]
402 Объявляет — FVector Translation = InDrag;
404 Если (InLocalViewportClient->GetWidgetCoordSystemSpace() == COORD_Local)
408   Объявляет — FMatrix CoordSpace;
409   Вызывает GetCustomInputCoordinateSystem(CoordSpace, nullptr)
412   Объявляет — FMatrix ObjectMatrix = InWidgetTM.ToMatrixNoScale().RemoveTranslation();
413   Записывает в Translation значение ObjectMatrix.TransformVector(CoordSpace.Inverse().TransformVector(InDrag))
416 Возвращает Translation
```

<a id="sym-1075974"></a>

## FPhysicsAssetEditorEditMode::Tick

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 614 · function

```
void FPhysicsAssetEditorEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 614–678

```
616 Если (ViewportClient)
618   Если (SharedData->bRunningSimulation)
621     Если (!ViewportClient->IsRealtime())
623       Вызывает SharedData->ToggleSimulation()
625       Вызывает ViewportClient->Invalidate()
628     Объявляет — UWorld* World = SharedData->PreviewScene.Pin()->GetWorld();
629     Объявляет — AWorldSettings* Setting = World->GetWorldSettings();
630     Записывает в Setting->WorldGravityZ значение SharedData->bNoGravitySimulation ? 0.0f : (SharedData->EditorOptions->bUseGravityOverride ? SharedData->EditorOptions->GravityOverrideZ : (UPhysicsSettings::Get()->DefaultGravityZ * SharedData->EditorOptions->GravScale))
631     Записывает в Setting->bWorldGravitySet значение true
634     Записывает в SharedData->EditorSkelComp->AnimationSpaceBases значение SharedData->EditorSkelComp->GetComponentSpaceTransforms()
637     Если (SharedData->PhysicsAsset->SolverType == EPhysicsAssetSolverType::World)
639       Вызывает SharedData->EditorSkelComp->SetPhysicsBlendWeight(SharedData->EditorOptions->PhysicsBlend)
641     Записывает в SharedData->EditorSkelComp->bUpdateJointsFromAnimation значение SharedData->EditorOptions->bUpdateJointsFromAnimation
642     Записывает в SharedData->EditorSkelComp->PhysicsTransformUpdateMode значение SharedData->EditorOptions->PhysicsUpdateMode
644     Объявляет — static FPhysicalAnimationData EmptyProfile;
646     Вызывает SharedData->PhysicalAnimationComponent->ApplyPhysicalAnimationProfileBelow(NAME_None, SharedData->PhysicsAsset->CurrentPhysicalAnimationProfileName, /*Include Self=*/true, /*Clear Not Found=*/true)
650   Объявляет — FPhysicsAssetRenderSettings* const RenderSettings = SharedData->GetRenderSettings();
652   Если (RenderSettings)
654     Записывает в RenderSettings->ConstraintViewportManipulationFlags значение EConstraintTransformComponentFlags::All
656     Если (ViewportClient->IsPrioritizedInputChordPressed(InputChordName_EditConstraintChildTransform))
658       Вызывает EnumRemoveFlags(RenderSettings->ConstraintViewportManipulationFlags, EConstraintTransformComponentFlags::AllParent)
660     Иначе
660       Если (ViewportClient->IsAltPressed())
662         Вызывает EnumRemoveFlags(RenderSettings->ConstraintViewportManipulationFlags, EConstraintTransformComponentFlags::AllChild)
666   Вызывает SharedData->SetGroupSelectionActive(ViewportClient->IsCtrlPressed() || ViewportClient->IsShiftPressed())
669 Вызывает SharedData->UpdateCoM()
671 Если (SharedData->bManipulating)
673   Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedBody : SharedData->UniqueSelectionReferencingBodies())
675     Вызывает SharedData->UpdateOverlappingBodyPairs(SelectedBody.Index)
```

<a id="sym-1075975"></a>

## FPhysicsAssetEditorEditMode::Render

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 680 · function

```
void FPhysicsAssetEditorEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 680–704

```
682 Объявляет — EPhysicsAssetEditorMeshViewMode MeshViewMode = SharedData->GetCurrentMeshViewMode(SharedData->bRunningSimulation);
684 Если (MeshViewMode != EPhysicsAssetEditorMeshViewMode::None)
686   Вызывает SharedData->EditorSkelComp->SetVisibility(true)
688   Если (MeshViewMode == EPhysicsAssetEditorMeshViewMode::Wireframe)
690     Вызывает SharedData->EditorSkelComp->SetForceWireframe(true)
692   Иначе
694     Вызывает SharedData->EditorSkelComp->SetForceWireframe(false)
697 Иначе
699   Вызывает SharedData->EditorSkelComp->SetVisibility(false)
703 Вызывает SharedData->EditorSkelComp->DebugDraw(View, PDI)
```

<a id="sym-1075976"></a>

## FPhysicsAssetEditorEditMode::DrawHUD

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 706 · function

```
void FPhysicsAssetEditorEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 706–785

```
708 Объявляет — float W, H;
709 Вызывает PhysicsAssetEditorFont->GetCharSize(TEXT('L'), W, H)
711 Объявляет — const float XOffset = 5.0f;
712 Объявляет — const float YOffset = 48.0f;
714 Объявляет — FCanvasTextItem TextItem(FVector2D::ZeroVector, FText::GetEmpty(), PhysicsAssetEditorFont, FLinearColor::White);
716 Записывает в TextItem.Text значение FText::GetEmpty()
717 Если (SharedData->bRunningSimulation)
719   Ветка препроцессора — #if PLATFORM_MAC
720     Записывает в TextItem.Text значение LOCTEXT("Sim_Mac", "Command+RightMouse to interact with bodies")
721     Ветка препроцессора — #else
722       Записывает в TextItem.Text значение LOCTEXT("Sim", "Ctrl+RightMouse to interact with bodies")
725 Иначе
725   Если (SharedData->GetSelectedConstraint() != nullptr)
727     Если (ViewportClient->GetWidgetMode() == UE::Widget::WM_Translate)
729       Записывает в TextItem.Text значение LOCTEXT("SingleMove", "Hold ALT to move parent reference frame, SHIFT + ALT to move child reference frame")
731     Иначе
731       Если (ViewportClient->GetWidgetMode() == UE::Widget::WM_Rotate)
733         Записывает в TextItem.Text значение LOCTEXT("SingleRotate", "Hold ALT to rotate parent reference frame, SHIFT + ALT to rotate child reference frame")
737 Вызывает Canvas->DrawItem(TextItem, XOffset, Viewport->GetSizeXY().Y - (3 + H))
740 Если (SharedData->bRunningSimulation)
742   Объявляет — FString PhysWeightString = FString::Printf(TEXT("Phys Blend: %3.0f pct"), SharedData->EditorOptions->PhysicsBlend * 100.f);
743   Объявляет — int32 PWLW, PWLH;
744   Вызывает StringSize(PhysicsAssetEditorFont, PWLW, PWLH, *PhysWeightString)
745   Записывает в TextItem.Text значение FText::FromString(PhysWeightString)
746   Вызывает Canvas->DrawItem(TextItem, Viewport->GetSizeXY().X - (3 + PWLW + 2 * W), Viewport->GetSizeXY().Y - (3 + H))
749 Объявляет — int32 HalfX = (Viewport->GetSizeXY().X - XOffset) / 2;
750 Объявляет — int32 HalfY = Viewport->GetSizeXY().Y / 2;
753 Если (FPhysicsAssetRenderSettings* const RenderSettings = UPhysicsAssetRenderUtilities::GetSettings(SharedData->PhysicsAsset))
755   Если (RenderSettings && !RenderSettings->bHideBodyMass && (RenderSettings->CenterOfMassViewMode != EPhysicsAssetEditorCenterOfMassViewMode::None))
757     Объявляет — const bool bDrawSelectedOnly = RenderSettings->CenterOfMassViewMode == EPhysicsAssetEditorCenterOfMassViewMode::Selected;
760     Цикл — for (int32 BodyIndex = 0, BodyCount = SharedData->EditorSkelComp->Bodies.Num(); BodyIndex < BodyCount; ++BodyIndex)
762       Если (!SharedData->IsBodyHidden(BodyIndex) && (!bDrawSelectedOnly || SharedData->IsBodySelected(BodyIndex)) && !(RenderSettings->bHideCenterOfMassForKinematicBodies && IsBodyKinematic(SharedData->PhysicsAsset.Get(), BodyIndex)))
764         Объявляет — FBodyInstance* BodyInst = SharedData->EditorSkelComp->Bodies[BodyIndex];
765         Вызывает check(BodyInst)
767         Объявляет — FVector BodyCOMPos = SharedData->GetCOMRenderPosition(BodyIndex);
768         Объявляет — float BodyMass = BodyInst->GetBodyMass();
770         Объявляет — FPlane Projection = View->Project(BodyCOMPos);
771         Если (Projection.W > 0.f)
773           Объявляет — const int32 XPos = HalfX + (HalfX * Projection.X) + RenderSettings->COMRenderMassTextOffsetScreenspace;
774           Объявляет — const int32 YPos = HalfY + (HalfY * (Projection.Y * -1)) + RenderSettings->COMRenderMassTextOffsetScreenspace;
776           Объявляет — FString COMString = FString::Printf(TEXT("%3.3f"), BodyMass);
777           Записывает в TextItem.Text значение FText::FromString(COMString)
778           Вызывает TextItem.SetColor(SharedData->COMRenderColor)
779           Вызывает Canvas->DrawItem(TextItem, XPos, YPos)
```

<a id="sym-1075977"></a>

## FPhysicsAssetEditorEditMode::AllowWidgetMove

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 787 · function

```
bool FPhysicsAssetEditorEditMode::AllowWidgetMove()
```

Возвращает результат ShouldDrawWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает ShouldDrawWidget()
```

<a id="sym-1075978"></a>

## FPhysicsAssetEditorEditMode::ShouldDrawWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 792 · function

```
bool FPhysicsAssetEditorEditMode::ShouldDrawWidget() const
```

AST · строки 792–795

```
794 Возвращает !SharedData->bRunningSimulation && (SharedData->GetSelectedBodyOrPrimitive() || SharedData->GetSelectedConstraint() || SharedData->GetSelectedCoM())
```

<a id="sym-1075979"></a>

## FPhysicsAssetEditorEditMode::UsesTransformWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 797 · function

```
bool FPhysicsAssetEditorEditMode::UsesTransformWidget() const
```

Возвращает результат ShouldDrawWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–800

```
799 Возвращает ShouldDrawWidget()
```

<a id="sym-1075980"></a>

## FPhysicsAssetEditorEditMode::UsesTransformWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 802 · function

```
bool FPhysicsAssetEditorEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 802–815

```
804 Если (SharedData->GetSelectedConstraint() && CheckMode == UE::Widget::WM_Scale)
806   Возвращает false
809 Если (SharedData->GetSelectedCoM() && (CheckMode != UE::Widget::WM_Translate))
811   Возвращает false
814 Возвращает ShouldDrawWidget() && (CheckMode == UE::Widget::WM_Scale || CheckMode == UE::Widget::WM_Translate || CheckMode == UE::Widget::WM_Rotate || CheckMode == UE::Widget::WM_None)
```

<a id="sym-1075981"></a>

## FPhysicsAssetEditorEditMode::GetConstraintFrameForWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 817 · function

```
EConstraintFrame::Type FPhysicsAssetEditorEditMode::GetConstraintFrameForWidget() const
```

AST · строки 817–830

```
819 Объявляет — FPhysicsAssetRenderSettings* const RenderSettings = SharedData->GetRenderSettings();
822 Объявляет — EConstraintFrame::Type ConstraintFrame = EConstraintFrame::Frame2;
824 Если (RenderSettings && !EnumHasAnyFlags(RenderSettings->ConstraintViewportManipulationFlags, EConstraintTransformComponentFlags::AllParent))
826   Записывает в ConstraintFrame значение EConstraintFrame::Frame1
829 Возвращает ConstraintFrame
```

<a id="sym-1075982"></a>

## FPhysicsAssetEditorEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 832 · function

```
bool FPhysicsAssetEditorEditMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 832–876

```
835 Если (const FPhysicsAssetEditorSharedData::FSelection* const SelectedPrimitive = SharedData->GetSelectedPrimitive())
837   Если (SharedData->PhysicsAsset->SkeletalBodySetups.IsValidIndex(SelectedPrimitive->GetIndex()))
839     Объявляет — const FName BoneName = SharedData->PhysicsAsset->SkeletalBodySetups[SelectedPrimitive->GetIndex()]->BoneName;
840     Объявляет — const int32 BoneIndex = SharedData->EditorSkelComp->GetBoneIndex(BoneName);
842     Если (BoneIndex != INDEX_NONE)
844       Объявляет — FTransform BoneTM = SharedData->EditorSkelComp->GetBoneTransform(BoneIndex);
845       Вызывает BoneTM.RemoveScaling()
847       Записывает в InMatrix значение SharedData->EditorSkelComp->GetPrimitiveTransform(BoneTM, SelectedPrimitive->GetIndex(), SelectedPrimitive->GetPrimitiveType(), SelectedPrimitive->GetPrimitiveIndex(), 1.f).ToMatrixNoScale().RemoveTranslation()
848       Возвращает true
852 Иначе
852   Если (SharedData->GetSelectedCoM())
854     Объявляет — const int32 BodyIndex = SharedData->GetSelectedCoM()->GetIndex();
856     Если (SharedData->PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodyIndex))
858       Объявляет — const int32 BoneIndex = SharedData->EditorSkelComp->GetBoneIndex(SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex]->BoneName);
859       Если (BoneIndex != INDEX_NONE)
861         Объявляет — FTransform SelectedCoMTM = SharedData->EditorSkelComp->GetBoneTransform(BoneIndex);
862         Вызывает SelectedCoMTM.RemoveScaling()
864         Записывает в InMatrix значение SelectedCoMTM.ToMatrixNoScale().RemoveTranslation()
865         Возвращает true
869   Иначе
869     Если (SharedData->GetSelectedConstraint())
871       Записывает в InMatrix значение SharedData->GetConstraintMatrix(SharedData->GetSelectedConstraint()->GetIndex(), GetConstraintFrameForWidget(), 1.f).ToMatrixNoScale().RemoveTranslation()
872       Возвращает true
875 Возвращает false
```

<a id="sym-1075983"></a>

## FPhysicsAssetEditorEditMode::GetCustomInputCoordinateSystem

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 878 · function

```
bool FPhysicsAssetEditorEditMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Возвращает результат GetCustomDrawingCoordinateSystem с аргументами InMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–881

```
880 Возвращает GetCustomDrawingCoordinateSystem(InMatrix, InData)
```

<a id="sym-1075984"></a>

## FPhysicsAssetEditorEditMode::GetWidgetLocation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 883 · function

```
FVector FPhysicsAssetEditorEditMode::GetWidgetLocation() const
```

AST · строки 883–921

```
886 Если (const FPhysicsAssetEditorSharedData::FSelection* const SelectedObject = SharedData->GetSelectedBodyOrPrimitive())
888   Если (SharedData->PhysicsAsset->SkeletalBodySetups.IsValidIndex(SelectedObject->GetIndex()))
890     Объявляет — const int32 BoneIndex = SharedData->EditorSkelComp->GetBoneIndex(SharedData->PhysicsAsset->SkeletalBodySetups[SelectedObject->GetIndex()]->BoneName);
892     Если ((BoneIndex != INDEX_NONE) && (SelectedObject->GetPrimitiveIndex() != INDEX_NONE))
894       Объявляет — FTransform BoneTM = SharedData->EditorSkelComp->GetBoneTransform(BoneIndex);
895       Объявляет — const float Scale = BoneTM.GetScale3D().GetAbsMax();
896       Вызывает BoneTM.RemoveScaling()
898       Возвращает SharedData->EditorSkelComp->GetPrimitiveTransform(BoneTM, SelectedObject->GetIndex(), SelectedObject->GetPrimitiveType(), SelectedObject->GetPrimitiveIndex(), Scale).GetTranslation()
900     Иначе
900       Если (SelectedObject->GetPrimitiveIndex() == INDEX_NONE)
902         Объявляет — static bool bLoggedOnce = false;
903         Если (!bLoggedOnce)
905           Вызывает UE_LOGF(LogPhysics, Warning, "%hs Selected Body or Primitive has an invalid primitive index", __FUNCTION__)
906           Записывает в bLoggedOnce значение true
911 Иначе
911   Если (SharedData->GetSelectedCoM())
913     Возвращает SharedData->GetSelectedCoMPosition()
915   Иначе
915     Если (SharedData->GetSelectedConstraint())
917       Возвращает SharedData->GetConstraintMatrix(SharedData->GetSelectedConstraint()->GetIndex(), GetConstraintFrameForWidget(), 1.f).GetTranslation()
920 Возвращает FVector::ZeroVector
```

<a id="sym-1075985"></a>

## FPhysicsAssetEditorEditMode::HandleClick

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 923 · function

```
bool FPhysicsAssetEditorEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 923–1008

```
925 Объявляет — bool bHandled = false;
927 Если (!SharedData->bRunningSimulation)
929   Если (Click.GetKey() == EKeys::LeftMouseButton)
931     Если (HitProxy && HitProxy->IsA(HPhysicsAssetEditorEdBoneProxy::StaticGetType()))
933       Объявляет — HPhysicsAssetEditorEdBoneProxy* BoneProxy = (HPhysicsAssetEditorEdBoneProxy*)HitProxy;
935       Вызывает SharedData->HitBone(BoneProxy->BodyIndex, BoneProxy->PrimType, BoneProxy->PrimIndex, IsGroupSelectionActive())
936       Записывает в bHandled значение true
938     Иначе
938       Если (HitProxy && HitProxy->IsA(HPhysicsAssetEditorEdConstraintProxy::StaticGetType()))
940         Объявляет — HPhysicsAssetEditorEdConstraintProxy* ConstraintProxy = (HPhysicsAssetEditorEdConstraintProxy*)HitProxy;
942         Вызывает SharedData->HitConstraint(ConstraintProxy->ConstraintIndex, IsGroupSelectionActive())
943         Записывает в bHandled значение true
945       Иначе
945         Если (HitProxy && HitProxy->IsA(HPhysicsAssetEditorEdCoMProxy::StaticGetType()))
947           Объявляет — HPhysicsAssetEditorEdCoMProxy* CoMProxy = (HPhysicsAssetEditorEdCoMProxy*)HitProxy;
949           Вызывает SharedData->HitCoM(CoMProxy->BodyIndex, IsGroupSelectionActive())
950           Записывает в bHandled значение true
952         Иначе
954           Вызывает HitNothing(InViewportClient, IsGroupSelectionActive())
957   Иначе
957     Если (Click.GetKey() == EKeys::RightMouseButton)
959       Если (HitProxy && HitProxy->IsA(HPhysicsAssetEditorEdBoneProxy::StaticGetType()))
961         Объявляет — HPhysicsAssetEditorEdBoneProxy* BoneProxy = (HPhysicsAssetEditorEdBoneProxy*)HitProxy;
964         Объявляет — FPhysicsAssetEditorSharedData::FSelection Selection = MakePrimitiveSelection(BoneProxy->BodyIndex, BoneProxy->PrimType, BoneProxy->PrimIndex);
966         Если (!SharedData->IsSelected(Selection))
968           Вызывает SharedData->ModifySelectedBodies(Selection, true)
972         Если (SharedData->GetSelectedBodyOrPrimitive())
974           Вызывает OpenBodyMenu(InViewportClient)
977         Записывает в bHandled значение true
979       Иначе
979         Если (HitProxy && HitProxy->IsA(HPhysicsAssetEditorEdConstraintProxy::StaticGetType()))
981           Объявляет — HPhysicsAssetEditorEdConstraintProxy* ConstraintProxy = (HPhysicsAssetEditorEdConstraintProxy*)HitProxy;
984           Если (!SharedData->IsConstraintSelected(ConstraintProxy->ConstraintIndex))
986             Вызывает SharedData->ModifySelectedConstraints(ConstraintProxy->ConstraintIndex, true)
990           Если (SharedData->GetSelectedConstraint())
992             Вызывает OpenConstraintMenu(InViewportClient)
995           Записывает в bHandled значение true
997         Иначе
999           Вызывает OpenSelectionMenu(InViewportClient)
1000           Записывает в bHandled значение true
1005 Вызывает SharedData->BroadcastSelectionChanged()
1007 Возвращает bHandled
```

<a id="sym-1075986"></a>

## FPhysicsAssetEditorEditMode::ReceivedFocus

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1010 · function

```
bool FPhysicsAssetEditorEditMode::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 1010–1015

```
1012 Вызывает ViewportClient->RegisterPrioritizedInputChord(FPrioritizedInputChord(1, InputChordName_EditConstraintChildTransform, EModifierKey::Shift | EModifierKey::Alt))
1014 Возвращает IPersonaEditMode::ReceivedFocus(ViewportClient, Viewport)
```

<a id="sym-1075987"></a>

## FPhysicsAssetEditorEditMode::LostFocus

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1017 · function

```
bool FPhysicsAssetEditorEditMode::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 1017–1022

```
1019 Вызывает ViewportClient->UnregisterPrioritizedInputChord(InputChordName_EditConstraintChildTransform)
1021 Возвращает IPersonaEditMode::LostFocus(ViewportClient, Viewport)
```

<a id="sym-1075988"></a>

## OpenContextMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1025 · function

```
void OpenContextMenu(const TSharedRef<FPhysicsAssetEditor> & PhysicsAssetEditor,FEditorViewportClient * InViewportClient,TFunctionRef<void (FMenuBuilder &)> InBuildMenu)
```

AST · строки 1025–1046

```
1027 Объявляет — FMenuBuilder MenuBuilder(true, PhysicsAssetEditor->GetToolkitCommands());
1029 Вызывает InBuildMenu(MenuBuilder)
1031 Объявляет — TSharedPtr<SWidget> MenuWidget = MenuBuilder.MakeWidget();
1032 Объявляет — TSharedPtr<SWidget> ParentWidget = InViewportClient->GetEditorViewportWidget();
1034 Если (MenuWidget.IsValid() && ParentWidget.IsValid())
1036   Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1038   Вызывает FSlateApplication::Get().PushMenu( ParentWidget.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1075989"></a>

## FPhysicsAssetEditorEditMode::OpenBodyMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1048 · function

```
void FPhysicsAssetEditorEditMode::OpenBodyMenu(FEditorViewportClient * InViewportClient)
```

AST · строки 1048–1056

```
1050 Вызывает OpenContextMenu(PhysicsAssetEditorPtr.Pin().ToSharedRef(), InViewportClient, [this](FMenuBuilder& InMenuBuilder) { PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetBody(InMenuBuilder); PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetSelection(InMenuBuilder); })
```

<a id="sym-1075990"></a>

## FPhysicsAssetEditorEditMode::OpenBodyMenu::__anon9f055fe40402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1052 · function

```
FPhysicsAssetEditorEditMode::OpenBodyMenu::__anon9f055fe40402(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 1052–1055

```
1051 Захват лямбды — [this]
1053 Вызывает PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetBody(InMenuBuilder)
1054 Вызывает PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetSelection(InMenuBuilder)
```

<a id="sym-1075991"></a>

## FPhysicsAssetEditorEditMode::OpenConstraintMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1058 · function

```
void FPhysicsAssetEditorEditMode::OpenConstraintMenu(FEditorViewportClient * InViewportClient)
```

AST · строки 1058–1066

```
1060 Вызывает OpenContextMenu(PhysicsAssetEditorPtr.Pin().ToSharedRef(), InViewportClient, [this](FMenuBuilder& InMenuBuilder) { PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetConstraint(InMenuBuilder); PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetSelection(InMenuBuilder); })
```

<a id="sym-1075992"></a>

## FPhysicsAssetEditorEditMode::OpenConstraintMenu::__anon9f055fe40502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1062 · function

```
FPhysicsAssetEditorEditMode::OpenConstraintMenu::__anon9f055fe40502(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 1062–1065

```
1061 Захват лямбды — [this]
1063 Вызывает PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetConstraint(InMenuBuilder)
1064 Вызывает PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetSelection(InMenuBuilder)
```

<a id="sym-1075993"></a>

## FPhysicsAssetEditorEditMode::OpenSelectionMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1068 · function

```
void FPhysicsAssetEditorEditMode::OpenSelectionMenu(FEditorViewportClient * InViewportClient)
```

AST · строки 1068–1075

```
1070 Вызывает OpenContextMenu(PhysicsAssetEditorPtr.Pin().ToSharedRef(), InViewportClient, [this](FMenuBuilder& InMenuBuilder) { PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetSelection(InMenuBuilder); })
```

<a id="sym-1075994"></a>

## FPhysicsAssetEditorEditMode::OpenSelectionMenu::__anon9f055fe40602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1072 · function

```
FPhysicsAssetEditorEditMode::OpenSelectionMenu::__anon9f055fe40602(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 1072–1074

```
1071 Захват лямбды — [this]
1073 Вызывает PhysicsAssetEditorPtr.Pin()->BuildMenuWidgetSelection(InMenuBuilder)
```

<a id="sym-1075995"></a>

## FPhysicsAssetEditorEditMode::SimMousePress

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1077 · function

```
bool FPhysicsAssetEditorEditMode::SimMousePress(FEditorViewportClient * InViewportClient,FKey Key)
```

AST · строки 1077–1150

```
1079 Объявляет — bool bHandled = false;
1081 Объявляет — FViewport* Viewport = InViewportClient->Viewport;
1083 Объявляет — bool bCtrlDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
1084 Объявляет — bool bShiftDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
1086 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(Viewport, InViewportClient->GetScene(), InViewportClient->EngineShowFlags));
1087 Объявляет — FSceneView* View = InViewportClient->CalcSceneView(&ViewFamily);
1089 Объявляет — const FViewportClick Click(View, InViewportClient, EKeys::Invalid, IE_Released, Viewport->GetMouseX(), Viewport->GetMouseY());
1090 Объявляет — FHitResult Result(1.f);
1091 Объявляет — bool bHit = SharedData->EditorSkelComp->LineTraceComponent(Result, Click.GetOrigin(), Click.GetOrigin() + Click.GetDirection() * SharedData->EditorOptions->InteractionDistance, FCollisionQueryParams(NAME_None, true));
1093 Записывает в SharedData->LastClickPos значение Click.GetClickPos()
1094 Записывает в SharedData->LastClickOrigin значение Click.GetOrigin()
1095 Записывает в SharedData->LastClickDirection значение Click.GetDirection()
1096 Записывает в SharedData->bLastClickHit значение bHit
1097 Если (bHit)
1099   Записывает в SharedData->LastClickHitPos значение Result.Location
1100   Записывает в SharedData->LastClickHitNormal значение Result.Normal
1103 Если (bHit)
1105   Вызывает check(Result.Item != INDEX_NONE)
1106   Объявляет — FName BoneName = SharedData->PhysicsAsset->SkeletalBodySetups[Result.Item]->BoneName;
1108   Вызывает UE_LOGF(LogPhysics, Log, "Physics Asset Editor Click Hit Bone (%ls)", *BoneName.ToString())
1110   Если (bCtrlDown || bShiftDown)
1113     Если (Key == EKeys::RightMouseButton)
1115       Записывает в SharedData->bManipulating значение true
1116       Записывает в DragX значение 0.0f
1117       Записывает в DragY значение 0.0f
1118       Записывает в SimGrabPush значение 0.0f
1121       Записывает в SharedData->MouseHandle->LinearDamping значение SharedData->EditorOptions->HandleLinearDamping
1122       Записывает в SharedData->MouseHandle->LinearStiffness значение SharedData->EditorOptions->HandleLinearStiffness
1123       Записывает в SharedData->MouseHandle->AngularDamping значение SharedData->EditorOptions->HandleAngularDamping
1124       Записывает в SharedData->MouseHandle->AngularStiffness значение SharedData->EditorOptions->HandleAngularStiffness
1125       Записывает в SharedData->MouseHandle->InterpolationSpeed значение SharedData->EditorOptions->InterpolationSpeed
1128       Вызывает SharedData->MouseHandle->GrabComponentAtLocationWithRotation(SharedData->EditorSkelComp, BoneName, Result.Location, FRotator::ZeroRotator)
1130       Объявляет — FMatrix InvViewMatrix = View->ViewMatrices.GetViewToWorld();
1132       Записывает в SimGrabMinPush значение SimMinHoldDistance - (Result.Time * SharedData->EditorOptions->InteractionDistance)
1134       Записывает в SimGrabLocation значение Result.Location
1135       Записывает в SimGrabX значение InvViewMatrix.GetUnitAxis(EAxis::X)
1136       Записывает в SimGrabY значение InvViewMatrix.GetUnitAxis(EAxis::Y)
1137       Записывает в SimGrabZ значение InvViewMatrix.GetUnitAxis(EAxis::Z)
1140     Иначе
1140       Если (Key == EKeys::LeftMouseButton)
1142         Вызывает SharedData->EditorSkelComp->AddImpulseAtLocation(Click.GetDirection() * SharedData->EditorOptions->PokeStrength, Result.Location, BoneName)
1145     Записывает в bHandled значение true
1149 Возвращает bHandled
```

<a id="sym-1075996"></a>

## FPhysicsAssetEditorEditMode::SimMouseMove

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1152 · function

```
void FPhysicsAssetEditorEditMode::SimMouseMove(FEditorViewportClient * InViewportClient,float DeltaX,float DeltaY)
```

AST · строки 1152–1186

```
1154 Записывает в DragX значение InViewportClient->Viewport->GetMouseX() - SharedData->LastClickPos.X
1155 Записывает в DragY значение InViewportClient->Viewport->GetMouseY() - SharedData->LastClickPos.Y
1157 Если (!SharedData->MouseHandle->GrabbedComponent)
1159   Завершает вызов без значения
1163 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(InViewportClient->Viewport, SharedData->PreviewScene.Pin()->GetScene(), InViewportClient->EngineShowFlags));
1164 Объявляет — FSceneView* View = InViewportClient->CalcSceneView(&ViewFamily);
1165 Объявляет — FVector4 ScreenOldPos = View->PixelToScreen(SharedData->LastClickPos.X, SharedData->LastClickPos.Y, 1.f);
1166 Объявляет — FVector4 ScreenNewPos = View->PixelToScreen(DragX + SharedData->LastClickPos.X, DragY + SharedData->LastClickPos.Y, 1.f);
1167 Объявляет — FVector4 ScreenDelta = ScreenNewPos - ScreenOldPos;
1168 Объявляет — FVector4 ProjectedDelta = View->ScreenToWorld(ScreenDelta);
1169 Объявляет — FVector4 WorldDelta;
1172 Объявляет — FVector LocalOffset = View->ViewMatrices.GetWorldToView().TransformPosition(SimGrabLocation + SimGrabZ * SimGrabPush);
1173 Объявляет — float ZDistance = InViewportClient->GetViewportType() == ELevelViewportType::LVT_Perspective ? FMath::Abs(LocalOffset.Z) : 1.f;
1174 Записывает в WorldDelta значение ProjectedDelta * ZDistance
1177 Объявляет — FVector WorldPos = SimGrabLocation + WorldDelta + SimGrabZ * SimGrabPush;
1178 Объявляет — FVector NewLocation = WorldPos;
1179 Объявляет — float QuickRadius = 5 - SimGrabPush / SimHoldDistanceChangeDelta;
1180 Записывает в QuickRadius значение QuickRadius < 2 ? 2 : QuickRadius
1182 Вызывает DrawDebugPoint(GetWorld(), NewLocation, QuickRadius, FColorList::Red, false, 0.3f)
1184 Вызывает SharedData->MouseHandle->SetTargetLocation(NewLocation)
1185 Вызывает SharedData->MouseHandle->GrabbedComponent->WakeRigidBody(SharedData->MouseHandle->GrabbedBoneName)
```

<a id="sym-1075997"></a>

## FPhysicsAssetEditorEditMode::SimMouseRelease

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1188 · function

```
bool FPhysicsAssetEditorEditMode::SimMouseRelease()
```

AST · строки 1188–1201

```
1190 Записывает в SharedData->bManipulating значение false
1192 Если (!SharedData->MouseHandle->GrabbedComponent)
1194   Возвращает false
1197 Вызывает SharedData->MouseHandle->GrabbedComponent->WakeRigidBody(SharedData->MouseHandle->GrabbedBoneName)
1198 Вызывает SharedData->MouseHandle->ReleaseComponent()
1200 Возвращает true
```

<a id="sym-1075998"></a>

## FPhysicsAssetEditorEditMode::SimMouseWheelUp

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1203 · function

```
bool FPhysicsAssetEditorEditMode::SimMouseWheelUp(FEditorViewportClient * InViewportClient)
```

AST · строки 1203–1215

```
1205 Если (!SharedData->MouseHandle->GrabbedComponent)
1207   Возвращает false
1210 Обновляет SimGrabPush операцией += с SimHoldDistanceChangeDelta
1212 Вызывает SimMouseMove(InViewportClient, 0.0f, 0.0f)
1214 Возвращает true
```

<a id="sym-1075999"></a>

## FPhysicsAssetEditorEditMode::SimMouseWheelDown

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1217 · function

```
bool FPhysicsAssetEditorEditMode::SimMouseWheelDown(FEditorViewportClient * InViewportClient)
```

AST · строки 1217–1230

```
1219 Если (!SharedData->MouseHandle->GrabbedComponent)
1221   Возвращает false
1224 Обновляет SimGrabPush операцией -= с SimHoldDistanceChangeDelta
1225 Записывает в SimGrabPush значение FMath::Max(SimGrabMinPush, SimGrabPush)
1227 Вызывает SimMouseMove(InViewportClient, 0.0f, 0.0f)
1229 Возвращает true
```

<a id="sym-1076000"></a>

## FPhysicsAssetEditorEditMode::ModifyPrimitiveSize

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1232 · function

```
void FPhysicsAssetEditorEditMode::ModifyPrimitiveSize(int32 BodyIndex,EAggCollisionShape::Type PrimType,int32 PrimIndex,FVector DeltaSize)
```

AST · строки 1232–1275

```
1234 Вызывает check(SharedData->GetSelectedBodyOrPrimitive())
1236 Объявляет — FKAggregateGeom* AggGeom = &SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex]->AggGeom;
1238 Если (PrimType == EAggCollisionShape::Sphere)
1240   Вызывает check(AggGeom->SphereElems.IsValidIndex(PrimIndex))
1241   Вызывает AggGeom->SphereElems[PrimIndex].ScaleElem(DeltaSize, MinPrimSize)
1243 Иначе
1243   Если (PrimType == EAggCollisionShape::Box)
1245     Вызывает check(AggGeom->BoxElems.IsValidIndex(PrimIndex))
1246     Вызывает AggGeom->BoxElems[PrimIndex].ScaleElem(DeltaSize, MinPrimSize)
1248   Иначе
1248     Если (PrimType == EAggCollisionShape::Sphyl)
1250       Вызывает check(AggGeom->SphylElems.IsValidIndex(PrimIndex))
1251       Вызывает AggGeom->SphylElems[PrimIndex].ScaleElem(DeltaSize, MinPrimSize)
1253     Иначе
1253       Если (PrimType == EAggCollisionShape::Convex)
1255         Вызывает check(AggGeom->ConvexElems.IsValidIndex(PrimIndex))
1257         Объявляет — FVector ModifiedSize = DeltaSize;
1258         Если (GEditor->UsePercentageBasedScaling())
1260           Вызывает FSnappingUtils::AdjustPercentageBasedScale(ModifiedSize)
1263         Вызывает AggGeom->ConvexElems[PrimIndex].ScaleElem(ModifiedSize, MinPrimSize)
1265       Иначе
1265         Если (PrimType == EAggCollisionShape::TaperedCapsule)
1267           Вызывает check(AggGeom->TaperedCapsuleElems.IsValidIndex(PrimIndex))
1268           Вызывает AggGeom->TaperedCapsuleElems[PrimIndex].ScaleElem(DeltaSize, MinPrimSize)
1270         Иначе
1270           Если (PrimType == EAggCollisionShape::LevelSet)
1272             Вызывает check(AggGeom->LevelSetElems.IsValidIndex(PrimIndex))
1273             Вызывает AggGeom->LevelSetElems[PrimIndex].ScaleElem(DeltaSize, MinPrimSize)
```

