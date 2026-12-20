# Записи 825001–826000

[По модулям](README.md) · [Предыдущий том](symbols-0825.md) · [Следующий том](symbols-0827.md)

<a id="sym-825001"></a>

## TextureGraphInsightSession::AssociateBatchToMix

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 853 · function

```
RecordID TextureGraphInsightSession::AssociateBatchToMix(RecordID Batch,MixPtr MixObj)
```

AST · строки 853–871

```
855 Объявляет — auto mixID = FindOrCreateMixRecord(MixObj);
857 Если (mixID.IsValid())
859   Если (GetRecord().EditMixRecord(mixID, [Batch](MixRecord& mr) { mr.Batches.emplace_back(Batch); return true; }))
866     Вызывает OnMixUpdatedEvent.Broadcast(mixID)
870 Возвращает mixID
```

<a id="sym-825002"></a>

## TextureGraphInsightSession::AssociateBatchToMix::__anon878231080c02

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 861 · function

```
TextureGraphInsightSession::AssociateBatchToMix::__anon878231080c02(MixRecord& mr)
```

Лямбда AST · строки 861–864

```
860 Захват лямбды — [Batch]
862 Вызывает mr.Batches.emplace_back(Batch)
863 Возвращает true
```

<a id="sym-825003"></a>

## TextureGraphInsightSession::FindOrCreateMixRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 873 · function

```
RecordID TextureGraphInsightSession::FindOrCreateMixRecord(MixPtr MixObj)
```

AST · строки 873–924

```
875 Если (MixObj)
878   Объявляет — auto hash = (uint64)MixObj;
880   Объявляет — auto RecId = GetRecord().FindMixRecord(hash);
881   Если (!RecId.IsValid())
883     Объявляет — UMix* mAsMix = dynamic_cast<UMix*>(MixObj);
886     Объявляет — RecordID parentID;
889     Записывает в RecId значение GetRecord().NewMixRecord(hash, [=](RecordID srid) { MixRecord record; record.Name = MixObj->GetName(); record.ParentMixID = parentID; return record; })
901     Вызывает GetCache().AddMix(RecId, MixObj)
903     Вызывает OnMixAddedEvent.Broadcast(RecId)
906     Если (parentID.IsValid())
908       Вызывает GetRecord().EditMixRecord(parentID, [=](MixRecord& mr) { mr.InstanceMixIDs.emplace_back(RecId); return true; })
915       Вызывает OnMixUpdatedEvent.Broadcast(parentID)
920   Возвращает RecId
923 Возвращает RecordID()
```

<a id="sym-825004"></a>

## TextureGraphInsightSession::FindOrCreateMixRecord::__anon878231080d02

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 891 · function

```
TextureGraphInsightSession::FindOrCreateMixRecord::__anon878231080d02(RecordID srid)
```

Лямбда AST · строки 891–898

```
890 Захват лямбды — [=]
892 Объявляет — MixRecord record;
893 Записывает в record.Name значение MixObj->GetName()
895 Записывает в record.ParentMixID значение parentID
897 Возвращает record
```

<a id="sym-825005"></a>

## TextureGraphInsightSession::FindOrCreateMixRecord::__anon878231080e02

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 910 · function

```
TextureGraphInsightSession::FindOrCreateMixRecord::__anon878231080e02(MixRecord& mr)
```

Лямбда AST · строки 910–913

```
909 Захват лямбды — [=]
911 Вызывает mr.InstanceMixIDs.emplace_back(RecId)
912 Возвращает true
```

<a id="sym-825006"></a>

## IMPLEMENT_MODULE

Plugins/TextureGraph/Source/TextureGraphInsight/Private/TextureGraphInsight.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FTextureGraphInsightModule,TextureGraphInsight)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-825007"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphInsight/Private/TextureGraphInsight.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureGraphInsight)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-825008"></a>

## FTextureGraphInsightModule::StartupModule

Plugins/TextureGraph/Source/TextureGraphInsight/Private/TextureGraphInsight.cpp, строка 13 · function

```
void FTextureGraphInsightModule::StartupModule()
```

Передаёт управление FDefaultGameModuleImpl::StartupModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FDefaultGameModuleImpl::StartupModule()
```

<a id="sym-825009"></a>

## TextureGraphInsight::TextureGraphInsight

Plugins/TextureGraph/Source/TextureGraphInsight/Private/TextureGraphInsight.cpp, строка 22 · function

```
TextureGraphInsight::TextureGraphInsight()
```

AST · строки 22–27

```
24 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "Initialising the TextureGraphInsight!")
26 Записывает в Session значение std::make_shared<TextureGraphInsightSession>()
```

<a id="sym-825010"></a>

## TextureGraphInsight::~TextureGraphInsight

Plugins/TextureGraph/Source/TextureGraphInsight/Private/TextureGraphInsight.cpp, строка 29 · function

```
TextureGraphInsight::~TextureGraphInsight()
```

Передаёт управление UE_LOGF с аргументами LogTextureGraphInsight, Log, "Destroying the TextureGraphInsight!". Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "Destroying the TextureGraphInsight!")
```

<a id="sym-825011"></a>

## TextureGraphInsight::Create

Plugins/TextureGraph/Source/TextureGraphInsight/Private/TextureGraphInsight.cpp, строка 34 · function

```
bool TextureGraphInsight::Create()
```

AST · строки 34–48

```
37 Если (!GInstance)
39   Записывает в GInstance значение new TextureGraphInsight()
42   Объявляет — auto EngineObserver = std::make_shared<TextureGraphInsightEngineObserver>();
43   Вызывает TextureGraphEngine::RegisterObserverSource(EngineObserver)
45   Возвращает true
47 Возвращает false
```

<a id="sym-825012"></a>

## TextureGraphInsight::Destroy

Plugins/TextureGraph/Source/TextureGraphInsight/Private/TextureGraphInsight.cpp, строка 50 · function

```
bool TextureGraphInsight::Destroy()
```

AST · строки 50–65

```
53 Если (GInstance)
56   Вызывает TextureGraphEngine::RegisterObserverSource(nullptr)
58   Операция — delete GInstance
59   Записывает в GInstance значение nullptr
61   Возвращает true
64 Возвращает false
```

<a id="sym-825013"></a>

## STextureGraphInsightActionViewRow::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 13 · function

```
STextureGraphInsightActionViewRow::SLATE_BEGIN_ARGS(STextureGraphInsightActionViewRow)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-825014"></a>

## STextureGraphInsightActionViewRow::NameToColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 27 · function

```
Column STextureGraphInsightActionViewRow::NameToColumn(const FName & name)
```

AST · строки 27–34

```
28 Цикл — for (int i = 0; i < NUM_COLUMNS; ++i)
30   Если (name == s_columnNames[i].first)
31     Возвращает Column(i)
33 Возвращает NUM_COLUMNS
```

<a id="sym-825015"></a>

## STextureGraphInsightActionViewRow::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 36 · function

```
void STextureGraphInsightActionViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 36–40

```
38 Записывает в _recordID значение InArgs._Item->_recordID
39 Вызывает SMultiColumnTableRow<FItem >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-825016"></a>

## STextureGraphInsightActionViewRow::GenerateWidgetForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 42 · function

```
TSharedRef<SWidget> STextureGraphInsightActionViewRow::GenerateWidgetForColumn(const FName & columnName)
```

AST · строки 42–78

```
44 Если (_recordID.IsValid())
45   Объявляет — Column column = NameToColumn(columnName);
46   Если (column == Main)
48     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) ]
65   Иначе
66     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) .OnDoubleClicked(this, &STextureGraphInsightActionViewRow::OnDoubleClickedResultColumn) ]
77 Возвращает SNullWidget::NullWidget
```

<a id="sym-825017"></a>

## STextureGraphInsightActionViewRow::GetTextForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 80 · function

```
FText STextureGraphInsightActionViewRow::GetTextForColumn(Column column) const
```

AST · строки 80–97

```
82 Объявляет — const auto& ar = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetAction(_recordID);
84 Объявляет — FString s;
85 Выбор ветви — switch (column)
87   Ветка Main
88     Записывает в s значение FString::FromInt(_recordID.Action()) + " " + ar.Name
89     Выходит из ближайшего цикла или switch — break;
90   Ветка Name
91     Если (ar.SubActions.empty())
92       Записывает в s значение ar.Meta
93     Выходит из ближайшего цикла или switch — break;
96 Возвращает FText::FromString(s)
```

<a id="sym-825018"></a>

## STextureGraphInsightActionViewRow::Refresh

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 99 · function

```
void STextureGraphInsightActionViewRow::Refresh()
```

AST · строки 99–103

```
101 Вызывает _textBoxes[Main]->SetText(GetTextForColumn(Main))
102 Вызывает _textBoxes[Name]->SetText(GetTextForColumn(Name))
```

<a id="sym-825019"></a>

## STextureGraphInsightActionViewRow::OnDoubleClickedResultColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 105 · function

```
FReply STextureGraphInsightActionViewRow::OnDoubleClickedResultColumn(const FGeometry &,const FPointerEvent &)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–111

```
110 Возвращает FReply::Handled()
```

<a id="sym-825020"></a>

## STextureGraphInsightActionView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 123 · function

```
void STextureGraphInsightActionView::Construct(const FArguments & Args)
```

AST · строки 123–151

```
126 Объявляет — TSharedPtr<SHeaderRow> headerRow = SNew(SHeaderRow);
128 Цикл — for (int i = 0; i < STextureGraphInsightActionViewRow::NUM_COLUMNS; i++)
130   Вызывает headerRow->AddColumn( SHeaderRow::Column(STextureGraphInsightActionViewRow::s_columnNames[i].first) .DefaultLabel(FText::FromString(STextureGraphInsightActionViewRow::s_columnNames[i].first.ToString())) .FillWidth(STextureGraphInsightActionViewRow::s_columnNames[i].second) )
137 Операция — ChildSlot [ SAssignNew(_tableView, SItemTableView) .TreeItemsSource(&_rootItems) .OnGenerateRow(this, &STextureGraphInsightActionView::OnGenerateRowForView) .OnGetChildren(this, &STextureGraphInsightActionView::OnGetChildrenForView) .OnMouseButtonDoubleClick(this, &STextureGraphInsightActionView::OnDoubleClickItemForView) .OnMouseButtonClick(this, &STextureGraphInsightActionView::OnClickItemForView) .HeaderRow(headerRow) ]
149 Объявляет — auto sr = StaticCastSharedRef<STextureGraphInsightActionView>(this->AsShared());
150 Вызывает TextureGraphInsight::Instance()->GetSession()->OnEngineReset().AddSP(sr, &STextureGraphInsightActionView::OnEngineReset)
```

<a id="sym-825021"></a>

## STextureGraphInsightActionView::OnGenerateRowForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 153 · function

```
TSharedRef<ITableRow> STextureGraphInsightActionView::OnGenerateRowForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 153–156

```
155 Возвращает SAssignNew(item->_widget, STextureGraphInsightActionViewRow, OwnerTable).Item(item)
```

<a id="sym-825022"></a>

## STextureGraphInsightActionView::OnClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 158 · function

```
void STextureGraphInsightActionView::OnClickItemForView(FItem item)
```

AST · строки 158–163

```
161 Объявляет — auto record = item->_recordID;
```

<a id="sym-825023"></a>

## STextureGraphInsightActionView::OnDoubleClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 164 · function

```
void STextureGraphInsightActionView::OnDoubleClickItemForView(FItem item)
```

AST · строки 164–169

```
167 Объявляет — auto record = item->_recordID;
```

<a id="sym-825024"></a>

## STextureGraphInsightActionView::OnActionNew

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 171 · function

```
void STextureGraphInsightActionView::OnActionNew(RecordID rid)
```

AST · строки 171–194

```
174 Объявляет — const auto& ar = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetAction(rid);
178 Если (ar.ParentAction.IsValid())
179   Завершает вызов без значения
181 Объявляет — FItem item = MakeShareable(new FItemData(rid));
183 Перебор — for (const auto& sa : ar.SubActions)
185   Вызывает item->_children.Add(MakeShareable(new FItemData(sa)))
188 Вызывает _rootItems.Add(item)
190 Если (item->_children.Num())
191   Вызывает _tableView->SetItemExpansion(item, true)
193 Вызывает _tableView->RequestTreeRefresh()
```

<a id="sym-825025"></a>

## STextureGraphInsightActionView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightActionView.cpp, строка 196 · function

```
void STextureGraphInsightActionView::OnEngineReset(int id)
```

AST · строки 196–200

```
198 Вызывает _rootItems.Empty()
199 Вызывает _tableView->RequestTreeRefresh()
```

<a id="sym-825026"></a>

## STextureGraphInsightBlobView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightBlobView.cpp, строка 22 · function

```
void STextureGraphInsightBlobView::Construct(const FArguments & InArgs)
```

AST · строки 22–159

```
24 Объявляет — RecordID recordID = InArgs._recordID;
25 Объявляет — bool withHighlight = InArgs._withHighlight;
26 Объявляет — BoolTiles tilesMask = InArgs._tilesMask;
28 Записывает в _recordID значение recordID
31 Если (!(recordID.IsValid() && recordID.IsBlob()))
33   Завершает вызов без значения
36 Объявляет — uint32_t SIMAGE_WIDTH = 512;
37 Объявляет — uint32_t SIMAGE_HEIGHT = 512;
39 Объявляет — const float TEXT_PADDING = 3.0;
40 Объявляет — const float BLOB_PADDING = 0.5;
42 Объявляет — bool addTouchedBorder = withHighlight;
44 Записывает в _borderBrush значение MakeShareable(new FSlateColorBrush(FColor(255, 37, 18)))
48 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBlob(recordID);
50 Если (br.IsTiled())
51   Записывает в _inspectedID значение _recordID
53   Объявляет — FString s = br.Name;
56   Если (br.TexWidth || br.TexHeight)
57     Обновляет s операцией += с "\n" + FString::FromInt(br.TexWidth) + " x " + FString::FromInt(br.TexHeight)
60   Если (br.NumUniqueBlobs() < br.NumTiles())
62     Обновляет s операцией += с "    " + FString::FromInt(br.NumUniqueBlobs()) + "unique tiles / "
63     Обновляет s операцией += с (br.Grid().IsUnique() ? "1" : FString::FromInt(br.Grid().Rows()) + " x " + FString::FromInt(br.Grid().Cols()))
66   Если (br.ReplayCount > 0)
67     Обновляет s операцией += с " replay #" + FString::FromInt(br.ReplayCount)
69   Объявляет — TSharedPtr<SUniformGridPanel> gridPanel;
70   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(TEXT_PADDING) .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(s)) .AutoWrapText(true) ] + SVerticalBox::Slot() [ SAssignNew(gridPanel, SUniformGridPanel) ] ]
87   Объявляет — bool isSingleTiledBlob = br.Grid().IsUnique();
89   Вызывает br.Grid().ForEach([&](TiledGrid::Size tx, TiledGrid::Size ty) { bool highlight = false; if (tilesMask.Grid().IsValidTile(tx, ty)) { highlight = tilesMask(tx, ty) != 0; } auto subTileRid = br.GetTileBlob(tx, ty); if (isSingleTiledBlob || (subTileRid.id == _recordID.id)) /// In some case, the sub tile is the same as the parent tile, capture this case { RecordID bufferID = TextureGraphInsight::Instance()->GetSession()->GetRecord().FindDeviceBufferRecordFromHash(br.HashValue); bool blobContentInBrush = false; _inspectedID = bufferID; gridPanel->AddSlot(tx, ty) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(STextureGraphInsightDeviceBufferView) .recordID(bufferID) .blobID(_recordID) .withToolTip(true) ] ]; } else { gridPanel->AddSlot(tx, ty) [ SNew(STextureGraphInsightBlobView) .recordID(subTileRid) .withHighlight(highlight) ]; } })
128 Иначе
130   Объявляет — RecordID bufferID = TextureGraphInsight::Instance()->GetSession()->GetRecord().FindDeviceBufferRecordFromHash(br.HashValue);
132   Объявляет — bool blobContentInBrush = false;
133   Объявляет — FString s = br.Name;
134   Если (br.TexWidth || br.TexHeight)
135     Обновляет s операцией += с "\n" + FString::FromInt(br.TexWidth) + " x " + FString::FromInt(br.TexHeight)
136   Если (br.ReplayCount > 0)
137     Обновляет s операцией += с " replay #" + FString::FromInt(br.ReplayCount)
139   Записывает в _inspectedID значение bufferID
141   Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .Padding(BLOB_PADDING ) [ SNew(STextureGraphInsightDeviceBufferView) .recordID(bufferID) .blobID(_recordID) .withToolTip(true) ] ]
155 Если (addTouchedBorder)
157   Вызывает SetBorderImage(_borderBrush.Get())
```

<a id="sym-825027"></a>

## STextureGraphInsightBlobView::Construct::__anon0eaf34fb0102

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightBlobView.cpp, строка 90 · function

```
STextureGraphInsightBlobView::Construct::__anon0eaf34fb0102(TiledGrid::Size tx, TiledGrid::Size ty)
```

Лямбда AST · строки 90–126

```
89 Захват лямбды — [&]
91 Объявляет — bool highlight = false;
92 Если (tilesMask.Grid().IsValidTile(tx, ty))
94   Записывает в highlight значение tilesMask(tx, ty) != 0
97 Объявляет — auto subTileRid = br.GetTileBlob(tx, ty);
99 Если (isSingleTiledBlob || (subTileRid.id == _recordID.id))
101   Объявляет — RecordID bufferID = TextureGraphInsight::Instance()->GetSession()->GetRecord().FindDeviceBufferRecordFromHash(br.HashValue);
102   Объявляет — bool blobContentInBrush = false;
103   Записывает в _inspectedID значение bufferID
105   Операция — gridPanel->AddSlot(tx, ty) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(STextureGraphInsightDeviceBufferView) .recordID(bufferID) .blobID(_recordID) .withToolTip(true) ] ]
117 Иначе
119   Операция — gridPanel->AddSlot(tx, ty) [ SNew(STextureGraphInsightBlobView) .recordID(subTileRid) .withHighlight(highlight) ]
```

<a id="sym-825028"></a>

## STextureGraphInsightBlobView::OnInspect

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightBlobView.cpp, строка 161 · function

```
FReply STextureGraphInsightBlobView::OnInspect()
```

AST · строки 161–166

```
163 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(_inspectedID)
165 Возвращает FReply::Handled()
```

<a id="sym-825029"></a>

## STextureGraphInsightBlobView::OnMouseButtonDown

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightBlobView.cpp, строка 169 · function

```
FReply STextureGraphInsightBlobView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–173

```
172 Возвращает FReply::Unhandled()
```

<a id="sym-825030"></a>

## STextureGraphInsightBlobView::OnMouseButtonDoubleClick

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightBlobView.cpp, строка 175 · function

```
FReply STextureGraphInsightBlobView::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат OnInspect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает OnInspect()
```

<a id="sym-825031"></a>

## STextureGraphInsightDeviceBufferView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceBufferView.cpp, строка 22 · function

```
void STextureGraphInsightDeviceBufferView::Construct(const FArguments & InArgs)
```

AST · строки 22–163

```
24 Объявляет — RecordID recordID = InArgs._recordID;
25 Объявляет — RecordID blobID = InArgs._blobID;
26 Объявляет — bool withToolTip = InArgs._withToolTip;
27 Объявляет — bool withDescription = InArgs._withDescription;
29 Записывает в _recordID значение recordID
30 Записывает в _blobID значение blobID
33 Вызывает MakeWidgetMaterial()
36 Объявляет — TSharedPtr<SOverlay> overlay;
37 Операция — ChildSlot [ SAssignNew(overlay, SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(_brush.Get()) ] ]
48 Объявляет — bool useBlobId = false;
51 Записывает в useBlobId значение true
53 Если (!(blobID.IsValid() && blobID.IsBlob() && (blobID.Blob() != INVALID_INDEX)))
55   Вызывает UE_LOGF(LogTemp, Warning, "BlobTexture Invalid recordID for the buffer ?")
56   Завершает вызов без значения
61 Объявляет — BlobPtr blob;
62 Если (useBlobId)
64   Записывает в blob значение TextureGraphInsight::Instance()->GetSession()->GetCache().GetBlob(blobID)
66 Объявляет — DeviceBufferPtr buffer;
67 Если (blob)
69   Записывает в buffer значение blob->GetBufferRef().GetPtr()
70 Иначе
72   Записывает в buffer значение TextureGraphInsight::Instance()->GetSession()->GetCache().GetDeviceBuffer(recordID)
76 Если (!buffer)
77   Завершает вызов без значения
79 Объявляет — uint32_t SIMAGE_WIDTH = 512;
80 Объявляет — uint32_t SIMAGE_HEIGHT = 512;
82 Объявляет — const float TEXT_PADDING = 3.0;
83 Объявляет — const float BLOB_PADDING = 2.0;
85 Объявляет — bool blobContentInBrush = false;
87 Объявляет — const auto& d = buffer->Descriptor();
88 Объявляет — FString s = d.Name;
89 Если (d.Width || d.Height)
90   Обновляет s операцией += с "\n" + FString::FromInt(d.Width) + " x " + FString::FromInt(d.Height)
92 Обновляет s операцией += с "\n" + FString::FromInt(d.ItemsPerPoint) + " x " + FString(BufferDescriptor::FormatToString(d.Format))
93 Обновляет s операцией += с "\n" + HashToFString(buffer->Hash()->Value())
98 Записывает в _imageWidth значение std::min(d.Width, SIMAGE_WIDTH)
99 Записывает в _imageHeight значение std::min(d.Height, SIMAGE_HEIGHT)
100 Записывает в _imageName значение d.Name
105 Если (buffer)
108   Объявляет — auto tex = std::make_shared<Tex>();
110   Если (!buffer->IsNull())
112     Вызывает buffer->Raw() .then([this, tex](RawBufferPtr raw) mutable { return tex->LoadRaw(raw); }) .then([this, tex](auto result) mutable { if (result->IsOK()) { check(tex && tex->GetTexture()); tex->SetFilter(TextureFilter::TF_Nearest); UTexture* blobTexture = tex->GetTexture(); CreateWidgetBrush(blobTexture); } else { UE_LOGF(LogTemp, Warning, "BlobTexture failed to create the widget material"); } }) .fail([this, tex]() mutable { UE_LOGF(LogTemp, Warning, "BlobTexture failed to create the widget material"); })
136   Иначе
141 Иначе
143   Вызывает UE_LOGF(LogTemp, Warning, "BlobTexture failed to find the buffer ?")
148 Если (withToolTip)
150   Вызывает overlay->SetToolTipText(FText::FromString(s))
152 Если (withDescription)
154   Операция — overlay->AddSlot() .Padding(TEXT_PADDING) .VAlign(EVerticalAlignment::VAlign_Bottom) [ SNew(STextBlock) .Text(FText::FromString(s)) .AutoWrapText(true) ]
```

<a id="sym-825032"></a>

## STextureGraphInsightDeviceBufferView::Construct::__anon534fe9860102

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceBufferView.cpp, строка 114 · function

```
STextureGraphInsightDeviceBufferView::Construct::__anon534fe9860102(RawBufferPtr raw)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [this, tex]
115 Возвращает tex->LoadRaw(raw)
```

<a id="sym-825033"></a>

## STextureGraphInsightDeviceBufferView::Construct::__anon534fe9860202

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceBufferView.cpp, строка 118 · function

```
STextureGraphInsightDeviceBufferView::Construct::__anon534fe9860202(auto result)
```

Лямбда AST · строки 118–130

```
117 Захват лямбды — [this, tex]
119 Если (result->IsOK())
121   Вызывает check(tex && tex->GetTexture())
122   Вызывает tex->SetFilter(TextureFilter::TF_Nearest)
123   Объявляет — UTexture* blobTexture = tex->GetTexture();
124   Вызывает CreateWidgetBrush(blobTexture)
126 Иначе
128   Вызывает UE_LOGF(LogTemp, Warning, "BlobTexture failed to create the widget material")
```

<a id="sym-825034"></a>

## STextureGraphInsightDeviceBufferView::Construct::__anon534fe9860302

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceBufferView.cpp, строка 132 · function

```
STextureGraphInsightDeviceBufferView::Construct::__anon534fe9860302()
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [this, tex]
133 Вызывает UE_LOGF(LogTemp, Warning, "BlobTexture failed to create the widget material")
```

<a id="sym-825035"></a>

## STextureGraphInsightDeviceBufferView::CreateWidgetBrush

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceBufferView.cpp, строка 165 · function

```
void STextureGraphInsightDeviceBufferView::CreateWidgetBrush(UTexture * blobTexture)
```

AST · строки 165–170

```
166 Если (blobTexture && _brush && _brushMaterial)
167   Вызывает _brushMaterial->SetTextureParameterValue("BlobTex", blobTexture)
168   Вызывает _brushMaterial->SetScalarParameterValue("BlobTexIsValid", 1.0)
```

<a id="sym-825036"></a>

## STextureGraphInsightDeviceBufferView::MakeWidgetMaterial

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceBufferView.cpp, строка 172 · function

```
void STextureGraphInsightDeviceBufferView::MakeWidgetMaterial()
```

AST · строки 172–188

```
173 Записывает в _brush значение MakeShareable( new FSlateDynamicImageBrush( (UTexture2D*) nullptr, FVector2D(_imageWidth, _imageHeight), //desiredSize, FName(_imageName), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), ESlateBrushTileType::NoTile, ESlateBrushImageType::Linear ) )
184 Объявляет — UMaterial* material = LoadObject<UMaterial>(nullptr, TEXT("/TextureGraph/UI/Materials/BlobView"));
185 Записывает в _brushMaterial значение (UMaterialInstanceDynamic::Create(material, nullptr))
186 Вызывает _brushMaterial->SetScalarParameterValue("BlobTexIsValid", 0.0)
187 Вызывает _brush->SetResourceObject(_brushMaterial)
```

<a id="sym-825037"></a>

## STextureGraphInsightDeviceListViewRow::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 20 · function

```
STextureGraphInsightDeviceListViewRow::SLATE_BEGIN_ARGS(STextureGraphInsightDeviceListViewRow)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-825038"></a>

## STextureGraphInsightDeviceListViewRow::NameToColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 39 · function

```
Column STextureGraphInsightDeviceListViewRow::NameToColumn(const FName & name)
```

AST · строки 39–46

```
40 Цикл — for (int i = 0; i < NUM_COLUMNS; ++i)
42   Если (name == s_columnNames[i].first)
43     Возвращает Column(i)
45 Возвращает NUM_COLUMNS
```

<a id="sym-825039"></a>

## STextureGraphInsightDeviceListViewRow::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 48 · function

```
void STextureGraphInsightDeviceListViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 48–55

```
50 Записывает в _item значение InArgs._Item
51 Записывает в _recordID значение InArgs._Item->_recordID
52 Вызывает SMultiColumnTableRow<FItem >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
54 Вызывает Refresh()
```

<a id="sym-825040"></a>

## STextureGraphInsightDeviceListViewRow::GenerateWidgetForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 57 · function

```
TSharedRef<SWidget> STextureGraphInsightDeviceListViewRow::GenerateWidgetForColumn(const FName & columnName)
```

AST · строки 57–92

```
59 Объявляет — Column column = NameToColumn(columnName);
61 Если (column == Main)
63   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) ]
81 Иначе
83   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) .OnDoubleClicked(this, &STextureGraphInsightDeviceListViewRow::OnDoubleClickedResultColumn) ]
```

<a id="sym-825041"></a>

## STextureGraphInsightDeviceListViewRow::GetTextForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 94 · function

```
FText STextureGraphInsightDeviceListViewRow::GetTextForColumn(Column column) const
```

AST · строки 94–183

```
96 Объявляет — bool isDevice = (_recordID.IsDevice());
98 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBuffer(_recordID);
99 Объявляет — auto memSize = br.RawBufferMemSize;
101 Объявляет — FString s;
102 Выбор ветви — switch (column)
104   Ветка Main
105     Если (isDevice)
107       Объявляет — auto item = _item.Pin();
108       Если (item->_metaItem == 1)
109         Записывает в s значение FString(TEXT("erased"))
110       Иначе
111         Записывает в s значение (Device::DeviceType_Names((DeviceType) _recordID.Buffer_DeviceType()))
113     Иначе
114       Записывает в s значение br.Descriptor.Name
117     Выходит из ближайшего цикла или switch — break;
118   Ветка Count
119     Если (isDevice)
121       Объявляет — auto item = _item.Pin();
122       Записывает в s значение FString::FromInt(item->_children.Num())
124     Иначе
126       Записывает в s значение FString::FromInt(br.Rank)
128     Выходит из ближайшего цикла или switch — break;
129   Ветка Hash
130     Если (isDevice)
133     Иначе
135       Объявляет — auto& h = br.ID;
136       Записывает в s значение HashToFString(h)
138     Выходит из ближайшего цикла или switch — break;
139   Ветка Hash1
140     Если (isDevice)
143     Иначе
145       Объявляет — auto& h = br.HashValue;
146       Записывает в s значение HashToFString(h)
148     Выходит из ближайшего цикла или switch — break;
149   Ветка Hash2
150     Если (isDevice)
153     Иначе
155       Объявляет — auto& h = br.PrevHashValue;
156       Записывает в s значение HashToFString(h)
158     Выходит из ближайшего цикла или switch — break;
159   Ветка MemSize
160     Если (isDevice)
163     Иначе
165       Записывает в s значение FString::FromInt(memSize / 1024) + " kb"
167     Выходит из ближайшего цикла или switch — break;
168   Ветка Pixels
169     Если (isDevice)
172     Иначе
174       Если (br.Descriptor.Width || br.Descriptor.Height)
176         Записывает в s значение FString::FromInt(br.Descriptor.Width) + " x " + FString::FromInt(br.Descriptor.Height)
179     Выходит из ближайшего цикла или switch — break;
182 Возвращает FText::FromString(s)
```

<a id="sym-825042"></a>

## STextureGraphInsightDeviceListViewRow::Refresh

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 185 · function

```
void STextureGraphInsightDeviceListViewRow::Refresh()
```

AST · строки 185–233

```
187 Если (_recordID.IsDevice())
189   Если (!TextureGraphEngine::GetInstance())
191     Вызывает SetColorAndOpacity(FLinearColor(0.3f, 0.3f, 0.3f))
193   Иначе
195     Объявляет — auto item = _item.Pin();
196     Объявляет — auto device = TextureGraphEngine::GetInstance()->GetDeviceManager()->GetDevice(_recordID.Buffer_DeviceType());
197     Если (!device)
199       Вызывает SetColorAndOpacity(FLinearColor(0.2f, 0.2f, 0.2f))
201     Иначе
201       Если (item->_metaItem == 1)
203         Вызывает SetColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f))
204         Вызывает _textBoxes[Count]->SetText(FText::FromString(FString::FromInt(item->_children.Num())))
206       Иначе
208         Объявляет — auto count = device->GetNumDeviceBuffersUsed();
209         Если (count == 0)
210           Вызывает SetColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f))
211         Если (count != item->_children.Num())
212           Вызывает SetColorAndOpacity(FLinearColor(1.0f, 0.5f, 0.5f))
213         Иначе
214           Вызывает SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f))
216         Вызывает _textBoxes[Count]->SetText(FText::FromString(FString::FromInt(item->_children.Num())))
217         Вызывает _textBoxes[Hash]->SetText(FText::FromString(FString::FromInt(count)))
221 Иначе
223   Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBuffer(_recordID);
224   Если (br.bLeaked)
225     Вызывает SetColorAndOpacity(FLinearColor(1.0f, 0.8f, 0.5f))
226   Иначе
226     Если (br.bErased)
227       Вызывает SetColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f))
228     Иначе
229       Вызывает SetColorAndOpacity(FLinearColor(0.5f, 1.0f, 1.0f))
231   Вызывает _textBoxes[Count]->SetText(GetTextForColumn(Count))
```

<a id="sym-825043"></a>

## STextureGraphInsightDeviceListViewRow::OnDoubleClickedResultColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 235 · function

```
FReply STextureGraphInsightDeviceListViewRow::OnDoubleClickedResultColumn(const FGeometry &,const FPointerEvent &)
```

AST · строки 235–242

```
240 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(_recordID)
241 Возвращает FReply::Handled()
```

<a id="sym-825044"></a>

## STextureGraphInsightDeviceListView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 260 · function

```
void STextureGraphInsightDeviceListView::Construct(const FArguments & Args)
```

AST · строки 260–308

```
262 Записывает в _inspectOnSimpleClick значение Args._inspectOnSimpleClick
263 Записывает в _inspectDevices значение Args._inspectDevices
265 Объявляет — TSharedPtr<SHeaderRow> headerRow = SNew(SHeaderRow);
267 Цикл — for (int i = 0; i < STextureGraphInsightDeviceListViewRow::NUM_COLUMNS; i++)
269   Вызывает headerRow->AddColumn( SHeaderRow::Column(STextureGraphInsightDeviceListViewRow::s_columnNames[i].first) .DefaultLabel(FText::FromString(STextureGraphInsightDeviceListViewRow::s_columnNames[i].first.ToString())) .FillWidth(STextureGraphInsightDeviceListViewRow::s_columnNames[i].second) )
276 Операция — ChildSlot [ SAssignNew(_tableView, SItemTableView) .TreeItemsSource(&_rootItems) .OnGenerateRow(this, &STextureGraphInsightDeviceListView::OnGenerateRowForView) .OnGetChildren(this, &STextureGraphInsightDeviceListView::OnGetChildrenForView) .OnMouseButtonDoubleClick(this, &STextureGraphInsightDeviceListView::OnDoubleClickItemForView) .OnMouseButtonClick(this, &STextureGraphInsightDeviceListView::OnClickItemForView) .HeaderRow(headerRow) ]
291 Если (Args._recordID.IsBuffer())
292   Записывает в _rootDevice значение Args._recordID
295 Цикл — for (int i = 0; i < (int)DeviceType::Count; ++i)
297   Объявляет — auto deviceType = (DeviceType)i;
298   Объявляет — auto rid = RecordID::fromBuffer(deviceType, INVALID_INDEX);
299   Объявляет — FItem item = MakeShareable(new FItemData(rid));
300   Вызывает _rootItems.Add(item)
304 Объявляет — auto sr = StaticCastSharedRef<STextureGraphInsightDeviceListView>(this->AsShared());
305 Вызывает TextureGraphInsight::Instance()->GetSession()->OnDeviceBufferAdded().AddSP(sr, &STextureGraphInsightDeviceListView::OnDeviceBufferAdded)
306 Вызывает TextureGraphInsight::Instance()->GetSession()->OnDeviceBufferRemoved().AddSP(sr, &STextureGraphInsightDeviceListView::OnDeviceBufferRemoved)
307 Вызывает TextureGraphInsight::Instance()->GetSession()->OnEngineReset().AddSP(sr, &STextureGraphInsightDeviceListView::OnEngineReset)
```

<a id="sym-825045"></a>

## STextureGraphInsightDeviceListView::Reset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 310 · function

```
void STextureGraphInsightDeviceListView::Reset()
```

AST · строки 310–337

```
312 Цикл — for (int i = 0; i < (int)DeviceType::Count; ++i)
314   Объявляет — auto deviceType = (DeviceType)i;
315   Вызывает _rootItems[i]->_children.Empty()
316   Вызывает _rootItems[i]->_removedRoot.Reset()
317   Если (_rootItems[i]->_widget)
317     Вызывает _rootItems[i]->_widget->Refresh()
319   Если (TextureGraphInsight::Instance()->GetSession())
321     Объявляет — auto deviceBufferIDs = TextureGraphInsight::Instance()->GetSession()->GetRecord().FetchActiveDeviceBufferIDs((DeviceType)i);
322     Перебор — for (auto rid : deviceBufferIDs)
324       Вызывает _rootItems[i]->_children.Add(MakeShareable(new FItemData(rid)))
329 Если (_rootDevice.IsDevice())
331   Вызывает _tableView->SetItemExpansion(_rootItems[_rootDevice.Buffer_DeviceType()], true)
334 Вызывает _tableView->RequestListRefresh()
336 Вызывает RefreshRootItems()
```

<a id="sym-825046"></a>

## STextureGraphInsightDeviceListView::OnGenerateRowForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 339 · function

```
TSharedRef<ITableRow> STextureGraphInsightDeviceListView::OnGenerateRowForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 339–342

```
341 Возвращает SAssignNew(item->_widget, STextureGraphInsightDeviceListViewRow, OwnerTable).Item(item)
```

<a id="sym-825047"></a>

## STextureGraphInsightDeviceListView::OnClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 344 · function

```
void STextureGraphInsightDeviceListView::OnClickItemForView(FItem item)
```

AST · строки 344–348

```
346 Если (_inspectOnSimpleClick)
347   Вызывает OnInspect(item)
```

<a id="sym-825048"></a>

## STextureGraphInsightDeviceListView::OnDoubleClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 349 · function

```
void STextureGraphInsightDeviceListView::OnDoubleClickItemForView(FItem item)
```

Передаёт управление OnInspect с аргументами item. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает OnInspect(item)
```

<a id="sym-825049"></a>

## STextureGraphInsightDeviceListView::OnInspect

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 354 · function

```
void STextureGraphInsightDeviceListView::OnInspect(FItem item)
```

AST · строки 354–366

```
356 Если (item->_recordID.IsDevice())
358   Если (item->_metaItem > 0)
359     Завершает вызов без значения
360   Если (!_inspectDevices)
361     Завершает вызов без значения
364 Объявляет — auto record = item->_recordID;
365 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(record)
```

<a id="sym-825050"></a>

## STextureGraphInsightDeviceListView::OnDeviceBufferAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 368 · function

```
void STextureGraphInsightDeviceListView::OnDeviceBufferAdded(const RecordIDArray & rids)
```

AST · строки 368–384

```
370 Перебор — for (const auto& rid : rids)
372   Если (!rid.IsBuffer() || (rid.Buffer() == INVALID_INDEX))
373     Переходит к следующей итерации — continue;
375   Объявляет — auto i = rid.Buffer_DeviceType();
376   Объявляет — FItem item = MakeShareable(new FItemData(rid));
377   Вызывает _rootItems[i]->_children.Add(item)
381 Вызывает RefreshRootItems()
383 Вызывает _tableView->RequestListRefresh()
```

<a id="sym-825051"></a>

## STextureGraphInsightDeviceListView::OnDeviceBufferRemoved

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 386 · function

```
void STextureGraphInsightDeviceListView::OnDeviceBufferRemoved(const RecordIDArray & rids)
```

AST · строки 386–419

```
388 Перебор — for (const auto& rid : rids)
390   Если (!rid.IsBuffer() || (rid.Buffer() == INVALID_INDEX))
391     Переходит к следующей итерации — continue;
394   Объявляет — auto& root = _rootItems[rid.Buffer_DeviceType()];
395   Объявляет — auto& children = root->_children;
397   Объявляет — auto index = children.IndexOfByKey(rid);
398   Если (index == INDEX_NONE)
399     Переходит к следующей итерации — continue;
403   Если (!root->_removedRoot)
405     Записывает в root->_removedRoot значение MakeShareable(new FItemData(root->_recordID, 1))
410   Вызывает root->_removedRoot->_children.Add(children[index])
411   Вызывает children.RemoveAt(index)
415 Вызывает RefreshRootItems()
417 Вызывает _tableView->RequestListRefresh()
```

<a id="sym-825052"></a>

## STextureGraphInsightDeviceListView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 421 · function

```
void STextureGraphInsightDeviceListView::OnEngineReset(int id)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает Reset()
```

<a id="sym-825053"></a>

## operator <

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 426 · function

```
bool operator <(const STextureGraphInsightDeviceListView::FItem & a,const STextureGraphInsightDeviceListView::FItem & b)
```

AST · строки 426–429

```
428 Возвращает ((uint32) a->_rank) < ((uint32) b->_rank)
```

<a id="sym-825054"></a>

## STextureGraphInsightDeviceListView::RefreshRootItems

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 431 · function

```
void STextureGraphInsightDeviceListView::RefreshRootItems()
```

AST · строки 431–460

```
433 Перебор — for (auto& i: _rootItems)
436   Перебор — for (auto& c : i->_children)
438     Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBuffer(c->_recordID);
439     Записывает в c->_rank значение br.Rank
441   Вызывает i->_children.Sort()
443   Если (i->_widget)
445     Вызывает i->_widget->Refresh()
447     Перебор — for (auto& c : i->_children)
449       Если (c->_widget)
451         Вызывает c->_widget->Refresh()
455   Если (i->_removedRoot && i->_removedRoot->_widget)
457     Вызывает i->_removedRoot->_widget->Refresh()
```

<a id="sym-825055"></a>

## STextureGraphInsightDeviceView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 462 · function

```
void STextureGraphInsightDeviceView::Construct(const FArguments & Args)
```

AST · строки 462–555

```
464 Записывает в _deviceType значение (DeviceType) Args._deviceType
466 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(Device::DeviceType_Names(_deviceType))) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString("Threads")) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() [ SAssignNew(_threadCount, STextBlock) .Text(FText::FromString("__")) .AutoWrapText(true) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString("Memory")) ] + SHorizontalBox::Slot() [ SAssignNew(_mem_percent, STextBlock) .Text(FText::FromString("___%")) .AutoWrapText(true) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() [ SAssignNew(_mem_number, STextBlock) .Text(FText::FromString("______ Kb")) .AutoWrapText(true) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() [ SAssignNew(_mem_budget, STextBlock) .Text(FText::FromString("______ Kb")) .AutoWrapText(true) .Justification(ETextJustify::Right) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString("Buffers")) ] + SHorizontalBox::Slot() [ SAssignNew(_buffer_percent, STextBlock) .Text(FText::FromString("___%")) .AutoWrapText(true) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() [ SAssignNew(_buffer_number, STextBlock) .Text(FText::FromString("______")) .AutoWrapText(true) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() [ SAssignNew(_buffer_budget, STextBlock) .Text(FText::FromString("______")) .AutoWrapText(true) .Justification(ETextJustify::Right) ] ] ]
```

<a id="sym-825056"></a>

## STextureGraphInsightDeviceView::Refresh

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 557 · function

```
void STextureGraphInsightDeviceView::Refresh()
```

AST · строки 557–584

```
559 Объявляет — auto device = TextureGraphEngine::GetInstance()->GetDeviceManager()->GetDevice(_deviceType);
560 Вызывает _threadCount->SetText(FText::FromString(FString::FromInt(device->GetMaxThreads())))
562 Объявляет — auto memMax = device->GetMaxMemory();
563 Объявляет — auto memUsed = device->GetMemUsed();
564 Объявляет — auto memPercent = 0;
565 Если (memMax > 0)
566   Записывает в memPercent значение (memUsed * 100) / memMax
568 Объявляет — auto bufferMax = device->GetNumDeviceBuffersMax();
569 Объявляет — auto bufferUsed = device->GetNumDeviceBuffersUsed();
570 Объявляет — auto bufferPercent = 0;
571 Если (bufferMax > 0)
572   Записывает в bufferPercent значение (bufferUsed * 100) / bufferMax
575 Вызывает _mem_percent->SetText(FText::FromString(FString::FromInt(memPercent)))
576 Вызывает _mem_number->SetText(FText::FromString(FString::FromInt(memUsed / (1024 * 1024)) + " Mb"))
577 Вызывает _mem_budget->SetText(FText::FromString(FString::FromInt(memMax / (1024 * 1024)) + " Mb"))
579 Вызывает _buffer_percent->SetText(FText::FromString(FString::FromInt(bufferPercent)))
580 Вызывает _buffer_number->SetText(FText::FromString(FString::FromInt(bufferUsed)))
581 Вызывает _buffer_budget->SetText(FText::FromString(FString::FromInt(bufferMax)))
```

<a id="sym-825057"></a>

## STextureGraphInsightDeviceManagerView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 588 · function

```
void STextureGraphInsightDeviceManagerView::Construct(const FArguments & Args)
```

AST · строки 588–594

```
591 Объявляет — auto sr = StaticCastSharedRef<STextureGraphInsightDeviceManagerView>(this->AsShared());
592 Вызывает TextureGraphInsight::Instance()->GetSession()->OnUpdateIdle().AddSP(sr, &STextureGraphInsightDeviceManagerView::OnUpdate)
593 Вызывает TextureGraphInsight::Instance()->GetSession()->OnEngineReset().AddSP(sr, &STextureGraphInsightDeviceManagerView::OnEngineReset)
```

<a id="sym-825058"></a>

## STextureGraphInsightDeviceManagerView::Reset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 596 · function

```
void STextureGraphInsightDeviceManagerView::Reset()
```

AST · строки 596–628

```
598 Вызывает _deviceViews.clear()
600 Объявляет — TSharedPtr<SVerticalBox> vbox;
601 Операция — ChildSlot [ SAssignNew(vbox, SVerticalBox) ]
606 Если (TextureGraphEngine::GetInstance())
608   Цикл — for (int i = 0; i < (int)DeviceType::Count; ++i)
613     Объявляет — auto deviceType = (DeviceType)i;
614     Объявляет — auto device = TextureGraphEngine::GetInstance()->GetDeviceManager()->GetDevice(deviceType);
615     Если (device)
617       Объявляет — TSharedPtr< STextureGraphInsightDeviceView> deviceView;
618       Операция — vbox->AddSlot() [ SAssignNew(deviceView, STextureGraphInsightDeviceView) .deviceType(deviceType) ]
624       Вызывает _deviceViews.push_back(deviceView)
```

<a id="sym-825059"></a>

## STextureGraphInsightDeviceManagerView::OnUpdate

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 630 · function

```
void STextureGraphInsightDeviceManagerView::OnUpdate()
```

AST · строки 630–636

```
632 Перебор — for (auto& d : _deviceViews)
634   Вызывает d->Refresh()
```

<a id="sym-825060"></a>

## STextureGraphInsightDeviceManagerView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightDeviceView.cpp, строка 638 · function

```
void STextureGraphInsightDeviceManagerView::OnEngineReset(int32 id)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 638–641

```
640 Вызывает Reset()
```

<a id="sym-825061"></a>

## STextureGraphInsightBatchInspectorView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 18 · function

```
void STextureGraphInsightBatchInspectorView::Construct(const FArguments & Args)
```

AST · строки 18–23

```
20 Вызывает _rootItems.Empty(0)
22 Вызывает InspectBatch(Args._recordID)
```

<a id="sym-825062"></a>

## STextureGraphInsightBatchInspectorView::OnGenerateTileForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 25 · function

```
TSharedRef<ITableRow> STextureGraphInsightBatchInspectorView::OnGenerateTileForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 25–52

```
27 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(item->_batchID);
29 Объявляет — RecordID targetRID = br.ResultBlobs[item->_targetIndex];
30 Объявляет — FString targetTypeName = TextureHelper::TextureTypeToString((TextureType) item->_targetIndex);
31 Объявляет — FString label = "Target " + targetTypeName + " : " + FString::FromInt(targetRID.Blob());
32 Возвращает SNew(STableRow<FItem>, OwnerTable) .Padding(4) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHeader) [ SNew(STextBlock) .Text(FText::FromString(label)) ] ] + SVerticalBox::Slot() [ SNew(STextureGraphInsightBlobView) .recordID(targetRID) ] ]
```

<a id="sym-825063"></a>

## STextureGraphInsightBatchInspectorView::InspectBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 54 · function

```
void STextureGraphInsightBatchInspectorView::InspectBatch(RecordID batchID)
```

AST · строки 54–91

```
56 Если (!batchID.IsBatch())
58   Записывает в batchID значение RecordID()
61 Вызывает _rootItems.Empty()
63 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(batchID);
65 Объявляет — int32 resultIdx = 0;
66 Перебор — for (auto inputBlobId : br.ResultBlobs)
68   Если (inputBlobId.IsValid())
69     Вызывает _rootItems.Add(MakeShareable(new FItemData(batchID, resultIdx)))
70   Операция — resultIdx++
73 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(3) [ SAssignNew(_view, SItemTileView) .ListItemsSource(&_rootItems) .ItemWidth(256) .ItemHeight(256) .OnGenerateTile(this, &STextureGraphInsightBatchInspectorView::OnGenerateTileForView) ] ]
90 Вызывает _view->RequestListRefresh()
```

<a id="sym-825064"></a>

## STextureGraphInsightJobInspectorView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 94 · function

```
void STextureGraphInsightJobInspectorView::Construct(const FArguments & Args)
```

AST · строки 94–99

```
96 Вызывает _rootItems.Empty(0)
98 Вызывает InspectJob(Args._recordID)
```

<a id="sym-825065"></a>

## STextureGraphInsightJobInspectorView::OnGenerateTileForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 101 · function

```
TSharedRef<ITableRow> STextureGraphInsightJobInspectorView::OnGenerateTileForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 101–130

```
103 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(item->_jobID);
104 Объявляет — const auto& jr = br.GetJob(item->_jobID);
106 Объявляет — RecordID inputRID = jr.InputBlobIds[item->_inputIndex];
108 Объявляет — FString label = jr.InputArgNames[item->_inputIndex] + " : " + FString::FromInt(inputRID.Blob());
109 Возвращает SNew(STableRow<FItem>, OwnerTable) .Padding(4) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHeader) [ SNew(STextBlock) .Text(FText::FromString(label)) ] ] + SVerticalBox::Slot() [ SNew(STextureGraphInsightBlobView) .recordID(inputRID) .tilesMask(item->_tilesMask) ] ]
```

<a id="sym-825066"></a>

## STextureGraphInsightJobInspectorView::InspectJob

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 132 · function

```
void STextureGraphInsightJobInspectorView::InspectJob(RecordID jobID)
```

AST · строки 132–175

```
134 Если (!jobID.IsJob())
136   Записывает в jobID значение RecordID()
139 Вызывает _rootItems.Empty()
141 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(jobID);
142 Объявляет — const auto& jr = br.GetJob(jobID);
144 Объявляет — int32 inputIdx = 0;
145 Перебор — for (auto inputBlobId : jr.InputBlobIds)
147   Если (inputBlobId.IsValid())
148     Вызывает _rootItems.Add(MakeShareable(new FItemData(jobID, inputIdx)))
149   Операция — inputIdx++
152 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(3) [ SAssignNew(_outBlobView, STextureGraphInsightBlobView) .recordID(jr.ResultBlobId) .tilesMask(jr.Tiles) ] + SSplitter::Slot() [ SAssignNew(_view, SItemTileView) .ListItemsSource(&_rootItems) .ItemWidth(256) .ItemHeight(256) .OnGenerateTile(this, &STextureGraphInsightJobInspectorView::OnGenerateTileForView) ] ]
174 Вызывает _view->RequestListRefresh()
```

<a id="sym-825067"></a>

## STextureGraphInsightBlobInspectorView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 178 · function

```
void STextureGraphInsightBlobInspectorView::Construct(const FArguments & Args)
```

Передаёт управление InspectBlob с аргументами Args._recordID. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает InspectBlob(Args._recordID)
```

<a id="sym-825068"></a>

## STextureGraphInsightBlobInspectorView::InspectBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 184 · function

```
void STextureGraphInsightBlobInspectorView::InspectBlob(RecordID blobID)
```

AST · строки 184–191

```
186 Операция — ChildSlot [ SAssignNew(_blobView, STextureGraphInsightBlobView) .recordID(blobID) ]
```

<a id="sym-825069"></a>

## STextureGraphInsightDeviceBufferInspectorView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 193 · function

```
void STextureGraphInsightDeviceBufferInspectorView::Construct(const FArguments & Args)
```

Передаёт управление InspectBuffer с аргументами Args._recordID. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает InspectBuffer(Args._recordID)
```

<a id="sym-825070"></a>

## STextureGraphInsightDeviceBufferInspectorView::InspectBuffer

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 199 · function

```
void STextureGraphInsightDeviceBufferInspectorView::InspectBuffer(RecordID rid)
```

AST · строки 199–218

```
201 Если (rid.IsDevice())
203   Операция — ChildSlot [ SNew(STextureGraphInsightDeviceView) .deviceType((DeviceType) rid.Buffer_DeviceType()) ]
209 Иначе
211   Операция — ChildSlot [ SNew(STextureGraphInsightDeviceBufferView) .recordID(rid) .withDescription(true) ]
```

<a id="sym-825071"></a>

## STextureGraphInsightInspectorView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 221 · function

```
void STextureGraphInsightInspectorView::Construct(const FArguments & Args)
```

AST · строки 221–245

```
223 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(_recordTrail, STextureGraphInsightRecordTrailView) ] + SVerticalBox::Slot() [ SAssignNew(_stack, SOverlay) ] ]
238 Объявляет — auto sr = StaticCastSharedRef<STextureGraphInsightInspectorView>(this->AsShared());
239 Вызывает TextureGraphInsight::Instance()->GetSession()->OnBatchInspected().AddSP(sr, &STextureGraphInsightInspectorView::OnInspected)
240 Вызывает TextureGraphInsight::Instance()->GetSession()->OnJobInspected().AddSP(sr, &STextureGraphInsightInspectorView::OnInspected)
241 Вызывает TextureGraphInsight::Instance()->GetSession()->OnBlobInspected().AddSP(sr, &STextureGraphInsightInspectorView::OnInspected)
242 Вызывает TextureGraphInsight::Instance()->GetSession()->OnBufferInspected().AddSP(sr, &STextureGraphInsightInspectorView::OnInspected)
244 Вызывает TextureGraphInsight::Instance()->GetSession()->OnEngineReset().AddSP(sr, &STextureGraphInsightInspectorView::OnEngineReset)
```

<a id="sym-825072"></a>

## STextureGraphInsightInspectorView::OnInspected

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 248 · function

```
void STextureGraphInsightInspectorView::OnInspected(RecordID rid)
```

AST · строки 248–285

```
250 Вызывает _recordTrail->Refresh(rid)
251 Вызывает _stack->ClearChildren()
253 Если (rid.IsBuffer())
255   Операция — _stack->AddSlot() [ SNew(STextureGraphInsightDeviceBufferInspectorView) .recordID(rid) ]
261 Иначе
261   Если (rid.IsBlob())
263     Операция — _stack->AddSlot() [ SNew(STextureGraphInsightBlobInspectorView) .recordID(rid) ]
269   Иначе
269     Если (rid.IsJob())
271       Операция — _stack->AddSlot() [ SNew(STextureGraphInsightJobInspectorView) .recordID(rid) ]
277     Иначе
277       Если (rid.IsBatch())
279         Операция — _stack->AddSlot() [ SNew(STextureGraphInsightBatchInspectorView) .recordID(rid) ]
```

<a id="sym-825073"></a>

## STextureGraphInsightInspectorView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightInspectorView.cpp, строка 288 · function

```
void STextureGraphInsightInspectorView::OnEngineReset(int32 id)
```

AST · строки 288–293

```
291 Вызывает _recordTrail->Refresh(RecordID())
292 Вызывает _stack->ClearChildren()
```

<a id="sym-825074"></a>

## STextureGraphInsightMixListViewRow::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 17 · function

```
STextureGraphInsightMixListViewRow::SLATE_BEGIN_ARGS(STextureGraphInsightMixListViewRow)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-825075"></a>

## STextureGraphInsightMixListViewRow::NameToColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 33 · function

```
Column STextureGraphInsightMixListViewRow::NameToColumn(const FName & name)
```

AST · строки 33–40

```
34 Цикл — for (int i = 0; i < NUM_COLUMNS; ++i)
36   Если (name == s_columnNames[i].first)
37     Возвращает Column(i)
39 Возвращает NUM_COLUMNS
```

<a id="sym-825076"></a>

## STextureGraphInsightMixListViewRow::GenerateWidgetForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 42 · function

```
TSharedRef<SWidget> STextureGraphInsightMixListViewRow::GenerateWidgetForColumn(const FName & columnName)
```

AST · строки 42–81

```
44 Если (_recordID.IsValid())
46   Объявляет — Column column = NameToColumn(columnName);
48   Если (column == Main)
50     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) ]
67   Иначе
69     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) .OnDoubleClicked(this, &STextureGraphInsightMixListViewRow::OnDoubleClickedResultColumn) ]
80 Возвращает SNullWidget::NullWidget
```

<a id="sym-825077"></a>

## STextureGraphInsightMixListViewRow::GetTextForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 83 · function

```
FText STextureGraphInsightMixListViewRow::GetTextForColumn(Column column) const
```

AST · строки 83–135

```
85 Объявляет — FString s;
86 Если (_recordID.IsMix())
88   Объявляет — const auto& mr = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetMix(_recordID);
90   Выбор ветви — switch (column)
92     Ветка Main
93       Записывает в s значение "Mix " + FString::FromInt(_recordID.Mix())
94       Выходит из ближайшего цикла или switch — break;
96     Ветка Name
97       Записывает в s значение mr.Name
98       Выходит из ближайшего цикла или switch — break;
100     Ветка Parent
101       Если (mr.IsInstanceMix())
103         Записывает в s значение "Mix " + FString::FromInt(mr.ParentMixID.Mix())
105       Выходит из ближайшего цикла или switch — break;
107     Ветка Instances
108       Если (!mr.IsInstanceMix())
110         Записывает в s значение FString::FromInt(mr.InstanceMixIDs.size())
112       Выходит из ближайшего цикла или switch — break;
115 Иначе
115   Если (_recordID.IsBatch())
117     Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(_recordID);
118     Выбор ветви — switch (column)
120       Ветка Main
121         Записывает в s значение "Batch " + FString::FromInt(_recordID.Batch())
122         Выходит из ближайшего цикла или switch — break;
124       Ветка Name
125         Записывает в s значение br.Action
126         Выходит из ближайшего цикла или switch — break;
128       Ветка Parent
129         Выходит из ближайшего цикла или switch — break;
130       Ветка Instances
131         Выходит из ближайшего цикла или switch — break;
134 Возвращает FText::FromString(s)
```

<a id="sym-825078"></a>

## STextureGraphInsightMixListViewRow::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 138 · function

```
void STextureGraphInsightMixListViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 138–144

```
140 Записывает в _recordID значение InArgs._Item->_recordID
141 Вызывает SMultiColumnTableRow<FItem >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
143 Вызывает Refresh()
```

<a id="sym-825079"></a>

## STextureGraphInsightMixListViewRow::Refresh

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 146 · function

```
void STextureGraphInsightMixListViewRow::Refresh()
```

AST · строки 146–150

```
148 Объявляет — const auto& mr = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetMix(_recordID);
149 Вызывает _textBoxes[Name]->SetText(GetTextForColumn(Name))
```

<a id="sym-825080"></a>

## STextureGraphInsightMixListViewRow::OnDoubleClickedResultColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 152 · function

```
FReply STextureGraphInsightMixListViewRow::OnDoubleClickedResultColumn(const FGeometry &,const FPointerEvent &)
```

AST · строки 152–159

```
157 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(_recordID)
158 Возвращает FReply::Handled()
```

<a id="sym-825081"></a>

## STextureGraphInsightMixListView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 173 · function

```
void STextureGraphInsightMixListView::Construct(const FArguments & Args)
```

AST · строки 173–206

```
176 Объявляет — TSharedPtr<SHeaderRow> headerRow = SNew(SHeaderRow);
178 Цикл — for (int i = 0; i < STextureGraphInsightMixListViewRow::NUM_COLUMNS; i++)
180   Вызывает headerRow->AddColumn( SHeaderRow::Column(STextureGraphInsightMixListViewRow::s_columnNames[i].first) .DefaultLabel(FText::FromString(STextureGraphInsightMixListViewRow::s_columnNames[i].first.ToString())) .FillWidth(STextureGraphInsightMixListViewRow::s_columnNames[i].second) )
187 Операция — ChildSlot [ SAssignNew(_tableView, SItemTableView) //.ListItemsSource(&_rootItems) .TreeItemsSource(&_rootItems) .OnGenerateRow(this, &STextureGraphInsightMixListView::OnGenerateRowForView) .OnGetChildren(this, &STextureGraphInsightMixListView::OnGetChildrenForView) .OnMouseButtonDoubleClick(this, &STextureGraphInsightMixListView::OnDoubleClickItemForView) .OnMouseButtonClick(this, &STextureGraphInsightMixListView::OnClickItemForView) .HeaderRow(headerRow) ]
201 Объявляет — auto sr = StaticCastSharedRef<STextureGraphInsightMixListView>(this->AsShared());
202 Вызывает TextureGraphInsight::Instance()->GetSession()->OnMixAdded().AddSP(sr, &STextureGraphInsightMixListView::OnMixNew)
203 Вызывает TextureGraphInsight::Instance()->GetSession()->OnMixUpdated().AddSP(sr, &STextureGraphInsightMixListView::OnMixUpdate)
204 Вызывает TextureGraphInsight::Instance()->GetSession()->OnEngineReset().AddSP(sr, &STextureGraphInsightMixListView::OnEngineReset)
```

<a id="sym-825082"></a>

## STextureGraphInsightMixListView::OnGenerateRowForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 208 · function

```
TSharedRef<ITableRow> STextureGraphInsightMixListView::OnGenerateRowForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 208–211

```
210 Возвращает SAssignNew(item->_widget, STextureGraphInsightMixListViewRow, OwnerTable).Item(item)
```

<a id="sym-825083"></a>

## STextureGraphInsightMixListView::OnClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 213 · function

```
void STextureGraphInsightMixListView::OnClickItemForView(FItem item)
```

AST · строки 213–218

```
216 Объявляет — auto record = item->_recordID;
217 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(record)
```

<a id="sym-825084"></a>

## STextureGraphInsightMixListView::OnDoubleClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 219 · function

```
void STextureGraphInsightMixListView::OnDoubleClickItemForView(FItem item)
```

AST · строки 219–224

```
222 Объявляет — auto record = item->_recordID;
223 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(record)
```

<a id="sym-825085"></a>

## STextureGraphInsightMixListView::OnMixNew

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 226 · function

```
void STextureGraphInsightMixListView::OnMixNew(RecordID rid)
```

AST · строки 226–237

```
228 Объявляет — const auto& mr = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetMix(rid);
230 Объявляет — FItem item = MakeShareable(new FItemData(rid));
232 Вызывает _rootItems.Add(item)
234 Вызывает UpdateItemData(*_rootItems.Last())
236 Вызывает _tableView->RequestListRefresh()
```

<a id="sym-825086"></a>

## operator ==

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 239 · function

```
bool operator ==(const STextureGraphInsightMixListView::FItem & a,const RecordID & i)
```

Результат определяет оператор == для левого операнда a->_recordID.id и правого операнда i.id.

AST · строки 239–242

```
241 Возвращает a->_recordID.id == i.id
```

<a id="sym-825087"></a>

## STextureGraphInsightMixListView::RefreshRootItems

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 244 · function

```
void STextureGraphInsightMixListView::RefreshRootItems()
```

AST · строки 244–261

```
246 Перебор — for (auto& i : _rootItems)
248   Если (i->_widget)
250     Вызывает i->_widget->Refresh()
252     Перебор — for (auto& c : i->_children)
254       Если (c->_widget)
256         Вызывает c->_widget->Refresh()
```

<a id="sym-825088"></a>

## STextureGraphInsightMixListView::OnMixUpdate

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 263 · function

```
void STextureGraphInsightMixListView::OnMixUpdate(RecordID rid)
```

AST · строки 263–272

```
265 Объявляет — auto itemPtr = _rootItems.FindByKey(rid);
266 Если (itemPtr)
268   Вызывает UpdateItemData(*(* itemPtr))
271 Вызывает _tableView->RequestListRefresh()
```

<a id="sym-825089"></a>

## STextureGraphInsightMixListView::UpdateItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 274 · function

```
void STextureGraphInsightMixListView::UpdateItemData(FItemData & item)
```

AST · строки 274–305

```
276 Если (item._recordID.IsMix())
278   Объявляет — const auto& mr = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetMix(item._recordID);
280   Цикл — for (int i = 0; i < mr.Batches.size(); ++i)
282     Объявляет — auto bid = mr.Batches[i];
283     Если (i < item._children.Num() && item._children[i]->_recordID.id == bid.id)
286     Иначе
288       Если (i < item._children.Num())
291         Вызывает item._children.SetNum(i)
294       Объявляет — auto newItem = MakeShareable(new FItemData(bid));
295       Вызывает item._children.Push(newItem)
296       Вызывает UpdateItemData(*item._children.Last())
300   Если (item._widget)
302     Вызывает item._widget->Refresh()
```

<a id="sym-825090"></a>

## STextureGraphInsightMixListView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightMixView.cpp, строка 307 · function

```
void STextureGraphInsightMixListView::OnEngineReset(int id)
```

AST · строки 307–311

```
309 Вызывает _rootItems.Empty()
310 Вызывает _tableView->RequestListRefresh()
```

<a id="sym-825091"></a>

## STextureGraphInsightRecordTrailView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightRecordTrailView.cpp, строка 9 · function

```
void STextureGraphInsightRecordTrailView::Construct(const FArguments & Args)
```

AST · строки 9–18

```
11 Операция — ChildSlot [ SAssignNew(_trail, SBreadcrumbTrail<RecordID>) .OnCrumbClicked(this, &STextureGraphInsightRecordTrailView::OnCrumbClicked) ]
17 Вызывает Refresh(Args._recordID)
```

<a id="sym-825092"></a>

## STextureGraphInsightRecordTrailView::FindRootRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightRecordTrailView.cpp, строка 21 · function

```
RecordID STextureGraphInsightRecordTrailView::FindRootRecord(RecordID rid)
```

AST · строки 21–47

```
23 Если (rid.IsBuffer())
25   Объявляет — const auto& bufferRecord = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBuffer(rid);
27   Возвращает TextureGraphInsight::Instance()->GetSession()->GetRecord().FindBlobRecord(bufferRecord.HashValue)
29 Иначе
29   Если (rid.IsBlob())
31     Объявляет — const auto& blobRecord = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBlob(rid);
32     Возвращает blobRecord.SourceID
34   Иначе
34     Если (rid.IsJob())
36       Возвращает RecordID::fromBatch(rid.Batch())
38     Иначе
38       Если (rid.IsBatch())
40         Объявляет — const auto& batchRecord = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(rid);
42       Иначе
42         Если (rid.IsAction())
46 Возвращает RecordID()
```

<a id="sym-825093"></a>

## STextureGraphInsightRecordTrailView::Refresh

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightRecordTrailView.cpp, строка 49 · function

```
void STextureGraphInsightRecordTrailView::Refresh(RecordID rid)
```

AST · строки 49–97

```
51 Вызывает _trail->ClearCrumbs(true)
54 Объявляет — RecordIDArray trail;
55 Тело цикла — do
57   Вызывает trail.emplace_back(rid)
58   Записывает в rid значение FindRootRecord(rid)
55 Условие продолжения — (rid.IsValid())
62 Цикл с условием — while (!trail.empty())
64   Объявляет — auto id = trail.back();
65   Вызывает trail.pop_back()
67   Если (id.IsBuffer())
69     Объявляет — const auto& bufferRecord = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBuffer(id);
70     Вызывает _trail->PushCrumb(FText::FromString("Buffer " + HashToFString(bufferRecord.HashValue)), id)
72   Иначе
72     Если (id.IsBlob())
74       Объявляет — const auto& blobRecord = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBlob(id);
75       Вызывает _trail->PushCrumb(FText::FromString("Blob " + HashToFString(blobRecord.HashValue)), id)
77     Иначе
77       Если (id.IsJob())
79         Объявляет — const auto& jobRecord = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetJob(id);
80         Вызывает _trail->PushCrumb(FText::FromString(jobRecord.TransformName), id)
82       Иначе
82         Если (id.IsBatch())
84           Объявляет — const auto& batchRecord = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(id);
85           Вызывает _trail->PushCrumb(FText::FromString("Batch " + FString::FromInt(batchRecord.BatchID)), id)
87         Иначе
87           Если (id.IsAction())
89             Объявляет — const auto& actionRecord = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetAction(id);
90             Вызывает _trail->PushCrumb(FText::FromString("Action " + actionRecord.Name), id)
92           Иначе
94             Вызывает _trail->PushCrumb(FText::FromString(FString("Null")), RecordID())
```

<a id="sym-825094"></a>

## STextureGraphInsightRecordTrailView::OnCrumbClicked

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightRecordTrailView.cpp, строка 99 · function

```
void STextureGraphInsightRecordTrailView::OnCrumbClicked(const RecordID & rid)
```

AST · строки 99–102

```
101 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(rid)
```

<a id="sym-825095"></a>

## STextureGraphInsightResourceViewRow::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 20 · function

```
STextureGraphInsightResourceViewRow::SLATE_BEGIN_ARGS(STextureGraphInsightResourceViewRow)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-825096"></a>

## STextureGraphInsightResourceViewRow::NameToColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 40 · function

```
Column STextureGraphInsightResourceViewRow::NameToColumn(const FName & name)
```

AST · строки 40–47

```
41 Цикл — for (int i = 0; i < NUM_COLUMNS; ++i)
43   Если (name == s_columnNames[i].first)
44     Возвращает Column(i)
46 Возвращает NUM_COLUMNS
```

<a id="sym-825097"></a>

## STextureGraphInsightResourceViewRow::GenerateWidgetForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 49 · function

```
TSharedRef<SWidget> STextureGraphInsightResourceViewRow::GenerateWidgetForColumn(const FName & columnName)
```

AST · строки 49–89

```
51 Если (_recordID.IsValid())
53   Объявляет — Column column = NameToColumn(columnName);
55   Если (column == Main)
57     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) ]
75   Иначе
77     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) .OnDoubleClicked(this, &STextureGraphInsightResourceViewRow::OnDoubleClickedResultColumn) ]
88 Возвращает SNullWidget::NullWidget
```

<a id="sym-825098"></a>

## STextureGraphInsightResourceViewRow::GetTextForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 91 · function

```
FText STextureGraphInsightResourceViewRow::GetTextForColumn(Column column) const
```

AST · строки 91–138

```
93 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBlob(_recordID);
95 Объявляет — FString s;
96 Выбор ветви — switch (column)
98   Ветка Main
99     Записывает в s значение FString::FromInt(_recordID.Blob())
100     Если (br.ReplayCount > 0)
101       Обновляет s операцией += с " ...#" + FString::FromInt(br.ReplayCount)
102     Выходит из ближайшего цикла или switch — break;
103   Ветка Hash
104     Записывает в s значение HashToFString(br.HashValue)
105     Выходит из ближайшего цикла или switch — break;
106   Ветка Name
107     Записывает в s значение br.Name
108     Выходит из ближайшего цикла или switch — break;
109   Ветка RefCount
111     Объявляет — auto refCount = TextureGraphInsight::Instance()->GetSession()->GetCache().GetBlob(_recordID).use_count();
112     Записывает в s значение FString::FromInt(refCount)
114     Выходит из ближайшего цикла или switch — break;
115   Ветка NumMapped
116     Если (br.NumMapped > 0)
117       Записывает в s значение FString::FromInt(br.NumMapped)
118     Выходит из ближайшего цикла или switch — break;
119   Ветка Mapped
120     Если (br.MappedID.IsValid())
121       Записывает в s значение FString::FromInt(br.MappedID.Blob())
122     Выходит из ближайшего цикла или switch — break;
123   Ветка Tiles
124     Если (br.NumTiles())
126       Записывает в s значение (br.Grid().IsUnique() ? "1" : FString::FromInt(br.Grid().Rows()) + " x " + FString::FromInt(br.Grid().Cols()))
128     Выходит из ближайшего цикла или switch — break;
129   Ветка Pixels
130     Если (br.TexWidth || br.TexHeight)
132       Записывает в s значение FString::FromInt(br.TexWidth) + " x " + FString::FromInt(br.TexHeight)
134     Выходит из ближайшего цикла или switch — break;
137 Возвращает FText::FromString(s)
```

<a id="sym-825099"></a>

## STextureGraphInsightResourceViewRow::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 141 · function

```
void STextureGraphInsightResourceViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 141–147

```
143 Записывает в _recordID значение InArgs._Item->_recordID
144 Вызывает SMultiColumnTableRow<FItem >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
146 Вызывает Refresh()
```

<a id="sym-825100"></a>

## STextureGraphInsightResourceViewRow::Refresh

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 149 · function

```
void STextureGraphInsightResourceViewRow::Refresh()
```

AST · строки 149–165

```
151 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBlob(_recordID);
152 Если (br.ReplayCount > 0)
153   Вызывает SetColorAndOpacity(FLinearColor(1, 0, 0))
154 Если (br.MappedID.IsValid())
155   Вызывает SetColorAndOpacity(FLinearColor(0.5, 0.5, 0.5))
156 Если (br.NumMapped > 0)
157   Вызывает SetColorAndOpacity(FLinearColor(0.5, 1.0, 1.0))
159 Вызывает _textBoxes[Main]->SetText(GetTextForColumn(Main))
160 Вызывает _textBoxes[RefCount]->SetText(GetTextForColumn(RefCount))
161 Вызывает _textBoxes[NumMapped]->SetText(GetTextForColumn(NumMapped))
162 Вызывает _textBoxes[Mapped]->SetText(GetTextForColumn(Mapped))
163 Вызывает _textBoxes[Tiles]->SetText(GetTextForColumn(Tiles))
164 Вызывает _textBoxes[Pixels]->SetText(GetTextForColumn(Pixels))
```

<a id="sym-825101"></a>

## STextureGraphInsightResourceViewRow::OnDoubleClickedResultColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 167 · function

```
FReply STextureGraphInsightResourceViewRow::OnDoubleClickedResultColumn(const FGeometry &,const FPointerEvent &)
```

AST · строки 167–174

```
172 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(_recordID)
173 Возвращает FReply::Handled()
```

<a id="sym-825102"></a>

## STextureGraphInsightResourceView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 192 · function

```
void STextureGraphInsightResourceView::Construct(const FArguments & Args)
```

AST · строки 192–225

```
195 Объявляет — TSharedPtr<SHeaderRow> headerRow = SNew(SHeaderRow);
197 Цикл — for (int i = 0; i < STextureGraphInsightResourceViewRow::NUM_COLUMNS; i++)
199   Вызывает headerRow->AddColumn( SHeaderRow::Column(STextureGraphInsightResourceViewRow::s_columnNames[i].first) .DefaultLabel(FText::FromString(STextureGraphInsightResourceViewRow::s_columnNames[i].first.ToString())) .FillWidth(STextureGraphInsightResourceViewRow::s_columnNames[i].second) )
206 Операция — ChildSlot [ SAssignNew(_tableView, SItemTableView) //.ListItemsSource(&_rootItems) .TreeItemsSource(&_rootItems) .OnGenerateRow(this, &STextureGraphInsightResourceView::OnGenerateRowForView) .OnGetChildren(this, &STextureGraphInsightResourceView::OnGetChildrenForView) .OnMouseButtonDoubleClick(this, &STextureGraphInsightResourceView::OnDoubleClickItemForView) .OnMouseButtonClick(this, &STextureGraphInsightResourceView::OnClickItemForView) .HeaderRow(headerRow) ]
220 Объявляет — auto sr = StaticCastSharedRef<STextureGraphInsightResourceView>(this->AsShared());
221 Вызывает TextureGraphInsight::Instance()->GetSession()->OnBlobAdded().AddSP(sr, &STextureGraphInsightResourceView::OnBlobNew)
222 Вызывает TextureGraphInsight::Instance()->GetSession()->OnBlobMapped().AddSP(sr, &STextureGraphInsightResourceView::OnBlobMapped)
223 Вызывает TextureGraphInsight::Instance()->GetSession()->OnEngineReset().AddSP(sr, &STextureGraphInsightResourceView::OnEngineReset)
```

<a id="sym-825103"></a>

## STextureGraphInsightResourceView::OnGenerateRowForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 227 · function

```
TSharedRef<ITableRow> STextureGraphInsightResourceView::OnGenerateRowForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 227–230

```
229 Возвращает SAssignNew(item->_widget, STextureGraphInsightResourceViewRow, OwnerTable).Item(item)
```

<a id="sym-825104"></a>

## STextureGraphInsightResourceView::OnClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 232 · function

```
void STextureGraphInsightResourceView::OnClickItemForView(FItem item)
```

AST · строки 232–237

```
235 Объявляет — auto record = item->_recordID;
236 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(record)
```

<a id="sym-825105"></a>

## STextureGraphInsightResourceView::OnDoubleClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 238 · function

```
void STextureGraphInsightResourceView::OnDoubleClickItemForView(FItem item)
```

AST · строки 238–243

```
241 Объявляет — auto record = item->_recordID;
242 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(record)
```

<a id="sym-825106"></a>

## STextureGraphInsightResourceView::OnBlobNew

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 245 · function

```
void STextureGraphInsightResourceView::OnBlobNew(const RecordIDArray & rids)
```

AST · строки 245–267

```
247 Перебор — for (auto& rid : rids)
249   Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBlob(rid);
251   Если (br.SourceID.IsJob() || !br.SourceID.IsValid())
253     Объявляет — FItem item = MakeShareable(new FItemData(rid));
254     Вызывает _rootItems.Add(item)
256     Если (br.IsTiled())
258       Цикл — for (int i = 0; i < br.NumUniqueBlobs(); ++i)
260         Вызывает item->_children.Add(MakeShareable(new FItemData(br.GetUniqueBlob(i))))
266 Вызывает _tableView->RequestListRefresh()
```

<a id="sym-825107"></a>

## operator ==

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 270 · function

```
bool operator ==(const STextureGraphInsightResourceView::FItem & a,const RecordID & i)
```

Результат определяет оператор == для левого операнда a->_recordID.id и правого операнда i.id.

AST · строки 270–273

```
272 Возвращает a->_recordID.id == i.id
```

<a id="sym-825108"></a>

## STextureGraphInsightResourceView::OnBlobMapped

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 275 · function

```
void STextureGraphInsightResourceView::OnBlobMapped(const RecordIDArray & rids)
```

Передаёт управление RefreshRootItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает RefreshRootItems()
```

<a id="sym-825109"></a>

## STextureGraphInsightResourceView::RefreshRootItems

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 281 · function

```
void STextureGraphInsightResourceView::RefreshRootItems()
```

AST · строки 281–298

```
283 Перебор — for (auto& i : _rootItems)
285   Если (i->_widget)
287     Вызывает i->_widget->Refresh()
289     Перебор — for (auto& c : i->_children)
291       Если (c->_widget)
293         Вызывает c->_widget->Refresh()
```

<a id="sym-825110"></a>

## STextureGraphInsightResourceView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightResourceView.cpp, строка 300 · function

```
void STextureGraphInsightResourceView::OnEngineReset(int id)
```

AST · строки 300–304

```
302 Вызывает _rootItems.Empty()
303 Вызывает _tableView->RequestListRefresh()
```

<a id="sym-825111"></a>

## STextureGraphInsightBatchJobViewRow::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 18 · function

```
STextureGraphInsightBatchJobViewRow::SLATE_BEGIN_ARGS(STextureGraphInsightBatchJobViewRow)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-825112"></a>

## STextureGraphInsightBatchJobViewRow::NameToColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 37 · function

```
Column STextureGraphInsightBatchJobViewRow::NameToColumn(const FName & name)
```

AST · строки 37–44

```
38 Цикл — for (int i = 0; i < NUM_COLUMNS; ++i)
40   Если (name == std::get<0>(s_columnNames[i]))
41     Возвращает Column(i)
43 Возвращает NUM_COLUMNS
```

<a id="sym-825113"></a>

## STextureGraphInsightBatchJobViewRow::GetColorForBatchState

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 46 · function

```
FLinearColor STextureGraphInsightBatchJobViewRow::GetColorForBatchState(const BatchRecord & br)
```

AST · строки 46–65

```
48 Объявляет — auto color = FLinearColor(1, 0, 0);
49 Если (br.bIsDone || br.bIsJobsDone)
51   Если (br.bIsJobsDone)
53     Записывает в color значение FLinearColor(1, 1, 1)
55   Иначе
57     Записывает в color значение FLinearColor(1, 0.5, 0)
61 Если (br.bIsNoCache)
62   Обновляет color операцией *= с 0.6f
64 Возвращает color
```

<a id="sym-825114"></a>

## STextureGraphInsightBatchJobViewRow::GetColorForJobState

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 67 · function

```
FLinearColor STextureGraphInsightBatchJobViewRow::GetColorForJobState(bool isDone,bool isNoOp,bool isMainPhase)
```

AST · строки 67–81

```
69 Если (!isMainPhase)
71   Возвращает FLinearColor(0.5f, 0.5f, 0.8f)
73 Иначе
73   Если (isNoOp)
75     Возвращает FLinearColor(0.5f, 0.8f, 0.5f)
77   Иначе
79     Возвращает FLinearColor(1, 1, 1)
```

<a id="sym-825115"></a>

## STextureGraphInsightBatchJobViewRow::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 83 · function

```
void STextureGraphInsightBatchJobViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 83–101

```
85 Записывает в _recordID значение InArgs._Item->_recordID
86 Записывает в _isMainPhase значение InArgs._Item->_isMainPhase
88 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(_recordID);
89 Если (_recordID.IsBatch())
91   Записывает в _accentColor значение GetColorForBatchState(br)
94 Если (_recordID.IsJob())
96   Объявляет — const auto& jr = br.GetJob(_recordID);
97   Записывает в _accentColor значение GetColorForJobState(jr.bIsDone, jr.IsNoOp(), jr.IsMainPhase())
100 Вызывает SMultiColumnTableRow<FItem >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-825116"></a>

## STextureGraphInsightBatchJobViewRow::GenerateWidgetForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 103 · function

```
TSharedRef<SWidget> STextureGraphInsightBatchJobViewRow::GenerateWidgetForColumn(const FName & columnName)
```

AST · строки 103–285

```
105 Объявляет — static FSlateBrush* s_timelineBrush = new FSlateColorBrush(FColor(125, 125, 255));
106 Объявляет — static FSlateBrush* s_timelineBrush2 = new FSlateColorBrush(FColor(125, 255, 125));
107 Если (_recordID.IsValid())
110   Объявляет — Column column = NameToColumn(columnName);
111   Если (column == Main)
113     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) .ColorAndOpacity(_accentColor) ]
132   Иначе
132     Если (column == Timeline)
135       Объявляет — auto& sr = TextureGraphInsight::Instance()->GetSession()->GetRecord();
136       Объявляет — const auto& br = sr.GetBatch(_recordID);
137       Объявляет — const auto& jr = br.GetJob(_recordID);
139       Если (_recordID.IsJob())
141         Объявляет — auto positionPre = FVector2D((jr.GetBeginTimeMS() - br.BeginTimeMS) / br.ScopeTime_ms(), 0.7);
142         Объявляет — auto sizePre = FVector2D(jr.GetPreRunTimeMS() / br.ScopeTime_ms(), 0.2);
144         Объявляет — auto position = FVector2D((jr.GetBeginRunTimeMS() - br.BeginTimeMS) / br.ScopeTime_ms(), 0.1);
145         Объявляет — auto sizeRun = FVector2D(jr.GetRunTimeMS() / br.ScopeTime_ms(), 0.7);
147         Возвращает SNew(SVerticalBox) // First row // Display time top, justified aright at the end of the runtime +SVerticalBox::Slot() .FillHeight(sizeRun.Y) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(position.X) + SHorizontalBox::Slot() .FillWidth(1 - position.X) .Padding(FMargin(2.0f, 0.0f)) .VAlign(EVerticalAlignment::VAlign_Top) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) //.Justification(ETextJustify::Right) .Justification(ETextJustify::Left) .ColorAndOpacity(_accentColor) ] ] // Second row // Display rectangle for pretime, then for runtime +SVerticalBox::Slot() .FillHeight(sizePre.Y) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(positionPre.X) + SHorizontalBox::Slot() .FillWidth(sizePre.X) [ SNew(SBorder) .BorderImage(s_timelineBrush2) ] + SHorizontalBox::Slot() .FillWidth(sizeRun.X) [ SNew(SBorder) .BorderImage(s_timelineBrush) ] + SHorizontalBox::Slot() .FillWidth(1.0 - position.X - sizeRun.X) ] + SVerticalBox::Slot() .FillHeight(1.0 - sizeRun.Y - sizePre.Y)
206       Иначе
207         Объявляет — auto sizeX = 0.5;
208         Объявляет — auto sizeY = 0.1;
209         Объявляет — auto positionY = 0.45;
211         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(sizeX) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(positionY) + SVerticalBox::Slot() .FillHeight(sizeY) [ SNew(SBorder) .BorderImage(s_timelineBrush) ] + SVerticalBox::Slot() .FillHeight(1.0 - positionY - sizeY) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0) .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(HAlign_Center) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(Timeline)) .ColorAndOpacity(_accentColor) ] + SHorizontalBox::Slot() .FillWidth(0.5) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(positionY) + SVerticalBox::Slot() .FillHeight(sizeY) [ SNew(SBorder) .BorderImage(s_timelineBrush) ] + SVerticalBox::Slot() .FillHeight(1.0 - positionY - sizeY) ]
254     Иначе
254       Если (column == Name && _recordID.IsBatch())
256         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0) .FillWidth(1) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) .Justification(ETextJustify::Left) .ColorAndOpacity(_accentColor) .OnDoubleClicked(this, &STextureGraphInsightBatchJobViewRow::OnDoubleClickedResultColumn) ]
268       Иначе
270         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0) .FillWidth(1) [ SAssignNew(_textBoxes[column], STextBlock) .Text(GetTextForColumn(column)) .Justification(std::get<2>(STextureGraphInsightBatchJobViewRow::s_columnNames[column])) .ColorAndOpacity(_accentColor) .OnDoubleClicked(this, &STextureGraphInsightBatchJobViewRow::OnDoubleClickedResultColumn) ]
284 Возвращает SNullWidget::NullWidget
```

<a id="sym-825117"></a>

## STextureGraphInsightBatchJobViewRow::GetTextForColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 287 · function

```
FText STextureGraphInsightBatchJobViewRow::GetTextForColumn(Column column) const
```

AST · строки 287–383

```
289 Объявляет — auto& sr = TextureGraphInsight::Instance()->GetSession()->GetRecord();
290 Объявляет — const auto& br = sr.GetBatch(_recordID);
291 Объявляет — const auto& jr = br.GetJob(_recordID);
292 Объявляет — const auto& mr = sr.GetMix(br.MixID);
294 Объявляет — FString s;
295 Выбор ветви — switch (column)
297   Ветка Main
298     Если (_recordID.IsBatch())
300       Записывает в s значение (_isMainPhase ? "Batch " : "     Sub batch ") + FString::FromInt(br.BatchID)
301       Если (br.bIsNoCache)
302         Обновляет s операцией += с " - NO CACHE"
303       Если (br.bIsFromIdle)
304         Обновляет s операцией += с " - IDLE"
305       Если (br.ReplayCount > 0)
306         Обновляет s операцией += с " ...#" + FString::FromInt(br.ReplayCount)
308     Иначе
310       Записывает в s значение "Job " + FString::FromInt(jr.JobIdx)
311       Если (jr.PhaseIdx)
312         Обновляет s операцией += с " : " + FString::FromInt(jr.PhaseIdx)
313       Если (br.ReplayCount > 0)
314         Обновляет s операцией += с " ...#" + FString::FromInt(br.ReplayCount)
316     Выходит из ближайшего цикла или switch — break;
317   Ветка Name
318     Если (_recordID.IsBatch())
320       Записывает в s значение mr.Name
321       Если (br.Action.Len())
322         Обновляет s операцией += с " - " + br.Action
324     Иначе
326       Записывает в s значение jr.TransformName
328     Выходит из ближайшего цикла или switch — break;
329   Ветка Hash
330     Если (_recordID.IsBatch())
332     Иначе
334       Записывает в s значение HashToFString(jr.JobHash)
336     Выходит из ближайшего цикла или switch — break;
337   Ветка Tiles
338     Если (_recordID.IsBatch())
340       Записывает в s значение FString::Printf(TEXT("%8d"), br.NumInvalidatedTiles) + " / " + FString::FromInt(br.NumTiles)
342     Иначе
344       Если (jr.GetNumTiles())
345         Записывает в s значение FString::Printf(TEXT("%8d"), jr.GetNumInvalidated()) + " / " + (jr.GetGrid().IsUnique() ? "1" : FString::FromInt(jr.GetGrid().Rows()) + " x " + FString::FromInt(jr.GetGrid().Cols()))
347     Выходит из ближайшего цикла или switch — break;
348   Ветка Pixels
349     Если (_recordID.IsBatch())
352     Иначе
354       Если (jr.TexWidth || jr.TexHeight)
355         Записывает в s значение FString::FromInt(jr.TexWidth) + " x " + FString::FromInt(jr.TexHeight)
357     Выходит из ближайшего цикла или switch — break;
358   Ветка Fillrate
359     Если (_recordID.IsBatch())
362     Иначе
364       Если (jr.TexWidth || jr.TexHeight)
365         Записывает в s значение FString::FromInt(jr.GetFillRate() * 0.000001)
367     Выходит из ближайшего цикла или switch — break;
368   Ветка Timeline
369     Если (_recordID.IsBatch())
372       Записывает в s значение FString::Printf(TEXT("%.1f"), br.ScopeTime_ms())
374     Иначе
377       Записывает в s значение FString::Printf(TEXT("%.1f"), jr.GetRunTimeMS())
379     Выходит из ближайшего цикла или switch — break;
382 Возвращает FText::FromString(s)
```

<a id="sym-825118"></a>

## STextureGraphInsightBatchJobViewRow::OnUpdate

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 385 · function

```
void STextureGraphInsightBatchJobViewRow::OnUpdate()
```

AST · строки 385–400

```
387 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(_recordID);
388 Вызывает SetColorAndOpacity(GetColorForBatchState(br))
390 Если (_textBoxes[Main])
392   Вызывает _textBoxes[Main]->SetText(GetTextForColumn(Main))
393   Если (_recordID.IsBatch())
394     Вызывает _textBoxes[Name]->SetText(GetTextForColumn(Name))
395   Вызывает _textBoxes[Tiles]->SetText(GetTextForColumn(Tiles))
396   Вызывает _textBoxes[Pixels]->SetText(GetTextForColumn(Pixels))
397   Вызывает _textBoxes[Fillrate]->SetText(GetTextForColumn(Fillrate))
398   Вызывает _textBoxes[Timeline]->SetText(GetTextForColumn(Timeline))
```

<a id="sym-825119"></a>

## STextureGraphInsightBatchJobViewRow::OnDoubleClickedResultColumn

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 402 · function

```
FReply STextureGraphInsightBatchJobViewRow::OnDoubleClickedResultColumn(const FGeometry &,const FPointerEvent &)
```

AST · строки 402–409

```
407 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(_recordID)
408 Возвращает FReply::Handled()
```

<a id="sym-825120"></a>

## STextureGraphInsightBatchJobView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 428 · function

```
void STextureGraphInsightBatchJobView::Construct(const FArguments & Args)
```

AST · строки 428–464

```
430 Записывает в _inspectOnSimpleClick значение Args._inspectOnSimpleClick
432 Объявляет — TSharedPtr<SHeaderRow> headerRow = SNew(SHeaderRow);
434 Цикл — for (int i = 0; i < STextureGraphInsightBatchJobViewRow::NUM_COLUMNS; i++)
436   Вызывает headerRow->AddColumn( SHeaderRow::Column(std::get<0>(STextureGraphInsightBatchJobViewRow::s_columnNames[i])) .DefaultLabel(FText::FromString(std::get<0>(STextureGraphInsightBatchJobViewRow::s_columnNames[i]).ToString())) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .HAlignCell(EHorizontalAlignment::HAlign_Fill) .FillWidth(std::get<1>(STextureGraphInsightBatchJobViewRow::s_columnNames[i])) )
445 Операция — ChildSlot [ SAssignNew(_treeView, SItemTreeView) .TreeItemsSource(&_rootItems) .OnGenerateRow(this, &STextureGraphInsightBatchJobView::OnGenerateRowForTree) .OnGetChildren(this, &STextureGraphInsightBatchJobView::OnGetChildrenForView) .OnMouseButtonDoubleClick(this, &STextureGraphInsightBatchJobView::OnDoubleClickItemForTree) .OnMouseButtonClick(this, &STextureGraphInsightBatchJobView::OnClickItemForTree) .OnContextMenuOpening(this, &STextureGraphInsightBatchJobView::OnContextMenuOpeningForTree) .HeaderRow(headerRow) ]
458 Вызывает OnBatchNew(Args._recordID)
460 Если (Args._recordID.IsBatch())
462   Вызывает _treeView->SetItemExpansion(_rootItems[0], true)
```

<a id="sym-825121"></a>

## STextureGraphInsightBatchJobView::OnGenerateRowForTree

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 466 · function

```
TSharedRef<ITableRow> STextureGraphInsightBatchJobView::OnGenerateRowForTree(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 466–469

```
468 Возвращает SAssignNew(item->_widget, STextureGraphInsightBatchJobViewRow, OwnerTable).Item(item)
```

<a id="sym-825122"></a>

## STextureGraphInsightBatchJobView::OnClickItemForTree

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 471 · function

```
void STextureGraphInsightBatchJobView::OnClickItemForTree(FItem item)
```

AST · строки 471–477

```
474 Объявляет — auto record = item->_recordID;
475 Если (_inspectOnSimpleClick)
476   Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(record)
```

<a id="sym-825123"></a>

## STextureGraphInsightBatchJobView::OnDoubleClickItemForTree

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 478 · function

```
void STextureGraphInsightBatchJobView::OnDoubleClickItemForTree(FItem item)
```

AST · строки 478–483

```
481 Объявляет — auto record = item->_recordID;
482 Вызывает TextureGraphInsight::Instance()->GetSession()->SendToInspector(record)
```

<a id="sym-825124"></a>

## STextureGraphInsightBatchJobView::OnContextMenuOpeningForTree

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 485 · function

```
TSharedPtr<SWidget> STextureGraphInsightBatchJobView::OnContextMenuOpeningForTree()
```

AST · строки 485–502

```
488 Объявляет — auto selection = _treeView->GetSelectedItems();
489 Если (selection.Num())
491   Если (selection[0]->_recordID.IsBatch())
493     Возвращает OnContextMenuBatch(selection[0])
495   Если (selection[0]->_recordID.IsJob())
497     Возвращает OnContextMenuJob(selection[0])
501 Возвращает nullptr
```

<a id="sym-825125"></a>

## STextureGraphInsightBatchJobView::OnContextMenuBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 503 · function

```
TSharedPtr<SWidget> STextureGraphInsightBatchJobView::OnContextMenuBatch(FItem batchItem)
```

AST · строки 503–525

```
505 Объявляет — const bool closeAfterSelection = true;
506 Объявляет — FMenuBuilder menuBuilder(closeAfterSelection, NULL);
509 Вызывает menuBuilder.BeginSection("BatchContextMenu")
511 Вызывает menuBuilder.AddWidget(SNew(STextBlock).Text(FText::FromString("Batch " + FString::FromInt(batchItem->_recordID.Batch()) + " ...")), FText(), true)
514 Объявляет — FUIAction action = FUIAction(FExecuteAction::CreateRaw(this, &STextureGraphInsightBatchJobView::OnReplayBatch, batchItem->_recordID, false));
515 Вызывает menuBuilder.AddMenuEntry(FText::FromString(FString(TEXT("Replay Batch"))), FText(), FSlateIcon(), action)
518 Объявляет — FUIAction action = FUIAction(FExecuteAction::CreateRaw(this, &STextureGraphInsightBatchJobView::OnReplayBatch, batchItem->_recordID, true));
519 Вызывает menuBuilder.AddMenuEntry(FText::FromString(FString(TEXT("Replay Batch & Capture RenderDoc"))), FText(), FSlateIcon(), action)
522 Вызывает menuBuilder.EndSection()
524 Возвращает menuBuilder.MakeWidget()
```

<a id="sym-825126"></a>

## STextureGraphInsightBatchJobView::OnContextMenuJob

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 528 · function

```
TSharedPtr<SWidget> STextureGraphInsightBatchJobView::OnContextMenuJob(FItem jobItem)
```

AST · строки 528–550

```
530 Объявляет — const bool closeAfterSelection = true;
531 Объявляет — FMenuBuilder menuBuilder(closeAfterSelection, NULL);
534 Вызывает menuBuilder.BeginSection("JobContextMenu")
536 Вызывает menuBuilder.AddWidget(SNew(STextBlock).Text(FText::FromString("Batch " + FString::FromInt(jobItem->_recordID.Batch()) + " - Job " + FString::FromInt(jobItem->_recordID.Job()) + " ...")), FText(), true)
539 Объявляет — FUIAction action = FUIAction(FExecuteAction::CreateRaw(this, &STextureGraphInsightBatchJobView::OnReplayJob, jobItem->_recordID, false));
540 Вызывает menuBuilder.AddMenuEntry(FText::FromString(FString(TEXT("Replay Job"))), FText(), FSlateIcon(), action)
543 Объявляет — FUIAction action = FUIAction(FExecuteAction::CreateRaw(this, &STextureGraphInsightBatchJobView::OnReplayJob, jobItem->_recordID, true));
544 Вызывает menuBuilder.AddMenuEntry(FText::FromString(FString(TEXT("Replay Job & Capture RenderDoc"))), FText(), FSlateIcon(), action)
547 Вызывает menuBuilder.EndSection()
549 Возвращает menuBuilder.MakeWidget()
```

<a id="sym-825127"></a>

## STextureGraphInsightBatchJobView::OnReplayBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 553 · function

```
void STextureGraphInsightBatchJobView::OnReplayBatch(RecordID batchId,bool captureRenderDoc)
```

AST · строки 553–561

```
555 Если (!batchId.IsBatch())
556   Завершает вызов без значения
559 Объявляет — bool result = TextureGraphInsight::Instance()->GetSession()->ReplayBatch(batchId, captureRenderDoc);
```

<a id="sym-825128"></a>

## STextureGraphInsightBatchJobView::OnReplayJob

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 563 · function

```
void STextureGraphInsightBatchJobView::OnReplayJob(RecordID jobId,bool captureRenderDoc)
```

AST · строки 563–571

```
565 Если (!jobId.IsJob())
566   Завершает вызов без значения
569 Объявляет — bool result = TextureGraphInsight::Instance()->GetSession()->ReplayJob(jobId, captureRenderDoc);
```

<a id="sym-825129"></a>

## STextureGraphInsightBatchJobView::OnBatchNew

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 573 · function

```
void STextureGraphInsightBatchJobView::OnBatchNew(RecordID batchRecordID)
```

AST · строки 573–605

```
577 Объявляет — const auto& br = TextureGraphInsight::Instance()->GetSession()->GetRecord().GetBatch(batchRecordID);
579 Объявляет — FItem batchItem = MakeShareable(new FItemData(batchRecordID));
582 Объявляет — FItem batchItemSubs = MakeShareable(new FItemData(batchRecordID, false));
584 Объявляет — uint32_t jobIdx = 0;
585 Перебор — for (const auto& j : br.Jobs)
587   Если (j.IsMainPhase())
589     Вызывает batchItem->_children.Add(MakeShareable(new FItemData(RecordID::fromBatchJob(batchRecordID.Batch(), jobIdx))))
591   Иначе
593     Вызывает batchItemSubs->_children.Add(MakeShareable(new FItemData(RecordID::fromBatchJob(batchRecordID.Batch(), jobIdx), false)))
596   Операция — jobIdx++
599 Вызывает batchItem->_children.Add(batchItemSubs)
601 Вызывает _rootItems.Add(batchItem)
603 Вызывает _treeView->RequestTreeRefresh()
```

<a id="sym-825130"></a>

## STextureGraphInsightBatchJobView::OnBatchUpdate

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 607 · function

```
void STextureGraphInsightBatchJobView::OnBatchUpdate(RecordID batchRecordID)
```

AST · строки 607–620

```
609 Объявляет — const auto& bri = _rootItems[batchRecordID.Batch()];
610 Если (bri->_widget)
611   Вызывает bri->_widget->OnUpdate()
613 Перебор — for (const auto& j : bri->_children)
615   Если (j->_widget)
616     Вызывает j->_widget->OnUpdate()
```

<a id="sym-825131"></a>

## STextureGraphInsightBatchJobView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 622 · function

```
void STextureGraphInsightBatchJobView::OnEngineReset(int32 id)
```

AST · строки 622–626

```
624 Вызывает _rootItems.Empty()
625 Вызывает _treeView->RequestTreeRefresh()
```

<a id="sym-825132"></a>

## STextureGraphInsightSessionView::Construct

Plugins/TextureGraph/Source/TextureGraphInsight/Private/View/STextureGraphInsightSessionView.cpp, строка 634 · function

```
void STextureGraphInsightSessionView::Construct(const FArguments & Args)
```

AST · строки 634–650

```
636 Операция — ChildSlot [ SAssignNew(_batchJobView, STextureGraphInsightBatchJobView) .inspectOnSimpleClick(true) ]
644 Объявляет — auto sr = StaticCastSharedRef<STextureGraphInsightBatchJobView>(this->_batchJobView->AsShared());
646 Вызывает TextureGraphInsight::Instance()->GetSession()->OnBatchAdded().AddSP(sr, &STextureGraphInsightBatchJobView::OnBatchNew)
647 Вызывает TextureGraphInsight::Instance()->GetSession()->OnBatchDone().AddSP(sr, &STextureGraphInsightBatchJobView::OnBatchUpdate)
648 Вызывает TextureGraphInsight::Instance()->GetSession()->OnBatchJobsDone().AddSP(sr, &STextureGraphInsightBatchJobView::OnBatchUpdate)
649 Вызывает TextureGraphInsight::Instance()->GetSession()->OnEngineReset().AddSP(sr, &STextureGraphInsightBatchJobView::OnEngineReset)
```

<a id="sym-825133"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureGraphInsightObserver,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-825134"></a>

## TextureGraphInsightDeviceObserver::DeviceBuffersUpdated

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 23 · prototype

```
UE_API void TextureGraphInsightDeviceObserver::DeviceBuffersUpdated(HashNDescArray && AddedBuffers,HashArray && RemovedBuffers)
```

[Разбор связанной реализации](symbols-0825.md#sym-824922)

Комментарий исходника

```
Protected interface of emitters called by the device to notify the observers
```

<a id="sym-825135"></a>

## TextureGraphInsightDeviceObserver::TextureGraphInsightDeviceObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 25 · prototype

```
UE_API TextureGraphInsightDeviceObserver::TextureGraphInsightDeviceObserver()
```

[Разбор связанной реализации](symbols-0825.md#sym-824919)

<a id="sym-825136"></a>

## TextureGraphInsightDeviceObserver::TextureGraphInsightDeviceObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 26 · prototype

```
UE_API TextureGraphInsightDeviceObserver::TextureGraphInsightDeviceObserver(DeviceType)
```

[Разбор связанной реализации](symbols-0825.md#sym-824920)

<a id="sym-825137"></a>

## TextureGraphInsightDeviceObserver::~TextureGraphInsightDeviceObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 27 · prototype

```
UE_API TextureGraphInsightDeviceObserver::~TextureGraphInsightDeviceObserver()
```

[Разбор связанной реализации](symbols-0825.md#sym-824921)

<a id="sym-825138"></a>

## TextureGraphInsightBlobberObserver::BlobberUpdated

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 36 · prototype

```
UE_API void TextureGraphInsightBlobberObserver::BlobberUpdated(HashArray && AddedHashes,HashArray && RemappedHashes)
```

[Разбор связанной реализации](symbols-0825.md#sym-824925)

Комментарий исходника

```
Protected interface of emitters called by the device to notify the observers
```

<a id="sym-825139"></a>

## TextureGraphInsightBlobberObserver::TextureGraphInsightBlobberObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 39 · prototype

```
UE_API TextureGraphInsightBlobberObserver::TextureGraphInsightBlobberObserver()
```

[Разбор связанной реализации](symbols-0825.md#sym-824923)

<a id="sym-825140"></a>

## TextureGraphInsightBlobberObserver::~TextureGraphInsightBlobberObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 40 · prototype

```
UE_API TextureGraphInsightBlobberObserver::~TextureGraphInsightBlobberObserver()
```

[Разбор связанной реализации](symbols-0825.md#sym-824924)

<a id="sym-825141"></a>

## TextureGraphInsightSchedulerObserver::Start

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 49 · prototype

```
UE_API void TextureGraphInsightSchedulerObserver::Start()
```

[Разбор связанной реализации](symbols-0825.md#sym-824928)

Комментарий исходника

```
Protected interface of emitters called by the scheduler to notify the observers
```

<a id="sym-825142"></a>

## TextureGraphInsightSchedulerObserver::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 50 · prototype

```
UE_API void TextureGraphInsightSchedulerObserver::UpdateIdle()
```

[Разбор связанной реализации](symbols-0825.md#sym-824929)

<a id="sym-825143"></a>

## TextureGraphInsightSchedulerObserver::Stop

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 51 · prototype

```
UE_API void TextureGraphInsightSchedulerObserver::Stop()
```

[Разбор связанной реализации](symbols-0825.md#sym-824930)

<a id="sym-825144"></a>

## TextureGraphInsightSchedulerObserver::BatchAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 52 · prototype

```
UE_API void TextureGraphInsightSchedulerObserver::BatchAdded(JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0825.md#sym-824931)

<a id="sym-825145"></a>

## TextureGraphInsightSchedulerObserver::BatchDone

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 53 · prototype

```
UE_API void TextureGraphInsightSchedulerObserver::BatchDone(JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0825.md#sym-824932)

<a id="sym-825146"></a>

## TextureGraphInsightSchedulerObserver::BatchJobsDone

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 54 · prototype

```
UE_API void TextureGraphInsightSchedulerObserver::BatchJobsDone(JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0825.md#sym-824933)

<a id="sym-825147"></a>

## TextureGraphInsightSchedulerObserver::TextureGraphInsightSchedulerObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 58 · prototype

```
UE_API TextureGraphInsightSchedulerObserver::TextureGraphInsightSchedulerObserver()
```

[Разбор связанной реализации](symbols-0825.md#sym-824926)

<a id="sym-825148"></a>

## TextureGraphInsightSchedulerObserver::~TextureGraphInsightSchedulerObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 59 · prototype

```
UE_API TextureGraphInsightSchedulerObserver::~TextureGraphInsightSchedulerObserver()
```

[Разбор связанной реализации](symbols-0825.md#sym-824927)

<a id="sym-825149"></a>

## TextureGraphInsightEngineObserver::Created

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 71 · prototype

```
UE_API void TextureGraphInsightEngineObserver::Created()
```

[Разбор связанной реализации](symbols-0825.md#sym-824936)

Комментарий исходника

```
Protected interface of emitters called by the engine to notify the observers
```

<a id="sym-825150"></a>

## TextureGraphInsightEngineObserver::Destroyed

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 72 · prototype

```
UE_API void TextureGraphInsightEngineObserver::Destroyed()
```

[Разбор связанной реализации](symbols-0825.md#sym-824937)

<a id="sym-825151"></a>

## TextureGraphInsightEngineObserver::TextureGraphInsightEngineObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 75 · prototype

```
UE_API TextureGraphInsightEngineObserver::TextureGraphInsightEngineObserver()
```

[Разбор связанной реализации](symbols-0825.md#sym-824934)

<a id="sym-825152"></a>

## TextureGraphInsightEngineObserver::~TextureGraphInsightEngineObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightObserver.h, строка 76 · prototype

```
UE_API TextureGraphInsightEngineObserver::~TextureGraphInsightEngineObserver()
```

[Разбор связанной реализации](symbols-0825.md#sym-824935)

<a id="sym-825153"></a>

## T_TiledGrid::T_TiledGrid

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 24 · function

```
T_TiledGrid::T_TiledGrid()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-825154"></a>

## T_TiledGrid::T_TiledGrid

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 25 · function

```
T_TiledGrid::T_TiledGrid(Size size)
```

AST · строки 25–25

```
25 Инициализирует — : T_TiledGrid(size, size)
25 Пустое тело функции.
```

<a id="sym-825155"></a>

## T_TiledGrid::T_TiledGrid

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 26 · function

```
T_TiledGrid::T_TiledGrid(Size rows,Size cols)
```

AST · строки 26–26

```
26 Инициализирует — : _rows(rows), _cols(cols)
26 Пустое тело функции.
```

<a id="sym-825156"></a>

## T_TiledGrid::operator ()

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 28 · function

```
Index T_TiledGrid::operator ()(Size tx,Size ty) const
```

AST · строки 28–28

```
28 Вызывает check(IsValidTile(tx, ty))
28 Возвращает tx * _cols + ty
```

<a id="sym-825157"></a>

## T_TiledGrid::Rows

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 29 · function

```
Size T_TiledGrid::Rows() const
```

AST · строки 29–29

```
29 Возвращает _rows
```

<a id="sym-825158"></a>

## T_TiledGrid::Cols

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 30 · function

```
Size T_TiledGrid::Cols() const
```

AST · строки 30–30

```
30 Возвращает _cols
```

<a id="sym-825159"></a>

## T_TiledGrid::NumTiles

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 31 · function

```
Index T_TiledGrid::NumTiles() const
```

AST · строки 31–31

```
31 Возвращает _rows * _cols
```

<a id="sym-825160"></a>

## T_TiledGrid::IsEmpty

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 32 · function

```
bool T_TiledGrid::IsEmpty() const
```

AST · строки 32–32

```
32 Возвращает (_rows < 1 || _cols < 1)
```

<a id="sym-825161"></a>

## T_TiledGrid::IsUnique

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 33 · function

```
bool T_TiledGrid::IsUnique() const
```

AST · строки 33–33

```
33 Возвращает ( _rows * _cols == 1)
```

<a id="sym-825162"></a>

## T_TiledGrid::IsTiled

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 34 · function

```
bool T_TiledGrid::IsTiled() const
```

AST · строки 34–34

```
34 Возвращает (_rows * _cols > 0)
```

<a id="sym-825163"></a>

## T_TiledGrid::IsValidTile

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 36 · function

```
bool T_TiledGrid::IsValidTile(Size tx,Size ty) const
```

AST · строки 36–36

```
36 Возвращает (tx < _rows && ty < _cols)
```

<a id="sym-825164"></a>

## T_TiledGrid::ForEach

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 39 · function

```
void T_TiledGrid::ForEach(Functor functor) const
```

AST · строки 39–48

```
41 Цикл — for (Size tx = 0; tx < _rows; ++tx)
43   Цикл — for (Size ty = 0; ty < _cols; ++ty)
45     Вызывает functor(tx, ty)
```

<a id="sym-825165"></a>

## T_Tiled::T_Tiled

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 63 · function

```
T_Tiled::T_Tiled()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-825166"></a>

## T_Tiled::T_Tiled

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 64 · function

```
T_Tiled::T_Tiled(Size size)
```

AST · строки 64–64

```
64 Инициализирует — : T_Tiled(size, size)
64 Пустое тело функции.
```

<a id="sym-825167"></a>

## T_Tiled::T_Tiled

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 65 · function

```
T_Tiled::T_Tiled(Size rows,Size cols)
```

AST · строки 65–65

```
65 Инициализирует — : _grid(rows, cols)
65 Вызывает _tiles.resize(_grid.NumTiles())
```

<a id="sym-825168"></a>

## T_Tiled::Resize

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 67 · function

```
void T_Tiled::Resize(Size size)
```

Передаёт управление Resize с аргументами size, size. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает Resize(size, size)
```

<a id="sym-825169"></a>

## T_Tiled::Resize

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 68 · function

```
void T_Tiled::Resize(Size rows,Size cols)
```

AST · строки 68–68

```
68 Записывает в _grid значение TiledGrid(rows, cols)
68 Вызывает _tiles.resize(_grid.NumTiles())
```

<a id="sym-825170"></a>

## T_Tiled::Resize

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 69 · function

```
void T_Tiled::Resize(TiledGrid grid)
```

AST · строки 69–69

```
69 Записывает в _grid значение grid
69 Вызывает _tiles.resize(_grid.NumTiles())
```

<a id="sym-825171"></a>

## T_Tiled::Fill

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 70 · function

```
void T_Tiled::Fill(const Type & value)
```

AST · строки 70–70

```
70 Перебор — for (auto& v : _tiles)
70   Записывает в v значение value
```

<a id="sym-825172"></a>

## T_Tiled::operator ()

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 72 · function

```
const Type & T_Tiled::operator ()(Size tx,Size ty) const
```

Границы Ctags · строки 72–72

```
72 Возвращает _tiles[_grid(tx, ty)]
```

<a id="sym-825173"></a>

## T_Tiled::operator ()

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 73 · function

```
Type & T_Tiled::operator ()(Size tx,Size ty)
```

Границы Ctags · строки 73–73

```
73 Возвращает _tiles[_grid(tx, ty)]
```

<a id="sym-825174"></a>

## T_Tiled::Grid

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 74 · function

```
const TiledGrid & T_Tiled::Grid() const
```

Границы Ctags · строки 74–74

```
74 Возвращает _grid
```

<a id="sym-825175"></a>

## T_Tiled::ForEach

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 80 · function

```
void T_Tiled::ForEach(Functor functor)
```

Передаёт управление _grid.ForEach с аргументами functor. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает _grid.ForEach(functor)
```

<a id="sym-825176"></a>

## T_Tiled::ForEachGetTile

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 82 · function

```
void T_Tiled::ForEachGetTile(Functor functor) const
```

AST · строки 82–82

```
82 Вызывает _grid.ForEach([&] (Size tx, Size ty) { functor(tx, ty, _tiles[_grid(tx, ty)]); })
```

<a id="sym-825177"></a>

## T_Tiled::ForEachGetTile::__anon33aba3ec0102

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 82 · function

```
T_Tiled::ForEachGetTile::__anon33aba3ec0102(Size tx, Size ty)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [&]
82 Вызывает functor(tx, ty, _tiles[_grid(tx, ty)])
```

<a id="sym-825178"></a>

## TiledSum

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 88 · function

```
int32_t TiledSum(const T_Tiled<Type> & tiles)
```

AST · строки 88–96

```
90 Объявляет — int32_t s = 0;
91 Вызывает tiles.ForEachGetTile([&s](typename T_Tiled<Type>::Size tx, typename T_Tiled<Type>::Size ty, const Type& v) { s += v; })
95 Возвращает s
```

<a id="sym-825179"></a>

## TiledSum::__anon33aba3ec0202

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 92 · function

```
TiledSum::__anon33aba3ec0202(typename T_Tiled<Type>::Size tx, typename T_Tiled<Type>::Size ty, const Type& v)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [&s]
93 Обновляет s операцией += с v
```

<a id="sym-825180"></a>

## RecordID::RecordID

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 138 · function

```
RecordID::RecordID(uint8 t,uint32_t p,uint32_t s)
```

AST · строки 138–138

```
138 Инициализирует — :type(t), prim(p), second(s)
138 Пустое тело функции.
```

<a id="sym-825181"></a>

## RecordID::RecordID

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 139 · function

```
RecordID::RecordID(uint64 recordId)
```

AST · строки 139–139

```
139 Инициализирует — :id(recordId)
139 Пустое тело функции.
```

<a id="sym-825182"></a>

## RecordID::RecordID

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 140 · prototype

```
RecordID::RecordID()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825183"></a>

## RecordID::IsValid

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 142 · function

```
bool RecordID::IsValid() const
```

Результат определяет оператор != для левого операнда id и правого операнда INVALID_RECORD_ID.

AST · строки 142–142

```
142 Возвращает id != INVALID_RECORD_ID
```

<a id="sym-825184"></a>

## RecordID::IsBuffer

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 143 · function

```
bool RecordID::IsBuffer() const
```

AST · строки 143–143

```
143 Возвращает (type == kDeviceBuffer)
```

<a id="sym-825185"></a>

## RecordID::IsDevice

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 144 · function

```
bool RecordID::IsDevice() const
```

AST · строки 144–144

```
144 Возвращает IsBuffer() && (prim == INVALID_INDEX)
```

<a id="sym-825186"></a>

## RecordID::IsBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 145 · function

```
bool RecordID::IsBlob() const
```

AST · строки 145–145

```
145 Возвращает (type == kBlob)
```

<a id="sym-825187"></a>

## RecordID::IsJob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 146 · function

```
bool RecordID::IsJob() const
```

AST · строки 146–146

```
146 Возвращает (type == kJob)
```

<a id="sym-825188"></a>

## RecordID::IsBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 147 · function

```
bool RecordID::IsBatch() const
```

AST · строки 147–147

```
147 Возвращает (type == kBatch)
```

<a id="sym-825189"></a>

## RecordID::IsAction

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 148 · function

```
bool RecordID::IsAction() const
```

AST · строки 148–148

```
148 Возвращает (type == kAction)
```

<a id="sym-825190"></a>

## RecordID::IsMix

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 149 · function

```
bool RecordID::IsMix() const
```

AST · строки 149–149

```
149 Возвращает (type == kMix)
```

<a id="sym-825191"></a>

## RecordID::Buffer

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 151 · function

```
uint32 RecordID::Buffer() const
```

AST · строки 151–151

```
151 Возвращает prim
```

<a id="sym-825192"></a>

## RecordID::Buffer_DeviceType

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 152 · function

```
uint32 RecordID::Buffer_DeviceType() const
```

AST · строки 152–152

```
152 Возвращает second
```

<a id="sym-825193"></a>

## RecordID::Blob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 153 · function

```
uint32 RecordID::Blob() const
```

AST · строки 153–153

```
153 Возвращает prim
```

<a id="sym-825194"></a>

## RecordID::Batch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 154 · function

```
uint32 RecordID::Batch() const
```

AST · строки 154–154

```
154 Возвращает prim
```

<a id="sym-825195"></a>

## RecordID::Job

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 155 · function

```
uint32 RecordID::Job() const
```

AST · строки 155–155

```
155 Возвращает second
```

<a id="sym-825196"></a>

## RecordID::Action

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 156 · function

```
uint32 RecordID::Action() const
```

AST · строки 156–156

```
156 Возвращает prim
```

<a id="sym-825197"></a>

## RecordID::Mix

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 157 · function

```
uint32 RecordID::Mix() const
```

AST · строки 157–157

```
157 Возвращает prim
```

<a id="sym-825198"></a>

## RecordID::fromBuffer

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 159 · function

```
RecordID RecordID::fromBuffer(DeviceType t,uint32_t b)
```

AST · строки 159–159

```
159 Возвращает RecordID(kDeviceBuffer, b, (uint32)t)
```

<a id="sym-825199"></a>

## RecordID::fromBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 160 · function

```
RecordID RecordID::fromBlob(uint32_t b)
```

Возвращает результат RecordID с аргументами kBlob, b, INVALID_INDEX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает RecordID(kBlob, b, INVALID_INDEX)
```

<a id="sym-825200"></a>

## RecordID::fromBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 161 · function

```
RecordID RecordID::fromBatch(uint32_t b)
```

Возвращает результат RecordID с аргументами kBatch, b, INVALID_INDEX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает RecordID(kBatch, b, INVALID_INDEX)
```

<a id="sym-825201"></a>

## RecordID::fromBatchJob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 162 · function

```
RecordID RecordID::fromBatchJob(uint32_t b,uint32_t j)
```

Возвращает результат RecordID с аргументами kJob, b, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает RecordID(kJob, b, j)
```

<a id="sym-825202"></a>

## RecordID::fromAction

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 163 · function

```
RecordID RecordID::fromAction(uint32_t a)
```

Возвращает результат RecordID с аргументами kAction, a, INVALID_INDEX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает RecordID(kAction, a, INVALID_INDEX)
```

<a id="sym-825203"></a>

## RecordID::fromMix

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 164 · function

```
RecordID RecordID::fromMix(uint32_t a)
```

Возвращает результат RecordID с аргументами kMix, a, INVALID_INDEX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает RecordID(kMix, a, INVALID_INDEX)
```

<a id="sym-825204"></a>

## DeviceBufferRecord::DeviceBufferRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 176 · function

```
DeviceBufferRecord::DeviceBufferRecord()
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-825205"></a>

## BlobRecord::BlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 204 · function

```
BlobRecord::BlobRecord()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-825206"></a>

## BlobRecord::Grid

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 227 · function

```
const TiledGrid & BlobRecord::Grid() const
```

Возвращает результат TileIdxs.Grid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 227–227

```
227 Возвращает TileIdxs.Grid()
```

<a id="sym-825207"></a>

## BlobRecord::IsTiled

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 228 · function

```
bool BlobRecord::IsTiled() const
```

AST · строки 228–228

```
228 Возвращает TileIdxs.Grid().IsTiled()
```

<a id="sym-825208"></a>

## BlobRecord::NumTiles

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 229 · function

```
int32_t BlobRecord::NumTiles() const
```

AST · строки 229–229

```
229 Возвращает TileIdxs.Grid().NumTiles()
```

<a id="sym-825209"></a>

## BlobRecord::GetTileBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 230 · function

```
RecordID BlobRecord::GetTileBlob(uint8_t x,uint8_t y) const
```

AST · строки 230–230

```
230 Возвращает GetUniqueBlob(TileIdxs(x, y))
```

<a id="sym-825210"></a>

## BlobRecord::NumUniqueBlobs

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 232 · function

```
int32_t BlobRecord::NumUniqueBlobs() const
```

Возвращает результат UniqueBlobs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает UniqueBlobs.size()
```

<a id="sym-825211"></a>

## BlobRecord::GetUniqueBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 233 · function

```
RecordID BlobRecord::GetUniqueBlob(uint8_t i) const
```

Возвращает результат RecordID::fromBlob с аргументами UniqueBlobs[i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает RecordID::fromBlob(UniqueBlobs[i])
```

<a id="sym-825212"></a>

## JobRecord::JobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 246 · function

```
JobRecord::JobRecord()
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-825213"></a>

## JobRecord::GetNumPixels

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 274 · function

```
uint64 JobRecord::GetNumPixels() const
```

AST · строки 274–274

```
274 Возвращает TexWidth * TexHeight
```

<a id="sym-825214"></a>

## JobRecord::GetNumPixelsPerTile

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 275 · function

```
uint64 JobRecord::GetNumPixelsPerTile() const
```

AST · строки 275–275

```
275 Возвращает GetNumPixels() / GetNumTiles()
```

<a id="sym-825215"></a>

## JobRecord::GetGrid

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 277 · function

```
const TiledGrid & JobRecord::GetGrid() const
```

Возвращает результат Tiles.Grid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 277–277

```
277 Возвращает Tiles.Grid()
```

<a id="sym-825216"></a>

## JobRecord::IsTiled

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 278 · function

```
bool JobRecord::IsTiled() const
```

AST · строки 278–278

```
278 Возвращает Tiles.Grid().IsTiled()
```

<a id="sym-825217"></a>

## JobRecord::GetNumTiles

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 279 · function

```
int32 JobRecord::GetNumTiles() const
```

AST · строки 279–279

```
279 Возвращает Tiles.Grid().NumTiles()
```

<a id="sym-825218"></a>

## JobRecord::IsTileInvalidated

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 281 · function

```
bool JobRecord::IsTileInvalidated(uint8_t x,uint8_t y) const
```

AST · строки 281–281

```
281 Возвращает Tiles(x, y) != 0
```

<a id="sym-825219"></a>

## JobRecord::GetNumInvalidated

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 282 · function

```
int32 JobRecord::GetNumInvalidated() const
```

Возвращает результат TiledSum с аргументами Tiles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает TiledSum(Tiles)
```

<a id="sym-825220"></a>

## JobRecord::GetBeginTimeMS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 284 · function

```
double JobRecord::GetBeginTimeMS() const
```

AST · строки 284–284

```
284 Возвращает BeginTimeMS
```

<a id="sym-825221"></a>

## JobRecord::GetBeginRunTimeMS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 285 · function

```
double JobRecord::GetBeginRunTimeMS() const
```

AST · строки 285–285

```
285 Возвращает (BeginRunTimeMS != 0 ? BeginRunTimeMS : BeginTimeMS)
```

<a id="sym-825222"></a>

## JobRecord::GetRunTimeMS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 286 · function

```
double JobRecord::GetRunTimeMS() const
```

AST · строки 286–286

```
286 Возвращает (BeginRunTimeMS != 0 ? EndTimeMS - BeginRunTimeMS : EndTimeMS - BeginTimeMS)
```

<a id="sym-825223"></a>

## JobRecord::GetPreRunTimeMS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 287 · function

```
double JobRecord::GetPreRunTimeMS() const
```

AST · строки 287–287

```
287 Возвращает GetBeginRunTimeMS() - BeginTimeMS
```

<a id="sym-825224"></a>

## JobRecord::GetFillRate

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 289 · function

```
double JobRecord::GetFillRate() const
```

AST · строки 289–289

```
289 Возвращает GetNumPixelsPerTile() * GetNumInvalidated() / (0.001 * GetRunTimeMS())
```

<a id="sym-825225"></a>

## JobRecord::IsNoOp

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 291 · function

```
bool JobRecord::IsNoOp() const
```

AST · строки 291–291

```
291 Возвращает bIsDone && (GetNumInvalidated() == 0)
```

<a id="sym-825226"></a>

## JobRecord::IsMainPhase

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 293 · function

```
bool JobRecord::IsMainPhase() const
```

Результат определяет оператор == для левого операнда PhaseIdx и правого операнда 0.

AST · строки 293–293

```
293 Возвращает PhaseIdx == 0
```

<a id="sym-825227"></a>

## BatchRecord::BatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 308 · function

```
BatchRecord::BatchRecord()
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-825228"></a>

## BatchRecord::GetJob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 338 · function

```
const JobRecord & BatchRecord::GetJob(RecordID ID) const
```

Границы Ctags · строки 338–338

```
338 Возвращает ((ID.Job() < Jobs.size()) ? Jobs[ID.Job()] : JobRecord::GNull)
```

<a id="sym-825229"></a>

## BatchRecord::ScopeTime_ms

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 339 · function

```
double BatchRecord::ScopeTime_ms() const
```

AST · строки 339–339

```
339 Возвращает EndTimeMS - BeginTimeMS
```

<a id="sym-825230"></a>

## ActionRecord::ActionRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 352 · function

```
ActionRecord::ActionRecord()
```

AST · строки 352–352

```
352 Пустое тело функции.
```

<a id="sym-825231"></a>

## MixRecord::MixRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 371 · function

```
MixRecord::MixRecord()
```

AST · строки 371–371

```
371 Пустое тело функции.
```

<a id="sym-825232"></a>

## MixRecord::IsInstanceMix

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 377 · function

```
bool MixRecord::IsInstanceMix() const
```

Возвращает результат ParentMixID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает ParentMixID.IsValid()
```

<a id="sym-825233"></a>

## MixRecord::HasInstances

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 380 · function

```
bool MixRecord::HasInstances() const
```

AST · строки 380–380

```
380 Возвращает InstanceMixIDs.size() > 0
```

<a id="sym-825234"></a>

## SessionRecord::StartTime_ms

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 415 · function

```
double SessionRecord::StartTime_ms() const
```

AST · строки 415–415

```
415 Возвращает (Batches.empty() ? 0 : Batches.front().BeginTimeMS)
```

<a id="sym-825235"></a>

## SessionRecord::FindBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 418 · prototype

```
UE_API RecordID SessionRecord::FindBatchRecord(BatchID InBatchID) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824938)

Комментарий исходника

```
Batch records
```

<a id="sym-825236"></a>

## SessionRecord::NewBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 421 · prototype

```
UE_API RecordID SessionRecord::NewBatchRecord(BatchID InBatchID,BatchRecordConstructor Constructor)
```

[Разбор связанной реализации](symbols-0825.md#sym-824939)

<a id="sym-825237"></a>

## SessionRecord::EditBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 422 · prototype

```
UE_API bool SessionRecord::EditBatchRecord(RecordID RecId,BatchRecordEditor Editor)
```

[Разбор связанной реализации](symbols-0825.md#sym-824940)

<a id="sym-825238"></a>

## SessionRecord::NewDeviceBufferRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 425 · prototype

```
UE_API std::tuple<RecordID,bool> SessionRecord::NewDeviceBufferRecord(DeviceType DevType,DeviceBufferID BufferID,const DeviceBufferRecord & Record)
```

[Разбор связанной реализации](symbols-0825.md#sym-824941)

Комментарий исходника

```
Device Buffer records
```

<a id="sym-825239"></a>

## SessionRecord::EraseDeviceBufferRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 426 · prototype

```
UE_API RecordID SessionRecord::EraseDeviceBufferRecord(DeviceType DevType,DeviceBufferID BufferID)
```

[Разбор связанной реализации](symbols-0825.md#sym-824942)

<a id="sym-825240"></a>

## SessionRecord::FindActiveDeviceBufferRecords

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 429 · prototype

```
UE_API RecordIDArray SessionRecord::FindActiveDeviceBufferRecords(DeviceType DevType,const DeviceBufferIDArray & BufferIDs,RecordIDArray & LeakedBuffers)
```

[Разбор связанной реализации](symbols-0825.md#sym-824943)

Комментарий исходника

```
Find the records from the array of bufferIDs & output the leaked buffers
```

<a id="sym-825241"></a>

## SessionRecord::FindDeviceBufferRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 431 · prototype

```
UE_API RecordID SessionRecord::FindDeviceBufferRecord(DeviceBufferID BufferID) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824944)

<a id="sym-825242"></a>

## SessionRecord::FindDeviceBufferRecords

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 432 · prototype

```
UE_API RecordIDArray SessionRecord::FindDeviceBufferRecords(const DeviceBufferIDArray & BufferIDs) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824945)

<a id="sym-825243"></a>

## SessionRecord::FetchActiveDeviceBufferIDs

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 433 · prototype

```
UE_API RecordIDArray SessionRecord::FetchActiveDeviceBufferIDs(DeviceType DevType) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824946)

<a id="sym-825244"></a>

## SessionRecord::FindDeviceBufferRecordFromHash

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 435 · prototype

```
UE_API RecordID SessionRecord::FindDeviceBufferRecordFromHash(HashType InHash) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824947)

<a id="sym-825245"></a>

## SessionRecord::FindBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 438 · prototype

```
UE_API RecordID SessionRecord::FindBlobRecord(BlobID InBlobID) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824948)

Комментарий исходника

```
Blob records
```

<a id="sym-825246"></a>

## SessionRecord::NewBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 441 · prototype

```
UE_API RecordID SessionRecord::NewBlobRecord(BlobID InBlobID,BlobRecordConstructor Constructor)
```

[Разбор связанной реализации](symbols-0825.md#sym-824949)

<a id="sym-825247"></a>

## SessionRecord::EditBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 442 · prototype

```
UE_API bool SessionRecord::EditBlobRecord(RecordID RecId,BlobRecordEditor Editor)
```

[Разбор связанной реализации](symbols-0825.md#sym-824950)

<a id="sym-825248"></a>

## SessionRecord::NewActionRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 444 · prototype

```
UE_API RecordID SessionRecord::NewActionRecord(ActionID InActionID,const ActionRecord & Record)
```

[Разбор связанной реализации](symbols-0825.md#sym-824951)

<a id="sym-825249"></a>

## SessionRecord::FindActionRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 445 · prototype

```
UE_API RecordID SessionRecord::FindActionRecord(ActionID InActionID) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824952)

<a id="sym-825250"></a>

## SessionRecord::FindMixRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 448 · prototype

```
UE_API RecordID SessionRecord::FindMixRecord(MixID MixID) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824953)

Комментарий исходника

```
Mix records
```

<a id="sym-825251"></a>

## SessionRecord::NewMixRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 451 · prototype

```
UE_API RecordID SessionRecord::NewMixRecord(BatchID InBatchID,MixRecordConstructor constructor)
```

Реализация для этой записи пока не установлена.

<a id="sym-825252"></a>

## SessionRecord::EditMixRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 452 · prototype

```
UE_API bool SessionRecord::EditMixRecord(RecordID RecId,MixRecordEditor editor)
```

[Разбор связанной реализации](symbols-0825.md#sym-824955)

<a id="sym-825253"></a>

## SessionRecord::GetBuffer

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 454 · function

```
const DeviceBufferRecord & SessionRecord::GetBuffer(RecordID RecId) const
```

Границы Ctags · строки 454–454

```
454 Возвращает ((RecId.Buffer() < DeviceBuffers[RecId.Buffer_DeviceType()].size()) ? DeviceBuffers[RecId.Buffer_DeviceType()][RecId.Buffer()] : DeviceBufferRecord::null)
```

<a id="sym-825254"></a>

## SessionRecord::GetBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 455 · function

```
const BlobRecord & SessionRecord::GetBlob(RecordID RecId) const
```

Границы Ctags · строки 455–455

```
455 Возвращает ((RecId.Blob() < Blobs.size()) ? Blobs[RecId.Blob()] : BlobRecord::null)
```

<a id="sym-825255"></a>

## SessionRecord::GetBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 456 · function

```
const BatchRecord & SessionRecord::GetBatch(RecordID RecId) const
```

Границы Ctags · строки 456–456

```
456 Возвращает ((RecId.Batch() < Batches.size()) ? Batches[RecId.Batch()] : BatchRecord::null)
```

<a id="sym-825256"></a>

## SessionRecord::GetJob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 457 · function

```
const JobRecord & SessionRecord::GetJob(RecordID RecId) const
```

Границы Ctags · строки 457–457

```
457 Возвращает GetBatch(RecId).GetJob(RecId)
```

<a id="sym-825257"></a>

## SessionRecord::GetAction

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 458 · function

```
const ActionRecord & SessionRecord::GetAction(RecordID RecId) const
```

Границы Ctags · строки 458–458

```
458 Возвращает ((RecId.Action() < Actions.size()) ? Actions[RecId.Action()] : ActionRecord::null)
```

<a id="sym-825258"></a>

## SessionRecord::GetMix

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightRecord.h, строка 459 · function

```
const MixRecord & SessionRecord::GetMix(RecordID RecId) const
```

Границы Ctags · строки 459–459

```
459 Возвращает ((RecId.Mix() < Mixes.size()) ? Mixes[RecId.Mix()] : MixRecord::null)
```

<a id="sym-825259"></a>

## TextureGraphInsightSession::LiveCache::LiveCache

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 22 · function

```
TextureGraphInsightSession::LiveCache::LiveCache(TextureGraphInsightSession * InSession)
```

AST · строки 22–22

```
22 Инициализирует — : Session(InSession)
22 Пустое тело функции.
```

<a id="sym-825260"></a>

## TextureGraphInsightSession::LiveCache::AddBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 31 · prototype

```
void TextureGraphInsightSession::LiveCache::AddBlob(RecordID RecId,BlobPtr BlobObj)
```

[Разбор связанной реализации](symbols-0825.md#sym-824958)

<a id="sym-825261"></a>

## TextureGraphInsightSession::LiveCache::GetBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 32 · prototype

```
BlobPtr TextureGraphInsightSession::LiveCache::GetBlob(RecordID RecId) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824959)

<a id="sym-825262"></a>

## TextureGraphInsightSession::LiveCache::AddBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 34 · prototype

```
void TextureGraphInsightSession::LiveCache::AddBatch(RecordID RecId,JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0825.md#sym-824960)

<a id="sym-825263"></a>

## TextureGraphInsightSession::LiveCache::GetBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 35 · prototype

```
JobBatchPtr TextureGraphInsightSession::LiveCache::GetBatch(RecordID RecId) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824961)

<a id="sym-825264"></a>

## TextureGraphInsightSession::LiveCache::GetDeviceBuffer

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 39 · prototype

```
DeviceBufferPtr TextureGraphInsightSession::LiveCache::GetDeviceBuffer(RecordID RecId) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824964)

<a id="sym-825265"></a>

## TextureGraphInsightSession::LiveCache::AddMix

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 41 · prototype

```
void TextureGraphInsightSession::LiveCache::AddMix(RecordID RecId,MixPtr MixObj)
```

[Разбор связанной реализации](symbols-0825.md#sym-824962)

<a id="sym-825266"></a>

## TextureGraphInsightSession::LiveCache::GetMix

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 42 · prototype

```
MixPtr TextureGraphInsightSession::LiveCache::GetMix(RecordID RecId) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824963)

<a id="sym-825267"></a>

## TextureGraphInsightSession::EngineCreated

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 49 · prototype

```
UE_API void TextureGraphInsightSession::EngineCreated()
```

[Разбор связанной реализации](symbols-0825.md#sym-824965)

Комментарий исходника

```
Protected interface of emitters called by the engine observer
```

<a id="sym-825268"></a>

## TextureGraphInsightSession::EngineDestroyed

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 50 · prototype

```
UE_API void TextureGraphInsightSession::EngineDestroyed()
```

[Разбор связанной реализации](symbols-0825.md#sym-824966)

<a id="sym-825269"></a>

## TextureGraphInsightSession::EmitOnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 51 · prototype

```
UE_API void TextureGraphInsightSession::EmitOnEngineReset(bool)
```

[Разбор связанной реализации](symbols-0825.md#sym-824967)

<a id="sym-825270"></a>

## TextureGraphInsightSession::ParseDeviceBuffersCache

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 55 · prototype

```
UE_API uint32 TextureGraphInsightSession::ParseDeviceBuffersCache(DeviceType type,RecordIDArray & addedBufferIds)
```

[Разбор связанной реализации](symbols-0825.md#sym-824968)

<a id="sym-825271"></a>

## TextureGraphInsightSession::DeviceBuffersUpdated

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 56 · prototype

```
UE_API void TextureGraphInsightSession::DeviceBuffersUpdated(DeviceType DevType,TextureGraphInsightDeviceObserver::HashNDescArray && AddedBuffers,TextureGraphInsightDeviceObserver::HashArray && RemovedBuffers)
```

[Разбор связанной реализации](symbols-0825.md#sym-824970)

<a id="sym-825272"></a>

## TextureGraphInsightSession::BlobberHashesUpdated

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 60 · prototype

```
UE_API void TextureGraphInsightSession::BlobberHashesUpdated(TextureGraphInsightBlobberObserver::HashArray && AddedHashes,TextureGraphInsightBlobberObserver::HashArray && RemappedHashes)
```

[Разбор связанной реализации](symbols-0825.md#sym-824971)

<a id="sym-825273"></a>

## TextureGraphInsightSession::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 64 · prototype

```
UE_API void TextureGraphInsightSession::UpdateIdle()
```

[Разбор связанной реализации](symbols-0825.md#sym-824972)

Комментарий исходника

```
Protected interface of emitters called by the scheduler observer
```

<a id="sym-825274"></a>

## TextureGraphInsightSession::BatchAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 65 · prototype

```
UE_API void TextureGraphInsightSession::BatchAdded(JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0825.md#sym-824973)

<a id="sym-825275"></a>

## TextureGraphInsightSession::BatchDone

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 66 · prototype

```
UE_API void TextureGraphInsightSession::BatchDone(JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0825.md#sym-824974)

<a id="sym-825276"></a>

## TextureGraphInsightSession::BatchJobsDone

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 67 · prototype

```
UE_API void TextureGraphInsightSession::BatchJobsDone(JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0825.md#sym-824976)

<a id="sym-825277"></a>

## TextureGraphInsightSession::MakeBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 70 · prototype

```
UE_API BatchRecord TextureGraphInsightSession::MakeBatchRecord(RecordID RecId,JobBatchPtr Batch,bool isDone=true)
```

[Разбор связанной реализации](symbols-0825.md#sym-824979)

Комментарий исходника

```
manage creation and update of the Batch job records
```

<a id="sym-825278"></a>

## TextureGraphInsightSession::UpdateBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 71 · prototype

```
UE_API void TextureGraphInsightSession::UpdateBatchRecord(JobBatchPtr Batch,BatchRecord & record)
```

[Разбор связанной реализации](symbols-0825.md#sym-824980)

<a id="sym-825279"></a>

## TextureGraphInsightSession::MakeJobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 72 · prototype

```
UE_API JobRecord TextureGraphInsightSession::MakeJobRecord(JobPtrW job,uint32 idx,int32 phaseIdx=0)
```

[Разбор связанной реализации](symbols-0825.md#sym-824981)

<a id="sym-825280"></a>

## TextureGraphInsightSession::UpdateJobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 73 · prototype

```
UE_API void TextureGraphInsightSession::UpdateJobRecord(JobPtrW job,JobRecord & record,double batchBeginTime_ms,double batchEndTime_ms)
```

[Разбор связанной реализации](symbols-0825.md#sym-824982)

<a id="sym-825281"></a>

## TextureGraphInsightSession::FindOrCreateBlobRecordFromHash

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 77 · prototype

```
UE_API RecordID TextureGraphInsightSession::FindOrCreateBlobRecordFromHash(HashType hash)
```

[Разбор связанной реализации](symbols-0825.md#sym-824984)

Комментарий исходника

```
manage creation and update of the BlobObj records
```

<a id="sym-825282"></a>

## TextureGraphInsightSession::RemapBlobHash

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 78 · prototype

```
UE_API RecordID TextureGraphInsightSession::RemapBlobHash(HashType oldHash,HashType newHash)
```

[Разбор связанной реализации](symbols-0825.md#sym-824989)

<a id="sym-825283"></a>

## TextureGraphInsightSession::FindOrCreateBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 79 · prototype

```
UE_API RecordID TextureGraphInsightSession::FindOrCreateBlobRecord(BlobPtr BlobObj,RecordID sourceID=RecordID ())
```

[Разбор связанной реализации](symbols-0825.md#sym-824985)

<a id="sym-825284"></a>

## TextureGraphInsightSession::MakeBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 80 · prototype

```
UE_API BlobRecord TextureGraphInsightSession::MakeBlobRecord(RecordID RecId,BlobPtr BlobObj,RecordID sourceID=RecordID ())
```

[Разбор связанной реализации](symbols-0825.md#sym-824992)

<a id="sym-825285"></a>

## TextureGraphInsightSession::EditTiledBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 81 · prototype

```
UE_API void TextureGraphInsightSession::EditTiledBlobRecord(BlobRecord & rd,const RecordIDTiles & subTiles)
```

[Разбор связанной реализации](symbols-0825.md#sym-824993)

<a id="sym-825286"></a>

## TextureGraphInsightSession::UpdateBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 82 · prototype

```
UE_API void TextureGraphInsightSession::UpdateBlobRecord(RecordID RecId,BlobPtr BlobObj)
```

[Разбор связанной реализации](symbols-0825.md#sym-824994)

<a id="sym-825287"></a>

## TextureGraphInsightSession::EmitOnNewBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 85 · prototype

```
UE_API void TextureGraphInsightSession::EmitOnNewBlob()
```

[Разбор связанной реализации](symbols-0825.md#sym-824997)

<a id="sym-825288"></a>

## TextureGraphInsightSession::EmitOnMappedBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 86 · prototype

```
UE_API void TextureGraphInsightSession::EmitOnMappedBlob()
```

[Разбор связанной реализации](symbols-0825.md#sym-824998)

<a id="sym-825289"></a>

## TextureGraphInsightSession::AssociateBatchToMix

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 89 · prototype

```
UE_API RecordID TextureGraphInsightSession::AssociateBatchToMix(RecordID Batch,MixPtr MixObj)
```

[Разбор связанной реализации](symbols-0826.md#sym-825001)

Комментарий исходника

```
manage creation and update of the MixObj records
```

<a id="sym-825290"></a>

## TextureGraphInsightSession::FindOrCreateMixRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 90 · prototype

```
UE_API RecordID TextureGraphInsightSession::FindOrCreateMixRecord(MixPtr MixObj)
```

[Разбор связанной реализации](symbols-0826.md#sym-825003)

<a id="sym-825291"></a>

## TextureGraphInsightSession::TextureGraphInsightSession

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 107 · prototype

```
UE_API TextureGraphInsightSession::TextureGraphInsightSession()
```

[Разбор связанной реализации](symbols-0825.md#sym-824956)

<a id="sym-825292"></a>

## TextureGraphInsightSession::~TextureGraphInsightSession

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 108 · prototype

```
UE_API TextureGraphInsightSession::~TextureGraphInsightSession()
```

[Разбор связанной реализации](symbols-0825.md#sym-824957)

<a id="sym-825293"></a>

## TextureGraphInsightSession::GetRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 110 · function

```
SessionRecord & TextureGraphInsightSession::GetRecord()
```

Границы Ctags · строки 110–110

```
110 Объявляет — std::lock_guard<std::mutex> Lock(RecordMutex);
110 Возвращает (*Record)
```

<a id="sym-825294"></a>

## TextureGraphInsightSession::GetCache

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 111 · function

```
LiveCache & TextureGraphInsightSession::GetCache()
```

Границы Ctags · строки 111–111

```
111 Объявляет — std::lock_guard<std::mutex> Lock(RecordMutex);
111 Возвращает (*Cache)
```

<a id="sym-825295"></a>

## TextureGraphInsightSession::SendToInspector

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 114 · prototype

```
UE_API void TextureGraphInsightSession::SendToInspector(RecordID RecId) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824978)

Комментарий исходника

```
Send the specified record to be inspected
```

<a id="sym-825296"></a>

## TextureGraphInsightSession::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 117 · prototype

```
TextureGraphInsightSession::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEngineReset,int32)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEngineReset,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-825297"></a>

## TextureGraphInsightSession::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 118 · function

```
FOnEngineReset & TextureGraphInsightSession::OnEngineReset()
```

Границы Ctags · строки 118–118

```
118 Возвращает OnEngineResetEvent
```

<a id="sym-825298"></a>

## TextureGraphInsightSession::DECLARE_MULTICAST_DELEGATE

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 120 · prototype

```
TextureGraphInsightSession::DECLARE_MULTICAST_DELEGATE(FOnUpdateIdle)
```

Явное объявление · строки 120–120

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateIdle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-825299"></a>

## TextureGraphInsightSession::OnUpdateIdle

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 121 · function

```
FOnUpdateIdle & TextureGraphInsightSession::OnUpdateIdle()
```

Границы Ctags · строки 121–121

```
121 Возвращает OnUpdateIdleEvent
```

<a id="sym-825300"></a>

## TextureGraphInsightSession::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 123 · prototype

```
TextureGraphInsightSession::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRecordIDArray,const RecordIDArray &)
```

Явное объявление · строки 123–123

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRecordIDArray,const RecordIDArray &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-825301"></a>

## TextureGraphInsightSession::OnDeviceBufferAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 125 · function

```
FOnRecordIDArray & TextureGraphInsightSession::OnDeviceBufferAdded()
```

Границы Ctags · строки 125–125

```
125 Возвращает OnDeviceBufferAddedEvent
```

<a id="sym-825302"></a>

## TextureGraphInsightSession::OnDeviceBufferRemoved

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 126 · function

```
FOnRecordIDArray & TextureGraphInsightSession::OnDeviceBufferRemoved()
```

Границы Ctags · строки 126–126

```
126 Возвращает OnDeviceBufferRemovedEvent
```

<a id="sym-825303"></a>

## TextureGraphInsightSession::OnBlobAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 127 · function

```
FOnRecordIDArray & TextureGraphInsightSession::OnBlobAdded()
```

Границы Ctags · строки 127–127

```
127 Возвращает OnBlobAddedEvent
```

<a id="sym-825304"></a>

## TextureGraphInsightSession::OnBlobMapped

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 128 · function

```
FOnRecordIDArray & TextureGraphInsightSession::OnBlobMapped()
```

Границы Ctags · строки 128–128

```
128 Возвращает OnBlobMappedEvent
```

<a id="sym-825305"></a>

## TextureGraphInsightSession::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 130 · prototype

```
TextureGraphInsightSession::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRecordID,RecordID)
```

Явное объявление · строки 130–130

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRecordID,RecordID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-825306"></a>

## TextureGraphInsightSession::OnBatchAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 132 · function

```
FOnRecordID & TextureGraphInsightSession::OnBatchAdded()
```

Границы Ctags · строки 132–132

```
132 Возвращает OnBatchAddedEvent
```

<a id="sym-825307"></a>

## TextureGraphInsightSession::OnBatchDone

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 133 · function

```
FOnRecordID & TextureGraphInsightSession::OnBatchDone()
```

Границы Ctags · строки 133–133

```
133 Возвращает OnBatchDoneEvent
```

<a id="sym-825308"></a>

## TextureGraphInsightSession::OnBatchJobsDone

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 134 · function

```
FOnRecordID & TextureGraphInsightSession::OnBatchJobsDone()
```

Границы Ctags · строки 134–134

```
134 Возвращает OnBatchJobsDoneEvent
```

<a id="sym-825309"></a>

## TextureGraphInsightSession::OnMixAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 136 · function

```
FOnRecordID & TextureGraphInsightSession::OnMixAdded()
```

Границы Ctags · строки 136–136

```
136 Возвращает OnMixAddedEvent
```

<a id="sym-825310"></a>

## TextureGraphInsightSession::OnMixUpdated

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 137 · function

```
FOnRecordID & TextureGraphInsightSession::OnMixUpdated()
```

Границы Ctags · строки 137–137

```
137 Возвращает OnMixUpdatedEvent
```

<a id="sym-825311"></a>

## TextureGraphInsightSession::OnBatchInspected

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 139 · function

```
FOnRecordID & TextureGraphInsightSession::OnBatchInspected()
```

Границы Ctags · строки 139–139

```
139 Возвращает OnBatchInspectedEvent
```

<a id="sym-825312"></a>

## TextureGraphInsightSession::OnJobInspected

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 140 · function

```
FOnRecordID & TextureGraphInsightSession::OnJobInspected()
```

Границы Ctags · строки 140–140

```
140 Возвращает OnJobInspectedEvent
```

<a id="sym-825313"></a>

## TextureGraphInsightSession::OnBlobInspected

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 141 · function

```
FOnRecordID & TextureGraphInsightSession::OnBlobInspected()
```

Границы Ctags · строки 141–141

```
141 Возвращает OnBlobInspectedEvent
```

<a id="sym-825314"></a>

## TextureGraphInsightSession::OnBufferInspected

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 142 · function

```
FOnRecordID & TextureGraphInsightSession::OnBufferInspected()
```

Границы Ctags · строки 142–142

```
142 Возвращает OnBufferInspectedEvent
```

<a id="sym-825315"></a>

## TextureGraphInsightSession::ReplayBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 147 · prototype

```
UE_API bool TextureGraphInsightSession::ReplayBatch(RecordID batchRecordID,bool captureRenderDoc)
```

[Разбор связанной реализации](symbols-0825.md#sym-824999)

Комментарий исходника

```
Trigger Replay of Batch and jobs
this call is async and returns if the scheduling of the replay is successful or not
```

<a id="sym-825316"></a>

## TextureGraphInsightSession::ReplayJob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/Model/TextureGraphInsightSession.h, строка 148 · prototype

```
UE_API bool TextureGraphInsightSession::ReplayJob(RecordID jobRecordID,bool captureRenderDoc)
```

[Разбор связанной реализации](symbols-0825.md#sym-825000)

<a id="sym-825317"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphInsight/Public/TextureGraphInsight.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureGraphInsight,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-825318"></a>

## FTextureGraphInsightModule::StartupModule

Plugins/TextureGraph/Source/TextureGraphInsight/Public/TextureGraphInsight.h, строка 19 · prototype

```
void FTextureGraphInsightModule::StartupModule()
```

[Разбор связанной реализации](symbols-0826.md#sym-825008)

<a id="sym-825319"></a>

## TextureGraphInsight::TextureGraphInsight

Plugins/TextureGraph/Source/TextureGraphInsight/Public/TextureGraphInsight.h, строка 28 · prototype

```
UE_API TextureGraphInsight::TextureGraphInsight()
```

[Разбор связанной реализации](symbols-0826.md#sym-825009)

<a id="sym-825320"></a>

## TextureGraphInsight::~TextureGraphInsight

Plugins/TextureGraph/Source/TextureGraphInsight/Public/TextureGraphInsight.h, строка 29 · prototype

```
UE_API TextureGraphInsight::~TextureGraphInsight()
```

[Разбор связанной реализации](symbols-0826.md#sym-825010)

<a id="sym-825321"></a>

## TextureGraphInsight::Create

Plugins/TextureGraph/Source/TextureGraphInsight/Public/TextureGraphInsight.h, строка 33 · prototype

```
UE_API bool TextureGraphInsight::Create()
```

[Разбор связанной реализации](symbols-0826.md#sym-825011)

<a id="sym-825322"></a>

## TextureGraphInsight::Destroy

Plugins/TextureGraph/Source/TextureGraphInsight/Public/TextureGraphInsight.h, строка 36 · prototype

```
UE_API bool TextureGraphInsight::Destroy()
```

[Разбор связанной реализации](symbols-0826.md#sym-825012)

Комментарий исходника

```
Destroy the current instance
```

<a id="sym-825323"></a>

## TextureGraphInsight::Instance

Plugins/TextureGraph/Source/TextureGraphInsight/Public/TextureGraphInsight.h, строка 41 · function

```
TextureGraphInsight * TextureGraphInsight::Instance()
```

Границы Ctags · строки 41–41

```
41 Возвращает GInstance
```

<a id="sym-825324"></a>

## TextureGraphInsight::GetSession

Plugins/TextureGraph/Source/TextureGraphInsight/Public/TextureGraphInsight.h, строка 43 · function

```
TextureGraphInsightSessionPtr TextureGraphInsight::GetSession() const
```

AST · строки 43–43

```
43 Возвращает Session
```

<a id="sym-825325"></a>

## STextureGraphInsightActionView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightActionView.h, строка 16 · function

```
STextureGraphInsightActionView::SLATE_BEGIN_ARGS(STextureGraphInsightActionView)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-825326"></a>

## STextureGraphInsightActionView::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightActionView.h, строка 17 · prototype

```
STextureGraphInsightActionView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-825327"></a>

## STextureGraphInsightActionView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightActionView.h, строка 28 · function

```
STextureGraphInsightActionView::FItemData::FItemData(RecordID rid)
```

AST · строки 28–28

```
28 Инициализирует — : _recordID(rid)
28 Пустое тело функции.
```

<a id="sym-825328"></a>

## STextureGraphInsightActionView::OnGenerateRowForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightActionView.h, строка 36 · prototype

```
UE_API TSharedRef<ITableRow> STextureGraphInsightActionView::OnGenerateRowForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0826.md#sym-825021)

Комментарий исходника

```
Standard delegates for the view
```

<a id="sym-825329"></a>

## STextureGraphInsightActionView::OnGetChildrenForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightActionView.h, строка 37 · function

```
void STextureGraphInsightActionView::OnGetChildrenForView(FItem item,FItemArray & children)
```

Выполняет присваивание children из item->_children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в children значение item->_children
```

<a id="sym-825330"></a>

## STextureGraphInsightActionView::OnClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightActionView.h, строка 38 · prototype

```
UE_API void STextureGraphInsightActionView::OnClickItemForView(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825022)

<a id="sym-825331"></a>

## STextureGraphInsightActionView::OnDoubleClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightActionView.h, строка 39 · prototype

```
UE_API void STextureGraphInsightActionView::OnDoubleClickItemForView(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825023)

<a id="sym-825332"></a>

## STextureGraphInsightActionView::OnActionNew

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightActionView.h, строка 47 · prototype

```
UE_API void STextureGraphInsightActionView::OnActionNew(RecordID rid)
```

[Разбор связанной реализации](symbols-0826.md#sym-825024)

<a id="sym-825333"></a>

## STextureGraphInsightActionView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightActionView.h, строка 48 · prototype

```
UE_API void STextureGraphInsightActionView::OnEngineReset(int)
```

[Разбор связанной реализации](symbols-0826.md#sym-825025)

<a id="sym-825334"></a>

## STextureGraphInsightBlobView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightBlobView.h, строка 19 · function

```
STextureGraphInsightBlobView::SLATE_BEGIN_ARGS(STextureGraphInsightBlobView)
```

AST · строки 19–20

```
19 Инициализирует — : _withHighlight(false)
20 Пустое тело функции.
```

<a id="sym-825335"></a>

## STextureGraphInsightBlobView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightBlobView.h, строка 21 · prototype

```
STextureGraphInsightBlobView::SLATE_ARGUMENT(RecordID,recordID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825336"></a>

## STextureGraphInsightBlobView::OnInspect

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightBlobView.h, строка 39 · prototype

```
UE_API FReply STextureGraphInsightBlobView::OnInspect()
```

[Разбор связанной реализации](symbols-0826.md#sym-825028)

<a id="sym-825337"></a>

## STextureGraphInsightBlobView::OnMouseButtonDown

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightBlobView.h, строка 42 · prototype

```
UE_API FReply STextureGraphInsightBlobView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0826.md#sym-825029)

Комментарий исходника

```
Capture mouse clicks here
```

<a id="sym-825338"></a>

## STextureGraphInsightBlobView::OnMouseButtonDoubleClick

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightBlobView.h, строка 43 · prototype

```
UE_API FReply STextureGraphInsightBlobView::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0826.md#sym-825030)

<a id="sym-825339"></a>

## STextureGraphInsightBlobView::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightBlobView.h, строка 46 · function

```
void STextureGraphInsightBlobView::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами _brushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Collector.AddReferencedObject(_brushMaterial)
```

<a id="sym-825340"></a>

## STextureGraphInsightBlobView::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightBlobView.h, строка 51 · function

```
FString STextureGraphInsightBlobView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STextureGraphInsightBlobView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает TEXT("STextureGraphInsightBlobView")
```

<a id="sym-825341"></a>

## STextureGraphInsightDeviceBufferView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceBufferView.h, строка 17 · function

```
STextureGraphInsightDeviceBufferView::SLATE_BEGIN_ARGS(STextureGraphInsightDeviceBufferView)
```

AST · строки 17–19

```
17 Инициализирует — : _withToolTip(false), _withDescription(false)
19 Пустое тело функции.
```

<a id="sym-825342"></a>

## STextureGraphInsightDeviceBufferView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceBufferView.h, строка 20 · prototype

```
STextureGraphInsightDeviceBufferView::SLATE_ARGUMENT(RecordID,recordID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825343"></a>

## STextureGraphInsightDeviceBufferView::CreateWidgetBrush

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceBufferView.h, строка 38 · prototype

```
UE_API void STextureGraphInsightDeviceBufferView::CreateWidgetBrush(UTexture * blobTexture)
```

[Разбор связанной реализации](symbols-0826.md#sym-825035)

<a id="sym-825344"></a>

## STextureGraphInsightDeviceBufferView::MakeWidgetMaterial

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceBufferView.h, строка 39 · prototype

```
UE_API void STextureGraphInsightDeviceBufferView::MakeWidgetMaterial()
```

[Разбор связанной реализации](symbols-0826.md#sym-825036)

<a id="sym-825345"></a>

## STextureGraphInsightDeviceBufferView::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceBufferView.h, строка 41 · function

```
void STextureGraphInsightDeviceBufferView::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами _brushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Collector.AddReferencedObject(_brushMaterial)
```

<a id="sym-825346"></a>

## STextureGraphInsightDeviceBufferView::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceBufferView.h, строка 46 · function

```
FString STextureGraphInsightDeviceBufferView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STextureGraphInsightDeviceBufferView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает TEXT("STextureGraphInsightDeviceBufferView")
```

<a id="sym-825347"></a>

## STextureGraphInsightDeviceListView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 20 · function

```
STextureGraphInsightDeviceListView::SLATE_BEGIN_ARGS(STextureGraphInsightDeviceListView)
```

AST · строки 20–21

```
21 Инициализирует — : _inspectOnSimpleClick(false), _inspectDevices(true)
21 Пустое тело функции.
```

<a id="sym-825348"></a>

## STextureGraphInsightDeviceListView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 22 · prototype

```
STextureGraphInsightDeviceListView::SLATE_ARGUMENT(RecordID,recordID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825349"></a>

## STextureGraphInsightDeviceListView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 37 · function

```
STextureGraphInsightDeviceListView::FItemData::FItemData(RecordID rid,int32 metaItem=0)
```

AST · строки 37–37

```
37 Инициализирует — : _recordID(rid), _metaItem(metaItem)
37 Пустое тело функции.
```

<a id="sym-825350"></a>

## STextureGraphInsightDeviceListView::OnGenerateRowForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 48 · prototype

```
UE_API TSharedRef<ITableRow> STextureGraphInsightDeviceListView::OnGenerateRowForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0826.md#sym-825046)

Комментарий исходника

```
Standard delegates for the view
```

<a id="sym-825351"></a>

## STextureGraphInsightDeviceListView::OnGetChildrenForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 49 · function

```
void STextureGraphInsightDeviceListView::OnGetChildrenForView(FItem item,FItemArray & children)
```

AST · строки 49–49

```
49 Записывает в children значение item->_children
49 Если (item->_removedRoot)
49   Вызывает children.Add(item->_removedRoot)
```

<a id="sym-825352"></a>

## STextureGraphInsightDeviceListView::OnClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 50 · prototype

```
UE_API void STextureGraphInsightDeviceListView::OnClickItemForView(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825047)

<a id="sym-825353"></a>

## STextureGraphInsightDeviceListView::OnDoubleClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 51 · prototype

```
UE_API void STextureGraphInsightDeviceListView::OnDoubleClickItemForView(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825048)

<a id="sym-825354"></a>

## STextureGraphInsightDeviceListView::OnInspect

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 52 · prototype

```
UE_API void STextureGraphInsightDeviceListView::OnInspect(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825049)

<a id="sym-825355"></a>

## STextureGraphInsightDeviceListView::OnDeviceBufferAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 68 · prototype

```
UE_API void STextureGraphInsightDeviceListView::OnDeviceBufferAdded(const RecordIDArray & rids)
```

[Разбор связанной реализации](symbols-0826.md#sym-825050)

<a id="sym-825356"></a>

## STextureGraphInsightDeviceListView::OnDeviceBufferRemoved

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 69 · prototype

```
UE_API void STextureGraphInsightDeviceListView::OnDeviceBufferRemoved(const RecordIDArray & rids)
```

[Разбор связанной реализации](symbols-0826.md#sym-825051)

<a id="sym-825357"></a>

## STextureGraphInsightDeviceListView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 70 · prototype

```
UE_API void STextureGraphInsightDeviceListView::OnEngineReset(int)
```

[Разбор связанной реализации](symbols-0826.md#sym-825052)

<a id="sym-825358"></a>

## STextureGraphInsightDeviceListView::Reset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 72 · prototype

```
UE_API void STextureGraphInsightDeviceListView::Reset()
```

[Разбор связанной реализации](symbols-0826.md#sym-825045)

<a id="sym-825359"></a>

## STextureGraphInsightDeviceListView::RefreshRootItems

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 74 · prototype

```
UE_API void STextureGraphInsightDeviceListView::RefreshRootItems()
```

[Разбор связанной реализации](symbols-0826.md#sym-825054)

<a id="sym-825360"></a>

## operator ==

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 77 · function

```
bool operator ==(const STextureGraphInsightDeviceListView::FItem & i,const RecordID & rid)
```

AST · строки 77–77

```
77 Возвращает i->_recordID.Buffer() == rid.Buffer()
```

<a id="sym-825361"></a>

## STextureGraphInsightDeviceView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 81 · function

```
STextureGraphInsightDeviceView::SLATE_BEGIN_ARGS(STextureGraphInsightDeviceView)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-825362"></a>

## STextureGraphInsightDeviceView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 82 · prototype

```
STextureGraphInsightDeviceView::SLATE_ARGUMENT(DeviceType,deviceType)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825363"></a>

## STextureGraphInsightDeviceView::Refresh

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 99 · prototype

```
UE_API void STextureGraphInsightDeviceView::Refresh()
```

[Разбор связанной реализации](symbols-0826.md#sym-825056)

<a id="sym-825364"></a>

## STextureGraphInsightDeviceManagerView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 104 · function

```
STextureGraphInsightDeviceManagerView::SLATE_BEGIN_ARGS(STextureGraphInsightDeviceManagerView)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-825365"></a>

## STextureGraphInsightDeviceManagerView::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 105 · prototype

```
STextureGraphInsightDeviceManagerView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-825366"></a>

## STextureGraphInsightDeviceManagerView::Reset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 111 · prototype

```
UE_API void STextureGraphInsightDeviceManagerView::Reset()
```

[Разбор связанной реализации](symbols-0826.md#sym-825058)

<a id="sym-825367"></a>

## STextureGraphInsightDeviceManagerView::OnUpdate

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 112 · prototype

```
UE_API void STextureGraphInsightDeviceManagerView::OnUpdate()
```

[Разбор связанной реализации](symbols-0826.md#sym-825059)

<a id="sym-825368"></a>

## STextureGraphInsightDeviceManagerView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightDeviceView.h, строка 113 · prototype

```
UE_API void STextureGraphInsightDeviceManagerView::OnEngineReset(int32)
```

[Разбор связанной реализации](symbols-0826.md#sym-825060)

<a id="sym-825369"></a>

## STextureGraphInsightBatchInspectorView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 17 · function

```
STextureGraphInsightBatchInspectorView::SLATE_BEGIN_ARGS(STextureGraphInsightBatchInspectorView)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-825370"></a>

## STextureGraphInsightBatchInspectorView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 18 · prototype

```
STextureGraphInsightBatchInspectorView::SLATE_ARGUMENT(RecordID,recordID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825371"></a>

## STextureGraphInsightBatchInspectorView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 30 · function

```
STextureGraphInsightBatchInspectorView::FItemData::FItemData(RecordID batchID)
```

AST · строки 30–30

```
30 Инициализирует — : _batchID(batchID)
30 Пустое тело функции.
```

<a id="sym-825372"></a>

## STextureGraphInsightBatchInspectorView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 31 · function

```
STextureGraphInsightBatchInspectorView::FItemData::FItemData(RecordID batchID,int32 targetIdx)
```

AST · строки 31–31

```
31 Инициализирует — : _batchID(batchID), _targetIndex(targetIdx)
31 Пустое тело функции.
```

<a id="sym-825373"></a>

## STextureGraphInsightBatchInspectorView::OnGenerateTileForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 39 · prototype

```
UE_API TSharedRef<ITableRow> STextureGraphInsightBatchInspectorView::OnGenerateTileForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0826.md#sym-825062)

Комментарий исходника

```
Standard delegates for the tree view
```

<a id="sym-825374"></a>

## STextureGraphInsightBatchInspectorView::InspectBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 48 · prototype

```
UE_API void STextureGraphInsightBatchInspectorView::InspectBatch(RecordID job)
```

[Разбор связанной реализации](symbols-0826.md#sym-825063)

Комментарий исходника

```
Inspect the specified batch (Called by Constructor with recordID param)
```

<a id="sym-825375"></a>

## STextureGraphInsightJobInspectorView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 54 · function

```
STextureGraphInsightJobInspectorView::SLATE_BEGIN_ARGS(STextureGraphInsightJobInspectorView)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-825376"></a>

## STextureGraphInsightJobInspectorView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 55 · prototype

```
STextureGraphInsightJobInspectorView::SLATE_ARGUMENT(RecordID,recordID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825377"></a>

## STextureGraphInsightJobInspectorView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 67 · function

```
STextureGraphInsightJobInspectorView::FItemData::FItemData(RecordID jobID)
```

AST · строки 67–67

```
67 Инициализирует — : _jobID(jobID)
67 Пустое тело функции.
```

<a id="sym-825378"></a>

## STextureGraphInsightJobInspectorView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 68 · function

```
STextureGraphInsightJobInspectorView::FItemData::FItemData(RecordID jobID,BoolTiles mask)
```

AST · строки 68–68

```
68 Инициализирует — : _jobID(jobID), _tilesMask(mask)
68 Пустое тело функции.
```

<a id="sym-825379"></a>

## STextureGraphInsightJobInspectorView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 69 · function

```
STextureGraphInsightJobInspectorView::FItemData::FItemData(RecordID jobID,int32 inputIdx)
```

AST · строки 69–69

```
69 Инициализирует — : _jobID(jobID), _inputIndex(inputIdx)
69 Пустое тело функции.
```

<a id="sym-825380"></a>

## STextureGraphInsightJobInspectorView::OnGenerateTileForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 78 · prototype

```
UE_API TSharedRef<ITableRow> STextureGraphInsightJobInspectorView::OnGenerateTileForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0826.md#sym-825065)

Комментарий исходника

```
Standard delegates for the tree view
```

<a id="sym-825381"></a>

## STextureGraphInsightJobInspectorView::InspectJob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 90 · prototype

```
UE_API void STextureGraphInsightJobInspectorView::InspectJob(RecordID job)
```

[Разбор связанной реализации](symbols-0826.md#sym-825066)

Комментарий исходника

```
Inspect the specified Job (Called by Constructor with recordID param)
```

<a id="sym-825382"></a>

## STextureGraphInsightBlobInspectorView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 97 · function

```
STextureGraphInsightBlobInspectorView::SLATE_BEGIN_ARGS(STextureGraphInsightBlobInspectorView)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-825383"></a>

## STextureGraphInsightBlobInspectorView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 98 · prototype

```
STextureGraphInsightBlobInspectorView::SLATE_ARGUMENT(RecordID,recordID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825384"></a>

## STextureGraphInsightBlobInspectorView::InspectBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 107 · prototype

```
UE_API void STextureGraphInsightBlobInspectorView::InspectBlob(RecordID blob)
```

[Разбор связанной реализации](symbols-0826.md#sym-825068)

Комментарий исходника

```
Inspect the specified Blob (Called by Constructor with recordID param)
```

<a id="sym-825385"></a>

## STextureGraphInsightDeviceBufferInspectorView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 113 · function

```
STextureGraphInsightDeviceBufferInspectorView::SLATE_BEGIN_ARGS(STextureGraphInsightDeviceBufferInspectorView)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-825386"></a>

## STextureGraphInsightDeviceBufferInspectorView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 114 · prototype

```
STextureGraphInsightDeviceBufferInspectorView::SLATE_ARGUMENT(RecordID,recordID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825387"></a>

## STextureGraphInsightDeviceBufferInspectorView::InspectBuffer

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 121 · prototype

```
UE_API void STextureGraphInsightDeviceBufferInspectorView::InspectBuffer(RecordID buffer)
```

[Разбор связанной реализации](symbols-0826.md#sym-825070)

Комментарий исходника

```
Inspect the specified buffer (Called by Constructor with recordID param)
```

<a id="sym-825388"></a>

## STextureGraphInsightInspectorView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 127 · function

```
STextureGraphInsightInspectorView::SLATE_BEGIN_ARGS(STextureGraphInsightInspectorView)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-825389"></a>

## STextureGraphInsightInspectorView::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 128 · prototype

```
STextureGraphInsightInspectorView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-825390"></a>

## STextureGraphInsightInspectorView::OnInspected

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 138 · prototype

```
UE_API void STextureGraphInsightInspectorView::OnInspected(RecordID rid)
```

[Разбор связанной реализации](symbols-0826.md#sym-825072)

<a id="sym-825391"></a>

## STextureGraphInsightInspectorView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightInspectorView.h, строка 139 · prototype

```
UE_API void STextureGraphInsightInspectorView::OnEngineReset(int32)
```

[Разбор связанной реализации](symbols-0826.md#sym-825073)

<a id="sym-825392"></a>

## STextureGraphInsightMixListView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 18 · function

```
STextureGraphInsightMixListView::SLATE_BEGIN_ARGS(STextureGraphInsightMixListView)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-825393"></a>

## STextureGraphInsightMixListView::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 19 · prototype

```
STextureGraphInsightMixListView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-825394"></a>

## STextureGraphInsightMixListView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 30 · function

```
STextureGraphInsightMixListView::FItemData::FItemData(RecordID rid)
```

AST · строки 30–30

```
30 Инициализирует — : _recordID(rid)
30 Пустое тело функции.
```

<a id="sym-825395"></a>

## STextureGraphInsightMixListView::OnGenerateRowForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 40 · prototype

```
UE_API TSharedRef<ITableRow> STextureGraphInsightMixListView::OnGenerateRowForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0826.md#sym-825082)

Комментарий исходника

```
Standard delegates for the view
```

<a id="sym-825396"></a>

## STextureGraphInsightMixListView::OnGetChildrenForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 41 · function

```
void STextureGraphInsightMixListView::OnGetChildrenForView(FItem item,FItemArray & children)
```

Выполняет присваивание children из item->_children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в children значение item->_children
```

<a id="sym-825397"></a>

## STextureGraphInsightMixListView::OnClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 42 · prototype

```
UE_API void STextureGraphInsightMixListView::OnClickItemForView(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825083)

<a id="sym-825398"></a>

## STextureGraphInsightMixListView::OnDoubleClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 43 · prototype

```
UE_API void STextureGraphInsightMixListView::OnDoubleClickItemForView(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825084)

<a id="sym-825399"></a>

## STextureGraphInsightMixListView::RefreshRootItems

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 51 · prototype

```
UE_API void STextureGraphInsightMixListView::RefreshRootItems()
```

[Разбор связанной реализации](symbols-0826.md#sym-825087)

<a id="sym-825400"></a>

## STextureGraphInsightMixListView::OnMixNew

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 53 · prototype

```
UE_API void STextureGraphInsightMixListView::OnMixNew(RecordID rid)
```

[Разбор связанной реализации](symbols-0826.md#sym-825085)

<a id="sym-825401"></a>

## STextureGraphInsightMixListView::OnMixUpdate

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 54 · prototype

```
UE_API void STextureGraphInsightMixListView::OnMixUpdate(RecordID rid)
```

[Разбор связанной реализации](symbols-0826.md#sym-825088)

<a id="sym-825402"></a>

## STextureGraphInsightMixListView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 55 · prototype

```
UE_API void STextureGraphInsightMixListView::OnEngineReset(int id)
```

[Разбор связанной реализации](symbols-0826.md#sym-825090)

<a id="sym-825403"></a>

## STextureGraphInsightMixListView::UpdateItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightMixView.h, строка 57 · prototype

```
UE_API void STextureGraphInsightMixListView::UpdateItemData(FItemData & item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825089)

<a id="sym-825404"></a>

## STextureGraphInsightRecordTrailView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightRecordTrailView.h, строка 16 · function

```
STextureGraphInsightRecordTrailView::SLATE_BEGIN_ARGS(STextureGraphInsightRecordTrailView)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-825405"></a>

## STextureGraphInsightRecordTrailView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightRecordTrailView.h, строка 17 · prototype

```
STextureGraphInsightRecordTrailView::SLATE_ARGUMENT(RecordID,recordID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825406"></a>

## STextureGraphInsightRecordTrailView::Refresh

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightRecordTrailView.h, строка 22 · prototype

```
UE_API void STextureGraphInsightRecordTrailView::Refresh(RecordID rid)
```

[Разбор связанной реализации](symbols-0826.md#sym-825093)

<a id="sym-825407"></a>

## STextureGraphInsightRecordTrailView::FindRootRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightRecordTrailView.h, строка 24 · prototype

```
UE_API RecordID STextureGraphInsightRecordTrailView::FindRootRecord(RecordID rid)
```

[Разбор связанной реализации](symbols-0826.md#sym-825092)

<a id="sym-825408"></a>

## STextureGraphInsightRecordTrailView::OnCrumbClicked

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightRecordTrailView.h, строка 26 · prototype

```
UE_API void STextureGraphInsightRecordTrailView::OnCrumbClicked(const RecordID & blob)
```

[Разбор связанной реализации](symbols-0826.md#sym-825094)

<a id="sym-825409"></a>

## STextureGraphInsightResourceView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 18 · function

```
STextureGraphInsightResourceView::SLATE_BEGIN_ARGS(STextureGraphInsightResourceView)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-825410"></a>

## STextureGraphInsightResourceView::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 19 · prototype

```
STextureGraphInsightResourceView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-825411"></a>

## STextureGraphInsightResourceView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 30 · function

```
STextureGraphInsightResourceView::FItemData::FItemData(RecordID rid)
```

AST · строки 30–30

```
30 Инициализирует — : _recordID(rid)
30 Пустое тело функции.
```

<a id="sym-825412"></a>

## STextureGraphInsightResourceView::OnGenerateRowForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 40 · prototype

```
UE_API TSharedRef<ITableRow> STextureGraphInsightResourceView::OnGenerateRowForView(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0826.md#sym-825103)

Комментарий исходника

```
Standard delegates for the view
```

<a id="sym-825413"></a>

## STextureGraphInsightResourceView::OnGetChildrenForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 41 · function

```
void STextureGraphInsightResourceView::OnGetChildrenForView(FItem item,FItemArray & children)
```

Выполняет присваивание children из item->_children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в children значение item->_children
```

<a id="sym-825414"></a>

## STextureGraphInsightResourceView::OnClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 42 · prototype

```
UE_API void STextureGraphInsightResourceView::OnClickItemForView(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825104)

<a id="sym-825415"></a>

## STextureGraphInsightResourceView::OnDoubleClickItemForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 43 · prototype

```
UE_API void STextureGraphInsightResourceView::OnDoubleClickItemForView(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825105)

<a id="sym-825416"></a>

## STextureGraphInsightResourceView::RefreshRootItems

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 51 · prototype

```
UE_API void STextureGraphInsightResourceView::RefreshRootItems()
```

[Разбор связанной реализации](symbols-0826.md#sym-825109)

<a id="sym-825417"></a>

## STextureGraphInsightResourceView::OnBlobNew

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 53 · prototype

```
UE_API void STextureGraphInsightResourceView::OnBlobNew(const RecordIDArray & rids)
```

[Разбор связанной реализации](symbols-0826.md#sym-825106)

<a id="sym-825418"></a>

## STextureGraphInsightResourceView::OnBlobMapped

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 54 · prototype

```
UE_API void STextureGraphInsightResourceView::OnBlobMapped(const RecordIDArray & rids)
```

[Разбор связанной реализации](symbols-0826.md#sym-825108)

<a id="sym-825419"></a>

## STextureGraphInsightResourceView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightResourceView.h, строка 55 · prototype

```
UE_API void STextureGraphInsightResourceView::OnEngineReset(int id)
```

[Разбор связанной реализации](symbols-0826.md#sym-825110)

<a id="sym-825420"></a>

## STextureGraphInsightBatchJobView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 19 · function

```
STextureGraphInsightBatchJobView::SLATE_BEGIN_ARGS(STextureGraphInsightBatchJobView)
```

AST · строки 19–20

```
20 Инициализирует — : _inspectOnSimpleClick(false)
20 Пустое тело функции.
```

<a id="sym-825421"></a>

## STextureGraphInsightBatchJobView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 21 · prototype

```
STextureGraphInsightBatchJobView::SLATE_ARGUMENT(RecordID,recordID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-825422"></a>

## STextureGraphInsightBatchJobView::FItemData::FItemData

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 34 · function

```
STextureGraphInsightBatchJobView::FItemData::FItemData(RecordID id,bool isMainPhase=true)
```

AST · строки 34–34

```
34 Инициализирует — : _recordID(id), _isMainPhase(isMainPhase)
34 Пустое тело функции.
```

<a id="sym-825423"></a>

## STextureGraphInsightBatchJobView::OnGenerateRowForTree

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 43 · prototype

```
UE_API TSharedRef<ITableRow> STextureGraphInsightBatchJobView::OnGenerateRowForTree(FItem item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0826.md#sym-825121)

Комментарий исходника

```
Standard delegates for the tree view
```

<a id="sym-825424"></a>

## STextureGraphInsightBatchJobView::OnGetChildrenForView

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 44 · function

```
void STextureGraphInsightBatchJobView::OnGetChildrenForView(FItem item,FItemArray & children)
```

Выполняет присваивание children из item->_children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в children значение item->_children
```

<a id="sym-825425"></a>

## STextureGraphInsightBatchJobView::OnClickItemForTree

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 45 · prototype

```
UE_API void STextureGraphInsightBatchJobView::OnClickItemForTree(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825122)

<a id="sym-825426"></a>

## STextureGraphInsightBatchJobView::OnDoubleClickItemForTree

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 46 · prototype

```
UE_API void STextureGraphInsightBatchJobView::OnDoubleClickItemForTree(FItem item)
```

[Разбор связанной реализации](symbols-0826.md#sym-825123)

<a id="sym-825427"></a>

## STextureGraphInsightBatchJobView::OnContextMenuOpeningForTree

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 47 · prototype

```
UE_API TSharedPtr<SWidget> STextureGraphInsightBatchJobView::OnContextMenuOpeningForTree()
```

[Разбор связанной реализации](symbols-0826.md#sym-825124)

<a id="sym-825428"></a>

## STextureGraphInsightBatchJobView::OnContextMenuBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 48 · prototype

```
UE_API TSharedPtr<SWidget> STextureGraphInsightBatchJobView::OnContextMenuBatch(FItem batchItem)
```

[Разбор связанной реализации](symbols-0826.md#sym-825125)

<a id="sym-825429"></a>

## STextureGraphInsightBatchJobView::OnContextMenuJob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 49 · prototype

```
UE_API TSharedPtr<SWidget> STextureGraphInsightBatchJobView::OnContextMenuJob(FItem jobItem)
```

[Разбор связанной реализации](symbols-0826.md#sym-825126)

<a id="sym-825430"></a>

## STextureGraphInsightBatchJobView::OnReplayBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 62 · prototype

```
UE_API void STextureGraphInsightBatchJobView::OnReplayBatch(RecordID batchId,bool captureRenderDoc)
```

[Разбор связанной реализации](symbols-0826.md#sym-825127)

<a id="sym-825431"></a>

## STextureGraphInsightBatchJobView::OnReplayJob

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 63 · prototype

```
UE_API void STextureGraphInsightBatchJobView::OnReplayJob(RecordID batchId,bool captureRenderDoc)
```

[Разбор связанной реализации](symbols-0826.md#sym-825128)

<a id="sym-825432"></a>

## STextureGraphInsightBatchJobView::OnBatchNew

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 65 · prototype

```
UE_API void STextureGraphInsightBatchJobView::OnBatchNew(RecordID batch)
```

[Разбор связанной реализации](symbols-0826.md#sym-825129)

<a id="sym-825433"></a>

## STextureGraphInsightBatchJobView::OnBatchUpdate

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 66 · prototype

```
UE_API void STextureGraphInsightBatchJobView::OnBatchUpdate(RecordID batch)
```

[Разбор связанной реализации](symbols-0826.md#sym-825130)

<a id="sym-825434"></a>

## STextureGraphInsightBatchJobView::OnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 67 · prototype

```
UE_API void STextureGraphInsightBatchJobView::OnEngineReset(int32)
```

[Разбор связанной реализации](symbols-0826.md#sym-825131)

<a id="sym-825435"></a>

## STextureGraphInsightSessionView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 74 · function

```
STextureGraphInsightSessionView::SLATE_BEGIN_ARGS(STextureGraphInsightSessionView)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-825436"></a>

## STextureGraphInsightSessionView::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphInsight/Public/View/STextureGraphInsightSessionView.h, строка 75 · prototype

```
STextureGraphInsightSessionView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-825437"></a>

## FInsightTabCommands::FInsightTabCommands

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 36 · function

```
FInsightTabCommands::FInsightTabCommands()
```

AST · строки 36–44

```
37 Инициализирует — : TCommands<FInsightTabCommands>( TEXT("TextureGraphInsightTab"), // Context name for fast lookup LOCTEXT("TextureGraphInsightTab", "TextureGraphInsightTab Debugger"), // Localized context name for displaying NAME_None, // Parent FCoreStyle::Get().GetStyleSetName() // Icon Style Set )
43 Пустое тело функции.
```

<a id="sym-825438"></a>

## FInsightTabCommands::RegisterCommands

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 47 · prototype

```
void FInsightTabCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0826.md#sym-825439)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-825439"></a>

## FInsightTabCommands::RegisterCommands

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 58 · function

```
void FInsightTabCommands::RegisterCommands()
```

AST · строки 58–66

```
60 Вызывает UI_COMMAND(ShowMixesTab, "Mixes", "Toggles visibility of the Mixes tab", EUserInterfaceActionType::Check, FInputChord())
61 Вызывает UI_COMMAND(ShowActionsTab, "Actions", "Toggles visibility of the Actions tab", EUserInterfaceActionType::Check, FInputChord())
62 Вызывает UI_COMMAND(ShowJobBatchesTab, "JobBatches", "Toggles visibility of the JobBatches tab", EUserInterfaceActionType::Check, FInputChord())
63 Вызывает UI_COMMAND(ShowResourcesTab, "Resources", "Toggles visibility of the Resources tab", EUserInterfaceActionType::Check, FInputChord())
64 Вызывает UI_COMMAND(ShowDevicesTab, "Devices", "Toggles visibility of the Devices tab", EUserInterfaceActionType::Check, FInputChord())
65 Вызывает UI_COMMAND(ShowInspectorTab, "Inspector", "Toggles visibility of the Inspector tab", EUserInterfaceActionType::Check, FInputChord())
```

<a id="sym-825440"></a>

## FTextureGraphInsightEditorModule::StartupModule

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 68 · function

```
void FTextureGraphInsightEditorModule::StartupModule()
```

AST · строки 68–96

```
72 Вызывает FTextureGraphInsightEditorStyle::Initialize()
73 Вызывает FTextureGraphInsightEditorStyle::ReloadTextures()
75 Вызывает FTextureGraphInsightEditorCommands::Register()
77 Записывает в Commands значение MakeShareable(new FUICommandList)
86 Вызывает FInsightTabCommands::Register()
88 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TextureGraphInsightEditorTabName, FOnSpawnTab::CreateRaw(this, &FTextureGraphInsightEditorModule::OnSpawnPluginTab)) .SetDisplayName(LOCTEXT("FTextureGraphInsightEditorTabTitle", "TextureGraph Insight")) .SetMenuType(ETabSpawnerMenuType::Hidden)
94 Записывает в _tickDelegate значение FTickerDelegate::CreateRaw(this, &FTextureGraphInsightEditorModule::Tick)
95 Записывает в _tickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(_tickDelegate)
```

<a id="sym-825441"></a>

## FTextureGraphInsightEditorModule::ShutdownModule

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 98 · function

```
void FTextureGraphInsightEditorModule::ShutdownModule()
```

AST · строки 98–116

```
103 Вызывает FTSTicker::RemoveTicker(_tickDelegateHandle)
105 Вызывает UToolMenus::UnRegisterStartupCallback(this)
107 Вызывает UToolMenus::UnregisterOwner(this)
109 Вызывает TextureGraphInsight::Destroy()
111 Вызывает FTextureGraphInsightEditorStyle::Shutdown()
113 Вызывает FTextureGraphInsightEditorCommands::Unregister()
115 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TextureGraphInsightEditorTabName)
```

<a id="sym-825442"></a>

## FTextureGraphInsightEditorModule::Tick

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 117 · function

```
bool FTextureGraphInsightEditorModule::Tick(float DeltaTime)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–120

```
119 Возвращает true
```

<a id="sym-825443"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 121 · function

```
TSharedRef<SDockTab> FTextureGraphInsightEditorModule::OnSpawnPluginTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 121–381

```
124 Если (TextureGraphInsight::Instance())
126   Вызывает TextureGraphInsight::Destroy()
128 Вызывает TextureGraphInsight::Create()
131 Объявляет — const TSharedRef<SDockTab> NomadTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(NSLOCTEXT("TextureGraphInsight", "TextureGraph Insight", "TextureGraph Insight"));
135 Если (!TabManager.IsValid())
137   Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(NomadTab)
139   Вызывает TabManager->SetOnPersistLayout( FTabManager::FOnPersistLayout::CreateStatic( [](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } } ) )
151 Иначе
153   Вызывает ensure(Layout.IsValid())
156 Объявляет — TWeakPtr<FTabManager> tabManagerWeak = TabManager;
160 Вызывает NomadTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateStatic( [](TSharedRef<SDockTab> Self, TWeakPtr<FTabManager> InTabManager) { TSharedPtr<FTabManager> OwningTabManager = InTabManager.Pin(); if (OwningTabManager.IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, OwningTabManager->PersistLayout()); OwningTabManager->CloseAllAreas(); } } , tabManagerWeak ))
173 Если (!Layout.IsValid())
175   Вызывает TabManager->RegisterTabSpawner(TextureGraphInsightEditorTabName_Mixes, FOnSpawnTab::CreateStatic( [](const FSpawnTabArgs&)->TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleMixes", "TextureGraph Assets")) [ SNew(STextureGraphInsightMixListView) ]; }))
185   Вызывает TabManager->RegisterTabSpawner(TextureGraphInsightEditorTabName_Actions, FOnSpawnTab::CreateStatic( [](const FSpawnTabArgs&)->TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleAction", "TextureGraph Actions")) [ SNew(STextureGraphInsightActionView) ]; }))
195   Вызывает TabManager->RegisterTabSpawner(TextureGraphInsightEditorTabName_JobBatches, FOnSpawnTab::CreateStatic( [](const FSpawnTabArgs&)->TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleJobBatches", "TextureGraph Jobs & Batches")) [ SNew(STextureGraphInsightSessionView) ]; }))
205   Вызывает TabManager->RegisterTabSpawner(TextureGraphInsightEditorTabName_Resources, FOnSpawnTab::CreateStatic( [](const FSpawnTabArgs&)->TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleResources", "TextureGraph Resources")) [ SNew(STextureGraphInsightResourceView) ]; }))
215   Вызывает TabManager->RegisterTabSpawner(TextureGraphInsightEditorTabName_Devices, FOnSpawnTab::CreateStatic( [](const FSpawnTabArgs&)->TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleDevices", "TextureGraph Devices")) [ SNew(STextureGraphInsightDeviceListView) ]; }))
225   Вызывает TabManager->RegisterTabSpawner(TextureGraphInsightEditorTabName_Inspector, FOnSpawnTab::CreateStatic( [](const FSpawnTabArgs&)->TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleInspector", "TextureGraph Inspector")) [ SNew(STextureGraphInsightInspectorView) ]; }))
236   Записывает в Layout значение FTabManager::NewLayout("Standalone_TextureGraphInsight_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.4f) ->SetHideTabWell(true) ->AddTab(TextureGraphInsightEditorTabName_Mixes, ETabState::OpenedTab) ->AddTab(TextureGraphInsightEditorTabName_Actions, ETabState::OpenedTab) ->AddTab(TextureGraphInsightEditorTabName_JobBatches, ETabState::OpenedTab) ->AddTab(TextureGraphInsightEditorTabName_Resources, ETabState::OpenedTab) ->AddTab(TextureGraphInsightEditorTabName_Devices, ETabState::OpenedTab) ->SetForegroundTab(TextureGraphInsightEditorTabName_JobBatches) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.4f) ->SetHideTabWell(true) ->AddTab(TextureGraphInsightEditorTabName_Inspector, ETabState::OpenedTab) ->SetForegroundTab(TextureGraphInsightEditorTabName_Inspector) ) )
264 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout.ToSharedRef())
266 Объявляет — TSharedRef<SWidget> TabContents = TabManager->RestoreFrom(Layout.ToSharedRef(), TSharedPtr<SWindow>()).ToSharedRef();
270 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShareable(new FUICommandList());
272 Объявляет — TWeakPtr<FTabManager> DebuggingToolsManagerWeak = TabManager;
274 Объявляет — const auto ToggleTabVisibility = [](TWeakPtr<FTabManager> InTabManagerWeak, FName InTabName) { TSharedPtr<FTabManager> InDebuggingToolsManager = InTabManagerWeak.Pin(); if (InDebuggingToolsManager.IsValid()) { TSharedPtr<SDockTab> ExistingTab = InDebuggingToolsManager->FindExistingLiveTab(InTabName); if (ExistingTab.IsValid()) { ExistingTab->RequestCloseTab(); } else { InDebuggingToolsManager->TryInvokeTab(InTabName); } } };
291 Объявляет — const auto IsTabVisible = [](TWeakPtr<FTabManager> InTabManagerWeak, FName InTabName) { TSharedPtr<FTabManager> InDebuggingToolsManager = InTabManagerWeak.Pin(); if (InDebuggingToolsManager.IsValid()) { return InDebuggingToolsManager->FindExistingLiveTab(InTabName).IsValid(); } return false; };
301 Объявляет — const auto ActionMapperToCommandList = [&](TSharedPtr<FUICommandInfo> command, const FName name) { CommandList->MapAction( command, FExecuteAction::CreateStatic( ToggleTabVisibility, DebuggingToolsManagerWeak, name ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, DebuggingToolsManagerWeak, name ) ); };
321 Вызывает ActionMapperToCommandList(FInsightTabCommands::Get().ShowMixesTab, TextureGraphInsightEditorTabName_Mixes)
322 Вызывает ActionMapperToCommandList(FInsightTabCommands::Get().ShowActionsTab, TextureGraphInsightEditorTabName_Actions)
323 Вызывает ActionMapperToCommandList(FInsightTabCommands::Get().ShowJobBatchesTab, TextureGraphInsightEditorTabName_JobBatches)
324 Вызывает ActionMapperToCommandList(FInsightTabCommands::Get().ShowResourcesTab, TextureGraphInsightEditorTabName_Resources)
325 Вызывает ActionMapperToCommandList(FInsightTabCommands::Get().ShowDevicesTab, TextureGraphInsightEditorTabName_Devices)
326 Вызывает ActionMapperToCommandList(FInsightTabCommands::Get().ShowInspectorTab, TextureGraphInsightEditorTabName_Inspector)
329 Объявляет — TWeakPtr<SWidget> OwningWidgetWeak = NomadTab;
330 Вызывает TabContents->SetOnMouseButtonUp( FPointerEventHandler::CreateStatic( []( /** The geometry of the widget*/ const FGeometry&, /** The Mouse Event that we are processing */ const FPointerEvent& PointerEvent, TWeakPtr<SWidget> InOwnerWeak, TSharedPtr<FUICommandList> InCommandList) -> FReply { if (PointerEvent.GetEffectingButton() == EKeys::RightMouseButton) { // if the tab manager is still available then make a context window that allows users to // show and hide tabs: TSharedPtr<SWidget> InOwner = InOwnerWeak.Pin(); if (InOwner.IsValid()) { FMenuBuilder MenuBuilder(true, InCommandList); MenuBuilder.PushCommandList(InCommandList.ToSharedRef()); { MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowMixesTab); MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowActionsTab); MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowJobBatchesTab); MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowResourcesTab); MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowDevicesTab); MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowInspectorTab); } MenuBuilder.PopCommandList(); FWidgetPath WidgetPath = PointerEvent.GetEventPath() != nullptr ? *PointerEvent.GetEventPath() : FWidgetPath(); FSlateApplication::Get().PushMenu(InOwner.ToSharedRef(), WidgetPath, MenuBuilder.MakeWidget(), PointerEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu)); return FReply::Handled(); } } return FReply::Unhandled(); } , OwningWidgetWeak , CommandList ) )
373 Вызывает NomadTab->SetContent( SNew(SBorder) [ TabContents ] )
380 Возвращает NomadTab
```

<a id="sym-825444"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320102

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 142 · function

```
FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320102(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 142–147

```
141 Захват лямбды — []
143 Если (InLayout->GetPrimaryArea().Pin().IsValid())
145   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-825445"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320202

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 162 · function

```
FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320202(TSharedRef<SDockTab> Self, TWeakPtr<FTabManager> InTabManager)
```

Лямбда AST · строки 162–169

```
161 Захват лямбды — []
163 Объявляет — TSharedPtr<FTabManager> OwningTabManager = InTabManager.Pin();
164 Если (OwningTabManager.IsValid())
166   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, OwningTabManager->PersistLayout())
167   Вызывает OwningTabManager->CloseAllAreas()
```

<a id="sym-825446"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320302

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 177 · function

```
TSharedRef<SDockTab> FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320302(const FSpawnTabArgs&)
```

Лямбда AST · строки 177–184

```
176 Захват лямбды — []
178 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleMixes", "TextureGraph Assets")) [ SNew(STextureGraphInsightMixListView) ]
```

<a id="sym-825447"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320402

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 187 · function

```
TSharedRef<SDockTab> FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320402(const FSpawnTabArgs&)
```

Лямбда AST · строки 187–194

```
186 Захват лямбды — []
188 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleAction", "TextureGraph Actions")) [ SNew(STextureGraphInsightActionView) ]
```

<a id="sym-825448"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320502

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 197 · function

```
TSharedRef<SDockTab> FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320502(const FSpawnTabArgs&)
```

Лямбда AST · строки 197–204

```
196 Захват лямбды — []
198 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleJobBatches", "TextureGraph Jobs & Batches")) [ SNew(STextureGraphInsightSessionView) ]
```

<a id="sym-825449"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320602

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 207 · function

```
TSharedRef<SDockTab> FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320602(const FSpawnTabArgs&)
```

Лямбда AST · строки 207–214

```
206 Захват лямбды — []
208 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleResources", "TextureGraph Resources")) [ SNew(STextureGraphInsightResourceView) ]
```

<a id="sym-825450"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320702

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 217 · function

```
TSharedRef<SDockTab> FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320702(const FSpawnTabArgs&)
```

Лямбда AST · строки 217–224

```
216 Захват лямбды — []
218 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleDevices", "TextureGraph Devices")) [ SNew(STextureGraphInsightDeviceListView) ]
```

<a id="sym-825451"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320802

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 227 · function

```
TSharedRef<SDockTab> FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320802(const FSpawnTabArgs&)
```

Лямбда AST · строки 227–234

```
226 Захват лямбды — []
228 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("FTextureGraphInsightEditorTabTitleInspector", "TextureGraph Inspector")) [ SNew(STextureGraphInsightInspectorView) ]
```

<a id="sym-825452"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320902

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 275 · function

```
FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320902(TWeakPtr<FTabManager> InTabManagerWeak, FName InTabName)
```

Лямбда AST · строки 275–289

```
274 Захват лямбды — []
276 Объявляет — TSharedPtr<FTabManager> InDebuggingToolsManager = InTabManagerWeak.Pin();
277 Если (InDebuggingToolsManager.IsValid())
279   Объявляет — TSharedPtr<SDockTab> ExistingTab = InDebuggingToolsManager->FindExistingLiveTab(InTabName);
280   Если (ExistingTab.IsValid())
282     Вызывает ExistingTab->RequestCloseTab()
284   Иначе
286     Вызывает InDebuggingToolsManager->TryInvokeTab(InTabName)
```

<a id="sym-825453"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320a02

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 292 · function

```
FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320a02(TWeakPtr<FTabManager> InTabManagerWeak, FName InTabName)
```

Лямбда AST · строки 292–299

```
291 Захват лямбды — []
293 Объявляет — TSharedPtr<FTabManager> InDebuggingToolsManager = InTabManagerWeak.Pin();
294 Если (InDebuggingToolsManager.IsValid())
296   Возвращает InDebuggingToolsManager->FindExistingLiveTab(InTabName).IsValid()
298 Возвращает false
```

<a id="sym-825454"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320b02

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 302 · function

```
FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320b02(TSharedPtr<FUICommandInfo> command, const FName name)
```

Лямбда AST · строки 302–319

```
301 Захват лямбды — [&]
303 Вызывает CommandList->MapAction( command, FExecuteAction::CreateStatic( ToggleTabVisibility, DebuggingToolsManagerWeak, name ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, DebuggingToolsManagerWeak, name ) )
```

<a id="sym-825455"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320b02::__anone93b3b320c02

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 311 · function

```
FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320b02::__anone93b3b320c02()
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — []
311 Возвращает true
```

<a id="sym-825456"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320d02

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 338 · function

```
FReply FTextureGraphInsightEditorModule::OnSpawnPluginTab::__anone93b3b320d02( const FGeometry&, const FPointerEvent& PointerEvent, TWeakPtr<SWidget> InOwnerWeak, TSharedPtr<FUICommandList> InCommandList)
```

Лямбда AST · строки 338–367

```
332 Захват лямбды — []
339 Если (PointerEvent.GetEffectingButton() == EKeys::RightMouseButton)
343   Объявляет — TSharedPtr<SWidget> InOwner = InOwnerWeak.Pin();
344   Если (InOwner.IsValid())
346     Объявляет — FMenuBuilder MenuBuilder(true, InCommandList);
348     Вызывает MenuBuilder.PushCommandList(InCommandList.ToSharedRef())
350     Вызывает MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowMixesTab)
351     Вызывает MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowActionsTab)
352     Вызывает MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowJobBatchesTab)
353     Вызывает MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowResourcesTab)
354     Вызывает MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowDevicesTab)
355     Вызывает MenuBuilder.AddMenuEntry(FInsightTabCommands::Get().ShowInspectorTab)
357     Вызывает MenuBuilder.PopCommandList()
359     Объявляет — FWidgetPath WidgetPath = PointerEvent.GetEventPath() != nullptr ? *PointerEvent.GetEventPath() : FWidgetPath();
360     Вызывает FSlateApplication::Get().PushMenu(InOwner.ToSharedRef(), WidgetPath, MenuBuilder.MakeWidget(), PointerEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
362     Возвращает FReply::Handled()
366 Возвращает FReply::Unhandled()
```

<a id="sym-825457"></a>

## FTextureGraphInsightEditorModule::PluginButtonClicked

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 383 · function

```
void FTextureGraphInsightEditorModule::PluginButtonClicked()
```

AST · строки 383–386

```
385 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TextureGraphInsightEditorTabName)
```

<a id="sym-825458"></a>

## FTextureGraphInsightEditorModule::RegisterMenus

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditor.cpp, строка 388 · function

```
void FTextureGraphInsightEditorModule::RegisterMenus()
```

AST · строки 388–411

```
389 Пустое тело функции.
```

<a id="sym-825459"></a>

## FTextureGraphInsightEditorCommands::RegisterCommands

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditorCommands.cpp, строка 7 · function

```
void FTextureGraphInsightEditorCommands::RegisterCommands()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-825460"></a>

## FTextureGraphInsightEditorStyle::Initialize

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditorStyle.cpp, строка 14 · function

```
void FTextureGraphInsightEditorStyle::Initialize()
```

AST · строки 14–21

```
16 Если (!StyleInstance.IsValid())
18   Записывает в StyleInstance значение Create()
19   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-825461"></a>

## FTextureGraphInsightEditorStyle::Shutdown

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditorStyle.cpp, строка 23 · function

```
void FTextureGraphInsightEditorStyle::Shutdown()
```

AST · строки 23–28

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
26 Вызывает ensure(StyleInstance.IsUnique())
27 Вызывает StyleInstance.Reset()
```

<a id="sym-825462"></a>

## FTextureGraphInsightEditorStyle::GetStyleSetName

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditorStyle.cpp, строка 30 · function

```
FName FTextureGraphInsightEditorStyle::GetStyleSetName()
```

AST · строки 30–34

```
32 Объявляет — static FName StyleSetName(TEXT("TextureGraphInsightEditorStyle"));
33 Возвращает StyleSetName
```

<a id="sym-825463"></a>

## FTextureGraphInsightEditorStyle::Create

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditorStyle.cpp, строка 40 · function

```
TSharedRef<FSlateStyleSet> FTextureGraphInsightEditorStyle::Create()
```

AST · строки 40–48

```
42 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("TextureGraphInsightEditorStyle"));
43 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("TextureGraph")->GetBaseDir() / TEXT("Resources"))
45 Вызывает Style->Set("TextureGraphInsightEditor.OpenPluginWindow", new IMAGE_BRUSH(TEXT("texturegraph_insight_icon_40x"), Icon40x40))
47 Возвращает Style
```

<a id="sym-825464"></a>

## FTextureGraphInsightEditorStyle::ReloadTextures

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditorStyle.cpp, строка 50 · function

```
void FTextureGraphInsightEditorStyle::ReloadTextures()
```

AST · строки 50–56

```
52 Если (FSlateApplication::IsInitialized())
54   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-825465"></a>

## FTextureGraphInsightEditorStyle::Get

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Private/TextureGraphInsightEditorStyle.cpp, строка 58 · function

```
const ISlateStyle & FTextureGraphInsightEditorStyle::Get()
```

Границы Ctags · строки 58–61

```
60 Возвращает *StyleInstance
```

<a id="sym-825466"></a>

## FTextureGraphInsightEditorModule::StartupModule

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditor.h, строка 17 · prototype

```
void FTextureGraphInsightEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0826.md#sym-825440)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-825467"></a>

## FTextureGraphInsightEditorModule::ShutdownModule

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditor.h, строка 18 · prototype

```
void FTextureGraphInsightEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0826.md#sym-825441)

<a id="sym-825468"></a>

## FTextureGraphInsightEditorModule::Tick

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditor.h, строка 20 · prototype

```
bool FTextureGraphInsightEditorModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0826.md#sym-825442)

<a id="sym-825469"></a>

## FTextureGraphInsightEditorModule::PluginButtonClicked

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditor.h, строка 22 · prototype

```
void FTextureGraphInsightEditorModule::PluginButtonClicked()
```

[Разбор связанной реализации](symbols-0826.md#sym-825457)

Комментарий исходника

```
This function will be bound to Command (by default it will bring up plugin window)
```

<a id="sym-825470"></a>

## FTextureGraphInsightEditorModule::RegisterMenus

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditor.h, строка 25 · prototype

```
void FTextureGraphInsightEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0826.md#sym-825458)

<a id="sym-825471"></a>

## FTextureGraphInsightEditorModule::OnSpawnPluginTab

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditor.h, строка 26 · prototype

```
TSharedRef<class SDockTab> FTextureGraphInsightEditorModule::OnSpawnPluginTab(const class FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0826.md#sym-825443)

<a id="sym-825472"></a>

## FTextureGraphInsightEditorCommands::FTextureGraphInsightEditorCommands

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditorCommands.h, строка 13 · function

```
FTextureGraphInsightEditorCommands::FTextureGraphInsightEditorCommands()
```

AST · строки 13–16

```
14 Инициализирует — : TCommands<FTextureGraphInsightEditorCommands>(TEXT("TextureGraphInsightEditor"), NSLOCTEXT("Contexts", "TextureGraphInsightEditor", "TextureGraphInsightEditor Plugin"), NAME_None, FTextureGraphInsightEditorStyle::GetStyleSetName())
15 Пустое тело функции.
```

<a id="sym-825473"></a>

## FTextureGraphInsightEditorCommands::RegisterCommands

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditorCommands.h, строка 19 · prototype

```
void FTextureGraphInsightEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0826.md#sym-825459)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-825474"></a>

## FTextureGraphInsightEditorStyle::Initialize

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditorStyle.h, строка 13 · prototype

```
void FTextureGraphInsightEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0826.md#sym-825460)

<a id="sym-825475"></a>

## FTextureGraphInsightEditorStyle::Shutdown

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditorStyle.h, строка 15 · prototype

```
void FTextureGraphInsightEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0826.md#sym-825461)

<a id="sym-825476"></a>

## FTextureGraphInsightEditorStyle::ReloadTextures

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditorStyle.h, строка 18 · prototype

```
void FTextureGraphInsightEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0826.md#sym-825464)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-825477"></a>

## FTextureGraphInsightEditorStyle::Get

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditorStyle.h, строка 21 · prototype

```
const ISlateStyle & FTextureGraphInsightEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0826.md#sym-825465)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-825478"></a>

## FTextureGraphInsightEditorStyle::GetStyleSetName

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditorStyle.h, строка 23 · prototype

```
FName FTextureGraphInsightEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0826.md#sym-825462)

<a id="sym-825479"></a>

## FTextureGraphInsightEditorStyle::Create

Plugins/TextureGraph/Source/TextureGraphInsightEditor/Public/TextureGraphInsightEditorStyle.h, строка 27 · prototype

```
TSharedRef<class FSlateStyleSet> FTextureGraphInsightEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0826.md#sym-825463)

<a id="sym-825480"></a>

## cti::continuable_base::continuable_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 110 · function

```
cti::continuable_base::continuable_base(Data data,ownership ownership)
```

AST · строки 110–112

```
111 Инициализирует — : data_(std::move(data)) , ownership_(std::move(ownership))
112 Пустое тело функции.
```

<a id="sym-825481"></a>

## cti::continuable_base::continuable_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 116 · function

```
cti::continuable_base::continuable_base(Data data)
```

AST · строки 116–117

```
117 Инициализирует — : data_(std::move(data))
117 Пустое тело функции.
```

<a id="sym-825482"></a>

## cti::continuable_base::continuable_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 125 · function

```
cti::continuable_base::continuable_base(OtherData && data)
```

AST · строки 125–129

```
126 Инициализирует — : data_( detail::base::proxy_continuable<Annotation, detail::traits::unrefcv_t<OtherData>>( std::forward<OtherData>(data)))
129 Пустое тело функции.
```

<a id="sym-825483"></a>

## cti::continuable_base::continuable_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 139 · function

```
cti::continuable_base::continuable_base(continuable_base<OData,Annotation> && other)
```

AST · строки 139–140

```
140 Инициализирует — : data_(std::move(other).consume())
140 Пустое тело функции.
```

<a id="sym-825484"></a>

## cti::continuable_base::continuable_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 148 · function

```
cti::continuable_base::continuable_base(continuable_base<OData,OAnnotation> && other)
```

AST · строки 148–149

```
149 Инициализирует — : continuable_base(std::move(other).finish().consume())
149 Пустое тело функции.
```

<a id="sym-825485"></a>

## cti::continuable_base::continuable_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 152 · prototype

```
cti::continuable_base::continuable_base(continuable_base &&)
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825486"></a>

## cti::continuable_base::continuable_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 153 · prototype

```
cti::continuable_base::continuable_base(continuable_base const &)
```

Явное объявление · строки 153–153

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825487"></a>

## cti::continuable_base::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 155 · prototype

```
continuable_base & cti::continuable_base::operator =(continuable_base &&)
```

Явное объявление · строки 155–155

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825488"></a>

## cti::continuable_base::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 156 · prototype

```
continuable_base & cti::continuable_base::operator =(continuable_base const &)
```

Явное объявление · строки 156–156

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825489"></a>

## cti::continuable_base::~continuable_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 169 · function

```
cti::continuable_base::~continuable_base()
```

AST · строки 169–175

```
170 Если (ownership_.is_acquired() && !ownership_.is_frozen())
171   Вызывает std::move(*this).done()
173 Вызывает assert((!ownership_.is_acquired() || ownership_.is_frozen()) && "Ownership should be released!")
```

<a id="sym-825490"></a>

## cti::continuable_base::then

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 275 · function

```
auto cti::continuable_base::then(T && callback,E && executor=detail::types::this_thread_executor_tag{})
```

AST · строки 275–281

```
277 Возвращает detail::base::chain_continuation<detail::base::handle_results::yes, detail::base::handle_errors::no>( std::move(*this).finish(), std::forward<T>(callback), std::forward<E>(executor))
```

<a id="sym-825491"></a>

## cti::continuable_base::then

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 303 · function

```
auto cti::continuable_base::then(continuable_base<OData,OAnnotation> && continuation)
```

AST · строки 303–306

```
304 Возвращает std::move(*this).then( detail::base::wrap_continuation(std::move(continuation).finish()))
```

<a id="sym-825492"></a>

## cti::continuable_base::fail

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 365 · function

```
auto cti::continuable_base::fail(T && callback,E && executor=detail::types::this_thread_executor_tag{})
```

AST · строки 365–372

```
367 Возвращает detail::base::chain_continuation< detail::base::handle_results::no, detail::base::handle_errors::forward>( std::move(*this).finish(), detail::base::strip_exception_arg(std::forward<T>(callback)), std::forward<E>(executor))
```

<a id="sym-825493"></a>

## cti::continuable_base::fail

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 391 · function

```
auto cti::continuable_base::fail(continuable_base<OData,OAnnotation> && continuation)
```

AST · строки 391–397

```
392 Возвращает std::move(*this) // .fail([continuation = std::move(continuation).freeze()] // (exception_t) mutable { std::move(continuation).done(); // })
```

<a id="sym-825494"></a>

## cti::continuable_base::fail::__anon572580c30102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 394 · function

```
cti::continuable_base::fail::__anon572580c30102(exception_t)
```

Лямбда AST · строки 394–396

```
393 Захват лямбды — [continuation = std::move(continuation).freeze()]
395 Вызывает std::move(continuation).done()
```

<a id="sym-825495"></a>

## cti::continuable_base::next

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 427 · function

```
auto cti::continuable_base::next(T && callback,E && executor=detail::types::this_thread_executor_tag{})
```

AST · строки 427–434

```
429 Возвращает detail::base::chain_continuation< detail::base::handle_results::yes, detail::base::handle_errors::forward>(std::move(*this).finish(), std::forward<T>(callback), std::forward<E>(executor))
```

<a id="sym-825496"></a>

## cti::continuable_base::via

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 443 · function

```
auto cti::continuable_base::via(E && executor)
```

AST · строки 443–449

```
444 Возвращает std::move(*this).next( [](auto&&... args) { return make_result(std::forward<decltype(args)>(args)...); }, std::forward<E>(executor))
```

<a id="sym-825497"></a>

## cti::continuable_base::via::__anon572580c30202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 445 · function

```
cti::continuable_base::via::__anon572580c30202(auto&&... args)
```

Лямбда AST · строки 445–447

```
445 Захват лямбды — []
446 Возвращает make_result(std::forward<decltype(args)>(args)...)
```

<a id="sym-825498"></a>

## cti::continuable_base::as

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 465 · function

```
auto cti::continuable_base::as()
```

AST · строки 465–467

```
466 Возвращает std::move(*this).then(detail::base::convert_to<Args...>{})
```

<a id="sym-825499"></a>

## cti::continuable_base::apply

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 479 · function

```
auto cti::continuable_base::apply(T && transform)
```

AST · строки 479–481

```
480 Возвращает std::forward<T>(transform)(std::move(*this).finish())
```

<a id="sym-825500"></a>

## cti::continuable_base::operator |

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 492 · function

```
auto cti::continuable_base::operator |(T && right)
```

AST · строки 492–494

```
493 Возвращает std::move(*this).then(std::forward<T>(right))
```

<a id="sym-825501"></a>

## cti::continuable_base::operator &&

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 531 · function

```
auto cti::continuable_base::operator &&(continuable_base<OData,OAnnotation> && right)
```

AST · строки 531–535

```
532 Возвращает detail::connection::connect( detail::connection::connection_strategy_all_tag{}, std::move(*this), std::move(right))
```

<a id="sym-825502"></a>

## cti::continuable_base::operator ||

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 569 · function

```
auto cti::continuable_base::operator ||(continuable_base<OData,OAnnotation> && right)
```

AST · строки 569–573

```
570 Возвращает detail::connection::connect( detail::connection::connection_strategy_any_tag{}, std::move(*this), std::move(right))
```

<a id="sym-825503"></a>

## cti::continuable_base::operator >>

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 598 · function

```
auto cti::continuable_base::operator >>(continuable_base<OData,OAnnotation> && right)
```

AST · строки 598–601

```
599 Возвращает detail::connection::seq::sequential_connect(std::move(*this), std::move(right))
```

<a id="sym-825504"></a>

## cti::continuable_base::done

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 613 · function

```
void cti::continuable_base::done()
```

AST · строки 613–615

```
614 Вызывает detail::base::finalize_continuation(std::move(*this).finish())
```

<a id="sym-825505"></a>

## cti::continuable_base::finish

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 641 · function

```
auto cti::continuable_base::finish()
```

AST · строки 641–643

```
642 Возвращает annotation_trait::finish(std::move(*this))
```

<a id="sym-825506"></a>

## cti::continuable_base::is_ready

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 649 · function

```
bool cti::continuable_base::is_ready() const
```

Возвращает результат annotation_trait::is_ready с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–651

```
650 Возвращает annotation_trait::is_ready(*this)
```

<a id="sym-825507"></a>

## cti::continuable_base::unpack

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 668 · function

```
auto cti::continuable_base::unpack()
```

AST · строки 668–672

```
669 Вызывает assert(ownership_.is_acquired())
670 Вызывает assert(is_ready())
671 Возвращает detail::base::attorney::query(std::move(*this).finish())
```

<a id="sym-825508"></a>

## cti::continuable_base::is_frozen

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 684 · function

```
bool cti::continuable_base::is_frozen() const
```

AST · строки 684–687

```
685 Вызывает assert_acquired()
686 Возвращает ownership_.is_frozen()
```

<a id="sym-825509"></a>

## cti::continuable_base::freeze

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 705 · function

```
continuable_base & cti::continuable_base::freeze(bool enabled=true)
```

Границы Ctags · строки 705–708

```
706 Вызывает ownership_.freeze(enabled)
707 Возвращает *this
```

<a id="sym-825510"></a>

## cti::continuable_base::freeze

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 711 · function

```
continuable_base && cti::continuable_base::freeze(bool enabled=true)
```

Границы Ctags · строки 711–714

```
712 Вызывает ownership_.freeze(enabled)
713 Возвращает std::move(*this)
```

<a id="sym-825511"></a>

## cti::continuable_base::operator co_await

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 779 · function

```
auto cti::continuable_base::operator co_await()
```

AST · строки 779–781

```
780 Возвращает detail::awaiting::create_awaiter(std::move(*this).finish())
```

<a id="sym-825512"></a>

## cti::continuable_base::release

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 787 · function

```
void cti::continuable_base::release()
```

Передаёт управление ownership_.release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 787–789

```
788 Вызывает ownership_.release()
```

<a id="sym-825513"></a>

## cti::continuable_base::consume

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 791 · function

```
Data && cti::continuable_base::consume()
```

Границы Ctags · строки 791–795

```
792 Вызывает assert_acquired()
793 Вызывает release()
794 Возвращает std::move(data_)
```

<a id="sym-825514"></a>

## cti::continuable_base::assert_acquired

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 797 · function

```
void cti::continuable_base::assert_acquired() const
```

AST · строки 797–799

```
798 Вызывает assert(ownership_.is_acquired() && "Tried to use a released continuable!")
```

<a id="sym-825515"></a>

## cti::make_continuable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 888 · function

```
auto cti::make_continuable(Continuation && continuation)
```

AST с фрагментами · строки 888–899

```
889 Операция — static_assert(sizeof...(Args) > 0, "Since version 3.0.0 make_continuable requires an exact " "signature! If you did intend to create a void continuable " "use make_continuable<void>(...). Continuables with an exact " "signature may be created through make_continuable<Args...>.");
895 Возвращает detail::base::attorney::create_from( std::forward<Continuation>(continuation), typename detail::hints::from_args<Args...>::type{}, detail::util::ownership{})
```

<a id="sym-825516"></a>

## cti::make_ready_continuable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 912 · function

```
auto cti::make_ready_continuable(Args &&...args)
```

AST · строки 912–919

```
913 Возвращает detail::base::attorney::create_from_raw( detail::base::ready_continuation<detail::traits::unrefcv_t<Args>...>( result<detail::traits::unrefcv_t<Args>...>::from( std::forward<Args>(args)...)), detail::identity<detail::traits::unrefcv_t<Args>...>{}, detail::util::ownership{})
```

<a id="sym-825517"></a>

## cti::make_exceptional_continuable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 935 · function

```
auto cti::make_exceptional_continuable(Exception && exception)
```

AST · строки 935–947

```
936 Операция — static_assert(sizeof...(Args) > 0, "Requires at least one type for the fake signature!");
939 Операция — using hint_t = typename detail::hints::from_args<Args...>::type;
940 Операция — using ready_continuation_t = typename detail::base:: ready_continuation_from_hint<hint_t>::type;
942 Операция — using result_t = typename detail::base::result_from_hint<hint_t>::type;
943 Возвращает detail::base::attorney::create_from_raw( ready_continuation_t(result_t::from(exception_arg_t{}, std::forward<Exception>(exception))), hint_t{}, detail::util::ownership{})
```

<a id="sym-825518"></a>

## cti::make_cancelling_continuable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 976 · function

```
auto cti::make_cancelling_continuable()
```

AST · строки 976–981

```
977 Операция — static_assert(sizeof...(Signature) > 0, "Requires at least one type for the fake signature!");
980 Возвращает make_exceptional_continuable<Signature...>(exception_t{})
```

<a id="sym-825519"></a>

## cti::make_plain

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 1006 · function

```
auto cti::make_plain(T && value)
```

AST · строки 1006–1008

```
1007 Возвращает plain_t<detail::traits::unrefcv_t<T>>(std::forward<T>(value))
```

<a id="sym-825520"></a>

## cti::recover

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 1045 · function

```
result<detail::traits::unrefcv_t<Args>...> cti::recover(Args &&...args)
```

AST · строки 1045–1047

```
1046 Возвращает make_result(std::forward<Args>(args)...)
```

<a id="sym-825521"></a>

## cti::rethrow

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 1085 · function

```
exceptional_result cti::rethrow(exception_t exception)
```

AST · строки 1085–1088

```
1087 Возвращает exceptional_result{std::move(exception)}
```

<a id="sym-825522"></a>

## cti::cancel

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 1125 · function

```
cancellation_result cti::cancel()
```

AST · строки 1125–1127

```
1126 Возвращает {}
```

<a id="sym-825523"></a>

## cti::stop

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-base.hpp, строка 1134 · function

```
empty_result cti::stop()
```

AST · строки 1134–1136

```
1135 Возвращает {}
```

<a id="sym-825524"></a>

## cti::when_all

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-connections.hpp, строка 78 · function

```
auto cti::when_all(Args &&...args)
```

AST · строки 78–82

```
79 Возвращает detail::connection::apply_connection( detail::connection::connection_strategy_all_tag{}, std::forward<Args>(args)...)
```

<a id="sym-825525"></a>

## cti::when_all

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-connections.hpp, строка 115 · function

```
auto cti::when_all(Iterator begin,Iterator end)
```

AST · строки 115–117

```
116 Возвращает when_all(detail::range::persist_range(begin, end))
```

<a id="sym-825526"></a>

## cti::when_seq

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-connections.hpp, строка 147 · function

```
auto cti::when_seq(Args &&...args)
```

AST · строки 147–151

```
148 Возвращает detail::connection::apply_connection( detail::connection::connection_strategy_seq_tag{}, std::forward<Args>(args)...)
```

<a id="sym-825527"></a>

## cti::when_seq

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-connections.hpp, строка 184 · function

```
auto cti::when_seq(Iterator begin,Iterator end)
```

AST · строки 184–186

```
185 Возвращает when_seq(detail::range::persist_range(begin, end))
```

<a id="sym-825528"></a>

## cti::when_any

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-connections.hpp, строка 215 · function

```
auto cti::when_any(Args &&...args)
```

AST · строки 215–219

```
216 Возвращает detail::connection::apply_connection( detail::connection::connection_strategy_any_tag{}, std::forward<Args>(args)...)
```

<a id="sym-825529"></a>

## cti::when_any

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-connections.hpp, строка 252 · function

```
auto cti::when_any(Iterator begin,Iterator end)
```

AST · строки 252–254

```
253 Возвращает when_any(detail::range::persist_range(begin, end))
```

<a id="sym-825530"></a>

## cti::populate

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-connections.hpp, строка 290 · function

```
C<std::decay_t<First>,std::allocator<std::decay_t<First>>> cti::populate(First && first,Args &&...args)
```

AST · строки 290–297

```
291 Объявляет — C<std::decay_t<First>, std::allocator<std::decay_t<First>>> container;
292 Вызывает container.reserve(1 + sizeof...(Args))
293 Вызывает container.emplace_back(std::forward<First>(first))
294 Операция — (void)std::initializer_list<int>{ 0, ((void)container.emplace_back(std::forward<Args>(args)), 0)...}
296 Возвращает container
```

<a id="sym-825531"></a>

## cti::promise_base::promise_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 79 · prototype

```
cti::promise_base::promise_base()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825532"></a>

## cti::promise_base::promise_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 81 · function

```
cti::promise_base::promise_base(Data data)
```

AST · строки 81–82

```
81 Инициализирует — : data_(std::move(data))
81 Пустое тело функции.
```

<a id="sym-825533"></a>

## cti::promise_base::promise_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 85 · prototype

```
cti::promise_base::promise_base(promise_base &&)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825534"></a>

## cti::promise_base::promise_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 86 · prototype

```
cti::promise_base::promise_base(promise_base const &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825535"></a>

## cti::promise_base::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 88 · prototype

```
promise_base & cti::promise_base::operator =(promise_base &&)
```

Явное объявление · строки 88–88

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825536"></a>

## cti::promise_base::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 89 · prototype

```
promise_base & cti::promise_base::operator =(promise_base const &)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825537"></a>

## cti::promise_base::promise_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 96 · function

```
cti::promise_base::promise_base(OData && data)
```

AST · строки 96–97

```
96 Инициализирует — : data_(std::forward<OData>(data))
96 Пустое тело функции.
```

<a id="sym-825538"></a>

## cti::promise_base::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 103 · function

```
promise_base & cti::promise_base::operator =(OData && data)
```

Границы Ctags · строки 103–106

```
104 Записывает в data_ значение std::forward<OData>(data)
105 Возвращает *this
```

<a id="sym-825539"></a>

## cti::promise_base::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 121 · function

```
void cti::promise_base::operator ()(Args...args)
```

AST · строки 121–125

```
122 Вызывает assert(data_)
123 Вызывает std::move(data_)(std::move(args)...)
124 Записывает в data_ значение nullptr
```

<a id="sym-825540"></a>

## cti::promise_base::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 139 · function

```
void cti::promise_base::operator ()(exception_arg_t tag,exception_t exception)
```

AST · строки 139–143

```
140 Вызывает assert(data_)
141 Вызывает std::move(data_)(tag, std::move(exception))
142 Записывает в data_ значение nullptr
```

<a id="sym-825541"></a>

## cti::promise_base::set_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 158 · function

```
void cti::promise_base::set_value(Args...args)
```

AST · строки 158–162

```
160 Вызывает std::move(data_)(std::move(args)...)
161 Записывает в data_ значение nullptr
```

<a id="sym-825542"></a>

## cti::promise_base::set_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 177 · function

```
void cti::promise_base::set_exception(exception_t exception)
```

AST · строки 177–181

```
178 Вызывает assert(data_)
179 Вызывает std::move(data_)(exception_arg_t{}, std::move(exception))
180 Записывает в data_ значение nullptr
```

<a id="sym-825543"></a>

## cti::promise_base::set_canceled

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 197 · function

```
void cti::promise_base::set_canceled()
```

AST · строки 197–201

```
198 Вызывает assert(data_)
199 Вызывает std::move(data_)(exception_arg_t{}, exception_t{})
200 Записывает в data_ значение nullptr
```

<a id="sym-825544"></a>

## cti::promise_base::operator bool

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promise-base.hpp, строка 208 · function

```
cti::promise_base::operator bool() const
```

Возвращает результат bool с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 208–210

```
209 Возвращает bool(data_)
```

<a id="sym-825545"></a>

## cti::promisify::from

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promisify.hpp, строка 80 · function

```
auto cti::promisify::from(Callable && callable,Args &&...args)
```

AST · строки 80–84

```
81 Возвращает helper::template from(detail::convert::default_resolver(), std::forward<Callable>(callable), std::forward<Args>(args)...)
```

<a id="sym-825546"></a>

## cti::promisify::with

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-promisify.hpp, строка 111 · function

```
auto cti::promisify::with(Resolver && resolver,Callable && callable,Args &&...args)
```

AST · строки 111–115

```
112 Возвращает helper::template from(std::forward<Resolver>(resolver), std::forward<Callable>(callable), std::forward<Args>(args)...)
```

<a id="sym-825547"></a>

## cti::exceptional_result::exceptional_result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 81 · prototype

```
cti::exceptional_result::exceptional_result()
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825548"></a>

## cti::exceptional_result::exceptional_result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 82 · prototype

```
cti::exceptional_result::exceptional_result(exceptional_result const &)
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825549"></a>

## cti::exceptional_result::exceptional_result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 83 · prototype

```
cti::exceptional_result::exceptional_result(exceptional_result &&)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825550"></a>

## cti::exceptional_result::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 84 · prototype

```
exceptional_result & cti::exceptional_result::operator =(exceptional_result const &)
```

Явное объявление · строки 84–84

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825551"></a>

## cti::exceptional_result::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 85 · prototype

```
exceptional_result & cti::exceptional_result::operator =(exceptional_result &&)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825552"></a>

## cti::exceptional_result::~exceptional_result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 86 · prototype

```
cti::exceptional_result::~exceptional_result()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825553"></a>

## cti::exceptional_result::exceptional_result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 88 · function

```
cti::exceptional_result::exceptional_result(exception_t exception)
```

AST · строки 88–90

```
90 Инициализирует — : exception_(std::move(exception))
90 Пустое тело функции.
```

<a id="sym-825554"></a>

## cti::exceptional_result::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 92 · function

```
exceptional_result & cti::exceptional_result::operator =(exception_t exception)
```

Границы Ctags · строки 92–96

```
94 Записывает в exception_ значение std::move(exception)
95 Возвращает *this
```

<a id="sym-825555"></a>

## cti::exceptional_result::set_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 99 · function

```
void cti::exceptional_result::set_exception(exception_t exception)
```

AST · строки 99–102

```
101 Записывает в exception_ значение std::move(exception)
```

<a id="sym-825556"></a>

## cti::exceptional_result::get_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 105 · function

```
exception_t & cti::exceptional_result::get_exception()
```

Границы Ctags · строки 105–107

```
106 Возвращает exception_
```

<a id="sym-825557"></a>

## cti::exceptional_result::get_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 109 · function

```
exception_t const & cti::exceptional_result::get_exception() const
```

Границы Ctags · строки 109–111

```
110 Возвращает exception_
```

<a id="sym-825558"></a>

## cti::exceptional_result::get_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 113 · function

```
exception_t && cti::exceptional_result::get_exception()
```

Возвращает результат std::move с аргументами exception_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–115

```
114 Возвращает std::move(exception_)
```

<a id="sym-825559"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 147 · function

```
cti::result::result(detail::init_result_arg_t arg,Args &&...values)
```

AST · строки 147–148

```
148 Инициализирует — : variant_(arg, trait_t::wrap(std::forward<Args>(values)...))
148 Пустое тело функции.
```

<a id="sym-825560"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 149 · function

```
cti::result::result(detail::init_exception_arg_t arg,exception_t exception)
```

AST · строки 149–150

```
150 Инициализирует — : variant_(arg, std::move(exception))
150 Пустое тело функции.
```

<a id="sym-825561"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 157 · function

```
cti::result::result(FirstArg && first,Args &&...values)
```

AST · строки 157–160

```
158 Инициализирует — : variant_(detail::init_result_arg_t{}, trait_t::wrap(std::forward<FirstArg>(first), std::forward<Args>(values)...))
160 Пустое тело функции.
```

<a id="sym-825562"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 162 · prototype

```
cti::result::result()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825563"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 163 · prototype

```
cti::result::result(result const &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825564"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 164 · prototype

```
cti::result::result(result &&)
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825565"></a>

## cti::result::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 165 · prototype

```
result & cti::result::operator =(result const &)
```

Явное объявление · строки 165–165

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825566"></a>

## cti::result::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 166 · prototype

```
result & cti::result::operator =(result &&)
```

Явное объявление · строки 166–166

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825567"></a>

## cti::result::~result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 167 · prototype

```
cti::result::~result()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825568"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 169 · function

```
cti::result::result(exception_t exception)
```

AST · строки 169–170

```
170 Инициализирует — : variant_(detail::init_exception_arg_t{}, std::move(exception))
170 Пустое тело функции.
```

<a id="sym-825569"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 171 · function

```
cti::result::result(empty_result)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-825570"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 172 · function

```
cti::result::result(exceptional_result exceptional_result)
```

AST · строки 172–174

```
173 Инициализирует — : variant_(detail::init_exception_arg_t{}, std::move(exceptional_result.get_exception()))
174 Пустое тело функции.
```

<a id="sym-825571"></a>

## cti::result::result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 175 · function

```
cti::result::result(cancellation_result)
```

AST · строки 175–176

```
176 Инициализирует — : variant_(detail::init_exception_arg_t{}, exception_t{})
176 Пустое тело функции.
```

<a id="sym-825572"></a>

## cti::result::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 178 · function

```
result & cti::result::operator =(empty_result)
```

Границы Ctags · строки 178–181

```
179 Вызывает variant_.set_empty()
180 Возвращает *this
```

<a id="sym-825573"></a>

## cti::result::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 182 · function

```
result & cti::result::operator =(value_placeholder_t value)
```

Границы Ctags · строки 182–185

```
183 Вызывает variant_.set_value(std::move(value))
184 Возвращает *this
```

<a id="sym-825574"></a>

## cti::result::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 186 · function

```
result & cti::result::operator =(exceptional_result exception)
```

Границы Ctags · строки 186–189

```
187 Вызывает variant_.set_exception(std::move(exception.get_exception()))
188 Возвращает *this
```

<a id="sym-825575"></a>

## cti::result::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 190 · function

```
result & cti::result::operator =(cancellation_result)
```

Границы Ctags · строки 190–193

```
191 Вызывает variant_.set_exception({})
192 Возвращает *this
```

<a id="sym-825576"></a>

## cti::result::set_empty

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 196 · function

```
void cti::result::set_empty()
```

Передаёт управление variant_.set_empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–198

```
197 Вызывает variant_.set_empty()
```

<a id="sym-825577"></a>

## cti::result::set_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 200 · function

```
void cti::result::set_value(T...values)
```

AST · строки 200–202

```
201 Вызывает variant_.set_value(trait_t::wrap(std::move(values)...))
```

<a id="sym-825578"></a>

## cti::result::set_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 204 · function

```
void cti::result::set_exception(exception_t exception)
```

AST · строки 204–206

```
205 Вызывает variant_.set_exception(std::move(exception))
```

<a id="sym-825579"></a>

## cti::result::set_canceled

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 208 · function

```
void cti::result::set_canceled()
```

Передаёт управление variant_.set_exception с аргументами exception_t{}. Сам вызов записан как отдельная инструкция.

AST · строки 208–210

```
209 Вызывает variant_.set_exception(exception_t{})
```

<a id="sym-825580"></a>

## cti::result::is_empty

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 213 · function

```
bool cti::result::is_empty() const
```

Возвращает результат variant_.is_empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–215

```
214 Возвращает variant_.is_empty()
```

<a id="sym-825581"></a>

## cti::result::is_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 217 · function

```
bool cti::result::is_value() const
```

Возвращает результат variant_.is_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
218 Возвращает variant_.is_value()
```

<a id="sym-825582"></a>

## cti::result::is_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 221 · function

```
bool cti::result::is_exception() const
```

Возвращает результат variant_.is_exception без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–223

```
222 Возвращает variant_.is_exception()
```

<a id="sym-825583"></a>

## cti::result::operator bool

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 226 · function

```
cti::result::operator bool() const
```

Возвращает результат is_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 226–228

```
227 Возвращает is_value()
```

<a id="sym-825584"></a>

## cti::result::get_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 232 · function

```
decltype(auto) cti::result::get_value()
```

AST · строки 232–234

```
233 Возвращает trait_t::unwrap(variant_.get_value())
```

<a id="sym-825585"></a>

## cti::result::get_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 236 · function

```
decltype(auto) cti::result::get_value() const
```

AST · строки 236–238

```
237 Возвращает trait_t::unwrap(variant_.get_value())
```

<a id="sym-825586"></a>

## cti::result::get_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 240 · function

```
decltype(auto) cti::result::get_value()
```

AST · строки 240–242

```
241 Возвращает trait_t::unwrap(std::move(variant_.get_value()))
```

<a id="sym-825587"></a>

## cti::result::operator *

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 245 · function

```
decltype(auto) cti::result::operator *()
```

Возвращает результат get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–247

```
246 Возвращает get_value()
```

<a id="sym-825588"></a>

## cti::result::operator *

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 249 · function

```
decltype(auto) cti::result::operator *() const
```

Возвращает результат get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–251

```
250 Возвращает get_value()
```

<a id="sym-825589"></a>

## cti::result::operator *

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 253 · function

```
decltype(auto) cti::result::operator *()
```

AST · строки 253–255

```
254 Возвращает std::move(variant_.get_value())
```

<a id="sym-825590"></a>

## cti::result::get_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 259 · function

```
exception_t & cti::result::get_exception()
```

Возвращает результат variant_.get_exception без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 259–261

```
260 Возвращает variant_.get_exception()
```

<a id="sym-825591"></a>

## cti::result::get_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 263 · function

```
exception_t const & cti::result::get_exception() const
```

Возвращает результат variant_.get_exception без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 263–265

```
264 Возвращает variant_.get_exception()
```

<a id="sym-825592"></a>

## cti::result::get_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 267 · function

```
exception_t && cti::result::get_exception()
```

Границы Ctags · строки 267–269

```
268 Возвращает std::move(variant_.get_exception())
```

<a id="sym-825593"></a>

## cti::result::from

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 272 · function

```
result cti::result::from(T...values)
```

AST · строки 272–274

```
273 Возвращает result{detail::init_result_arg_t{}, std::move(values)...}
```

<a id="sym-825594"></a>

## cti::result::from

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 276 · function

```
result cti::result::from(exception_arg_t,exception_t exception)
```

AST · строки 276–278

```
277 Возвращает result{detail::init_exception_arg_t{}, std::move(exception)}
```

<a id="sym-825595"></a>

## cti::result::empty

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 281 · function

```
result cti::result::empty()
```

AST · строки 281–283

```
282 Возвращает result{empty_result{}}
```

<a id="sym-825596"></a>

## cti::get

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 291 · function

```
decltype(auto) cti::get(result<T...> & result)
```

AST · строки 291–293

```
292 Возвращает detail::result_trait<T...>::template get<I>(result)
```

<a id="sym-825597"></a>

## cti::get

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 296 · function

```
decltype(auto) cti::get(result<T...> const & result)
```

AST · строки 296–298

```
297 Возвращает detail::result_trait<T...>::template get<I>(result)
```

<a id="sym-825598"></a>

## cti::get

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 301 · function

```
decltype(auto) cti::get(result<T...> && result)
```

AST · строки 301–303

```
302 Возвращает detail::result_trait<T...>::template get<I>(std::move(result))
```

<a id="sym-825599"></a>

## cti::make_result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 321 · function

```
Result cti::make_result(T &&...values)
```

AST · строки 321–323

```
322 Возвращает Result::from(std::forward<T>(values)...)
```

<a id="sym-825600"></a>

## cti::make_result

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-result.hpp, строка 330 · function

```
exceptional_result cti::make_result(exception_arg_t,exception_t exception)
```

AST · строки 330–333

```
332 Возвращает exceptional_result{std::move(exception)}
```

<a id="sym-825601"></a>

## cti::traverse_pack_async

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-traverse-async.hpp, строка 123 · function

```
auto cti::traverse_pack_async(Visitor && visitor,T &&...pack)
```

AST · строки 123–126

```
124 Возвращает detail::traversal::apply_pack_transform_async( std::forward<Visitor>(visitor), std::forward<T>(pack)...)
```

<a id="sym-825602"></a>

## cti::map_pack

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-traverse.hpp, строка 78 · function

```
decltype(auto) cti::map_pack(Mapper && mapper,T &&...pack)
```

AST · строки 78–83

```
80 Возвращает detail::traversal::transform(detail::traversal::strategy_remap_tag{}, std::forward<Mapper>(mapper), std::forward<T>(pack)...)
```

<a id="sym-825603"></a>

## cti::spread_this

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-traverse.hpp, строка 92 · function

```
detail::traversal::spreading::spread_box<std::decay_t<T>...> cti::spread_this(T &&...args)
```

AST · строки 92–96

```
94 Операция — using type = detail::traversal::spreading::spread_box<std::decay_t<T>...>;
95 Возвращает type(std::make_tuple(std::forward<T>(args)...))
```

<a id="sym-825604"></a>

## cti::traverse_pack

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/continuable-traverse.hpp, строка 107 · function

```
void cti::traverse_pack(Mapper && mapper,T &&...pack)
```

AST · строки 107–111

```
108 Вызывает detail::traversal::transform(detail::traversal::strategy_traverse_tag{}, std::forward<Mapper>(mapper), std::forward<T>(pack)...)
```

<a id="sym-825605"></a>

## cti::detail::connection::aggregated::unpack_lazy

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 65 · function

```
decltype(auto) cti::detail::connection::aggregated::unpack_lazy(std::true_type,T && value)
```

AST · строки 65–68

```
67 Возвращает std::forward<T>(value)
```

<a id="sym-825606"></a>

## cti::detail::connection::aggregated::unpack_lazy

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 70 · function

```
T && cti::detail::connection::aggregated::unpack_lazy(std::false_type,result<T> && value)
```

Границы Ctags · строки 70–76

```
72 Вызывает assert(value.is_value() && "The connection was finalized before all values were present!")
75 Возвращает std::move(value).get_value()
```

<a id="sym-825607"></a>

## cti::detail::connection::aggregated::continuable_box::continuable_box

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 111 · function

```
cti::detail::connection::aggregated::continuable_box::continuable_box(continuable_base<Data,identity<First>> && continuable)
```

AST · строки 111–113

```
113 Инициализирует — : continuable_(std::move(continuable))
113 Пустое тело функции.
```

<a id="sym-825608"></a>

## cti::detail::connection::aggregated::continuable_box::peek

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 115 · function

```
auto const & cti::detail::connection::aggregated::continuable_box::peek() const
```

Границы Ctags · строки 115–117

```
116 Возвращает continuable_
```

<a id="sym-825609"></a>

## cti::detail::connection::aggregated::continuable_box::fetch

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 119 · function

```
auto && cti::detail::connection::aggregated::continuable_box::fetch()
```

Возвращает результат std::move с аргументами continuable_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 119–121

```
120 Возвращает std::move(continuable_)
```

<a id="sym-825610"></a>

## cti::detail::connection::aggregated::continuable_box::assign

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 123 · function

```
void cti::detail::connection::aggregated::continuable_box::assign(First first)
```

AST · строки 123–125

```
124 Записывает в first_ значение std::move(first)
```

<a id="sym-825611"></a>

## cti::detail::connection::aggregated::continuable_box::unbox

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 127 · function

```
auto cti::detail::connection::aggregated::continuable_box::unbox()
```

AST · строки 127–130

```
128 Возвращает unpack_lazy(std::is_default_constructible<First>{}, std::move(first_))
```

<a id="sym-825612"></a>

## cti::detail::connection::aggregated::continuable_box::continuable_box

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 140 · function

```
cti::detail::connection::aggregated::continuable_box::continuable_box(continuable_base<Data,identity<First,Second,Rest...>> && continuable)
```

AST · строки 140–142

```
142 Инициализирует — : continuable_(std::move(continuable))
142 Пустое тело функции.
```

<a id="sym-825613"></a>

## cti::detail::connection::aggregated::continuable_box::peek

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 144 · function

```
auto const & cti::detail::connection::aggregated::continuable_box::peek() const
```

Границы Ctags · строки 144–146

```
145 Возвращает continuable_
```

<a id="sym-825614"></a>

## cti::detail::connection::aggregated::continuable_box::fetch

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 148 · function

```
auto && cti::detail::connection::aggregated::continuable_box::fetch()
```

Возвращает результат std::move с аргументами continuable_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–150

```
149 Возвращает std::move(continuable_)
```

<a id="sym-825615"></a>

## cti::detail::connection::aggregated::continuable_box::assign

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 152 · function

```
void cti::detail::connection::aggregated::continuable_box::assign(First first,Second second,Rest...rest)
```

AST · строки 152–155

```
153 Записывает в args_ значение std::make_tuple(std::move(first), std::move(second), std::move(rest)...)
```

<a id="sym-825616"></a>

## cti::detail::connection::aggregated::continuable_box::unbox

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 157 · function

```
auto cti::detail::connection::aggregated::continuable_box::unbox()
```

AST · строки 157–165

```
158 Возвращает traits::unpack( [](auto&&... args) { return spread_this(std::forward<decltype(args)>(args)...); }, unpack_lazy( std::is_default_constructible<std::tuple<First, Second, Rest...>>{}, std::move(args_)))
```

<a id="sym-825617"></a>

## cti::detail::connection::aggregated::continuable_box::unbox::__anon37e673500102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 159 · function

```
cti::detail::connection::aggregated::continuable_box::unbox::__anon37e673500102(auto&&... args)
```

Лямбда AST · строки 159–161

```
159 Захват лямбды — []
160 Возвращает spread_this(std::forward<decltype(args)>(args)...)
```

<a id="sym-825618"></a>

## cti::detail::connection::aggregated::detail::continuable_box_packer::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 179 · function

```
auto cti::detail::connection::aggregated::detail::continuable_box_packer::operator ()(T && continuable)
```

AST · строки 179–181

```
180 Возвращает continuable_box<std::decay_t<T>>{std::forward<T>(continuable)}
```

<a id="sym-825619"></a>

## cti::detail::connection::aggregated::detail::continuable_box_unpacker::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 188 · function

```
auto cti::detail::connection::aggregated::detail::continuable_box_unpacker::operator ()(T && box)
```

AST · строки 188–190

```
189 Возвращает std::forward<T>(box).unbox()
```

<a id="sym-825620"></a>

## cti::detail::connection::aggregated::box_continuables

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 198 · function

```
auto cti::detail::connection::aggregated::box_continuables(Args &&...args)
```

AST · строки 198–201

```
199 Возвращает cti::map_pack(detail::continuable_box_packer{}, std::forward<Args>(args)...)
```

<a id="sym-825621"></a>

## cti::detail::connection::aggregated::unbox_continuables

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 206 · function

```
auto cti::detail::connection::aggregated::unbox_continuables(Args &&...args)
```

AST · строки 206–209

```
207 Возвращает cti::map_pack(detail::continuable_box_unpacker{}, std::forward<Args>(args)...)
```

<a id="sym-825622"></a>

## cti::detail::connection::aggregated::detail::finalize_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 213 · function

```
auto cti::detail::connection::aggregated::detail::finalize_impl(identity<void>,Callback && callback,Data &&)
```

AST · строки 213–215

```
214 Возвращает std::forward<Callback>(callback)()
```

<a id="sym-825623"></a>

## cti::detail::connection::aggregated::detail::finalize_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 217 · function

```
auto cti::detail::connection::aggregated::detail::finalize_impl(identity<std::tuple<Args...>>,Callback && callback,Data && data)
```

AST · строки 217–222

```
220 Возвращает traits::unpack(std::forward<Callback>(callback), unbox_continuables(std::forward<Data>(data)))
```

<a id="sym-825624"></a>

## cti::detail::connection::aggregated::detail::hint_mapper::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 226 · function

```
identity<T...> cti::detail::connection::aggregated::detail::hint_mapper::operator ()(T...)
```

AST · строки 226–228

```
227 Возвращает {}
```

<a id="sym-825625"></a>

## cti::detail::connection::aggregated::finalize_data

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 233 · function

```
auto cti::detail::connection::aggregated::finalize_data(Callback && callback,Data && data)
```

AST · строки 233–239

```
234 Операция — using result_t = decltype(unbox_continuables(std::forward<Data>(data)));
236 Возвращает detail::finalize_impl(identity<std::decay_t<result_t>>{}, std::forward<Callback>(callback), std::forward<Data>(data))
```

<a id="sym-825626"></a>

## cti::detail::connection::aggregated::hint_of_data

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-aggregated.hpp, строка 242 · function

```
auto cti::detail::connection::aggregated::hint_of_data()
```

AST с фрагментами · строки 242–244

```
243 Возвращает decltype(finalize_data(detail::hint_mapper{}, std::declval<Data>())){}
```

<a id="sym-825627"></a>

## cti::detail::connection::all::result_submitter::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 66 · function

```
void cti::detail::connection::all::result_submitter::invoke()
```

AST · строки 66–74

```
67 Вызывает assert((left_ == 0U) && "Expected that the submitter is finished!")
68 Вызывает std::atomic_thread_fence(std::memory_order_acquire)
71 Вызывает std::call_once(flag_, [&] { aggregated::finalize_data(std::move(callback_), std::move(result_)); })
```

<a id="sym-825628"></a>

## cti::detail::connection::all::result_submitter::invoke::__anond13fb3be0102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 71 · function

```
cti::detail::connection::all::result_submitter::invoke::__anond13fb3be0102
```

Лямбда AST · строки 71–73

```
71 Захват лямбды — [&]
72 Вызывает aggregated::finalize_data(std::move(callback_), std::move(result_))
```

<a id="sym-825629"></a>

## cti::detail::connection::all::result_submitter::complete_one

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 77 · function

```
void cti::detail::connection::all::result_submitter::complete_one()
```

AST · строки 77–84

```
78 Вызывает assert((left_ > 0U) && "Expected that the submitter isn't finished!")
80 Объявляет — auto const current = --left_;
81 Если (!current)
82   Вызывает invoke()
```

<a id="sym-825630"></a>

## cti::detail::connection::all::result_submitter::partial_all_callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 92 · function

```
void cti::detail::connection::all::result_submitter::partial_all_callback::operator ()(Args &&...args)
```

AST · строки 92–99

```
95 Вызывает box->assign(std::forward<decltype(args)>(args)...)
98 Вызывает me->complete_one()
```

<a id="sym-825631"></a>

## cti::detail::connection::all::result_submitter::partial_all_callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 102 · function

```
void cti::detail::connection::all::result_submitter::partial_all_callback::operator ()(exception_arg_t tag,exception_t exception)
```

AST · строки 102–107

```
105 Вызывает std::call_once(me->flag_, std::move(me->callback_), tag, std::move(exception))
```

<a id="sym-825632"></a>

## cti::detail::connection::all::result_submitter::result_submitter

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 111 · function

```
cti::detail::connection::all::result_submitter::result_submitter(Callback callback,Result && result)
```

AST · строки 111–113

```
112 Инициализирует — : callback_(std::move(callback)), result_(std::move(result)), left_(1)
112 Пустое тело функции.
```

<a id="sym-825633"></a>

## cti::detail::connection::all::result_submitter::create_callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 117 · function

```
auto cti::detail::connection::all::result_submitter::create_callback(Box * box)
```

AST · строки 117–121

```
118 Вызывает left_.fetch_add(1, std::memory_order_seq_cst)
119 Возвращает partial_all_callback<std::decay_t<Box>>{box, this->shared_from_this()}
```

<a id="sym-825634"></a>

## cti::detail::connection::all::result_submitter::accept

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 126 · function

```
void cti::detail::connection::all::result_submitter::accept()
```

Передаёт управление complete_one без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–128

```
127 Вызывает complete_one()
```

<a id="sym-825635"></a>

## cti::detail::connection::all::result_submitter::head

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 130 · function

```
auto & cti::detail::connection::all::result_submitter::head()
```

Границы Ctags · строки 130–132

```
131 Возвращает result_
```

<a id="sym-825636"></a>

## cti::detail::connection::all::continuable_dispatcher::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 141 · function

```
void cti::detail::connection::all::continuable_dispatcher::operator ()(Box && box) const
```

AST · строки 141–144

```
143 Вызывает box.fetch().next(submitter->create_callback(std::addressof(box))).done()
```

<a id="sym-825637"></a>

## cti::detail::connection::connection_finalizer::finalize

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 158 · function

```
auto cti::detail::connection::connection_finalizer::finalize(Connection && connection,util::ownership ownership)
```

AST · строки 158–185

```
160 Объявляет — auto res = aggregated::box_continuables(std::forward<Connection>(connection));
163 Объявляет — auto signature = aggregated::hint_of_data<decltype(res)>();
165 Возвращает base::attorney::create_from( [res = std::move(res)](auto&& callback) mutable { using submitter_t = all::result_submitter<std::decay_t<decltype(callback)>, std::decay_t<decltype(res)>>; // Create the shared state which holds the result // and the final callback auto state = std::make_shared<submitter_t>( std::forward<decltype(callback)>(callback), std::move(res)); // Dispatch the continuables and store its partial result // in the whole result traverse_pack(all::continuable_dispatcher<submitter_t>{state}, state->head()); // Finalize the connection if all results arrived in-place state->accept(); }, signature, std::move(ownership))
```

<a id="sym-825638"></a>

## cti::detail::connection::connection_finalizer::finalize::__anond13fb3be0202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-all.hpp, строка 166 · function

```
cti::detail::connection::connection_finalizer::finalize::__anond13fb3be0202(auto&& callback)
```

Лямбда AST · строки 166–183

```
166 Захват лямбды — [res = std::move(res)]
167 Операция — using submitter_t = all::result_submitter<std::decay_t<decltype(callback)>, std::decay_t<decltype(res)>>;
173 Объявляет — auto state = std::make_shared<submitter_t>( std::forward<decltype(callback)>(callback), std::move(res));
178 Вызывает traverse_pack(all::continuable_dispatcher<submitter_t>{state}, state->head())
182 Вызывает state->accept()
```

<a id="sym-825639"></a>

## cti::detail::connection::any::any_result_submitter::any_callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 66 · function

```
void cti::detail::connection::any::any_result_submitter::any_callback::operator ()(PartialArgs &&...args)
```

AST · строки 66–68

```
67 Вызывает me_->invoke(std::forward<decltype(args)>(args)...)
```

<a id="sym-825640"></a>

## cti::detail::connection::any::any_result_submitter::any_result_submitter

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 72 · function

```
cti::detail::connection::any::any_result_submitter::any_result_submitter(T callback)
```

AST · строки 72–73

```
72 Инициализирует — : callback_(std::move(callback))
72 Пустое тело функции.
```

<a id="sym-825641"></a>

## cti::detail::connection::any::any_result_submitter::create_callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 76 · function

```
auto cti::detail::connection::any::any_result_submitter::create_callback()
```

AST · строки 76–78

```
77 Возвращает any_callback{this->shared_from_this()}
```

<a id="sym-825642"></a>

## cti::detail::connection::any::any_result_submitter::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 83 · function

```
void cti::detail::connection::any::any_result_submitter::invoke(ActualArgs &&...args)
```

AST · строки 83–86

```
84 Вызывает std::call_once(flag_, std::move(callback_), std::forward<ActualArgs>(args)...)
```

<a id="sym-825643"></a>

## cti::detail::connection::any::result_deducer::deduce_one

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 91 · function

```
auto cti::detail::connection::any::result_deducer::deduce_one(std::false_type,identity<T>)
```

AST · строки 91–95

```
92 Операция — static_assert(traits::fail<T>::value, "Non continuable types except tuple like and homogeneous " "containers aren't allowed inside an any expression!");
```

<a id="sym-825644"></a>

## cti::detail::connection::any::result_deducer::deduce_one

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 97 · function

```
auto cti::detail::connection::any::result_deducer::deduce_one(std::true_type,identity<T> id)
```

Возвращает результат base::annotation_of с аргументами id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает base::annotation_of(id)
```

<a id="sym-825645"></a>

## cti::detail::connection::any::result_deducer::deduce

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 101 · function

```
auto cti::detail::connection::any::result_deducer::deduce(traversal::container_category_tag<false,false>,identity<T> id)
```

AST · строки 101–104

```
103 Возвращает deduce_one<T>(base::is_continuable<T>{}, id)
```

<a id="sym-825646"></a>

## cti::detail::connection::any::result_deducer::deduce

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 108 · function

```
auto cti::detail::connection::any::result_deducer::deduce(traversal::container_category_tag<true,IsTupleLike>,identity<T>)
```

AST · строки 108–115

```
112 Операция — using element_t = std::decay_t<decltype(*std::declval<T>().begin())>;
113 Возвращает deduce(traversal::container_category_of_t<element_t>{}, identity<element_t>{})
```

<a id="sym-825647"></a>

## cti::detail::connection::any::result_deducer::deduce_same_hints

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 118 · function

```
auto cti::detail::connection::any::result_deducer::deduce_same_hints(First first,T...)
```

AST · строки 118–124

```
119 Операция — static_assert(traits::conjunction<std::is_same<First, T>...>::value, "The continuables inside the given pack must have the " "same signature hint!");
123 Возвращает first
```

<a id="sym-825648"></a>

## cti::detail::connection::any::result_deducer::deduce_tuple_like

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 127 · function

```
auto cti::detail::connection::any::result_deducer::deduce_tuple_like(std::integer_sequence<std::size_t,I...>,identity<T>)
```

AST · строки 127–134

```
130 Возвращает deduce_same_hints(deduce( traversal::container_category_of_t< std::decay_t<decltype(std::get<I>(std::declval<T>()))>>{}, identity<std::decay_t<decltype(std::get<I>(std::declval<T>()))>>{})...)
```

<a id="sym-825649"></a>

## cti::detail::connection::any::result_deducer::deduce

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 138 · function

```
auto cti::detail::connection::any::result_deducer::deduce(traversal::container_category_tag<false,true>,identity<T> id)
```

AST · строки 138–143

```
141 Объявляет — constexpr auto const size = std::tuple_size<T>::value;
142 Возвращает deduce_tuple_like(std::make_index_sequence<size>{}, id)
```

<a id="sym-825650"></a>

## cti::detail::connection::any::continuable_dispatcher::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 153 · function

```
void cti::detail::connection::any::continuable_dispatcher::operator ()(Continuable && continuable)
```

AST · строки 153–158

```
155 Вызывает std::forward<Continuable>(continuable) .next(submitter->create_callback()) .done()
```

<a id="sym-825651"></a>

## cti::detail::connection::connection_finalizer::finalize

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 171 · function

```
auto cti::detail::connection::connection_finalizer::finalize(Connection && connection,util::ownership ownership)
```

AST с фрагментами · строки 171–191

```
172 Объявляет — constexpr auto const signature = decltype(any::result_deducer::deduce( traversal::container_category_of_t<std::decay_t<Connection>>{}, identity<std::decay_t<Connection>>{})){};
176 Возвращает base::attorney::create_from( [connection = std::forward<Connection>(connection)](auto&& callback) mutable { using submitter_t = any::any_result_submitter<std::decay_t<decltype(callback)>>; // Create the submitter which calls the given callback once at the // first callback invocation. auto submitter = std::make_shared<submitter_t>( std::forward<decltype(callback)>(callback)); traverse_pack(any::continuable_dispatcher<submitter_t>{submitter}, std::move(connection)); }, signature, std::move(ownership))
```

<a id="sym-825652"></a>

## cti::detail::connection::connection_finalizer::finalize::__anond6d5438d0102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-any.hpp, строка 178 · function

```
cti::detail::connection::connection_finalizer::finalize::__anond6d5438d0102(auto&& callback)
```

Лямбда AST · строки 178–189

```
177 Захват лямбды — [connection = std::forward<Connection>(connection)]
179 Операция — using submitter_t = any::any_result_submitter<std::decay_t<decltype(callback)>>;
184 Объявляет — auto submitter = std::make_shared<submitter_t>( std::forward<decltype(callback)>(callback));
187 Вызывает traverse_pack(any::continuable_dispatcher<submitter_t>{submitter}, std::move(connection))
```

<a id="sym-825653"></a>

## cti::detail::connection::seq::sequential_connect

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 55 · function

```
auto cti::detail::connection::seq::sequential_connect(Left && left,Right && right)
```

AST · строки 55–69

```
56 Вызывает left.freeze(right.is_frozen())
57 Вызывает right.freeze()
59 Возвращает std::forward<Left>(left).then( [right = std::forward<Right>(right)](auto&&... args) mutable { return std::move(right).then( [previous = std::make_tuple(std::forward<decltype(args)>(args)...)]( auto&&... args) mutable { return std::tuple_cat( std::move(previous), std::make_tuple(std::forward<decltype(args)>(args)...)); }); })
```

<a id="sym-825654"></a>

## cti::detail::connection::seq::sequential_connect::__anon2ade576e0102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 60 · function

```
cti::detail::connection::seq::sequential_connect::__anon2ade576e0102(auto&&... args)
```

Лямбда AST · строки 60–68

```
60 Захват лямбды — [right = std::forward<Right>(right)]
61 Возвращает std::move(right).then( [previous = std::make_tuple(std::forward<decltype(args)>(args)...)]( auto&&... args) mutable { return std::tuple_cat( std::move(previous), std::make_tuple(std::forward<decltype(args)>(args)...)); })
```

<a id="sym-825655"></a>

## cti::detail::connection::seq::sequential_connect::__anon2ade576e0102::__anon2ade576e0202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 63 · function

```
cti::detail::connection::seq::sequential_connect::__anon2ade576e0102::__anon2ade576e0202( auto&&... args)
```

Лямбда AST · строки 63–67

```
62 Захват лямбды — [previous = std::make_tuple(std::forward<decltype(args)>(args)...)]
64 Возвращает std::tuple_cat( std::move(previous), std::make_tuple(std::forward<decltype(args)>(args)...))
```

<a id="sym-825656"></a>

## cti::detail::connection::seq::sequential_dispatch_visitor::sequential_dispatch_visitor

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 85 · function

```
cti::detail::connection::seq::sequential_dispatch_visitor::sequential_dispatch_visitor(Data && data)
```

AST · строки 85–86

```
85 Инициализирует — : data_(std::move(data))
85 Пустое тело функции.
```

<a id="sym-825657"></a>

## cti::detail::connection::seq::sequential_dispatch_visitor::~sequential_dispatch_visitor

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 88 · prototype

```
cti::detail::connection::seq::sequential_dispatch_visitor::~sequential_dispatch_visitor()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825658"></a>

## cti::detail::connection::seq::sequential_dispatch_visitor::head

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 91 · function

```
auto & cti::detail::connection::seq::sequential_dispatch_visitor::head()
```

Границы Ctags · строки 91–93

```
92 Возвращает data_.box
```

<a id="sym-825659"></a>

## cti::detail::connection::seq::sequential_dispatch_visitor::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 97 · function

```
bool cti::detail::connection::seq::sequential_dispatch_visitor::operator ()(async_traverse_visit_tag,Box && box)
```

AST · строки 97–109

```
98 Если (base::attorney::is_ready(box.peek()))
100   Вызывает traits::unpack( [&](auto&&... args) mutable { box.assign(std::forward<decltype(args)>(args)...); }, base::attorney::query(box.fetch()))
105   Возвращает true
106 Иначе
107   Возвращает false
```

<a id="sym-825660"></a>

## cti::detail::connection::seq::sequential_dispatch_visitor::operator ()::__anon2ade576e0302

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 101 · function

```
cti::detail::connection::seq::sequential_dispatch_visitor::operator ()::__anon2ade576e0302(auto&&... args)
```

Лямбда AST · строки 101–103

```
101 Захват лямбды — [&]
102 Вызывает box.assign(std::forward<decltype(args)>(args)...)
```

<a id="sym-825661"></a>

## cti::detail::connection::seq::sequential_dispatch_visitor::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 112 · function

```
void cti::detail::connection::seq::sequential_dispatch_visitor::operator ()(async_traverse_detach_tag,Box && box,N && next)
```

AST · строки 112–128

```
113 Вызывает box.fetch() .then([box = std::addressof(box), next = std::forward<N>(next)](auto&&... args) mutable { // Assign the result to the target box->assign(std::forward<decltype(args)>(args)...); // Continue the asynchronous sequential traversal next(); }) .fail([me = this->shared_from_this()](exception_t exception) { // Abort the traversal when an error occurred std::move(me->data_.callback)(exception_arg_t{}, std::move(exception)); }) .done()
```

<a id="sym-825662"></a>

## cti::detail::connection::seq::sequential_dispatch_visitor::operator ()::__anon2ade576e0402

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 115 · function

```
cti::detail::connection::seq::sequential_dispatch_visitor::operator ()::__anon2ade576e0402(auto&&... args)
```

Лямбда AST · строки 115–121

```
114 Захват лямбды — [box = std::addressof(box), next = std::forward<N>(next)]
117 Вызывает box->assign(std::forward<decltype(args)>(args)...)
120 Вызывает next()
```

<a id="sym-825663"></a>

## cti::detail::connection::seq::sequential_dispatch_visitor::operator ()::__anon2ade576e0502

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 122 · function

```
cti::detail::connection::seq::sequential_dispatch_visitor::operator ()::__anon2ade576e0502(exception_t exception)
```

Лямбда AST · строки 122–126

```
122 Захват лямбды — [me = this->shared_from_this()]
124 Вызывает std::move(me->data_.callback)(exception_arg_t{}, std::move(exception))
```

<a id="sym-825664"></a>

## cti::detail::connection::seq::sequential_dispatch_visitor::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 131 · function

```
void cti::detail::connection::seq::sequential_dispatch_visitor::operator ()(async_traverse_complete_tag,T &&)
```

AST · строки 131–134

```
132 Возвращает aggregated::finalize_data(std::move(data_.callback), std::move(data_.box))
```

<a id="sym-825665"></a>

## cti::detail::connection::connection_finalizer::finalize

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 148 · function

```
auto cti::detail::connection::connection_finalizer::finalize(Connection && connection,util::ownership ownership)
```

AST · строки 148–170

```
150 Объявляет — auto res = aggregated::box_continuables(std::forward<Connection>(connection));
153 Объявляет — auto signature = aggregated::hint_of_data<decltype(res)>();
155 Возвращает base::attorney::create_from( [res = std::move(res)](auto&& callback) mutable { // The data from which the visitor is constructed in-place using data_t = seq::sequential_dispatch_data<std::decay_t<decltype(callback)>, std::decay_t<decltype(res)>>; // The visitor type using visitor_t = seq::sequential_dispatch_visitor<data_t>; traverse_pack_async(async_traverse_in_place_tag<visitor_t>{}, data_t{std::forward<decltype(callback)>(callback), std::move(res)}); }, signature, std::move(ownership))
```

<a id="sym-825666"></a>

## cti::detail::connection::connection_finalizer::finalize::__anon2ade576e0602

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection-seq.hpp, строка 156 · function

```
cti::detail::connection::connection_finalizer::finalize::__anon2ade576e0602(auto&& callback)
```

Лямбда AST · строки 156–168

```
156 Захват лямбды — [res = std::move(res)]
158 Операция — using data_t = seq::sequential_dispatch_data<std::decay_t<decltype(callback)>, std::decay_t<decltype(res)>>;
163 Операция — using visitor_t = seq::sequential_dispatch_visitor<data_t>;
165 Вызывает traverse_pack_async(async_traverse_in_place_tag<visitor_t>{}, data_t{std::forward<decltype(callback)>(callback), std::move(res)})
```

<a id="sym-825667"></a>

## cti::detail::connection::chain_connection

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 55 · function

```
auto cti::detail::connection::chain_connection(std::tuple<LeftArgs...> leftPack,std::tuple<RightArgs...> rightPack)
```

AST · строки 55–59

```
58 Возвращает std::tuple_cat(std::move(leftPack), std::move(rightPack))
```

<a id="sym-825668"></a>

## cti::detail::connection::normalize

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 70 · function

```
auto cti::detail::connection::normalize(Strategy,continuable_base<Data,Annotation> && continuation)
```

AST · строки 70–75

```
74 Возвращает std::make_tuple(std::move(continuation))
```

<a id="sym-825669"></a>

## cti::detail::connection::normalize

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 81 · function

```
auto cti::detail::connection::normalize(Strategy,continuable_base<Data,Annotation> && continuation)
```

AST · строки 81–87

```
86 Возвращает std::make_tuple(std::move(continuation).finish())
```

<a id="sym-825670"></a>

## cti::detail::connection::normalize

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 91 · function

```
auto cti::detail::connection::normalize(Strategy,continuable_base<Data,Strategy> && continuation)
```

AST · строки 91–96

```
95 Возвращает base::attorney::consume(std::move(continuation))
```

<a id="sym-825671"></a>

## cti::detail::connection::connect

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 101 · function

```
auto cti::detail::connection::connect(Strategy strategy,continuable_base<LData,LAnnotation> && left,continuable_base<RData,RAnnotation> && right)
```

AST · строки 101–118

```
104 Объявляет — auto ownership_ = base::attorney::ownership_of(left) | base::attorney::ownership_of(right);
107 Вызывает left.freeze()
108 Вызывает right.freeze()
112 Объявляет — auto data = chain_connection(normalize(strategy, std::move(left)), normalize(strategy, std::move(right)));
117 Возвращает base::attorney::create_from_raw(std::move(data), strategy, ownership_)
```

<a id="sym-825672"></a>

## cti::detail::connection::connection_annotation_trait::finish

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 131 · function

```
auto cti::detail::connection::connection_annotation_trait::finish(Continuable && continuable)
```

AST · строки 131–140

```
132 Операция — using finalizer = connection_finalizer<Strategy>;
134 Объявляет — util::ownership ownership = base::attorney::ownership_of(continuable);
135 Объявляет — auto connection = base::attorney::consume(std::forward<Continuable>(continuable));
139 Возвращает finalizer::finalize(std::move(connection), std::move(ownership))
```

<a id="sym-825673"></a>

## cti::detail::connection::connection_annotation_trait::is_ready

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 143 · function

```
bool cti::detail::connection::connection_annotation_trait::is_ready(Continuable const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–145

```
144 Возвращает false
```

<a id="sym-825674"></a>

## cti::detail::connection::prepare_continuables::prepare_continuables

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 152 · function

```
cti::detail::connection::prepare_continuables::prepare_continuables(util::ownership & ownership)
```

AST · строки 152–154

```
153 Инициализирует — : ownership_(ownership)
153 Пустое тело функции.
```

<a id="sym-825675"></a>

## cti::detail::connection::prepare_continuables::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 159 · function

```
auto cti::detail::connection::prepare_continuables::operator ()(Continuable && continuable)
```

AST · строки 159–175

```
160 Объявляет — util::ownership current = base::attorney::ownership_of(continuable);
161 Вызывает assert(current.is_acquired() && "Only valid continuables should be passed!")
165 Если (!ownership_.is_frozen() && current.is_frozen())
166   Вызывает ownership_.freeze()
170 Вызывает continuable.freeze()
174 Возвращает std::forward<Continuable>(continuable).finish()
```

<a id="sym-825676"></a>

## cti::detail::connection::apply_connection

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/connection/connection.hpp, строка 179 · function

```
auto cti::detail::connection::apply_connection(Strategy,Args &&...args)
```

AST · строки 179–192

```
180 Операция — using finalizer = connection_finalizer<Strategy>;
187 Объявляет — util::ownership ownership;
188 Объявляет — auto connection = map_pack(prepare_continuables{ownership}, std::make_tuple(std::forward<Args>(args)...));
191 Возвращает finalizer::finalize(std::move(connection), std::move(ownership))
```

<a id="sym-825677"></a>

## cti::detail::base::ready_continuation::ready_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 74 · function

```
cti::detail::base::ready_continuation::ready_continuation(result<Args...> result)
```

AST · строки 74–76

```
75 Инициализирует — : result_(std::move(result))
75 Пустое тело функции.
```

<a id="sym-825678"></a>

## cti::detail::base::ready_continuation::ready_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 78 · prototype

```
cti::detail::base::ready_continuation::ready_continuation()
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825679"></a>

## cti::detail::base::ready_continuation::~ready_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 79 · prototype

```
cti::detail::base::ready_continuation::~ready_continuation()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825680"></a>

## cti::detail::base::ready_continuation::ready_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 80 · prototype

```
cti::detail::base::ready_continuation::ready_continuation(ready_continuation &&)
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825681"></a>

## cti::detail::base::ready_continuation::ready_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 81 · prototype

```
cti::detail::base::ready_continuation::ready_continuation(ready_continuation const &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825682"></a>

## cti::detail::base::ready_continuation::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 82 · prototype

```
ready_continuation & cti::detail::base::ready_continuation::operator =(ready_continuation &&)
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825683"></a>

## cti::detail::base::ready_continuation::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 83 · prototype

```
ready_continuation & cti::detail::base::ready_continuation::operator =(ready_continuation const &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825684"></a>

## cti::detail::base::ready_continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 86 · function

```
void cti::detail::base::ready_continuation::operator ()(Callback && callback)
```

AST · строки 86–93

```
87 Если (result_.is_value())
88   Вызывает traits::unpack(std::forward<Callback>(callback), std::move(result_))
89 Иначе
89   Если (result_.is_exception())
90     Вызывает util::invoke(std::forward<Callback>(callback), exception_arg_t{}, result_.get_exception())
```

<a id="sym-825685"></a>

## cti::detail::base::ready_continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 95 · function

```
bool cti::detail::base::ready_continuation::operator ()(is_ready_arg_t) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–97

```
96 Возвращает true
```

<a id="sym-825686"></a>

## cti::detail::base::ready_continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 99 · function

```
result<Args...> cti::detail::base::ready_continuation::operator ()(unpack_arg_t)
```

Возвращает результат std::move с аргументами result_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–101

```
100 Возвращает std::move(result_)
```

<a id="sym-825687"></a>

## cti::detail::base::proxy_continuable::proxy_continuable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 128 · function

```
cti::detail::base::proxy_continuable::proxy_continuable(Continuation continuation)
```

AST · строки 128–130

```
129 Инициализирует — : Continuation(std::move(continuation))
129 Пустое тело функции.
```

<a id="sym-825688"></a>

## cti::detail::base::proxy_continuable::~proxy_continuable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 131 · prototype

```
cti::detail::base::proxy_continuable::~proxy_continuable()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825689"></a>

## cti::detail::base::proxy_continuable::proxy_continuable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 132 · prototype

```
cti::detail::base::proxy_continuable::proxy_continuable(proxy_continuable &&)
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825690"></a>

## cti::detail::base::proxy_continuable::proxy_continuable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 133 · prototype

```
cti::detail::base::proxy_continuable::proxy_continuable(proxy_continuable const &)
```

Явное объявление · строки 133–133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825691"></a>

## cti::detail::base::proxy_continuable::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 134 · prototype

```
proxy_continuable & cti::detail::base::proxy_continuable::operator =(proxy_continuable &&)
```

Явное объявление · строки 134–134

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825692"></a>

## cti::detail::base::proxy_continuable::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 135 · prototype

```
proxy_continuable & cti::detail::base::proxy_continuable::operator =(proxy_continuable const &)
```

Явное объявление · строки 135–135

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825693"></a>

## cti::detail::base::proxy_continuable::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 139 · function

```
bool cti::detail::base::proxy_continuable::operator ()(is_ready_arg_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–141

```
140 Возвращает false
```

<a id="sym-825694"></a>

## cti::detail::base::proxy_continuable::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 143 · function

```
result<Args...> cti::detail::base::proxy_continuable::operator ()(unpack_arg_t)
```

Передаёт управление CTI_DETAIL_UNREACHABLE без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–145

```
144 Вызывает CTI_DETAIL_UNREACHABLE()
```

<a id="sym-825695"></a>

## cti::detail::base::attorney::create_from_raw

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 152 · function

```
auto cti::detail::base::attorney::create_from_raw(T && continuation,Annotation,util::ownership ownership)
```

AST · строки 152–157

```
154 Операция — using continuation_t = continuable_base<traits::unrefcv_t<T>, // traits::unrefcv_t<Annotation>>;
156 Возвращает continuation_t{std::forward<T>(continuation), ownership}
```

<a id="sym-825696"></a>

## cti::detail::base::attorney::create_from

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 164 · function

```
auto cti::detail::base::attorney::create_from(T && continuation,Hint,util::ownership ownership)
```

AST · строки 164–169

```
165 Операция — using hint_t = traits::unrefcv_t<Hint>;
166 Операция — using proxy_t = proxy_continuable<hint_t, traits::unrefcv_t<T>>;
167 Возвращает continuable_base<proxy_t, hint_t>{ proxy_t{std::forward<T>(continuation)}, ownership}
```

<a id="sym-825697"></a>

## cti::detail::base::attorney::ownership_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 173 · function

```
util::ownership cti::detail::base::attorney::ownership_of(Continuable && continuation)
```

AST · строки 173–175

```
174 Возвращает continuation.ownership_
```

<a id="sym-825698"></a>

## cti::detail::base::attorney::consume

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 178 · function

```
Data && cti::detail::base::attorney::consume(continuable_base<Data,Annotation> && continuation)
```

Границы Ctags · строки 178–180

```
179 Возвращает std::move(continuation).consume()
```

<a id="sym-825699"></a>

## cti::detail::base::attorney::is_ready

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 183 · function

```
bool cti::detail::base::attorney::is_ready(Continuable && continuation)
```

AST · строки 183–185

```
184 Возвращает util::as_const(continuation.data_)(is_ready_arg_t{})
```

<a id="sym-825700"></a>

## cti::detail::base::attorney::query

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 188 · function

```
auto cti::detail::base::attorney::query(continuable_base<Data,Annotation> && continuation)
```

AST · строки 188–190

```
189 Возвращает std::move(continuation).consume()(unpack_arg_t{})
```

<a id="sym-825701"></a>

## cti::detail::annotation_trait::finish

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 201 · function

```
Continuable && cti::detail::annotation_trait::finish(Continuable && continuable)
```

Границы Ctags · строки 201–203

```
202 Возвращает std::forward<Continuable>(continuable)
```

<a id="sym-825702"></a>

## cti::detail::annotation_trait::is_ready

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 206 · function

```
bool cti::detail::annotation_trait::is_ready(Continuable const & continuable)
```

Возвращает результат base::attorney::is_ready с аргументами continuable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает base::attorney::is_ready(continuable)
```

<a id="sym-825703"></a>

## cti::detail::base::annotation_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 215 · function

```
identity<Args...> cti::detail::base::annotation_of(identity<continuable_base<Data,identity<Args...>>>)
```

AST · строки 215–218

```
217 Возвращает {}
```

<a id="sym-825704"></a>

## cti::detail::base::invoke_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 222 · function

```
void cti::detail::base::invoke_continuation(continuable_base<Data,Annotation> && continuation,Callback && callback)
```

AST · строки 222–226

```
224 Вызывает util::invoke(attorney::consume(std::move(continuation).finish()), std::forward<Callback>(callback))
```

<a id="sym-825705"></a>

## cti::detail::base::decoration::invoker::invoker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 248 · function

```
cti::detail::base::decoration::invoker::invoker(T invoke)
```

AST · строки 248–249

```
248 Инициализирует — : T(std::move(invoke))
248 Пустое тело функции.
```

<a id="sym-825706"></a>

## cti::detail::base::decoration::invoker::hint

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 254 · function

```
Hint cti::detail::base::decoration::invoker::hint()
```

AST · строки 254–256

```
255 Возвращает {}
```

<a id="sym-825707"></a>

## cti::detail::base::decoration::invoke_callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 276 · function

```
auto cti::detail::base::decoration::invoke_callback(T && callable,exception_arg_t exception_arg,Args &&...args)
```

AST · строки 276–281

```
278 Возвращает util::partial_invoke(std::integral_constant<std::size_t, 01>{}, std::forward<T>(callable), exception_arg, std::forward<Args>(args)...)
```

<a id="sym-825708"></a>

## cti::detail::base::decoration::invoke_callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 283 · function

```
auto cti::detail::base::decoration::invoke_callback(T && callable,Args &&...args)
```

AST · строки 283–287

```
284 Возвращает util::partial_invoke(std::integral_constant<std::size_t, 0U>{}, std::forward<T>(callable), std::forward<Args>(args)...)
```

<a id="sym-825709"></a>

## cti::detail::base::decoration::invoke_no_except

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 292 · function

```
void cti::detail::base::decoration::invoke_no_except(T && callable,Args &&...args)
```

AST · строки 292–294

```
293 Вызывает std::forward<T>(callable)(std::forward<Args>(args)...)
```

<a id="sym-825710"></a>

## cti::detail::base::decoration::invoke_void_no_except

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 297 · function

```
void cti::detail::base::decoration::invoke_void_no_except(identity<exception_arg_t,Args...>,T &&)
```

AST · строки 297–300

```
298 Пустое тело функции.
```

<a id="sym-825711"></a>

## cti::detail::base::decoration::invoke_void_no_except

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 302 · function

```
void cti::detail::base::decoration::invoke_void_no_except(identity<Args...>,T && callable)
```

AST · строки 302–304

```
303 Вызывает std::forward<T>(callable)()
```

<a id="sym-825712"></a>

## cti::detail::base::decoration::make_invoker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 307 · function

```
auto cti::detail::base::decoration::make_invoker(T && invoke,identity<Args...>)
```

AST · строки 307–309

```
308 Возвращает invoker<std::decay_t<T>, identity<Args...>>(std::forward<T>(invoke))
```

<a id="sym-825713"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 313 · function

```
auto cti::detail::base::decoration::invoker_of(identity<continuable_base<Data,Annotation>>)
```

AST с фрагментами · строки 313–333

```
315 Операция — using Type = decltype(std::declval<continuable_base<Data, Annotation>>().finish());
318 Объявляет — auto constexpr const hint = base::annotation_of(identify<Type>{});
320 Возвращает make_invoker( [](auto&& callback, auto&& next_callback, auto&&... args) { CONTINUABLE_BLOCK_TRY_BEGIN auto continuation_ = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...); invoke_continuation( std::move(continuation_), std::forward<decltype(next_callback)>(next_callback)); CONTINUABLE_BLOCK_TRY_END }, hint)
```

<a id="sym-825714"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 321 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0102(auto&& callback, auto&& next_callback, auto&&... args)
```

Лямбда AST с фрагментами · строки 321–331

```
321 Захват лямбды — []
322 Объявляет — CONTINUABLE_BLOCK_TRY_BEGIN auto continuation_ = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...);
327 Вызывает invoke_continuation( std::move(continuation_), std::forward<decltype(next_callback)>(next_callback))
330 Операция — CONTINUABLE_BLOCK_TRY_END
```

<a id="sym-825715"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 337 · function

```
auto cti::detail::base::decoration::invoker_of(identity<T>)
```

AST с фрагментами · строки 337–350

```
338 Возвращает make_invoker( [](auto&& callback, auto&& next_callback, auto&&... args) { CONTINUABLE_BLOCK_TRY_BEGIN auto result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...); invoke_no_except(std::forward<decltype(next_callback)>(next_callback), std::move(result)); CONTINUABLE_BLOCK_TRY_END }, identify<T>{})
```

<a id="sym-825716"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 339 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0202(auto&& callback, auto&& next_callback, auto&&... args)
```

Лямбда AST с фрагментами · строки 339–348

```
339 Захват лямбды — []
340 Объявляет — CONTINUABLE_BLOCK_TRY_BEGIN auto result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...);
345 Вызывает invoke_no_except(std::forward<decltype(next_callback)>(next_callback), std::move(result))
347 Операция — CONTINUABLE_BLOCK_TRY_END
```

<a id="sym-825717"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0302

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 349 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0302(auto&& callback, auto&& next_callback, auto&&... args)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-825717)

<a id="sym-825718"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 354 · function

```
auto cti::detail::base::decoration::invoker_of(identity<types::plain_tag<T>>)
```

AST с фрагментами · строки 354–367

```
355 Возвращает make_invoker( [](auto&& callback, auto&& next_callback, auto&&... args) { CONTINUABLE_BLOCK_TRY_BEGIN types::plain_tag<T> result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...); invoke_no_except(std::forward<decltype(next_callback)>(next_callback), std::move(result).consume()); CONTINUABLE_BLOCK_TRY_END }, identify<T>{})
```

<a id="sym-825719"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0402

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 356 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0402(auto&& callback, auto&& next_callback, auto&&... args)
```

Лямбда AST с фрагментами · строки 356–365

```
356 Захват лямбды — []
357 Объявляет — CONTINUABLE_BLOCK_TRY_BEGIN types::plain_tag<T> result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...);
362 Вызывает invoke_no_except(std::forward<decltype(next_callback)>(next_callback), std::move(result).consume())
364 Операция — CONTINUABLE_BLOCK_TRY_END
```

<a id="sym-825720"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0502

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 366 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0502(auto&& callback, auto&& next_callback, auto&&... args)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-825720)

<a id="sym-825721"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 370 · function

```
auto cti::detail::base::decoration::invoker_of(identity<void>)
```

AST с фрагментами · строки 370–382

```
371 Возвращает make_invoker( [](auto&& callback, auto&& next_callback, auto&&... args) { CONTINUABLE_BLOCK_TRY_BEGIN invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...); invoke_void_no_except( identity<traits::unrefcv_t<decltype(args)>...>{}, std::forward<decltype(next_callback)>(next_callback)); CONTINUABLE_BLOCK_TRY_END }, identity<>{})
```

<a id="sym-825722"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0602

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 372 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0602(auto&& callback, auto&& next_callback, auto&&... args)
```

Лямбда AST с фрагментами · строки 372–380

```
372 Захват лямбды — []
373 Объявляет — CONTINUABLE_BLOCK_TRY_BEGIN invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...);
376 Вызывает invoke_void_no_except( identity<traits::unrefcv_t<decltype(args)>...>{}, std::forward<decltype(next_callback)>(next_callback))
379 Операция — CONTINUABLE_BLOCK_TRY_END
```

<a id="sym-825723"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0702

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 381 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0702(auto&& callback, auto&& next_callback, auto&&... args)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-825723)

<a id="sym-825724"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 385 · function

```
auto cti::detail::base::decoration::invoker_of(identity<empty_result>)
```

AST с фрагментами · строки 385–400

```
386 Возвращает make_invoker( [](auto&& callback, auto&& next_callback, auto&&... args) { (void)next_callback; CONTINUABLE_BLOCK_TRY_BEGIN empty_result result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...); // Don't invoke anything here since returning an empty result // aborts the asynchronous chain effectively. (void)result; CONTINUABLE_BLOCK_TRY_END }, identity<>{})
```

<a id="sym-825725"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0802

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 387 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0802(auto&& callback, auto&& next_callback, auto&&... args)
```

Лямбда AST с фрагментами · строки 387–398

```
387 Захват лямбды — []
388 Операция — (void)next_callback
389 Объявляет — CONTINUABLE_BLOCK_TRY_BEGIN empty_result result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...);
396 Операция — (void)result
397 Операция — CONTINUABLE_BLOCK_TRY_END
```

<a id="sym-825726"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0902

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 399 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0902(auto&& callback, auto&& next_callback, auto&&... args)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-825726)

<a id="sym-825727"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 403 · function

```
auto cti::detail::base::decoration::invoker_of(identity<cancellation_result>)
```

AST с фрагментами · строки 403–420

```
404 Возвращает make_invoker( [](auto&& callback, auto&& next_callback, auto&&... args) { (void)next_callback; CONTINUABLE_BLOCK_TRY_BEGIN cancellation_result result = invoke_callback( std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...); // Forward the cancellation to the next available exception handler invoke_no_except(std::forward<decltype(next_callback)>(next_callback), exception_arg_t{}, exception_t{}); (void)result; CONTINUABLE_BLOCK_TRY_END }, identity<>{})
```

<a id="sym-825728"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0a02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 405 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0a02(auto&& callback, auto&& next_callback, auto&&... args)
```

Лямбда AST с фрагментами · строки 405–418

```
405 Захват лямбды — []
406 Операция — (void)next_callback
407 Объявляет — CONTINUABLE_BLOCK_TRY_BEGIN cancellation_result result = invoke_callback( std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...);
413 Вызывает invoke_no_except(std::forward<decltype(next_callback)>(next_callback), exception_arg_t{}, exception_t{})
416 Операция — (void)result
417 Операция — CONTINUABLE_BLOCK_TRY_END
```

<a id="sym-825729"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0b02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 419 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0b02(auto&& callback, auto&& next_callback, auto&&... args)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-825729)

<a id="sym-825730"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 423 · function

```
auto cti::detail::base::decoration::invoker_of(identity<exceptional_result>)
```

AST с фрагментами · строки 423–439

```
424 Возвращает make_invoker( [](auto&& callback, auto&& next_callback, auto&&... args) { util::unused(callback, next_callback, args...); CONTINUABLE_BLOCK_TRY_BEGIN exceptional_result result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...); // Forward the exception to the next available exception handler invoke_no_except(std::forward<decltype(next_callback)>(next_callback), exception_arg_t{}, std::move(result).get_exception()); CONTINUABLE_BLOCK_TRY_END }, identity<>{})
```

<a id="sym-825731"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0c02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 425 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0c02(auto&& callback, auto&& next_callback, auto&&... args)
```

Лямбда AST с фрагментами · строки 425–437

```
425 Захват лямбды — []
426 Вызывает util::unused(callback, next_callback, args...)
427 Объявляет — CONTINUABLE_BLOCK_TRY_BEGIN exceptional_result result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...);
433 Вызывает invoke_no_except(std::forward<decltype(next_callback)>(next_callback), exception_arg_t{}, std::move(result).get_exception())
436 Операция — CONTINUABLE_BLOCK_TRY_END
```

<a id="sym-825732"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0d02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 438 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0d02(auto&& callback, auto&& next_callback, auto&&... args)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-825732)

<a id="sym-825733"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 443 · function

```
auto cti::detail::base::decoration::invoker_of(identity<result<Args...>>)
```

AST с фрагментами · строки 443–478

```
444 Возвращает make_invoker( [](auto&& callback, auto&& next_callback, auto&&... args) { CONTINUABLE_BLOCK_TRY_BEGIN result<Args...> result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...); if (result.is_value()) { // Workaround for MSVC not capturing the reference // correctly inside the lambda. using Next = decltype(next_callback); traits::unpack( [&](auto&&... values) { invoke_no_except(std::forward<Next>(next_callback), std::forward<decltype(values)>(values)...); }, std::move(result)); } else if (result.is_exception()) { // Forward the exception to the next available handler invoke_no_except(std::forward<decltype(next_callback)>( next_callback), exception_arg_t{}, std::move(result).get_exception()); } else { // Aborts the continuation of the chain assert(result.is_empty()); } // Otherwise the result is empty and we are cancelling our // asynchronous chain. CONTINUABLE_BLOCK_TRY_END }, identity<Args...>{})
```

<a id="sym-825734"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0e02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 445 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0e02(auto&& callback, auto&& next_callback, auto&&... args)
```

Лямбда AST с фрагментами · строки 445–476

```
445 Захват лямбды — []
446 Объявляет — CONTINUABLE_BLOCK_TRY_BEGIN result<Args...> result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...);
450 Если (result.is_value())
453   Операция — using Next = decltype(next_callback);
455   Вызывает traits::unpack( [&](auto&&... values) { invoke_no_except(std::forward<Next>(next_callback), std::forward<decltype(values)>(values)...); }, std::move(result))
462 Иначе
462   Если (result.is_exception())
464     Вызывает invoke_no_except(std::forward<decltype(next_callback)>( next_callback), exception_arg_t{}, std::move(result).get_exception())
468   Иначе
470     Вызывает assert(result.is_empty())
475 Операция — CONTINUABLE_BLOCK_TRY_END
```

<a id="sym-825735"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c0e02::__anon933e0c3c0f02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 456 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c0e02::__anon933e0c3c0f02(auto&&... values)
```

Лямбда AST · строки 456–459

```
456 Захват лямбды — [&]
457 Вызывает invoke_no_except(std::forward<Next>(next_callback), std::forward<decltype(values)>(values)...)
```

<a id="sym-825736"></a>

## cti::detail::base::decoration::invoker_of::__anon933e0c3c1002

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 477 · function

```
cti::detail::base::decoration::invoker_of::__anon933e0c3c1002(auto&& callback, auto&& next_callback, auto&&... args)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-825736)

<a id="sym-825737"></a>

## cti::detail::base::decoration::sequenced_unpack_invoker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 482 · function

```
auto cti::detail::base::decoration::sequenced_unpack_invoker()
```

AST с фрагментами · строки 482–500

```
483 Возвращает [](auto&& callback, auto&& next_callback, auto&&... args) { CONTINUABLE_BLOCK_TRY_BEGIN auto result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...); // Workaround for MSVC not capturing the reference // correctly inside the lambda. using Next = decltype(next_callback); traits::unpack( [&](auto&&... values) { invoke_no_except(std::forward<Next>(next_callback), std::forward<decltype(values)>(values)...); }, std::move(result)); CONTINUABLE_BLOCK_TRY_END }
```

<a id="sym-825738"></a>

## cti::detail::base::decoration::sequenced_unpack_invoker::__anon933e0c3c1102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 483 · function

```
cti::detail::base::decoration::sequenced_unpack_invoker::__anon933e0c3c1102(auto&& callback, auto&& next_callback, auto&&... args)
```

Лямбда AST с фрагментами · строки 483–499

```
483 Захват лямбды — []
484 Объявляет — CONTINUABLE_BLOCK_TRY_BEGIN auto result = invoke_callback(std::forward<decltype(callback)>(callback), std::forward<decltype(args)>(args)...);
490 Операция — using Next = decltype(next_callback);
492 Вызывает traits::unpack( [&](auto&&... values) { invoke_no_except(std::forward<Next>(next_callback), std::forward<decltype(values)>(values)...); }, std::move(result))
498 Операция — CONTINUABLE_BLOCK_TRY_END
```

<a id="sym-825739"></a>

## cti::detail::base::decoration::sequenced_unpack_invoker::__anon933e0c3c1102::__anon933e0c3c1202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 493 · function

```
cti::detail::base::decoration::sequenced_unpack_invoker::__anon933e0c3c1102::__anon933e0c3c1202(auto&&... values)
```

Лямбда AST · строки 493–496

```
493 Захват лямбды — [&]
494 Вызывает invoke_no_except(std::forward<Next>(next_callback), std::forward<decltype(values)>(values)...)
```

<a id="sym-825740"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 504 · function

```
auto cti::detail::base::decoration::invoker_of(identity<std::pair<First,Second>>)
```

AST · строки 504–506

```
505 Возвращает make_invoker(sequenced_unpack_invoker(), identity<First, Second>{})
```

<a id="sym-825741"></a>

## cti::detail::base::decoration::invoker_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 510 · function

```
auto cti::detail::base::decoration::invoker_of(identity<std::tuple<Args...>>)
```

AST · строки 510–512

```
511 Возвращает make_invoker(sequenced_unpack_invoker(), identity<Args...>{})
```

<a id="sym-825742"></a>

## cti::detail::base::on_executor

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 521 · function

```
void cti::detail::base::on_executor(types::this_thread_executor_tag,Invoker && invoker,Callback && callback,NextCallback && next_callback,Args &&...args)
```

AST · строки 521–529

```
526 Вызывает std::forward<Invoker>(invoker)(std::forward<Callback>(callback), std::forward<NextCallback>(next_callback), std::forward<Args>(args)...)
```

<a id="sym-825743"></a>

## cti::detail::base::work_proxy::work_proxy

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 535 · function

```
cti::detail::base::work_proxy::work_proxy(Invoker && invoker,Callback && callback,NextCallback && next_callback,std::tuple<Args...> && args)
```

AST · строки 535–539

```
537 Инициализирует — : invoker_(std::move(invoker)), callback_(std::move(callback)), next_callback_(std::move(next_callback)), args_(std::move(args))
538 Пустое тело функции.
```

<a id="sym-825744"></a>

## cti::detail::base::work_proxy::~work_proxy

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 540 · prototype

```
cti::detail::base::work_proxy::~work_proxy()
```

Явное объявление · строки 540–540

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825745"></a>

## cti::detail::base::work_proxy::work_proxy

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 541 · prototype

```
cti::detail::base::work_proxy::work_proxy(work_proxy &&)
```

Явное объявление · строки 541–541

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825746"></a>

## cti::detail::base::work_proxy::work_proxy

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 542 · prototype

```
cti::detail::base::work_proxy::work_proxy(work_proxy const &)
```

Явное объявление · строки 542–542

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825747"></a>

## cti::detail::base::work_proxy::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 543 · prototype

```
work_proxy & cti::detail::base::work_proxy::operator =(work_proxy &&)
```

Явное объявление · строки 543–543

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825748"></a>

## cti::detail::base::work_proxy::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 544 · prototype

```
work_proxy & cti::detail::base::work_proxy::operator =(work_proxy const &)
```

Явное объявление · строки 544–544

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825749"></a>

## cti::detail::base::work_proxy::set_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 546 · function

```
void cti::detail::base::work_proxy::set_value()
```

AST · строки 546–556

```
547 Вызывает traits::unpack( [&](auto&&... captured_args) { // Just use the packed dispatch method which dispatches the work_proxy // on the current thread. std::move(invoker_)( std::move(callback_), std::move(next_callback_), std::forward<decltype(captured_args)>(captured_args)...); }, std::move(args_))
```

<a id="sym-825750"></a>

## cti::detail::base::work_proxy::set_value::__anon933e0c3c1302

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 548 · function

```
cti::detail::base::work_proxy::set_value::__anon933e0c3c1302(auto&&... captured_args)
```

Лямбда AST · строки 548–554

```
548 Захват лямбды — [&]
551 Вызывает std::move(invoker_)( std::move(callback_), std::move(next_callback_), std::forward<decltype(captured_args)>(captured_args)...)
```

<a id="sym-825751"></a>

## cti::detail::base::work_proxy::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 558 · function

```
void cti::detail::base::work_proxy::operator ()()
```

AST · строки 558–560

```
559 Вызывает std::move(*this).set_value()
```

<a id="sym-825752"></a>

## cti::detail::base::work_proxy::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 562 · function

```
void cti::detail::base::work_proxy::operator ()(exception_arg_t,exception_t exception)
```

AST · строки 562–564

```
563 Вызывает std::move(next_callback_)(exception_arg_t{}, std::move(exception))
```

<a id="sym-825753"></a>

## cti::detail::base::work_proxy::set_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 566 · function

```
void cti::detail::base::work_proxy::set_exception(exception_t exception)
```

AST · строки 566–568

```
567 Вызывает std::move(next_callback_)(exception_arg_t{}, std::move(exception))
```

<a id="sym-825754"></a>

## cti::detail::base::work_proxy::set_canceled

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 570 · function

```
void cti::detail::base::work_proxy::set_canceled()
```

AST · строки 570–572

```
571 Вызывает std::move(next_callback_)(exception_arg_t{}, exception_t{})
```

<a id="sym-825755"></a>

## cti::detail::base::work_proxy::operator bool

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 574 · function

```
cti::detail::base::work_proxy::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 574–576

```
575 Возвращает true
```

<a id="sym-825756"></a>

## cti::detail::base::on_executor

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 588 · function

```
void cti::detail::base::on_executor(Executor && executor,Invoker && invoker,Callback && callback,NextCallback && next_callback,Args &&...args)
```

AST · строки 588–601

```
594 Операция — using work_proxy_t = work_proxy<Invoker, std::decay_t<Callback>, std::decay_t<NextCallback>, std::decay_t<Args>...>;
597 Вызывает std::forward<Executor>(executor)(work_proxy_t( std::forward<Invoker>(invoker), std::forward<Callback>(callback), std::forward<NextCallback>(next_callback), std::make_tuple(std::forward<Args>(args)...)))
```

<a id="sym-825757"></a>

## cti::detail::base::callbacks::proto::result_handler_base::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 624 · function

```
void cti::detail::base::callbacks::proto::result_handler_base::operator ()(Args...args)
```

AST · строки 624–627

```
626 Вызывает std::move(static_cast<Base*>(this)->next_callback_)(std::move(args)...)
```

<a id="sym-825758"></a>

## cti::detail::base::callbacks::proto::result_handler_base::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 632 · function

```
void cti::detail::base::callbacks::proto::result_handler_base::operator ()(Args...args)
```

AST · строки 632–647

```
635 Объявляет — constexpr auto result = identify<decltype(decoration::invoke_callback( std::move(static_cast<Base*>(this)->callback_), std::move(args)...))>{};
639 Объявляет — auto invoker = decoration::invoker_of(result);
642 Вызывает on_executor(std::move(static_cast<Base*>(this)->executor_), std::move(invoker), std::move(static_cast<Base*>(this)->callback_), std::move(static_cast<Base*>(this)->next_callback_), std::move(args)...)
```

<a id="sym-825759"></a>

## cti::detail::base::callbacks::proto::error_handler_base::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 655 · function

```
void cti::detail::base::callbacks::proto::error_handler_base::operator ()(exception_arg_t tag,exception_t exception)
```

AST · строки 655–659

```
657 Вызывает std::move(static_cast<Base*>(this)->next_callback_)(tag, std::move(exception))
```

<a id="sym-825760"></a>

## cti::detail::base::callbacks::proto::error_handler_base::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 664 · function

```
void cti::detail::base::callbacks::proto::error_handler_base::operator ()(exception_arg_t,exception_t exception)
```

AST · строки 664–677

```
665 Объявляет — constexpr auto result = identify<decltype(decoration::invoke_callback( std::move(static_cast<Base*>(this)->callback_), exception_arg_t{}, std::move(exception)))>{};
669 Объявляет — auto invoker = decoration::invoker_of(result);
672 Вызывает on_executor(std::move(static_cast<Base*>(this)->executor_), std::move(invoker), std::move(static_cast<Base*>(this)->callback_), std::move(static_cast<Base*>(this)->next_callback_), exception_arg_t{}, std::move(exception))
```

<a id="sym-825761"></a>

## cti::detail::base::callbacks::callback_base::callback_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 706 · function

```
cti::detail::base::callbacks::callback_base::callback_base(Callback callback,Executor executor,NextCallback next_callback)
```

AST · строки 706–710

```
708 Инициализирует — : callback_(std::move(callback)), executor_(std::move(executor)), next_callback_(std::move(next_callback))
709 Пустое тело функции.
```

<a id="sym-825762"></a>

## cti::detail::base::callbacks::callback_base::set_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 726 · function

```
void cti::detail::base::callbacks::callback_base::set_value(Args...args)
```

AST · строки 726–728

```
727 Вызывает std::move (*this)(std::move(args)...)
```

<a id="sym-825763"></a>

## cti::detail::base::callbacks::callback_base::set_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 731 · function

```
void cti::detail::base::callbacks::callback_base::set_exception(exception_t exception)
```

AST · строки 731–733

```
732 Вызывает std::move (*this)(exception_arg_t{}, std::move(exception))
```

<a id="sym-825764"></a>

## cti::detail::base::callbacks::callback_base::set_canceled

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 735 · function

```
void cti::detail::base::callbacks::callback_base::set_canceled()
```

AST · строки 735–737

```
736 Вызывает std::move (*this)(exception_arg_t{}, exception_t{})
```

<a id="sym-825765"></a>

## cti::detail::base::callbacks::callback_base::operator bool

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 740 · function

```
cti::detail::base::callbacks::callback_base::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 740–742

```
741 Возвращает true
```

<a id="sym-825766"></a>

## cti::detail::base::callbacks::make_callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 748 · function

```
auto cti::detail::base::callbacks::make_callback(Callback && callback,Executor && executor,NextCallback && next_callback)
```

AST · строки 748–755

```
750 Возвращает callback_base<Hint, HandleResults, HandleErrors, std::decay_t<Callback>, std::decay_t<Executor>, std::decay_t<NextCallback>>{ std::forward<Callback>(callback), std::forward<Executor>(executor), std::forward<NextCallback>(next_callback)}
```

<a id="sym-825767"></a>

## cti::detail::base::callbacks::final_callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 760 · function

```
void cti::detail::base::callbacks::final_callback::operator ()(Args...)
```

AST · строки 760–761

```
760 Пустое тело функции.
```

<a id="sym-825768"></a>

## cti::detail::base::callbacks::final_callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 763 · function

```
void cti::detail::base::callbacks::final_callback::operator ()(exception_arg_t,exception_t exception)
```

AST · строки 763–792

```
772 Если (bool(exception))
773   Ветка препроцессора — #ifndef CONTINUABLE_WITH_UNHANDLED_EXCEPTIONS
777     Ветка препроцессора — #if defined(CONTINUABLE_HAS_EXCEPTIONS)
778       Защищённый блок — try
779         Вызывает std::rethrow_exception(exception)
780         Обработчик исключения — catch (std::exception const& unhandled)
781           Объявляет — char const* const what = unhandled.what();
782           Операция — (void)what
783           Вызывает CTI_DETAIL_TRAP()
784         Обработчик исключения — catch (...)
785           Вызывает CTI_DETAIL_TRAP()
787       Ветка препроцессора — #else
788         Вызывает CTI_DETAIL_TRAP()
```

<a id="sym-825769"></a>

## cti::detail::base::callbacks::final_callback::set_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 794 · function

```
void cti::detail::base::callbacks::final_callback::set_value(Args...args)
```

AST · строки 794–796

```
795 Вызывает std::move (*this)(std::forward<Args>(args)...)
```

<a id="sym-825770"></a>

## cti::detail::base::callbacks::final_callback::set_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 798 · function

```
void cti::detail::base::callbacks::final_callback::set_exception(exception_t exception)
```

AST · строки 798–801

```
800 Вызывает std::move (*this)(exception_arg_t{}, std::move(exception))
```

<a id="sym-825771"></a>

## cti::detail::base::callbacks::final_callback::set_canceled

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 803 · function

```
void cti::detail::base::callbacks::final_callback::set_canceled()
```

AST · строки 803–805

```
804 Вызывает std::move (*this)(exception_arg_t{}, exception_t{})
```

<a id="sym-825772"></a>

## cti::detail::base::callbacks::final_callback::operator bool

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 807 · function

```
cti::detail::base::callbacks::final_callback::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 807–809

```
808 Возвращает true
```

<a id="sym-825773"></a>

## cti::detail::base::next_hint_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 816 · function

```
auto cti::detail::base::next_hint_of(std::integral_constant<handle_results,handle_results::yes>,identity<T>,identity<Args...>)
```

AST с фрагментами · строки 816–824

```
819 Операция — using Result = decltype( decoration::invoke_callback(std::declval<T>(), std::declval<Args>()...));
823 Возвращает decltype(decoration::invoker_of(identify<Result>{}).hint()){}
```

<a id="sym-825774"></a>

## cti::detail::base::next_hint_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 828 · function

```
auto cti::detail::base::next_hint_of(std::integral_constant<handle_results,handle_results::no>,identity<T>,identity<Args...> current)
```

AST · строки 828–831

```
830 Возвращает current
```

<a id="sym-825775"></a>

## cti::detail::base::detail::exception_stripper_proxy::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 839 · function

```
decltype(util::invoke (std::declval<Callable> (),std::declval<Args> ()...)) cti::detail::base::detail::exception_stripper_proxy::operator ()(exception_arg_t,Args &&...args)
```

AST · строки 839–844

```
842 Возвращает util::invoke(std::move(callable_), // std::forward<decltype(args)>(args)...)
```

<a id="sym-825776"></a>

## cti::detail::base::strip_exception_arg

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 850 · function

```
auto cti::detail::base::strip_exception_arg(Callable && callable)
```

AST · строки 850–853

```
851 Операция — using proxy = detail::exception_stripper_proxy<traits::unrefcv_t<Callable>>;
852 Возвращает proxy{std::forward<Callable>(callable)}
```

<a id="sym-825777"></a>

## cti::detail::base::chained_continuation::chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 870 · function

```
cti::detail::base::chained_continuation::chained_continuation(Continuation continuation,Callback callback,Executor executor)
```

AST · строки 870–874

```
872 Инициализирует — : continuation_(std::move(continuation)), callback_(std::move(callback)), executor_(std::move(executor))
873 Пустое тело функции.
```

<a id="sym-825778"></a>

## cti::detail::base::chained_continuation::chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 876 · prototype

```
cti::detail::base::chained_continuation::chained_continuation()
```

Явное объявление · строки 876–876

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825779"></a>

## cti::detail::base::chained_continuation::~chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 877 · prototype

```
cti::detail::base::chained_continuation::~chained_continuation()
```

Явное объявление · строки 877–877

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825780"></a>

## cti::detail::base::chained_continuation::chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 878 · prototype

```
cti::detail::base::chained_continuation::chained_continuation(chained_continuation const &)
```

Явное объявление · строки 878–878

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825781"></a>

## cti::detail::base::chained_continuation::chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 879 · prototype

```
cti::detail::base::chained_continuation::chained_continuation(chained_continuation &&)
```

Явное объявление · строки 879–879

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825782"></a>

## cti::detail::base::chained_continuation::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 880 · prototype

```
chained_continuation & cti::detail::base::chained_continuation::operator =(chained_continuation const &)
```

Явное объявление · строки 880–880

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825783"></a>

## cti::detail::base::chained_continuation::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 881 · prototype

```
chained_continuation & cti::detail::base::chained_continuation::operator =(chained_continuation &&)
```

Явное объявление · строки 881–881

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825784"></a>

## cti::detail::base::chained_continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 884 · function

```
void cti::detail::base::chained_continuation::operator ()(NextCallback && next_callback)
```

AST · строки 884–920

```
893 Объявляет — auto proxy = callbacks::make_callback<identity<Args...>, HandleResults, HandleErrors>( std::move(callback_), std::move(executor_), std::forward<decltype(next_callback)>(next_callback));
899 Объявляет — bool const is_ready = util::as_const(continuation_)(is_ready_arg_t{});
901 Если (is_ready)
904   Объявляет — auto result = std::move(continuation_)(unpack_arg_t{});
906   Если (result.is_value())
907     Вызывает traits::unpack(std::move(proxy), std::move(result))
908   Иначе
908     Если (result.is_exception())
909       Вызывает util::invoke(std::move(proxy), exception_arg_t{}, std::move(result.get_exception()))
911     Иначе
912       Вызывает assert(result.is_empty())
914 Иначе
918   Вызывает util::invoke(std::move(continuation_), std::move(proxy))
```

<a id="sym-825785"></a>

## cti::detail::base::chained_continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 922 · function

```
bool cti::detail::base::chained_continuation::operator ()(is_ready_arg_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 922–924

```
923 Возвращает false
```

<a id="sym-825786"></a>

## cti::detail::base::chained_continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 926 · function

```
result<NextArgs...> cti::detail::base::chained_continuation::operator ()(unpack_arg_t)
```

Передаёт управление CTI_DETAIL_UNREACHABLE без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 926–928

```
927 Вызывает CTI_DETAIL_UNREACHABLE()
```

<a id="sym-825787"></a>

## cti::detail::base::chained_continuation::chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 941 · function

```
cti::detail::base::chained_continuation::chained_continuation(ready_continuation<Args...> continuation,Callback callback,Executor executor)
```

AST · строки 941–945

```
943 Инициализирует — : continuation_(std::move(continuation)), callback_(std::move(callback)), executor_(std::move(executor))
944 Пустое тело функции.
```

<a id="sym-825788"></a>

## cti::detail::base::chained_continuation::chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 947 · prototype

```
cti::detail::base::chained_continuation::chained_continuation()
```

Явное объявление · строки 947–947

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825789"></a>

## cti::detail::base::chained_continuation::~chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 948 · prototype

```
cti::detail::base::chained_continuation::~chained_continuation()
```

Явное объявление · строки 948–948

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825790"></a>

## cti::detail::base::chained_continuation::chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 949 · prototype

```
cti::detail::base::chained_continuation::chained_continuation(chained_continuation const &)
```

Явное объявление · строки 949–949

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825791"></a>

## cti::detail::base::chained_continuation::chained_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 950 · prototype

```
cti::detail::base::chained_continuation::chained_continuation(chained_continuation &&)
```

Явное объявление · строки 950–950

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825792"></a>

## cti::detail::base::chained_continuation::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 951 · prototype

```
chained_continuation & cti::detail::base::chained_continuation::operator =(chained_continuation const &)
```

Явное объявление · строки 951–951

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825793"></a>

## cti::detail::base::chained_continuation::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 952 · prototype

```
chained_continuation & cti::detail::base::chained_continuation::operator =(chained_continuation &&)
```

Явное объявление · строки 952–952

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825794"></a>

## cti::detail::base::chained_continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 955 · function

```
void cti::detail::base::chained_continuation::operator ()(NextCallback && next_callback)
```

AST · строки 955–971

```
956 Объявляет — auto proxy = callbacks::make_callback<identity<Args...>, HandleResults, HandleErrors>( std::move(callback_), std::move(executor_), std::forward<decltype(next_callback)>(next_callback));
962 Объявляет — auto result = std::move(continuation_)(unpack_arg_t{});
963 Если (result.is_value())
964   Вызывает traits::unpack(std::move(proxy), std::move(result))
965 Иначе
965   Если (result.is_exception())
966     Вызывает util::invoke(std::move(proxy), exception_arg_t{}, std::move(result.get_exception()))
968   Иначе
969     Вызывает assert(result.is_empty())
```

<a id="sym-825795"></a>

## cti::detail::base::chained_continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 973 · function

```
bool cti::detail::base::chained_continuation::operator ()(is_ready_arg_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 973–975

```
974 Возвращает false
```

<a id="sym-825796"></a>

## cti::detail::base::chained_continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 977 · function

```
result<NextArgs...> cti::detail::base::chained_continuation::operator ()(unpack_arg_t)
```

Передаёт управление CTI_DETAIL_UNREACHABLE без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 977–979

```
978 Вызывает CTI_DETAIL_UNREACHABLE()
```

<a id="sym-825797"></a>

## cti::detail::base::chain_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 995 · function

```
auto cti::detail::base::chain_continuation(Continuation && continuation,Callback && callback,Executor && executor)
```

AST · строки 995–1017

```
997 Операция — static_assert(is_continuable<std::decay_t<Continuation>>{}, "Expected a continuation!");
1000 Операция — using Hint = decltype(base::annotation_of(identify<Continuation>()));
1001 Объявляет — constexpr auto next_hint = next_hint_of(std::integral_constant<handle_results, HandleResults>{}, identify<decltype(callback)>{}, Hint{});
1005 Объявляет — auto ownership = attorney::ownership_of(continuation);
1006 Объявляет — auto data = attorney::consume(std::forward<Continuation>(continuation).finish());
1009 Операция — using continuation_t = chained_continuation< Hint, traits::unrefcv_t<decltype(next_hint)>, HandleResults, HandleErrors, decltype(data), traits::unrefcv_t<Callback>, traits::unrefcv_t<Executor>>;
1013 Возвращает attorney::create_from_raw( continuation_t(std::move(data), std::forward<Callback>(callback), std::forward<Executor>(executor)), next_hint, ownership)
```

<a id="sym-825798"></a>

## cti::detail::base::finalize_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 1024 · function

```
void cti::detail::base::finalize_continuation(continuable_base<Data,identity<Args...>> && continuation)
```

AST · строки 1024–1033

```
1026 Ветка препроцессора — #ifdef CONTINUABLE_WITH_CUSTOM_FINAL_CALLBACK
1027   Вызывает invoke_continuation(std::move(continuation), CONTINUABLE_WITH_CUSTOM_FINAL_CALLBACK<Args...>{})
1029   Ветка препроцессора — #else // CONTINUABLE_WITH_CUSTOM_FINAL_CALLBACK
1030     Вызывает invoke_continuation(std::move(continuation), callbacks::final_callback<Args...>{})
```

<a id="sym-825799"></a>

## cti::detail::base::supplier_callback::supplier_callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 1054 · function

```
cti::detail::base::supplier_callback::supplier_callback(T data)
```

AST · строки 1054–1055

```
1054 Инициализирует — : data_(std::move(data))
1054 Пустое тело функции.
```

<a id="sym-825800"></a>

## cti::detail::base::supplier_callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 1058 · function

```
auto cti::detail::base::supplier_callback::operator ()(Args...)
```

Возвращает результат std::move с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1060

```
1059 Возвращает std::move(data_)
```

<a id="sym-825801"></a>

## cti::detail::base::wrap_continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 1065 · function

```
auto cti::detail::base::wrap_continuation(Continuation && continuation)
```

AST · строки 1065–1069

```
1066 Вызывает continuation.freeze()
1067 Возвращает supplier_callback<std::decay_t<Continuation>>( std::forward<Continuation>(continuation))
```

<a id="sym-825802"></a>

## cti::detail::base::convert_to::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 1074 · function

```
std::tuple<Args...> cti::detail::base::convert_to::operator ()(Args...args)
```

AST · строки 1074–1076

```
1075 Возвращает std::make_tuple(std::move(args)...)
```

<a id="sym-825803"></a>

## cti::detail::base::convert_to::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 1080 · function

```
T cti::detail::base::convert_to::operator ()(T arg)
```

Возвращает результат std::move с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1080–1082

```
1081 Возвращает std::move(arg)
```

<a id="sym-825804"></a>

## cti::detail::base::convert_to::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/base.hpp, строка 1086 · function

```
void cti::detail::base::convert_to::operator ()()
```

AST · строки 1086–1087

```
1086 Пустое тело функции.
```

<a id="sym-825805"></a>

## cti::detail::types::plain_tag::plain_tag

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/types.hpp, строка 77 · function

```
cti::detail::types::plain_tag::plain_tag(O && value)
```

AST · строки 77–78

```
77 Инициализирует — : value_(std::forward<O>(value))
77 Пустое тело функции.
```

<a id="sym-825806"></a>

## cti::detail::types::plain_tag::plain_tag

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/types.hpp, строка 79 · function

```
cti::detail::types::plain_tag::plain_tag(T value)
```

AST · строки 79–80

```
79 Инициализирует — : value_(std::move(value))
79 Пустое тело функции.
```

<a id="sym-825807"></a>

## cti::detail::types::plain_tag::consume

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/core/types.hpp, строка 82 · function

```
T && cti::detail::types::plain_tag::consume()
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–84

```
83 Возвращает std::move(value_)
```

<a id="sym-825808"></a>

## cti::detail::asio::promise_resolver::promise_resolver

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 115 · function

```
cti::detail::asio::promise_resolver::promise_resolver(Promise promise,Token token)
```

AST · строки 115–117

```
116 Инициализирует — : promise_(std::move(promise)) , token_(std::move(token))
117 Пустое тело функции.
```

<a id="sym-825809"></a>

## cti::detail::asio::promise_resolver::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 120 · function

```
void cti::detail::asio::promise_resolver::operator ()(T &&...args)
```

AST · строки 120–122

```
121 Вызывает promise_.set_value(std::forward<T>(args)...)
```

<a id="sym-825810"></a>

## cti::detail::asio::promise_resolver::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 125 · function

```
void cti::detail::asio::promise_resolver::operator ()(error_code_t e,T &&...args)
```

AST · строки 125–143

```
126 Если (e)
127   Если (!token_.is_ignored(e))
128     Если (token_.is_cancellation(e))
129       Вызывает promise_.set_canceled()
130       Завершает вызов без значения
131     Иначе
132       Ветка препроцессора — #if defined(CONTINUABLE_HAS_EXCEPTIONS)
133         Вызывает promise_.set_exception( std::make_exception_ptr(system_error_t(std::move(e))))
135         Ветка препроцессора — #else
136           Вызывает promise_.set_exception(exception_t(e.value(), e.category()))
138       Завершает вызов без значения
142 Вызывает promise_.set_value(std::forward<T>(args)...)
```

<a id="sym-825811"></a>

## cti::detail::asio::promise_resolver_handler

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 153 · function

```
auto cti::detail::asio::promise_resolver_handler(Promise && promise,Token && token)
```

AST · строки 153–156

```
154 Возвращает promise_resolver<std::decay_t<Promise>, std::decay_t<Token>>( std::forward<Promise>(promise), std::forward<Token>(token))
```

<a id="sym-825812"></a>

## cti::detail::asio::initiate_make_continuable::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 170 · function

```
auto cti::detail::asio::initiate_make_continuable::operator ()(Continuation && continuation)
```

AST · строки 170–173

```
171 Возвращает base::attorney::create_from(std::forward<Continuation>(continuation), identity<Args...>{}, util::ownership{})
```

<a id="sym-825813"></a>

## cti::detail::asio::initiate_make_continuable::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 183 · function

```
auto cti::detail::asio::initiate_make_continuable::operator ()(Continuation && continuation)
```

AST · строки 183–186

```
184 Возвращает base::attorney::create_from(std::forward<Continuation>(continuation), identity<Args...>{}, util::ownership{})
```

<a id="sym-825814"></a>

## cti::detail::asio::map_default::map_default

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 194 · function

```
cti::detail::asio::map_default::map_default()
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-825815"></a>

## cti::detail::asio::map_default::is_cancellation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 196 · function

```
bool cti::detail::asio::map_default::is_cancellation(error_code_t const & ec) const
```

Результат определяет оператор == для левого операнда ec и правого операнда basic_errors_t::operation_aborted.

AST · строки 196–200

```
199 Возвращает ec == basic_errors_t::operation_aborted
```

<a id="sym-825816"></a>

## cti::detail::asio::map_default::is_ignored

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 201 · function

```
bool cti::detail::asio::map_default::is_ignored(error_code_t const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–203

```
202 Возвращает false
```

<a id="sym-825817"></a>

## cti::detail::asio::map_none::map_none

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 207 · function

```
cti::detail::asio::map_none::map_none()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-825818"></a>

## cti::detail::asio::map_none::is_cancellation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 209 · function

```
bool cti::detail::asio::map_none::is_cancellation(error_code_t const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–211

```
210 Возвращает false
```

<a id="sym-825819"></a>

## cti::detail::asio::map_none::is_ignored

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 212 · function

```
bool cti::detail::asio::map_none::is_ignored(error_code_t const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–214

```
213 Возвращает false
```

<a id="sym-825820"></a>

## cti::detail::asio::map_ignore::map_ignore

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 220 · function

```
cti::detail::asio::map_ignore::map_ignore(std::array<basic_errors_t,Size> ignored)
```

AST · строки 220–221

```
221 Инициализирует — : ignored_(ignored)
221 Пустое тело функции.
```

<a id="sym-825821"></a>

## cti::detail::asio::map_ignore::is_cancellation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 223 · function

```
bool cti::detail::asio::map_ignore::is_cancellation(error_code_t const & ec) const
```

Результат определяет оператор == для левого операнда ec и правого операнда basic_errors_t::operation_aborted.

AST · строки 223–225

```
224 Возвращает ec == basic_errors_t::operation_aborted
```

<a id="sym-825822"></a>

## cti::detail::asio::map_ignore::is_ignored

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/external/asio.hpp, строка 226 · function

```
bool cti::detail::asio::map_ignore::is_ignored(error_code_t const & ec) const
```

AST · строки 226–233

```
227 Перебор — for (basic_errors_t ignored : ignored_)
228   Если (ec == ignored)
229     Возвращает true
232 Возвращает false
```

<a id="sym-825823"></a>

## cti::detail::operations::async

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/async.hpp, строка 43 · function

```
auto cti::detail::operations::async(Callable && callable,Executor && executor,Args &&...args)
```

AST · строки 43–74

```
44 Операция — using result_t = decltype(util::invoke(std::forward<decltype(callable)>(callable), std::forward<decltype(args)>(args)...));
48 Объявляет — constexpr auto hint = decltype(base::decoration::invoker_of(identity<result_t>{}))::hint();
51 Объявляет — auto continuation = [callable = std::forward<decltype(callable)>(callable), executor = std::forward<decltype(executor)>(executor), args = std::make_tuple(std::forward<decltype(args)>( args)...)](auto&& promise) mutable { auto invoker = base::decoration::invoker_of(identity<result_t>{}); using promise_t = decltype(promise); // Invoke the callback traits::unpack( [&](auto&&... args) mutable { // Invoke the promise through the dedicated invoker // and through the given executor base::on_executor(std::move(executor), std::move(invoker), std::move(callable), std::forward<promise_t>(promise), std::forward<decltype(args)>(args)...); }, std::move(args)); };
72 Возвращает base::attorney::create_from(std::move(continuation), // hint, util::ownership{})
```

<a id="sym-825824"></a>

## cti::detail::operations::async::__anon7118e19a0102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/async.hpp, строка 54 · function

```
cti::detail::operations::async::__anon7118e19a0102(auto&& promise)
```

Лямбда AST · строки 54–70

```
51 Захват лямбды — [callable = std::forward<decltype(callable)>(callable), executor = std::forward<decltype(executor)>(executor), args = std::make_tuple(std::forward<decltype(args)>( args)...)]
55 Объявляет — auto invoker = base::decoration::invoker_of(identity<result_t>{});
57 Операция — using promise_t = decltype(promise);
60 Вызывает traits::unpack( [&](auto&&... args) mutable { // Invoke the promise through the dedicated invoker // and through the given executor base::on_executor(std::move(executor), std::move(invoker), std::move(callable), std::forward<promise_t>(promise), std::forward<decltype(args)>(args)...); }, std::move(args))
```

<a id="sym-825825"></a>

## cti::detail::operations::async::__anon7118e19a0102::__anon7118e19a0202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/async.hpp, строка 61 · function

```
cti::detail::operations::async::__anon7118e19a0102::__anon7118e19a0202(auto&&... args)
```

Лямбда AST · строки 61–68

```
61 Захват лямбды — [&]
64 Вызывает base::on_executor(std::move(executor), std::move(invoker), std::move(callable), std::forward<promise_t>(promise), std::forward<decltype(args)>(args)...)
```

<a id="sym-825826"></a>

## cti::detail::loop_trait::make

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 60 · function

```
auto cti::detail::loop_trait::make(Callable && callable)
```

AST · строки 60–62

```
61 Возвращает make_continuable<Args...>(std::forward<Callable>(callable))
```

<a id="sym-825827"></a>

## cti::detail::operations::loop_frame::loop_frame

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 81 · function

```
cti::detail::operations::loop_frame::loop_frame(Promise promise,Callable callable,ArgsTuple args)
```

AST · строки 81–84

```
82 Инициализирует — : promise_(std::move(promise)), callable_(std::move(callable)), args_(std::move(args))
83 Пустое тело функции.
```

<a id="sym-825828"></a>

## cti::detail::operations::loop_frame::loop

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 86 · function

```
void cti::detail::operations::loop_frame::loop()
```

AST с фрагментами · строки 86–109

```
88 Объявляет — auto me = this->shared_from_this();
90 Вызывает traits::unpack( [&](auto&&... args) mutable { #if defined(CONTINUABLE_HAS_EXCEPTIONS) try { #endif // CONTINUABLE_HAS_EXCEPTIONS util::invoke(callable_, std::forward<decltype(args)>(args)...) .next([me = std::move(me)](auto&&... args) { me->resolve(std::forward<decltype(args)>(args)...); }); #if defined(CONTINUABLE_HAS_EXCEPTIONS) } catch (...) { me->resolve(exception_arg_t{}, std::current_exception()); } #endif // CONTINUABLE_HAS_EXCEPTIONS }, args_)
```

<a id="sym-825829"></a>

## cti::detail::operations::loop_frame::loop::__anon5b2c18f60102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 91 · function

```
cti::detail::operations::loop_frame::loop::__anon5b2c18f60102(auto&&... args)
```

Лямбда AST с фрагментами · строки 91–107

```
91 Захват лямбды — [&]
93 Ветка препроцессора — #if defined(CONTINUABLE_HAS_EXCEPTIONS)
94   Защищённый блок — try
95     Операция — #endif // CONTINUABLE_HAS_EXCEPTIONS
97     Вызывает util::invoke(callable_, std::forward<decltype(args)>(args)...) .next([me = std::move(me)](auto&&... args) { me->resolve(std::forward<decltype(args)>(args)...); })
102     Ветка препроцессора — #if defined(CONTINUABLE_HAS_EXCEPTIONS)
103     Обработчик исключения — catch (...)
104       Вызывает me->resolve(exception_arg_t{}, std::current_exception())
```

<a id="sym-825830"></a>

## cti::detail::operations::loop_frame::loop::__anon5b2c18f60102::__anon5b2c18f60202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 98 · function

```
cti::detail::operations::loop_frame::loop::__anon5b2c18f60102::__anon5b2c18f60202(auto&&... args)
```

Лямбда AST · строки 98–100

```
98 Захват лямбды — [me = std::move(me)]
99 Вызывает me->resolve(std::forward<decltype(args)>(args)...)
```

<a id="sym-825831"></a>

## cti::detail::operations::loop_frame::resolve

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 112 · function

```
void cti::detail::operations::loop_frame::resolve(Result && result)
```

AST · строки 112–122

```
113 Если (result.is_empty())
114   Вызывает loop()
115 Иначе
115   Если (result.is_value())
116     Вызывает traits::unpack(std::move(promise_), std::forward<Result>(result))
117   Иначе
118     Вызывает assert(result.is_exception())
119     Вызывает std::move(promise_).set_exception( std::forward<Result>(result).get_exception())
```

<a id="sym-825832"></a>

## cti::detail::operations::loop_frame::resolve

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 124 · function

```
void cti::detail::operations::loop_frame::resolve(exception_arg_t,exception_t exception)
```

AST · строки 124–126

```
125 Вызывает promise_.set_exception(std::move(exception))
```

<a id="sym-825833"></a>

## cti::detail::operations::make_loop_frame

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 130 · function

```
auto cti::detail::operations::make_loop_frame(Promise && promise,Callable && callable,ArgsTuple && args_tuple)
```

AST · строки 130–139

```
132 Операция — using frame_t = loop_frame<traits::unrefcv_t<Promise>, traits::unrefcv_t<Callable>, traits::unrefcv_t<ArgsTuple>>;
136 Возвращает std::make_shared<frame_t>(std::forward<Promise>(promise), std::forward<Callable>(callable), std::forward<ArgsTuple>(args_tuple))
```

<a id="sym-825834"></a>

## cti::detail::operations::loop

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 142 · function

```
auto cti::detail::operations::loop(Callable && callable,Args &&...args)
```

AST · строки 142–158

```
143 Операция — using invocation_result_t = decltype(util::invoke(callable, args...).finish());
146 Объявляет — auto constexpr hint = base::annotation_of(identify<invocation_result_t>{});
148 Операция — using trait_t = loop_trait<std::remove_const_t<decltype(hint)>>;
150 Возвращает trait_t::make([callable = std::forward<decltype(callable)>(callable), args = std::make_tuple(std::forward<decltype(args)>( args)...)](auto&& promise) mutable { // Do the actual looping auto frame = make_loop_frame(std::forward<decltype(promise)>(promise), std::move(callable), std::move(args)); frame->loop(); })
```

<a id="sym-825835"></a>

## cti::detail::operations::loop::__anon5b2c18f60302

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 152 · function

```
cti::detail::operations::loop::__anon5b2c18f60302(auto&& promise)
```

Лямбда AST · строки 152–157

```
150 Захват лямбды — [callable = std::forward<decltype(callable)>(callable), args = std::make_tuple(std::forward<decltype(args)>( args)...)]
154 Объявляет — auto frame = make_loop_frame(std::forward<decltype(promise)>(promise), std::move(callable), std::move(args));
156 Вызывает frame->loop()
```

<a id="sym-825836"></a>

## cti::detail::operations::make_range_looper

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 161 · function

```
auto cti::detail::operations::make_range_looper(Callable && callable,Begin && begin,End && end)
```

AST · строки 161–175

```
162 Возвращает [callable = std::forward<Callable>(callable), begin = std::forward<Begin>(begin), end = std::forward<End>(end)]() mutable { return util::invoke(callable, begin) .then([&begin, &end]() mutable -> plain_t<result<>> { // begin and end stays valid over the `then` here if (++begin != end) { return make_plain(result<>::empty()); } else { return make_plain(make_result()); } }); }
```

<a id="sym-825837"></a>

## cti::detail::operations::make_range_looper::__anon5b2c18f60402

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 164 · function

```
cti::detail::operations::make_range_looper::__anon5b2c18f60402()
```

Лямбда AST · строки 164–174

```
162 Захват лямбды — [callable = std::forward<Callable>(callable), begin = std::forward<Begin>(begin), end = std::forward<End>(end)]
165 Возвращает util::invoke(callable, begin) .then([&begin, &end]() mutable -> plain_t<result<>> { // begin and end stays valid over the `then` here if (++begin != end) { return make_plain(result<>::empty()); } else { return make_plain(make_result()); } })
```

<a id="sym-825838"></a>

## cti::detail::operations::make_range_looper::__anon5b2c18f60402::__anon5b2c18f60502

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/loop.hpp, строка 166 · function

```
cti::detail::operations::make_range_looper::__anon5b2c18f60402::__anon5b2c18f60502()
```

Лямбда AST · строки 166–173

```
166 Захват лямбды — [&begin, &end]
168 Если (++begin != end)
169   Возвращает make_plain(result<>::empty())
170 Иначе
171   Возвращает make_plain(make_result())
```

<a id="sym-825839"></a>

## cti::detail::operations::operator_bool_or::get

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 47 · function

```
bool cti::detail::operations::operator_bool_or::get(O &&)
```

AST · строки 47–49

```
48 Возвращает Else
```

<a id="sym-825840"></a>

## cti::detail::operations::operator_bool_or::get

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 55 · function

```
bool cti::detail::operations::operator_bool_or::get(O && obj)
```

Возвращает результат bool с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает bool(obj)
```

<a id="sym-825841"></a>

## cti::detail::operations::split_promise::split_promise

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 66 · function

```
cti::detail::operations::split_promise::split_promise(First first,Promises...promises)
```

AST · строки 66–68

```
67 Инициализирует — : first_(std::move(first)), promises_(std::move(promises)...)
67 Пустое тело функции.
```

<a id="sym-825842"></a>

## cti::detail::operations::split_promise::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 71 · function

```
void cti::detail::operations::split_promise::operator ()(Args &&...args)
```

AST · строки 71–85

```
72 Вызывает traverse_pack( [&](auto&& promise) mutable -> void { using accessor = operator_bool_or<traits::unrefcv_t<decltype(promise)>, true>; if (accessor::get(promise)) { std::forward<decltype(promise)>(promise)(args...); } }, std::move(promises_))
82 Если (operator_bool_or<First, true>::get(first_))
83   Вызывает std::move(first_)(std::forward<Args>(args)...)
```

<a id="sym-825843"></a>

## cti::detail::operations::split_promise::operator ()::__anone9e814a80102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 73 · function

```
cti::detail::operations::split_promise::operator ()::__anone9e814a80102(auto&& promise)
```

Лямбда AST · строки 73–79

```
73 Захват лямбды — [&]
74 Операция — using accessor = operator_bool_or<traits::unrefcv_t<decltype(promise)>, true>;
76 Если (accessor::get(promise))
77   Вызывает std::forward<decltype(promise)>(promise)(args...)
```

<a id="sym-825844"></a>

## cti::detail::operations::split_promise::set_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 88 · function

```
void cti::detail::operations::split_promise::set_value(Args...args)
```

AST · строки 88–90

```
89 Вызывает std::move (*this)(std::move(args)...)
```

<a id="sym-825845"></a>

## cti::detail::operations::split_promise::set_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 92 · function

```
void cti::detail::operations::split_promise::set_exception(exception_t error)
```

AST · строки 92–94

```
93 Вызывает std::move (*this)(exception_arg_t{}, std::move(error))
```

<a id="sym-825846"></a>

## cti::detail::operations::split_promise::set_canceled

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 96 · function

```
void cti::detail::operations::split_promise::set_canceled()
```

AST · строки 96–98

```
97 Вызывает std::move (*this)(exception_arg_t{}, exception_t{})
```

<a id="sym-825847"></a>

## cti::detail::operations::split_promise::operator bool

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 100 · function

```
cti::detail::operations::split_promise::operator bool() const
```

Границы Ctags · строки 100–112

```
101 Объявляет — bool is_valid = operator_bool_or<First, true>::get(first_);
102 Вызывает traverse_pack( [&](auto&& promise) mutable -> void { using accessor = operator_bool_or<traits::unrefcv_t<decltype(promise)>, true>; if (!is_valid && accessor::get(promise)) { is_valid = true; } }, promises_)
111 Возвращает is_valid
```

<a id="sym-825848"></a>

## cti::detail::operations::split_promise::operator bool::__anone9e814a80202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/operations/split.hpp, строка 103 · function

```
cti::detail::operations::split_promise::operator bool::__anone9e814a80202(auto&& promise)
```

Лямбда AST · строки 103–109

```
103 Захват лямбды — [&]
104 Операция — using accessor = operator_bool_or<traits::unrefcv_t<decltype(promise)>, true>;
106 Если (!is_valid && accessor::get(promise))
107   Записывает в is_valid значение true
```

<a id="sym-825849"></a>

## cti::detail::awaiting::await_canceled_exception::await_canceled_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 72 · prototype

```
cti::detail::awaiting::await_canceled_exception::await_canceled_exception()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825850"></a>

## cti::detail::awaiting::await_canceled_exception::what

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 74 · function

```
char const * cti::detail::awaiting::await_canceled_exception::what() const
```

AST · строки 74–76

```
75 Возвращает "co_await canceled due to cancellation of the continuation"
```

<a id="sym-825851"></a>

## cti::detail::awaiting::awaitable::awaitable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 101 · function

```
cti::detail::awaiting::awaitable::awaitable(Continuable && continuable)
```

AST · строки 101–110

```
102 Инициализирует — : continuable_(std::move(continuable))
106 Если (base::attorney::is_ready(continuable_))
107   Вызывает assert(result_.is_empty())
108   Записывает в result_ значение base::attorney::query(std::move(continuable_))
```

<a id="sym-825852"></a>

## cti::detail::awaiting::awaitable::await_ready

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 114 · function

```
bool cti::detail::awaiting::awaitable::await_ready() const
```

AST · строки 114–116

```
115 Возвращает !result_.is_empty()
```

<a id="sym-825853"></a>

## cti::detail::awaiting::awaitable::await_suspend

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 120 · function

```
void cti::detail::awaiting::awaitable::await_suspend(coroutine_handle<> h)
```

AST · строки 120–130

```
121 Вызывает assert(result_.is_empty())
123 Вызывает std::move(continuable_) .next([h, this](auto&&... args) mutable { assert(result_.is_empty()); result_ = result_t::from(std::forward<decltype(args)>(args)...); h.resume(); }) .done()
```

<a id="sym-825854"></a>

## cti::detail::awaiting::awaitable::await_suspend::__anonc4c4dc050102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 124 · function

```
cti::detail::awaiting::awaitable::await_suspend::__anonc4c4dc050102(auto&&... args)
```

Лямбда AST · строки 124–128

```
124 Захват лямбды — [h, this]
125 Вызывает assert(result_.is_empty())
126 Записывает в result_ значение result_t::from(std::forward<decltype(args)>(args)...)
127 Вызывает h.resume()
```

<a id="sym-825855"></a>

## cti::detail::awaiting::awaitable::await_resume

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 133 · function

```
result_t::value_t cti::detail::awaiting::awaitable::await_resume()
```

AST · строки 133–151

```
134 Если (result_.is_value())
136   Возвращает std::move(result_).get_value()
139 Вызывает assert(result_.is_exception())
141 Ветка препроцессора — # if defined(CONTINUABLE_HAS_EXCEPTIONS)
142   Если (exception_t e = result_.get_exception())
143     Вызывает std::rethrow_exception(std::move(e))
144   Иначе
145     Выбрасывает исключение — throw await_canceled_exception();
147   Ветка препроцессора — # else // CONTINUABLE_HAS_EXCEPTIONS
149     Вызывает CTI_DETAIL_TRAP()
```

<a id="sym-825856"></a>

## cti::detail::awaiting::create_awaiter

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 157 · function

```
auto cti::detail::awaiting::create_awaiter(T && continuable)
```

AST · строки 157–159

```
158 Возвращает awaitable<std::decay_t<T>>(std::forward<T>(continuable))
```

<a id="sym-825857"></a>

## cti::detail::awaiting::handle_takeover::await_ready

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 165 · function

```
bool cti::detail::awaiting::handle_takeover::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–167

```
166 Возвращает false
```

<a id="sym-825858"></a>

## cti::detail::awaiting::handle_takeover::await_suspend

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 169 · function

```
void cti::detail::awaiting::handle_takeover::await_suspend(coroutine_handle<> handle)
```

Выполняет присваивание handle_ из handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–171

```
170 Записывает в handle_ значение handle
```

<a id="sym-825859"></a>

## cti::detail::awaiting::handle_takeover::await_resume

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 173 · function

```
void cti::detail::awaiting::handle_takeover::await_resume()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-825860"></a>

## cti::detail::awaiting::promise_resolver_base::return_void

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 187 · function

```
void cti::detail::awaiting::promise_resolver_base::return_void()
```

AST · строки 187–190

```
188 Объявляет — auto me = static_cast<promise_type<Continuable, Promise>*>(this);
189 Вызывает me->promise_.set_value()
```

<a id="sym-825861"></a>

## cti::detail::awaiting::promise_resolver_base::return_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 194 · function

```
void cti::detail::awaiting::promise_resolver_base::return_value(T value)
```

AST · строки 194–197

```
195 Объявляет — auto me = static_cast<promise_type<Continuable, Promise, T>*>(this);
196 Вызывает me->promise_.set_value(std::move(value))
```

<a id="sym-825862"></a>

## cti::detail::awaiting::promise_resolver_base::return_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 202 · function

```
void cti::detail::awaiting::promise_resolver_base::return_value(T && tuple_like)
```

AST · строки 202–205

```
203 Объявляет — auto me = static_cast<promise_type<Continuable, Promise, Args...>*>(this);
204 Вызывает traits::unpack(std::move(me->promise_), std::forward<T>(tuple_like))
```

<a id="sym-825863"></a>

## cti::detail::awaiting::promise_type::promise_type

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 215 · prototype

```
cti::detail::awaiting::promise_type::promise_type()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825864"></a>

## cti::detail::awaiting::promise_type::get_return_object

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 217 · function

```
Continuable cti::detail::awaiting::promise_type::get_return_object()
```

AST · строки 217–222

```
218 Возвращает [this](auto&& promise) { promise_ = std::forward<decltype(promise)>(promise); handle_.resume(); }
```

<a id="sym-825865"></a>

## cti::detail::awaiting::promise_type::get_return_object::__anonc4c4dc050202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 218 · function

```
cti::detail::awaiting::promise_type::get_return_object::__anonc4c4dc050202(auto&& promise)
```

Лямбда AST · строки 218–221

```
218 Захват лямбды — [this]
219 Записывает в promise_ значение std::forward<decltype(promise)>(promise)
220 Вызывает handle_.resume()
```

<a id="sym-825866"></a>

## cti::detail::awaiting::promise_type::initial_suspend

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 224 · function

```
handle_takeover cti::detail::awaiting::promise_type::initial_suspend()
```

AST · строки 224–226

```
225 Возвращает {handle_}
```

<a id="sym-825867"></a>

## cti::detail::awaiting::promise_type::final_suspend

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 228 · function

```
suspend_never cti::detail::awaiting::promise_type::final_suspend()
```

AST · строки 228–230

```
229 Возвращает {}
```

<a id="sym-825868"></a>

## cti::detail::awaiting::promise_type::unhandled_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/coroutines.hpp, строка 232 · function

```
void cti::detail::awaiting::promise_type::unhandled_exception()
```

AST · строки 232–245

```
233 Ветка препроцессора — # if defined(CONTINUABLE_HAS_EXCEPTIONS)
234   Защищённый блок — try
235     Вызывает std::rethrow_exception(std::current_exception())
236     Обработчик исключения — catch (await_canceled_exception const&)
237       Вызывает promise_.set_canceled()
238     Обработчик исключения — catch (...)
239       Вызывает promise_.set_exception(std::current_exception())
241   Ветка препроцессора — # else // CONTINUABLE_HAS_EXCEPTIONS
243     Вызывает CTI_DETAIL_TRAP()
```

<a id="sym-825869"></a>

## cti::detail::erasure::callback::callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 67 · prototype

```
cti::detail::erasure::callback::callback()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825870"></a>

## cti::detail::erasure::callback::~callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 68 · prototype

```
cti::detail::erasure::callback::~callback()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825871"></a>

## cti::detail::erasure::callback::callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 69 · prototype

```
cti::detail::erasure::callback::callback(callback const &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825872"></a>

## cti::detail::erasure::callback::callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 70 · prototype

```
cti::detail::erasure::callback::callback(callback &&)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825873"></a>

## cti::detail::erasure::callback::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 71 · prototype

```
callback & cti::detail::erasure::callback::operator =(callback const &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825874"></a>

## cti::detail::erasure::callback::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 72 · prototype

```
callback & cti::detail::erasure::callback::operator =(callback &&)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825875"></a>

## cti::detail::erasure::callback::callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 78 · function

```
cti::detail::erasure::callback::callback(T && callable)
```

AST · строки 78–79

```
78 Инициализирует — : erasure_(std::forward<T>(callable))
78 Пустое тело функции.
```

<a id="sym-825876"></a>

## cti::detail::erasure::callback::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 85 · function

```
callback & cti::detail::erasure::callback::operator =(T && callable)
```

Границы Ctags · строки 85–88

```
86 Записывает в erasure_ значение std::forward<T>(callable)
87 Возвращает *this
```

<a id="sym-825877"></a>

## cti::detail::erasure::callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 90 · function

```
void cti::detail::erasure::callback::operator ()(Args...args)
```

AST · строки 90–92

```
91 Вызывает std::move(erasure_)(std::move(args)...)
```

<a id="sym-825878"></a>

## cti::detail::erasure::callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 94 · function

```
void cti::detail::erasure::callback::operator ()(exception_arg_t exception_arg,exception_t exception)
```

AST · строки 94–97

```
96 Вызывает std::move(erasure_)(exception_arg, std::move(exception))
```

<a id="sym-825879"></a>

## cti::detail::erasure::callback::operator bool

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 99 · function

```
cti::detail::erasure::callback::operator bool() const
```

Возвращает результат bool с аргументами erasure_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–101

```
100 Возвращает bool(erasure_)
```

<a id="sym-825880"></a>

## cti::detail::erasure::work::work

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 124 · prototype

```
cti::detail::erasure::work::work()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825881"></a>

## cti::detail::erasure::work::~work

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 125 · prototype

```
cti::detail::erasure::work::~work()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825882"></a>

## cti::detail::erasure::work::work

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 126 · prototype

```
cti::detail::erasure::work::work(work const &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825883"></a>

## cti::detail::erasure::work::work

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 127 · prototype

```
cti::detail::erasure::work::work(work &&)
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825884"></a>

## cti::detail::erasure::work::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 128 · prototype

```
work & cti::detail::erasure::work::operator =(work const &)
```

Явное объявление · строки 128–128

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825885"></a>

## cti::detail::erasure::work::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 129 · prototype

```
work & cti::detail::erasure::work::operator =(work &&)
```

Явное объявление · строки 129–129

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825886"></a>

## cti::detail::erasure::work::work

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 135 · function

```
cti::detail::erasure::work::work(T && callable)
```

AST · строки 135–136

```
135 Инициализирует — : erasure_(std::forward<T>(callable))
135 Пустое тело функции.
```

<a id="sym-825887"></a>

## cti::detail::erasure::work::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 142 · function

```
work & cti::detail::erasure::work::operator =(T && callable)
```

Границы Ctags · строки 142–145

```
143 Записывает в erasure_ значение std::forward<T>(callable)
144 Возвращает *this
```

<a id="sym-825888"></a>

## cti::detail::erasure::work::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 147 · function

```
void cti::detail::erasure::work::operator ()()
```

AST · строки 147–149

```
148 Вызывает std::move(erasure_)()
```

<a id="sym-825889"></a>

## cti::detail::erasure::work::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 151 · function

```
void cti::detail::erasure::work::operator ()(exception_arg_t,exception_t exception)
```

AST · строки 151–153

```
152 Вызывает std::move(erasure_)(exception_arg_t{}, std::move(exception))
```

<a id="sym-825890"></a>

## cti::detail::erasure::work::operator bool

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 155 · function

```
cti::detail::erasure::work::operator bool() const
```

Возвращает результат bool с аргументами erasure_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 155–157

```
156 Возвращает bool(erasure_)
```

<a id="sym-825891"></a>

## cti::detail::erasure::continuation::continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 196 · prototype

```
cti::detail::erasure::continuation::continuation()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825892"></a>

## cti::detail::erasure::continuation::~continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 197 · prototype

```
cti::detail::erasure::continuation::~continuation()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825893"></a>

## cti::detail::erasure::continuation::continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 198 · prototype

```
cti::detail::erasure::continuation::continuation(continuation const &)
```

Явное объявление · строки 198–198

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825894"></a>

## cti::detail::erasure::continuation::continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 199 · prototype

```
cti::detail::erasure::continuation::continuation(continuation &&)
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825895"></a>

## cti::detail::erasure::continuation::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 200 · prototype

```
continuation & cti::detail::erasure::continuation::operator =(continuation const &)
```

Явное объявление · строки 200–200

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825896"></a>

## cti::detail::erasure::continuation::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 201 · prototype

```
continuation & cti::detail::erasure::continuation::operator =(continuation &&)
```

Явное объявление · строки 201–201

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825897"></a>

## cti::detail::erasure::continuation::continuation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 208 · function

```
cti::detail::erasure::continuation::continuation(T && callable)
```

AST · строки 208–210

```
209 Инициализирует — : erasure_(std::forward<T>(callable))
209 Пустое тело функции.
```

<a id="sym-825898"></a>

## cti::detail::erasure::continuation::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 217 · function

```
continuation & cti::detail::erasure::continuation::operator =(T && callable)
```

Границы Ctags · строки 217–220

```
218 Записывает в erasure_ значение std::forward<T>(callable)
219 Возвращает *this
```

<a id="sym-825899"></a>

## cti::detail::erasure::continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 222 · function

```
void cti::detail::erasure::continuation::operator ()(promise_base<callback<Args...>,signature_arg_t<Args...>> promise)
```

AST · строки 222–226

```
225 Вызывает erasure_(std::move(promise))
```

<a id="sym-825900"></a>

## cti::detail::erasure::continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 228 · function

```
bool cti::detail::erasure::continuation::operator ()(is_ready_arg_t is_ready_arg) const
```

Возвращает результат erasure_ с аргументами is_ready_arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–230

```
229 Возвращает erasure_(is_ready_arg)
```

<a id="sym-825901"></a>

## cti::detail::erasure::continuation::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/erasure.hpp, строка 232 · function

```
result<Args...> cti::detail::erasure::continuation::operator ()(unpack_arg_t query_arg)
```

Возвращает результат erasure_ с аргументами query_arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–234

```
233 Возвращает erasure_(query_arg)
```

<a id="sym-825902"></a>

## cti::detail::convert::default_resolver

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/promisify.hpp, строка 49 · function

```
auto cti::detail::convert::default_resolver()
```

AST · строки 49–63

```
50 Возвращает [](auto&& promise, auto&& e, auto&&... args) { static_assert( std::is_convertible<std::decay_t<decltype(e)>, exception_t>::value, "The given error type must be convertible to the error type used! " "Specify a custom resolver in order to apply a conversion to the " "used error type."); if (e) { promise.set_exception(std::forward<decltype(e)>(e)); } else { promise.set_value(std::forward<decltype(args)>(args)...); } }
```

<a id="sym-825903"></a>

## cti::detail::convert::default_resolver::__anon3024345c0102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/promisify.hpp, строка 50 · function

```
cti::detail::convert::default_resolver::__anon3024345c0102(auto&& promise, auto&& e, auto&&... args)
```

Лямбда AST · строки 50–62

```
50 Захват лямбды — []
51 Операция — static_assert( std::is_convertible<std::decay_t<decltype(e)>, exception_t>::value, "The given error type must be convertible to the error type used! " "Specify a custom resolver in order to apply a conversion to the " "used error type.");
57 Если (e)
58   Вызывает promise.set_exception(std::forward<decltype(e)>(e))
59 Иначе
60   Вызывает promise.set_value(std::forward<decltype(args)>(args)...)
```

<a id="sym-825904"></a>

## cti::detail::convert::promisify_helper::from

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/promisify.hpp, строка 68 · function

```
auto cti::detail::convert::promisify_helper::from(Resolver && resolver,Callable && callable,Args &&...args)
```

AST · строки 68–91

```
69 Возвращает make_continuable<Result...>( [resolver = std::forward<Resolver>(resolver), args = traits::make_flat_tuple(std::forward<Callable>(callable), std::forward<Args>(args)...)]( auto&& promise) mutable { traits::unpack( [promise = std::forward<decltype(promise)>(promise), &resolver](auto&&... args) mutable { // Call the resolver from with the promise and result auto callback = [resolver = std::move(resolver), promise = std::move(promise)](auto&&... args) mutable { resolver(std::move(promise), std::forward<decltype(args)>(args)...); }; // Invoke the callback taking function util::invoke(std::forward<decltype(args)>(args)..., std::move(callback)); }, std::move(args)); })
```

<a id="sym-825905"></a>

## cti::detail::convert::promisify_helper::from::__anon3024345c0202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/promisify.hpp, строка 73 · function

```
cti::detail::convert::promisify_helper::from::__anon3024345c0202( auto&& promise)
```

Лямбда AST · строки 73–90

```
70 Захват лямбды — [resolver = std::forward<Resolver>(resolver), args = traits::make_flat_tuple(std::forward<Callable>(callable), std::forward<Args>(args)...)]
74 Вызывает traits::unpack( [promise = std::forward<decltype(promise)>(promise), &resolver](auto&&... args) mutable { // Call the resolver from with the promise and result auto callback = [resolver = std::move(resolver), promise = std::move(promise)](auto&&... args) mutable { resolver(std::move(promise), std::forward<decltype(args)>(args)...); }; // Invoke the callback taking function util::invoke(std::forward<decltype(args)>(args)..., std::move(callback)); }, std::move(args))
```

<a id="sym-825906"></a>

## cti::detail::convert::promisify_helper::from::__anon3024345c0202::__anon3024345c0302

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/promisify.hpp, строка 76 · function

```
cti::detail::convert::promisify_helper::from::__anon3024345c0202::__anon3024345c0302(auto&&... args)
```

Лямбда AST · строки 76–88

```
75 Захват лямбды — [promise = std::forward<decltype(promise)>(promise), &resolver]
78 Объявляет — auto callback = [resolver = std::move(resolver), promise = std::move(promise)](auto&&... args) mutable { resolver(std::move(promise), std::forward<decltype(args)>(args)...); };
86 Вызывает util::invoke(std::forward<decltype(args)>(args)..., std::move(callback))
```

<a id="sym-825907"></a>

## cti::detail::convert::promisify_helper::from::__anon3024345c0202::__anon3024345c0302::__anon3024345c0402

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/promisify.hpp, строка 80 · function

```
cti::detail::convert::promisify_helper::from::__anon3024345c0202::__anon3024345c0302::__anon3024345c0402(auto&&... args)
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [resolver = std::move(resolver), promise = std::move(promise)]
81 Вызывает resolver(std::move(promise), std::forward<decltype(args)>(args)...)
```

<a id="sym-825908"></a>

## cti::detail::testing::assert_async_completion

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 47 · function

```
void cti::detail::testing::assert_async_completion(C && continuable)
```

AST · строки 47–63

```
48 Объявляет — auto called = std::make_shared<bool>(false);
49 Вызывает std::forward<C>(continuable) .then([called](auto&&... args) { ASSERT_FALSE(*called); *called = true; // Workaround for our known GCC bug. util::unused(std::forward<decltype(args)>(args)...); }) .fail([](cti::exception_t /*error*/) { // ... FAIL(); })
62 Вызывает ASSERT_TRUE(*called)
```

<a id="sym-825909"></a>

## cti::detail::testing::assert_async_completion::__anon915fb1d80102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 50 · function

```
cti::detail::testing::assert_async_completion::__anon915fb1d80102(auto&&... args)
```

Лямбда AST · строки 50–56

```
50 Захват лямбды — [called]
51 Вызывает ASSERT_FALSE(*called)
52 Записывает в *called значение true
55 Вызывает util::unused(std::forward<decltype(args)>(args)...)
```

<a id="sym-825910"></a>

## cti::detail::testing::assert_async_completion::__anon915fb1d80202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 57 · function

```
cti::detail::testing::assert_async_completion::__anon915fb1d80202(cti::exception_t )
```

Лямбда AST · строки 57–60

```
57 Захват лямбды — []
59 Вызывает FAIL()
```

<a id="sym-825911"></a>

## cti::detail::testing::assert_async_exception_completion

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 66 · function

```
void cti::detail::testing::assert_async_exception_completion(C && continuable)
```

AST · строки 66–83

```
67 Объявляет — auto called = std::make_shared<bool>(false);
68 Вызывает std::forward<C>(continuable) .then([](auto&&... args) { // Workaround for our known GCC bug. util::unused(std::forward<decltype(args)>(args)...); // ... FAIL(); }) .fail([called](cti::exception_t error) { ASSERT_TRUE(bool(error)); ASSERT_FALSE(*called); *called = true; })
82 Вызывает ASSERT_TRUE(*called)
```

<a id="sym-825912"></a>

## cti::detail::testing::assert_async_exception_completion::__anon915fb1d80302

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 69 · function

```
cti::detail::testing::assert_async_exception_completion::__anon915fb1d80302(auto&&... args)
```

Лямбда AST · строки 69–75

```
69 Захват лямбды — []
71 Вызывает util::unused(std::forward<decltype(args)>(args)...)
74 Вызывает FAIL()
```

<a id="sym-825913"></a>

## cti::detail::testing::assert_async_exception_completion::__anon915fb1d80402

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 76 · function

```
cti::detail::testing::assert_async_exception_completion::__anon915fb1d80402(cti::exception_t error)
```

Лямбда AST · строки 76–80

```
76 Захват лямбды — [called]
77 Вызывает ASSERT_TRUE(bool(error))
78 Вызывает ASSERT_FALSE(*called)
79 Записывает в *called значение true
```

<a id="sym-825914"></a>

## cti::detail::testing::assert_async_cancellation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 86 · function

```
void cti::detail::testing::assert_async_cancellation(C && continuable)
```

AST · строки 86–103

```
87 Объявляет — auto called = std::make_shared<bool>(false);
88 Вызывает std::forward<C>(continuable) .then([](auto&&... args) { // Workaround for our known GCC bug. util::unused(std::forward<decltype(args)>(args)...); // ... FAIL(); }) .fail([called](cti::exception_t error) { ASSERT_FALSE(bool(error)); ASSERT_FALSE(*called); *called = true; })
102 Вызывает ASSERT_TRUE(*called)
```

<a id="sym-825915"></a>

## cti::detail::testing::assert_async_cancellation::__anon915fb1d80502

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 89 · function

```
cti::detail::testing::assert_async_cancellation::__anon915fb1d80502(auto&&... args)
```

Лямбда AST · строки 89–95

```
89 Захват лямбды — []
91 Вызывает util::unused(std::forward<decltype(args)>(args)...)
94 Вызывает FAIL()
```

<a id="sym-825916"></a>

## cti::detail::testing::assert_async_cancellation::__anon915fb1d80602

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 96 · function

```
cti::detail::testing::assert_async_cancellation::__anon915fb1d80602(cti::exception_t error)
```

Лямбда AST · строки 96–100

```
96 Захват лямбды — [called]
97 Вызывает ASSERT_FALSE(bool(error))
98 Вызывает ASSERT_FALSE(*called)
99 Записывает в *called значение true
```

<a id="sym-825917"></a>

## cti::detail::testing::assert_async_never_completed

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 106 · function

```
void cti::detail::testing::assert_async_never_completed(C && continuable)
```

AST · строки 106–118

```
107 Вызывает std::forward<C>(continuable) .then([](auto&&... args) { // Workaround for our known GCC bug. util::unused(std::forward<decltype(args)>(args)...); FAIL(); }) .fail([](cti::exception_t) { // ... FAIL(); })
```

<a id="sym-825918"></a>

## cti::detail::testing::assert_async_never_completed::__anon915fb1d80702

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 108 · function

```
cti::detail::testing::assert_async_never_completed::__anon915fb1d80702(auto&&... args)
```

Лямбда AST · строки 108–113

```
108 Захват лямбды — []
110 Вызывает util::unused(std::forward<decltype(args)>(args)...)
112 Вызывает FAIL()
```

<a id="sym-825919"></a>

## cti::detail::testing::assert_async_never_completed::__anon915fb1d80802

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 114 · function

```
cti::detail::testing::assert_async_never_completed::__anon915fb1d80802(cti::exception_t)
```

Лямбда AST · строки 114–117

```
114 Захват лямбды — []
116 Вызывает FAIL()
```

<a id="sym-825920"></a>

## cti::detail::testing::assert_async_validation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 121 · function

```
void cti::detail::testing::assert_async_validation(C && continuable,V && validator)
```

AST · строки 121–128

```
122 Вызывает assert_async_completion( std::forward<C>(continuable) .then( [validator = std::forward<V>(validator)](auto&&... args) mutable { validator(std::forward<decltype(args)>(args)...); }))
```

<a id="sym-825921"></a>

## cti::detail::testing::assert_async_validation::__anon915fb1d80902

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 125 · function

```
cti::detail::testing::assert_async_validation::__anon915fb1d80902(auto&&... args)
```

Лямбда AST · строки 125–127

```
125 Захват лямбды — [validator = std::forward<V>(validator)]
126 Вызывает validator(std::forward<decltype(args)>(args)...)
```

<a id="sym-825922"></a>

## cti::detail::testing::assert_async_binary_validation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 132 · function

```
void cti::detail::testing::assert_async_binary_validation(V && validator,C && continuable,Args &&...expected)
```

AST · строки 132–148

```
135 Операция — using size = std::integral_constant<std::size_t, sizeof...(expected)>;
137 Вызывает assert_async_validation( std::forward<C>(continuable), [expected_pack = std::make_tuple(std::forward<Args>(expected)...), validator = std::forward<V>(validator)](auto&&... args) mutable { static_assert(size::value == sizeof...(args), "Async completion handler called with a different count " "of arguments!"); validator(std::make_tuple(std::forward<decltype(args)>(args)...), expected_pack); })
```

<a id="sym-825923"></a>

## cti::detail::testing::assert_async_binary_validation::__anon915fb1d80a02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 140 · function

```
cti::detail::testing::assert_async_binary_validation::__anon915fb1d80a02(auto&&... args)
```

Лямбда AST · строки 140–147

```
139 Захват лямбды — [expected_pack = std::make_tuple(std::forward<Args>(expected)...), validator = std::forward<V>(validator)]
141 Операция — static_assert(size::value == sizeof...(args), "Async completion handler called with a different count " "of arguments!");
145 Вызывает validator(std::make_tuple(std::forward<decltype(args)>(args)...), expected_pack)
```

<a id="sym-825924"></a>

## cti::detail::testing::assert_async_binary_exception_validation

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 152 · function

```
void cti::detail::testing::assert_async_binary_exception_validation(V && validator,C && continuable,Args && expected)
```

AST · строки 152–183

```
154 Объявляет — auto called = std::make_shared<bool>(false);
155 Вызывает std::forward<C>(continuable) .then([](auto&&... args) { // Workaround for our known GCC bug. util::unused(std::forward<decltype(args)>(args)...); // The exception was not thrown! FAIL(); }) .fail([called, validator = std::forward<decltype(validator)>(validator), expected = std::forward<decltype(expected)>(expected)]( exception_t error) { ASSERT_FALSE(*called); *called = true; #if defined(CONTINUABLE_HAS_EXCEPTIONS) try { std::rethrow_exception(error); } catch (std::decay_t<decltype(expected)> const& exception) { validator(exception, expected); } catch (...) { FAIL(); } #else validator(error, expected); #endif })
182 Вызывает ASSERT_TRUE(*called)
```

<a id="sym-825925"></a>

## cti::detail::testing::assert_async_binary_exception_validation::__anon915fb1d80b02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 156 · function

```
cti::detail::testing::assert_async_binary_exception_validation::__anon915fb1d80b02(auto&&... args)
```

Лямбда AST · строки 156–162

```
156 Захват лямбды — []
158 Вызывает util::unused(std::forward<decltype(args)>(args)...)
161 Вызывает FAIL()
```

<a id="sym-825926"></a>

## cti::detail::testing::assert_async_binary_exception_validation::__anon915fb1d80c02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 165 · function

```
cti::detail::testing::assert_async_binary_exception_validation::__anon915fb1d80c02( exception_t error)
```

Лямбда AST · строки 165–180

```
163 Захват лямбды — [called, validator = std::forward<decltype(validator)>(validator), expected = std::forward<decltype(expected)>(expected)]
166 Вызывает ASSERT_FALSE(*called)
167 Записывает в *called значение true
169 Ветка препроцессора — #if defined(CONTINUABLE_HAS_EXCEPTIONS)
170   Защищённый блок — try
171     Вызывает std::rethrow_exception(error)
172     Обработчик исключения — catch (std::decay_t<decltype(expected)> const& exception)
173       Вызывает validator(exception, expected)
174     Обработчик исключения — catch (...)
175       Вызывает FAIL()
177   Ветка препроцессора — #else
178     Вызывает validator(error, expected)
```

<a id="sym-825927"></a>

## cti::detail::testing::expecting_eq_check

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 185 · function

```
auto cti::detail::testing::expecting_eq_check()
```

AST · строки 185–190

```
186 Возвращает [](auto&& expected, auto&& actual) { EXPECT_EQ(std::forward<decltype(expected)>(expected), std::forward<decltype(actual)>(actual)); }
```

<a id="sym-825928"></a>

## cti::detail::testing::expecting_eq_check::__anon915fb1d80d02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 186 · function

```
cti::detail::testing::expecting_eq_check::__anon915fb1d80d02(auto&& expected, auto&& actual)
```

Лямбда AST · строки 186–189

```
186 Захват лямбды — []
187 Вызывает EXPECT_EQ(std::forward<decltype(expected)>(expected), std::forward<decltype(actual)>(actual))
```

<a id="sym-825929"></a>

## cti::detail::testing::asserting_eq_check

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 192 · function

```
auto cti::detail::testing::asserting_eq_check()
```

AST · строки 192–197

```
193 Возвращает [](auto&& expected, auto&& actual) { ASSERT_EQ(std::forward<decltype(expected)>(expected), std::forward<decltype(actual)>(actual)); }
```

<a id="sym-825930"></a>

## cti::detail::testing::asserting_eq_check::__anon915fb1d80e02

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 193 · function

```
cti::detail::testing::asserting_eq_check::__anon915fb1d80e02(auto&& expected, auto&& actual)
```

Лямбда AST · строки 193–196

```
193 Захват лямбды — []
194 Вызывает ASSERT_EQ(std::forward<decltype(expected)>(expected), std::forward<decltype(actual)>(actual))
```

<a id="sym-825931"></a>

## cti::detail::testing::assert_async_types_validator::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 202 · function

```
void cti::detail::testing::assert_async_types_validator::operator ()(Actual...)
```

AST · строки 202–206

```
203 Операция — static_assert( std::is_same<identity<Actual...>, identity<Expected...>>::value, "The called arguments don't match with the expected ones!");
```

<a id="sym-825932"></a>

## cti::detail::testing::assert_async_types

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/other/testing.hpp, строка 210 · function

```
void cti::detail::testing::assert_async_types(C && continuable,identity<Args...>)
```

AST · строки 210–213

```
211 Вызывает assert_async_validation(std::forward<C>(continuable), assert_async_types_validator<Args...>{})
```

<a id="sym-825933"></a>

## cti::detail::transforms::future_trait::resolve

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 53 · function

```
void cti::detail::transforms::future_trait::resolve(promise_t & promise,Args...args)
```

AST · строки 53–55

```
54 Вызывает promise.set_value(std::make_tuple(std::move(args)...))
```

<a id="sym-825934"></a>

## cti::detail::transforms::future_trait::resolve

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 62 · function

```
void cti::detail::transforms::future_trait::resolve(promise_t & promise)
```

Передаёт управление promise.set_value без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–64

```
63 Вызывает promise.set_value()
```

<a id="sym-825935"></a>

## cti::detail::transforms::future_trait::resolve

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 71 · function

```
void cti::detail::transforms::future_trait::resolve(promise_t & promise,First first)
```

AST · строки 71–73

```
72 Вызывает promise.set_value(std::move(first))
```

<a id="sym-825936"></a>

## cti::detail::transforms::promise_callback::promise_callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 85 · prototype

```
cti::detail::transforms::promise_callback::promise_callback()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825937"></a>

## cti::detail::transforms::promise_callback::promise_callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 86 · prototype

```
cti::detail::transforms::promise_callback::promise_callback(promise_callback const &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825938"></a>

## cti::detail::transforms::promise_callback::promise_callback

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 87 · prototype

```
cti::detail::transforms::promise_callback::promise_callback(promise_callback &&)
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825939"></a>

## cti::detail::transforms::promise_callback::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 88 · prototype

```
promise_callback & cti::detail::transforms::promise_callback::operator =(promise_callback const &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825940"></a>

## cti::detail::transforms::promise_callback::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 89 · prototype

```
promise_callback & cti::detail::transforms::promise_callback::operator =(promise_callback &&)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825941"></a>

## cti::detail::transforms::promise_callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 92 · function

```
void cti::detail::transforms::promise_callback::operator ()(Args...args)
```

AST · строки 92–94

```
93 Вызывает this->resolve(promise_, std::move(args)...)
```

<a id="sym-825942"></a>

## cti::detail::transforms::promise_callback::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 97 · function

```
void cti::detail::transforms::promise_callback::operator ()(exception_arg_t,exception_t error)
```

AST · строки 97–108

```
98 Ветка препроцессора — #if defined(CONTINUABLE_HAS_EXCEPTIONS)
99   Вызывает promise_.set_exception(error)
100   Ветка препроцессора — #else
101     Операция — (void)error
106     Вызывает CTI_DETAIL_TRAP()
```

<a id="sym-825943"></a>

## cti::detail::transforms::promise_callback::get_future

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 111 · function

```
auto cti::detail::transforms::promise_callback::get_future()
```

Возвращает результат promise_.get_future без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает promise_.get_future()
```

<a id="sym-825944"></a>

## cti::detail::transforms::to_future

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/future.hpp, строка 118 · function

```
auto cti::detail::transforms::to_future(continuable_base<Data,Annotation> && continuable)
```

AST · строки 118–133

```
120 Объявляет — constexpr auto const hint = base::annotation_of(identify<decltype(continuable)>{});
123 Объявляет — promise_callback<std::decay_t<decltype(hint)>> callback;
124 Операция — (void)hint
127 Объявляет — auto future = callback.get_future();
130 Вызывает std::move(continuable).next(std::move(callback)).done()
132 Возвращает future
```

<a id="sym-825945"></a>

## cti::detail::transforms::wait_transform_canceled_exception::wait_transform_canceled_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 56 · prototype

```
cti::detail::transforms::wait_transform_canceled_exception::wait_transform_canceled_exception()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825946"></a>

## cti::detail::transforms::wait_transform_canceled_exception::what

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 58 · function

```
char const * cti::detail::transforms::wait_transform_canceled_exception::what() const
```

AST · строки 58–61

```
59 Возвращает "cti::transforms::wait canceled due to cancellation of the " "continuation"
```

<a id="sym-825947"></a>

## cti::detail::transforms::unsafe_unlocker::unsafe_unlocker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 77 · function

```
cti::detail::transforms::unsafe_unlocker::unsafe_unlocker(std::atomic_bool * ready,condition_variable_t * cv,std::mutex * mutex,Result * result)
```

AST · строки 77–82

```
79 Инициализирует — : ready_(ready) , cv_(cv) , mutex_(mutex) , result_(result)
82 Пустое тело функции.
```

<a id="sym-825948"></a>

## cti::detail::transforms::unsafe_unlocker::unsafe_unlocker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 84 · prototype

```
cti::detail::transforms::unsafe_unlocker::unsafe_unlocker(unsafe_unlocker const &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825949"></a>

## cti::detail::transforms::unsafe_unlocker::unsafe_unlocker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 85 · prototype

```
cti::detail::transforms::unsafe_unlocker::unsafe_unlocker(unsafe_unlocker &&)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825950"></a>

## cti::detail::transforms::unsafe_unlocker::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 86 · prototype

```
unsafe_unlocker & cti::detail::transforms::unsafe_unlocker::operator =(unsafe_unlocker const &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825951"></a>

## cti::detail::transforms::unsafe_unlocker::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 87 · prototype

```
unsafe_unlocker & cti::detail::transforms::unsafe_unlocker::operator =(unsafe_unlocker &&)
```

Явное объявление · строки 87–87

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825952"></a>

## cti::detail::transforms::unsafe_unlocker::~unsafe_unlocker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 89 · function

```
cti::detail::transforms::unsafe_unlocker::~unsafe_unlocker()
```

AST · строки 89–91

```
90 Вызывает unlock(Result::empty())
```

<a id="sym-825953"></a>

## cti::detail::transforms::unsafe_unlocker::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 94 · function

```
void cti::detail::transforms::unsafe_unlocker::operator ()(Args &&...args)
```

AST · строки 94–96

```
95 Вызывает unlock(Result::from(std::forward<Args>(args)...))
```

<a id="sym-825954"></a>

## cti::detail::transforms::unsafe_unlocker::unlock

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 98 · function

```
void cti::detail::transforms::unsafe_unlocker::unlock(Result && result)
```

AST · строки 98–112

```
99 Если (!ownership_.is_acquired())
100   Завершает вызов без значения
102 Вызывает ownership_.release()
104 Объявляет — lock_t lock(*mutex_);
106 Записывает в *result_ значение std::move(result)
108 Вызывает assert(!ready_->load(std::memory_order_acquire))
109 Вызывает ready_->store(true, std::memory_order_release)
111 Вызывает cv_->notify_all()
```

<a id="sym-825955"></a>

## cti::detail::transforms::wait_relaxed

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 123 · function

```
Result cti::detail::transforms::wait_relaxed(continuable_base<Data,Annotation> && continuable)
```

AST · строки 123–153

```
126 Если (continuable.is_ready())
127   Возвращает std::move(continuable).unpack()
130 Объявляет — condition_variable_t cv;
131 Объявляет — std::mutex cv_mutex;
133 Объявляет — std::atomic_bool ready{false};
134 Объявляет — Result sync_result;
136 Вызывает std::move(continuable) .next(unsafe_unlocker<Result>{ &ready, &cv, &cv_mutex, &sync_result, }) .done()
145 Объявляет — lock_t lock(cv_mutex);
146 Если (!ready.load(std::memory_order_acquire))
147   Вызывает cv.wait(lock, [&] { return ready.load(std::memory_order_acquire); })
152 Возвращает sync_result
```

<a id="sym-825956"></a>

## cti::detail::transforms::wait_relaxed::__anon3a08aafc0102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 147 · function

```
cti::detail::transforms::wait_relaxed::__anon3a08aafc0102
```

Лямбда AST · строки 147–149

```
147 Захват лямбды — [&]
148 Возвращает ready.load(std::memory_order_acquire)
```

<a id="sym-825957"></a>

## cti::detail::transforms::wait_and_unpack

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 158 · function

```
auto cti::detail::transforms::wait_and_unpack(continuable_base<Data,Annotation> && continuable)
```

AST · строки 158–177

```
160 Объявляет — auto sync_result = wait_relaxed(std::move(continuable));
162 Ветка препроцессора — #if defined(CONTINUABLE_HAS_EXCEPTIONS)
163   Если (sync_result.is_value())
164     Возвращает std::move(sync_result).get_value()
165   Иначе
165     Если (sync_result.is_exception())
166       Если (sync_result.is_exception())
167         Если (exception_t e = sync_result.get_exception())
168           Вызывает std::rethrow_exception(e)
173   Выбрасывает исключение — throw wait_transform_canceled_exception();
174   Ветка препроцессора — #else
175     Возвращает sync_result
```

<a id="sym-825958"></a>

## cti::detail::transforms::unlocker::unlocker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 190 · prototype

```
cti::detail::transforms::unlocker::unlocker(unlocker const &)
```

Явное объявление · строки 190–190

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-825959"></a>

## cti::detail::transforms::unlocker::unlocker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 191 · prototype

```
cti::detail::transforms::unlocker::unlocker(unlocker &&)
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825960"></a>

## cti::detail::transforms::unlocker::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 192 · prototype

```
unlocker & cti::detail::transforms::unlocker::operator =(unlocker const &)
```

Явное объявление · строки 192–192

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-825961"></a>

## cti::detail::transforms::unlocker::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 193 · prototype

```
unlocker & cti::detail::transforms::unlocker::operator =(unlocker &&)
```

Явное объявление · строки 193–193

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-825962"></a>

## cti::detail::transforms::unlocker::~unlocker

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 195 · function

```
cti::detail::transforms::unlocker::~unlocker()
```

AST · строки 195–197

```
196 Вызывает unlock(Result::empty())
```

<a id="sym-825963"></a>

## cti::detail::transforms::unlocker::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 200 · function

```
void cti::detail::transforms::unlocker::operator ()(Args &&...args)
```

AST · строки 200–202

```
201 Вызывает unlock(Result::from(std::forward<decltype(args)>(args)...))
```

<a id="sym-825964"></a>

## cti::detail::transforms::unlocker::unlock

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 204 · function

```
void cti::detail::transforms::unlocker::unlock(Result && result)
```

AST · строки 204–220

```
205 Если (!ownership_.is_acquired())
206   Завершает вызов без значения
208 Вызывает ownership_.release()
210 Если (auto locked = frame_.lock())
212   Объявляет — std::lock_guard<std::mutex> rw_lock(locked->rw_mutex);
213   Вызывает assert(!locked->ready.load(std::memory_order_acquire))
214   Записывает в locked->sync_result значение std::move(result)
217   Вызывает locked->ready.store(true, std::memory_order_release)
218   Вызывает locked->cv.notify_all()
```

<a id="sym-825965"></a>

## cti::detail::transforms::wait_unsafe

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 228 · function

```
Result cti::detail::transforms::wait_unsafe(continuable_base<Data,Annotation> && continuable,Waiter && waiter)
```

AST · строки 228–256

```
232 Если (continuable.is_ready())
233   Возвращает std::move(continuable).unpack()
236 Операция — using frame_t = wait_frame<Result>;
238 Объявляет — auto frame = std::make_shared<frame_t>();
240 Вызывает std::move(continuable) .next(unlocker<Result>{std::weak_ptr<frame_t>(frame)}) .done()
244 Если (!frame->ready.load(std::memory_order_acquire))
245   Объявляет — lock_t lock(frame->cv_mutex);
246   Вызывает std::forward<Waiter>(waiter)(frame->cv, lock, [&] { return frame->ready.load(std::memory_order_acquire); })
251 Возвращает ([&] { std::lock_guard<std::mutex> rw_lock(frame->rw_mutex); Result cached = std::move(frame->sync_result); return cached; })()
```

<a id="sym-825966"></a>

## cti::detail::transforms::wait_unsafe::__anon3a08aafc0202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 246 · function

```
cti::detail::transforms::wait_unsafe::__anon3a08aafc0202
```

Лямбда AST · строки 246–248

```
246 Захват лямбды — [&]
247 Возвращает frame->ready.load(std::memory_order_acquire)
```

<a id="sym-825967"></a>

## cti::detail::transforms::wait_unsafe::__anon3a08aafc0302

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/transforms/wait.hpp, строка 251 · function

```
cti::detail::transforms::wait_unsafe::__anon3a08aafc0302
```

Лямбда AST · строки 251–255

```
251 Захват лямбды — [&]
252 Объявляет — std::lock_guard<std::mutex> rw_lock(frame->rw_mutex);
253 Объявляет — Result cached = std::move(frame->sync_result);
254 Возвращает cached
```

<a id="sym-825968"></a>

## cti::detail::range::persist_range

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/range.hpp, строка 53 · function

```
auto cti::detail::range::persist_range(Iterator begin,Iterator end)
```

AST · строки 53–60

```
54 Объявляет — std::vector<typename std::iterator_traits<Iterator>::value_type> storage;
58 Вызывает std::move(begin, end, std::back_inserter(storage))
59 Возвращает storage
```

<a id="sym-825969"></a>

## cti::detail::traversal::resume_traversal_callable::resume_traversal_callable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 87 · function

```
cti::detail::traversal::resume_traversal_callable::resume_traversal_callable(Frame frame,State state)
```

AST · строки 87–89

```
88 Инициализирует — : frame_(std::move(frame)), state_(std::move(state))
88 Пустое тело функции.
```

<a id="sym-825970"></a>

## cti::detail::traversal::resume_traversal_callable::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 93 · prototype

```
void cti::detail::traversal::resume_traversal_callable::operator ()()
```

[Разбор связанной реализации](symbols-0827.md#sym-826013)

Комментарий исходника

```
The callable operator for resuming
the asynchronous pack traversal
```

<a id="sym-825971"></a>

## cti::detail::traversal::make_resume_traversal_callable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 99 · function

```
resume_traversal_callable<std::decay_t<Frame>,std::decay_t<State>> cti::detail::traversal::make_resume_traversal_callable(Frame && frame,State && state)
```

AST · строки 99–103

```
101 Возвращает resume_traversal_callable<std::decay_t<Frame>, std::decay_t<State>>( std::forward<Frame>(frame), std::forward<State>(state))
```

<a id="sym-825972"></a>

## cti::detail::traversal::async_traversal_frame_data::async_traversal_frame_data

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 117 · function

```
cti::detail::traversal::async_traversal_frame_data::async_traversal_frame_data(Visitor visitor,Args...args)
```

AST · строки 117–120

```
118 Инициализирует — : Visitor(std::move(visitor)), args_(std::make_tuple(std::move(args)...))
119 Пустое тело функции.
```

<a id="sym-825973"></a>

## cti::detail::traversal::async_traversal_frame_data::async_traversal_frame_data

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 122 · function

```
cti::detail::traversal::async_traversal_frame_data::async_traversal_frame_data(async_traverse_in_place_tag<Visitor>,MapperArg && mapper_arg,Args...args)
```

AST · строки 122–126

```
124 Инициализирует — : Visitor(std::forward<MapperArg>(mapper_arg)), args_(std::make_tuple(std::move(args)...))
125 Пустое тело функции.
```

<a id="sym-825974"></a>

## cti::detail::traversal::async_traversal_frame_data::head

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 129 · function

```
std::tuple<Args...> & cti::detail::traversal::async_traversal_frame_data::head()
```

Границы Ctags · строки 129–131

```
130 Возвращает args_
```

<a id="sym-825975"></a>

## cti::detail::traversal::async_traversal_frame_no_data::async_traversal_frame_no_data

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 136 · function

```
cti::detail::traversal::async_traversal_frame_no_data::async_traversal_frame_no_data(Visitor visitor)
```

AST · строки 136–138

```
137 Инициализирует — : Visitor(std::move(visitor))
137 Пустое тело функции.
```

<a id="sym-825976"></a>

## cti::detail::traversal::async_traversal_frame_no_data::async_traversal_frame_no_data

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 140 · function

```
cti::detail::traversal::async_traversal_frame_no_data::async_traversal_frame_no_data(async_traverse_in_place_tag<Visitor>,MapperArg && mapper_arg)
```

AST · строки 140–143

```
142 Инициализирует — : Visitor(std::forward<MapperArg>(mapper_arg))
142 Пустое тело функции.
```

<a id="sym-825977"></a>

## cti::detail::traversal::async_traversal_frame::visitor

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 159 · function

```
Visitor & cti::detail::traversal::async_traversal_frame::visitor()
```

Границы Ctags · строки 159–161

```
160 Возвращает *static_cast<Visitor*>(this)
```

<a id="sym-825978"></a>

## cti::detail::traversal::async_traversal_frame::visitor

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 163 · function

```
Visitor const & cti::detail::traversal::async_traversal_frame::visitor() const
```

Границы Ctags · строки 163–165

```
164 Возвращает *static_cast<Visitor const*>(this)
```

<a id="sym-825979"></a>

## cti::detail::traversal::async_traversal_frame::async_traversal_frame

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 169 · function

```
cti::detail::traversal::async_traversal_frame::async_traversal_frame(T &&...args)
```

AST · строки 169–176

```
170 Инициализирует — : data_layout_t<Visitor, Args...>(std::forward<T>(args)...) #ifndef NDEBUG , finished_(false)
175 Пустое тело функции.
```

<a id="sym-825980"></a>

## cti::detail::traversal::async_traversal_frame::~async_traversal_frame

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 179 · prototype

```
cti::detail::traversal::async_traversal_frame::~async_traversal_frame()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-825981"></a>

## cti::detail::traversal::async_traversal_frame::traverse

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 183 · function

```
decltype(visitor ()(async_traverse_visit_tag{},std::forward<T> (value))) cti::detail::traversal::async_traversal_frame::traverse(T && value)
```

AST · строки 183–186

```
185 Возвращает visitor()(async_traverse_visit_tag{}, std::forward<T>(value))
```

<a id="sym-825982"></a>

## cti::detail::traversal::async_traversal_frame::async_continue

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 192 · function

```
void cti::detail::traversal::async_traversal_frame::async_continue(T && value,Hierarchy && hierarchy)
```

AST · строки 192–206

```
194 Объявляет — auto frame = std::static_pointer_cast<async_traversal_frame>( this->shared_from_this());
199 Объявляет — auto resumable = make_resume_traversal_callable( std::move(frame), std::forward<Hierarchy>(hierarchy));
204 Вызывает visitor()(async_traverse_detach_tag{}, std::forward<T>(value), std::move(resumable))
```

<a id="sym-825983"></a>

## cti::detail::traversal::async_traversal_frame::async_complete

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 210 · function

```
void cti::detail::traversal::async_traversal_frame::async_complete()
```

AST · строки 210–219

```
211 Ветка препроцессора — #ifndef NDEBUG
213   Объявляет — bool expected = false;
214   Вызывает assert(finished_.compare_exchange_strong(expected, true))
218 Вызывает visitor()(async_traverse_complete_tag{}, std::move(this->head()))
```

<a id="sym-825984"></a>

## cti::detail::traversal::static_async_range::operator *

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 226 · function

```
decltype(auto) cti::detail::traversal::static_async_range::operator *() const
```

AST · строки 226–228

```
227 Возвращает std::get<Begin>(*target_)
```

<a id="sym-825985"></a>

## cti::detail::traversal::static_async_range::relocate

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 231 · function

```
auto cti::detail::traversal::static_async_range::relocate(std::integral_constant<std::size_t,Position>) const
```

AST · строки 231–234

```
233 Возвращает static_async_range<Target, Position, End>{target_}
```

<a id="sym-825986"></a>

## cti::detail::traversal::static_async_range::next

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 236 · function

```
auto cti::detail::traversal::static_async_range::next() const
```

AST · строки 236–238

```
237 Возвращает static_async_range<Target, Begin + 1, End>{target_}
```

<a id="sym-825987"></a>

## cti::detail::traversal::static_async_range::is_finished

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 240 · function

```
bool cti::detail::traversal::static_async_range::is_finished() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 240–242

```
241 Возвращает false
```

<a id="sym-825988"></a>

## cti::detail::traversal::static_async_range::static_async_range

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 249 · function

```
cti::detail::traversal::static_async_range::static_async_range(Target *)
```

AST · строки 249–250

```
249 Пустое тело функции.
```

<a id="sym-825989"></a>

## cti::detail::traversal::static_async_range::is_finished

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 252 · function

```
bool cti::detail::traversal::static_async_range::is_finished() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 252–254

```
253 Возвращает true
```

<a id="sym-825990"></a>

## cti::detail::traversal::make_static_range

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 259 · function

```
auto cti::detail::traversal::make_static_range(T && element)
```

AST · строки 259–264

```
260 Операция — using range_t = static_async_range<std::decay_t<T>, 0U, std::tuple_size<std::decay_t<T>>::value>;
263 Возвращает range_t{std::addressof(element)}
```

<a id="sym-825991"></a>

## cti::detail::traversal::dynamic_async_range::operator ++

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 271 · function

```
dynamic_async_range & cti::detail::traversal::dynamic_async_range::operator ++()
```

Границы Ctags · строки 271–274

```
272 Операция — ++begin_
273 Возвращает *this
```

<a id="sym-825992"></a>

## cti::detail::traversal::dynamic_async_range::operator *

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 276 · function

```
auto cti::detail::traversal::dynamic_async_range::operator *() const
```

AST · строки 276–278

```
277 Возвращает *begin_
```

<a id="sym-825993"></a>

## cti::detail::traversal::dynamic_async_range::next

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 280 · function

```
dynamic_async_range cti::detail::traversal::dynamic_async_range::next() const
```

AST · строки 280–284

```
281 Объявляет — dynamic_async_range other = *this;
282 Операция — ++other
283 Возвращает other
```

<a id="sym-825994"></a>

## cti::detail::traversal::dynamic_async_range::is_finished

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 286 · function

```
bool cti::detail::traversal::dynamic_async_range::is_finished() const
```

Результат определяет оператор == для левого операнда begin_ и правого операнда sentinel_.

AST · строки 286–288

```
287 Возвращает begin_ == sentinel_
```

<a id="sym-825995"></a>

## cti::detail::traversal::make_dynamic_async_range

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 298 · function

```
auto cti::detail::traversal::make_dynamic_async_range(T && element)
```

AST · строки 298–301

```
299 Операция — using range_t = dynamic_async_range_of_t<T>;
300 Возвращает range_t{std::begin(element), std::end(element)}
```

<a id="sym-825996"></a>

## cti::detail::traversal::async_traversal_point::async_traversal_point

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 311 · function

```
cti::detail::traversal::async_traversal_point::async_traversal_point(Frame frame,std::tuple<Hierarchy...> hierarchy,bool & detached)
```

AST · строки 311–316

```
314 Инициализирует — : frame_(std::move(frame)), hierarchy_(std::move(hierarchy)), detached_(detached)
315 Пустое тело функции.
```

<a id="sym-825997"></a>

## cti::detail::traversal::async_traversal_point::detach

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 319 · function

```
void cti::detail::traversal::async_traversal_point::detach()
```

AST · строки 319–322

```
320 Вызывает assert(!detached_)
321 Записывает в detached_ значение true
```

<a id="sym-825998"></a>

## cti::detail::traversal::async_traversal_point::is_detached

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 325 · function

```
bool cti::detail::traversal::async_traversal_point::is_detached() const
```

AST · строки 325–327

```
326 Возвращает detached_
```

<a id="sym-825999"></a>

## cti::detail::traversal::async_traversal_point::push

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 331 · function

```
async_traversal_point<Frame,std::decay_t<Parent>,Hierarchy...> cti::detail::traversal::async_traversal_point::push(Parent && parent)
```

AST · строки 331–340

```
335 Объявляет — auto hierarchy = std::tuple_cat( std::make_tuple(std::forward<Parent>(parent)), hierarchy_);
338 Возвращает async_traversal_point<Frame, std::decay_t<Parent>, Hierarchy...>( frame_, std::move(hierarchy), detached_)
```

<a id="sym-826000"></a>

## cti::detail::traversal::async_traversal_point::fork

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 345 · function

```
void cti::detail::traversal::async_traversal_point::fork(Child && child,Parent && parent)
```

AST · строки 345–351

```
347 Объявляет — auto point = push(std::forward<Parent>(parent));
350 Вызывает point.async_traverse(std::forward<Child>(child))
```

