# Записи 381001–382000

[По модулям](README.md) · [Предыдущий том](symbols-0381.md) · [Следующий том](symbols-0383.md)

<a id="sym-381001"></a>

## FNiagaraOutlinerTreeSystemItem::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 960 · function

```
void FNiagaraOutlinerTreeSystemItem::SortChildren()
```

AST · строки 960–1009

```
962 Если (TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin())
964   Если (UNiagaraOutliner* Outliner = Tree->GetDebugger()->GetOutliner())
966     Объявляет — bool bSortDecending = Outliner->ViewSettings.bSortDescending;
967     Объявляет — auto SortByAvgTime = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::Component); check(B->GetType() == ENiagaraOutlinerTreeItemType::Component); const FNiagaraOutlinerSystemInstanceData* AData = (const FNiagaraOutlinerSystemInstanceData*)A->GetData(); const FNiagaraOutlinerSystemInstanceData* BData = (const FNiagaraOutlinerSystemInstanceData*)B->GetData(); if (AData && BData) { return (AData->AverageTime.GameThread < BData->AverageTime.GameThread) != bSortDecending; } return false; };
979     Объявляет — auto SortByMaxTime = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::Component); check(B->GetType() == ENiagaraOutlinerTreeItemType::Component); const FNiagaraOutlinerSystemInstanceData* AData = (const FNiagaraOutlinerSystemInstanceData*)A->GetData(); const FNiagaraOutlinerSystemInstanceData* BData = (const FNiagaraOutlinerSystemInstanceData*)B->GetData(); if (AData && BData) { return (AData->MaxTime.GameThread < BData->MaxTime.GameThread) != bSortDecending; } return false; };
991     Объявляет — auto SortByMatching = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::Component); check(B->GetType() == ENiagaraOutlinerTreeItemType::Component); return (A->Children.Num() < B->Children.Num()) != bSortDecending; };
998     Объявляет — TFunction<bool(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)> SortFunc;
999     Выбор ветви — switch (Outliner->ViewSettings.GetSortMode())
1001       Ветка ENiagaraOutlinerSortMode::AverageTime
1001         Записывает в SortFunc значение SortByAvgTime
1001         Выходит из ближайшего цикла или switch — break;
1002       Ветка ENiagaraOutlinerSortMode::MaxTime
1002         Записывает в SortFunc значение SortByMaxTime
1002         Выходит из ближайшего цикла или switch — break;
1003       Ветка default
1003         Записывает в SortFunc значение SortByMatching
1003         Выходит из ближайшего цикла или switch — break;
1006     Вызывает Children.Sort(SortFunc)
```

<a id="sym-381002"></a>

## FNiagaraOutlinerTreeSystemItem::SortChildren::__anon4df8cc420902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 968 · function

```
FNiagaraOutlinerTreeSystemItem::SortChildren::__anon4df8cc420902(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 968–978

```
967 Захват лямбды — [bSortDecending]
969 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::Component)
970 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::Component)
971 Объявляет — const FNiagaraOutlinerSystemInstanceData* AData = (const FNiagaraOutlinerSystemInstanceData*)A->GetData();
972 Объявляет — const FNiagaraOutlinerSystemInstanceData* BData = (const FNiagaraOutlinerSystemInstanceData*)B->GetData();
973 Если (AData && BData)
975   Возвращает (AData->AverageTime.GameThread < BData->AverageTime.GameThread) != bSortDecending
977 Возвращает false
```

<a id="sym-381003"></a>

## FNiagaraOutlinerTreeSystemItem::SortChildren::__anon4df8cc420a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 980 · function

```
FNiagaraOutlinerTreeSystemItem::SortChildren::__anon4df8cc420a02(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 980–990

```
979 Захват лямбды — [bSortDecending]
981 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::Component)
982 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::Component)
983 Объявляет — const FNiagaraOutlinerSystemInstanceData* AData = (const FNiagaraOutlinerSystemInstanceData*)A->GetData();
984 Объявляет — const FNiagaraOutlinerSystemInstanceData* BData = (const FNiagaraOutlinerSystemInstanceData*)B->GetData();
985 Если (AData && BData)
987   Возвращает (AData->MaxTime.GameThread < BData->MaxTime.GameThread) != bSortDecending
989 Возвращает false
```

<a id="sym-381004"></a>

## FNiagaraOutlinerTreeSystemItem::SortChildren::__anon4df8cc420b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 992 · function

```
FNiagaraOutlinerTreeSystemItem::SortChildren::__anon4df8cc420b02(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 992–996

```
991 Захват лямбды — [bSortDecending]
993 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::Component)
994 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::Component)
995 Возвращает (A->Children.Num() < B->Children.Num()) != bSortDecending
```

<a id="sym-381005"></a>

## FNiagaraOutlinerTreeSystemItem::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1011 · function

```
const void * FNiagaraOutlinerTreeSystemItem::GetData() const
```

AST · строки 1011–1025

```
1013 Если (TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin())
1015   Если (UNiagaraOutliner* Outliner = Tree->GetDebugger()->GetOutliner())
1017     Объявляет — TSharedPtr<FNiagaraOutlinerTreeItem> WorldItem = GetParent();
1019     Объявляет — const FString& SystemName = GetFullName();
1020     Объявляет — const FString& WorldName = WorldItem->GetFullName();
1021     Возвращает Outliner->FindSystemData(WorldName, SystemName)
1024 Возвращает nullptr
```

<a id="sym-381006"></a>

## FNiagaraOutlinerTreeSystemItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1027 · function

```
TSharedRef<SWidget> FNiagaraOutlinerTreeSystemItem::GetHeaderWidget()
```

AST · строки 1027–1141

```
1029 Объявляет — FNiagaraOutlinerSystemData* Data = (FNiagaraOutlinerSystemData*)GetData();
1030 Если (Data == nullptr)
1032   Возвращает SNullWidget::NullWidget
1035 Объявляет — TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin();
1036 Вызывает check(Tree.IsValid())
1037 Объявляет — TSharedPtr<FNiagaraDebugger>& Debugger = Tree->GetDebugger();
1038 Вызывает check(Debugger.IsValid())
1039 Объявляет — UNiagaraOutliner* Outliner = Debugger->GetOutliner();
1040 Вызывает check(Outliner)
1042 Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
1044 Если (Data->AssetPath.IsValid())
1046   Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SButton) .OnClicked_Lambda( [AssetPath = Data->AssetPath]() { FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry"); FAssetData AssetData; if (AssetRegistryModule.Get().TryGetAssetByObjectPath(AssetPath, AssetData) != UE::AssetRegistry::EExists::Unknown) { GEditor->SyncBrowserToObjects({AssetData}); } return FReply::Handled(); } ) .ToolTipText(LOCTEXT("NiagaraOutlineCaptureBrowseToAsset", "Browse to this asset in the content browser.")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.BrowseContent"))) ] ]
1071 Если (Outliner->ViewSettings.ViewMode == ENiagaraOutlinerViewModes::State)
1073   Объявляет — int32 NumMatchingSystems = 0;
1074   Перебор — for (const TSharedRef<FNiagaraOutlinerTreeItem>& Item : Children)
1076     Если (Item->GetType() == ENiagaraOutlinerTreeItemType::Component && Item->bVisible)
1078       Операция — ++NumMatchingSystems
1082   Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<int32>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("VisibleInstancesHeaderName", "Num system instances matching current search and filters.")) .Data(NumMatchingSystems) ]
1091 Иначе
1091   Если (Outliner->ViewSettings.ViewMode == ENiagaraOutlinerViewModes::Performance)
1093     Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FNiagaraOutlinerTimingData>, Outliner->ViewSettings) //.LabelText(LOCTEXT("SystemAvgPerInstanceTime", "Avg")) .ToolTipText(LOCTEXT("SystemAvgPerInstanceTimeToolTip", "Average instance time for this System.")) .Data(Data->AveragePerInstanceTime) .MinDesiredWidth(50) ]
1104     Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FNiagaraOutlinerTimingData>, Outliner->ViewSettings) //.LabelText(LOCTEXT("SystemMaxPerFrameTime", "Max")) .ToolTipText(LOCTEXT("SystemMaxPerFrameTimeToolTip", "Max instance time for this System.")) .Data(Data->MaxPerInstanceTime) .MinDesiredWidth(50) ]
1115     Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FNiagaraOutlinerTimingData>, Outliner->ViewSettings) //.LabelText(LOCTEXT("SystemAvgPerFrameTime", "Frame Avg")) .ToolTipText(LOCTEXT("SystemAvgPerFrameTimeToolTip", "Average frame time for all instances of this System.")) .Data(Data->AveragePerFrameTime) .MinDesiredWidth(50) ]
1126     Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FNiagaraOutlinerTimingData>, Outliner->ViewSettings) //.LabelText(LOCTEXT("SystemMaxPerFrameTime", "Frame Max")) .ToolTipText(LOCTEXT("AllInstancesMaxFrameTimeToolTip", "Max frame time for all instances of this System.")) .Data(Data->MaxPerFrameTime) .MinDesiredWidth(50) ]
1140 Возвращает Box
```

<a id="sym-381007"></a>

## FNiagaraOutlinerTreeSystemItem::GetHeaderWidget::__anon4df8cc420c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1053 · function

```
FNiagaraOutlinerTreeSystemItem::GetHeaderWidget::__anon4df8cc420c02()
```

Лямбда AST · строки 1053–1061

```
1052 Захват лямбды — [AssetPath = Data->AssetPath]
1054 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1055 Объявляет — FAssetData AssetData;
1056 Если (AssetRegistryModule.Get().TryGetAssetByObjectPath(AssetPath, AssetData) != UE::AssetRegistry::EExists::Unknown)
1058   Вызывает GEditor->SyncBrowserToObjects({AssetData})
1060 Возвращает FReply::Handled()
```

<a id="sym-381008"></a>

## FNiagaraOutlinerTreeComponentItem::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1143 · function

```
void FNiagaraOutlinerTreeComponentItem::SortChildren()
```

AST · строки 1143–1162

```
1145 Если (TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin())
1147   Если (UNiagaraOutliner* Outliner = Tree->GetDebugger()->GetOutliner())
1149     Объявляет — bool bSortDecending = Outliner->ViewSettings.bSortDescending;
1151     Объявляет — auto SortByMatching = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::Emitter); check(B->GetType() == ENiagaraOutlinerTreeItemType::Emitter); return (A->Children.Num() < B->Children.Num()) != bSortDecending; };
1159     Вызывает Children.Sort(SortByMatching)
```

<a id="sym-381009"></a>

## FNiagaraOutlinerTreeComponentItem::SortChildren::__anon4df8cc420d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1152 · function

```
FNiagaraOutlinerTreeComponentItem::SortChildren::__anon4df8cc420d02(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 1152–1156

```
1151 Захват лямбды — [bSortDecending]
1153 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::Emitter)
1154 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::Emitter)
1155 Возвращает (A->Children.Num() < B->Children.Num()) != bSortDecending
```

<a id="sym-381010"></a>

## FNiagaraOutlinerTreeComponentItem::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1164 · function

```
const void * FNiagaraOutlinerTreeComponentItem::GetData() const
```

AST · строки 1164–1181

```
1167 Если (TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin())
1169   Если (UNiagaraOutliner* Outliner = Tree->GetDebugger()->GetOutliner())
1171     Объявляет — TSharedPtr<FNiagaraOutlinerTreeItem> SystemItem = GetParent();
1172     Объявляет — TSharedPtr<FNiagaraOutlinerTreeItem> WorldItem = SystemItem->GetParent();
1174     Объявляет — const FString& ComponentName = GetFullName();
1175     Объявляет — const FString& SystemName = SystemItem->GetFullName();
1176     Объявляет — const FString& WorldName = WorldItem->GetFullName();
1177     Возвращает Outliner->FindComponentData(WorldName, SystemName, ComponentName)
1180 Возвращает nullptr
```

<a id="sym-381011"></a>

## FNiagaraOutlinerTreeComponentItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1183 · function

```
TSharedRef<SWidget> FNiagaraOutlinerTreeComponentItem::GetHeaderWidget()
```

AST · строки 1183–1367

```
1185 Если (FNiagaraOutlinerSystemInstanceData* Data = (FNiagaraOutlinerSystemInstanceData*)GetData())
1187   Объявляет — TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin();
1188   Вызывает check(Tree.IsValid())
1189   Объявляет — TSharedPtr<FNiagaraDebugger>& Debugger = Tree->GetDebugger();
1190   Вызывает check(Debugger.IsValid())
1191   Объявляет — UNiagaraOutliner* Outliner = Debugger->GetOutliner();
1192   Вызывает check(Outliner)
1194   Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
1196   Если (Outliner->ViewSettings.ViewMode == ENiagaraOutlinerViewModes::State)
1198     Объявляет — UEnum* ExecStateEnum = StaticEnum<ENiagaraExecutionState>();
1200     Если (Data->ActualExecutionState == ENiagaraExecutionState::Num)
1203       Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FText>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("UninitializedSystemInstanceTooltip", "Internal data for component is uninitialized. Likely as it has yet to be activated.")) .Data(LOCTEXT("UninitializedSystemInstanceValue", "Uninitialized")) ]
1212     Иначе
1212       Если (Data->bUsingCullProxy)
1215         Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FText>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("CullProxyToolTipText", "This instance is not simulating. Instead it's using a cull proxy to maintain visuals while limiting it's cost.")) .Data(LOCTEXT("CullProxyInstanceValue", "Cull Proxy")) ]
1224       Иначе
1226         Объявляет — int32 NumMatchingEmitters = 0;
1227         Перебор — for (const TSharedRef<FNiagaraOutlinerTreeItem>& Item : Children)
1229           Если (Item->GetType() == ENiagaraOutlinerTreeItemType::Emitter && Item->bVisible)
1231             Операция — ++NumMatchingEmitters
1235         Объявляет — UEnum* PoolMethodEnum = StaticEnum<ENCPoolMethod>();
1237         Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FText>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("ComponentHeaderTooltip_PoolMethod", "Pooling Method")) .Data(PoolMethodEnum->GetDisplayNameTextByValue((int32)Data->PoolMethod)) .MinDesiredWidth(50.0f) ]
1247         Если (Data->ScalabilityState.bCulled)
1249           Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FText>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("CulledEmittersHeaderTooltip", "State")) .Data(LOCTEXT("CulledEmittersHeaderValue", "Culled")) ]
1258         Иначе
1260           Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FText>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("ComponentHeaderTooltip_ExecutionState", "Execution State")) .Data(ExecStateEnum->GetDisplayNameTextByValue((int32)Data->ActualExecutionState)) .MinDesiredWidth(50.0f) ]
1271         Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<int32>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("VisibleEmittersHeaderTooltip", "Num emitters matching current search and filters.")) .Data(NumMatchingEmitters) ]
1282   Иначе
1282     Если (Outliner->ViewSettings.ViewMode == ENiagaraOutlinerViewModes::Performance)
1284       Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FNiagaraOutlinerTimingData>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("InstanceAvgPerFrameTime", "Average frame time for this System Instance.")) .Data(Data->AverageTime) .MinDesiredWidth(50) ]
1294       Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FNiagaraOutlinerTimingData>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("InstanceMaxPerFrameTime", "Max frame time for this System Instance.")) .Data(Data->MaxTime) .MinDesiredWidth(50) ]
1306     Иначе
1306       Если (Outliner->ViewSettings.ViewMode == ENiagaraOutlinerViewModes::Debug)
1308         Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SButton) .OnClicked(this, &FNiagaraOutlinerTreeComponentItem::CaputreSimCache) .ToolTipText(LOCTEXT("NiagaraOutlineCaptureSimCacheTooltip", "Capture a new Sim Cache for this component.")) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") //.ForegroundColor(FLinearColor::White) [ SNew(STextBlock) .Text(LOCTEXT("NiagaraOutlinerCaptureSimCache", "Capture")) //.TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") ] ]
1324         Если (TObjectPtr<UNiagaraSimCache> SimCache = Outliner->FindSimCache(*Data->ComponentName))
1326           Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SButton) .OnClicked(this, &FNiagaraOutlinerTreeComponentItem::OpenSimCache) .ToolTipText(LOCTEXT("NiagaraOutlineOpenSimCacheTooltip", "Sim Cache is available for this component. Open in new window.")) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") //.ForegroundColor(FLinearColor::White) [ SNew(STextBlock) .Text(LOCTEXT("NiagaraOutlinerOpenSimCache", "Sim Cache")) //.TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") ] ]
1342         Иначе
1344           Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SButton) .ToolTipText(LOCTEXT("NiagaraOutlineOpenSimCacheTooltipDisabled", "No Sim Cache available. Please capture one.")) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") //.ForegroundColor(FLinearColor::White) [ SNew(STextBlock) .Text(LOCTEXT("NiagaraOutlinerOpenSimCache", "Sim Cache")) //.TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") ] ]
1364   Возвращает Box
1366 Возвращает SNullWidget::NullWidget
```

<a id="sym-381012"></a>

## FNiagaraOutlinerTreeComponentItem::OpenSimCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1369 · function

```
FReply FNiagaraOutlinerTreeComponentItem::OpenSimCache()
```

AST · строки 1369–1386

```
1371 Если (FNiagaraOutlinerSystemInstanceData* Data = (FNiagaraOutlinerSystemInstanceData*)GetData())
1373   Объявляет — TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin();
1374   Вызывает check(Tree.IsValid())
1375   Объявляет — TSharedPtr<FNiagaraDebugger>& Debugger = Tree->GetDebugger();
1376   Вызывает check(Debugger.IsValid())
1377   Объявляет — UNiagaraOutliner* Outliner = Debugger->GetOutliner();
1378   Вызывает check(Outliner)
1380   Если (TObjectPtr<UNiagaraSimCache> SimCache = Outliner->FindSimCache(*Data->ComponentName))
1382     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Cast<UObject,UNiagaraSimCache>(SimCache.Get()), EToolkitMode::Standalone)
1385 Возвращает FReply::Handled()
```

<a id="sym-381013"></a>

## FNiagaraOutlinerTreeComponentItem::CaputreSimCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1388 · function

```
FReply FNiagaraOutlinerTreeComponentItem::CaputreSimCache()
```

AST · строки 1388–1405

```
1390 Если (FNiagaraOutlinerSystemInstanceData* Data = (FNiagaraOutlinerSystemInstanceData*)GetData())
1392   Объявляет — TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin();
1393   Вызывает check(Tree.IsValid())
1394   Объявляет — TSharedPtr<FNiagaraDebugger>& Debugger = Tree->GetDebugger();
1395   Вызывает check(Debugger.IsValid())
1396   Объявляет — UNiagaraOutliner* Outliner = Debugger->GetOutliner();
1397   Вызывает check(Outliner)
1399   Если (Outliner->CaptureSettings.SimCacheCaptureFrames > 0)
1401     Вызывает Debugger->TriggerSimCacheCapture(*Data->ComponentName, Outliner->CaptureSettings.CaptureDelayFrames, Outliner->CaptureSettings.SimCacheCaptureFrames)
1404 Возвращает FReply::Handled()
```

<a id="sym-381014"></a>

## FNiagaraOutlinerTreeEmitterItem::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1407 · function

```
void FNiagaraOutlinerTreeEmitterItem::SortChildren()
```

AST · строки 1407–1410

```
1408 Пустое тело функции.
```

<a id="sym-381015"></a>

## FNiagaraOutlinerTreeEmitterItem::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1412 · function

```
const void * FNiagaraOutlinerTreeEmitterItem::GetData() const
```

AST · строки 1412–1430

```
1414 Если (TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin())
1416   Если (UNiagaraOutliner* Outliner = Tree->GetDebugger()->GetOutliner())
1418     Объявляет — TSharedPtr<FNiagaraOutlinerTreeItem> CompItem = GetParent();
1419     Объявляет — TSharedPtr<FNiagaraOutlinerTreeItem> SystemItem = CompItem->GetParent();
1420     Объявляет — TSharedPtr<FNiagaraOutlinerTreeItem> WorldItem = SystemItem->GetParent();
1422     Объявляет — const FString& EmitterName = GetFullName();
1423     Объявляет — const FString& ComponentName = CompItem->GetFullName();
1424     Объявляет — const FString& SystemName = SystemItem->GetFullName();
1425     Объявляет — const FString& WorldName = WorldItem->GetFullName();
1426     Возвращает Outliner->FindEmitterData(WorldName, SystemName, ComponentName, EmitterName)
1429 Возвращает nullptr
```

<a id="sym-381016"></a>

## FNiagaraOutlinerTreeEmitterItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1432 · function

```
TSharedRef<SWidget> FNiagaraOutlinerTreeEmitterItem::GetHeaderWidget()
```

AST · строки 1432–1480

```
1434 Если (FNiagaraOutlinerEmitterInstanceData* Data = (FNiagaraOutlinerEmitterInstanceData*) GetData())
1436   Объявляет — TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin();
1437   Вызывает check(Tree.IsValid())
1438   Объявляет — TSharedPtr<FNiagaraDebugger>& Debugger = Tree->GetDebugger();
1439   Вызывает check(Debugger.IsValid())
1440   Объявляет — UNiagaraOutliner* Outliner = Debugger->GetOutliner();
1441   Вызывает check(Outliner)
1443   Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
1445   Объявляет — const FSlateBrush* SimTargetBrush = Data->SimTarget == ENiagaraSimTarget::CPUSim ? FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stack.CPUIcon") : FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stack.GPUIcon");
1447   Объявляет — UEnum* ExecStateEnum = StaticEnum<ENiagaraExecutionState>();
1449   Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FText>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("EmitterHeaderTooltip_ExecState", "Execution State")) .Data(ExecStateEnum->GetDisplayNameTextByValue((int32)Data->ExecState)) .MinDesiredWidth(50.0f) ]
1459   Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SImage) .Image(SimTargetBrush) .ToolTipText(LOCTEXT("EmitterHeaderTooltip_SimTarget", "Sim Target")) ]
1468   Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<int32>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("EmitterHeaderTooltip_NumParticles", "Num Particles")) .Data(Data->NumParticles) .MinDesiredWidth(50.0f) ]
1477   Возвращает Box
1479 Возвращает SNullWidget::NullWidget
```

<a id="sym-381017"></a>

## FNiagaraOutlinerWorldDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1484 · function

```
void FNiagaraOutlinerWorldDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1484–1486

```
1485 Пустое тело функции.
```

<a id="sym-381018"></a>

## FNiagaraOutlinerWorldDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1488 · function

```
void FNiagaraOutlinerWorldDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1488–1504

```
1490 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
1492 Объявляет — uint32 NumChildren = 0;
1493 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
1495 Цикл — for (uint32 ChildNum = 0; ChildNum < NumChildren; ++ChildNum)
1497   Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildNum);
1499   Если (ChildProperty->GetProperty()->GetFName() != GET_MEMBER_NAME_CHECKED(FNiagaraOutlinerWorldData, Systems))
1501     Вызывает ChildBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-381019"></a>

## FNiagaraOutlinerSystemDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1506 · function

```
void FNiagaraOutlinerSystemDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1506–1508

```
1507 Пустое тело функции.
```

<a id="sym-381020"></a>

## FNiagaraOutlinerSystemDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1510 · function

```
void FNiagaraOutlinerSystemDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1510–1526

```
1512 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
1514 Объявляет — uint32 NumChildren = 0;
1515 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
1517 Цикл — for (uint32 ChildNum = 0; ChildNum < NumChildren; ++ChildNum)
1519   Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildNum);
1521   Если (ChildProperty->GetProperty()->GetFName() != GET_MEMBER_NAME_CHECKED(FNiagaraOutlinerSystemData, SystemInstances))
1523     Вызывает ChildBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-381021"></a>

## FNiagaraOutlinerSystemInstanceDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1528 · function

```
void FNiagaraOutlinerSystemInstanceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1528–1530

```
1529 Пустое тело функции.
```

<a id="sym-381022"></a>

## FNiagaraOutlinerSystemInstanceDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1532 · function

```
void FNiagaraOutlinerSystemInstanceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1532–1549

```
1534 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
1536 Объявляет — uint32 NumChildren = 0;
1537 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
1539 Цикл — for (uint32 ChildNum = 0; ChildNum < NumChildren; ++ChildNum)
1541   Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildNum);
1543   Если (ChildProperty->GetProperty()->GetFName() != GET_MEMBER_NAME_CHECKED(FNiagaraOutlinerSystemInstanceData, Emitters) && ChildProperty->GetProperty()->GetFName() != GET_MEMBER_NAME_CHECKED(FNiagaraOutlinerSystemInstanceData, ComponentName))
1546     Вызывает ChildBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-381023"></a>

## FNiagaraOutlinerEmitterInstanceDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1551 · function

```
void FNiagaraOutlinerEmitterInstanceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1551–1553

```
1552 Пустое тело функции.
```

<a id="sym-381024"></a>

## FNiagaraOutlinerEmitterInstanceDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 1555 · function

```
void FNiagaraOutlinerEmitterInstanceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1555–1568

```
1557 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
1559 Объявляет — uint32 NumChildren = 0;
1560 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
1562 Цикл — for (uint32 ChildNum = 0; ChildNum < NumChildren; ++ChildNum)
1564   Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildNum);
1566   Вызывает ChildBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-381025"></a>

## FNiagaraOutlinerTreeItem::FNiagaraOutlinerTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 50 · function

```
FNiagaraOutlinerTreeItem::FNiagaraOutlinerTreeItem()
```

AST · строки 50–51

```
51 Пустое тело функции.
```

<a id="sym-381026"></a>

## FNiagaraOutlinerTreeItem::~FNiagaraOutlinerTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 53 · prototype

```
FNiagaraOutlinerTreeItem::~FNiagaraOutlinerTreeItem()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-381027"></a>

## FNiagaraOutlinerTreeItem::GetShortName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 55 · function

```
FString FNiagaraOutlinerTreeItem::GetShortName() const
```

AST · строки 55–64

```
57 Объявляет — FString Ret = GetFullName();
58 Объявляет — int32 LastDot;
59 Если (Ret.FindLastChar(TEXT('.'), LastDot))
61   Вызывает Ret.RightChopInline(LastDot+1)
63 Возвращает Ret
```

<a id="sym-381028"></a>

## FNiagaraOutlinerTreeItem::GetFullName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 66 · function

```
FString FNiagaraOutlinerTreeItem::GetFullName() const
```

AST · строки 66–69

```
68 Возвращает Name
```

<a id="sym-381029"></a>

## FNiagaraOutlinerTreeItem::GetShortNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 71 · function

```
FText FNiagaraOutlinerTreeItem::GetShortNameText()
```

AST · строки 71–71

```
71 Возвращает FText::FromString(GetShortName())
```

<a id="sym-381030"></a>

## FNiagaraOutlinerTreeItem::GetFullNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 72 · function

```
FText FNiagaraOutlinerTreeItem::GetFullNameText()
```

AST · строки 72–72

```
72 Возвращает FText::FromString(GetFullName())
```

<a id="sym-381031"></a>

## FNiagaraOutlinerTreeItem::GetParent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 74 · function

```
const TSharedPtr<FNiagaraOutlinerTreeItem> & FNiagaraOutlinerTreeItem::GetParent() const
```

Границы Ctags · строки 74–74

```
74 Возвращает Parent
```

<a id="sym-381032"></a>

## FNiagaraOutlinerTreeItem::GetChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 76 · function

```
TArray<TSharedRef<FNiagaraOutlinerTreeItem>> & FNiagaraOutlinerTreeItem::GetChildren()
```

Границы Ctags · строки 76–76

```
76 Возвращает Children
```

<a id="sym-381033"></a>

## FNiagaraOutlinerTreeItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 79 · function

```
ENiagaraOutlinerTreeItemType FNiagaraOutlinerTreeItem::GetType() const
```

AST · строки 79–79

```
79 Возвращает ENiagaraOutlinerTreeItemType::Num
```

<a id="sym-381034"></a>

## FNiagaraOutlinerTreeItem::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 80 · function

```
const void * FNiagaraOutlinerTreeItem::GetData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–80

```
80 Возвращает nullptr
```

<a id="sym-381035"></a>

## FNiagaraOutlinerTreeItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 82 · prototype

```
TSharedRef<SWidget> FNiagaraOutlinerTreeItem::GetHeaderWidget()
```

[Разбор связанной реализации](symbols-0381.md#sym-380993)

<a id="sym-381036"></a>

## FNiagaraOutlinerTreeItem::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 84 · function

```
void FNiagaraOutlinerTreeItem::SortChildren()
```

Границы Ctags · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-381037"></a>

## FNiagaraOutlinerTreeItem::GetDetailsViewContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 86 · prototype

```
TSharedPtr<FStructOnScope> & FNiagaraOutlinerTreeItem::GetDetailsViewContent()
```

[Разбор связанной реализации](symbols-0381.md#sym-380994)

<a id="sym-381038"></a>

## FNiagaraOutlinerTreeItem::RefreshWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 88 · prototype

```
void FNiagaraOutlinerTreeItem::RefreshWidget()
```

[Разбор связанной реализации](symbols-0381.md#sym-380992)

<a id="sym-381039"></a>

## FNiagaraOutlinerTreeWorldItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 109 · function

```
ENiagaraOutlinerTreeItemType FNiagaraOutlinerTreeWorldItem::GetType() const
```

AST · строки 109–109

```
109 Возвращает ENiagaraOutlinerTreeItemType::World
```

<a id="sym-381040"></a>

## FNiagaraOutlinerTreeWorldItem::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 110 · prototype

```
const void * FNiagaraOutlinerTreeWorldItem::GetData() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380999)

<a id="sym-381041"></a>

## FNiagaraOutlinerTreeWorldItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 111 · prototype

```
TSharedRef<SWidget> FNiagaraOutlinerTreeWorldItem::GetHeaderWidget()
```

[Разбор связанной реализации](symbols-0381.md#sym-381000)

<a id="sym-381042"></a>

## FNiagaraOutlinerTreeWorldItem::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 112 · prototype

```
void FNiagaraOutlinerTreeWorldItem::SortChildren()
```

[Разбор связанной реализации](symbols-0381.md#sym-380995)

<a id="sym-381043"></a>

## FNiagaraOutlinerTreeSystemItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 117 · function

```
ENiagaraOutlinerTreeItemType FNiagaraOutlinerTreeSystemItem::GetType() const
```

AST · строки 117–117

```
117 Возвращает ENiagaraOutlinerTreeItemType::System
```

<a id="sym-381044"></a>

## FNiagaraOutlinerTreeSystemItem::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 118 · prototype

```
const void * FNiagaraOutlinerTreeSystemItem::GetData() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381005)

<a id="sym-381045"></a>

## FNiagaraOutlinerTreeSystemItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 119 · prototype

```
TSharedRef<SWidget> FNiagaraOutlinerTreeSystemItem::GetHeaderWidget()
```

[Разбор связанной реализации](symbols-0382.md#sym-381006)

<a id="sym-381046"></a>

## FNiagaraOutlinerTreeSystemItem::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 120 · prototype

```
void FNiagaraOutlinerTreeSystemItem::SortChildren()
```

[Разбор связанной реализации](symbols-0382.md#sym-381001)

<a id="sym-381047"></a>

## FNiagaraOutlinerTreeComponentItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 125 · function

```
ENiagaraOutlinerTreeItemType FNiagaraOutlinerTreeComponentItem::GetType() const
```

AST · строки 125–125

```
125 Возвращает ENiagaraOutlinerTreeItemType::Component
```

<a id="sym-381048"></a>

## FNiagaraOutlinerTreeComponentItem::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 126 · prototype

```
const void * FNiagaraOutlinerTreeComponentItem::GetData() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381010)

<a id="sym-381049"></a>

## FNiagaraOutlinerTreeComponentItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 127 · prototype

```
TSharedRef<SWidget> FNiagaraOutlinerTreeComponentItem::GetHeaderWidget()
```

[Разбор связанной реализации](symbols-0382.md#sym-381011)

<a id="sym-381050"></a>

## FNiagaraOutlinerTreeComponentItem::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 128 · prototype

```
void FNiagaraOutlinerTreeComponentItem::SortChildren()
```

[Разбор связанной реализации](symbols-0382.md#sym-381008)

<a id="sym-381051"></a>

## FNiagaraOutlinerTreeComponentItem::GetShortName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 129 · function

```
FString FNiagaraOutlinerTreeComponentItem::GetShortName() const
```

AST · строки 129–148

```
132 Объявляет — FString Ret = GetFullName();
134 Объявляет — TArray<FString> Split;
135 Вызывает Name.ParseIntoArray(Split, TEXT("."))
137 Объявляет — int32 Num = Split.Num();
138 Если (Num > 1)
140   Записывает в Ret значение FString::Printf(TEXT("%s.%s"), *Split[Num-2], *Split[Num-1])
142 Иначе
142   Если (Num > 0)
144     Записывает в Ret значение Split.Last()
147 Возвращает Ret
```

<a id="sym-381052"></a>

## FNiagaraOutlinerTreeComponentItem::OpenSimCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 151 · prototype

```
FReply FNiagaraOutlinerTreeComponentItem::OpenSimCache()
```

[Разбор связанной реализации](symbols-0382.md#sym-381012)

Комментарий исходника

```
Sim Cache Debugging Controls.
```

<a id="sym-381053"></a>

## FNiagaraOutlinerTreeComponentItem::CaputreSimCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 152 · prototype

```
FReply FNiagaraOutlinerTreeComponentItem::CaputreSimCache()
```

[Разбор связанной реализации](symbols-0382.md#sym-381013)

<a id="sym-381054"></a>

## FNiagaraOutlinerTreeEmitterItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 157 · function

```
ENiagaraOutlinerTreeItemType FNiagaraOutlinerTreeEmitterItem::GetType() const
```

AST · строки 157–157

```
157 Возвращает ENiagaraOutlinerTreeItemType::Emitter
```

<a id="sym-381055"></a>

## FNiagaraOutlinerTreeEmitterItem::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 158 · prototype

```
const void * FNiagaraOutlinerTreeEmitterItem::GetData() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381015)

<a id="sym-381056"></a>

## FNiagaraOutlinerTreeEmitterItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 159 · prototype

```
TSharedRef<SWidget> FNiagaraOutlinerTreeEmitterItem::GetHeaderWidget()
```

[Разбор связанной реализации](symbols-0382.md#sym-381016)

<a id="sym-381057"></a>

## FNiagaraOutlinerTreeEmitterItem::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 160 · prototype

```
void FNiagaraOutlinerTreeEmitterItem::SortChildren()
```

[Разбор связанной реализации](symbols-0382.md#sym-381014)

<a id="sym-381058"></a>

## FNiagaraOutlinerTreeEmitterItem::GetFullName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 162 · function

```
FString FNiagaraOutlinerTreeEmitterItem::GetFullName() const
```

AST · строки 162–165

```
164 Возвращает Name
```

<a id="sym-381059"></a>

## SNiagaraOutlinerTree::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 172 · function

```
SNiagaraOutlinerTree::SLATE_BEGIN_ARGS(SNiagaraOutlinerTree)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-381060"></a>

## SNiagaraOutlinerTree::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 174 · prototype

```
SNiagaraOutlinerTree::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-381061"></a>

## SNiagaraOutlinerTree::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 178 · prototype

```
void SNiagaraOutlinerTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0381.md#sym-380974)

<a id="sym-381062"></a>

## SNiagaraOutlinerTree::CacheVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 180 · prototype

```
void SNiagaraOutlinerTree::CacheVisibility()
```

Реализация для этой записи пока не установлена.

<a id="sym-381063"></a>

## SNiagaraOutlinerTree::HandleOutlinerDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 183 · prototype

```
void SNiagaraOutlinerTree::HandleOutlinerDataChanged()
```

Комментарий исходника

```
Handle the data changing under us.
```

<a id="sym-381064"></a>

## SNiagaraOutlinerTree::RequestRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 185 · function

```
void SNiagaraOutlinerTree::RequestRefresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–185

```
185 Записывает в bNeedsRefresh значение true
```

<a id="sym-381065"></a>

## SNiagaraOutlinerTree::ToggleItemExpansion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 187 · prototype

```
void SNiagaraOutlinerTree::ToggleItemExpansion(TSharedPtr<FNiagaraOutlinerTreeItem> & Item)
```

[Разбор связанной реализации](symbols-0381.md#sym-380973)

<a id="sym-381066"></a>

## SNiagaraOutlinerTree::GetSearchText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 189 · function

```
const FText & SNiagaraOutlinerTree::GetSearchText() const
```

Границы Ctags · строки 189–189

```
189 Возвращает SearchText
```

<a id="sym-381067"></a>

## SNiagaraOutlinerTree::GetDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 191 · function

```
TSharedPtr<FNiagaraDebugger> & SNiagaraOutlinerTree::GetDebugger()
```

Границы Ctags · строки 191–191

```
191 Возвращает Debugger
```

<a id="sym-381068"></a>

## SNiagaraOutlinerTree::OnGenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 195 · prototype

```
TSharedRef<ITableRow> SNiagaraOutlinerTree::OnGenerateRow(TSharedRef<FNiagaraOutlinerTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0381.md#sym-380975)

Комментарий исходника

```
Generate a row for the tree
```

<a id="sym-381069"></a>

## SNiagaraOutlinerTree::OnGetChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 198 · prototype

```
void SNiagaraOutlinerTree::OnGetChildren(TSharedRef<FNiagaraOutlinerTreeItem> InItem,TArray<TSharedRef<FNiagaraOutlinerTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0381.md#sym-380976)

Комментарий исходника

```
Get the children of an item
```

<a id="sym-381070"></a>

## SNiagaraOutlinerTree::HandleExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 200 · prototype

```
void SNiagaraOutlinerTree::HandleExpansionChanged(TSharedRef<FNiagaraOutlinerTreeItem> InItem,bool bExpanded)
```

[Разбор связанной реализации](symbols-0381.md#sym-380977)

<a id="sym-381071"></a>

## SNiagaraOutlinerTree::HandleSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 202 · prototype

```
void SNiagaraOutlinerTree::HandleSelectionChanged(TSharedPtr<FNiagaraOutlinerTreeItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0381.md#sym-380978)

<a id="sym-381072"></a>

## SNiagaraOutlinerTree::RefreshTree

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 205 · prototype

```
void SNiagaraOutlinerTree::RefreshTree()
```

[Разбор связанной реализации](symbols-0381.md#sym-380985)

Комментарий исходника

```
Refresh the tree.
```

<a id="sym-381073"></a>

## SNiagaraOutlinerTree::RefreshTree_Helper

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 208 · prototype

```
void SNiagaraOutlinerTree::RefreshTree_Helper(const TSharedPtr<FNiagaraOutlinerTreeItem> & InTreeEntry)
```

[Разбор связанной реализации](symbols-0381.md#sym-380981)

Комментарий исходника

```
Recursive helper refresh the tree.
```

<a id="sym-381074"></a>

## SNiagaraOutlinerTree::AddChildItemToEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 211 · prototype

```
TSharedPtr<FNiagaraOutlinerTreeItem> SNiagaraOutlinerTree::AddChildItemToEntry(TArray<TSharedRef<FNiagaraOutlinerTreeItem>> & ExistingEntries,const TSharedPtr<FNiagaraOutlinerTreeItem> & InItem,FString ChildName,bool DefaultVisibility,ENiagaraOutlinerSystemExpansionState DefaultExpansion)
```

[Разбор связанной реализации](symbols-0381.md#sym-380979)

<a id="sym-381075"></a>

## SNiagaraOutlinerTree::OutlinerItemToStringDebug

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 213 · prototype

```
FString SNiagaraOutlinerTree::OutlinerItemToStringDebug(TSharedRef<FNiagaraOutlinerTreeItem> Item)
```

[Разбор связанной реализации](symbols-0381.md#sym-380970)

<a id="sym-381076"></a>

## FNiagaraOutlinerWorldDetailsCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 239 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraOutlinerWorldDetailsCustomization::MakeInstance()
```

AST · строки 239–242

```
241 Возвращает MakeShared<FNiagaraOutlinerWorldDetailsCustomization>()
```

<a id="sym-381077"></a>

## FNiagaraOutlinerWorldDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 245 · prototype

```
void FNiagaraOutlinerWorldDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381017)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381078"></a>

## FNiagaraOutlinerWorldDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 246 · prototype

```
void FNiagaraOutlinerWorldDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381018)

<a id="sym-381079"></a>

## FNiagaraOutlinerSystemDetailsCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 253 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraOutlinerSystemDetailsCustomization::MakeInstance()
```

AST · строки 253–256

```
255 Возвращает MakeShared<FNiagaraOutlinerSystemDetailsCustomization>()
```

<a id="sym-381080"></a>

## FNiagaraOutlinerSystemDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 259 · prototype

```
void FNiagaraOutlinerSystemDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381019)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381081"></a>

## FNiagaraOutlinerSystemDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 260 · prototype

```
void FNiagaraOutlinerSystemDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381020)

<a id="sym-381082"></a>

## FNiagaraOutlinerSystemInstanceDetailsCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 267 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraOutlinerSystemInstanceDetailsCustomization::MakeInstance()
```

AST · строки 267–270

```
269 Возвращает MakeShared<FNiagaraOutlinerSystemInstanceDetailsCustomization>()
```

<a id="sym-381083"></a>

## FNiagaraOutlinerSystemInstanceDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 273 · prototype

```
void FNiagaraOutlinerSystemInstanceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381021)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381084"></a>

## FNiagaraOutlinerSystemInstanceDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 274 · prototype

```
void FNiagaraOutlinerSystemInstanceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381022)

<a id="sym-381085"></a>

## FNiagaraOutlinerEmitterInstanceDetailsCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 281 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraOutlinerEmitterInstanceDetailsCustomization::MakeInstance()
```

AST · строки 281–284

```
283 Возвращает MakeShared<FNiagaraOutlinerEmitterInstanceDetailsCustomization>()
```

<a id="sym-381086"></a>

## FNiagaraOutlinerEmitterInstanceDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 287 · prototype

```
void FNiagaraOutlinerEmitterInstanceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381023)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381087"></a>

## FNiagaraOutlinerEmitterInstanceDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.h, строка 288 · prototype

```
void FNiagaraOutlinerEmitterInstanceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381024)

<a id="sym-381088"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::FAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 13 · function

```
NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::FAdapter(uint8 * ObjectAddress)
```

AST · строки 13–17

```
15 Вызывает check(ObjectAddress != nullptr)
16 Записывает в ParameterBinding значение reinterpret_cast<FNiagaraParameterBinding*>(ObjectAddress)
```

<a id="sym-381089"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::IsSetToParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 19 · function

```
bool NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::IsSetToParameter() const
```

AST · строки 19–22

```
21 Возвращает !ParameterBinding->HasDefaultValueEditorOnly() || ParameterBinding->ResolvedParameter.GetName().IsNone() == false
```

<a id="sym-381090"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 24 · function

```
bool NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowConstantValue() const
```

Возвращает результат ParameterBinding->HasDefaultValueEditorOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает ParameterBinding->HasDefaultValueEditorOnly()
```

<a id="sym-381091"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetConstantTypeDef

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 29 · function

```
FNiagaraTypeDefinition NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetConstantTypeDef() const
```

AST · строки 29–32

```
31 Возвращает ParameterBinding->GetDefaultResolvedParameter().GetType()
```

<a id="sym-381092"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 34 · function

```
TConstArrayView<uint8> NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetConstantValue() const
```

Возвращает результат ParameterBinding->GetDefaultValueEditorOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает ParameterBinding->GetDefaultValueEditorOnly()
```

<a id="sym-381093"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::SetConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 39 · function

```
void NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::SetConstantValue(TConstArrayView<uint8> Memory) const
```

Передаёт управление ParameterBinding->SetDefaultValueEditorOnly с аргументами Memory. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает ParameterBinding->SetDefaultValueEditorOnly(Memory)
```

<a id="sym-381094"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetBoundParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 44 · function

```
const FNiagaraVariableBase & NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetBoundParameter() const
```

Границы Ctags · строки 44–47

```
46 Возвращает ParameterBinding->AliasedParameter
```

<a id="sym-381095"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::SetBoundParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 49 · function

```
void NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::SetBoundParameter(const FInstancedStruct & Parameter)
```

AST · строки 49–62

```
51 Если ( Parameter.IsValid() )
53   Объявляет — const FNiagaraParameterBinding& BindingData = Parameter.Get<FNiagaraParameterBinding>();
54   Записывает в ParameterBinding->AliasedParameter значение BindingData.AliasedParameter
55   Записывает в ParameterBinding->ResolvedParameter значение BindingData.ResolvedParameter
57 Иначе
59   Записывает в ParameterBinding->AliasedParameter значение FNiagaraVariableBase()
60   Записывает в ParameterBinding->ResolvedParameter значение FNiagaraVariableBase()
```

<a id="sym-381096"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::IsSetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 64 · function

```
bool NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::IsSetToDefault() const
```

Возвращает результат ParameterBinding->IsSetToDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает ParameterBinding->IsSetToDefault()
```

<a id="sym-381097"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::SetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 69 · function

```
void NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::SetToDefault()
```

Передаёт управление ParameterBinding->SetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ParameterBinding->SetToDefault()
```

<a id="sym-381098"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::CollectBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 74 · function

```
void NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::CollectBindings(const FNiagaraVariableBase & AliasedVariable,const FNiagaraVariableBase & ResolvedVariable,TArray<TPair<FName,FInstancedStruct>> & OutBindings) const
```

AST · строки 74–81

```
76 Объявляет — TPair<FName, FInstancedStruct>& BindingData = OutBindings.AddDefaulted_GetRef();
77 Записывает в BindingData.Key значение AliasedVariable.GetName()
78 Объявляет — FNiagaraParameterBinding& Binding = BindingData.Value.InitializeAs<FNiagaraParameterBinding>();
79 Записывает в Binding.AliasedParameter значение AliasedVariable
80 Записывает в Binding.ResolvedParameter значение ResolvedVariable
```

<a id="sym-381099"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowUserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 83 · function

```
bool NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowUserParameters() const
```

Возвращает результат ParameterBinding->AllowUserParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает ParameterBinding->AllowUserParameters()
```

<a id="sym-381100"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowSystemParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 84 · function

```
bool NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowSystemParameters() const
```

Возвращает результат ParameterBinding->AllowSystemParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает ParameterBinding->AllowSystemParameters()
```

<a id="sym-381101"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowEmitterParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 85 · function

```
bool NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowEmitterParameters() const
```

Возвращает результат ParameterBinding->AllowEmitterParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает ParameterBinding->AllowEmitterParameters()
```

<a id="sym-381102"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowParticleParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 86 · function

```
bool NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowParticleParameters() const
```

Возвращает результат ParameterBinding->AllowParticleParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает ParameterBinding->AllowParticleParameters()
```

<a id="sym-381103"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowStaticVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 87 · function

```
bool NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::AllowStaticVariables() const
```

Возвращает результат ParameterBinding->AllowStaticVariables без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает ParameterBinding->AllowStaticVariables()
```

<a id="sym-381104"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetAllowedDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 89 · function

```
TConstArrayView<UClass * > NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetAllowedDataInterfaces() const
```

Возвращает результат ParameterBinding->GetAllowedDataInterfaces без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает ParameterBinding->GetAllowedDataInterfaces()
```

<a id="sym-381105"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetAllowedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 90 · function

```
TConstArrayView<UClass * > NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetAllowedObjects() const
```

Возвращает результат ParameterBinding->GetAllowedObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает ParameterBinding->GetAllowedObjects()
```

<a id="sym-381106"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetAllowedInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 91 · function

```
TConstArrayView<UClass * > NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetAllowedInterfaces() const
```

Возвращает результат ParameterBinding->GetAllowedInterfaces без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает ParameterBinding->GetAllowedInterfaces()
```

<a id="sym-381107"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetAllowedTypeDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 92 · function

```
TConstArrayView<FNiagaraTypeDefinition> NiagaraParameterBindingAdapterCustomizationPrivate::FAdapter::GetAllowedTypeDefinitions() const
```

Возвращает результат ParameterBinding->GetAllowedTypeDefinitions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает ParameterBinding->GetAllowedTypeDefinitions()
```

<a id="sym-381108"></a>

## NiagaraParameterBindingAdapterCustomizationPrivate::CreateAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 97 · function

```
TUniquePtr<FNiagaraParameterBindingAdapter> NiagaraParameterBindingAdapterCustomizationPrivate::CreateAdapter(uint8 * ObjectAddress)
```

AST · строки 97–100

```
99 Возвращает MakeUnique<FAdapter>(ObjectAddress)
```

<a id="sym-381109"></a>

## FNiagaraParameterBindingCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.cpp, строка 103 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraParameterBindingCustomization::MakeInstance()
```

AST · строки 103–106

```
105 Возвращает MakeShared<FNiagaraParameterBindingAdapterCustomization>(&NiagaraParameterBindingAdapterCustomizationPrivate::CreateAdapter)
```

<a id="sym-381110"></a>

## FNiagaraParameterBindingCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterBindingCustomization.h, строка 9 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraParameterBindingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0382.md#sym-381109)

<a id="sym-381111"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::FNiagaraParameterCollectionCustomNodeBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 28 · function

```
FNiagaraParameterCollectionCustomNodeBuilder::FNiagaraParameterCollectionCustomNodeBuilder(TSharedRef<INiagaraParameterCollectionViewModel> InViewModel,bool bInAllowMetaData=true)
```

AST · строки 28–32

```
29 Инициализирует — : ViewModel(InViewModel), bAllowMetaData(bInAllowMetaData)
31 Вызывает ViewModel->OnCollectionChanged().AddRaw(this, &FNiagaraParameterCollectionCustomNodeBuilder::OnCollectionViewModelChanged)
```

<a id="sym-381112"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::~FNiagaraParameterCollectionCustomNodeBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 34 · function

```
FNiagaraParameterCollectionCustomNodeBuilder::~FNiagaraParameterCollectionCustomNodeBuilder()
```

AST · строки 34–37

```
36 Вызывает ViewModel->OnCollectionChanged().RemoveAll(this)
```

<a id="sym-381113"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::SetOnRebuildChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 39 · function

```
void FNiagaraParameterCollectionCustomNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-381114"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::GenerateHeaderRowContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 44 · function

```
void FNiagaraParameterCollectionCustomNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-381115"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 45 · function

```
void FNiagaraParameterCollectionCustomNodeBuilder::Tick(float DeltaTime)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-381116"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::RequiresTick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 46 · function

```
bool FNiagaraParameterCollectionCustomNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-381117"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::InitiallyCollapsed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 47 · function

```
bool FNiagaraParameterCollectionCustomNodeBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-381118"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 48 · function

```
FName FNiagaraParameterCollectionCustomNodeBuilder::GetName() const
```

AST · строки 48–52

```
50 Объявляет — static const FName NiagaraCustomNodeBuilder("NiagaraCustomNodeBuilder");
51 Возвращает NiagaraCustomNodeBuilder
```

<a id="sym-381119"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::GenerateChildContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 54 · function

```
void FNiagaraParameterCollectionCustomNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 54–215

```
56 Объявляет — const TArray<TSharedRef<INiagaraParameterViewModel>>& Parameters = ViewModel->GetParameters();
58 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
60 Перебор — for (const TSharedRef<INiagaraParameterViewModel>& Parameter : Parameters)
62   Объявляет — TSharedPtr<SWidget> NameWidget;
64   Если (Parameter->CanRenameParameter())
66     Записывает в NameWidget значение SNew(SInlineEditableTextBlock) .Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterInlineEditableText") .Text(Parameter, &INiagaraParameterViewModel::GetNameText) .MaximumLength(NAME_SIZE-1) .OnVerifyTextChanged(Parameter, &INiagaraParameterViewModel::VerifyNodeNameTextChanged) .OnTextCommitted(Parameter, &INiagaraParameterViewModel::NameTextCommitted)
74   Иначе
76     Записывает в NameWidget значение SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(Parameter, &INiagaraParameterViewModel::GetNameText)
84   Объявляет — IDetailPropertyRow* Row = nullptr;
86   Объявляет — TSharedPtr<SWidget> CustomValueWidget;
87   Объявляет — bool bCustomize = true;
89   Выбор ветви — switch (Parameter->GetDefaultValueType())
91     Ветка INiagaraParameterViewModel::EDefaultValueType::Struct
92       Записывает в Row значение ChildrenBuilder.AddExternalStructureProperty(Parameter->GetDefaultValueStruct(), NAME_None, FAddPropertyParams().UniqueId(Parameter->GetName()))
93       Выходит из ближайшего цикла или switch — break;
95     Ветка INiagaraParameterViewModel::EDefaultValueType::DataInterface
97       Объявляет — UNiagaraDataInterface* DefaultValueObject = Parameter->GetDefaultValueDataInterface();
99       Если (DefaultValueObject != nullptr)
101         Объявляет — TArray<UObject*> Objects;
102         Вызывает Objects.Add(DefaultValueObject)
104         Объявляет — FAddPropertyParams Params = FAddPropertyParams() .UniqueId(Parameter->GetName()) .AllowChildren(true) .CreateCategoryNodes(false);
109         Записывает в Row значение ChildrenBuilder.AddExternalObjectProperty(Objects, NAME_None, Params)
110         Записывает в CustomValueWidget значение SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(FText::FromString(FName::NameToDisplayString(DefaultValueObject->GetClass()->GetName(), false)))
115       Иначе
117         Операция — ChildrenBuilder.AddCustomRow(FText()) .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(STextBlock) .Text(NSLOCTEXT("NiagaraParameterCollectionCustomNodeBuilder", "NullObjectValue", "(null)")) ]
128       Выходит из ближайшего цикла или switch — break;
131     Ветка INiagaraParameterViewModel::EDefaultValueType::ObjectAsset
133       Операция — ChildrenBuilder.AddCustomRow(FText()) .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .AllowedClass(Parameter->GetType().GetClass()) .ObjectPath_Lambda( [Parameter]() -> FString { TObjectPtr<UObject> DefaultValueObject = Parameter->GetDefaultValueObjectAsset(); return DefaultValueObject ? DefaultValueObject.GetPathName() : FString(); } ) .DisplayBrowse(true) .DisplayUseSelected(true) .DisplayThumbnail(true) .EnableContentPicker(true) .OnObjectChanged_Lambda( [Parameter](const FAssetData& AssetData) { Parameter->SetDefaultValueObjectAsset(AssetData.GetAsset()); } ) ]
160       Выходит из ближайшего цикла или switch — break;
163     Ветка default
164       Вызывает checkNoEntry()
165       Выходит из ближайшего цикла или switch — break;
168   Если (Row)
171     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Row->GetPropertyHandle();
172     Вызывает PropertyHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP(Parameter, &INiagaraParameterViewModel::NotifyDefaultValueChanged))
174     Вызывает PropertyHandle->SetOnChildPropertyValueChanged( FSimpleDelegate::CreateSP(Parameter, &INiagaraParameterViewModel::NotifyDefaultValueChanged))
177     Если (bCustomize)
179       Объявляет — TSharedPtr<SWidget> DefaultNameWidget;
180       Объявляет — TSharedPtr<SWidget> DefaultValueWidget;
181       Объявляет — FDetailWidgetRow& CustomWidget = Row->CustomWidget(true);
183       Вызывает Row->GetDefaultWidgets(DefaultNameWidget, DefaultValueWidget, CustomWidget)
184       Операция — CustomWidget .NameContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ NameWidget.ToSharedRef() ] ]
194       Если (CustomValueWidget.IsValid())
196         Операция — CustomWidget.ValueContent() [ CustomValueWidget.ToSharedRef() ]
202       Операция — CustomWidget.ExtensionContent() [ SNew(SButton) .OnClicked_Raw(this, &FNiagaraParameterCollectionCustomNodeBuilder::DeleteParameter, Parameter->GetVariable()) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ]
```

<a id="sym-381120"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::GenerateChildContent::__anond57c32910102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 144 · function

```
FString FNiagaraParameterCollectionCustomNodeBuilder::GenerateChildContent::__anond57c32910102()
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — [Parameter]
145 Объявляет — TObjectPtr<UObject> DefaultValueObject = Parameter->GetDefaultValueObjectAsset();
146 Возвращает DefaultValueObject ? DefaultValueObject.GetPathName() : FString()
```

<a id="sym-381121"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::GenerateChildContent::__anond57c32910202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 155 · function

```
FNiagaraParameterCollectionCustomNodeBuilder::GenerateChildContent::__anond57c32910202(const FAssetData& AssetData)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [Parameter]
156 Вызывает Parameter->SetDefaultValueObjectAsset(AssetData.GetAsset())
```

<a id="sym-381122"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::DeleteParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 218 · function

```
FReply FNiagaraParameterCollectionCustomNodeBuilder::DeleteParameter(FNiagaraVariable Parameter)
```

AST · строки 218–222

```
220 Вызывает ViewModel->DeleteParameters({Parameter})
221 Возвращает FReply::Handled()
```

<a id="sym-381123"></a>

## FNiagaraParameterCollectionCustomNodeBuilder::OnCollectionViewModelChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraParameterCollectionCustomNodeBuilder.h, строка 224 · function

```
void FNiagaraParameterCollectionCustomNodeBuilder::OnCollectionViewModelChanged()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-381124"></a>

## FindChildPlatformSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 33 · function

```
TSharedPtr<IPropertyHandle> FindChildPlatformSet(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 33–59

```
35 Если (FStructProperty* Property = CastField<FStructProperty>(PropertyHandle->GetProperty()))
37   Если (Property->Struct == FNiagaraPlatformSet::StaticStruct())
39     Возвращает PropertyHandle
44 Объявляет — uint32 NumChildren = 0;
45 Вызывает PropertyHandle->GetNumChildren(NumChildren)
47 Цикл — for (int32 Idx = 0; Idx < static_cast<int32>(NumChildren); ++Idx)
49   Объявляет — TSharedPtr<IPropertyHandle> Child = PropertyHandle->GetChildHandle(Idx);
51   Объявляет — TSharedPtr<IPropertyHandle> ChildResult = FindChildPlatformSet(Child);
52   Если (ChildResult.IsValid())
54     Возвращает ChildResult
58 Возвращает TSharedPtr<IPropertyHandle>()
```

<a id="sym-381125"></a>

## GetBaseAddress

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 61 · function

```
uint8 * GetBaseAddress(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 61–89

```
63 Если (PropertyHandle->GetNumOuterObjects() > 0)
65   Объявляет — TArray<UObject*> Objects;
66   Вызывает PropertyHandle->GetOuterObjects(Objects)
67   Возвращает reinterpret_cast<uint8*>(Objects[0])
71 Объявляет — TSharedPtr<IPropertyHandle> LastParent = PropertyHandle;
72 Цикл с условием — while (true)
74   Объявляет — TSharedPtr<IPropertyHandle> NewParent = LastParent->GetParentHandle();
75   Если (!ensureMsgf(NewParent.IsValid() && NewParent != LastParent, TEXT("Unable to walk property chain")))
77     Выходит из ближайшего цикла или switch — break;
80   Объявляет — TSharedPtr<IPropertyHandleStruct> StructHandle = NewParent->AsStruct();
81   Если (StructHandle.IsValid())
83     Возвращает StructHandle->GetStructData()->GetStructMemory()
85   Записывает в LastParent значение NewParent
88 Возвращает nullptr
```

<a id="sym-381126"></a>

## FNiagaraPlatformSetCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 91 · function

```
void FNiagaraPlatformSetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 91–186

```
93 Записывает в PropertyHandle значение InPropertyHandle
94 Объявляет — TArray<TWeakObjectPtr<UObject>> WeakObjectPtrs = CustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
96 Объявляет — uint8* BaseAddress = GetBaseAddress(InPropertyHandle);
97 Если (!BaseAddress)
99   Завершает вызов без значения
102 Записывает в TargetPlatformSet значение reinterpret_cast<FNiagaraPlatformSet*>(PropertyHandle->GetValueBaseAddress(BaseAddress))
104 Если (PlatformSelectionStates.Num() == 0)
106   Вызывает PlatformSelectionStates.Add(MakeShared<ENiagaraPlatformSelectionState>(ENiagaraPlatformSelectionState::Enabled))
107   Вызывает PlatformSelectionStates.Add(MakeShared<ENiagaraPlatformSelectionState>(ENiagaraPlatformSelectionState::Disabled))
108   Вызывает PlatformSelectionStates.Add(MakeShared<ENiagaraPlatformSelectionState>(ENiagaraPlatformSelectionState::Default))
112 Записывает в SystemScalabilitySettings значение nullptr
113 Записывает в EmitterScalabilitySettings значение nullptr
114 Записывает в SystemScalabilityOverrides значение nullptr
115 Записывает в EmitterScalabilityOverrides значение nullptr
116 Вызывает PlatformSetArray.Reset()
117 Записывает в PlatformSetArrayIndex значение INDEX_NONE
121 Объявляет — TSharedPtr<IPropertyHandle> CurrHandle = PropertyHandle->GetParentHandle();
122 Цикл с условием — while (CurrHandle)
124   Объявляет — int32 ThisIndex = CurrHandle->GetIndexInArray();
125   Если (ThisIndex != INDEX_NONE)
127     Записывает в PlatformSetArrayProperty значение CurrHandle->GetParentHandle()
128     Записывает в PlatformSetArray значение PlatformSetArrayProperty->AsArray()
129     Записывает в PlatformSetArrayIndex значение ThisIndex
131   Иначе
133     Вызывает PlatformSetArrayProperty.Reset()
134     Вызывает PlatformSetArray.Reset()
135     Записывает в PlatformSetArrayIndex значение INDEX_NONE
138   Если (FProperty* CurrProperty = CurrHandle->GetProperty())
140     Если (UStruct* CurrStruct = CurrProperty->GetOwnerStruct())
142       Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = CurrHandle->GetParentHandle();
143       Если (CurrStruct == FNiagaraSystemScalabilitySettingsArray::StaticStruct())
145         Записывает в SystemScalabilitySettings значение reinterpret_cast<FNiagaraSystemScalabilitySettingsArray*>(ParentHandle->GetValueBaseAddress(BaseAddress))
146         Выходит из ближайшего цикла или switch — break;
148       Иначе
148         Если (CurrStruct == FNiagaraEmitterScalabilitySettingsArray::StaticStruct())
150           Записывает в EmitterScalabilitySettings значение reinterpret_cast<FNiagaraEmitterScalabilitySettingsArray*>(ParentHandle->GetValueBaseAddress(BaseAddress))
151           Выходит из ближайшего цикла или switch — break;
153         Иначе
153           Если (CurrStruct == FNiagaraSystemScalabilityOverrides::StaticStruct())
155             Записывает в SystemScalabilityOverrides значение reinterpret_cast<FNiagaraSystemScalabilityOverrides*>(ParentHandle->GetValueBaseAddress(BaseAddress))
156             Выходит из ближайшего цикла или switch — break;
158           Иначе
158             Если (CurrStruct == FNiagaraEmitterScalabilityOverrides::StaticStruct())
160               Записывает в EmitterScalabilityOverrides значение reinterpret_cast<FNiagaraEmitterScalabilityOverrides*>(ParentHandle->GetValueBaseAddress(BaseAddress))
161               Выходит из ближайшего цикла или switch — break;
163             Иначе
163               Если (PlatformSetArray.IsValid() && PlatformSetArrayProperty->HasMetaData("NiagaraOrthogonalPlatformSets"))
165                 Выходит из ближайшего цикла или switch — break;
170   Записывает в CurrHandle значение CurrHandle->GetParentHandle()
173 Вызывает UpdateCachedConflicts()
175 Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FNiagaraPlatformSetCustomization::OnPropertyValueChanged))
176 Вызывает PropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateLambda([&]{ TargetPlatformSet->OnChanged(); }))
178 Операция — HeaderRow .WholeRowContent() [ SAssignNew(QualityLevelWidgetBox, SWrapBox) .UseAllottedSize(true) ]
185 Вызывает GenerateQualityLevelSelectionWidgets()
```

<a id="sym-381127"></a>

## FNiagaraPlatformSetCustomization::CustomizeHeader::__anon888243c10102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 176 · function

```
FNiagaraPlatformSetCustomization::CustomizeHeader::__anon888243c10102
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [&]
176 Вызывает TargetPlatformSet->OnChanged()
```

<a id="sym-381128"></a>

## FNiagaraPlatformSetCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 188 · function

```
void FNiagaraPlatformSetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 188–192

```
190 Объявляет — TSharedPtr<IPropertyHandle> CVarConditionsHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraPlatformSet, CVarConditions));
191 Вызывает ChildBuilder.AddProperty(CVarConditionsHandle.ToSharedRef())
```

<a id="sym-381129"></a>

## FNiagaraPlatformSetCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 194 · function

```
FText FNiagaraPlatformSetCustomization::GetCurrentText() const
```

Возвращает результат LOCTEXT с аргументами "Platforms", "Platforms". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает LOCTEXT("Platforms", "Platforms")
```

<a id="sym-381130"></a>

## FNiagaraPlatformSetCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 199 · function

```
FText FNiagaraPlatformSetCustomization::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Platforms", "Platforms". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает LOCTEXT("Platforms", "Platforms")
```

<a id="sym-381131"></a>

## FNiagaraPlatformSetCustomization::GenerateQualityLevelSelectionWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 204 · function

```
void FNiagaraPlatformSetCustomization::GenerateQualityLevelSelectionWidgets()
```

AST · строки 204–314

```
206 Вызывает QualityLevelWidgetBox->ClearChildren()
208 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
209 Вызывает check(Settings)
211 Объявляет — int32 NumQualityLevels = Settings->QualityLevels.Num();
213 Вызывает QualityLevelMenuAnchors.Reset()
214 Вызывает QualityLevelMenuContents.Reset()
215 Вызывает QualityLevelMenuAnchors.SetNum(NumQualityLevels)
216 Вызывает QualityLevelMenuContents.SetNum(NumQualityLevels)
218 Цикл — for (int32 QualityLevel = 0; QualityLevel < NumQualityLevels; ++QualityLevel)
220   Объявляет — bool First = QualityLevel == 0;
221   Объявляет — bool Last = QualityLevel == (NumQualityLevels - 1);
223   Если (!QualityLevelMenuAnchors[QualityLevel].IsValid())
225     Записывает в QualityLevelMenuAnchors[QualityLevel] значение SNew(SMenuAnchor) .ToolTipText(LOCTEXT("AddPlatformOverride", "Add an override for a specific platform.")) .OnGetMenuContent(this, &FNiagaraPlatformSetCustomization::GenerateDeviceProfileTreeWidget, QualityLevel) [ SNew(SButton) .Visibility_Lambda([this, QualityLevel]() { return QualityLevelWidgetBox->GetChildren()->GetChildAt(QualityLevel)->IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnClicked(this, &FNiagaraPlatformSetCustomization::ToggleMenuOpenForQualityLevel, QualityLevel) [ SNew(SBox) .WidthOverride(8) .HeightOverride(8) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.DropdownButton")) ] ] ]
250   Операция — QualityLevelWidgetBox->AddSlot() .Padding(0, 0, 1, 0) [ SNew(SBox) .WidthOverride(100) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .Style(FNiagaraEditorStyle::Get(), First ? "NiagaraEditor.PlatformSet.StartButton" : (Last ? "NiagaraEditor.PlatformSet.EndButton" : "NiagaraEditor.PlatformSet.MiddleButton")) .IsChecked(this, &FNiagaraPlatformSetCustomization::IsQLChecked, QualityLevel) .OnCheckStateChanged(this, &FNiagaraPlatformSetCustomization::QLCheckStateChanged, QualityLevel) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(6,2,2,4) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.PlatformSet.ButtonText") .Text(FNiagaraPlatformSet::GetQualityLevelText(QualityLevel)) .ColorAndOpacity(this, &FNiagaraPlatformSetCustomization::GetQualityLevelButtonTextColor, QualityLevel) .ShadowOffset(FVector2D(1, 1)) ] // error icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0,0,2,0) [ SNew(SBox) .WidthOverride(12) .HeightOverride(12) [ SNew(SImage) .ToolTipText(this, &FNiagaraPlatformSetCustomization::GetQualityLevelErrorToolTip, QualityLevel) .Visibility(this, &FNiagaraPlatformSetCustomization::GetQualityLevelErrorVisibility, QualityLevel) .Image(FAppStyle::GetBrush("Icons.Error")) ] ] // dropdown button + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0,0,2,0) [ QualityLevelMenuAnchors[QualityLevel].ToSharedRef() ] ] ] + SVerticalBox::Slot() .AutoHeight() [ GenerateAdditionalDevicesWidgetForQL(QualityLevel) ] ] ]
```

<a id="sym-381132"></a>

## FNiagaraPlatformSetCustomization::GenerateQualityLevelSelectionWidgets::__anon888243c10202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 231 · function

```
FNiagaraPlatformSetCustomization::GenerateQualityLevelSelectionWidgets::__anon888243c10202()
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [this, QualityLevel]
232 Возвращает QualityLevelWidgetBox->GetChildren()->GetChildAt(QualityLevel)->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-381133"></a>

## FNiagaraPlatformSetCustomization::UpdateCachedConflicts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 316 · function

```
void FNiagaraPlatformSetCustomization::UpdateCachedConflicts()
```

AST · строки 316–386

```
318 Объявляет — TArray<const FNiagaraPlatformSet*> PlatformSets;
319 Если (SystemScalabilityOverrides != nullptr)
321   Перебор — for (FNiagaraSystemScalabilityOverride& Override : SystemScalabilityOverrides->Overrides)
323     Вызывает PlatformSets.Add(&Override.Platforms)
326 Иначе
326   Если (EmitterScalabilityOverrides != nullptr)
328     Перебор — for (FNiagaraEmitterScalabilityOverride& Override : EmitterScalabilityOverrides->Overrides)
330       Вызывает PlatformSets.Add(&Override.Platforms)
333   Иначе
333     Если (SystemScalabilitySettings != nullptr)
335       Перебор — for (FNiagaraSystemScalabilitySettings& Settings : SystemScalabilitySettings->Settings)
337         Вызывает PlatformSets.Add(&Settings.Platforms)
340     Иначе
340       Если (EmitterScalabilitySettings != nullptr)
342         Перебор — for (FNiagaraEmitterScalabilitySettings& Settings : EmitterScalabilitySettings->Settings)
344           Вызывает PlatformSets.Add(&Settings.Platforms)
347       Иначе
347         Если (PlatformSetArray.IsValid())
350           Объявляет — FName PlatformSetPropertyName = PropertyHandle->GetProperty()->GetFName();
352           Объявляет — auto AddPlatformSetProperty = [&PlatformSets](TSharedPtr<IPropertyHandle> Handle) { FProperty* Prop = Handle->GetProperty(); if (const FStructProperty* StructProp = CastField<FStructProperty>(Prop)) { if (StructProp->Struct == FNiagaraPlatformSet::StaticStruct()) { TArray<void*> Raw; Handle->AccessRawData(Raw); if (Raw.Num() == 1 && Raw[0] != nullptr) { if (FNiagaraPlatformSet* FoundPlatformSet = reinterpret_cast<FNiagaraPlatformSet*>(Raw[0])) { PlatformSets.Add(FoundPlatformSet); } } } } };
372           Объявляет — uint32 NumElements = 0;
373           Вызывает PlatformSetArray->GetNumElements(NumElements)
374           Цикл — for (uint32 i = 0; i < NumElements; ++i)
376             Объявляет — TSharedPtr<IPropertyHandle> ElemProperty = PlatformSetArray->GetElement(i);
377             Если (TSharedPtr<IPropertyHandle> ElemPlatformSetPropertyHandle = FindChildPlatformSet(ElemProperty))
379               Вызывает AddPlatformSetProperty(ElemPlatformSetPropertyHandle)
384 Вызывает CachedConflicts.Reset()
385 Вызывает FNiagaraPlatformSet::GatherConflicts(PlatformSets, CachedConflicts)
```

<a id="sym-381134"></a>

## FNiagaraPlatformSetCustomization::UpdateCachedConflicts::__anon888243c10302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 353 · function

```
FNiagaraPlatformSetCustomization::UpdateCachedConflicts::__anon888243c10302(TSharedPtr<IPropertyHandle> Handle)
```

Лямбда AST · строки 353–370

```
352 Захват лямбды — [&PlatformSets]
354 Объявляет — FProperty* Prop = Handle->GetProperty();
355 Если (const FStructProperty* StructProp = CastField<FStructProperty>(Prop))
357   Если (StructProp->Struct == FNiagaraPlatformSet::StaticStruct())
359     Объявляет — TArray<void*> Raw;
360     Вызывает Handle->AccessRawData(Raw)
361     Если (Raw.Num() == 1 && Raw[0] != nullptr)
363       Если (FNiagaraPlatformSet* FoundPlatformSet = reinterpret_cast<FNiagaraPlatformSet*>(Raw[0]))
365         Вызывает PlatformSets.Add(FoundPlatformSet)
```

<a id="sym-381135"></a>

## FNiagaraPlatformSetCustomization::InvalidateSiblingConflicts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 388 · function

```
void FNiagaraPlatformSetCustomization::InvalidateSiblingConflicts() const
```

AST · строки 388–412

```
390 Если (!PlatformSetArray.IsValid())
392   Завершает вызов без значения
395 Объявляет — uint32 ArrayCount = 0;
396 Вызывает PlatformSetArray->GetNumElements(ArrayCount)
397 Цикл — for (int32 Idx = 0; Idx < static_cast<int32>(ArrayCount); ++Idx)
399   Если (Idx == PlatformSetArrayIndex)
401     Переходит к следующей итерации — continue;
404   Объявляет — TSharedRef<IPropertyHandle> Sibling = PlatformSetArray->GetElement(Idx);
406   Объявляет — TSharedPtr<IPropertyHandle> SiblingPlatformSet = FindChildPlatformSet(Sibling);
407   Если (SiblingPlatformSet.IsValid())
409     Вызывает SiblingPlatformSet->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-381136"></a>

## FNiagaraPlatformSetCustomization::GetQualityLevelErrorVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 414 · function

```
EVisibility FNiagaraPlatformSetCustomization::GetQualityLevelErrorVisibility(int32 QualityLevel) const
```

AST · строки 414–441

```
417 Если (PlatformSetArrayIndex == INDEX_NONE)
419   Возвращает EVisibility::Collapsed
422 Перебор — for (const FNiagaraPlatformSetConflictInfo& ConflictInfo : CachedConflicts)
424   Если (ConflictInfo.SetAIndex == PlatformSetArrayIndex || ConflictInfo.SetBIndex == PlatformSetArrayIndex)
428     Объявляет — const int32 QLMask = FNiagaraPlatformSet::CreateQualityLevelMask(QualityLevel);
430     Перебор — for (const FNiagaraPlatformSetConflictEntry& Conflict : ConflictInfo.Conflicts)
432       Если ((QLMask & Conflict.QualityLevelMask) != 0)
434         Возвращает EVisibility::Visible
440 Возвращает EVisibility::Collapsed
```

<a id="sym-381137"></a>

## FNiagaraPlatformSetCustomization::GetQualityLevelErrorToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 443 · function

```
FText FNiagaraPlatformSetCustomization::GetQualityLevelErrorToolTip(int32 QualityLevel) const
```

AST · строки 443–484

```
445 Если (PlatformSetArrayIndex == INDEX_NONE)
447   Возвращает FText::GetEmpty()
450 Перебор — for (const FNiagaraPlatformSetConflictInfo& ConflictInfo : CachedConflicts)
452   Объявляет — int32 OtherIndex = INDEX_NONE;
454   Если (ConflictInfo.SetAIndex == PlatformSetArrayIndex)
456     Записывает в OtherIndex значение ConflictInfo.SetBIndex
459   Если (ConflictInfo.SetBIndex == PlatformSetArrayIndex)
461     Записывает в OtherIndex значение ConflictInfo.SetAIndex
464   Если (OtherIndex != INDEX_NONE)
466     Объявляет — const int32 QLMask = FNiagaraPlatformSet::CreateQualityLevelMask(QualityLevel);
468     Перебор — for (const FNiagaraPlatformSetConflictEntry& Conflict : ConflictInfo.Conflicts)
470       Если ((QLMask & Conflict.QualityLevelMask) != 0)
472         Объявляет — FText FormatString = LOCTEXT("QualityLevelConflictToolTip", "This effect quality conflicts with the set at index {Index} in this array.");
474         Объявляет — FFormatNamedArguments Args;
475         Вызывает Args.Add(TEXT("Index"), OtherIndex)
477         Возвращает FText::Format(FormatString, Args)
483 Возвращает FText::GetEmpty()
```

<a id="sym-381138"></a>

## FNiagaraPlatformSetCustomization::GetQualityLevelButtonTextColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 486 · function

```
FSlateColor FNiagaraPlatformSetCustomization::GetQualityLevelButtonTextColor(int32 QualityLevel) const
```

AST · строки 486–491

```
488 Возвращает TargetPlatformSet->IsEffectQualityEnabled(QualityLevel) ? FSlateColor(FLinearColor(0.95f, 0.95f, 0.95f)) : FSlateColor::UseForeground()
```

<a id="sym-381139"></a>

## FNiagaraPlatformSetCustomization::GenerateAdditionalDevicesWidgetForQL

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 493 · function

```
TSharedRef<SWidget> FNiagaraPlatformSetCustomization::GenerateAdditionalDevicesWidgetForQL(int32 QualityLevel)
```

AST · строки 493–597

```
495 Объявляет — TSharedRef<SVerticalBox> Container = SNew(SVerticalBox);
497 Объявляет — auto AddDeviceProfileOverrideWidget = [&](UDeviceProfile* Profile, bool bEnabled) { TSharedPtr<SHorizontalBox> DeviceBox; Container->AddSlot() .AutoHeight() [ SAssignNew(DeviceBox, SHorizontalBox) ]; const FText DeviceNameText = FText::FromName(Profile->GetFName()); DeviceBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3, 0, 3, 0) [ SNew(SBox) .WidthOverride(8) .HeightOverride(8) .ToolTipText(bEnabled ? LOCTEXT("DeviceIncludedToolTip", "This device is included.") : LOCTEXT("DeviceExcludedToolTip", "This device is excluded.")) [ SNew(SImage) .Image(bEnabled ? FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.Include") : FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.Exclude")) .ColorAndOpacity(bEnabled ? FLinearColor(0, 1, 0) : FLinearColor(1, 0, 0)) ] ]; DeviceBox->AddSlot() .HAlign(HAlign_Fill) .Padding(0, 0, 2, 0) [ SNew(STextBlock) .Text(DeviceNameText) .ToolTipText(DeviceNameText) ]; DeviceBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(SBox) .WidthOverride(12) .HeightOverride(12) [ SNew(SImage) .ToolTipText(this, &FNiagaraPlatformSetCustomization::GetDeviceProfileErrorToolTip, Profile, QualityLevel) .Visibility(this, &FNiagaraPlatformSetCustomization::GetDeviceProfileErrorVisibility, Profile, QualityLevel) .Image(FAppStyle::GetBrush("Icons.Error")) ] ]; DeviceBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnClicked(this, &FNiagaraPlatformSetCustomization::RemoveDeviceProfile, Profile, QualityLevel) .ToolTipText(LOCTEXT("RemoveDevice", "Remove this device override.")) [ SNew(SBox) .WidthOverride(8) .HeightOverride(8) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.Remove")) ] ] ]; };
582 Объявляет — TArray<UDeviceProfile*> EnabledProfiles;
583 Объявляет — TArray<UDeviceProfile*> DisabledProfiles;
584 Вызывает TargetPlatformSet->GetOverridenDeviceProfiles(QualityLevel, EnabledProfiles, DisabledProfiles)
586 Перебор — for (UDeviceProfile* Profile : EnabledProfiles)
588   Вызывает AddDeviceProfileOverrideWidget(Profile, true)
591 Перебор — for (UDeviceProfile* Profile : DisabledProfiles)
593   Вызывает AddDeviceProfileOverrideWidget(Profile, false)
596 Возвращает Container
```

<a id="sym-381140"></a>

## FNiagaraPlatformSetCustomization::GenerateAdditionalDevicesWidgetForQL::__anon888243c10402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 498 · function

```
FNiagaraPlatformSetCustomization::GenerateAdditionalDevicesWidgetForQL::__anon888243c10402(UDeviceProfile* Profile, bool bEnabled)
```

Лямбда AST · строки 498–580

```
497 Захват лямбды — [&]
499 Объявляет — TSharedPtr<SHorizontalBox> DeviceBox;
501 Операция — Container->AddSlot() .AutoHeight() [ SAssignNew(DeviceBox, SHorizontalBox) ]
507 Объявляет — const FText DeviceNameText = FText::FromName(Profile->GetFName());
509 Операция — DeviceBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3, 0, 3, 0) [ SNew(SBox) .WidthOverride(8) .HeightOverride(8) .ToolTipText(bEnabled ? LOCTEXT("DeviceIncludedToolTip", "This device is included.") : LOCTEXT("DeviceExcludedToolTip", "This device is excluded.")) [ SNew(SImage) .Image(bEnabled ? FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.Include") : FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.Exclude")) .ColorAndOpacity(bEnabled ? FLinearColor(0, 1, 0) : FLinearColor(1, 0, 0)) ] ]
532 Операция — DeviceBox->AddSlot() .HAlign(HAlign_Fill) .Padding(0, 0, 2, 0) [ SNew(STextBlock) .Text(DeviceNameText) .ToolTipText(DeviceNameText) ]
541 Операция — DeviceBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(SBox) .WidthOverride(12) .HeightOverride(12) [ SNew(SImage) .ToolTipText(this, &FNiagaraPlatformSetCustomization::GetDeviceProfileErrorToolTip, Profile, QualityLevel) .Visibility(this, &FNiagaraPlatformSetCustomization::GetDeviceProfileErrorVisibility, Profile, QualityLevel) .Image(FAppStyle::GetBrush("Icons.Error")) ] ]
558 Операция — DeviceBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnClicked(this, &FNiagaraPlatformSetCustomization::RemoveDeviceProfile, Profile, QualityLevel) .ToolTipText(LOCTEXT("RemoveDevice", "Remove this device override.")) [ SNew(SBox) .WidthOverride(8) .HeightOverride(8) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.Remove")) ] ] ]
```

<a id="sym-381141"></a>

## FNiagaraPlatformSetCustomization::RemoveDeviceProfile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 599 · function

```
FReply FNiagaraPlatformSetCustomization::RemoveDeviceProfile(UDeviceProfile * Profile,int32 QualityLevel)
```

AST · строки 599–608

```
601 Вызывает PropertyHandle->NotifyPreChange()
602 Вызывает TargetPlatformSet->SetDeviceProfileState(Profile, QualityLevel, ENiagaraPlatformSelectionState::Default)
603 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
605 Вызывает InvalidateSiblingConflicts()
607 Возвращает FReply::Handled()
```

<a id="sym-381142"></a>

## FNiagaraPlatformSetCustomization::GetDeviceProfileErrorVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 610 · function

```
EVisibility FNiagaraPlatformSetCustomization::GetDeviceProfileErrorVisibility(UDeviceProfile * Profile,int32 QualityLevel) const
```

AST · строки 610–637

```
613 Если (PlatformSetArrayIndex == INDEX_NONE)
615   Возвращает EVisibility::Collapsed
618 Перебор — for (const FNiagaraPlatformSetConflictInfo& ConflictInfo : CachedConflicts)
620   Если (ConflictInfo.SetAIndex == PlatformSetArrayIndex || ConflictInfo.SetBIndex == PlatformSetArrayIndex)
623     Объявляет — const int32 QLMask = FNiagaraPlatformSet::CreateQualityLevelMask(QualityLevel);
625     Перебор — for (const FNiagaraPlatformSetConflictEntry& Entry : ConflictInfo.Conflicts)
627       Если ((Entry.QualityLevelMask & QLMask) != 0 && Entry.ProfileName == Profile->GetFName())
630         Возвращает EVisibility::Visible
636 Возвращает EVisibility::Collapsed
```

<a id="sym-381143"></a>

## FNiagaraPlatformSetCustomization::GetDeviceProfileErrorToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 639 · function

```
FText FNiagaraPlatformSetCustomization::GetDeviceProfileErrorToolTip(UDeviceProfile * Profile,int32 QualityLevel) const
```

AST · строки 639–676

```
641 Перебор — for (const FNiagaraPlatformSetConflictInfo& ConflictInfo : CachedConflicts)
643   Объявляет — int32 OtherIndex = INDEX_NONE;
645   Если (ConflictInfo.SetAIndex == PlatformSetArrayIndex)
647     Записывает в OtherIndex значение ConflictInfo.SetBIndex
650   Если (ConflictInfo.SetBIndex == PlatformSetArrayIndex)
652     Записывает в OtherIndex значение ConflictInfo.SetAIndex
655   Если (OtherIndex != INDEX_NONE)
657     Объявляет — const int32 QLMask = FNiagaraPlatformSet::CreateQualityLevelMask(QualityLevel);
659     Перебор — for (const FNiagaraPlatformSetConflictEntry& Entry : ConflictInfo.Conflicts)
661       Если ((Entry.QualityLevelMask & QLMask) != 0 && Entry.ProfileName == Profile->GetFName())
664         Объявляет — FText FormatString = LOCTEXT("PlatformOverrideConflictToolTip", "This platform override conflicts with the set at index {Index} in this array.");
666         Объявляет — FFormatNamedArguments Args;
667         Вызывает Args.Add(TEXT("Index"), OtherIndex)
669         Возвращает FText::Format(FormatString, Args)
675 Возвращает FText::GetEmpty()
```

<a id="sym-381144"></a>

## FNiagaraPlatformSetCustomization::ToggleMenuOpenForQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 678 · function

```
FReply FNiagaraPlatformSetCustomization::ToggleMenuOpenForQualityLevel(int32 QualityLevel)
```

AST · строки 678–689

```
680 Вызывает check(QualityLevelMenuAnchors.IsValidIndex(QualityLevel))
682 Вызывает QualityLevelMenuContents[QualityLevel].Reset()
683 Вызывает GenerateDeviceProfileTreeWidget(QualityLevel)
685 Объявляет — TSharedPtr<SMenuAnchor> MenuAnchor = QualityLevelMenuAnchors[QualityLevel];
686 Вызывает MenuAnchor->SetIsOpen(!MenuAnchor->IsOpen())
688 Возвращает FReply::Handled()
```

<a id="sym-381145"></a>

## FNiagaraPlatformSetCustomization::IsTreeActiveForQL

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 692 · function

```
bool FNiagaraPlatformSetCustomization::IsTreeActiveForQL(const TSharedPtr<FNiagaraDeviceProfileViewModel> & Tree,int32 QualityLevelMask) const
```

AST · строки 692–702

```
694 Если (TargetPlatformSet->CanConsiderDeviceProfile(Tree->Profile) == false)
696   Возвращает false
699 Объявляет — int32 AvailableMask = TargetPlatformSet->GetAvailableQualityMaskForDeviceProfile(Tree->Profile);
701 Возвращает (AvailableMask & QualityLevelMask) != 0
```

<a id="sym-381146"></a>

## FNiagaraPlatformSetCustomization::FilterTreeForQL

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 704 · function

```
void FNiagaraPlatformSetCustomization::FilterTreeForQL(const TSharedPtr<FNiagaraDeviceProfileViewModel> & SourceTree,TSharedPtr<FNiagaraDeviceProfileViewModel> & FilteredTree,int32 QualityLevelMask)
```

AST · строки 704–716

```
706 Перебор — for (const TSharedPtr<FNiagaraDeviceProfileViewModel>& SourceChild : SourceTree->Children)
708   Если (IsTreeActiveForQL(SourceChild, QualityLevelMask))
710     Объявляет — TSharedPtr<FNiagaraDeviceProfileViewModel>& FilteredChild = FilteredTree->Children.Add_GetRef(MakeShared<FNiagaraDeviceProfileViewModel>());
711     Записывает в FilteredChild->Profile значение SourceChild->Profile
713     Вызывает FilterTreeForQL(SourceChild, FilteredChild, QualityLevelMask)
```

<a id="sym-381147"></a>

## FNiagaraPlatformSetCustomization::CreateDeviceProfileTree

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 718 · function

```
void FNiagaraPlatformSetCustomization::CreateDeviceProfileTree()
```

AST · строки 718–793

```
721 Объявляет — TArray<TArray<UDeviceProfile*>> DeviceProfilesByHierarchyLevel;
722 Перебор — for (UObject* Profile : UDeviceProfileManager::Get().Profiles)
724   Объявляет — UDeviceProfile* DeviceProfile = CastChecked<UDeviceProfile>(Profile);
726   Объявляет — TFunction<void(int32&, UDeviceProfile*)> FindDepth;
727   Записывает в FindDepth значение [&](int32& Depth, UDeviceProfile* CurrProfile) { if (CurrProfile->Parent) { FindDepth(++Depth, Cast<UDeviceProfile>(CurrProfile->Parent)); } }
735   Объявляет — int32 ProfileDepth = 0;
736   Вызывает FindDepth(ProfileDepth, DeviceProfile)
737   Вызывает DeviceProfilesByHierarchyLevel.SetNum(FMath::Max(ProfileDepth+1, DeviceProfilesByHierarchyLevel.Num()))
738   Вызывает DeviceProfilesByHierarchyLevel[ProfileDepth].Add(DeviceProfile)
741 Вызывает FullDeviceProfileTree.Reset(DeviceProfilesByHierarchyLevel[0].Num())
742 Цикл — for (int32 RootProfileIdx = 0; RootProfileIdx < DeviceProfilesByHierarchyLevel[0].Num(); ++RootProfileIdx)
744   Объявляет — TFunction<void(FNiagaraDeviceProfileViewModel*, int32)> BuildProfileTree;
745   Записывает в BuildProfileTree значение [&](FNiagaraDeviceProfileViewModel* CurrRoot, int32 CurrLevel) { int32 NextLevel = CurrLevel + 1; if (NextLevel < DeviceProfilesByHierarchyLevel.Num()) { for (UDeviceProfile* PossibleChild : DeviceProfilesByHierarchyLevel[NextLevel]) { if (PossibleChild->Parent == CurrRoot->Profile) { TSharedPtr<FNiagaraDeviceProfileViewModel>& NewChild = CurrRoot->Children.Add_GetRef(MakeShared<FNiagaraDeviceProfileViewModel>()); NewChild->Profile = PossibleChild; BuildProfileTree(NewChild.Get(), NextLevel); } } } }
763   Объявляет — TSharedPtr<FNiagaraDeviceProfileViewModel> CurrRoot = MakeShared<FNiagaraDeviceProfileViewModel>();
764   Записывает в CurrRoot->Profile значение DeviceProfilesByHierarchyLevel[0][RootProfileIdx]
765   Вызывает BuildProfileTree(CurrRoot.Get(), 0)
766   Вызывает FullDeviceProfileTree.Add(CurrRoot)
769 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
770 Вызывает check(Settings)
772 Объявляет — int32 NumQualityLevels = Settings->QualityLevels.Num();
773 Вызывает FilteredDeviceProfileTrees.Reset()
774 Вызывает FilteredDeviceProfileTrees.SetNum(NumQualityLevels)
776 Перебор — for (TSharedPtr<FNiagaraDeviceProfileViewModel>& FullDeviceRoot : FullDeviceProfileTree)
778   Цикл — for (int32 QualityLevel = 0; QualityLevel < NumQualityLevels; ++QualityLevel)
780     Объявляет — int32 QualityLevelMask = FNiagaraPlatformSet::CreateQualityLevelMask(QualityLevel);
782     Если (IsTreeActiveForQL(FullDeviceRoot, QualityLevelMask))
784       Объявляет — TArray<TSharedPtr<FNiagaraDeviceProfileViewModel>>& FilteredRoots = FilteredDeviceProfileTrees[QualityLevel];
786       Объявляет — TSharedPtr<FNiagaraDeviceProfileViewModel>& FilteredRoot = FilteredRoots.Add_GetRef(MakeShared<FNiagaraDeviceProfileViewModel>());
787       Записывает в FilteredRoot->Profile значение FullDeviceRoot->Profile
789       Вызывает FilterTreeForQL(FullDeviceRoot, FilteredRoot, QualityLevelMask)
```

<a id="sym-381148"></a>

## FNiagaraPlatformSetCustomization::CreateDeviceProfileTree::__anon888243c10502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 728 · function

```
FNiagaraPlatformSetCustomization::CreateDeviceProfileTree::__anon888243c10502(int32& Depth, UDeviceProfile* CurrProfile)
```

Лямбда AST · строки 728–733

```
727 Захват лямбды — [&]
729 Если (CurrProfile->Parent)
731   Вызывает FindDepth(++Depth, Cast<UDeviceProfile>(CurrProfile->Parent))
```

<a id="sym-381149"></a>

## FNiagaraPlatformSetCustomization::CreateDeviceProfileTree::__anon888243c10602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 746 · function

```
FNiagaraPlatformSetCustomization::CreateDeviceProfileTree::__anon888243c10602(FNiagaraDeviceProfileViewModel* CurrRoot, int32 CurrLevel)
```

Лямбда AST · строки 746–760

```
745 Захват лямбды — [&]
747 Объявляет — int32 NextLevel = CurrLevel + 1;
748 Если (NextLevel < DeviceProfilesByHierarchyLevel.Num())
750   Перебор — for (UDeviceProfile* PossibleChild : DeviceProfilesByHierarchyLevel[NextLevel])
752     Если (PossibleChild->Parent == CurrRoot->Profile)
754       Объявляет — TSharedPtr<FNiagaraDeviceProfileViewModel>& NewChild = CurrRoot->Children.Add_GetRef(MakeShared<FNiagaraDeviceProfileViewModel>());
755       Записывает в NewChild->Profile значение PossibleChild
756       Вызывает BuildProfileTree(NewChild.Get(), NextLevel)
```

<a id="sym-381150"></a>

## FNiagaraPlatformSetCustomization::GenerateDeviceProfileTreeWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 795 · function

```
TSharedRef<SWidget> FNiagaraPlatformSetCustomization::GenerateDeviceProfileTreeWidget(int32 QualityLevel)
```

AST · строки 795–821

```
797 Вызывает FullDeviceProfileTree.Reset()
798 Если (FullDeviceProfileTree.Num() == 0)
800   Вызывает CreateDeviceProfileTree()
803 Вызывает QualityLevelMenuContents[QualityLevel].Reset()
805 Объявляет — TArray<TSharedPtr<FNiagaraDeviceProfileViewModel>>* TreeToUse = &FullDeviceProfileTree;
806 Если (QualityLevel != INDEX_NONE)
808   Вызывает check(QualityLevel < FilteredDeviceProfileTrees.Num())
809   Записывает в TreeToUse значение &FilteredDeviceProfileTrees[QualityLevel]
812 Возвращает SAssignNew(QualityLevelMenuContents[QualityLevel], SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) [ SAssignNew(DeviceProfileTreeWidget, STreeView<TSharedPtr<FNiagaraDeviceProfileViewModel>>) .TreeItemsSource(TreeToUse) .OnGenerateRow(this, &FNiagaraPlatformSetCustomization::OnGenerateDeviceProfileTreeRow, QualityLevel) .OnGetChildren(this, &FNiagaraPlatformSetCustomization::OnGetDeviceProfileTreeChildren, QualityLevel) .SelectionMode(ESelectionMode::None) ]
```

<a id="sym-381151"></a>

## FNiagaraPlatformSetCustomization::OnGenerateDeviceProfileTreeRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 823 · function

```
TSharedRef<ITableRow> FNiagaraPlatformSetCustomization::OnGenerateDeviceProfileTreeRow(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem,const TSharedRef<STableViewBase> & OwnerTable,int32 QualityLevel)
```

AST · строки 823–1033

```
825 Объявляет — TSharedPtr<SHorizontalBox> RowContainer;
826 Вызывает SAssignNew(RowContainer, SHorizontalBox)
828 Объявляет — FNiagaraPlatformSetEnabledStateDetails Details;
829 Объявляет — FNiagaraPlatformSetEnabledState EnabledState = TargetPlatformSet->IsEnabled(InItem->Profile, QualityLevel, false, &Details);
831 Объявляет — FText NameTooltip = FText::Format(LOCTEXT("ProfileQLTooltipFmt", "Effects Quality: {0}"), FNiagaraPlatformSet::GetQualityLevelMaskText(QualityLevel));
833 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
834 Вызывает check(Settings)
836 Объявляет — int32 NumQualityLevels = Settings->QualityLevels.Num();
840 Если (InItem->Profile->Parent == nullptr)
842   Если (const PlatformInfo::FTargetPlatformInfo* Info = PlatformInfo::FindPlatformInfo(*InItem->Profile->DeviceType))
844     Объявляет — const FSlateBrush* DeviceProfileTypeIcon = FAppStyle::GetBrush(Info->GetIconStyleName(EPlatformIconSize::Normal));
845     Если (DeviceProfileTypeIcon != FAppStyle::Get().GetDefaultBrush())
847       Операция — RowContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(4, 0, 0, 0) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .Image(DeviceProfileTypeIcon) ] ]
865 Объявляет — FName TextStyleName("NormalText");
866 Объявляет — FSlateColor TextColor(FSlateColor::UseForeground());
867 Объявляет — ENiagaraPlatformSelectionState CurrentState = TargetPlatformSet->GetDeviceProfileState(InItem->Profile, QualityLevel);
869 Объявляет — FSlateColor ActiveColor = FSlateColor::UseForeground();
870 Объявляет — FSlateColor InactiveColor = FSlateColor::UseSubduedForeground();
871 Объявляет — FSlateColor DisabledColor = FSlateColor(FLinearColor(FVector4(1, 0, 0, 1)));
872 Если (EnabledState.bIsActive)
874   Записывает в TextColor значение ActiveColor
876 Иначе
878   Если (EnabledState.bCanBeActive)
880     Записывает в TextColor значение InactiveColor
882   Иначе
884     Записывает в TextColor значение DisabledColor
888 Объявляет — TSharedPtr<SVerticalBox> TooltipContentsBox = SNew(SVerticalBox);
889 Если (EnabledState.bIsActive)
891   Операция — TooltipContentsBox->AddSlot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .ColorAndOpacity(ActiveColor) .Text(LOCTEXT("DPActiveTooltip", "Active")) ]
899 Иначе
901   Если (EnabledState.bCanBeActive)
903     Операция — TooltipContentsBox->AddSlot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .ColorAndOpacity(InactiveColor) .Text(LOCTEXT("DPInActiveTooltip", "Inactive Due To:")) ]
910     Перебор — for (FText Reason : Details.ReasonsForInActive)
912       Операция — TooltipContentsBox->AddSlot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .ColorAndOpacity(InactiveColor) .Text(Reason) ]
921   Иначе
923     Операция — TooltipContentsBox->AddSlot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .ColorAndOpacity(DisabledColor) .Text(LOCTEXT("DPDisabledTooltip", "Disabled Due To:")) ]
930     Перебор — for (FText Reason : Details.ReasonsForDisabled)
932       Операция — TooltipContentsBox->AddSlot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .ColorAndOpacity(DisabledColor) .Text(Reason) ]
943 Операция — TooltipContentsBox->AddSlot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .ColorAndOpacity(ActiveColor) .Text(LOCTEXT("QLTooltipAvailableListHeader", "Available:")) ]
951 Объявляет — int32 DefaultQL = FNiagaraPlatformSet::QualityLevelFromMask(Details.DefaultQualityMask);
952 Цикл — for (int32 QL = 0; QL < NumQualityLevels; ++QL)
954   Если (Details.AvailableQualityMask & (1<<QL))
956     Если (DefaultQL == QL)
958       Операция — TooltipContentsBox->AddSlot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .ColorAndOpacity(ActiveColor) .Text(FText::Format(LOCTEXT("QLTooltipAvailableListDefaultFmt", "{0} (Default)"), FNiagaraPlatformSet::GetQualityLevelText(QL))) ]
966     Иначе
968       Операция — TooltipContentsBox->AddSlot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .ColorAndOpacity(ActiveColor) .Text(FNiagaraPlatformSet::GetQualityLevelText(QL)) ]
979 Операция — RowContainer->AddSlot() .Padding(4, 2, 0, 2) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &FNiagaraPlatformSetCustomization::OnProfileMenuButtonClicked, InItem, QualityLevel, false) .IsEnabled(this, &FNiagaraPlatformSetCustomization::GetProfileMenuItemEnabled, InItem, QualityLevel) .ForegroundColor(TextColor) .ToolTip( SNew(SToolTip) [ TooltipContentsBox.ToSharedRef() ] ) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .Text(FText::FromString(InItem->Profile->GetName())) ] ]
1002 Операция — RowContainer->AddSlot() .AutoWidth() .Padding(12, 2, 4, 4) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Visibility(this, &FNiagaraPlatformSetCustomization::GetProfileMenuButtonVisibility, InItem, QualityLevel) .OnClicked(this, &FNiagaraPlatformSetCustomization::OnProfileMenuButtonClicked, InItem, QualityLevel, true) .ToolTipText(this, &FNiagaraPlatformSetCustomization::GetProfileMenuButtonToolTip, InItem, QualityLevel) [ SNew(SBox) .WidthOverride(8) .HeightOverride(8) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(this, &FNiagaraPlatformSetCustomization::GetProfileMenuButtonImage, InItem, QualityLevel) ] ] ]
1028 Возвращает SNew(STableRow<TSharedPtr<FNiagaraDeviceProfileViewModel>>, OwnerTable) .Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.PlatformSet.TreeView") [ RowContainer.ToSharedRef() ]
```

<a id="sym-381152"></a>

## GetProfileMenuButtonMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1043 · function

```
EProfileButtonMode GetProfileMenuButtonMode(FNiagaraPlatformSet * PlatformSet,TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel)
```

AST · строки 1043–1070

```
1045 Объявляет — int32 Mask = PlatformSet->GetAvailableQualityMaskForDeviceProfile(Item->Profile);
1046 Объявляет — int32 QLMask = FNiagaraPlatformSet::CreateQualityLevelMask(QualityLevel);
1048 Если ((Mask & QLMask) == 0)
1050   Возвращает EProfileButtonMode::None
1053 Объявляет — ENiagaraPlatformSelectionState CurrentState = PlatformSet->GetDeviceProfileState(Item->Profile, QualityLevel);
1055 Объявляет — bool bQualityEnabled = PlatformSet->IsEffectQualityEnabled(QualityLevel);
1057 Объявляет — bool bIsDefault = CurrentState == ENiagaraPlatformSelectionState::Default;
1059 Если (bIsDefault && bQualityEnabled)
1061   Возвращает EProfileButtonMode::Exclude
1064 Если (bIsDefault && !bQualityEnabled)
1066   Возвращает EProfileButtonMode::Include
1069 Возвращает EProfileButtonMode::Remove
```

<a id="sym-381153"></a>

## FNiagaraPlatformSetCustomization::GetProfileMenuButtonToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1073 · function

```
FText FNiagaraPlatformSetCustomization::GetProfileMenuButtonToolTip(TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel) const
```

AST · строки 1073–1087

```
1075 Объявляет — EProfileButtonMode Mode = GetProfileMenuButtonMode(TargetPlatformSet, Item, QualityLevel);
1076 Выбор ветви — switch(Mode)
1078   Ветка EProfileButtonMode::Include
1079     Возвращает LOCTEXT("IncludePlatform", "Include this platform.")
1080   Ветка EProfileButtonMode::Exclude
1081     Возвращает LOCTEXT("ExcludePlatform", "Exclude this platform.")
1082   Ветка EProfileButtonMode::Remove
1083     Возвращает LOCTEXT("RemovePlatform", "Remove this platform override.")
1086 Возвращает FText::GetEmpty()
```

<a id="sym-381154"></a>

## FNiagaraPlatformSetCustomization::GetProfileMenuButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1089 · function

```
EVisibility FNiagaraPlatformSetCustomization::GetProfileMenuButtonVisibility(TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel) const
```

AST · строки 1089–1098

```
1091 Объявляет — EProfileButtonMode Mode = GetProfileMenuButtonMode(TargetPlatformSet, Item, QualityLevel);
1092 Если (Mode == EProfileButtonMode::None)
1094   Возвращает EVisibility::Collapsed
1097 Возвращает EVisibility::Visible
```

<a id="sym-381155"></a>

## FNiagaraPlatformSetCustomization::GetProfileMenuItemEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1100 · function

```
bool FNiagaraPlatformSetCustomization::GetProfileMenuItemEnabled(TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel) const
```

AST · строки 1100–1109

```
1102 Объявляет — EProfileButtonMode Mode = GetProfileMenuButtonMode(TargetPlatformSet, Item, QualityLevel);
1103 Если (Mode == EProfileButtonMode::None)
1105   Возвращает false
1108 Возвращает true
```

<a id="sym-381156"></a>

## FNiagaraPlatformSetCustomization::GetProfileMenuButtonImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1111 · function

```
const FSlateBrush * FNiagaraPlatformSetCustomization::GetProfileMenuButtonImage(TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel) const
```

AST · строки 1111–1125

```
1113 Объявляет — EProfileButtonMode Mode = GetProfileMenuButtonMode(TargetPlatformSet, Item, QualityLevel);
1114 Выбор ветви — switch(Mode)
1116   Ветка EProfileButtonMode::Include
1117     Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.Include")
1118   Ветка EProfileButtonMode::Exclude
1119     Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.Exclude")
1120   Ветка EProfileButtonMode::Remove
1121     Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.Remove")
1124 Возвращает FAppStyle::GetBrush("NoBrush")
```

<a id="sym-381157"></a>

## FNiagaraPlatformSetCustomization::OnProfileMenuButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1127 · function

```
FReply FNiagaraPlatformSetCustomization::OnProfileMenuButtonClicked(TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel,bool bReopenMenu)
```

AST · строки 1127–1161

```
1129 Объявляет — ENiagaraPlatformSelectionState TargetState;
1131 Объявляет — EProfileButtonMode Mode = GetProfileMenuButtonMode(TargetPlatformSet, Item, QualityLevel);
1132 Выбор ветви — switch(Mode)
1134   Ветка EProfileButtonMode::Include
1135     Записывает в TargetState значение ENiagaraPlatformSelectionState::Enabled
1136     Выходит из ближайшего цикла или switch — break;
1137   Ветка EProfileButtonMode::Exclude
1138     Записывает в TargetState значение ENiagaraPlatformSelectionState::Disabled
1139     Выходит из ближайшего цикла или switch — break;
1140   Ветка EProfileButtonMode::Remove
1141     Записывает в TargetState значение ENiagaraPlatformSelectionState::Default
1142     Выходит из ближайшего цикла или switch — break;
1143   Ветка default
1144     Возвращает FReply::Handled()
1147 Вызывает PropertyHandle->NotifyPreChange()
1148 Вызывает TargetPlatformSet->SetDeviceProfileState(Item->Profile, QualityLevel, TargetState)
1149 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
1151 Вызывает InvalidateSiblingConflicts()
1153 Если (!bReopenMenu)
1155   Вызывает QualityLevelMenuAnchors[QualityLevel]->SetIsOpen(false)
1158 Вызывает DeviceProfileTreeWidget->RequestTreeRefresh()
1160 Возвращает FReply::Handled()
```

<a id="sym-381158"></a>

## FNiagaraPlatformSetCustomization::OnGetDeviceProfileTreeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1163 · function

```
void FNiagaraPlatformSetCustomization::OnGetDeviceProfileTreeChildren(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem,TArray<TSharedPtr<FNiagaraDeviceProfileViewModel>> & OutChildren,int32 QualityLevel)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1163–1168

```
1166 Записывает в OutChildren значение InItem->Children
```

<a id="sym-381159"></a>

## FNiagaraPlatformSetCustomization::IsQLChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1170 · function

```
ECheckBoxState FNiagaraPlatformSetCustomization::IsQLChecked(int32 QualityLevel) const
```

AST · строки 1170–1177

```
1172 Если (TargetPlatformSet)
1174   Возвращает TargetPlatformSet->IsEffectQualityEnabled(QualityLevel) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1176 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-381160"></a>

## FNiagaraPlatformSetCustomization::QLCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1179 · function

```
void FNiagaraPlatformSetCustomization::QLCheckStateChanged(ECheckBoxState CheckState,int32 QualityLevel)
```

AST · строки 1179–1186

```
1181 Вызывает PropertyHandle->NotifyPreChange()
1182 Вызывает TargetPlatformSet->SetEnabledForEffectQuality(QualityLevel, CheckState == ECheckBoxState::Checked)
1183 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
1185 Вызывает InvalidateSiblingConflicts()
```

<a id="sym-381161"></a>

## FNiagaraPlatformSetCustomization::OnPropertyValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1188 · function

```
void FNiagaraPlatformSetCustomization::OnPropertyValueChanged()
```

AST · строки 1188–1193

```
1190 Вызывает UpdateCachedConflicts()
1191 Вызывает GenerateQualityLevelSelectionWidgets()
1192 Вызывает TargetPlatformSet->OnChanged()
```

<a id="sym-381162"></a>

## SNiagaraConsoleInputBox::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1205 · function

```
SNiagaraConsoleInputBox::DECLARE_DELEGATE_RetVal(FName,FGetCurrentCVar)
```

Границы Ctags · строки 1205–1210

```
1210 Пустое тело функции.
```

<a id="sym-381163"></a>

## SNiagaraConsoleInputBox::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1213 · prototype

```
SNiagaraConsoleInputBox::SLATE_ARGUMENT(EMenuPlacement,SuggestionListPlacement)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Where to place the suggestion list
```

<a id="sym-381164"></a>

## SNiagaraConsoleInputBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1232 · prototype

```
void SNiagaraConsoleInputBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0382.md#sym-381188)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs	Declaration used by the SNew() macro to construct this widget
```

<a id="sym-381165"></a>

## SNiagaraConsoleInputBox::GetEditableTextBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1235 · function

```
TSharedRef<SMultiLineEditableTextBox> SNiagaraConsoleInputBox::GetEditableTextBox()
```

Возвращает результат InputText.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1235–1238

```
1237 Возвращает InputText.ToSharedRef()
```

<a id="sym-381166"></a>

## SNiagaraConsoleInputBox::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1241 · prototype

```
void SNiagaraConsoleInputBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0382.md#sym-381190)

Комментарий исходника

```
SWidget interface
```

<a id="sym-381167"></a>

## SNiagaraConsoleInputBox::SupportsKeyboardFocus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1245 · function

```
bool SNiagaraConsoleInputBox::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1245–1245

```
1245 Возвращает true
```

<a id="sym-381168"></a>

## SNiagaraConsoleInputBox::OnPreviewKeyDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1248 · prototype

```
FReply SNiagaraConsoleInputBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0382.md#sym-381200)

Комментарий исходника

```
e.g. Tab or Key_Up
```

<a id="sym-381169"></a>

## SNiagaraConsoleInputBox::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1251 · prototype

```
FText SNiagaraConsoleInputBox::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381198)

Комментарий исходника

```
Handles entering in a command
```

<a id="sym-381170"></a>

## SNiagaraConsoleInputBox::OnTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1254 · prototype

```
void SNiagaraConsoleInputBox::OnTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0382.md#sym-381199)

Комментарий исходника

```
Handles entering in a command
```

<a id="sym-381171"></a>

## SNiagaraConsoleInputBox::OnTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1256 · prototype

```
void SNiagaraConsoleInputBox::OnTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0382.md#sym-381195)

<a id="sym-381172"></a>

## SNiagaraConsoleInputBox::GetSelectionListMaxWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1259 · prototype

```
FOptionalSize SNiagaraConsoleInputBox::GetSelectionListMaxWidth() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381193)

Комментарий исходника

```
Get the maximum width of the selection list
```

<a id="sym-381173"></a>

## SNiagaraConsoleInputBox::MakeSuggestionListItemWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1262 · prototype

```
TSharedRef<ITableRow> SNiagaraConsoleInputBox::MakeSuggestionListItemWidget(TSharedPtr<FString> Message,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0382.md#sym-381194)

Комментарий исходника

```
Makes the widget for the suggestions messages in the list view
```

<a id="sym-381174"></a>

## SNiagaraConsoleInputBox::SuggestionSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1264 · prototype

```
void SNiagaraConsoleInputBox::SuggestionSelectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0382.md#sym-381191)

<a id="sym-381175"></a>

## SNiagaraConsoleInputBox::SetSuggestions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1266 · prototype

```
void SNiagaraConsoleInputBox::SetSuggestions(TArray<FString> & Elements,FText Highlight)
```

[Разбор связанной реализации](symbols-0382.md#sym-381201)

<a id="sym-381176"></a>

## SNiagaraConsoleInputBox::MarkActiveSuggestion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1268 · prototype

```
void SNiagaraConsoleInputBox::MarkActiveSuggestion()
```

[Разбор связанной реализации](symbols-0382.md#sym-381202)

<a id="sym-381177"></a>

## SNiagaraConsoleInputBox::ClearSuggestions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1270 · prototype

```
void SNiagaraConsoleInputBox::ClearSuggestions()
```

[Разбор связанной реализации](symbols-0382.md#sym-381203)

<a id="sym-381178"></a>

## SNiagaraConsoleInputBox::GetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1272 · prototype

```
FText SNiagaraConsoleInputBox::GetText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381204)

<a id="sym-381179"></a>

## SNiagaraConsoleInputBox::OnKeyDownHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1274 · prototype

```
FReply SNiagaraConsoleInputBox::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0382.md#sym-381205)

<a id="sym-381180"></a>

## SNiagaraConsoleInputBox::OnKeyCharHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1276 · prototype

```
FReply SNiagaraConsoleInputBox::OnKeyCharHandler(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-0382.md#sym-381206)

<a id="sym-381181"></a>

## SNiagaraConsoleInputBox::FSuggestions::FSuggestions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1282 · function

```
SNiagaraConsoleInputBox::FSuggestions::FSuggestions()
```

AST · строки 1282–1285

```
1283 Инициализирует — : SelectedSuggestion(INDEX_NONE)
1284 Пустое тело функции.
```

<a id="sym-381182"></a>

## SNiagaraConsoleInputBox::FSuggestions::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1287 · function

```
void SNiagaraConsoleInputBox::FSuggestions::Reset()
```

AST · строки 1287–1292

```
1289 Записывает в SelectedSuggestion значение INDEX_NONE
1290 Вызывает SuggestionsList.Reset()
1291 Записывает в SuggestionsHighlight значение FText::GetEmpty()
```

<a id="sym-381183"></a>

## SNiagaraConsoleInputBox::FSuggestions::HasSuggestions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1294 · function

```
bool SNiagaraConsoleInputBox::FSuggestions::HasSuggestions() const
```

AST · строки 1294–1297

```
1296 Возвращает SuggestionsList.Num() > 0
```

<a id="sym-381184"></a>

## SNiagaraConsoleInputBox::FSuggestions::HasSelectedSuggestion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1299 · function

```
bool SNiagaraConsoleInputBox::FSuggestions::HasSelectedSuggestion() const
```

Возвращает результат SuggestionsList.IsValidIndex с аргументами SelectedSuggestion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1299–1302

```
1301 Возвращает SuggestionsList.IsValidIndex(SelectedSuggestion)
```

<a id="sym-381185"></a>

## SNiagaraConsoleInputBox::FSuggestions::StepSelectedSuggestion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1304 · function

```
void SNiagaraConsoleInputBox::FSuggestions::StepSelectedSuggestion(const int32 Step)
```

AST · строки 1304–1315

```
1306 Обновляет SelectedSuggestion операцией += с Step
1307 Если (SelectedSuggestion < 0)
1309   Записывает в SelectedSuggestion значение SuggestionsList.Num() - 1
1311 Иначе
1311   Если (SelectedSuggestion >= SuggestionsList.Num())
1313     Записывает в SelectedSuggestion значение 0
```

<a id="sym-381186"></a>

## SNiagaraConsoleInputBox::FSuggestions::GetSelectedSuggestion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1317 · function

```
TSharedPtr<FString> SNiagaraConsoleInputBox::FSuggestions::GetSelectedSuggestion() const
```

AST · строки 1317–1320

```
1319 Возвращает SuggestionsList.IsValidIndex(SelectedSuggestion) ? SuggestionsList[SelectedSuggestion] : nullptr
```

<a id="sym-381187"></a>

## SNiagaraConsoleInputBox::SNiagaraConsoleInputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1365 · function

```
SNiagaraConsoleInputBox::SNiagaraConsoleInputBox()
```

AST · строки 1365–1370

```
1366 Инициализирует — : bIgnoreUIUpdate(false) , bHasTicked(false) , bConsumeTab(false)
1369 Пустое тело функции.
```

<a id="sym-381188"></a>

## SNiagaraConsoleInputBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1372 · function

```
void SNiagaraConsoleInputBox::Construct(const FArguments & InArgs)
```

AST · строки 1372–1425

```
1374 Записывает в GetCurrentCVar значение InArgs._GetCurrentCVar
1375 Записывает в OnTextCommittedEvent значение InArgs._OnTextCommittedEvent
1376 Записывает в OnCloseConsole значение InArgs._OnCloseConsole
1378 Записывает в WorkingText значение FText::FromName(GetCurrentCVar.Execute())
1380 Объявляет — EPopupMethod PopupMethod = GIsEditor ? EPopupMethod::CreateNewWindow : EPopupMethod::UseCurrentWindow;
1381 Операция — ChildSlot [ SAssignNew(SuggestionBox, SMenuAnchor) .Method(PopupMethod) .Placement(InArgs._SuggestionListPlacement) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(InputText, SMultiLineEditableTextBox) .ToolTipText_Raw(this, &SNiagaraConsoleInputBox::GetTooltipText) .AllowMultiLine(false) .ClearTextSelectionOnFocusLoss(true) .SelectAllTextWhenFocused(true) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SNiagaraConsoleInputBox::GetText))) .OnTextCommitted(this, &SNiagaraConsoleInputBox::OnTextCommitted) .OnTextChanged(this, &SNiagaraConsoleInputBox::OnTextChanged) .OnKeyCharHandler(this, &SNiagaraConsoleInputBox::OnKeyCharHandler) .OnKeyDownHandler(this, &SNiagaraConsoleInputBox::OnKeyDownHandler) .OnIsTypedCharValid(FOnIsTypedCharValid::CreateLambda([](const TCHAR InCh) { return true; })) // allow tabs to be typed into the field .ClearKeyboardFocusOnCommit(true) .ModiferKeyForNewLine(EModifierKey::Shift) ] ] .MenuContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(FMargin(2)) [ SNew(SBox) .HeightOverride(250) // avoids flickering, ideally this would be adaptive to the content without flickering .MinDesiredWidth(300) .MaxDesiredWidth(this, &SNiagaraConsoleInputBox::GetSelectionListMaxWidth) [ SAssignNew(SuggestionListView, SListView< TSharedPtr<FString> >) .ListItemsSource(&Suggestions.SuggestionsList) .SelectionMode(ESelectionMode::Single) // Ideally the mouse over would not highlight while keyboard controls the UI .OnGenerateRow(this, &SNiagaraConsoleInputBox::MakeSuggestionListItemWidget) .OnSelectionChanged(this, &SNiagaraConsoleInputBox::SuggestionSelectionChanged) ] ] ) ]
```

<a id="sym-381189"></a>

## SNiagaraConsoleInputBox::Construct::__anon888243c10702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1400 · function

```
SNiagaraConsoleInputBox::Construct::__anon888243c10702(const TCHAR InCh)
```

Лямбда AST · строки 1400–1400

```
1400 Захват лямбды — []
1400 Возвращает true
```

<a id="sym-381190"></a>

## SNiagaraConsoleInputBox::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1427 · function

```
void SNiagaraConsoleInputBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1427–1439

```
1429 Записывает в bHasTicked значение true
1431 Если (!GIntraFrameDebuggingGameThread && !IsEnabled())
1433   Вызывает SetEnabled(true)
1435 Иначе
1435   Если (GIntraFrameDebuggingGameThread && IsEnabled())
1437     Вызывает SetEnabled(false)
```

<a id="sym-381191"></a>

## SNiagaraConsoleInputBox::SuggestionSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1442 · function

```
void SNiagaraConsoleInputBox::SuggestionSelectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 1442–1475

```
1444 Если (bIgnoreUIUpdate)
1446   Завершает вызов без значения
1449 Если (NewValue.IsValid() == false)
1451   Вызывает SuggestionBox->SetIsOpen(false)
1452   Завершает вызов без значения
1455 Записывает в Suggestions.SelectedSuggestion значение Suggestions.SuggestionsList.IndexOfByPredicate([&NewValue](const TSharedPtr<FString>& InSuggestion) { return InSuggestion == NewValue; })
1460 Вызывает MarkActiveSuggestion()
1464 Если (SelectInfo == ESelectInfo::OnMouseClick)
1466   Объявляет — FString CommitString = *NewValue;
1467   Вызывает OnTextCommitted(FText::FromString(CommitString), ETextCommit::Default)
1468   Вызывает SuggestionBox->SetIsOpen(false)
```

<a id="sym-381192"></a>

## SNiagaraConsoleInputBox::SuggestionSelectionChanged::__anon888243c10802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1456 · function

```
SNiagaraConsoleInputBox::SuggestionSelectionChanged::__anon888243c10802(const TSharedPtr<FString>& InSuggestion)
```

Лямбда AST · строки 1456–1458

```
1455 Захват лямбды — [&NewValue]
1457 Возвращает InSuggestion == NewValue
```

<a id="sym-381193"></a>

## SNiagaraConsoleInputBox::GetSelectionListMaxWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1477 · function

```
FOptionalSize SNiagaraConsoleInputBox::GetSelectionListMaxWidth() const
```

AST · строки 1477–1483

```
1480 Объявляет — const FSlateRect WidgetRect(GetCachedGeometry().GetAbsolutePosition(), GetCachedGeometry().GetAbsolutePosition() + GetCachedGeometry().GetAbsoluteSize());
1481 Объявляет — const FSlateRect WidgetWorkArea = FSlateApplication::Get().GetWorkArea(WidgetRect);
1482 Возвращает FMath::Max(300.0f, WidgetWorkArea.GetSize().X - 12.0f)
```

<a id="sym-381194"></a>

## SNiagaraConsoleInputBox::MakeSuggestionListItemWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1485 · function

```
TSharedRef<ITableRow> SNiagaraConsoleInputBox::MakeSuggestionListItemWidget(TSharedPtr<FString> Text,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1485–1505

```
1487 Вызывает check(Text.IsValid())
1489 Объявляет — FString SanitizedText = *Text;
1490 Вызывает SanitizedText.ReplaceInline(TEXT("\r\n"), TEXT("\n"), ESearchCase::CaseSensitive)
1491 Вызывает SanitizedText.ReplaceInline(TEXT("\r"), TEXT(" "), ESearchCase::CaseSensitive)
1492 Вызывает SanitizedText.ReplaceInline(TEXT("\n"), TEXT(" "), ESearchCase::CaseSensitive)
1494 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*SanitizedText);
1496 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) [ SNew(STextBlock) .Text(FText::FromString(SanitizedText)) .ToolTipText(CVar ? FText::FromString(CVar->GetHelp()) : FText::GetEmpty()) .TextStyle(FAppStyle::Get(), "Log.Normal") .HighlightText(Suggestions.SuggestionsHighlight) ]
```

<a id="sym-381195"></a>

## SNiagaraConsoleInputBox::OnTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1507 · function

```
void SNiagaraConsoleInputBox::OnTextChanged(const FText & InText)
```

AST · строки 1507–1568

```
1509 Если (bIgnoreUIUpdate)
1511   Завершает вызов без значения
1514 Записывает в WorkingText значение InText
1516 Объявляет — const FString& InputTextStr = InputText->GetText().ToString();
1517 Если (!InputTextStr.IsEmpty())
1519   Объявляет — TArray<FString> AutoCompleteList;
1521   Объявляет — auto OnConsoleVariable = [&AutoCompleteList](const TCHAR* Name, IConsoleObject* CVar) { if (!CVar->IsEnabled()) { return; } //Don't include commands or types that are not supported bool bSupported = CVar->IsVariableBool() || CVar->IsVariableInt() || CVar->IsVariableFloat(); if (!bSupported) { return; } AutoCompleteList.Add(Name); };
1538   Вызывает IConsoleManager::Get().ForEachConsoleObjectThatContains(FConsoleObjectVisitor::CreateLambda(OnConsoleVariable), *InputTextStr)
1540   Вызывает AutoCompleteList.Sort([InputTextStr](const FString& A, const FString& B) { if (A.StartsWith(InputTextStr)) { if (!B.StartsWith(InputTextStr)) { return true; } } else { if (B.StartsWith(InputTextStr)) { return false; } } return A < B; })
1562   Вызывает SetSuggestions(AutoCompleteList, FText::FromString(InputTextStr))
1564 Иначе
1566   Вызывает ClearSuggestions()
```

<a id="sym-381196"></a>

## SNiagaraConsoleInputBox::OnTextChanged::__anon888243c10902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1522 · function

```
SNiagaraConsoleInputBox::OnTextChanged::__anon888243c10902(const TCHAR* Name, IConsoleObject* CVar)
```

Лямбда AST · строки 1522–1536

```
1521 Захват лямбды — [&AutoCompleteList]
1523 Если (!CVar->IsEnabled())
1525   Завершает вызов без значения
1529 Объявляет — bool bSupported = CVar->IsVariableBool() || CVar->IsVariableInt() || CVar->IsVariableFloat();
1530 Если (!bSupported)
1532   Завершает вызов без значения
1535 Вызывает AutoCompleteList.Add(Name)
```

<a id="sym-381197"></a>

## SNiagaraConsoleInputBox::OnTextChanged::__anon888243c10a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1541 · function

```
SNiagaraConsoleInputBox::OnTextChanged::__anon888243c10a02(const FString& A, const FString& B)
```

Лямбда AST · строки 1541–1559

```
1540 Захват лямбды — [InputTextStr]
1542 Если (A.StartsWith(InputTextStr))
1544   Если (!B.StartsWith(InputTextStr))
1546     Возвращает true
1549 Иначе
1551   Если (B.StartsWith(InputTextStr))
1553     Возвращает false
1557 Возвращает A < B
```

<a id="sym-381198"></a>

## SNiagaraConsoleInputBox::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1570 · function

```
FText SNiagaraConsoleInputBox::GetTooltipText() const
```

AST · строки 1570–1577

```
1572 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*WorkingText.ToString()))
1574   Возвращает FText::FromString(CVar->GetHelp())
1576 Возвращает FText::GetEmpty()
```

<a id="sym-381199"></a>

## SNiagaraConsoleInputBox::OnTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1579 · function

```
void SNiagaraConsoleInputBox::OnTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 1579–1585

```
1581 Записывает в WorkingText значение InText
1582 Вызывает IConsoleManager::Get().AddConsoleHistoryEntry(NiagaraCVarHistoryKey, *InText.ToString())
1583 Вызывает OnTextCommittedEvent.ExecuteIfBound(InText)
1584 Вызывает SuggestionBox->SetIsOpen(false)
```

<a id="sym-381200"></a>

## SNiagaraConsoleInputBox::OnPreviewKeyDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1587 · function

```
FReply SNiagaraConsoleInputBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 1587–1666

```
1589 Если (SuggestionBox->IsOpen())
1591   Если (KeyEvent.GetKey() == EKeys::Up || KeyEvent.GetKey() == EKeys::Down)
1593     Вызывает Suggestions.StepSelectedSuggestion(KeyEvent.GetKey() == EKeys::Up ? -1 : +1)
1594     Вызывает MarkActiveSuggestion()
1596     Возвращает FReply::Handled()
1598   Иначе
1598     Если (KeyEvent.GetKey() == EKeys::Tab)
1600       Если (Suggestions.HasSuggestions())
1602         Если (Suggestions.HasSelectedSuggestion())
1604           Вызывает Suggestions.StepSelectedSuggestion(KeyEvent.IsShiftDown() ? -1 : +1)
1606         Иначе
1608           Записывает в Suggestions.SelectedSuggestion значение 0
1610         Вызывает MarkActiveSuggestion()
1613       Записывает в bConsumeTab значение true
1614       Возвращает FReply::Handled()
1616     Иначе
1616       Если (KeyEvent.GetKey() == EKeys::Escape)
1618         Вызывает SuggestionBox->SetIsOpen(false)
1619         Возвращает FReply::Handled()
1622 Иначе
1624   Если (KeyEvent.GetKey() == EKeys::Up)
1627     Объявляет — const bool bIsMultiLine = false;
1628     Объявляет — const bool bShowHistory = InputText->GetText().IsEmpty() || KeyEvent.IsControlDown();
1629     Если (bShowHistory)
1631       Объявляет — TArray<FString> History;
1633       Вызывает IConsoleManager::Get().GetConsoleHistory(NiagaraCVarHistoryKey, History)
1635       Вызывает SetSuggestions(History, FText::GetEmpty())
1637       Если (Suggestions.HasSuggestions())
1639         Вызывает Suggestions.StepSelectedSuggestion(-1)
1640         Вызывает MarkActiveSuggestion()
1642       Возвращает FReply::Handled()
1645   Иначе
1645     Если (KeyEvent.GetKey() == EKeys::Escape)
1647       Если (InputText->GetText().IsEmpty())
1649         Вызывает OnCloseConsole.ExecuteIfBound()
1651       Иначе
1654         Записывает в bIgnoreUIUpdate значение true
1655         Вызывает InputText->SetText(FText::GetEmpty())
1656         Записывает в bIgnoreUIUpdate значение false
1658         Вызывает ClearSuggestions()
1661       Возвращает FReply::Handled()
1665 Возвращает FReply::Unhandled()
```

<a id="sym-381201"></a>

## SNiagaraConsoleInputBox::SetSuggestions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1668 · function

```
void SNiagaraConsoleInputBox::SetSuggestions(TArray<FString> & Elements,FText Highlight)
```

AST · строки 1668–1707

```
1670 Объявляет — FString SelectionText;
1671 Если (Suggestions.HasSelectedSuggestion())
1673   Записывает в SelectionText значение *Suggestions.GetSelectedSuggestion()
1676 Вызывает Suggestions.Reset()
1677 Записывает в Suggestions.SuggestionsHighlight значение Highlight
1679 Цикл — for (int32 i = 0; i < Elements.Num(); ++i)
1681   Вызывает Suggestions.SuggestionsList.Add(MakeShared<FString>(Elements[i]))
1683   Если (Elements[i] == SelectionText)
1685     Записывает в Suggestions.SelectedSuggestion значение i
1688 Вызывает SuggestionListView->RequestListRefresh()
1690 Если (Suggestions.HasSuggestions())
1693   Вызывает SuggestionBox->SetIsOpen(true, false)
1694   Если (Suggestions.HasSelectedSuggestion())
1696     Вызывает SuggestionListView->RequestScrollIntoView(Suggestions.GetSelectedSuggestion())
1698   Иначе
1700     Вызывает SuggestionListView->ScrollToTop()
1703 Иначе
1705   Вызывает SuggestionBox->SetIsOpen(false)
```

<a id="sym-381202"></a>

## SNiagaraConsoleInputBox::MarkActiveSuggestion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1709 · function

```
void SNiagaraConsoleInputBox::MarkActiveSuggestion()
```

AST · строки 1709–1726

```
1711 Записывает в bIgnoreUIUpdate значение true
1712 Если (Suggestions.HasSelectedSuggestion())
1714   Объявляет — TSharedPtr<FString> SelectedSuggestion = Suggestions.GetSelectedSuggestion();
1716   Вызывает SuggestionListView->SetSelection(SelectedSuggestion)
1717   Вызывает SuggestionListView->RequestScrollIntoView(SelectedSuggestion)
1719   Вызывает InputText->SetText(FText::FromString(*SelectedSuggestion))
1721 Иначе
1723   Вызывает SuggestionListView->ClearSelection()
1725 Записывает в bIgnoreUIUpdate значение false
```

<a id="sym-381203"></a>

## SNiagaraConsoleInputBox::ClearSuggestions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1728 · function

```
void SNiagaraConsoleInputBox::ClearSuggestions()
```

AST · строки 1728–1732

```
1730 Вызывает SuggestionBox->SetIsOpen(false)
1731 Вызывает Suggestions.Reset()
```

<a id="sym-381204"></a>

## SNiagaraConsoleInputBox::GetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1734 · function

```
FText SNiagaraConsoleInputBox::GetText() const
```

AST · строки 1734–1737

```
1736 Возвращает WorkingText
```

<a id="sym-381205"></a>

## SNiagaraConsoleInputBox::OnKeyDownHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1739 · function

```
FReply SNiagaraConsoleInputBox::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1739–1742

```
1741 Возвращает FReply::Unhandled()
```

<a id="sym-381206"></a>

## SNiagaraConsoleInputBox::OnKeyCharHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1744 · function

```
FReply SNiagaraConsoleInputBox::OnKeyCharHandler(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 1744–1760

```
1747 Если (!bHasTicked)
1749   Возвращает FReply::Handled()
1753 Если (InCharacterEvent.GetCharacter() == '\t' && bConsumeTab)
1755   Записывает в bConsumeTab значение false
1756   Возвращает FReply::Handled()
1759 Возвращает FReply::Unhandled()
```

<a id="sym-381207"></a>

## FNiagaraPlatformSetCVarConditionCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1767 · function

```
void FNiagaraPlatformSetCVarConditionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1767–1771

```
1769 Записывает в HeaderRow.NameContent().Widget значение StructPropertyHandle->CreatePropertyNameWidget()
1770 Записывает в HeaderRow.ValueContent().Widget значение StructPropertyHandle->CreatePropertyValueWidget()
```

<a id="sym-381208"></a>

## FNiagaraPlatformSetCVarConditionCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1773 · function

```
void FNiagaraPlatformSetCVarConditionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1773–1810

```
1775 Записывает в PropertyHandle значение StructPropertyHandle
1778 Записывает в CVarNameHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraPlatformSetCVarCondition, CVarName))
1780 Операция — ChildBuilder.AddProperty(CVarNameHandle.ToSharedRef()).CustomWidget() [ SNew(SNiagaraConsoleInputBox) .GetCurrentCVar(this, &FNiagaraPlatformSetCVarConditionCustomization::GetCurrentCVar) .OnTextCommittedEvent(this, &FNiagaraPlatformSetCVarConditionCustomization::OnTextCommitted) // Always place suggestions above the input line for the output log widget .SuggestionListPlacement(MenuPlacement_AboveAnchor) ]
1789 Записывает в BoolValueHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraPlatformSetCVarCondition, Value))
1791 Объявляет — TAttribute<EVisibility> BoolVisAttr = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FNiagaraPlatformSetCVarConditionCustomization::BoolPropertyVisibility));
1792 Вызывает ChildBuilder.AddProperty(BoolValueHandle.ToSharedRef()).Visibility(BoolVisAttr)
1794 Объявляет — TAttribute<EVisibility> IntVisAttr = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FNiagaraPlatformSetCVarConditionCustomization::IntPropertyVisibility));
1795 Записывает в MinIntHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraPlatformSetCVarCondition, MinInt))
1796 Вызывает ChildBuilder.AddProperty(MinIntHandle.ToSharedRef()).Visibility(IntVisAttr)
1797 Записывает в MaxIntHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraPlatformSetCVarCondition, MaxInt))
1798 Вызывает ChildBuilder.AddProperty(MaxIntHandle.ToSharedRef()).Visibility(IntVisAttr)
1800 Объявляет — TAttribute<EVisibility> FloatVisAttr = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FNiagaraPlatformSetCVarConditionCustomization::FloatPropertyVisibility));
1801 Записывает в MinFloatHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraPlatformSetCVarCondition, MinFloat))
1802 Вызывает ChildBuilder.AddProperty(MinFloatHandle.ToSharedRef()).Visibility(FloatVisAttr)
1803 Записывает в MaxFloatHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraPlatformSetCVarCondition, MaxFloat))
1804 Вызывает ChildBuilder.AddProperty(MaxFloatHandle.ToSharedRef()).Visibility(FloatVisAttr)
1806 Объявляет — TSharedPtr<IPropertyHandle> PassHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraPlatformSetCVarCondition, PassResponse));
1807 Вызывает ChildBuilder.AddProperty(PassHandle.ToSharedRef())
1808 Объявляет — TSharedPtr<IPropertyHandle> FailHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraPlatformSetCVarCondition, FailResponse));
1809 Вызывает ChildBuilder.AddProperty(FailHandle.ToSharedRef())
```

<a id="sym-381209"></a>

## FNiagaraPlatformSetCVarConditionCustomization::BoolPropertyVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1812 · function

```
EVisibility FNiagaraPlatformSetCVarConditionCustomization::BoolPropertyVisibility() const
```

AST · строки 1812–1822

```
1814 Если (FNiagaraPlatformSetCVarCondition* TargetCondition = GetTargetCondition())
1816   Если (IConsoleVariable* CVar = TargetCondition->GetCVar())
1818     Возвращает CVar->IsVariableBool() ? EVisibility::Visible : EVisibility::Hidden
1821 Возвращает EVisibility::Hidden
```

<a id="sym-381210"></a>

## FNiagaraPlatformSetCVarConditionCustomization::IntPropertyVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1824 · function

```
EVisibility FNiagaraPlatformSetCVarConditionCustomization::IntPropertyVisibility() const
```

AST · строки 1824–1834

```
1826 Если (FNiagaraPlatformSetCVarCondition* TargetCondition = GetTargetCondition())
1828   Если (IConsoleVariable* CVar = TargetCondition->GetCVar())
1830     Возвращает CVar->IsVariableInt() ? EVisibility::Visible : EVisibility::Hidden
1833 Возвращает EVisibility::Hidden
```

<a id="sym-381211"></a>

## FNiagaraPlatformSetCVarConditionCustomization::FloatPropertyVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1836 · function

```
EVisibility FNiagaraPlatformSetCVarConditionCustomization::FloatPropertyVisibility() const
```

AST · строки 1836–1846

```
1838 Если (FNiagaraPlatformSetCVarCondition* TargetCondition = GetTargetCondition())
1840   Если (IConsoleVariable* CVar = TargetCondition->GetCVar())
1842     Возвращает CVar->IsVariableFloat() ? EVisibility::Visible : EVisibility::Hidden
1845 Возвращает EVisibility::Hidden
```

<a id="sym-381212"></a>

## FNiagaraPlatformSetCVarConditionCustomization::GetCurrentCVar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1848 · function

```
FName FNiagaraPlatformSetCVarConditionCustomization::GetCurrentCVar()
```

AST · строки 1848–1855

```
1850 Если (FNiagaraPlatformSetCVarCondition* TargetCondition = GetTargetCondition())
1852   Возвращает TargetCondition->CVarName
1854 Возвращает TEXT("")
```

<a id="sym-381213"></a>

## FNiagaraPlatformSetCVarConditionCustomization::OnTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1857 · function

```
void FNiagaraPlatformSetCVarConditionCustomization::OnTextCommitted(const FText & Text)
```

AST · строки 1857–1865

```
1859 Если (FNiagaraPlatformSetCVarCondition* TargetCondition = GetTargetCondition())
1861   Вызывает TargetCondition->SetCVar(*Text.ToString())
1864 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-381214"></a>

## FNiagaraPlatformSetCVarConditionCustomization::GetTargetCondition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1867 · function

```
FNiagaraPlatformSetCVarCondition * FNiagaraPlatformSetCVarConditionCustomization::GetTargetCondition() const
```

AST · строки 1867–1874

```
1869 Если (uint8* BaseAddress = GetBaseAddress(PropertyHandle.ToSharedRef()))
1871   Возвращает reinterpret_cast<FNiagaraPlatformSetCVarCondition*>(PropertyHandle->GetValueBaseAddress(BaseAddress))
1873 Возвращает nullptr
```

<a id="sym-381215"></a>

## FNiagaraPlatformSetCVarConditionCustomization::GetTargetPlatformSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.cpp, строка 1876 · function

```
FNiagaraPlatformSet * FNiagaraPlatformSetCVarConditionCustomization::GetTargetPlatformSet() const
```

AST · строки 1876–1885

```
1878 Вызывает check(PropertyHandle && PropertyHandle->GetParentHandle())
1879 Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle();
1880 Если (uint8* BaseAddress = GetBaseAddress(ParentHandle.ToSharedRef()))
1882   Возвращает reinterpret_cast<FNiagaraPlatformSet*>(ParentHandle->GetValueBaseAddress(BaseAddress))
1884 Возвращает nullptr
```

<a id="sym-381216"></a>

## FNiagaraPlatformSetCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 25 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraPlatformSetCustomization::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShared<FNiagaraPlatformSetCustomization>()
```

<a id="sym-381217"></a>

## FNiagaraPlatformSetCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 31 · prototype

```
void FNiagaraPlatformSetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381126)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381218"></a>

## FNiagaraPlatformSetCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 32 · prototype

```
void FNiagaraPlatformSetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381128)

<a id="sym-381219"></a>

## FNiagaraPlatformSetCustomization::CreateDeviceProfileTree

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 36 · prototype

```
void FNiagaraPlatformSetCustomization::CreateDeviceProfileTree()
```

[Разбор связанной реализации](symbols-0382.md#sym-381147)

<a id="sym-381220"></a>

## FNiagaraPlatformSetCustomization::GenerateDeviceProfileTreeWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 38 · prototype

```
TSharedRef<SWidget> FNiagaraPlatformSetCustomization::GenerateDeviceProfileTreeWidget(int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381150)

<a id="sym-381221"></a>

## FNiagaraPlatformSetCustomization::OnGenerateDeviceProfileTreeRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 39 · prototype

```
TSharedRef<ITableRow> FNiagaraPlatformSetCustomization::OnGenerateDeviceProfileTreeRow(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem,const TSharedRef<STableViewBase> & OwnerTable,int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381151)

<a id="sym-381222"></a>

## FNiagaraPlatformSetCustomization::OnGetDeviceProfileTreeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 40 · prototype

```
void FNiagaraPlatformSetCustomization::OnGetDeviceProfileTreeChildren(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem,TArray<TSharedPtr<FNiagaraDeviceProfileViewModel>> & OutChildren,int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381158)

<a id="sym-381223"></a>

## FNiagaraPlatformSetCustomization::RemoveDeviceProfile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 41 · prototype

```
FReply FNiagaraPlatformSetCustomization::RemoveDeviceProfile(UDeviceProfile * Profile,int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381141)

<a id="sym-381224"></a>

## FNiagaraPlatformSetCustomization::GetQualityLevelMenuContents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 42 · prototype

```
TSharedRef<SWidget> FNiagaraPlatformSetCustomization::GetQualityLevelMenuContents(int32 QualityLevel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-381225"></a>

## FNiagaraPlatformSetCustomization::GetDeviceProfileErrorVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 44 · prototype

```
EVisibility FNiagaraPlatformSetCustomization::GetDeviceProfileErrorVisibility(UDeviceProfile * Profile,int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381142)

<a id="sym-381226"></a>

## FNiagaraPlatformSetCustomization::GetDeviceProfileErrorToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 45 · prototype

```
FText FNiagaraPlatformSetCustomization::GetDeviceProfileErrorToolTip(UDeviceProfile * Profile,int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381143)

<a id="sym-381227"></a>

## FNiagaraPlatformSetCustomization::GetQualityLevelButtonTextColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 47 · prototype

```
FSlateColor FNiagaraPlatformSetCustomization::GetQualityLevelButtonTextColor(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381138)

<a id="sym-381228"></a>

## FNiagaraPlatformSetCustomization::GetQualityLevelErrorVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 48 · prototype

```
EVisibility FNiagaraPlatformSetCustomization::GetQualityLevelErrorVisibility(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381136)

<a id="sym-381229"></a>

## FNiagaraPlatformSetCustomization::GetQualityLevelErrorToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 49 · prototype

```
FText FNiagaraPlatformSetCustomization::GetQualityLevelErrorToolTip(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381137)

<a id="sym-381230"></a>

## FNiagaraPlatformSetCustomization::GetProfileMenuButtonImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 51 · prototype

```
const FSlateBrush * FNiagaraPlatformSetCustomization::GetProfileMenuButtonImage(TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381156)

<a id="sym-381231"></a>

## FNiagaraPlatformSetCustomization::GetProfileMenuButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 52 · prototype

```
EVisibility FNiagaraPlatformSetCustomization::GetProfileMenuButtonVisibility(TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381154)

<a id="sym-381232"></a>

## FNiagaraPlatformSetCustomization::GetProfileMenuItemEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 53 · prototype

```
bool FNiagaraPlatformSetCustomization::GetProfileMenuItemEnabled(TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381155)

<a id="sym-381233"></a>

## FNiagaraPlatformSetCustomization::GetProfileMenuButtonToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 54 · prototype

```
FText FNiagaraPlatformSetCustomization::GetProfileMenuButtonToolTip(TSharedPtr<FNiagaraDeviceProfileViewModel> Item,int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381153)

<a id="sym-381234"></a>

## FNiagaraPlatformSetCustomization::OnProfileMenuButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 55 · prototype

```
FReply FNiagaraPlatformSetCustomization::OnProfileMenuButtonClicked(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem,int32 QualityLevel,bool bReopenMenu)
```

[Разбор связанной реализации](symbols-0382.md#sym-381157)

<a id="sym-381235"></a>

## FNiagaraPlatformSetCustomization::GetCurrentDeviceProfileSelectionWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 57 · prototype

```
TSharedRef<SWidget> FNiagaraPlatformSetCustomization::GetCurrentDeviceProfileSelectionWidget(TSharedPtr<FNiagaraDeviceProfileViewModel> ProfileView)
```

Реализация для этой записи пока не установлена.

<a id="sym-381236"></a>

## FNiagaraPlatformSetCustomization::OnGenerateDeviceProfileSelectionWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 58 · prototype

```
TSharedRef<SWidget> FNiagaraPlatformSetCustomization::OnGenerateDeviceProfileSelectionWidget(TSharedPtr<ENiagaraPlatformSelectionState> InItem)
```

Реализация для этой записи пока не установлена.

<a id="sym-381237"></a>

## FNiagaraPlatformSetCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 60 · prototype

```
FText FNiagaraPlatformSetCustomization::GetCurrentText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381129)

<a id="sym-381238"></a>

## FNiagaraPlatformSetCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 61 · prototype

```
FText FNiagaraPlatformSetCustomization::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381130)

<a id="sym-381239"></a>

## FNiagaraPlatformSetCustomization::GenerateQualityLevelSelectionWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 63 · prototype

```
void FNiagaraPlatformSetCustomization::GenerateQualityLevelSelectionWidgets()
```

[Разбор связанной реализации](symbols-0382.md#sym-381131)

<a id="sym-381240"></a>

## FNiagaraPlatformSetCustomization::GenerateAdditionalDevicesWidgetForQL

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 64 · prototype

```
TSharedRef<SWidget> FNiagaraPlatformSetCustomization::GenerateAdditionalDevicesWidgetForQL(int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381139)

<a id="sym-381241"></a>

## FNiagaraPlatformSetCustomization::IsTreeActiveForQL

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 66 · prototype

```
bool FNiagaraPlatformSetCustomization::IsTreeActiveForQL(const TSharedPtr<FNiagaraDeviceProfileViewModel> & Tree,int32 QualityLevelMask) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381145)

<a id="sym-381242"></a>

## FNiagaraPlatformSetCustomization::FilterTreeForQL

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 67 · prototype

```
void FNiagaraPlatformSetCustomization::FilterTreeForQL(const TSharedPtr<FNiagaraDeviceProfileViewModel> & SourceTree,TSharedPtr<FNiagaraDeviceProfileViewModel> & FilteredTree,int32 QualityLevelMask)
```

[Разбор связанной реализации](symbols-0382.md#sym-381146)

<a id="sym-381243"></a>

## FNiagaraPlatformSetCustomization::IsQLChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 69 · prototype

```
ECheckBoxState FNiagaraPlatformSetCustomization::IsQLChecked(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381159)

<a id="sym-381244"></a>

## FNiagaraPlatformSetCustomization::QLCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 70 · prototype

```
void FNiagaraPlatformSetCustomization::QLCheckStateChanged(ECheckBoxState CheckState,int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381160)

<a id="sym-381245"></a>

## FNiagaraPlatformSetCustomization::ToggleMenuOpenForQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 72 · prototype

```
FReply FNiagaraPlatformSetCustomization::ToggleMenuOpenForQualityLevel(int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381144)

<a id="sym-381246"></a>

## FNiagaraPlatformSetCustomization::UpdateCachedConflicts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 74 · prototype

```
void FNiagaraPlatformSetCustomization::UpdateCachedConflicts()
```

[Разбор связанной реализации](symbols-0382.md#sym-381133)

<a id="sym-381247"></a>

## FNiagaraPlatformSetCustomization::InvalidateSiblingConflicts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 75 · prototype

```
void FNiagaraPlatformSetCustomization::InvalidateSiblingConflicts() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381135)

<a id="sym-381248"></a>

## FNiagaraPlatformSetCustomization::OnPropertyValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 76 · prototype

```
void FNiagaraPlatformSetCustomization::OnPropertyValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381161)

<a id="sym-381249"></a>

## FNiagaraPlatformSetCVarConditionCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 108 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraPlatformSetCVarConditionCustomization::MakeInstance()
```

AST · строки 108–111

```
110 Возвращает MakeShared<FNiagaraPlatformSetCVarConditionCustomization>()
```

<a id="sym-381250"></a>

## FNiagaraPlatformSetCVarConditionCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 114 · prototype

```
void FNiagaraPlatformSetCVarConditionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381207)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381251"></a>

## FNiagaraPlatformSetCVarConditionCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 115 · prototype

```
void FNiagaraPlatformSetCVarConditionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381208)

<a id="sym-381252"></a>

## FNiagaraPlatformSetCVarConditionCustomization::GetCurrentCVar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 128 · prototype

```
FName FNiagaraPlatformSetCVarConditionCustomization::GetCurrentCVar()
```

[Разбор связанной реализации](symbols-0382.md#sym-381212)

<a id="sym-381253"></a>

## FNiagaraPlatformSetCVarConditionCustomization::OnTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 129 · prototype

```
void FNiagaraPlatformSetCVarConditionCustomization::OnTextCommitted(const FText & Text)
```

[Разбор связанной реализации](symbols-0382.md#sym-381213)

<a id="sym-381254"></a>

## FNiagaraPlatformSetCVarConditionCustomization::GetTargetCondition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 131 · prototype

```
FNiagaraPlatformSetCVarCondition * FNiagaraPlatformSetCVarConditionCustomization::GetTargetCondition() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381214)

<a id="sym-381255"></a>

## FNiagaraPlatformSetCVarConditionCustomization::GetTargetPlatformSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 132 · prototype

```
FNiagaraPlatformSet * FNiagaraPlatformSetCVarConditionCustomization::GetTargetPlatformSet() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381215)

<a id="sym-381256"></a>

## FNiagaraPlatformSetCVarConditionCustomization::BoolPropertyVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 134 · prototype

```
EVisibility FNiagaraPlatformSetCVarConditionCustomization::BoolPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381209)

<a id="sym-381257"></a>

## FNiagaraPlatformSetCVarConditionCustomization::IntPropertyVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 135 · prototype

```
EVisibility FNiagaraPlatformSetCVarConditionCustomization::IntPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381210)

<a id="sym-381258"></a>

## FNiagaraPlatformSetCVarConditionCustomization::FloatPropertyVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraPlatformSetCustomization.h, строка 136 · prototype

```
EVisibility FNiagaraPlatformSetCVarConditionCustomization::FloatPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381211)

<a id="sym-381259"></a>

## SAddParameterButton::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 27 · function

```
SAddParameterButton::SLATE_BEGIN_ARGS(SAddParameterButton)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-381260"></a>

## SAddParameterButton::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 29 · function

```
SAddParameterButton::SLATE_END_ARGS()
```

Границы Ctags · строки 29–70

```
33 Записывает в CollectionViewModel значение InViewModel
35 Операция — ChildSlot .HAlign(HAlign_Right) [ SAssignNew(ComboButton, SComboButton) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "RoundButton") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SAddParameterButton::GetAddParameterMenuContent) .Visibility(CollectionViewModel.ToSharedRef(), &INiagaraParameterCollectionViewModel::GetAddButtonVisibility) .ContentPadding(FMargin(2.0f, 1.0f, 0.0f, 1.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 1, 2, 1) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(CollectionViewModel.ToSharedRef(), &INiagaraParameterCollectionViewModel::GetAddButtonText) .Visibility(this, &SAddParameterButton::OnGetAddParameterTextVisibility) .ShadowOffset(FVector2D(1, 1)) ] ] ]
```

<a id="sym-381261"></a>

## SAddParameterButton::OnGetAddParameterTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 73 · function

```
EVisibility SAddParameterButton::OnGetAddParameterTextVisibility() const
```

AST · строки 73–76

```
75 Возвращает IsHovered() || ComboButton->IsOpen() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-381262"></a>

## SAddParameterButton::GetAddParameterMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 78 · function

```
TSharedRef<SWidget> SAddParameterButton::GetAddParameterMenuContent() const
```

AST · строки 78–118

```
80 Объявляет — FMenuBuilder AddMenuBuilder(true, nullptr);
81 Объявляет — TSortedMap<FString, TArray<TSharedPtr<FNiagaraTypeDefinition>>> SubmenusToAdd;
82 Перебор — for (TSharedPtr<FNiagaraTypeDefinition> AvailableType : CollectionViewModel->GetAvailableTypesSorted())
84   Объявляет — FText SubmenuText = FNiagaraEditorUtilities::GetTypeDefinitionCategory(*AvailableType);
85   Если (SubmenuText.IsEmptyOrWhitespace())
87     Вызывает AddMenuBuilder.AddMenuEntry ( AvailableType->GetNameText(), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(CollectionViewModel.ToSharedRef(), &INiagaraParameterCollectionViewModel::AddParameter, AvailableType)) )
95   Иначе
97     Вызывает SubmenusToAdd.FindOrAdd(SubmenuText.ToString()).Add(AvailableType)
100 Перебор — for (const auto& Entry : SubmenusToAdd)
102   Объявляет — TArray<TSharedPtr<FNiagaraTypeDefinition>> SubmenuEntries = Entry.Value;
103   Вызывает AddMenuBuilder.AddSubMenu(FText::FromString(Entry.Key), FText(), FNewMenuDelegate::CreateLambda([SubmenuEntries, this](FMenuBuilder& InSubMenuBuilder) { for (TSharedPtr<FNiagaraTypeDefinition> AvailableType : SubmenuEntries) { InSubMenuBuilder.AddMenuEntry ( AvailableType->GetNameText(), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(CollectionViewModel.ToSharedRef(), &INiagaraParameterCollectionViewModel::AddParameter, AvailableType)) ); } }))
117 Возвращает AddMenuBuilder.MakeWidget()
```

<a id="sym-381263"></a>

## SAddParameterButton::GetAddParameterMenuContent::__anon8128f4720102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 104 · function

```
SAddParameterButton::GetAddParameterMenuContent::__anon8128f4720102(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 104–115

```
103 Захват лямбды — [SubmenuEntries, this]
105 Перебор — for (TSharedPtr<FNiagaraTypeDefinition> AvailableType : SubmenuEntries)
107   Вызывает InSubMenuBuilder.AddMenuEntry ( AvailableType->GetNameText(), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(CollectionViewModel.ToSharedRef(), &INiagaraParameterCollectionViewModel::AddParameter, AvailableType)) )
```

<a id="sym-381264"></a>

## FNiagaraScriptDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 126 · function

```
TSharedRef<IDetailCustomization> FNiagaraScriptDetails::MakeInstance()
```

AST · строки 126–129

```
128 Возвращает MakeShared<FNiagaraScriptDetails>()
```

<a id="sym-381265"></a>

## FNiagaraScriptDetails::FNiagaraScriptDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 131 · function

```
FNiagaraScriptDetails::FNiagaraScriptDetails()
```

AST · строки 131–133

```
132 Пустое тело функции.
```

<a id="sym-381266"></a>

## FNiagaraScriptDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 135 · function

```
void FNiagaraScriptDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 135–228

```
137 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
138 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
139 Если (ObjectsBeingCustomized.Num() != 1 || ObjectsBeingCustomized[0]->IsA<UNiagaraScript>() == false)
141   Завершает вызов без значения
144 Объявляет — UNiagaraScript* ScriptBeingCustomized = CastChecked<UNiagaraScript>(ObjectsBeingCustomized[0]);
145 Объявляет — TArray<TSharedPtr<FNiagaraScriptViewModel>> ExistingViewModels;
146 Вызывает TNiagaraViewModelManager<UNiagaraScript, FNiagaraScriptViewModel>::GetAllViewModelsForObject(ScriptBeingCustomized, ExistingViewModels)
148 Если (ensureMsgf(ExistingViewModels.Num() == 1, TEXT("Missing or duplicate script view models detected.  Can not create script details customization.")))
150   Записывает в ScriptViewModel значение ExistingViewModels[0]
152 Иначе
154   Завершает вызов без значения
157 Объявляет — static const FName InputParamCategoryName = TEXT("NiagaraScript_InputParams");
158 Объявляет — static const FName OutputParamCategoryName = TEXT("NiagaraScript_OutputParams");
159 Объявляет — static const FName ScriptCategoryName = TEXT("Script");
161 Объявляет — TSharedPtr<IPropertyHandle> NumericOutputPropertyHandle = DetailBuilder.GetProperty(TEXT("NumericOutputTypeSelectionMode"));
162 Если (NumericOutputPropertyHandle.IsValid())
164   Вызывает NumericOutputPropertyHandle->MarkHiddenByCustomization()
167 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(ScriptCategoryName);
169 Объявляет — FVersionedNiagaraScript StandaloneScript = ScriptViewModel->GetStandaloneScript();
170 Объявляет — bool bAddParameters = false;
171 Объявляет — TSharedPtr<INiagaraParameterCollectionViewModel> InputCollectionViewModel;
172 Объявляет — TSharedPtr<INiagaraParameterCollectionViewModel> OutputCollectionViewModel;
174 Если (StandaloneScript.Script)
176   Записывает в InputCollectionViewModel значение ScriptViewModel->GetInputCollectionViewModel()
177   Записывает в OutputCollectionViewModel значение ScriptViewModel->GetOutputCollectionViewModel()
178   Записывает в bAddParameters значение true
180   Если (FVersionedNiagaraScriptData* Data = StandaloneScript.Script->GetScriptData(StandaloneScript.Version))
182     Объявляет — TSharedPtr<FStructOnScope> StructData = MakeShareable(new FStructOnScope(FVersionedNiagaraScriptData::StaticStruct(), (uint8*)Data));
183     Вызывает StructData->SetPackage(StandaloneScript.Script.GetPackage())
184     Объявляет — TArray<TSharedPtr<IPropertyHandle>> NewHandles = CategoryBuilder.AddAllExternalStructureProperties(StructData.ToSharedRef());
186     Перебор — for(TSharedPtr<IPropertyHandle> NewHandle : NewHandles)
188       Вызывает NewHandle->SetOnPropertyValueChanged((FSimpleDelegate::CreateLambda([StandaloneScript, NewHandle]() { FPropertyChangedEvent ChangeEvent(NewHandle->GetProperty()); StandaloneScript.Script->PostEditChangeVersionedProperty(ChangeEvent, StandaloneScript.Version); })))
197 Если (InputCollectionViewModel.IsValid())
199   Объявляет — IDetailCategoryBuilder& InputParamCategory = DetailBuilder.EditCategory(InputParamCategoryName, LOCTEXT("InputParamCategoryName", "Input Parameters"));
200   Если (bAddParameters)
202     Вызывает InputParamCategory.HeaderContent( SNew(SBox) .Padding(FMargin(2, 2, 0, 2)) .VAlign(VAlign_Center) [ SNew(SAddParameterButton, InputCollectionViewModel.ToSharedRef()) ])
210   Вызывает InputParamCategory.AddCustomBuilder(MakeShared<FNiagaraParameterCollectionCustomNodeBuilder>(InputCollectionViewModel.ToSharedRef()))
213 Если (OutputCollectionViewModel.IsValid())
215   Объявляет — IDetailCategoryBuilder& OutputParamCategory = DetailBuilder.EditCategory(OutputParamCategoryName, LOCTEXT("OutputParamCategoryName", "Output Parameters"));
216   Если (bAddParameters)
218     Вызывает OutputParamCategory.HeaderContent( SNew(SBox) .Padding(FMargin(2, 2, 0, 2)) .VAlign(VAlign_Center) [ SNew(SAddParameterButton, OutputCollectionViewModel.ToSharedRef()) ])
226   Вызывает OutputParamCategory.AddCustomBuilder(MakeShared<FNiagaraParameterCollectionCustomNodeBuilder>(OutputCollectionViewModel.ToSharedRef()))
```

<a id="sym-381267"></a>

## FNiagaraScriptDetails::CustomizeDetails::__anon8128f4720202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 189 · function

```
FNiagaraScriptDetails::CustomizeDetails::__anon8128f4720202()
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [StandaloneScript, NewHandle]
190 Объявляет — FPropertyChangedEvent ChangeEvent(NewHandle->GetProperty());
191 Вызывает StandaloneScript.Script->PostEditChangeVersionedProperty(ChangeEvent, StandaloneScript.Version)
```

<a id="sym-381268"></a>

## SNiagaraDetailsButton::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 238 · function

```
SNiagaraDetailsButton::SLATE_BEGIN_ARGS(SNiagaraDetailsButton)
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-381269"></a>

## SNiagaraDetailsButton::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 239 · prototype

```
SNiagaraDetailsButton::SLATE_EVENT(FOnClicked,OnClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-381270"></a>

## SNiagaraDetailsButton::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.cpp, строка 241 · function

```
SNiagaraDetailsButton::SLATE_END_ARGS()
```

Границы Ctags · строки 241–255

```
245 Вызывает SButton::Construct(SButton::FArguments() .OnClicked(InArgs._OnClicked) .Content() [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(InArgs._Text) .Justification(ETextJustify::Center) .MinDesiredWidth(ButtonWidth) ])
```

<a id="sym-381271"></a>

## FNiagaraScriptDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraScriptDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0382.md#sym-381264)

<a id="sym-381272"></a>

## FNiagaraScriptDetails::FNiagaraScriptDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.h, строка 23 · prototype

```
FNiagaraScriptDetails::FNiagaraScriptDetails()
```

[Разбор связанной реализации](symbols-0382.md#sym-381265)

<a id="sym-381273"></a>

## FNiagaraScriptDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptDetails.h, строка 25 · prototype

```
void FNiagaraScriptDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381266)

<a id="sym-381274"></a>

## FNiagaraScriptVariableDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 31 · function

```
TSharedRef<IDetailCustomization> FNiagaraScriptVariableDetails::MakeInstance()
```

AST · строки 31–34

```
33 Возвращает MakeShareable(new FNiagaraScriptVariableDetails())
```

<a id="sym-381275"></a>

## FNiagaraScriptVariableDetails::FNiagaraScriptVariableDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 36 · function

```
FNiagaraScriptVariableDetails::FNiagaraScriptVariableDetails()
```

AST · строки 36–43

```
38 Записывает в bParameterValueChangedDuringOnValueChanged значение false
39 Записывает в LibraryDefaultModeValue значение 0
41 Записывает в LibrarySynchronizedDefaultModeEnum значение StaticEnum<ENiagaraLibrarySynchronizedDefaultMode>()
42 Записывает в LibrarySourceDefaultModeEnum значение StaticEnum<ENiagaraLibrarySourceDefaultMode>()
```

<a id="sym-381276"></a>

## FNiagaraScriptVariableDetails::~FNiagaraScriptVariableDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 45 · function

```
FNiagaraScriptVariableDetails::~FNiagaraScriptVariableDetails()
```

AST · строки 45–54

```
47 Если (ParameterMapWatcherDelegate.IsValid() && Variable.IsValid())
49   Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(Variable->GetOuter()))
51     Вызывает Graph->RemoveOnGraphChangedHandler(ParameterMapWatcherDelegate)
```

<a id="sym-381277"></a>

## FNiagaraScriptVariableDetails::GetAnyDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 56 · function

```
UEdGraphPin * FNiagaraScriptVariableDetails::GetAnyDefaultPin()
```

AST · строки 56–64

```
58 Объявляет — TArray<UEdGraphPin*> AllPins = GetDefaultPins();
59 Если (AllPins.Num() > 0)
61   Возвращает AllPins[0]
63 Возвращает nullptr
```

<a id="sym-381278"></a>

## FNiagaraScriptVariableDetails::GetDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 66 · function

```
TArray<UEdGraphPin * > FNiagaraScriptVariableDetails::GetDefaultPins()
```

AST · строки 66–73

```
68 Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(Variable->GetOuter()))
70   Возвращает Graph->FindParameterMapDefaultValuePins(Variable->Variable.GetName())
72 Возвращает TArray<UEdGraphPin*>()
```

<a id="sym-381279"></a>

## FNiagaraScriptVariableDetails::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 75 · function

```
void FNiagaraScriptVariableDetails::Refresh()
```

AST · строки 75–88

```
77 Объявляет — IDetailLayoutBuilder* DetailBuilderPtr = nullptr;
78 Если (TSharedPtr<IDetailLayoutBuilder> LockedDetailBuilder = CachedDetailBuilder.Pin())
81   Записывает в DetailBuilderPtr значение LockedDetailBuilder.Get()
83 Если (DetailBuilderPtr != nullptr)
85   Объявляет — TSharedRef<IPropertyUtilities> PropertyUtilities = DetailBuilderPtr->GetPropertyUtilities();
86   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-381280"></a>

## FNiagaraScriptVariableDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 90 · function

```
void FNiagaraScriptVariableDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 90–94

```
92 Записывает в CachedDetailBuilder значение DetailBuilder
93 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-381281"></a>

## FNiagaraScriptVariableDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 96 · function

```
void FNiagaraScriptVariableDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 96–161

```
98 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
99 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
101 Если (ObjectsCustomized.Num() != 1)
104   Завершает вызов без значения
106 Если (!ObjectsCustomized[0]->IsA<UNiagaraScriptVariable>())
108   Завершает вызов без значения
111 Записывает в Variable значение Cast<UNiagaraScriptVariable>(ObjectsCustomized[0].Get())
112 Если (Variable == nullptr)
114   Завершает вызов без значения
117 Объявляет — const bool bInLibrary = Variable->GetOuter()->IsA<UNiagaraParameterDefinitions>();
118 Если (Variable->GetIsStaticSwitch())
120   Вызывает CustomizeDetailsStaticSwitchScriptVariable(DetailBuilder)
122 Иначе
122   Если (Variable->GetIsSubscribedToParameterDefinitions() || bInLibrary)
124     Вызывает CustomizeDetailsParameterDefinitionsSynchronizedScriptVariable(DetailBuilder)
126   Иначе
128     Вызывает CustomizeDetailsGenericScriptVariable(DetailBuilder)
132 Если (Variable->DefaultMode != ENiagaraDefaultMode::Binding)
134   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultBinding))
138 Вызывает DetailBuilder.HideProperty("DefaultValueVariant", UNiagaraScriptVariable::StaticClass())
140 Если (!Variable->Variable.GetType().IsSameBaseDefinition(FNiagaraTypeDefinition::GetBoolDef()))
142   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.bInlineEditConditionToggle))
143   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterBoolOverride))
147 Если (!Variable->Variable.GetType().GetEnum())
149   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterEnumOverrides))
153 Если (!Variable->Variable.IsInNameSpace(FNiagaraConstants::ModuleNamespace) && !Variable->GetIsStaticSwitch())
155   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.bDisplayInOverviewStack))
156   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterSortPriority))
157   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterColorOverride))
158   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterEnumOverrides))
159   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterBoolOverride))
```

<a id="sym-381282"></a>

## FNiagaraScriptVariableDetails::CustomizeDetailsGenericScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 163 · function

```
void FNiagaraScriptVariableDetails::CustomizeDetailsGenericScriptVariable(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 163–175

```
165 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(DefaultValueCategoryName);
170 Объявляет — const TSharedPtr<IPropertyHandle> DefaultModeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultMode), UNiagaraScriptVariable::StaticClass());
171 Вызывает DefaultModeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FNiagaraScriptVariableDetails::OnComboValueChanged))
172 Вызывает DetailBuilder.HideProperty(DefaultModeHandle)
173 Вызывает DetailBuilder.AddPropertyToCategory(DefaultModeHandle)
174 Вызывает AddGraphDefaultValueCustomRow(CategoryBuilder)
```

<a id="sym-381283"></a>

## FNiagaraScriptVariableDetails::CustomizeDetailsStaticSwitchScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 177 · function

```
void FNiagaraScriptVariableDetails::CustomizeDetailsStaticSwitchScriptVariable(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 177–218

```
179 Объявляет — FNiagaraEditorModule& EditorModule = FNiagaraEditorModule::Get();
180 Записывает в TypeUtilityStaticSwitchValue значение EditorModule.GetTypeUtilities(Variable->Variable.GetType())
181 Если (TypeUtilityStaticSwitchValue && TypeUtilityStaticSwitchValue->CanCreateParameterEditor())
183   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(DefaultValueCategoryName);
184   Записывает в ParameterEditorStaticSwitchValue значение TypeUtilityStaticSwitchValue->CreateParameterEditor(Variable->Variable.GetType())
186   Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
187   Если (Variable->GetDefaultValueData() != nullptr)
189     Вызывает Variable->Variable.SetData(Variable->GetDefaultValueData())
191   Вызывает Variable->Variable.CopyTo(ParameterValue->GetStructMemory())
192   Вызывает ParameterEditorStaticSwitchValue->UpdateInternalValueFromStruct(ParameterValue.ToSharedRef())
193   Вызывает ParameterEditorStaticSwitchValue->SetOnValueChanged(SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &FNiagaraScriptVariableDetails::OnStaticSwitchValueChanged))
195   Объявляет — FDetailWidgetRow& DefaultValueWidget = CategoryBuilder.AddCustomRow(LOCTEXT("DefaultValueFilterText", "Default Value"));
196   Операция — DefaultValueWidget.NameContent() [ SNew(STextBlock) .Font(FNiagaraEditorStyle::Get().GetFontStyle("NiagaraEditor.ParameterFont")) .Text(FText::FromString(TEXT("Default Value"))) ] .ValueContent() .HAlign(HAlign_Fill) [ ParameterEditorStaticSwitchValue.ToSharedRef() ]
208 Иначе
210   Записывает в TypeUtilityStaticSwitchValue значение nullptr
214 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.EditCondition))
215 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.VisibleCondition))
216 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultBinding))
217 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultMode))
```

<a id="sym-381284"></a>

## FNiagaraScriptVariableDetails::CustomizeDetailsParameterDefinitionsSynchronizedScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 220 · function

```
void FNiagaraScriptVariableDetails::CustomizeDetailsParameterDefinitionsSynchronizedScriptVariable(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 220–285

```
222 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(DefaultValueCategoryName);
223 Объявляет — FNiagaraEditorModule& EditorModule = FNiagaraEditorModule::Get();
224 Объявляет — UObject* VariableOuter = Variable->GetOuter();
225 Объявляет — const bool bInLibraryAsset = VariableOuter->IsA<UNiagaraParameterDefinitions>();
230 Объявляет — const TSharedPtr<IPropertyHandle> DefaultModeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultMode), UNiagaraScriptVariable::StaticClass());
231 Вызывает DetailBuilder.HideProperty(DefaultModeHandle)
232 Если (bInLibraryAsset)
234   Записывает в LibraryDefaultModeValue значение GetLibrarySourcedDefaultModeInitialValue()
235   Объявляет — FDetailWidgetRow& DefaultModeWidget = CategoryBuilder.AddCustomRow(LOCTEXT("DefaultModeFilterText", "Default Mode"));
236   Операция — DefaultModeWidget.NameContent() [ SNew(STextBlock) .Font(FNiagaraEditorStyle::Get().GetFontStyle("NiagaraEditor.ParameterFont")) .Text(FText::FromString(TEXT("Default Mode"))) ] .ValueContent() [ SNew(SEnumComboBox, LibrarySourceDefaultModeEnum) .CurrentValue(this, &FNiagaraScriptVariableDetails::GetLibraryDefaultModeValue) .ContentPadding(FMargin(2, 0)) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateSP(this, &FNiagaraScriptVariableDetails::OnLibrarySourceDefaultModeChanged)) ]
251 Иначе
253   Записывает в LibraryDefaultModeValue значение GetLibrarySynchronizedDefaultModeInitialValue()
254   Объявляет — FDetailWidgetRow& DefaultModeWidget = CategoryBuilder.AddCustomRow(LOCTEXT("DefaultModeFilterText", "Default Mode"));
255   Операция — DefaultModeWidget.NameContent() [ SNew(STextBlock) .Font(FNiagaraEditorStyle::Get().GetFontStyle("NiagaraEditor.ParameterFont")) .Text(FText::FromString(TEXT("Default Mode"))) ] .ValueContent() [ SNew(SEnumComboBox, LibrarySynchronizedDefaultModeEnum) .CurrentValue(this, &FNiagaraScriptVariableDetails::GetLibraryDefaultModeValue) .ContentPadding(FMargin(2, 0)) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateSP(this, &FNiagaraScriptVariableDetails::OnLibrarySynchronizedDefaultModeChanged)) ]
272 Если (Variable->DefaultMode == ENiagaraDefaultMode::Value)
274   Если (bInLibraryAsset == false && Variable->GetIsOverridingParameterDefinitionsDefaultValue())
277     Вызывает AddGraphDefaultValueCustomRow(CategoryBuilder)
279   Иначе
282     Вызывает AddLibraryDefaultValueCustomRow(CategoryBuilder, bInLibraryAsset)
```

<a id="sym-381285"></a>

## FNiagaraScriptVariableDetails::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 287 · function

```
void FNiagaraScriptVariableDetails::OnGraphChanged(const FEdGraphEditAction & EdGraphEditAction,TWeakObjectPtr<UNiagaraScriptVariable> ScriptVariable)
```

AST · строки 287–302

```
289 Если (!ScriptVariable.IsValid())
291   Завершает вызов без значения
294 Если (GetAnyDefaultPin() != nullptr)
296   Вызывает Refresh()
297   Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(Variable->GetOuter()))
299     Вызывает Graph->RemoveOnGraphChangedHandler(ParameterMapWatcherDelegate)
```

<a id="sym-381286"></a>

## FNiagaraScriptVariableDetails::AddGraphDefaultValueCustomRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 304 · function

```
void FNiagaraScriptVariableDetails::AddGraphDefaultValueCustomRow(IDetailCategoryBuilder & CategoryBuilder)
```

AST · строки 304–359

```
306 Если (UEdGraphPin* Pin = GetAnyDefaultPin())
308   Объявляет — FNiagaraEditorModule& EditorModule = FNiagaraEditorModule::Get();
309   Записывает в TypeUtilityValue значение EditorModule.GetTypeUtilities(Variable->Variable.GetType())
310   Если (TypeUtilityValue && TypeUtilityValue->CanCreateParameterEditor() && Variable->DefaultMode == ENiagaraDefaultMode::Value)
312     Записывает в ParameterEditorValue значение TypeUtilityValue->CreateParameterEditor(Variable->Variable.GetType())
314     Вызывает TypeUtilityValue->SetValueFromPinDefaultString(Pin->DefaultValue, Variable->Variable)
315     Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
316     Вызывает Variable->Variable.CopyTo(ParameterValue->GetStructMemory())
317     Вызывает ParameterEditorValue->UpdateInternalValueFromStruct(ParameterValue.ToSharedRef())
318     Вызывает ParameterEditorValue->SetOnValueChanged(SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &FNiagaraScriptVariableDetails::OnValueChanged))
319     Вызывает ParameterEditorValue->SetOnBeginValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &FNiagaraScriptVariableDetails::OnBeginValueChanged))
320     Вызывает ParameterEditorValue->SetOnEndValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &FNiagaraScriptVariableDetails::OnEndValueChanged))
322     Объявляет — FDetailWidgetRow& DefaultValueWidget = CategoryBuilder.AddCustomRow(LOCTEXT("DefaultValueFilterText", "Default Value"));
323     Операция — DefaultValueWidget.NameContent() [ SNew(STextBlock) .Font(FNiagaraEditorStyle::Get().GetFontStyle("NiagaraEditor.ParameterFont")) .Text(FText::FromString(TEXT("Default Value"))) ] .ValueContent() .HAlign(HAlign_Fill) [ ParameterEditorValue.ToSharedRef() ]
335   Иначе
337     Записывает в TypeUtilityValue значение nullptr
340 Иначе
342   Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(Variable->GetOuter()))
344     Записывает в ParameterMapWatcherDelegate значение Graph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraScriptVariableDetails::OnGraphChanged, Variable))
347   Если (Variable->DefaultMode == ENiagaraDefaultMode::Value)
349     Объявляет — FDetailWidgetRow& DefaultValueWidget = CategoryBuilder.AddCustomRow(LOCTEXT("DefaultValueFilterText", "Default Value"));
350     Операция — DefaultValueWidget.WholeRowContent() .HAlign(HAlign_Fill) [ SNew(STextBlock) .Font(FNiagaraEditorStyle::Get().GetFontStyle("NiagaraEditor.ParameterFont")) .Text(NSLOCTEXT("ScriptVariableCustomization", "MissingDefaults", "To set the default value, add this parameter to a Parameter Map Get node.")) ]
```

<a id="sym-381287"></a>

## FNiagaraScriptVariableDetails::AddLibraryDefaultValueCustomRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 361 · function

```
void FNiagaraScriptVariableDetails::AddLibraryDefaultValueCustomRow(IDetailCategoryBuilder & CategoryBuilder,bool bInLibraryAsset)
```

AST · строки 361–395

```
363 Объявляет — FNiagaraEditorModule& EditorModule = FNiagaraEditorModule::Get();
364 Записывает в TypeUtilityLibraryValue значение EditorModule.GetTypeUtilities(Variable->Variable.GetType())
365 Если (TypeUtilityLibraryValue && TypeUtilityLibraryValue->CanCreateParameterEditor() && Variable->DefaultMode == ENiagaraDefaultMode::Value)
367   Записывает в ParameterEditorLibraryValue значение TypeUtilityLibraryValue->CreateParameterEditor(Variable->Variable.GetType())
369   Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
370   Вызывает Variable->CopyDefaultValueDataTo(ParameterValue->GetStructMemory())
371   Вызывает ParameterEditorLibraryValue->SetEnabled(bInLibraryAsset)
372   Вызывает ParameterEditorLibraryValue->UpdateInternalValueFromStruct(ParameterValue.ToSharedRef())
373   Вызывает ParameterEditorLibraryValue->SetOnBeginValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &FNiagaraScriptVariableDetails::OnBeginLibraryValueChanged))
374   Вызывает ParameterEditorLibraryValue->SetOnValueChanged(SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &FNiagaraScriptVariableDetails::OnLibraryValueChanged))
375   Вызывает ParameterEditorLibraryValue->SetOnEndValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &FNiagaraScriptVariableDetails::OnEndLibraryValueChanged))
377   Объявляет — FDetailWidgetRow& DefaultValueWidget = CategoryBuilder.AddCustomRow(LOCTEXT("DefaultValueFilterText", "Default Value"));
378   Операция — DefaultValueWidget.NameContent() [ SNew(STextBlock) .IsEnabled(bInLibraryAsset) .Font(FNiagaraEditorStyle::Get().GetFontStyle("NiagaraEditor.ParameterFont")) .Text(FText::FromString(TEXT("Default Value"))) ] .ValueContent() .HAlign(HAlign_Fill) [ ParameterEditorLibraryValue.ToSharedRef() ]
391 Иначе
393   Записывает в TypeUtilityLibraryValue значение nullptr
```

<a id="sym-381288"></a>

## FNiagaraScriptVariableDetails::OnComboValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 397 · function

```
void FNiagaraScriptVariableDetails::OnComboValueChanged()
```

AST · строки 397–411

```
399 Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(Variable->GetOuter()))
401   Вызывает Graph->ScriptVariableChanged(this->Variable->Variable)
403 Вызывает Refresh()
405 Ветка препроцессора — #if WITH_EDITOR
406   Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(Variable->GetOuter()))
408     Вызывает Graph->NotifyGraphNeedsRecompile()
```

<a id="sym-381289"></a>

## FNiagaraScriptVariableDetails::OnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 413 · function

```
void FNiagaraScriptVariableDetails::OnValueChanged()
```

AST · строки 413–450

```
415 Если (TypeUtilityValue && ParameterEditorValue && GetDefaultPins().Num() > 0)
417   Если (!ParameterEditorValue->CanChangeContinuously())
419     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ScriptVariableCustomization", "ChangeValue", "Change Default Value"));
420     Вызывает Variable->Modify()
422     Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
423     Вызывает ParameterEditorValue->UpdateStructFromInternalValue(ParameterValue.ToSharedRef())
424     Вызывает Variable->Variable.SetData(ParameterValue->GetStructMemory())
425     Объявляет — const FString NewDefaultValue = TypeUtilityValue->GetPinDefaultStringFromValue(Variable->Variable);
427     Перебор — for (UEdGraphPin* Pin : GetDefaultPins())
429       Вызывает Pin->Modify()
430       Вызывает GetDefault<UEdGraphSchema_Niagara>()->TrySetDefaultValue(*Pin, NewDefaultValue, true)
433   Иначе
435     Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
436     Вызывает ParameterEditorValue->UpdateStructFromInternalValue(ParameterValue.ToSharedRef())
437     Вызывает Variable->Variable.SetData(ParameterValue->GetStructMemory())
438     Объявляет — const FString NewDefaultValue = TypeUtilityValue->GetPinDefaultStringFromValue(Variable->Variable);
440     Перебор — for (UEdGraphPin* Pin : GetDefaultPins())
442       Если (Pin->GetDefaultAsString() != NewDefaultValue)
444         Записывает в bParameterValueChangedDuringOnValueChanged значение true
445         Вызывает GetDefault<UEdGraphSchema_Niagara>()->TrySetDefaultValue(*Pin, NewDefaultValue, false)
```

<a id="sym-381290"></a>

## FNiagaraScriptVariableDetails::OnBeginValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 452 · function

```
void FNiagaraScriptVariableDetails::OnBeginValueChanged()
```

AST · строки 452–479

```
454 Записывает в bParameterValueChangedDuringOnValueChanged значение false
455 Если (!ParameterEditorValue->CanChangeContinuously())
457   Завершает вызов без значения
460 Если (TypeUtilityValue && ParameterEditorValue && GetDefaultPins().Num() > 0)
462   Вызывает GEditor->BeginTransaction(NSLOCTEXT("ScriptVariableCustomization", "ChangeValue", "Change Default Value"))
463   Вызывает Variable->Modify()
464   Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
465   Вызывает ParameterEditorValue->UpdateStructFromInternalValue(ParameterValue.ToSharedRef())
466   Вызывает Variable->Variable.SetData(ParameterValue->GetStructMemory())
467   Объявляет — const FString NewDefaultValue = TypeUtilityValue->GetPinDefaultStringFromValue(Variable->Variable);
469   Перебор — for (UEdGraphPin* Pin : GetDefaultPins())
471     Если (Pin->GetDefaultAsString() != NewDefaultValue)
473       Записывает в bParameterValueChangedDuringOnValueChanged значение true
474       Вызывает Pin->Modify()
475       Вызывает GetDefault<UEdGraphSchema_Niagara>()->TrySetDefaultValue(*Pin, NewDefaultValue, false)
```

<a id="sym-381291"></a>

## FNiagaraScriptVariableDetails::OnEndValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 481 · function

```
void FNiagaraScriptVariableDetails::OnEndValueChanged()
```

AST · строки 481–496

```
483 Если (GEditor->IsTransactionActive())
486   Если (bParameterValueChangedDuringOnValueChanged)
488     Записывает в bParameterValueChangedDuringOnValueChanged значение false
489     Перебор — for (UEdGraphPin* Pin : GetDefaultPins())
491       Вызывает Pin->GetOwningNode()->PinDefaultValueChanged(Pin)
494   Вызывает GEditor->EndTransaction()
```

<a id="sym-381292"></a>

## FNiagaraScriptVariableDetails::OnStaticSwitchValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 498 · function

```
void FNiagaraScriptVariableDetails::OnStaticSwitchValueChanged()
```

AST · строки 498–516

```
500 Если (TypeUtilityStaticSwitchValue && ParameterEditorStaticSwitchValue)
502   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ScriptVariableCustomization", "ChangeStaticSwitchValue", "Change Static Switch Default Value"));
503   Вызывает Variable->Modify()
504   Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
505   Вызывает ParameterEditorStaticSwitchValue->UpdateStructFromInternalValue(ParameterValue.ToSharedRef())
506   Вызывает Variable->Variable.SetData(ParameterValue->GetStructMemory())
507   Вызывает Variable->SetStaticSwitchDefaultValue(Variable->Variable.GetValue<int>())
509   Ветка препроцессора — #if WITH_EDITOR
510     Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(Variable->GetOuter()))
512       Вызывает Graph->NotifyGraphNeedsRecompile()
```

<a id="sym-381293"></a>

## FNiagaraScriptVariableDetails::OnBeginLibraryValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 518 · function

```
void FNiagaraScriptVariableDetails::OnBeginLibraryValueChanged()
```

AST · строки 518–540

```
520 Если (!ParameterEditorLibraryValue->CanChangeContinuously())
522   Завершает вызов без значения
525 Если (TypeUtilityLibraryValue && ParameterEditorLibraryValue && CachedDetailBuilder.IsValid())
527   Объявляет — const TSharedPtr<IPropertyHandle> DefaultValueHandle = CachedDetailBuilder.Pin()->GetProperty("DefaultValueVariant", UNiagaraScriptVariable::StaticClass());
529   Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
530   Вызывает ParameterEditorLibraryValue->UpdateStructFromInternalValue(ParameterValue.ToSharedRef())
532   Если (FMemory::Memcmp(Variable->GetDefaultValueData(), ParameterValue->GetStructMemory(), Variable->Variable.GetType().GetSize()) != 0)
534     Вызывает GEditor->BeginTransaction(NSLOCTEXT("ScriptVariableCustomization", "ChangeLibraryValue", "Change Default Value"))
535     Вызывает DefaultValueHandle->NotifyPreChange()
536     Вызывает Variable->Modify()
537     Вызывает Variable->SetDefaultValueData(ParameterValue->GetStructMemory())
```

<a id="sym-381294"></a>

## FNiagaraScriptVariableDetails::OnEndLibraryValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 542 · function

```
void FNiagaraScriptVariableDetails::OnEndLibraryValueChanged()
```

AST · строки 542–559

```
544 Вызывает Variable->UpdateChangeId()
546 Если (TypeUtilityLibraryValue && ParameterEditorLibraryValue && CachedDetailBuilder.IsValid())
548   Объявляет — const TSharedPtr<IPropertyHandle> DefaultValueHandle = CachedDetailBuilder.Pin()->GetProperty("DefaultValueVariant", UNiagaraScriptVariable::StaticClass());
549   Вызывает DefaultValueHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
550   Вызывает DefaultValueHandle->NotifyFinishedChangingProperties()
553 Если (UNiagaraParameterDefinitions* OuterParameterDefinitions = Cast<UNiagaraParameterDefinitions>(Variable->GetOuter()))
555   Вызывает OuterParameterDefinitions->NotifyParameterDefinitionsChanged()
558 Вызывает OnEndValueChanged()
```

<a id="sym-381295"></a>

## FNiagaraScriptVariableDetails::OnLibraryValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 561 · function

```
void FNiagaraScriptVariableDetails::OnLibraryValueChanged()
```

AST · строки 561–590

```
563 Если (TypeUtilityLibraryValue && ParameterEditorLibraryValue && CachedDetailBuilder.IsValid())
565   Объявляет — const TSharedPtr<IPropertyHandle> DefaultValueHandle = CachedDetailBuilder.Pin()->GetProperty("DefaultValueVariant", UNiagaraScriptVariable::StaticClass());
566   Если (!ParameterEditorLibraryValue->CanChangeContinuously())
568     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ScriptVariableCustomization", "ChangeLibraryValue", "Change Default Value"));
569     Вызывает DefaultValueHandle->NotifyPreChange()
570     Вызывает Variable->Modify()
571     Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
572     Вызывает ParameterEditorLibraryValue->UpdateStructFromInternalValue(ParameterValue.ToSharedRef())
573     Вызывает Variable->SetDefaultValueData(ParameterValue->GetStructMemory())
575     Если (UNiagaraParameterDefinitions* OuterParameterDefinitions = Cast<UNiagaraParameterDefinitions>(Variable->GetOuter()))
577       Вызывает OuterParameterDefinitions->NotifyParameterDefinitionsChanged()
579     Вызывает DefaultValueHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
580     Вызывает DefaultValueHandle->NotifyFinishedChangingProperties()
582   Иначе
584     Вызывает DefaultValueHandle->NotifyPreChange()
585     Объявляет — TSharedPtr<FStructOnScope> ParameterValue = MakeShareable(new FStructOnScope(Variable->Variable.GetType().GetStruct()));
586     Вызывает ParameterEditorLibraryValue->UpdateStructFromInternalValue(ParameterValue.ToSharedRef())
587     Вызывает Variable->SetDefaultValueData(ParameterValue->GetStructMemory())
```

<a id="sym-381296"></a>

## FNiagaraScriptVariableDetails::GetLibrarySourcedDefaultModeInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 592 · function

```
int32 FNiagaraScriptVariableDetails::GetLibrarySourcedDefaultModeInitialValue() const
```

AST · строки 592–608

```
594 Выбор ветви — switch (Variable->DefaultMode)
595   Ветка ENiagaraDefaultMode::Value
596     Возвращает static_cast<int32>(ENiagaraLibrarySourceDefaultMode::Value)
598   Ветка ENiagaraDefaultMode::Binding
599     Возвращает static_cast<int32>(ENiagaraLibrarySourceDefaultMode::Binding)
601   Ветка ENiagaraDefaultMode::FailIfPreviouslyNotSet
602     Возвращает static_cast<int32>(ENiagaraLibrarySourceDefaultMode::FailIfPreviouslyNotSet)
604   Ветка default
605     Вызывает ensureMsgf(false, TEXT("Encountered invalid ENiagaraDefaultMode for definition sourced script variable!"))
606     Возвращает 0
```

<a id="sym-381297"></a>

## FNiagaraScriptVariableDetails::GetLibrarySynchronizedDefaultModeInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 610 · function

```
int32 FNiagaraScriptVariableDetails::GetLibrarySynchronizedDefaultModeInitialValue() const
```

AST · строки 610–634

```
612 Если (Variable->GetIsOverridingParameterDefinitionsDefaultValue() == false)
614   Возвращает static_cast<int32>(ENiagaraLibrarySynchronizedDefaultMode::Definition)
617 Выбор ветви — switch (Variable->DefaultMode)
618   Ветка ENiagaraDefaultMode::Value
619     Возвращает static_cast<int32>(ENiagaraLibrarySynchronizedDefaultMode::Value)
621   Ветка ENiagaraDefaultMode::Binding
622     Возвращает static_cast<int32>(ENiagaraLibrarySynchronizedDefaultMode::Binding)
624   Ветка ENiagaraDefaultMode::Custom
625     Возвращает static_cast<int32>(ENiagaraLibrarySynchronizedDefaultMode::Custom)
627   Ветка ENiagaraDefaultMode::FailIfPreviouslyNotSet
628     Возвращает static_cast<int32>(ENiagaraLibrarySynchronizedDefaultMode::FailIfPreviouslyNotSet)
630   Ветка default
631     Вызывает ensureMsgf(false, TEXT("Encountered invalid ENiagaraDefaultMode for definition linked script variable!"))
632     Возвращает 0
```

<a id="sym-381298"></a>

## FNiagaraScriptVariableDetails::OnLibrarySourceDefaultModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 636 · function

```
void FNiagaraScriptVariableDetails::OnLibrarySourceDefaultModeChanged(int32 InValue,ESelectInfo::Type InSelectInfo)
```

AST · строки 636–670

```
638 Если (CachedDetailBuilder.IsValid())
640   Объявляет — const TSharedPtr<IPropertyHandle> DefaultModeHandle = CachedDetailBuilder.Pin()->GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultMode), UNiagaraScriptVariable::StaticClass());
641   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ScriptVariableCustomization", "ChangeDefaultMode", "Change Default Mode"));
643   Вызывает Variable->Modify()
644   Вызывает DefaultModeHandle->NotifyPreChange()
646   Объявляет — const ENiagaraLibrarySourceDefaultMode LibraryDefaultMode = ENiagaraLibrarySourceDefaultMode(InValue);
647   Выбор ветви — switch (LibraryDefaultMode)
648     Ветка ENiagaraLibrarySourceDefaultMode::Value
649       Записывает в Variable->DefaultMode значение ENiagaraDefaultMode::Value
650       Выходит из ближайшего цикла или switch — break;
652     Ветка ENiagaraLibrarySourceDefaultMode::Binding
653       Записывает в Variable->DefaultMode значение ENiagaraDefaultMode::Binding
654       Выходит из ближайшего цикла или switch — break;
656     Ветка ENiagaraLibrarySourceDefaultMode::FailIfPreviouslyNotSet
657       Записывает в Variable->DefaultMode значение ENiagaraDefaultMode::FailIfPreviouslyNotSet
658       Выходит из ближайшего цикла или switch — break;
660     Ветка default
661       Вызывает ensureMsgf(false, TEXT("Encountered unknown ENiagaraLibrarySourceDefaultMode value!"))
662       Завершает вызов без значения
665   Вызывает DefaultModeHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
666   Вызывает DefaultModeHandle->NotifyFinishedChangingProperties()
668   Вызывает OnComboValueChanged()
```

<a id="sym-381299"></a>

## FNiagaraScriptVariableDetails::OnLibrarySynchronizedDefaultModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 672 · function

```
void FNiagaraScriptVariableDetails::OnLibrarySynchronizedDefaultModeChanged(int32 InValue,ESelectInfo::Type InSelectInfo)
```

AST · строки 672–720

```
674 Если (CachedDetailBuilder.IsValid())
676   Объявляет — const TSharedPtr<IPropertyHandle> DefaultModeHandle = CachedDetailBuilder.Pin()->GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultMode), UNiagaraScriptVariable::StaticClass());
677   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ScriptVariableCustomization", "ChangeLibraryDefaultMode", "Change Default Mode"));
679   Вызывает Variable->Modify()
680   Вызывает DefaultModeHandle->NotifyPreChange()
682   Объявляет — const ENiagaraLibrarySynchronizedDefaultMode LibraryDefaultMode = ENiagaraLibrarySynchronizedDefaultMode(InValue);
683   Выбор ветви — switch (LibraryDefaultMode)
684     Ветка ENiagaraLibrarySynchronizedDefaultMode::Definition
685       Вызывает Variable->SetIsOverridingParameterDefinitionsDefaultValue(false)
687       Вызывает FNiagaraStackGraphUtilities::SynchronizeVariableToLibraryAndApplyToGraph(Variable.Get())
688       Выходит из ближайшего цикла или switch — break;
690     Ветка ENiagaraLibrarySynchronizedDefaultMode::Value
691       Вызывает Variable->SetIsOverridingParameterDefinitionsDefaultValue(true)
692       Записывает в Variable->DefaultMode значение ENiagaraDefaultMode::Value
693       Выходит из ближайшего цикла или switch — break;
695     Ветка ENiagaraLibrarySynchronizedDefaultMode::Binding
696       Вызывает Variable->SetIsOverridingParameterDefinitionsDefaultValue(true)
697       Записывает в Variable->DefaultMode значение ENiagaraDefaultMode::Binding
698       Выходит из ближайшего цикла или switch — break;
700     Ветка ENiagaraLibrarySynchronizedDefaultMode::Custom
701       Вызывает Variable->SetIsOverridingParameterDefinitionsDefaultValue(true)
702       Записывает в Variable->DefaultMode значение ENiagaraDefaultMode::Custom
703       Выходит из ближайшего цикла или switch — break;
705     Ветка ENiagaraLibrarySynchronizedDefaultMode::FailIfPreviouslyNotSet
706       Вызывает Variable->SetIsOverridingParameterDefinitionsDefaultValue(true)
707       Записывает в Variable->DefaultMode значение ENiagaraDefaultMode::FailIfPreviouslyNotSet
708       Выходит из ближайшего цикла или switch — break;
710     Ветка default
711       Вызывает ensureMsgf(false, TEXT("Encountered unknown ENiagaraLibrarySynchronizedDefaultMode value!"))
712       Завершает вызов без значения
715   Вызывает DefaultModeHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
716   Вызывает DefaultModeHandle->NotifyFinishedChangingProperties()
718   Вызывает OnComboValueChanged()
```

<a id="sym-381300"></a>

## FNiagaraScriptVariableHierarchyDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 722 · function

```
TSharedRef<IDetailCustomization> FNiagaraScriptVariableHierarchyDetails::MakeInstance()
```

AST · строки 722–725

```
724 Возвращает MakeShared<FNiagaraScriptVariableHierarchyDetails>()
```

<a id="sym-381301"></a>

## FNiagaraScriptVariableHierarchyDetails::FNiagaraScriptVariableHierarchyDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 727 · function

```
FNiagaraScriptVariableHierarchyDetails::FNiagaraScriptVariableHierarchyDetails()
```

AST · строки 727–729

```
728 Пустое тело функции.
```

<a id="sym-381302"></a>

## FNiagaraScriptVariableHierarchyDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.cpp, строка 731 · function

```
void FNiagaraScriptVariableHierarchyDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 731–771

```
733 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
734 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
736 Если (ObjectsCustomized.Num() != 1)
739   Завершает вызов без значения
741 Если (!ObjectsCustomized[0]->IsA<UNiagaraScriptVariable>())
743   Завершает вызов без значения
746 Объявляет — UNiagaraScriptVariable* Variable = Cast<UNiagaraScriptVariable>(ObjectsCustomized[0].Get());
747 Если (Variable == nullptr)
749   Завершает вызов без значения
752 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultMode))
753 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultBinding))
755 Вызывает DetailBuilder.HideProperty("DefaultValueVariant", UNiagaraScriptVariable::StaticClass())
757 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.DisplayUnit))
758 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.bAdvancedDisplay))
759 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.bOverrideColor))
760 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.bEnableBoolOverride))
761 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.bInlineEditConditionToggle))
762 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.EditCondition))
763 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.VisibleCondition))
764 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.PropertyMetaData))
765 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.bDisplayInOverviewStack))
766 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterSortPriority))
767 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterEnumOverrides))
768 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterColorOverride))
769 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.InlineParameterBoolOverride))
770 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata.AlternateAliases))
```

<a id="sym-381303"></a>

## FNiagaraScriptVariableDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 50 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraScriptVariableDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0382.md#sym-381274)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-381304"></a>

## FNiagaraScriptVariableDetails::~FNiagaraScriptVariableDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 52 · prototype

```
FNiagaraScriptVariableDetails::~FNiagaraScriptVariableDetails()
```

[Разбор связанной реализации](symbols-0382.md#sym-381276)

<a id="sym-381305"></a>

## FNiagaraScriptVariableDetails::FNiagaraScriptVariableDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 53 · prototype

```
FNiagaraScriptVariableDetails::FNiagaraScriptVariableDetails()
```

[Разбор связанной реализации](symbols-0382.md#sym-381275)

<a id="sym-381306"></a>

## FNiagaraScriptVariableDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 56 · prototype

```
void FNiagaraScriptVariableDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381281)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-381307"></a>

## FNiagaraScriptVariableDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 57 · prototype

```
void FNiagaraScriptVariableDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381280)

<a id="sym-381308"></a>

## FNiagaraScriptVariableDetails::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 60 · prototype

```
void FNiagaraScriptVariableDetails::Refresh()
```

[Разбор связанной реализации](symbols-0382.md#sym-381279)

Комментарий исходника

```
Fully regenerates the details view.
```

<a id="sym-381309"></a>

## FNiagaraScriptVariableDetails::CustomizeDetailsGenericScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 63 · prototype

```
void FNiagaraScriptVariableDetails::CustomizeDetailsGenericScriptVariable(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381282)

<a id="sym-381310"></a>

## FNiagaraScriptVariableDetails::CustomizeDetailsStaticSwitchScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 64 · prototype

```
void FNiagaraScriptVariableDetails::CustomizeDetailsStaticSwitchScriptVariable(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381283)

<a id="sym-381311"></a>

## FNiagaraScriptVariableDetails::CustomizeDetailsParameterDefinitionsSynchronizedScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 65 · prototype

```
void FNiagaraScriptVariableDetails::CustomizeDetailsParameterDefinitionsSynchronizedScriptVariable(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381284)

<a id="sym-381312"></a>

## FNiagaraScriptVariableDetails::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 67 · prototype

```
void FNiagaraScriptVariableDetails::OnGraphChanged(const FEdGraphEditAction & EdGraphEditAction,TWeakObjectPtr<class UNiagaraScriptVariable> ScriptVariable)
```

[Разбор связанной реализации](symbols-0382.md#sym-381285)

<a id="sym-381313"></a>

## FNiagaraScriptVariableDetails::AddGraphDefaultValueCustomRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 69 · prototype

```
void FNiagaraScriptVariableDetails::AddGraphDefaultValueCustomRow(IDetailCategoryBuilder & CategoryBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381286)

<a id="sym-381314"></a>

## FNiagaraScriptVariableDetails::AddLibraryDefaultValueCustomRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 70 · prototype

```
void FNiagaraScriptVariableDetails::AddLibraryDefaultValueCustomRow(IDetailCategoryBuilder & CategoryBuilder,bool bInLibraryAsset)
```

[Разбор связанной реализации](symbols-0382.md#sym-381287)

<a id="sym-381315"></a>

## FNiagaraScriptVariableDetails::OnComboValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 72 · prototype

```
void FNiagaraScriptVariableDetails::OnComboValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381288)

<a id="sym-381316"></a>

## FNiagaraScriptVariableDetails::OnBeginValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 73 · prototype

```
void FNiagaraScriptVariableDetails::OnBeginValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381290)

<a id="sym-381317"></a>

## FNiagaraScriptVariableDetails::OnEndValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 74 · prototype

```
void FNiagaraScriptVariableDetails::OnEndValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381291)

<a id="sym-381318"></a>

## FNiagaraScriptVariableDetails::OnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 75 · prototype

```
void FNiagaraScriptVariableDetails::OnValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381289)

<a id="sym-381319"></a>

## FNiagaraScriptVariableDetails::OnStaticSwitchValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 77 · prototype

```
void FNiagaraScriptVariableDetails::OnStaticSwitchValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381292)

<a id="sym-381320"></a>

## FNiagaraScriptVariableDetails::OnBeginLibraryValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 79 · prototype

```
void FNiagaraScriptVariableDetails::OnBeginLibraryValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381293)

<a id="sym-381321"></a>

## FNiagaraScriptVariableDetails::OnEndLibraryValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 80 · prototype

```
void FNiagaraScriptVariableDetails::OnEndLibraryValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381294)

<a id="sym-381322"></a>

## FNiagaraScriptVariableDetails::OnLibraryValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 81 · prototype

```
void FNiagaraScriptVariableDetails::OnLibraryValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381295)

<a id="sym-381323"></a>

## FNiagaraScriptVariableDetails::GetLibraryDefaultModeValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 83 · function

```
int32 FNiagaraScriptVariableDetails::GetLibraryDefaultModeValue() const
```

AST · строки 83–83

```
83 Возвращает LibraryDefaultModeValue
```

<a id="sym-381324"></a>

## FNiagaraScriptVariableDetails::GetLibrarySourcedDefaultModeInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 84 · prototype

```
int32 FNiagaraScriptVariableDetails::GetLibrarySourcedDefaultModeInitialValue() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381296)

<a id="sym-381325"></a>

## FNiagaraScriptVariableDetails::GetLibrarySynchronizedDefaultModeInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 85 · prototype

```
int32 FNiagaraScriptVariableDetails::GetLibrarySynchronizedDefaultModeInitialValue() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381297)

<a id="sym-381326"></a>

## FNiagaraScriptVariableDetails::OnLibrarySourceDefaultModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 86 · prototype

```
void FNiagaraScriptVariableDetails::OnLibrarySourceDefaultModeChanged(int32 InValue,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0382.md#sym-381298)

<a id="sym-381327"></a>

## FNiagaraScriptVariableDetails::OnLibrarySynchronizedDefaultModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 87 · prototype

```
void FNiagaraScriptVariableDetails::OnLibrarySynchronizedDefaultModeChanged(int32 InValue,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0382.md#sym-381299)

<a id="sym-381328"></a>

## FNiagaraScriptVariableDetails::CanEditCustomDefaultModeRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 89 · prototype

```
bool FNiagaraScriptVariableDetails::CanEditCustomDefaultModeRow(bool bVParameterDefinitionsScriptVar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-381329"></a>

## FNiagaraScriptVariableDetails::CanEditCustomValueRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 90 · prototype

```
bool FNiagaraScriptVariableDetails::CanEditCustomValueRow(bool bParameterDefinitionsScriptVar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-381330"></a>

## FNiagaraScriptVariableDetails::GetAnyDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 92 · prototype

```
UEdGraphPin * FNiagaraScriptVariableDetails::GetAnyDefaultPin()
```

[Разбор связанной реализации](symbols-0382.md#sym-381277)

<a id="sym-381331"></a>

## FNiagaraScriptVariableDetails::GetDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 93 · prototype

```
TArray<UEdGraphPin * > FNiagaraScriptVariableDetails::GetDefaultPins()
```

[Разбор связанной реализации](symbols-0382.md#sym-381278)

<a id="sym-381332"></a>

## FNiagaraScriptVariableHierarchyDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 126 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraScriptVariableHierarchyDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0382.md#sym-381300)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-381333"></a>

## FNiagaraScriptVariableHierarchyDetails::FNiagaraScriptVariableHierarchyDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 128 · prototype

```
FNiagaraScriptVariableHierarchyDetails::FNiagaraScriptVariableHierarchyDetails()
```

[Разбор связанной реализации](symbols-0382.md#sym-381301)

<a id="sym-381334"></a>

## FNiagaraScriptVariableHierarchyDetails::~FNiagaraScriptVariableHierarchyDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 129 · prototype

```
FNiagaraScriptVariableHierarchyDetails::~FNiagaraScriptVariableHierarchyDetails()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-381335"></a>

## FNiagaraScriptVariableHierarchyDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraScriptVariableCustomization.h, строка 132 · prototype

```
void FNiagaraScriptVariableHierarchyDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381302)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-381336"></a>

## FNiagaraSimulationStageGenericCustomization::~FNiagaraSimulationStageGenericCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.cpp, строка 26 · function

```
FNiagaraSimulationStageGenericCustomization::~FNiagaraSimulationStageGenericCustomization()
```

AST · строки 26–32

```
28 Если (UNiagaraSimulationStageGeneric* SimStage = WeakSimStage.Get())
30   Вызывает SimStage->OnChanged().RemoveAll(this)
```

<a id="sym-381337"></a>

## FNiagaraSimulationStageGenericCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.cpp, строка 34 · function

```
TSharedRef<IDetailCustomization> FNiagaraSimulationStageGenericCustomization::MakeInstance()
```

AST · строки 34–37

```
36 Возвращает MakeShareable(new FNiagaraSimulationStageGenericCustomization())
```

<a id="sym-381338"></a>

## FNiagaraSimulationStageGenericCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.cpp, строка 39 · function

```
void FNiagaraSimulationStageGenericCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 39–43

```
41 Записывает в WeakDetailBuilder значение DetailBuilder
42 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-381339"></a>

## FNiagaraSimulationStageGenericCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.cpp, строка 45 · function

```
void FNiagaraSimulationStageGenericCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 45–133

```
48 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
49 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
50 Если (ObjectsCustomized.Num() != 1 || !ObjectsCustomized[0]->IsA<UNiagaraSimulationStageGeneric>())
52   Завершает вызов без значения
55 Объявляет — UNiagaraSimulationStageGeneric* SimStage = CastChecked<UNiagaraSimulationStageGeneric>(ObjectsCustomized[0]);
56 Записывает в WeakSimStage значение SimStage
58 Вызывает SimStage->OnChanged().AddRaw(this, &FNiagaraSimulationStageGenericCustomization::OnPropertyChanged)
60 Объявляет — static const FName NAME_SimulationStage = TEXT("Simulation Stage");
61 Объявляет — static const FName NAME_ParticleParameters = TEXT("Particle Parameters");
62 Объявляет — static const FName NAME_DataInterfaceParameters = TEXT("DataInterface Parameters");
63 Объявляет — static const FName NAME_DirectSetParameters = TEXT("Direct Set Parameters");
64 Объявляет — static const FName NAME_DispatchParameters = TEXT("Dispatch Parameters");
65 Объявляет — IDetailCategoryBuilder& SimStageCategory = DetailBuilder.EditCategory(NAME_SimulationStage);
66 Объявляет — IDetailCategoryBuilder& ParticleStageCategory = DetailBuilder.EditCategory(NAME_ParticleParameters);
67 Объявляет — IDetailCategoryBuilder& DataInterfaceStageCategory = DetailBuilder.EditCategory(NAME_DataInterfaceParameters);
68 Объявляет — IDetailCategoryBuilder& DirectSetStageCategory = DetailBuilder.EditCategory(NAME_DirectSetParameters);
69 Объявляет — IDetailCategoryBuilder& DispatchParametersCategory = DetailBuilder.EditCategory(NAME_DispatchParameters);
72 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
73 Вызывает SimStageCategory.GetDefaultProperties(CategoryProperties)
74 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : CategoryProperties)
76   Объявляет — const FName PropertyName = PropertyHandle->GetProperty() ? PropertyHandle->GetProperty()->GetFName() : NAME_None;
77   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageBase, SimulationStageName))
79     Вызывает SimStageCategory.AddProperty(PropertyHandle)
81   Иначе
83     Вызывает DetailBuilder.HideProperty(PropertyHandle)
88 Вызывает SimStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, EnabledBinding)))
89 Вызывает SimStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, IterationSource)))
90 Вызывает SimStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, NumIterations)))
91 Вызывает SimStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, ExecuteBehavior)))
94 Выбор ветви — switch (SimStage->IterationSource)
96   Ветка ENiagaraIterationSource::Particles
98     Вызывает ParticleStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, bDisablePartialParticleUpdate)))
100     Вызывает ParticleStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, bParticleIterationStateEnabled)))
101     Если (SimStage->bParticleIterationStateEnabled)
103       Вызывает ParticleStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, ParticleIterationStateBinding)))
104       Вызывает ParticleStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, ParticleIterationStateRange)))
106     Выходит из ближайшего цикла или switch — break;
108   Ветка ENiagaraIterationSource::DataInterface
110     Вызывает DataInterfaceStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, DataInterface)))
111     Вызывает DataInterfaceStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, bGpuDispatchForceLinear)))
112     Выходит из ближайшего цикла или switch — break;
114   Ветка ENiagaraIterationSource::DirectSet
116     Вызывает DirectSetStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, DirectDispatchType)))
117     Вызывает DirectSetStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, DirectDispatchElementType)))
118     Вызывает DirectSetStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, ElementCountX)))
119     Вызывает DirectSetStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, ElementCountY)))
120     Вызывает DirectSetStageCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, ElementCountZ)))
121     Выходит из ближайшего цикла или switch — break;
126 Вызывает DispatchParametersCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, bOverrideGpuDispatchNumThreads)))
127 Если (SimStage->bOverrideGpuDispatchNumThreads)
129   Вызывает DispatchParametersCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, OverrideGpuDispatchNumThreadsX)))
130   Вызывает DispatchParametersCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, OverrideGpuDispatchNumThreadsY)))
131   Вызывает DispatchParametersCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraSimulationStageGeneric, OverrideGpuDispatchNumThreadsZ)))
```

<a id="sym-381340"></a>

## FNiagaraSimulationStageGenericCustomization::OnPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.cpp, строка 135 · function

```
void FNiagaraSimulationStageGenericCustomization::OnPropertyChanged()
```

AST · строки 135–141

```
137 Если (IDetailLayoutBuilder* DetailBuilder = WeakDetailBuilder.Pin().Get() )
139   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-381341"></a>

## FNiagaraSimulationStageGenericCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraSimulationStageGenericCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0382.md#sym-381337)

<a id="sym-381342"></a>

## FNiagaraSimulationStageGenericCustomization::~FNiagaraSimulationStageGenericCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.h, строка 23 · prototype

```
FNiagaraSimulationStageGenericCustomization::~FNiagaraSimulationStageGenericCustomization()
```

[Разбор связанной реализации](symbols-0382.md#sym-381336)

<a id="sym-381343"></a>

## FNiagaraSimulationStageGenericCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.h, строка 26 · prototype

```
void FNiagaraSimulationStageGenericCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381338)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-381344"></a>

## FNiagaraSimulationStageGenericCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.h, строка 27 · prototype

```
void FNiagaraSimulationStageGenericCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381339)

<a id="sym-381345"></a>

## FNiagaraSimulationStageGenericCustomization::OnPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraSimulationStageCustomization.h, строка 30 · prototype

```
void FNiagaraSimulationStageGenericCustomization::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381340)

<a id="sym-381346"></a>

## FNiagaraStaticSwitchNodeDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FNiagaraStaticSwitchNodeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FNiagaraStaticSwitchNodeDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable(new FNiagaraStaticSwitchNodeDetails)
```

<a id="sym-381347"></a>

## FNiagaraStaticSwitchNodeDetails::FNiagaraStaticSwitchNodeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 30 · function

```
FNiagaraStaticSwitchNodeDetails::FNiagaraStaticSwitchNodeDetails()
```

AST · строки 30–50

```
32 Вызывает DropdownOptions.Add(MakeShareable(new SwitchDropdownOption("Bool")))
33 Вызывает DropdownOptions.Add(MakeShareable(new SwitchDropdownOption("Bool Constant")))
34 Вызывает DropdownOptions.Add(MakeShareable(new SwitchDropdownOption("Integer")))
35 Вызывает DropdownOptions.Add(MakeShareable(new SwitchDropdownOption("Integer Constant")))
36 Вызывает DropdownOptions.Add(MakeShareable(new SwitchDropdownOption("Enum Constant")))
39 Объявляет — TSet<UEnum*> FoundEnums;
40 Объявляет — TArray<FNiagaraTypeDefinition> ParameterTypes;
41 Вызывает FNiagaraEditorUtilities::GetAllowedParameterTypes(ParameterTypes)
42 Перебор — for (FNiagaraTypeDefinition Type : ParameterTypes)
44   Если (Type.IsEnum() && !FoundEnums.Contains(Type.GetEnum()))
46     Вызывает DropdownOptions.Add(MakeShareable(new SwitchDropdownOption(Type.GetEnum()->GetName(), Type.GetEnum())))
47     Вызывает FoundEnums.Add(Type.GetEnum())
```

<a id="sym-381348"></a>

## FNiagaraStaticSwitchNodeDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 52 · function

```
void FNiagaraStaticSwitchNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 52–263

```
54 Записывает в SwitchTypeDataProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraNodeStaticSwitch, SwitchTypeData))
56 Объявляет — static const FName SwitchCategoryName = TEXT("Static Switch");
57 Объявляет — static const FName SwitchHiddenCategoryName = TEXT("HiddenMetaData");
59 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
60 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
61 Если (ObjectsCustomized.Num() == 1 && ObjectsCustomized[0]->IsA<UNiagaraNodeStaticSwitch>())
63   Записывает в Node значение CastChecked<UNiagaraNodeStaticSwitch>(ObjectsCustomized[0].Get())
65   Объявляет — FNiagaraTypeDefinition TypeDefOnNode = Node->GetInputType();
68   Если (TypeDefOnNode.IsEnum())
70     Объявляет — bool bFoundAlready = false;
71     Перебор — for (TSharedPtr<SwitchDropdownOption>& Option : DropdownOptions)
73       Если (Option->Enum == TypeDefOnNode.GetEnum())
74         Записывает в bFoundAlready значение true
77     Если (!bFoundAlready)
78       Вызывает DropdownOptions.Add(MakeShareable(new SwitchDropdownOption(TypeDefOnNode.GetEnum()->GetName(), TypeDefOnNode.GetEnum())))
80   Вызывает UpdateSelectionFromNode()
82   Вызывает DetailBuilder.EditCategory(SwitchHiddenCategoryName).SetCategoryVisibility(false)
84   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(SwitchCategoryName);
85   Объявляет — FDetailWidgetRow& NameWidget = CategoryBuilder.AddCustomRow(LOCTEXT("NiagaraSwitchNodeNameFilterText", "Input parameter name"));
86   Объявляет — FDetailWidgetRow& DropdownWidget = CategoryBuilder.AddCustomRow(LOCTEXT("NiagaraSwitchNodeTypeFilterText", "Input parameter type"));
87   Объявляет — FDetailWidgetRow& DefaultValueOption = CategoryBuilder.AddCustomRow(LOCTEXT("NiagaraSwitchNodeDefaultFilterText", "Default value"));
88   Объявляет — FDetailWidgetRow& ExternalPinOption = CategoryBuilder.AddCustomRow(LOCTEXT("NiagaraSwitchNodeExteranPinText", "Create Pin"));
89   Объявляет — FDetailWidgetRow& ConstantSelection = CategoryBuilder.AddCustomRow(LOCTEXT("NiagaraSwitchNodeConstantFilterText", "Compiler constant"));
92   Операция — NameWidget .NameContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(LOCTEXT("NiagaraSwitchNodeNameText", "Input parameter name")) ] ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(SEditableTextBox) .Text(this, &FNiagaraStaticSwitchNodeDetails::GetParameterNameText) .IsEnabled(this, &FNiagaraStaticSwitchNodeDetails::GetDefaultOptionEnabled) .ToolTipText(LOCTEXT("NiagaraSwitchNodeNameTooltip", "This is the name of the parameter that is exposed to the user calling this function graph.")) .OnTextCommitted(this, &FNiagaraStaticSwitchNodeDetails::OnParameterNameCommited) .OnVerifyTextChanged(this, &FNiagaraStaticSwitchNodeDetails::OnVerifyParameterNameChanged) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) ] ]
119   Операция — DropdownWidget .NameContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(LOCTEXT("NiagaraSwitchNodeTypeText", "Static switch type")) ] ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(FMargin(0.0f, 2.0f)) [ SNew(SComboBox<TSharedPtr<SwitchDropdownOption>>) .OptionsSource(&DropdownOptions) .OnSelectionChanged(this, &FNiagaraStaticSwitchNodeDetails::OnSelectionChanged) .OnGenerateWidget(this, &FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption) .InitiallySelectedItem(SelectedDropdownItem) [ SNew(STextBlock) .Margin(FMargin(0.0f, 2.0f)) .Text(this, &FNiagaraStaticSwitchNodeDetails::GetDropdownItemLabel) ] ] ]
151   Операция — DefaultValueOption .NameContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(STextBlock) .IsEnabled(this, &FNiagaraStaticSwitchNodeDetails::GetDefaultOptionEnabled) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(LOCTEXT("NiagaraSwitchNodeDefaultOptionText", "Default value")) ] ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(SWidgetSwitcher) .IsEnabled(this, &FNiagaraStaticSwitchNodeDetails::GetDefaultOptionEnabled) .WidgetIndex(this, &FNiagaraStaticSwitchNodeDetails::GetDefaultWidgetIndex) + SWidgetSwitcher::Slot() [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return GetSwitchDefaultValue().Get(0) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &FNiagaraStaticSwitchNodeDetails::DefaultBoolValueCommitted) ] + SWidgetSwitcher::Slot() [ SNew(SNumericEntryBox<int32>) .AllowSpin(false) .MinValue(0) .MaxValue(99) .Value(this, &FNiagaraStaticSwitchNodeDetails::GetSwitchDefaultValue) .OnValueCommitted(this, &FNiagaraStaticSwitchNodeDetails::DefaultIntValueCommitted) ] + SWidgetSwitcher::Slot() [ SNew(SComboBox<TSharedPtr<DefaultEnumOption>>) .OptionsSource(&DefaultEnumDropdownOptions) .OnSelectionChanged(this, &FNiagaraStaticSwitchNodeDetails::OnSelectionChanged) .OnGenerateWidget(this, &FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption) .InitiallySelectedItem(SelectedDefaultValue) [ SNew(STextBlock) .Margin(FMargin(0.0f, 2.0f)) .Text(this, &FNiagaraStaticSwitchNodeDetails::GetDefaultSelectionItemLabel) ] ] ] ]
205   Операция — ExternalPinOption.NameContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(STextBlock) .IsEnabled(this, &FNiagaraStaticSwitchNodeDetails::GetExposeAsPinEnabled) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(LOCTEXT("NiagaraSwitchNodeExposeAsPinText", "Expose As Pin")) ] ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return GetIsPinExposed() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &FNiagaraStaticSwitchNodeDetails::ExposeAsPinCommitted) ] ]
227   Операция — ConstantSelection .NameContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(STextBlock) .IsEnabled(this, &FNiagaraStaticSwitchNodeDetails::IsConstantSelection) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(LOCTEXT("NiagaraSwitchNodeConstantText", "Compiler constant")) ] ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(FMargin(0.0f, 2.0f)) [ SNew(SComboBox<TSharedPtr<ConstantDropdownOption>>) .IsEnabled(this, &FNiagaraStaticSwitchNodeDetails::IsConstantSelection) .OptionsSource(&ConstantOptions) .OnSelectionChanged(this, &FNiagaraStaticSwitchNodeDetails::OnSelectionChanged) .OnGenerateWidget(this, &FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption) .InitiallySelectedItem(SelectedConstantItem) [ SNew(STextBlock) .Margin(FMargin(0.0f, 2.0f)) .Text(this, &FNiagaraStaticSwitchNodeDetails::GetConstantSelectionItemLabel) ] ] ]
261   Вызывает RefreshDropdownValues()
```

<a id="sym-381349"></a>

## FNiagaraStaticSwitchNodeDetails::CustomizeDetails::__anon161bcf9d0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 175 · function

```
FNiagaraStaticSwitchNodeDetails::CustomizeDetails::__anon161bcf9d0102()
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [this]
175 Возвращает GetSwitchDefaultValue().Get(0) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-381350"></a>

## FNiagaraStaticSwitchNodeDetails::CustomizeDetails::__anon161bcf9d0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 222 · function

```
FNiagaraStaticSwitchNodeDetails::CustomizeDetails::__anon161bcf9d0202()
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — [this]
222 Возвращает GetIsPinExposed() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-381351"></a>

## FNiagaraStaticSwitchNodeDetails::GetDefaultWidgetIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 265 · function

```
int32 FNiagaraStaticSwitchNodeDetails::GetDefaultWidgetIndex() const
```

AST · строки 265–273

```
267 Если (!Node.IsValid())
269   Возвращает 0
271 Объявляет — ENiagaraStaticSwitchType Type = Node->SwitchTypeData.SwitchType;
272 Возвращает Type == ENiagaraStaticSwitchType::Bool ? 0 : (Type == ENiagaraStaticSwitchType::Integer ? 1 : 2)
```

<a id="sym-381352"></a>

## FNiagaraStaticSwitchNodeDetails::GetSwitchDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 275 · function

```
TOptional<int32> FNiagaraStaticSwitchNodeDetails::GetSwitchDefaultValue() const
```

AST · строки 275–279

```
277 Объявляет — UNiagaraScriptVariable* ScriptVar = GetSwitchParameterScriptVar();
278 Возвращает ScriptVar ? TOptional<int32>(ScriptVar->GetStaticSwitchDefaultValue()) : TOptional<int32>()
```

<a id="sym-381353"></a>

## FNiagaraStaticSwitchNodeDetails::DefaultIntValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 281 · function

```
void FNiagaraStaticSwitchNodeDetails::DefaultIntValueCommitted(int32 Value,ETextCommit::Type CommitInfo)
```

AST · строки 281–292

```
283 Объявляет — UNiagaraScriptVariable* ScriptVar = GetSwitchParameterScriptVar();
284 Если (ScriptVar)
286   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetStaticSwitchIntValue ", "Set Static Switch Int Value"));
287   Вызывает ScriptVar->Modify()
289   Вызывает ScriptVar->SetStaticSwitchDefaultValue(Value)
290   Вызывает SetSwitchParameterMetadata(ScriptVar->Metadata)
```

<a id="sym-381354"></a>

## FNiagaraStaticSwitchNodeDetails::DefaultBoolValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 294 · function

```
void FNiagaraStaticSwitchNodeDetails::DefaultBoolValueCommitted(ECheckBoxState NewState)
```

AST · строки 294–305

```
296 Объявляет — UNiagaraScriptVariable* ScriptVar = GetSwitchParameterScriptVar();
297 Если (ScriptVar)
299   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetStaticSwitchBoolValue ", "Set Static Switch Bool Value"));
300   Вызывает ScriptVar->Modify()
302   Вызывает ScriptVar->SetStaticSwitchDefaultValue((NewState == ECheckBoxState::Checked) ? 1 : 0)
303   Вызывает SetSwitchParameterMetadata(ScriptVar->Metadata)
```

<a id="sym-381355"></a>

## FNiagaraStaticSwitchNodeDetails::ExposeAsPinCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 308 · function

```
void FNiagaraStaticSwitchNodeDetails::ExposeAsPinCommitted(ECheckBoxState NewState)
```

AST · строки 308–321

```
310 Если (Node.IsValid())
312   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetStaticSwitchExposed", "Set Static Switch Exposed"));
313   Вызывает Node->Modify()
314   Записывает в Node->SwitchTypeData.bExposeAsPin значение (NewState == ECheckBoxState::Checked)
316   Если (SwitchTypeDataProperty.IsValid())
318     Вызывает SwitchTypeDataProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-381356"></a>

## FNiagaraStaticSwitchNodeDetails::GetIsPinExposed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 323 · function

```
bool FNiagaraStaticSwitchNodeDetails::GetIsPinExposed() const
```

AST · строки 323–330

```
325 Если (Node.IsValid())
327   Возвращает Node->SwitchTypeData.bExposeAsPin
329 Возвращает false
```

<a id="sym-381357"></a>

## FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 332 · function

```
TSharedRef<SWidget> FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption(TSharedPtr<SwitchDropdownOption> InOption)
```

AST · строки 332–335

```
334 Возвращает SNew(STextBlock).Text(FText::FromString(*InOption->Name))
```

<a id="sym-381358"></a>

## FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 337 · function

```
TSharedRef<SWidget> FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption(TSharedPtr<DefaultEnumOption> InOption)
```

AST · строки 337–340

```
339 Возвращает SNew(STextBlock).Text(InOption->DisplayName)
```

<a id="sym-381359"></a>

## FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 342 · function

```
TSharedRef<SWidget> FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption(TSharedPtr<ConstantDropdownOption> InOption)
```

AST · строки 342–347

```
344 Возвращает SNew(STextBlock) .Text(InOption->DisplayName) .ToolTipText(InOption->Tooltip)
```

<a id="sym-381360"></a>

## FNiagaraStaticSwitchNodeDetails::GetConstantSelectionItemLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 349 · function

```
FText FNiagaraStaticSwitchNodeDetails::GetConstantSelectionItemLabel() const
```

AST · строки 349–357

```
351 Если (SelectedConstantItem.IsValid())
353   Возвращает SelectedConstantItem->DisplayName
356 Возвращает LOCTEXT("InvalidNiagaraStaticSwitchNodeComboEntryText", "<Invalid selection>")
```

<a id="sym-381361"></a>

## FNiagaraStaticSwitchNodeDetails::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 359 · function

```
void FNiagaraStaticSwitchNodeDetails::OnSelectionChanged(TSharedPtr<DefaultEnumOption> NewValue,ESelectInfo::Type)
```

AST · строки 359–383

```
361 Записывает в SelectedDefaultValue значение NewValue
362 Объявляет — UNiagaraScriptVariable* ScriptVar = GetSwitchParameterScriptVar();
363 Если (!SelectedDefaultValue.IsValid() || !ScriptVar)
365   Завершает вызов без значения
368 Объявляет — UEnum* Enum = Node->SwitchTypeData.Enum;
369 Если (!Enum)
371   Завершает вызов без значения
374 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetStaticSwitchDefaultValue", "Set Static Switch Default Value"));
375 Вызывает ScriptVar->Modify()
377 Вызывает ScriptVar->SetStaticSwitchDefaultValue(SelectedDefaultValue->EnumIndex)
378 Вызывает SetSwitchParameterMetadata(ScriptVar->Metadata)
379 Если (SwitchTypeDataProperty.IsValid())
381   Вызывает SwitchTypeDataProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-381362"></a>

## FNiagaraStaticSwitchNodeDetails::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 385 · function

```
void FNiagaraStaticSwitchNodeDetails::OnSelectionChanged(TSharedPtr<SwitchDropdownOption> NewValue,ESelectInfo::Type)
```

AST · строки 385–421

```
387 Записывает в SelectedDropdownItem значение NewValue
388 Если (!SelectedDropdownItem.IsValid() || !Node.IsValid())
390   Завершает вызов без значения
393 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetStaticSwitchType", "Set Static Switch Type"));
394 Вызывает Node->Modify()
396 Объявляет — FNiagaraTypeDefinition OldType = Node->GetInputType();
397 Записывает в Node->SwitchTypeData.Enum значение nullptr
398 Записывает в Node->SwitchTypeData.SwitchConstant значение NAME_None
399 Если (SelectedDropdownItem == DropdownOptions[0] || SelectedDropdownItem == DropdownOptions[1])
401   Записывает в Node->SwitchTypeData.SwitchType значение ENiagaraStaticSwitchType::Bool
403 Иначе
403   Если (SelectedDropdownItem == DropdownOptions[2] || SelectedDropdownItem == DropdownOptions[3])
405     Записывает в Node->SwitchTypeData.SwitchType значение ENiagaraStaticSwitchType::Integer
407   Иначе
409     Записывает в Node->SwitchTypeData.SwitchType значение ENiagaraStaticSwitchType::Enum
410     Если (!IsConstantSelection())
412       Записывает в Node->SwitchTypeData.Enum значение SelectedDropdownItem->Enum
415 Вызывает RefreshDropdownValues()
416 Вызывает Node->OnSwitchParameterTypeChanged(OldType)
417 Если (SwitchTypeDataProperty.IsValid())
419   Вызывает SwitchTypeDataProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-381363"></a>

## FNiagaraStaticSwitchNodeDetails::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 423 · function

```
void FNiagaraStaticSwitchNodeDetails::OnSelectionChanged(TSharedPtr<ConstantDropdownOption> NewValue,ESelectInfo::Type)
```

AST · строки 423–450

```
425 Записывает в SelectedConstantItem значение NewValue
426 Если (!NewValue.IsValid() || !Node.IsValid())
428   Завершает вызов без значения
431 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetStaticSwitchCompilerConstant", "Set Static Switch Compiler Constant"));
432 Вызывает Node->Modify()
434 Записывает в Node->SwitchTypeData.SwitchConstant значение NewValue->Constant.GetName()
437 Если (SelectedDropdownItem == DropdownOptions[4])
439   Записывает в Node->SwitchTypeData.Enum значение NewValue->Constant.GetType().GetEnum()
441 Иначе
443   Записывает в Node->SwitchTypeData.Enum значение nullptr
445 Вызывает Node->RefreshFromExternalChanges()
446 Если (SwitchTypeDataProperty.IsValid())
448   Вызывает SwitchTypeDataProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-381364"></a>

## FNiagaraStaticSwitchNodeDetails::GetDropdownItemLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 452 · function

```
FText FNiagaraStaticSwitchNodeDetails::GetDropdownItemLabel() const
```

AST · строки 452–460

```
454 Если (SelectedDropdownItem.IsValid())
456   Возвращает FText::FromString(*SelectedDropdownItem->Name)
459 Возвращает LOCTEXT("InvalidNiagaraStaticSwitchNodeComboEntryText", "<Invalid selection>")
```

<a id="sym-381365"></a>

## FNiagaraStaticSwitchNodeDetails::GetDefaultSelectionItemLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 462 · function

```
FText FNiagaraStaticSwitchNodeDetails::GetDefaultSelectionItemLabel() const
```

AST · строки 462–470

```
464 Если (SelectedDefaultValue.IsValid())
466   Возвращает SelectedDefaultValue->DisplayName
469 Возвращает LOCTEXT("InvalidNiagaraStaticSwitchNodeComboEntryText", "<Invalid selection>")
```

<a id="sym-381366"></a>

## FNiagaraStaticSwitchNodeDetails::RefreshDropdownValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 472 · function

```
void FNiagaraStaticSwitchNodeDetails::RefreshDropdownValues()
```

AST · строки 472–546

```
474 Если (!Node.IsValid())
476   Завершает вызов без значения
480 Объявляет — ENiagaraStaticSwitchType SwitchType = Node->SwitchTypeData.SwitchType;
481 Если (IsConstantSelection())
483   Вызывает ConstantOptions.Empty()
484   Вызывает SelectedConstantItem.Reset()
486   Объявляет — TArray<FNiagaraVariable> AllConstants;
487   Вызывает AllConstants.Append(FNiagaraConstants::GetStaticSwitchConstants())
489   Перебор — for (const FNiagaraVariable& Var : AllConstants)
491     Объявляет — FText DisplayName = FText::FromName(Var.GetName());
492     Объявляет — FText Tooltip = FNiagaraConstants::GetEngineConstantDescription(Var);
493     Если ((SwitchType == ENiagaraStaticSwitchType::Bool && Var.GetType() == FNiagaraTypeDefinition::GetBoolDef()) || (SwitchType == ENiagaraStaticSwitchType::Integer && Var.GetType() == FNiagaraTypeDefinition::GetIntDef()) || (SwitchType == ENiagaraStaticSwitchType::Enum && Var.GetType().IsEnum()))
497       Вызывает ConstantOptions.Add(MakeShared<ConstantDropdownOption>(DisplayName, Tooltip, Var))
498       Если (Node->SwitchTypeData.SwitchConstant == Var.GetName())
500         Записывает в SelectedConstantItem значение ConstantOptions.Last()
504   Если (!SelectedConstantItem.IsValid() && ConstantOptions.Num() > 0)
506     Вызывает OnSelectionChanged(ConstantOptions[0], ESelectInfo::Type::Direct)
508   Если (ConstantOptions.Num() == 0)
510     Вызывает OnSelectionChanged(MakeShared<ConstantDropdownOption>(LOCTEXT("NiagaraNoConstantsForTypeText", "<No entries>"), FText(), FNiagaraVariable()), ESelectInfo::Type::Direct)
515 Если (SwitchType != ENiagaraStaticSwitchType::Enum)
517   Завершает вызов без значения
520 Объявляет — UNiagaraScriptVariable* ScriptVar = GetSwitchParameterScriptVar();
522 Вызывает DefaultEnumDropdownOptions.Empty()
523 Объявляет — UEnum* Enum = Node->SwitchTypeData.Enum;
524 Если (Enum)
526   Вызывает SelectedDefaultValue.Reset()
527   Цикл — for (int i = 0; i < Enum->GetMaxEnumValue(); i++)
529     Если (!Enum->IsValidEnumValue(i))
531       Переходит к следующей итерации — continue;
533     Объявляет — FText DisplayName = Enum->GetDisplayNameTextByIndex(i);
534     Вызывает DefaultEnumDropdownOptions.Add(MakeShared<DefaultEnumOption>(DisplayName, i))
536     Если (ScriptVar && i == ScriptVar->GetStaticSwitchDefaultValue())
538       Записывает в SelectedDefaultValue значение DefaultEnumDropdownOptions[i]
541   Если (!SelectedDefaultValue.IsValid() && DefaultEnumDropdownOptions.Num() > 0)
543     Вызывает OnSelectionChanged(DefaultEnumDropdownOptions[0], ESelectInfo::Type::Direct)
```

<a id="sym-381367"></a>

## FNiagaraStaticSwitchNodeDetails::GetSwitchParameterScriptVar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 548 · function

```
UNiagaraScriptVariable * FNiagaraStaticSwitchNodeDetails::GetSwitchParameterScriptVar() const
```

AST · строки 548–555

```
550 Если (!Node.IsValid() || !Node->GetNiagaraGraph())
552   Возвращает nullptr
554 Возвращает Node->GetNiagaraGraph()->GetScriptVariable(FNiagaraVariable(Node->GetInputType(), Node->InputParameterName))
```

<a id="sym-381368"></a>

## FNiagaraStaticSwitchNodeDetails::SetSwitchParameterMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 557 · function

```
void FNiagaraStaticSwitchNodeDetails::SetSwitchParameterMetadata(const FNiagaraVariableMetaData & MetaData)
```

AST · строки 557–570

```
559 Если (!Node.IsValid() || !Node->GetNiagaraGraph())
561   Завершает вызов без значения
563 Вызывает Node->GetNiagaraGraph()->SetMetaData(FNiagaraVariable(Node->GetInputType(), Node->InputParameterName), MetaData)
564 Вызывает Node->GetNiagaraGraph()->NotifyGraphNeedsRecompile()
566 Если (SwitchTypeDataProperty.IsValid())
568   Вызывает SwitchTypeDataProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-381369"></a>

## FNiagaraStaticSwitchNodeDetails::UpdateSelectionFromNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 572 · function

```
void FNiagaraStaticSwitchNodeDetails::UpdateSelectionFromNode()
```

AST · строки 572–605

```
574 Вызывает SelectedDropdownItem.Reset()
575 Объявляет — ENiagaraStaticSwitchType SwitchType = Node->SwitchTypeData.SwitchType;
576 Объявляет — bool IsConstantSelection = Node->IsSetByCompiler();
578 Если (SwitchType == ENiagaraStaticSwitchType::Bool)
580   Записывает в SelectedDropdownItem значение IsConstantSelection ? DropdownOptions[1] : DropdownOptions[0]
582 Иначе
582   Если (SwitchType == ENiagaraStaticSwitchType::Integer)
584     Записывает в SelectedDropdownItem значение IsConstantSelection ? DropdownOptions[3] : DropdownOptions[2]
586   Иначе
586     Если (SwitchType == ENiagaraStaticSwitchType::Enum && Node->SwitchTypeData.Enum)
588       Если (IsConstantSelection)
590         Записывает в SelectedDropdownItem значение DropdownOptions[4]
592       Иначе
594         Объявляет — FString SelectedName = Node->SwitchTypeData.Enum->GetName();
595         Перебор — for (TSharedPtr<SwitchDropdownOption>& Option : DropdownOptions)
597           Если (SelectedName.Equals(*Option->Name))
599             Записывает в SelectedDropdownItem значение Option
600             Завершает вызов без значения
```

<a id="sym-381370"></a>

## FNiagaraStaticSwitchNodeDetails::IsConstantSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 607 · function

```
bool FNiagaraStaticSwitchNodeDetails::IsConstantSelection() const
```

AST · строки 607–610

```
609 Возвращает SelectedDropdownItem == DropdownOptions[1] || SelectedDropdownItem == DropdownOptions[3] || SelectedDropdownItem == DropdownOptions[4]
```

<a id="sym-381371"></a>

## FNiagaraStaticSwitchNodeDetails::GetExposeAsPinEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 612 · function

```
bool FNiagaraStaticSwitchNodeDetails::GetExposeAsPinEnabled() const
```

AST · строки 612–616

```
614 Возвращает !IsConstantSelection()
```

<a id="sym-381372"></a>

## FNiagaraStaticSwitchNodeDetails::GetParameterNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 618 · function

```
FText FNiagaraStaticSwitchNodeDetails::GetParameterNameText() const
```

AST · строки 618–621

```
620 Возвращает Node.IsValid() ? FText::FromName(Node->InputParameterName) : FText()
```

<a id="sym-381373"></a>

## FNiagaraStaticSwitchNodeDetails::OnParameterNameCommited

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 623 · function

```
void FNiagaraStaticSwitchNodeDetails::OnParameterNameCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 623–636

```
625 Если (Node.IsValid())
627   Объявляет — FName NewName(*InText.ToString());
628   Если ( Node->InputParameterName != NewName )
630     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetStaticSwitchName", "Set Static Switch Name"));
631     Вызывает Node->Modify()
632     Вызывает Node->ChangeSwitchParameterName(NewName)
633     Вызывает Node->GetNiagaraGraph()->NotifyGraphNeedsRecompile()
```

<a id="sym-381374"></a>

## FNiagaraStaticSwitchNodeDetails::OnVerifyParameterNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 638 · function

```
bool FNiagaraStaticSwitchNodeDetails::OnVerifyParameterNameChanged(const FText & InName,FText & OutErrorMessage)
```

AST · строки 638–669

```
640 Объявляет — FText TrimmedName = FText::TrimPrecedingAndTrailing(InName);
642 Если (TrimmedName.IsEmpty())
644   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_LeftBlank", "Static switch name cannot be left blank")
645   Возвращает false
648 Если (TrimmedName.ToString().Len() >= NAME_SIZE)
650   Объявляет — FFormatNamedArguments Arguments;
651   Вызывает Arguments.Add(TEXT("CharCount"), NAME_SIZE)
652   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameFailed_TooLong", "Name must be less than {CharCount} characters long."), Arguments)
653   Возвращает false
656 Если (FName(*TrimmedName.ToString()) == NAME_None)
658   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_ReservedNameNone", "\"None\" is a reserved term and cannot be used for a static switch name")
659   Возвращает false
662 Если (TrimmedName.ToString().Contains("."))
664   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_IncludesDot", "'.' is used to separate namespaces and cannot be used in the name of a static switch")
665   Возвращает false
668 Возвращает true
```

<a id="sym-381375"></a>

## FNiagaraStaticSwitchNodeDetails::GetDefaultOptionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.cpp, строка 671 · function

```
bool FNiagaraStaticSwitchNodeDetails::GetDefaultOptionEnabled() const
```

AST · строки 671–674

```
673 Возвращает !IsConstantSelection() && !Node->SwitchTypeData.bExposeAsPin
```

<a id="sym-381376"></a>

## SwitchDropdownOption::SwitchDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 19 · function

```
SwitchDropdownOption::SwitchDropdownOption(FString Name)
```

AST · строки 19–20

```
19 Инициализирует — : Name(Name), Enum(nullptr)
20 Пустое тело функции.
```

<a id="sym-381377"></a>

## SwitchDropdownOption::SwitchDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 22 · function

```
SwitchDropdownOption::SwitchDropdownOption(FString Name,UEnum * Enum)
```

AST · строки 22–23

```
22 Инициализирует — : Name(Name), Enum(Enum)
23 Пустое тело функции.
```

<a id="sym-381378"></a>

## DefaultEnumOption::DefaultEnumOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 32 · function

```
DefaultEnumOption::DefaultEnumOption(FText DisplayName)
```

AST · строки 32–34

```
32 Инициализирует — : DisplayName(DisplayName), EnumIndex(0)
33 Пустое тело функции.
```

<a id="sym-381379"></a>

## DefaultEnumOption::DefaultEnumOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 36 · function

```
DefaultEnumOption::DefaultEnumOption(FText DisplayName,int32 EnumIndex)
```

AST · строки 36–38

```
36 Инициализирует — : DisplayName(DisplayName), EnumIndex(EnumIndex)
37 Пустое тело функции.
```

<a id="sym-381380"></a>

## ConstantDropdownOption::ConstantDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 48 · function

```
ConstantDropdownOption::ConstantDropdownOption(FText DisplayName)
```

AST · строки 48–50

```
48 Инициализирует — : DisplayName(DisplayName), Tooltip(FText()), Constant(FNiagaraVariable())
49 Пустое тело функции.
```

<a id="sym-381381"></a>

## ConstantDropdownOption::ConstantDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 52 · function

```
ConstantDropdownOption::ConstantDropdownOption(FText DisplayName,FText Tooltip,FNiagaraVariable Constant)
```

AST · строки 52–54

```
52 Инициализирует — : DisplayName(DisplayName), Tooltip(Tooltip), Constant(Constant)
53 Пустое тело функции.
```

<a id="sym-381382"></a>

## FNiagaraStaticSwitchNodeDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 63 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraStaticSwitchNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0382.md#sym-381346)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-381383"></a>

## FNiagaraStaticSwitchNodeDetails::FNiagaraStaticSwitchNodeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 65 · prototype

```
FNiagaraStaticSwitchNodeDetails::FNiagaraStaticSwitchNodeDetails()
```

[Разбор связанной реализации](symbols-0382.md#sym-381347)

<a id="sym-381384"></a>

## FNiagaraStaticSwitchNodeDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 68 · prototype

```
void FNiagaraStaticSwitchNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381348)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-381385"></a>

## FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 72 · prototype

```
TSharedRef<SWidget> FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption(TSharedPtr<SwitchDropdownOption> InOption)
```

[Разбор связанной реализации](symbols-0382.md#sym-381357)

Комментарий исходника

```
type and enum dropdown functions
```

<a id="sym-381386"></a>

## FNiagaraStaticSwitchNodeDetails::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 73 · prototype

```
void FNiagaraStaticSwitchNodeDetails::OnSelectionChanged(TSharedPtr<SwitchDropdownOption> NewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0382.md#sym-381362)

<a id="sym-381387"></a>

## FNiagaraStaticSwitchNodeDetails::GetDropdownItemLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 74 · prototype

```
FText FNiagaraStaticSwitchNodeDetails::GetDropdownItemLabel() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381364)

<a id="sym-381388"></a>

## FNiagaraStaticSwitchNodeDetails::UpdateSelectionFromNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 75 · prototype

```
void FNiagaraStaticSwitchNodeDetails::UpdateSelectionFromNode()
```

[Разбор связанной реализации](symbols-0382.md#sym-381369)

<a id="sym-381389"></a>

## FNiagaraStaticSwitchNodeDetails::GetParameterNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 78 · prototype

```
FText FNiagaraStaticSwitchNodeDetails::GetParameterNameText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381372)

Комментарий исходника

```
parameter name option function
```

<a id="sym-381390"></a>

## FNiagaraStaticSwitchNodeDetails::OnParameterNameCommited

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 79 · prototype

```
void FNiagaraStaticSwitchNodeDetails::OnParameterNameCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0382.md#sym-381373)

<a id="sym-381391"></a>

## FNiagaraStaticSwitchNodeDetails::OnVerifyParameterNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 80 · prototype

```
bool FNiagaraStaticSwitchNodeDetails::OnVerifyParameterNameChanged(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0382.md#sym-381374)

<a id="sym-381392"></a>

## FNiagaraStaticSwitchNodeDetails::GetDefaultOptionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 83 · prototype

```
bool FNiagaraStaticSwitchNodeDetails::GetDefaultOptionEnabled() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381375)

Комментарий исходника

```
default value option functions
```

<a id="sym-381393"></a>

## FNiagaraStaticSwitchNodeDetails::GetDefaultWidgetIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 84 · prototype

```
int32 FNiagaraStaticSwitchNodeDetails::GetDefaultWidgetIndex() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381351)

<a id="sym-381394"></a>

## FNiagaraStaticSwitchNodeDetails::GetSwitchDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 85 · prototype

```
TOptional<int32> FNiagaraStaticSwitchNodeDetails::GetSwitchDefaultValue() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381352)

<a id="sym-381395"></a>

## FNiagaraStaticSwitchNodeDetails::DefaultIntValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 86 · prototype

```
void FNiagaraStaticSwitchNodeDetails::DefaultIntValueCommitted(int32 Value,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0382.md#sym-381353)

<a id="sym-381396"></a>

## FNiagaraStaticSwitchNodeDetails::DefaultBoolValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 87 · prototype

```
void FNiagaraStaticSwitchNodeDetails::DefaultBoolValueCommitted(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0382.md#sym-381354)

<a id="sym-381397"></a>

## FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 88 · prototype

```
TSharedRef<SWidget> FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption(TSharedPtr<DefaultEnumOption> InOption)
```

[Разбор связанной реализации](symbols-0382.md#sym-381358)

<a id="sym-381398"></a>

## FNiagaraStaticSwitchNodeDetails::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 89 · prototype

```
void FNiagaraStaticSwitchNodeDetails::OnSelectionChanged(TSharedPtr<DefaultEnumOption> NewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0382.md#sym-381361)

<a id="sym-381399"></a>

## FNiagaraStaticSwitchNodeDetails::GetDefaultSelectionItemLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 90 · prototype

```
FText FNiagaraStaticSwitchNodeDetails::GetDefaultSelectionItemLabel() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381365)

<a id="sym-381400"></a>

## FNiagaraStaticSwitchNodeDetails::RefreshDropdownValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 91 · prototype

```
void FNiagaraStaticSwitchNodeDetails::RefreshDropdownValues()
```

[Разбор связанной реализации](symbols-0382.md#sym-381366)

<a id="sym-381401"></a>

## FNiagaraStaticSwitchNodeDetails::GetSwitchParameterScriptVar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 93 · prototype

```
UNiagaraScriptVariable * FNiagaraStaticSwitchNodeDetails::GetSwitchParameterScriptVar() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381367)

<a id="sym-381402"></a>

## FNiagaraStaticSwitchNodeDetails::SetSwitchParameterMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 94 · prototype

```
void FNiagaraStaticSwitchNodeDetails::SetSwitchParameterMetadata(const FNiagaraVariableMetaData & MetaData)
```

[Разбор связанной реализации](symbols-0382.md#sym-381368)

<a id="sym-381403"></a>

## FNiagaraStaticSwitchNodeDetails::IsConstantSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 97 · prototype

```
bool FNiagaraStaticSwitchNodeDetails::IsConstantSelection() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381370)

Комментарий исходника

```
constant selection functions
```

<a id="sym-381404"></a>

## FNiagaraStaticSwitchNodeDetails::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 98 · prototype

```
void FNiagaraStaticSwitchNodeDetails::OnSelectionChanged(TSharedPtr<ConstantDropdownOption> NewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0382.md#sym-381363)

<a id="sym-381405"></a>

## FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 99 · prototype

```
TSharedRef<SWidget> FNiagaraStaticSwitchNodeDetails::CreateWidgetForDropdownOption(TSharedPtr<ConstantDropdownOption> InOption)
```

[Разбор связанной реализации](symbols-0382.md#sym-381359)

<a id="sym-381406"></a>

## FNiagaraStaticSwitchNodeDetails::GetConstantSelectionItemLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 100 · prototype

```
FText FNiagaraStaticSwitchNodeDetails::GetConstantSelectionItemLabel() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381360)

<a id="sym-381407"></a>

## FNiagaraStaticSwitchNodeDetails::GetExposeAsPinEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 102 · prototype

```
bool FNiagaraStaticSwitchNodeDetails::GetExposeAsPinEnabled() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381371)

<a id="sym-381408"></a>

## FNiagaraStaticSwitchNodeDetails::ExposeAsPinCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 103 · prototype

```
void FNiagaraStaticSwitchNodeDetails::ExposeAsPinCommitted(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0382.md#sym-381355)

<a id="sym-381409"></a>

## FNiagaraStaticSwitchNodeDetails::GetIsPinExposed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraStaticSwitchNodeDetails.h, строка 104 · prototype

```
bool FNiagaraStaticSwitchNodeDetails::GetIsPinExposed() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381356)

<a id="sym-381410"></a>

## FNiagaraMaterialParameterValueHelper::FNiagaraMaterialParameterValueHelper

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 67 · function

```
FNiagaraMaterialParameterValueHelper::FNiagaraMaterialParameterValueHelper(TSharedPtr<IPropertyHandle> InNamePropertyHandle,TSharedPtr<IPropertyHandle> InValuePropertyHandle,TWeakObjectPtr<UNiagaraRendererProperties> InWeakRenderProperties)
```

AST · строки 67–72

```
68 Инициализирует — : NamePropertyHandle(InNamePropertyHandle.ToSharedRef()) , ValuePropertyHandle(InValuePropertyHandle.ToSharedRef()) , WeakRenderProperties(InWeakRenderProperties)
71 Пустое тело функции.
```

<a id="sym-381411"></a>

## FNiagaraMaterialParameterValueHelper::GetMaterialDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 75 · prototype

```
TOptional<TType> FNiagaraMaterialParameterValueHelper::GetMaterialDefaultValue(UMaterialInterface * Material,FName ParameterName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-381412"></a>

## FNiagaraMaterialParameterValueHelper::GetMaterialDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 78 · function

```
TOptional<float> FNiagaraMaterialParameterValueHelper::GetMaterialDefaultValue(UMaterialInterface * Material,FName ParameterName) const
```

AST · строки 78–86

```
80 Объявляет — float DefaultValue;
81 Если (Material->GetScalarParameterDefaultValue(ParameterName, DefaultValue))
83   Возвращает DefaultValue
85 Возвращает {}
```

<a id="sym-381413"></a>

## FNiagaraMaterialParameterValueHelper::GetMaterialDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 89 · function

```
TOptional<FLinearColor> FNiagaraMaterialParameterValueHelper::GetMaterialDefaultValue(UMaterialInterface * Material,FName ParameterName) const
```

AST · строки 89–97

```
91 Объявляет — FLinearColor DefaultValue;
92 Если (Material->GetVectorParameterDefaultValue(ParameterName, DefaultValue))
94   Возвращает DefaultValue
96 Возвращает {}
```

<a id="sym-381414"></a>

## FNiagaraMaterialParameterValueHelper::GetMaterialDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 100 · function

```
TOptional<UTexture * > FNiagaraMaterialParameterValueHelper::GetMaterialDefaultValue(UMaterialInterface * Material,FName ParameterName) const
```

AST · строки 100–108

```
102 Объявляет — UTexture* DefaultValue;
103 Если (Material->GetTextureParameterDefaultValue(ParameterName, DefaultValue))
105   Возвращает DefaultValue
107 Возвращает {}
```

<a id="sym-381415"></a>

## FNiagaraMaterialParameterValueHelper::AppendValueToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 110 · function

```
void FNiagaraMaterialParameterValueHelper::AppendValueToString(float V,FString & ValuesString) const
```

AST · строки 110–113

```
112 Вызывает ValuesString.Appendf(TEXT("%f"), V)
```

<a id="sym-381416"></a>

## FNiagaraMaterialParameterValueHelper::AppendValueToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 115 · function

```
void FNiagaraMaterialParameterValueHelper::AppendValueToString(const FLinearColor & V,FString & ValuesString) const
```

AST · строки 115–118

```
117 Вызывает ValuesString.Appendf(TEXT("{R=%f, G=%f, B=%f, A=%f}"), V.R, V.G, V.B, V.A)
```

<a id="sym-381417"></a>

## FNiagaraMaterialParameterValueHelper::AppendValueToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 120 · function

```
void FNiagaraMaterialParameterValueHelper::AppendValueToString(const UTexture * V,FString & ValuesString) const
```

AST · строки 120–123

```
122 Вызывает ValuesString.Append(*GetNameSafe(V))
```

<a id="sym-381418"></a>

## FNiagaraMaterialParameterValueHelper::FromValuesAsText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 126 · function

```
FText FNiagaraMaterialParameterValueHelper::FromValuesAsText(TArray<TType> Values) const
```

AST · строки 126–138

```
128 Объявляет — FString ValuesString;
129 Перебор — for (const TType& V : Values)
131   Если (!ValuesString.IsEmpty())
133     Вызывает ValuesString.Append(TEXT(", "))
135   Вызывает AppendValueToString(V, ValuesString)
137 Возвращает FText::FromString(ValuesString)
```

<a id="sym-381419"></a>

## FNiagaraMaterialParameterValueHelper::GetParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 140 · function

```
FName FNiagaraMaterialParameterValueHelper::GetParameterName() const
```

AST · строки 140–145

```
142 Объявляет — FName ParameterName;
143 Вызывает NamePropertyHandle->GetValue(ParameterName)
144 Возвращает ParameterName
```

<a id="sym-381420"></a>

## FNiagaraMaterialParameterValueHelper::TryResolveMaterialDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 148 · function

```
TArray<TType> FNiagaraMaterialParameterValueHelper::TryResolveMaterialDefaultValue() const
```

AST · строки 148–175

```
150 Объявляет — TArray<TType> DefaultValues;
152 Если (UNiagaraRendererProperties* RenderProperties = WeakRenderProperties.Get())
154   Объявляет — const FName ParameterName = GetParameterName();
156   Объявляет — TArray<UMaterialInterface*> UsedMaterials;
157   Вызывает RenderProperties->GetUsedMaterials(nullptr, UsedMaterials)
159   Перебор — for (UMaterialInterface* Material : UsedMaterials)
161     Если (Material == nullptr)
163       Переходит к следующей итерации — continue;
166     Объявляет — TOptional<TType> DefaultValue = GetMaterialDefaultValue<TType>(Material, ParameterName);
167     Если (DefaultValue.IsSet())
169       Вызывает DefaultValues.AddUnique(DefaultValue.GetValue())
174 Возвращает DefaultValues
```

<a id="sym-381421"></a>

## FNiagaraMaterialParameterValueHelper::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 178 · function

```
FText FNiagaraMaterialParameterValueHelper::GetToolTipText() const
```

AST · строки 178–194

```
180 Объявляет — const TArray<TType> Values = TryResolveMaterialDefaultValue<TType>();
181 Объявляет — const FText ParameterNameText = FText::FromName(GetParameterName());
182 Если (Values.Num() == 0)
184   Возвращает FText::Format(LOCTEXT("GetDefaultMaterialValue_InvalidBinding", "Parameter '{0}' is either invalid or not found on the material"), ParameterNameText)
186 Иначе
186   Если (Values.Num() == 1)
188     Возвращает FText::Format(LOCTEXT("GetDefaultMaterialValue_Value", "Reset To Default\nSet to parameter '{0}' default value '{1}'"), ParameterNameText, FromValuesAsText(Values))
190   Иначе
192     Возвращает FText::Format(LOCTEXT("GetDefaultMaterialValue_Conflict", "Reset To Default\nParameter '{0}' has conflicting values '{1}'"), ParameterNameText, FromValuesAsText(Values))
```

<a id="sym-381422"></a>

## FNiagaraMaterialParameterValueHelper::GetPropertyValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 197 · function

```
bool FNiagaraMaterialParameterValueHelper::GetPropertyValue(TType & OutValue) const
```

AST · строки 197–200

```
199 Возвращает ValuePropertyHandle->GetValue(OutValue) == FPropertyAccess::Success
```

<a id="sym-381423"></a>

## FNiagaraMaterialParameterValueHelper::GetPropertyValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 203 · function

```
bool FNiagaraMaterialParameterValueHelper::GetPropertyValue(UTexture * & OutValue) const
```

AST · строки 203–209

```
205 Объявляет — UObject* TempValue = nullptr;
206 Объявляет — bool bSuccess = ValuePropertyHandle->GetValue(TempValue) == FPropertyAccess::Success;
207 Записывает в OutValue значение Cast<UTexture>(TempValue)
208 Возвращает bSuccess
```

<a id="sym-381424"></a>

## FNiagaraMaterialParameterValueHelper::GetPropertyValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 212 · function

```
bool FNiagaraMaterialParameterValueHelper::GetPropertyValue(FLinearColor & OutValue) const
```

AST · строки 212–223

```
214 Объявляет — TArray<void*> RawDatas;
215 Вызывает ValuePropertyHandle->AccessRawData(RawDatas)
217 Если (RawDatas.Num() == 1 && RawDatas[0] != nullptr)
219   Вызывает FMemory::Memcpy(&OutValue, RawDatas[0], sizeof(FLinearColor))
220   Возвращает true
222 Возвращает false
```

<a id="sym-381425"></a>

## FNiagaraMaterialParameterValueHelper::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 226 · function

```
EVisibility FNiagaraMaterialParameterValueHelper::IsVisible() const
```

AST · строки 226–238

```
228 Объявляет — TType Value;
229 Если (GetPropertyValue(Value))
231   Объявляет — const TArray<TType> Values = TryResolveMaterialDefaultValue<TType>();
232   Если (Values.Num() > 0 && Value != Values[0])
234     Возвращает EVisibility::Visible
237 Возвращает EVisibility::Hidden
```

<a id="sym-381426"></a>

## FNiagaraMaterialParameterValueHelper::SetPropertyValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 241 · function

```
void FNiagaraMaterialParameterValueHelper::SetPropertyValue(TType Value) const
```

Передаёт управление ValuePropertyHandle->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает ValuePropertyHandle->SetValue(Value)
```

<a id="sym-381427"></a>

## FNiagaraMaterialParameterValueHelper::SetPropertyValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 247 · function

```
void FNiagaraMaterialParameterValueHelper::SetPropertyValue(FLinearColor Value) const
```

AST · строки 247–259

```
249 Объявляет — TArray<void*> RawDatas;
250 Вызывает ValuePropertyHandle->AccessRawData(RawDatas)
252 Перебор — for (void* RawData : RawDatas)
254   Если (RawData)
256     Вызывает FMemory::Memcpy(RawData, &Value, sizeof(FLinearColor))
```

<a id="sym-381428"></a>

## FNiagaraMaterialParameterValueHelper::OnClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 262 · function

```
FReply FNiagaraMaterialParameterValueHelper::OnClicked() const
```

AST · строки 262–283

```
264 Объявляет — const TArray<TType> Values = TryResolveMaterialDefaultValue<TType>();
265 Если (Values.Num() > 0)
267   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetValueToMaterialDefault", "Set Value To Material Default"));
269   Объявляет — TArray<UObject*> OuterObjects;
270   Вызывает ValuePropertyHandle->GetOuterObjects(OuterObjects)
271   Перебор — for (UObject* OuterObject : OuterObjects)
273     Вызывает OuterObject->Modify()
276   Вызывает ValuePropertyHandle->NotifyPreChange()
278   Вызывает SetPropertyValue(Values[0])
280   Вызывает ValuePropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
282 Возвращает FReply::Handled()
```

<a id="sym-381429"></a>

## FNiagaraMaterialParameterValueHelper::CreatePropertyWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 286 · function

```
TSharedRef<SWidget> FNiagaraMaterialParameterValueHelper::CreatePropertyWidget()
```

Возвращает результат ValuePropertyHandle->CreatePropertyValueWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает ValuePropertyHandle->CreatePropertyValueWidget()
```

<a id="sym-381430"></a>

## FNiagaraMaterialParameterValueHelper::CreatePropertyWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 292 · function

```
TSharedRef<SWidget> FNiagaraMaterialParameterValueHelper::CreatePropertyWidget()
```

AST · строки 292–303

```
294 Возвращает SNew(SNiagaraColorEditor) .ShowAlpha(true) .ShowExpander(true) .Color(this, &FNiagaraMaterialParameterValueHelper::GetColorValue) .OnColorChanged(this, &FNiagaraMaterialParameterValueHelper::SetColorValue) .OnBeginEditing(this, &FNiagaraMaterialParameterValueHelper::BeginContinuousTransaction) .OnEndEditing(this, &FNiagaraMaterialParameterValueHelper::EndContinuousTransaction) .OnCancelEditing(this, &FNiagaraMaterialParameterValueHelper::CancelContinuousTransaction)
```

<a id="sym-381431"></a>

## FNiagaraMaterialParameterValueHelper::GetColorValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 305 · function

```
FLinearColor FNiagaraMaterialParameterValueHelper::GetColorValue() const
```

AST · строки 305–310

```
307 Объявляет — FLinearColor Color = FLinearColor::White;
308 Вызывает GetPropertyValue(Color)
309 Возвращает Color
```

<a id="sym-381432"></a>

## FNiagaraMaterialParameterValueHelper::SetColorValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 312 · function

```
void FNiagaraMaterialParameterValueHelper::SetColorValue(FLinearColor InColorValue)
```

AST · строки 312–337

```
314 Объявляет — const FText TransactionText = LOCTEXT("SetColorValue", "Set Color Value");
315 Если (bContinuousTransactionPending)
317   Записывает в bContinuousTransactionPending значение false
318   Записывает в ContinuousTransactionIndex значение GEditor->BeginTransaction(TransactionText)
321 Объявляет — const bool bIsContinousTransaction = ContinuousTransactionIndex.IsSet();
323 Объявляет — FScopedTransaction Transaction(TransactionText, !bIsContinousTransaction);
325 Объявляет — TArray<UObject*> OuterObjects;
326 Вызывает ValuePropertyHandle->GetOuterObjects(OuterObjects)
327 Перебор — for (UObject* OuterObject : OuterObjects)
329   Вызывает OuterObject->Modify()
332 Вызывает ValuePropertyHandle->NotifyPreChange()
334 Вызывает SetPropertyValue(InColorValue)
336 Вызывает ValuePropertyHandle->NotifyPostChange(bIsContinousTransaction ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet)
```

<a id="sym-381433"></a>

## FNiagaraMaterialParameterValueHelper::BeginContinuousTransaction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 339 · function

```
void FNiagaraMaterialParameterValueHelper::BeginContinuousTransaction()
```

Выполняет присваивание bContinuousTransactionPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в bContinuousTransactionPending значение true
```

<a id="sym-381434"></a>

## FNiagaraMaterialParameterValueHelper::EndContinuousTransaction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 344 · function

```
void FNiagaraMaterialParameterValueHelper::EndContinuousTransaction()
```

AST · строки 344–352

```
346 Записывает в bContinuousTransactionPending значение false
347 Если (ContinuousTransactionIndex.IsSet())
349   Вызывает GEditor->EndTransaction()
350   Вызывает ContinuousTransactionIndex.Reset()
```

<a id="sym-381435"></a>

## FNiagaraMaterialParameterValueHelper::CancelContinuousTransaction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 354 · function

```
void FNiagaraMaterialParameterValueHelper::CancelContinuousTransaction(FLinearColor OriginalValue)
```

AST · строки 354–363

```
356 Записывает в bContinuousTransactionPending значение false
357 Если (ContinuousTransactionIndex.IsSet())
359   Вызывает GEditor->CancelTransaction(ContinuousTransactionIndex.GetValue())
360   Вызывает ContinuousTransactionIndex.Reset()
362 Вызывает SetPropertyValue(OriginalValue)
```

<a id="sym-381436"></a>

## FNiagaraMaterialParameterValueHelper::CreateWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 366 · function

```
bool FNiagaraMaterialParameterValueHelper::CreateWidget(IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 366–402

```
368 Операция — ChildBuilder.AddCustomRow(ValuePropertyHandle->GetPropertyDisplayName()) .NameWidget [ ValuePropertyHandle->CreatePropertyNameWidget() ] .ValueWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ CreatePropertyWidget<TType>() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(SButton) .IsFocusable(false) .ToolTipText(this, &FNiagaraMaterialParameterValueHelper::GetToolTipText<TType>) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(this, &FNiagaraMaterialParameterValueHelper::IsVisible<TType>) .OnClicked(this, &FNiagaraMaterialParameterValueHelper::OnClicked<TType>) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
401 Возвращает true
```

<a id="sym-381437"></a>

## FNiagaraNumericCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 414 · function

```
void FNiagaraNumericCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 414–433

```
416 Объявляет — TSharedPtr<IPropertyHandle> ValueHandle = PropertyHandle->GetChildHandle(TEXT("Value"));
418 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(ValueHandle.IsValid() ? 125.f : 200.f) [ // Some Niagara numeric types have no value so in that case just display their type name ValueHandle.IsValid() ? ValueHandle->CreatePropertyValueWidget() : SNew(STextBlock) .Text(FText::FromString(FName::NameToDisplayString(CastField<FStructProperty>(PropertyHandle->GetProperty())->Struct->GetName(), false))) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-381438"></a>

## FNiagaraBoolCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 436 · function

```
void FNiagaraBoolCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 436–455

```
438 Записывает в ValueHandle значение PropertyHandle->GetChildHandle(TEXT("Value"))
440 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
442 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FNiagaraBoolCustomization::OnCheckStateChanged) .IsChecked(this, &FNiagaraBoolCustomization::OnGetCheckState) .ForegroundColor(FAppStyle::GetSlateColor(DefaultForegroundName)) .Padding(0.0f) ]
```

<a id="sym-381439"></a>

## FNiagaraBoolCustomization::OnGetCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 457 · function

```
ECheckBoxState FNiagaraBoolCustomization::OnGetCheckState() const
```

AST · строки 457–468

```
459 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Undetermined;
460 Объявляет — int32 Value;
461 Объявляет — FPropertyAccess::Result Result = ValueHandle->GetValue(Value);
462 Если (Result == FPropertyAccess::Success)
464   Записывает в CheckState значение Value == FNiagaraBool::True ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
467 Возвращает CheckState
```

<a id="sym-381440"></a>

## FNiagaraBoolCustomization::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 470 · function

```
void FNiagaraBoolCustomization::OnCheckStateChanged(ECheckBoxState InNewState)
```

AST · строки 470–480

```
472 Если (InNewState == ECheckBoxState::Checked)
474   Вызывает ValueHandle->SetValue(FNiagaraBool::True)
476 Иначе
478   Вызывает ValueHandle->SetValue(FNiagaraBool::False)
```

<a id="sym-381441"></a>

## FNiagaraMatrixCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 482 · function

```
void FNiagaraMatrixCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 482–491

```
484 Объявляет — uint32 NumChildren = 0;
485 Вызывает PropertyHandle->GetNumChildren(NumChildren)
487 Цикл — for (uint32 ChildNum = 0; ChildNum < NumChildren; ++ChildNum)
489   Вызывает ChildBuilder.AddProperty(PropertyHandle->GetChildHandle(ChildNum).ToSharedRef())
```

<a id="sym-381442"></a>

## FNiagaraStackAssetAction_VarBind::FindVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 493 · function

```
TArray<FNiagaraVariableBase> FNiagaraStackAssetAction_VarBind::FindVariables(UNiagaraSystem * NiagaraSystem,const FVersionedNiagaraEmitter & InEmitter,bool bSystem,bool bEmitter,bool bParticles,bool bUser,bool bAllowStatic)
```

AST · строки 493–560

```
495 Объявляет — TArray<FNiagaraVariableBase> Bindings;
496 Объявляет — TArray<FNiagaraParameterMapHistory> Histories;
498 Если (FVersionedNiagaraEmitterData* EmitterData = InEmitter.GetEmitterData())
500   Если ( UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(EmitterData->GraphSource) )
502     Вызывает Histories.Append(UNiagaraNodeParameterMapBase::GetParameterMaps(Source->NodeGraph))
506 Если (NiagaraSystem && (bSystem || bEmitter))
508   Если ( UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(NiagaraSystem->GetSystemUpdateScript()->GetLatestSource()) )
510     Вызывает Histories.Append(UNiagaraNodeParameterMapBase::GetParameterMaps(Source->NodeGraph))
514 Объявляет — UNiagaraEmitter* NiagaraEmitter = InEmitter.Emitter;
515 Обновляет bEmitter операцией &= с NiagaraEmitter != nullptr
516 Перебор — for (const FNiagaraParameterMapHistory& History : Histories)
518   Перебор — for (const FNiagaraVariable& Var : History.Variables)
520     Если (Var.GetType().IsStatic() && !bAllowStatic)
521       Переходит к следующей итерации — continue;
523     Если (bParticles && FNiagaraParameterUtilities::IsAttribute(Var))
525       Вызывает Bindings.AddUnique(Var)
527     Иначе
527       Если (bSystem && FNiagaraParameterUtilities::IsSystemParameter(Var))
529         Вызывает Bindings.AddUnique(Var)
531       Иначе
531         Если (bEmitter && NiagaraEmitter && Var.IsInNameSpace(NiagaraEmitter->GetUniqueEmitterName()))
533           Вызывает Bindings.AddUnique( FNiagaraUtilities::ResolveAliases(Var, FNiagaraAliasContext().ChangeEmitterNameToEmitter(NiagaraEmitter->GetUniqueEmitterName())) )
537         Иначе
537           Если (bEmitter && FNiagaraParameterUtilities::IsAliasedEmitterParameter(Var))
539             Вызывает Bindings.AddUnique(Var)
541           Иначе
541             Если (bEmitter && Var.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
543               Вызывает Bindings.AddUnique(Var)
545             Иначе
545               Если (bUser && FNiagaraParameterUtilities::IsUserParameter(Var))
547                 Вызывает Bindings.AddUnique(Var)
552 Если (NiagaraSystem && bUser)
554   Перебор — for (const FNiagaraVariable Var : NiagaraSystem->GetExposedParameters().ReadParameterVariables())
556     Вызывает Bindings.AddUnique(Var)
559 Возвращает Bindings
```

<a id="sym-381443"></a>

## FNiagaraVariableAttributeBindingCustomization::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 562 · function

```
bool FNiagaraVariableAttributeBindingCustomization::IsValid() const
```

AST · строки 562–565

```
564 Возвращает TargetVariableBinding && WeakVersionedEmitter.IsValid()
```

<a id="sym-381444"></a>

## FNiagaraVariableAttributeBindingCustomization::GetMissingText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 567 · function

```
FText FNiagaraVariableAttributeBindingCustomization::GetMissingText() const
```

Возвращает результат LOCTEXT с аргументами "Missing", "Missing". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает LOCTEXT("Missing", "Missing")
```

<a id="sym-381445"></a>

## FNiagaraVariableAttributeBindingCustomization::GetVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 572 · function

```
FName FNiagaraVariableAttributeBindingCustomization::GetVariableName() const
```

AST · строки 572–575

```
574 Возвращает IsValid() ? TargetVariableBinding->GetName() : NAME_None
```

<a id="sym-381446"></a>

## FNiagaraVariableAttributeBindingCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 577 · function

```
FText FNiagaraVariableAttributeBindingCustomization::GetCurrentText() const
```

AST · строки 577–580

```
579 Возвращает IsValid() ? FText::FromName(TargetVariableBinding->GetName()) : GetMissingText()
```

<a id="sym-381447"></a>

## FNiagaraVariableAttributeBindingCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 582 · function

```
FText FNiagaraVariableAttributeBindingCustomization::GetTooltipText() const
```

AST · строки 582–597

```
584 Если (IsValid())
586   Объявляет — FText TooltipDesc = FText::Format(LOCTEXT("AttributeBindingTooltip", "Use the variable \"{0}\" if it exists."), FText::FromName(TargetVariableBinding->GetName()));
588   Объявляет — const FString DefaultValueStr = TargetVariableBinding->GetDefaultValueString();
589   Если (DefaultValueStr.Len() > 0)
591     Записывает в TooltipDesc значение FText::Format(LOCTEXT("AttributeBindingTooltipValue", "{0}.  Use the value \"{1}\" if the variable does not exist."), TooltipDesc, FText::FromString(DefaultValueStr))
594   Возвращает TooltipDesc
596 Возвращает GetMissingText()
```

<a id="sym-381448"></a>

## FNiagaraVariableAttributeBindingCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 599 · function

```
TSharedRef<SWidget> FNiagaraVariableAttributeBindingCustomization::OnGetMenuContent() const
```

AST · строки 599–626

```
601 Объявляет — FGraphActionMenuBuilder MenuBuilder;
603 Объявляет — TSharedPtr<SGraphActionMenu> GraphActionMenu;
605 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(const_cast<FNiagaraVariableAttributeBindingCustomization*>(this), &FNiagaraVariableAttributeBindingCustomization::OnActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(const_cast<FNiagaraVariableAttributeBindingCustomization*>(this), &FNiagaraVariableAttributeBindingCustomization::OnCreateWidgetForAction)) .OnCollectAllActions(const_cast<FNiagaraVariableAttributeBindingCustomization*>(this), &FNiagaraVariableAttributeBindingCustomization::CollectAllActions) .AutoExpandActionMenu(false) .bAllowPreselectedItemActivation(true) .ShowFilterTextBox(true) ] ];
622 Объявляет — TSharedPtr<SWidget> SearchBoxToFocus = GraphActionMenu->GetFilterTextBox();
623 Вызывает ComboButton->SetMenuContentWidgetToFocus(SearchBoxToFocus)
625 Возвращает Widget.ToSharedRef()
```

<a id="sym-381449"></a>

## FNiagaraVariableAttributeBindingCustomization::GetNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 628 · function

```
TArray<FName> FNiagaraVariableAttributeBindingCustomization::GetNames() const
```

AST · строки 628–742

```
630 Объявляет — TArray<FName> Names;
631 Если (!PropertyHandle.IsValid() || !PropertyHandle->GetProperty() || !TargetVariableBinding)
633   Возвращает Names
636 Объявляет — const FVersionedNiagaraEmitterBase VersionedEmitter = WeakVersionedEmitter.ResolveWeakPtr();
637 Если (VersionedEmitter.IsValid() == false)
639   Возвращает Names
642 Объявляет — TArray<UNiagaraGraph*> GraphsToTraverse;
643 Если ( UNiagaraEmitter* NiagaraEmitter = Cast<UNiagaraEmitter>(VersionedEmitter.Emitter) )
645   Если (FVersionedNiagaraEmitterData* OwningEmitterData = NiagaraEmitter->GetEmitterData(VersionedEmitter.Version))
647     Вызывает GraphsToTraverse.Add(Cast<UNiagaraScriptSource>(OwningEmitterData->GraphSource)->NodeGraph)
651 Объявляет — TSet<FNiagaraVariableBase> Vars;
653 Если (UNiagaraSystem* System = VersionedEmitter.Emitter->GetTypedOuter<UNiagaraSystem>())
655   Вызывает GraphsToTraverse.Add(Cast<UNiagaraScriptSource>(System->GetSystemUpdateScript()->GetLatestSource())->NodeGraph)
657   Перебор — for (const FNiagaraVariable UserParameter : System->GetExposedParameters().ReadParameterVariables())
659     Вызывает Vars.Add(UserParameter)
663 Объявляет — TArray<TArray<FNiagaraVariable>> MapHistoryVars;
664 Перебор — for(UNiagaraGraph* Graph : GraphsToTraverse)
666   Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
667   Вызывает Graph->GetNodesOfClass<UNiagaraNodeOutput>(OutputNodes)
669   Перебор — for(UNiagaraNodeOutput* NodeOutput : OutputNodes)
671     Объявляет — FNiagaraParameterMapHistoryBuilder Builder;
673     Если (EmitterHandleGuid.IsValid())
675       Записывает в Builder.ExclusiveEmitterHandle значение EmitterHandleGuid
678     Вызывает Builder.BuildParameterMaps(NodeOutput)
680     Перебор — for(FNiagaraParameterMapHistory& History : Builder.Histories)
682       Вызывает MapHistoryVars.Add(History.Variables)
687 Перебор — for(TArray<FNiagaraVariable>& MapHistoryVariables : MapHistoryVars)
689   Перебор — for(FNiagaraVariable& MapHistoryVariable : MapHistoryVariables)
691     Вызывает Vars.Add(MapHistoryVariable)
695 Объявляет — bool bAllowStatic = true;
696 Объявляет — UNiagaraRendererProperties* RendererProperties = WeakRendererProperties.Get();
697 Объявляет — UNiagaraSimulationStageBase* SimulationStage = WeakSimulationStage.Get();
699 Перебор — for (const FNiagaraVariableBase& Var : Vars)
701   Если (!bAllowStatic && Var.GetType() != TargetVariableBinding->GetType() )
703     Переходит к следующей итерации — continue;
705   Иначе
705     Если (bAllowStatic && !Var.GetType().IsSameBaseDefinition(TargetVariableBinding->GetType()))
707       Переходит к следующей итерации — continue;
710   Если (RendererProperties)
712     Если (RendererProperties->IsSupportedVariableForBinding(Var, *PropertyHandle->GetProperty()->GetName()))
714       Вызывает Names.AddUnique(Var.GetName())
717   Иначе
717     Если ( SimulationStage )
720       Если (!TargetVariableBinding->GetName().IsNone() && TargetVariableBinding->IsParticleBinding())
722         Объявляет — const bool bParticleAttribute = Var.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString);
723         Если (bParticleAttribute)
725           Вызывает Names.AddUnique(Var.GetName())
728       Иначе
730         Объявляет — const bool bUserAttribute = Var.IsInNameSpace(FNiagaraConstants::UserNamespaceString);
731         Объявляет — const bool bSystemAttribute = Var.IsInNameSpace(FNiagaraConstants::SystemNamespaceString);
732         Объявляет — const bool bEmitterAttribute = Var.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString);
733         Если (bUserAttribute || bSystemAttribute || bEmitterAttribute)
735           Вызывает Names.AddUnique(Var.GetName())
741 Возвращает Names
```

<a id="sym-381450"></a>

## FNiagaraVariableAttributeBindingCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 744 · function

```
void FNiagaraVariableAttributeBindingCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 744–757

```
746 Объявляет — TArray<FName> EventNames = GetNames();
747 Перебор — for (FName EventName : EventNames)
749   Объявляет — FText CategoryName = FText();
750   Объявляет — FString DisplayNameString = FName::NameToDisplayString(EventName.ToString(), false);
751   Объявляет — const FText NameText = FText::FromString(DisplayNameString);
752   Объявляет — const FText TooltipDesc = FText::Format(LOCTEXT("SetFunctionPopupTooltip", "Use the variable \"{0}\" "), FText::FromString(DisplayNameString));
753   Объявляет — TSharedPtr<FNiagaraStackAssetAction_VarBind> NewNodeAction(new FNiagaraStackAssetAction_VarBind(EventName, CategoryName, NameText, TooltipDesc, 0, FText()));
755   Вызывает OutAllActions.AddAction(NewNodeAction)
```

<a id="sym-381451"></a>

## FNiagaraVariableAttributeBindingCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 759 · function

```
TSharedRef<SWidget> FNiagaraVariableAttributeBindingCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

AST · строки 759–772

```
761 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SNiagaraParameterName) .ParameterName(((FNiagaraStackAssetAction_VarBind* const)InCreateData->Action.Get())->VarName) .IsReadOnly(true) //SNew(STextBlock) //.Text(InCreateData->Action->GetMenuDescription()) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ]
```

<a id="sym-381452"></a>

## FNiagaraVariableAttributeBindingCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 775 · function

```
void FNiagaraVariableAttributeBindingCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 775–791

```
777 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
779   Цикл — for (int32 ActionIndex = 0; ActionIndex < SelectedActions.Num(); ActionIndex++)
781     Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedActions[ActionIndex];
783     Если (CurrentAction.IsValid())
785       Вызывает FSlateApplication::Get().DismissAllMenus()
786       Объявляет — FNiagaraStackAssetAction_VarBind* EventSourceAction = (FNiagaraStackAssetAction_VarBind*)CurrentAction.Get();
787       Вызывает ChangeSource(EventSourceAction->VarName)
```

<a id="sym-381453"></a>

## FNiagaraVariableAttributeBindingCustomization::ChangeSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 793 · function

```
void FNiagaraVariableAttributeBindingCustomization::ChangeSource(FName InVarName)
```

AST · строки 793–816

```
795 Если (!IsValid())
797   Завершает вызов без значения
800 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeVariableSource", " Change Variable Source to \"{0}\" "), FText::FromName(InVarName)));
801 Объявляет — TArray<UObject*> Objects;
802 Вызывает PropertyHandle->GetOuterObjects(Objects)
803 Перебор — for (UObject* Obj : Objects)
805   Вызывает Obj->Modify()
808 Объявляет — const FVersionedNiagaraEmitterBase VersionedEmitter(WeakVersionedEmitter);
809 Объявляет — const UNiagaraRendererProperties* RendererProperties = WeakRendererProperties.Get();
810 Объявляет — const ENiagaraRendererSourceDataMode BindingSourceMode = RendererProperties ? RendererProperties->GetCurrentSourceMode() : ENiagaraRendererSourceDataMode::Emitter;
812 Вызывает PropertyHandle->NotifyPreChange()
813 Вызывает TargetVariableBinding->SetValue(InVarName, VersionedEmitter, BindingSourceMode)
814 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
815 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381454"></a>

## FNiagaraVariableAttributeBindingCustomization::ResetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 818 · function

```
void FNiagaraVariableAttributeBindingCustomization::ResetToDefault()
```

Передаёт управление UE_LOGF с аргументами LogNiagaraEditor, Warning, "Reset to default!". Сам вызов записан как отдельная инструкция.

AST · строки 818–821

```
820 Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Reset to default!")
```

<a id="sym-381455"></a>

## FNiagaraVariableAttributeBindingCustomization::IsResetToDefaultsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 823 · function

```
EVisibility FNiagaraVariableAttributeBindingCustomization::IsResetToDefaultsVisible() const
```

AST · строки 823–833

```
825 Если (!IsValid())
827   Возвращает EVisibility::Hidden
830 Объявляет — const UNiagaraRendererProperties* RendererProperties = WeakRendererProperties.Get();
831 Объявляет — const ENiagaraRendererSourceDataMode BindingSourceMode = RendererProperties ? RendererProperties->GetCurrentSourceMode() : ENiagaraRendererSourceDataMode::Emitter;
832 Возвращает TargetVariableBinding->MatchesDefault(*DefaultVariableBinding, BindingSourceMode) ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-381456"></a>

## FNiagaraVariableAttributeBindingCustomization::OnResetToDefaultsClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 835 · function

```
FReply FNiagaraVariableAttributeBindingCustomization::OnResetToDefaultsClicked()
```

AST · строки 835–859

```
837 Если (!IsValid())
839   Возвращает FReply::Handled()
842 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetBindingParam", "Reset binding"));
843 Объявляет — TArray<UObject*> Objects;
844 Вызывает PropertyHandle->GetOuterObjects(Objects)
845 Перебор — for (UObject* Obj : Objects)
847   Вызывает Obj->Modify()
850 Объявляет — const FVersionedNiagaraEmitterBase VersionedEmitter(WeakVersionedEmitter);
851 Объявляет — const UNiagaraRendererProperties* RendererProperties = WeakRendererProperties.Get();
852 Объявляет — const ENiagaraRendererSourceDataMode BindingSourceMode = RendererProperties ? RendererProperties->GetCurrentSourceMode() : ENiagaraRendererSourceDataMode::Emitter;
854 Вызывает PropertyHandle->NotifyPreChange()
855 Вызывает TargetVariableBinding->ResetToDefault(*DefaultVariableBinding, VersionedEmitter, BindingSourceMode)
856 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
857 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
858 Возвращает FReply::Handled()
```

<a id="sym-381457"></a>

## FNiagaraVariableAttributeBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 861 · function

```
void FNiagaraVariableAttributeBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 861–977

```
863 Записывает в PropertyHandle значение InPropertyHandle
864 Объявляет — TArray<UObject*> Objects;
865 Вызывает PropertyHandle->GetOuterObjects(Objects)
866 Объявляет — bool bAddDefault = true;
868 Вызывает InPropertyHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateLambda([this]() { ResetToDefault(); }))
869 Вызывает InPropertyHandle->MarkResetToDefaultCustomized(true)
871 Если (Objects.Num() == 1)
873   Объявляет — FVersionedNiagaraEmitterBase VersionedEmitter;
874   Если ( UNiagaraRendererProperties* RenderProperties = Cast<UNiagaraRendererProperties>(Objects[0]) )
876     Записывает в WeakRendererProperties значение RenderProperties
877     Записывает в VersionedEmitter значение RenderProperties->GetOuterEmitterBase()
879   Иначе
879     Если (UNiagaraSimulationStageBase* SimulationStage = Cast<UNiagaraSimulationStageBase>(Objects[0]))
881       Записывает в WeakSimulationStage значение SimulationStage
882       Записывает в VersionedEmitter значение SimulationStage->GetOuterEmitterBase()
885   Записывает в WeakVersionedEmitter значение FVersionedNiagaraEmitterBaseWeakPtr(VersionedEmitter)
887   Если (UNiagaraEmitterBase* EmitterBase = VersionedEmitter.Emitter)
889     Объявляет — UNiagaraSystem* System = EmitterBase->GetTypedOuter<UNiagaraSystem>();
890     Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = TNiagaraViewModelManager<UNiagaraSystem, FNiagaraSystemViewModel>::GetExistingViewModelForObject(System);
892     Если ( SystemViewModel.IsValid() )
896       Объявляет — const FName EmitterBaseFName(EmitterBase->GetUniqueEmitterName());
897       Объявляет — const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>>& EmitterHandleViewModels = SystemViewModel->GetEmitterHandleViewModels();
898       Перебор — for ( TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels )
900         Если ( EmitterHandleViewModel->GetName().IsEqual(EmitterBaseFName) )
902           Записывает в EmitterHandleGuid значение EmitterHandleViewModel->GetId()
906       Если (EmitterHandleGuid.IsValid() == false)
908         Вызывает UE_LOGF(LogNiagaraEditor, Warning, "EmitterHandleViewModel was not valid. This shouldn't happen and implies some mismatch in emitter names.")
912     Записывает в TargetVariableBinding значение (FNiagaraVariableAttributeBinding*)PropertyHandle->GetValueBaseAddress((uint8*)Objects[0])
913     Записывает в DefaultVariableBinding значение (FNiagaraVariableAttributeBinding*)PropertyHandle->GetValueBaseAddress((uint8*)Objects[0]->GetClass()->GetDefaultObject())
915     Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &FNiagaraVariableAttributeBindingCustomization::OnGetMenuContent) .ContentPadding(1) .ToolTipText(this, &FNiagaraVariableAttributeBindingCustomization::GetTooltipText) .ButtonContent() [ SNew(SNiagaraParameterName) .ParameterName(this, &FNiagaraVariableAttributeBindingCustomization::GetVariableName) .IsReadOnly(true) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ResetToDefaultToolTip", "Reset to Default")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(this, &FNiagaraVariableAttributeBindingCustomization::IsResetToDefaultsVisible) .OnClicked(this, &FNiagaraVariableAttributeBindingCustomization::OnResetToDefaultsClicked) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
958     Записывает в bAddDefault значение false
962 Если (bAddDefault)
964   Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SNew(STextBlock) .Text(FText::FromString(FName::NameToDisplayString(CastField<FStructProperty>(PropertyHandle->GetProperty())->Struct->GetName(), false))) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-381458"></a>

## FNiagaraVariableAttributeBindingCustomization::CustomizeHeader::__anonf176f8850102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 868 · function

```
FNiagaraVariableAttributeBindingCustomization::CustomizeHeader::__anonf176f8850102()
```

Лямбда AST · строки 868–868

```
868 Захват лямбды — [this]
868 Вызывает ResetToDefault()
```

<a id="sym-381459"></a>

## FNiagaraUserParameterBindingCustomization::GetVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 981 · function

```
FName FNiagaraUserParameterBindingCustomization::GetVariableName() const
```

AST · строки 981–988

```
983 Если (IsValid() && TargetUserParameterBinding)
985   Возвращает (TargetUserParameterBinding->Parameter.GetName())
987 Возвращает FName()
```

<a id="sym-381460"></a>

## FNiagaraUserParameterBindingCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 990 · function

```
FText FNiagaraUserParameterBindingCustomization::GetCurrentText() const
```

AST · строки 990–997

```
992 Если (IsValid() && TargetUserParameterBinding)
994   Возвращает FText::FromName(TargetUserParameterBinding->Parameter.GetName())
996 Возвращает FText::FromString(TEXT("Missing"))
```

<a id="sym-381461"></a>

## FNiagaraUserParameterBindingCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 999 · function

```
FText FNiagaraUserParameterBindingCustomization::GetTooltipText() const
```

AST · строки 999–1024

```
1001 Если (IsValid() && TargetUserParameterBinding)
1003   Объявляет — const FNiagaraTypeDefinition TypeDef = TargetUserParameterBinding->Parameter.GetType();
1004   Если (TypeDef.IsValid())
1006     Объявляет — FText TooltipFormat;
1007     Если (TargetUserParameterBinding->Parameter.IsValid())
1009       Записывает в TooltipFormat значение LOCTEXT("UserParameterTooltip_Bound", "Bound to parameter \"{0}\".\nCan be bound to parameters of type \"{1}\".")
1011     Иначе
1013       Записывает в TooltipFormat значение LOCTEXT("UserParameterTooltip_Unbound", "Currently not bound to any parameter.\nCan be bound to parameters of type \"{1}\".")
1016     Возвращает FText::Format( TooltipFormat, FText::FromName(TargetUserParameterBinding->Parameter.GetName()), TypeDef.GetNameText() )
1023 Возвращает LOCTEXT("InvalidBinding", "Binding is invalid")
```

<a id="sym-381462"></a>

## FNiagaraUserParameterBindingCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1026 · function

```
TSharedRef<SWidget> FNiagaraUserParameterBindingCustomization::OnGetMenuContent() const
```

AST · строки 1026–1043

```
1028 Объявляет — FGraphActionMenuBuilder MenuBuilder;
1030 Возвращает SNew(SBorder) .Padding(5) [ SNew(SBox) [ SNew(SGraphActionMenu) .OnActionSelected(const_cast<FNiagaraUserParameterBindingCustomization*>(this), &FNiagaraUserParameterBindingCustomization::OnActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(const_cast<FNiagaraUserParameterBindingCustomization*>(this), &FNiagaraUserParameterBindingCustomization::OnCreateWidgetForAction)) .OnCollectAllActions(const_cast<FNiagaraUserParameterBindingCustomization*>(this), &FNiagaraUserParameterBindingCustomization::CollectAllActions) .AutoExpandActionMenu(false) .ShowFilterTextBox(true) ] ]
```

<a id="sym-381463"></a>

## FNiagaraUserParameterBindingCustomization::GetNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1045 · function

```
TArray<FName> FNiagaraUserParameterBindingCustomization::GetNames() const
```

AST · строки 1045–1081

```
1047 Объявляет — TArray<FName> Names;
1049 Если (IsValid() && TargetUserParameterBinding)
1052   Объявляет — TArray<FNiagaraTypeDefinition> AllowedTypes;
1053   Вызывает AllowedTypes.Add(TargetUserParameterBinding->Parameter.GetType())
1055   Объявляет — TArray<FString> AdditionalAllowedClasses;
1056   Объявляет — const FString& AdditionalAllowedClassesMetadata = PropertyHandle->GetProperty()->GetMetaData(TEXT("AdditionalAllowedClasses"));
1057   Если (!AdditionalAllowedClassesMetadata.IsEmpty())
1059     Вызывает AdditionalAllowedClassesMetadata.ParseIntoArray(AdditionalAllowedClasses, TEXT(","), true)
1060     Перебор — for (const FString& AllowedClass : AdditionalAllowedClasses)
1062       Если ( UClass* Class = FindObject<UClass>(nullptr, *AllowedClass) )
1064         Вызывает AllowedTypes.Add(FNiagaraTypeDefinition(Class))
1070   Объявляет — UNiagaraSystem* BaseSystem = BaseSystemWeakPtr.Get();
1071   Перебор — for (const FNiagaraVariable Var : BaseSystem->GetExposedParameters().ReadParameterVariables())
1073     Если (FNiagaraParameterUtilities::IsUserParameter(Var) && AllowedTypes.Contains(Var.GetType()))
1075       Вызывает Names.AddUnique(Var.GetName())
1080 Возвращает Names
```

<a id="sym-381464"></a>

## FNiagaraUserParameterBindingCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1083 · function

```
void FNiagaraUserParameterBindingCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 1083–1096

```
1085 Объявляет — TArray<FName> UserParamNames = GetNames();
1086 Перебор — for (FName UserParamName : UserParamNames)
1088   Объявляет — FText CategoryName = FText();
1089   Объявляет — FString DisplayNameString = FName::NameToDisplayString(UserParamName.ToString(), false);
1090   Объявляет — const FText NameText = FText::FromString(DisplayNameString);
1091   Объявляет — const FText TooltipDesc = FText::Format(LOCTEXT("BindToUserParameter", "Bind to the User Parameter \"{0}\" "), FText::FromString(DisplayNameString));
1092   Объявляет — TSharedPtr<FNiagaraStackAssetAction_VarBind> NewNodeAction(new FNiagaraStackAssetAction_VarBind(UserParamName, CategoryName, NameText, TooltipDesc, 0, FText()));
1094   Вызывает OutAllActions.AddAction(NewNodeAction)
```

<a id="sym-381465"></a>

## FNiagaraUserParameterBindingCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1098 · function

```
TSharedRef<SWidget> FNiagaraUserParameterBindingCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

AST · строки 1098–1111

```
1100 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SNiagaraParameterName) .ParameterName(((FNiagaraStackAssetAction_VarBind* const)InCreateData->Action.Get())->VarName) .IsReadOnly(true) //SNew(STextBlock) //.Text(InCreateData->Action->GetMenuDescription()) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ]
```

<a id="sym-381466"></a>

## FNiagaraUserParameterBindingCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1114 · function

```
void FNiagaraUserParameterBindingCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 1114–1130

```
1116 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
1118   Цикл — for (int32 ActionIndex = 0; ActionIndex < SelectedActions.Num(); ActionIndex++)
1120     Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedActions[ActionIndex];
1122     Если (CurrentAction.IsValid())
1124       Вызывает FSlateApplication::Get().DismissAllMenus()
1125       Объявляет — FNiagaraStackAssetAction_VarBind* EventSourceAction = (FNiagaraStackAssetAction_VarBind*)CurrentAction.Get();
1126       Вызывает ChangeSource(EventSourceAction->VarName)
```

<a id="sym-381467"></a>

## FNiagaraUserParameterBindingCustomization::ChangeSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1132 · function

```
void FNiagaraUserParameterBindingCustomization::ChangeSource(FName InVarName)
```

AST · строки 1132–1148

```
1134 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeUserParameterSource", " Change User Parameter Source to \"{0}\" "), FText::FromName(InVarName)));
1135 Объявляет — TArray<UObject*> Objects;
1136 Вызывает PropertyHandle->GetOuterObjects(Objects)
1137 Перебор — for (UObject* Obj : Objects)
1139   Вызывает Obj->Modify()
1142 Вызывает PropertyHandle->NotifyPreChange()
1143 Вызывает TargetUserParameterBinding->Parameter.SetName(InVarName)
1146 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
1147 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381468"></a>

## FNiagaraUserParameterBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1150 · function

```
void FNiagaraUserParameterBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 1150–1219

```
1152 Записывает в PropertyHandle значение InPropertyHandle
1153 Объявляет — TArray<UObject*> Objects;
1154 Вызывает PropertyHandle->GetOuterObjects(Objects)
1155 Объявляет — bool bAddDefault = true;
1157 Вызывает ObjectCustomizingWeakPtr.Reset()
1158 Вызывает BaseSystemWeakPtr.Reset()
1160 Если (Objects.Num() == 1)
1162   Объявляет — UNiagaraSystem* BaseSystem = Objects[0]->GetTypedOuter<UNiagaraSystem>();
1163   Если (BaseSystem == nullptr)
1165     Если (UNiagaraDataInterface* ObjectAsDataInterface = Cast<UNiagaraDataInterface>(Objects[0]))
1167       Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
1168       Объявляет — FVersionedNiagaraEmitter Emitter;
1169       Вызывает NiagaraEditorModule.GetTargetSystemAndEmitterForDataInterface(ObjectAsDataInterface, BaseSystem, Emitter)
1173   Если (BaseSystem)
1175     Записывает в ObjectCustomizingWeakPtr значение Objects[0]
1176     Записывает в BaseSystemWeakPtr значение BaseSystem
1178     Записывает в TargetUserParameterBinding значение (FNiagaraUserParameterBinding*)PropertyHandle->GetValueBaseAddress((uint8*)Objects[0])
1180     Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SNew(SComboButton) .OnGetMenuContent(this, &FNiagaraUserParameterBindingCustomization::OnGetMenuContent) .ContentPadding(1) .ToolTipText(this, &FNiagaraUserParameterBindingCustomization::GetTooltipText) .ButtonContent() [ SNew(SNiagaraParameterName) .ParameterName(this, &FNiagaraUserParameterBindingCustomization::GetVariableName) .IsReadOnly(true) ] ]
1200     Записывает в bAddDefault значение false
1204 Если (bAddDefault)
1206   Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SNew(STextBlock) .Text(FText::FromString(FName::NameToDisplayString(CastField<FStructProperty>(PropertyHandle->GetProperty())->Struct->GetName(), false))) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-381469"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1222 · function

```
FName FNiagaraMaterialAttributeBindingCustomization::GetNiagaraVariableName() const
```

AST · строки 1222–1229

```
1224 Если (BaseSystem && TargetParameterBinding)
1226   Возвращает TargetParameterBinding->NiagaraVariable.GetName()
1228 Возвращает FName()
```

<a id="sym-381470"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1231 · function

```
FName FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableName() const
```

AST · строки 1231–1238

```
1233 Если (BaseSystem && TargetParameterBinding)
1235   Возвращает TargetParameterBinding->NiagaraChildVariable.GetName()
1237 Возвращает FName()
```

<a id="sym-381471"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1240 · function

```
FText FNiagaraMaterialAttributeBindingCustomization::GetNiagaraCurrentText() const
```

AST · строки 1240–1247

```
1242 Если (BaseSystem && TargetParameterBinding)
1244   Возвращает MakeCurrentText(TargetParameterBinding->NiagaraVariable, TargetParameterBinding->NiagaraChildVariable)
1246 Возвращает FText::FromString(TEXT("Missing"))
```

<a id="sym-381472"></a>

## FNiagaraMaterialAttributeBindingCustomization::MakeCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1250 · function

```
FText FNiagaraMaterialAttributeBindingCustomization::MakeCurrentText(const FNiagaraVariableBase & BaseVar,const FNiagaraVariableBase & ChildVar)
```

AST · строки 1250–1269

```
1252 Если (BaseVar.GetName().IsNone())
1254   Возвращает FText::FromName(NAME_None)
1257 Объявляет — FString DisplayNameString = FName::NameToDisplayString(BaseVar.GetName().ToString(), false);
1258 Объявляет — FNiagaraTypeDefinition TargetType = BaseVar.GetType();
1259 Если (ChildVar.GetName() != NAME_None)
1261   Обновляет DisplayNameString операцией += с TEXT(" \"") + FName::NameToDisplayString(ChildVar.GetName().ToString(), false) + TEXT("\"")
1262   Записывает в TargetType значение ChildVar.GetType()
1265 Обновляет DisplayNameString операцией += с TEXT(" (") + FName::NameToDisplayString(TargetType.GetFName().ToString(), false) + TEXT(")")
1267 Объявляет — const FText NameText = FText::FromString(DisplayNameString);
1268 Возвращает NameText
```

<a id="sym-381473"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1271 · function

```
FText FNiagaraMaterialAttributeBindingCustomization::GetNiagaraTooltipText() const
```

AST · строки 1271–1279

```
1273 Если (BaseSystem && TargetParameterBinding && TargetParameterBinding->NiagaraVariable.IsValid())
1275   Объявляет — FText TooltipDesc = FText::Format(LOCTEXT("MaterialAttributeBindingTooltip", "Bound to the parameter \"{0}\""), MakeCurrentText(TargetParameterBinding->NiagaraVariable, TargetParameterBinding->NiagaraChildVariable));
1276   Возвращает TooltipDesc
1278 Возвращает FText::FromString(TEXT("Missing"))
```

<a id="sym-381474"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnGetNiagaraMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1281 · function

```
TSharedRef<SWidget> FNiagaraMaterialAttributeBindingCustomization::OnGetNiagaraMenuContent() const
```

AST · строки 1281–1304

```
1283 Объявляет — FGraphActionMenuBuilder MenuBuilder;
1285 Объявляет — TSharedRef<SGraphActionMenu> GraphActionMenu = SNew(SGraphActionMenu) .OnActionSelected(const_cast<FNiagaraMaterialAttributeBindingCustomization*>(this), &FNiagaraMaterialAttributeBindingCustomization::OnNiagaraActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(const_cast<FNiagaraMaterialAttributeBindingCustomization*>(this), &FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForNiagaraAction)) .OnCollectAllActions(const_cast<FNiagaraMaterialAttributeBindingCustomization*>(this), &FNiagaraMaterialAttributeBindingCustomization::CollectAllNiagaraActions) .AutoExpandActionMenu(false) .ShowFilterTextBox(true);
1292 Объявляет — TSharedRef<SWidget> MenuContent = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) [ GraphActionMenu ] ];
1302 Вызывает NiagaraParameterButton->SetMenuContentWidgetToFocus(GraphActionMenu->GetFilterTextBox())
1303 Возвращает MenuContent
```

<a id="sym-381475"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetAllowedVariableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1306 · function

```
TArray<FNiagaraTypeDefinition> FNiagaraMaterialAttributeBindingCustomization::GetAllowedVariableTypes() const
```

AST · строки 1306–1386

```
1308 Объявляет — TArray<FNiagaraTypeDefinition> AllowedTypes;
1309 Если (BaseSystem && TargetParameterBinding && PropertyHandle)
1311   Объявляет — TArray<UObject*> Objects;
1312   Вызывает PropertyHandle->GetOuterObjects(Objects)
1314   Если (Objects.Num() == 1)
1316     Объявляет — UNiagaraRendererProperties* RendererProperties = Cast<UNiagaraRendererProperties>(Objects[0]);
1317     Объявляет — TArray<UMaterialInterface*> Materials;
1318     Если (RendererProperties)
1320       Вызывает RendererProperties->GetUsedMaterials(nullptr, Materials)
1324     Объявляет — auto MatchMaterialParameter = [MaterialName=TargetParameterBinding->MaterialParameterName](const FMaterialParameterInfo& InParameter) { return InParameter.Name == MaterialName; };
1330     Объявляет — TArray<FMaterialParameterInfo> TempParameterInfo;
1331     Объявляет — TArray<FGuid> ParameterIds;
1332     Объявляет — bool bHasTextureBinding = false;
1333     Объявляет — bool bHasScalarBinding = false;
1334     Объявляет — bool bHasVectorBinding = false;
1335     Объявляет — bool bHasDoubleVectorBinding = false;
1336     Перебор — for (UMaterialInterface* Material : Materials)
1338       Если (!Material)
1340         Переходит к следующей итерации — continue;
1343       Вызывает Material->GetAllTextureParameterInfo(TempParameterInfo, ParameterIds)
1344       Обновляет bHasTextureBinding операцией |= с TempParameterInfo.ContainsByPredicate(MatchMaterialParameter)
1345       Вызывает TempParameterInfo.Reset()
1347       Вызывает Material->GetAllScalarParameterInfo(TempParameterInfo, ParameterIds)
1348       Обновляет bHasScalarBinding операцией |= с TempParameterInfo.ContainsByPredicate(MatchMaterialParameter)
1349       Вызывает TempParameterInfo.Reset()
1351       Вызывает Material->GetAllVectorParameterInfo(TempParameterInfo, ParameterIds)
1352       Обновляет bHasVectorBinding операцией |= с TempParameterInfo.ContainsByPredicate(MatchMaterialParameter)
1353       Вызывает TempParameterInfo.Reset()
1355       Вызывает Material->GetAllDoubleVectorParameterInfo(TempParameterInfo, ParameterIds)
1356       Обновляет bHasDoubleVectorBinding операцией |= с TempParameterInfo.ContainsByPredicate(MatchMaterialParameter)
1357       Вызывает TempParameterInfo.Reset()
1359       Вызывает ParameterIds.Reset()
1362     Если (bHasTextureBinding)
1364       Вызывает AllowedTypes.AddUnique(FNiagaraTypeDefinition::GetUObjectDef())
1365       Вызывает AllowedTypes.AddUnique(FNiagaraTypeDefinition::GetUTextureDef())
1366       Вызывает AllowedTypes.AddUnique(FNiagaraTypeDefinition::GetUTextureRenderTargetDef())
1368     Если (bHasScalarBinding)
1370       Вызывает AllowedTypes.AddUnique(FNiagaraTypeDefinition::GetFloatDef())
1372     Если (bHasVectorBinding)
1374       Вызывает AllowedTypes.AddUnique(FNiagaraTypeDefinition::GetVec4Def())
1375       Вызывает AllowedTypes.AddUnique(FNiagaraTypeDefinition::GetColorDef())
1376       Вызывает AllowedTypes.AddUnique(FNiagaraTypeDefinition::GetVec2Def())
1377       Вызывает AllowedTypes.AddUnique(FNiagaraTypeDefinition::GetVec3Def())
1379     Если (bHasDoubleVectorBinding)
1381       Вызывает AllowedTypes.AddUnique(FNiagaraTypeDefinition::GetPositionDef())
1385 Возвращает AllowedTypes
```

<a id="sym-381476"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetAllowedVariableTypes::__anonf176f8850202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1326 · function

```
FNiagaraMaterialAttributeBindingCustomization::GetAllowedVariableTypes::__anonf176f8850202(const FMaterialParameterInfo& InParameter)
```

Лямбда AST · строки 1326–1328

```
1325 Захват лямбды — [MaterialName=TargetParameterBinding->MaterialParameterName]
1327 Возвращает InParameter.Name == MaterialName
```

<a id="sym-381477"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1388 · function

```
TArray<TPair<FNiagaraVariableBase,FNiagaraVariableBase>> FNiagaraMaterialAttributeBindingCustomization::GetNiagaraNames() const
```

AST · строки 1388–1497

```
1390 Объявляет — TArray<TPair<FNiagaraVariableBase, FNiagaraVariableBase>> Names;
1391 Объявляет — TArray<FNiagaraVariableBase> BaseVars;
1394 Если (BaseSystem && (BaseEmitter.Emitter || StatelessEmitter) && TargetParameterBinding)
1397   Объявляет — const bool bSystem = true;
1399   Объявляет — const bool bEmitter = true;
1401   Объявляет — const bool bParticles = false;
1402   Объявляет — const bool bUser = true;
1403   Объявляет — const bool bStatic = false;
1404   Записывает в BaseVars значение FNiagaraStackAssetAction_VarBind::FindVariables(BaseSystem, BaseEmitter, bSystem, bEmitter, bParticles, bUser, bStatic)
1406   Объявляет — TArray<FNiagaraScriptDataKey> ScriptDataKeys;
1407   Вызывает ScriptDataKeys.Add(FNiagaraScriptDataKey(nullptr, *BaseSystem->GetSystemSpawnScript()))
1408   Вызывает ScriptDataKeys.Add(FNiagaraScriptDataKey(nullptr, *BaseSystem->GetSystemUpdateScript()))
1409   Если (FVersionedNiagaraEmitterData* EmitterData = BaseEmitter.GetEmitterData())
1411     Объявляет — TArray<UNiagaraScript*> Scripts;
1412     Вызывает EmitterData->GetScripts(Scripts, false)
1413     Перебор — for (UNiagaraScript* Script : Scripts)
1415       Вызывает ScriptDataKeys.Add(FNiagaraScriptDataKey(BaseEmitterHandleId, Script->GetUsage(), Script->GetUsageId()))
1419   Объявляет — TMap<FString, FString> EmitterAlias;
1421   Если (BaseEmitter.Emitter)
1424     Вызывает EmitterAlias.Emplace(FNiagaraConstants::EmitterNamespace.ToString(), BaseEmitter.Emitter->GetUniqueEmitterName())
1427   Объявляет — auto FindCachedDI = [&](const FNiagaraVariableBase& BaseVariable) -> UNiagaraDataInterface* { FNiagaraVariableBase ResolvedVariable; if (BaseVariable.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString)) { //-TODO:stateless:Remove and unify emitter check(BaseEmitter.Emitter); //-TODO:stateless:Remove and unify emitter ResolvedVariable = FNiagaraUtilities::ResolveAliases(BaseVariable, FNiagaraAliasContext() .ChangeEmitterToEmitterName(BaseEmitter.Emitter->GetUniqueEmitterName())); } else { ResolvedVariable = BaseVariable; } for (const FNiagaraScriptDataKey& ScriptDataKey : ScriptDataKeys) { const FNiagaraScriptRuntimeData* ScriptRuntimeData = BaseSystem->GetScriptRuntimeData(ScriptDataKey).Get(); if (ScriptRuntimeData == nullptr) { continue; } for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDataInterfaceData : ScriptRuntimeData->GetResolvedDataInterfaces()) { if (ResolvedDataInterfaceData.ParameterStoreVariable == ResolvedVariable) { return ResolvedDataInterfaceData.ResolvedDataInterface; } } } return BaseVariable.GetType().GetClass()->GetDefaultObject<UNiagaraDataInterface>(); };
1464   Если (BaseVars.Num() > 0)
1466     Объявляет — const TArray<FNiagaraTypeDefinition> AllowedVariableTypes = GetAllowedVariableTypes();
1467     Перебор — for (const FNiagaraVariableBase& BaseVar : BaseVars)
1469       Если (BaseVar.IsDataInterface())
1471         Объявляет — UNiagaraDataInterface* DI = FindCachedDI(BaseVar);
1472         Если (DI && DI->CanExposeVariables())
1474           Объявляет — TArray<FNiagaraVariableBase> ChildVars;
1475           Вызывает DI->GetExposedVariables(ChildVars)
1476           Перебор — for (const FNiagaraVariableBase& ChildVar : ChildVars)
1478             Если (!AllowedVariableTypes.Num() || AllowedVariableTypes.Contains(ChildVar.GetType()))
1480               Вызывает Names.AddUnique(TPair<FNiagaraVariableBase, FNiagaraVariableBase>(BaseVar, ChildVar))
1485       Иначе
1485         Если (!AllowedVariableTypes.Num() || AllowedVariableTypes.Contains(BaseVar.GetType()))
1487           Если (RenderProps && TargetParameterBinding)
1489             Вызывает Names.AddUnique(TPair<FNiagaraVariableBase, FNiagaraVariableBase>(BaseVar, FNiagaraVariableBase()))
1496 Возвращает Names
```

<a id="sym-381478"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraNames::__anonf176f8850302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1429 · function

```
UNiagaraDataInterface * FNiagaraMaterialAttributeBindingCustomization::GetNiagaraNames::__anonf176f8850302(const FNiagaraVariableBase& BaseVariable)
```

Лямбда AST · строки 1429–1462

```
1428 Захват лямбды — [&]
1430 Объявляет — FNiagaraVariableBase ResolvedVariable;
1431 Если (BaseVariable.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
1434   Вызывает check(BaseEmitter.Emitter)
1436   Записывает в ResolvedVariable значение FNiagaraUtilities::ResolveAliases(BaseVariable, FNiagaraAliasContext() .ChangeEmitterToEmitterName(BaseEmitter.Emitter->GetUniqueEmitterName()))
1439 Иначе
1441   Записывает в ResolvedVariable значение BaseVariable
1444 Перебор — for (const FNiagaraScriptDataKey& ScriptDataKey : ScriptDataKeys)
1446   Объявляет — const FNiagaraScriptRuntimeData* ScriptRuntimeData = BaseSystem->GetScriptRuntimeData(ScriptDataKey).Get();
1447   Если (ScriptRuntimeData == nullptr)
1449     Переходит к следующей итерации — continue;
1452   Перебор — for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDataInterfaceData : ScriptRuntimeData->GetResolvedDataInterfaces())
1454     Если (ResolvedDataInterfaceData.ParameterStoreVariable == ResolvedVariable)
1456       Возвращает ResolvedDataInterfaceData.ResolvedDataInterface
1461 Возвращает BaseVariable.GetType().GetClass()->GetDefaultObject<UNiagaraDataInterface>()
```

<a id="sym-381479"></a>

## FNiagaraMaterialAttributeBindingCustomization::CollectAllNiagaraActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1499 · function

```
void FNiagaraMaterialAttributeBindingCustomization::CollectAllNiagaraActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 1499–1514

```
1501 Объявляет — TArray<TPair<FNiagaraVariableBase, FNiagaraVariableBase>> ParamNames = GetNiagaraNames();
1502 Перебор — for (TPair<FNiagaraVariableBase, FNiagaraVariableBase> ParamPair : ParamNames)
1504   Объявляет — FText CategoryName = FText();
1505   Объявляет — const FText NameText = MakeCurrentText(ParamPair.Key, ParamPair.Value);
1506   Объявляет — const FText TooltipDesc = FText::Format(LOCTEXT("BindToNiagaraParameter", "Bind to the Niagara Variable \"{0}\" "), NameText);
1507   Объявляет — FNiagaraStackAssetAction_VarBind* VarBind = new FNiagaraStackAssetAction_VarBind(ParamPair.Key.GetName(), CategoryName, NameText, TooltipDesc, 0, FText());
1509   Записывает в VarBind->BaseVar значение ParamPair.Key
1510   Записывает в VarBind->ChildVar значение ParamPair.Value
1511   Объявляет — TSharedPtr<FNiagaraStackAssetAction_VarBind> NewNodeAction(VarBind);
1512   Вызывает OutAllActions.AddAction(NewNodeAction)
```

<a id="sym-381480"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1517 · function

```
FText FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableText() const
```

AST · строки 1517–1523

```
1520 Объявляет — FName ChildVarName = GetNiagaraChildVariableName();
1521 Объявляет — FText ChildVarNameText = ChildVarName.IsNone() == false ? FText::FromString(TEXT("| ") + ChildVarName.ToString()) : FText::GetEmpty();
1522 Возвращает ChildVarNameText
```

<a id="sym-381481"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1525 · function

```
EVisibility FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableVisibility() const
```

AST · строки 1525–1529

```
1527 Объявляет — FName ChildVarName = GetNiagaraChildVariableName();
1528 Возвращает ChildVarName.IsNone() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-381482"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForNiagaraAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1531 · function

```
TSharedRef<SWidget> FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForNiagaraAction(struct FCreateWidgetForActionData * const InCreateData)
```

AST · строки 1531–1562

```
1533 Объявляет — FName ChildVarName = (((FNiagaraStackAssetAction_VarBind* const)InCreateData->Action.Get())->ChildVar.GetName());
1534 Объявляет — FText ChildVarNameText = ChildVarName.IsNone() == false ? FText::FromString(TEXT("| ") + ChildVarName.ToString()) : FText::GetEmpty();
1535 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0) [ SNew(SNiagaraParameterName) .ParameterName(((FNiagaraStackAssetAction_VarBind* const)InCreateData->Action.Get())->VarName) .IsReadOnly(true) //SNew(STextBlock) //.Text(InCreateData->Action->GetMenuDescription()) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0) [ SNew(STextBlock) .Visibility(ChildVarName.IsNone() ? EVisibility::Collapsed : EVisibility::Visible) .Text(ChildVarNameText) ] ]
```

<a id="sym-381483"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnNiagaraActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1565 · function

```
void FNiagaraMaterialAttributeBindingCustomization::OnNiagaraActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 1565–1581

```
1567 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
1569   Цикл — for (int32 ActionIndex = 0; ActionIndex < SelectedActions.Num(); ActionIndex++)
1571     Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedActions[ActionIndex];
1573     Если (CurrentAction.IsValid())
1575       Вызывает FSlateApplication::Get().DismissAllMenus()
1576       Объявляет — FNiagaraStackAssetAction_VarBind* EventSourceAction = (FNiagaraStackAssetAction_VarBind*)CurrentAction.Get();
1577       Вызывает ChangeNiagaraSource(EventSourceAction)
```

<a id="sym-381484"></a>

## FNiagaraMaterialAttributeBindingCustomization::ChangeNiagaraSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1583 · function

```
void FNiagaraMaterialAttributeBindingCustomization::ChangeNiagaraSource(FNiagaraStackAssetAction_VarBind * InVar)
```

AST · строки 1583–1601

```
1585 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeParameterSource", " Change Parameter Source to \"{0}\" "), FText::FromName(InVar->VarName)));
1586 Объявляет — TArray<UObject*> Objects;
1587 Вызывает PropertyHandle->GetOuterObjects(Objects)
1588 Перебор — for (UObject* Obj : Objects)
1590   Вызывает Obj->Modify()
1593 Вызывает PropertyHandle->NotifyPreChange()
1594 Записывает в TargetParameterBinding->NiagaraVariable значение InVar->BaseVar
1595 Записывает в TargetParameterBinding->NiagaraChildVariable значение InVar->ChildVar
1596 Вызывает TargetParameterBinding->CacheValues(BaseEmitter.Emitter)
1599 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
1600 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381485"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetMaterialCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1603 · function

```
FText FNiagaraMaterialAttributeBindingCustomization::GetMaterialCurrentText() const
```

AST · строки 1603–1610

```
1605 Если (BaseSystem && TargetParameterBinding)
1607   Возвращает FText::FromName(TargetParameterBinding->MaterialParameterName)
1609 Возвращает FText::FromString(TEXT("Missing"))
```

<a id="sym-381486"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetMaterialTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1612 · function

```
FText FNiagaraMaterialAttributeBindingCustomization::GetMaterialTooltipText() const
```

AST · строки 1612–1620

```
1614 Если (BaseSystem && TargetParameterBinding && TargetParameterBinding->MaterialParameterName.IsValid())
1616   Объявляет — FText TooltipDesc = FText::Format(LOCTEXT("MaterialParameterBindingTooltip", "Bound to the parameter \"{0}\""), FText::FromName(TargetParameterBinding->MaterialParameterName));
1617   Возвращает TooltipDesc
1619 Возвращает FText::FromString(TEXT("Missing"))
```

<a id="sym-381487"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnGetMaterialMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1622 · function

```
TSharedRef<SWidget> FNiagaraMaterialAttributeBindingCustomization::OnGetMaterialMenuContent() const
```

AST · строки 1622–1645

```
1624 Объявляет — FGraphActionMenuBuilder MenuBuilder;
1626 Объявляет — TSharedRef<SGraphActionMenu> GraphActionMenu = SNew(SGraphActionMenu) .OnActionSelected(const_cast<FNiagaraMaterialAttributeBindingCustomization*>(this), &FNiagaraMaterialAttributeBindingCustomization::OnMaterialActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(const_cast<FNiagaraMaterialAttributeBindingCustomization*>(this), &FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForMaterialAction)) .OnCollectAllActions(const_cast<FNiagaraMaterialAttributeBindingCustomization*>(this), &FNiagaraMaterialAttributeBindingCustomization::CollectAllMaterialActions) .AutoExpandActionMenu(false) .ShowFilterTextBox(true);
1633 Объявляет — TSharedRef<SWidget> MenuContent = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) [ GraphActionMenu ] ];
1643 Вызывает MaterialParameterButton->SetMenuContentWidgetToFocus(GraphActionMenu->GetFilterTextBox())
1644 Возвращает MenuContent
```

<a id="sym-381488"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetMaterialParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1647 · function

```
void FNiagaraMaterialAttributeBindingCustomization::GetMaterialParameters(TArray<TPair<FName,FString>> & OutBindingNameAndDescription) const
```

AST · строки 1647–1711

```
1649 Объявляет — TSet<FName> AddedParameterNames;
1650 Объявляет — auto TransformMaterialParameterInfo = [&OutBindingNameAndDescription, &AddedParameterNames](UMaterialInterface* Material, TArray<FMaterialParameterInfo>& ParameterInfos) { for (const FMaterialParameterInfo& ParameterInfo : ParameterInfos) { if (ParameterInfo.Association != EMaterialParameterAssociation::GlobalParameter) { continue; } if (AddedParameterNames.Contains(ParameterInfo.Name)) { continue; } AddedParameterNames.Add(ParameterInfo.Name); FString ParameterDesc; Material->GetParameterDesc(ParameterInfo, ParameterDesc); OutBindingNameAndDescription.Emplace(ParameterInfo.Name, ParameterDesc); } ParameterInfos.Reset(); };
1672 Если (BaseSystem && TargetParameterBinding && PropertyHandle)
1674   Объявляет — TArray<UObject*> Objects;
1675   Вызывает PropertyHandle->GetOuterObjects(Objects)
1677   Если (Objects.Num() == 1)
1679     Объявляет — UNiagaraRendererProperties* RendererProperties = Cast<UNiagaraRendererProperties>(Objects[0]);
1680     Объявляет — TArray<UMaterialInterface*> Materials;
1681     Если (RendererProperties)
1683       Вызывает RendererProperties->GetUsedMaterials(nullptr, Materials)
1686     Объявляет — TArray<FMaterialParameterInfo> TempParameterInfo;
1687     Объявляет — TArray<FGuid> ParameterIds;
1688     Перебор — for (UMaterialInterface* Material : Materials)
1690       Если (!Material)
1692         Переходит к следующей итерации — continue;
1695       Вызывает Material->GetAllTextureParameterInfo(TempParameterInfo, ParameterIds)
1696       Вызывает TransformMaterialParameterInfo(Material, TempParameterInfo)
1698       Вызывает Material->GetAllScalarParameterInfo(TempParameterInfo, ParameterIds)
1699       Вызывает TransformMaterialParameterInfo(Material, TempParameterInfo)
1701       Вызывает Material->GetAllVectorParameterInfo(TempParameterInfo, ParameterIds)
1702       Вызывает TransformMaterialParameterInfo(Material, TempParameterInfo)
1704       Вызывает Material->GetAllDoubleVectorParameterInfo(TempParameterInfo, ParameterIds)
1705       Вызывает TransformMaterialParameterInfo(Material, TempParameterInfo)
1707       Вызывает ParameterIds.Reset()
```

<a id="sym-381489"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetMaterialParameters::__anonf176f8850402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1652 · function

```
FNiagaraMaterialAttributeBindingCustomization::GetMaterialParameters::__anonf176f8850402(UMaterialInterface* Material, TArray<FMaterialParameterInfo>& ParameterInfos)
```

Лямбда AST · строки 1652–1670

```
1651 Захват лямбды — [&OutBindingNameAndDescription, &AddedParameterNames]
1653 Перебор — for (const FMaterialParameterInfo& ParameterInfo : ParameterInfos)
1655   Если (ParameterInfo.Association != EMaterialParameterAssociation::GlobalParameter)
1657     Переходит к следующей итерации — continue;
1659   Если (AddedParameterNames.Contains(ParameterInfo.Name))
1661     Переходит к следующей итерации — continue;
1663   Вызывает AddedParameterNames.Add(ParameterInfo.Name)
1665   Объявляет — FString ParameterDesc;
1666   Вызывает Material->GetParameterDesc(ParameterInfo, ParameterDesc)
1667   Вызывает OutBindingNameAndDescription.Emplace(ParameterInfo.Name, ParameterDesc)
1669 Вызывает ParameterInfos.Reset()
```

<a id="sym-381490"></a>

## FNiagaraMaterialAttributeBindingCustomization::CollectAllMaterialActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1713 · function

```
void FNiagaraMaterialAttributeBindingCustomization::CollectAllMaterialActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 1713–1732

```
1715 Объявляет — TArray<TPair<FName, FString>> MaterialParameters;
1716 Вызывает GetMaterialParameters(MaterialParameters)
1718 Перебор — for (const TPair<FName, FString>& Parameter : MaterialParameters)
1720   Объявляет — TSharedPtr<FNiagaraStackAssetAction_VarBind> NewNodeAction( new FNiagaraStackAssetAction_VarBind( Parameter.Key, FText(), FText::FromName(Parameter.Key), FNiagaraRendererMaterialParameterCustomization::GetMaterialBindingTooltip(Parameter.Key, Parameter.Value), 0, FText() ) );
1730   Вызывает OutAllActions.AddAction(NewNodeAction)
```

<a id="sym-381491"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForMaterialAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1734 · function

```
TSharedRef<SWidget> FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForMaterialAction(struct FCreateWidgetForActionData * const InCreateData)
```

AST · строки 1734–1744

```
1736 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(InCreateData->Action->GetMenuDescription()) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ]
```

<a id="sym-381492"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnMaterialActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1747 · function

```
void FNiagaraMaterialAttributeBindingCustomization::OnMaterialActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 1747–1763

```
1749 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
1751   Цикл — for (int32 ActionIndex = 0; ActionIndex < SelectedActions.Num(); ActionIndex++)
1753     Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedActions[ActionIndex];
1755     Если (CurrentAction.IsValid())
1757       Вызывает FSlateApplication::Get().DismissAllMenus()
1758       Объявляет — FNiagaraStackAssetAction_VarBind* EventSourceAction = (FNiagaraStackAssetAction_VarBind*)CurrentAction.Get();
1759       Вызывает ChangeMaterialSource(EventSourceAction->VarName)
```

<a id="sym-381493"></a>

## FNiagaraMaterialAttributeBindingCustomization::ChangeMaterialSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1765 · function

```
void FNiagaraMaterialAttributeBindingCustomization::ChangeMaterialSource(FName InVarName)
```

AST · строки 1765–1781

```
1767 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeParameterSource", " Change Parameter Source to \"{0}\" "), FText::FromName(InVarName)));
1768 Объявляет — TArray<UObject*> Objects;
1769 Вызывает PropertyHandle->GetOuterObjects(Objects)
1770 Перебор — for (UObject* Obj : Objects)
1772   Вызывает Obj->Modify()
1775 Вызывает PropertyHandle->NotifyPreChange()
1776 Записывает в TargetParameterBinding->MaterialParameterName значение InVarName
1779 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
1780 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381494"></a>

## FNiagaraMaterialAttributeBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1783 · function

```
void FNiagaraMaterialAttributeBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 1783–1804

```
1785 Записывает в PropertyHandle значение InPropertyHandle
1786 Объявляет — bool bAddDefault = true;
1789 Если (bAddDefault)
1791   Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SNew(STextBlock) .Text(LOCTEXT("ParamHeaderValue", "Binding")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-381495"></a>

## FNiagaraMaterialAttributeBindingCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1807 · function

```
void FNiagaraMaterialAttributeBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1807–1902

```
1809 Записывает в RenderProps значение nullptr
1810 Записывает в BaseSystem значение nullptr
1811 Записывает в BaseEmitter значение FVersionedNiagaraEmitter()
1812 Записывает в BaseEmitterHandleId значение FGuid()
1814 Объявляет — TArray<UObject*> Objects;
1815 Вызывает PropertyHandle->GetOuterObjects(Objects)
1816 Если (Objects.Num() == 1)
1818   Записывает в RenderProps значение Cast<UNiagaraRendererProperties>(Objects[0])
1819   Записывает в BaseSystem значение Objects[0]->GetTypedOuter<UNiagaraSystem>()
1820   Если (RenderProps)
1822     Записывает в BaseEmitter значение RenderProps->GetOuterEmitter()
1823     Если (BaseEmitter.Emitter != nullptr)
1825       Объявляет — const FNiagaraEmitterHandle* EmitterHandle = BaseSystem != nullptr ? BaseSystem->GetEmitterHandles().FindByPredicate([this] (const FNiagaraEmitterHandle& EmitterHandle) { return EmitterHandle.GetInstance().Emitter == BaseEmitter.Emitter; }) : nullptr;
1829       Записывает в BaseEmitterHandleId значение EmitterHandle != nullptr ? EmitterHandle->GetId() : FGuid()
1832     Записывает в StatelessEmitter значение RenderProps->GetTypedOuter<UNiagaraStatelessEmitter>()
1835   Если (BaseSystem)
1837     Записывает в TargetParameterBinding значение (FNiagaraMaterialAttributeBinding*)PropertyHandle->GetValueBaseAddress((uint8*)Objects[0])
1839     Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = StructPropertyHandle->GetChildHandle(0);
1840     Объявляет — FDetailWidgetRow& RowMaterial = ChildBuilder.AddCustomRow(FText::GetEmpty());
1841     Операция — RowMaterial .NameContent() [ ChildPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SAssignNew(MaterialParameterButton, SComboButton) .OnGetMenuContent(this, &FNiagaraMaterialAttributeBindingCustomization::OnGetMaterialMenuContent) .ContentPadding(1) .ToolTipText(this, &FNiagaraMaterialAttributeBindingCustomization::GetMaterialTooltipText) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ButtonContent() [ SNew(STextBlock) .Text(this, &FNiagaraMaterialAttributeBindingCustomization::GetMaterialCurrentText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
1863     Записывает в ChildPropertyHandle значение StructPropertyHandle->GetChildHandle(1)
1864     Объявляет — FDetailWidgetRow& RowNiagara = ChildBuilder.AddCustomRow(FText::GetEmpty());
1865     Операция — RowNiagara .NameContent() [ ChildPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SAssignNew(NiagaraParameterButton, SComboButton) .OnGetMenuContent(this, &FNiagaraMaterialAttributeBindingCustomization::OnGetNiagaraMenuContent) .ContentPadding(1) .ToolTipText(this, &FNiagaraMaterialAttributeBindingCustomization::GetNiagaraTooltipText) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5, 0) [ SNew(SNiagaraParameterName) .ParameterName(this, &FNiagaraMaterialAttributeBindingCustomization::GetNiagaraVariableName) .IsReadOnly(true) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5, 0) [ SNew(STextBlock) .Visibility(this, &FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableVisibility) .Text(this, &FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableText) ] ] ]
```

<a id="sym-381496"></a>

## FNiagaraMaterialAttributeBindingCustomization::CustomizeChildren::__anonf176f8850502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1827 · function

```
FNiagaraMaterialAttributeBindingCustomization::CustomizeChildren::__anonf176f8850502(const FNiagaraEmitterHandle& EmitterHandle)
```

Лямбда AST · строки 1827–1827

```
1826 Захват лямбды — [this]
1827 Возвращает EmitterHandle.GetInstance().Emitter == BaseEmitter.Emitter
```

<a id="sym-381497"></a>

## FNiagaraDataInterfaceBindingCustomization::GetVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1906 · function

```
FName FNiagaraDataInterfaceBindingCustomization::GetVariableName() const
```

AST · строки 1906–1913

```
1908 Если (BaseStage && TargetDataInterfaceBinding)
1910   Возвращает (TargetDataInterfaceBinding->BoundVariable.GetName())
1912 Возвращает FName()
```

<a id="sym-381498"></a>

## FNiagaraDataInterfaceBindingCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1915 · function

```
FText FNiagaraDataInterfaceBindingCustomization::GetCurrentText() const
```

AST · строки 1915–1922

```
1917 Если (BaseStage && TargetDataInterfaceBinding)
1919   Возвращает FText::FromName(TargetDataInterfaceBinding->BoundVariable.GetName())
1921 Возвращает FText::FromString(TEXT("Missing"))
```

<a id="sym-381499"></a>

## FNiagaraDataInterfaceBindingCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1924 · function

```
FText FNiagaraDataInterfaceBindingCustomization::GetTooltipText() const
```

AST · строки 1924–1938

```
1926 Если (BaseStage && TargetDataInterfaceBinding)
1928   Если (TargetDataInterfaceBinding->BoundVariable.IsValid())
1930     Возвращает FText::Format(LOCTEXT("DataInterfaceBindingTooltip", "Bound to the user parameter \"{0}\""), FText::FromName(TargetDataInterfaceBinding->BoundVariable.GetName()))
1932   Иначе
1934     Возвращает LOCTEXT("DataInterfaceBindingTooltip_Unbound", "Currently not bound to any data interface")
1937 Возвращает FText::FromString(TEXT("Missing"))
```

<a id="sym-381500"></a>

## FNiagaraDataInterfaceBindingCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1940 · function

```
TSharedRef<SWidget> FNiagaraDataInterfaceBindingCustomization::OnGetMenuContent() const
```

AST · строки 1940–1958

```
1942 Объявляет — FGraphActionMenuBuilder MenuBuilder;
1944 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) [ SNew(SGraphActionMenu) .OnActionSelected(const_cast<FNiagaraDataInterfaceBindingCustomization*>(this), &FNiagaraDataInterfaceBindingCustomization::OnActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(const_cast<FNiagaraDataInterfaceBindingCustomization*>(this), &FNiagaraDataInterfaceBindingCustomization::OnCreateWidgetForAction)) .OnCollectAllActions(const_cast<FNiagaraDataInterfaceBindingCustomization*>(this), &FNiagaraDataInterfaceBindingCustomization::CollectAllActions) .AutoExpandActionMenu(false) .ShowFilterTextBox(true) ] ]
```

<a id="sym-381501"></a>

## FNiagaraDataInterfaceBindingCustomization::GetNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1960 · function

```
TArray<FName> FNiagaraDataInterfaceBindingCustomization::GetNames() const
```

AST · строки 1960–2008

```
1962 Объявляет — TArray<FName> Names;
1964 Если (BaseStage && TargetDataInterfaceBinding)
1966   Если (FVersionedNiagaraEmitterData* EmitterData = BaseStage->GetEmitterData())
1969     Объявляет — TArray<UNiagaraScript*> AllScripts;
1970     Вызывает EmitterData->GetScripts(AllScripts, false)
1972     Объявляет — TArray<UNiagaraGraph*> Graphs;
1973     Перебор — for (const UNiagaraScript* Script : AllScripts)
1975       Если (const UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(Script->GetLatestSource()))
1977         Вызывает Graphs.AddUnique(Source->NodeGraph)
1981     Перебор — for (const UNiagaraGraph* Graph : Graphs)
1983       Объявляет — TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection> ParameterReferenceMap = Graph->GetParameterReferenceMap();
1984       Вызывает ParameterReferenceMap.KeySort([](const FNiagaraVariable& A, const FNiagaraVariable& B) { return A.GetName().LexicalLess(B.GetName()); })
1985       Перебор — for (const auto& ParameterToReferences : ParameterReferenceMap)
1987         Объявляет — const FNiagaraVariable& ParameterVariable = ParameterToReferences.Key;
1988         Объявляет — FNiagaraParameterHandle Handle(ParameterVariable.GetName());
1989         Объявляет — bool bIsValidNamespace = Handle.IsEmitterHandle() || Handle.IsSystemHandle() || Handle.IsOutputHandle() || Handle.IsParticleAttributeHandle() || Handle.IsTransientHandle() || Handle.IsStackContextHandle();
1990         Если (ParameterVariable.IsDataInterface() && bIsValidNamespace)
1992           Объявляет — const UClass* Class = ParameterVariable.GetType().GetClass();
1993           Если (Class)
1995             Объявляет — const UObject* DefaultObjDI = Class->GetDefaultObject();
1996             Если (DefaultObjDI != nullptr && DefaultObjDI->IsA<UNiagaraDataInterfaceRWBase>())
1998               Вызывает Names.AddUnique(ParameterVariable.GetName())
2007 Возвращает Names
```

<a id="sym-381502"></a>

## FNiagaraDataInterfaceBindingCustomization::GetNames::__anonf176f8850602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 1984 · function

```
FNiagaraDataInterfaceBindingCustomization::GetNames::__anonf176f8850602(const FNiagaraVariable& A, const FNiagaraVariable& B)
```

Лямбда AST · строки 1984–1984

```
1984 Захват лямбды — []
1984 Возвращает A.GetName().LexicalLess(B.GetName())
```

<a id="sym-381503"></a>

## FNiagaraDataInterfaceBindingCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2010 · function

```
void FNiagaraDataInterfaceBindingCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 2010–2023

```
2012 Объявляет — TArray<FName> UserParamNames = GetNames();
2013 Перебор — for (FName UserParamName : UserParamNames)
2015   Объявляет — FText CategoryName = FText();
2016   Объявляет — FString DisplayNameString = FName::NameToDisplayString(UserParamName.ToString(), false);
2017   Объявляет — const FText NameText = FText::FromString(DisplayNameString);
2018   Объявляет — const FText TooltipDesc = FText::Format(LOCTEXT("BindToDataInterface", "Bind to the User Parameter \"{0}\" "), FText::FromString(DisplayNameString));
2019   Объявляет — TSharedPtr<FNiagaraStackAssetAction_VarBind> NewNodeAction(new FNiagaraStackAssetAction_VarBind(UserParamName, CategoryName, NameText, TooltipDesc, 0, FText()));
2021   Вызывает OutAllActions.AddAction(NewNodeAction)
```

<a id="sym-381504"></a>

## FNiagaraDataInterfaceBindingCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2025 · function

```
TSharedRef<SWidget> FNiagaraDataInterfaceBindingCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

AST · строки 2025–2038

```
2027 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SNiagaraParameterName) .ParameterName(((FNiagaraStackAssetAction_VarBind* const)InCreateData->Action.Get())->VarName) .IsReadOnly(true) //SNew(STextBlock) //.Text(InCreateData->Action->GetMenuDescription()) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ]
```

<a id="sym-381505"></a>

## FNiagaraDataInterfaceBindingCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2041 · function

```
void FNiagaraDataInterfaceBindingCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 2041–2057

```
2043 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
2045   Цикл — for (int32 ActionIndex = 0; ActionIndex < SelectedActions.Num(); ActionIndex++)
2047     Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedActions[ActionIndex];
2049     Если (CurrentAction.IsValid())
2051       Вызывает FSlateApplication::Get().DismissAllMenus()
2052       Объявляет — FNiagaraStackAssetAction_VarBind* EventSourceAction = (FNiagaraStackAssetAction_VarBind*)CurrentAction.Get();
2053       Вызывает ChangeSource(EventSourceAction->VarName)
```

<a id="sym-381506"></a>

## FNiagaraDataInterfaceBindingCustomization::ChangeSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2059 · function

```
void FNiagaraDataInterfaceBindingCustomization::ChangeSource(FName InVarName)
```

AST · строки 2059–2073

```
2061 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeDataParameterSource", " Change Data Interface Source to \"{0}\" "), FText::FromName(InVarName)));
2062 Объявляет — TArray<UObject*> Objects;
2063 Вызывает PropertyHandle->GetOuterObjects(Objects)
2064 Перебор — for (UObject* Obj : Objects)
2066   Вызывает Obj->Modify()
2069 Вызывает PropertyHandle->NotifyPreChange()
2070 Вызывает TargetDataInterfaceBinding->BoundVariable.SetName(InVarName)
2071 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
2072 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381507"></a>

## FNiagaraDataInterfaceBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2075 · function

```
void FNiagaraDataInterfaceBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 2075–2157

```
2077 Записывает в PropertyHandle значение InPropertyHandle
2078 Объявляет — TArray<UObject*> Objects;
2079 Вызывает PropertyHandle->GetOuterObjects(Objects)
2081 Вызывает PropertyHandle->MarkResetToDefaultCustomized(true)
2083 Объявляет — bool bAddDefault = true;
2084 Если (Objects.Num() == 1)
2086   Записывает в BaseStage значение Cast<UNiagaraSimulationStageBase>(Objects[0])
2087   Если (BaseStage)
2089     Записывает в TargetDataInterfaceBinding значение (FNiagaraVariableDataInterfaceBinding*)PropertyHandle->GetValueBaseAddress((uint8*)Objects[0])
2091     Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(250.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FNiagaraDataInterfaceBindingCustomization::OnGetMenuContent) .ContentPadding(1) .ToolTipText(this, &FNiagaraDataInterfaceBindingCustomization::GetTooltipText) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ButtonContent() [ SNew(SNiagaraParameterName) .ParameterName(this, &FNiagaraDataInterfaceBindingCustomization::GetVariableName) .IsReadOnly(true) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ResetToDefaultToolTip", "Reset to Default")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(this, &FNiagaraDataInterfaceBindingCustomization::IsResetToDefaultsVisible) .OnClicked(this, &FNiagaraDataInterfaceBindingCustomization::OnResetToDefaultsClicked) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
2137     Записывает в bAddDefault значение false
2142 Если (bAddDefault)
2144   Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SNew(STextBlock) .Text(FText::FromString(FName::NameToDisplayString(CastField<FStructProperty>(PropertyHandle->GetProperty())->Struct->GetName(), false))) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-381508"></a>

## FNiagaraDataInterfaceBindingCustomization::IsResetToDefaultsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2159 · function

```
EVisibility FNiagaraDataInterfaceBindingCustomization::IsResetToDefaultsVisible() const
```

AST · строки 2159–2162

```
2161 Возвращает TargetDataInterfaceBinding->BoundVariable.IsValid() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-381509"></a>

## FNiagaraDataInterfaceBindingCustomization::OnResetToDefaultsClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2164 · function

```
FReply FNiagaraDataInterfaceBindingCustomization::OnResetToDefaultsClicked()
```

AST · строки 2164–2169

```
2166 Вызывает ChangeSource(NAME_None)
2168 Возвращает FReply::Handled()
```

<a id="sym-381510"></a>

## FNiagaraScriptVariableBindingCustomization::GetVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2172 · function

```
FName FNiagaraScriptVariableBindingCustomization::GetVariableName() const
```

AST · строки 2172–2179

```
2174 Если (TargetVariableBinding && TargetVariableBinding->IsValid())
2176   Возвращает (TargetVariableBinding->Name)
2178 Возвращает FName()
```

<a id="sym-381511"></a>

## FNiagaraScriptVariableBindingCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2181 · function

```
FText FNiagaraScriptVariableBindingCustomization::GetCurrentText() const
```

AST · строки 2181–2188

```
2183 Если (TargetVariableBinding && TargetVariableBinding->IsValid())
2185   Возвращает FText::FromName(TargetVariableBinding->Name)
2187 Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-381512"></a>

## FNiagaraScriptVariableBindingCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2190 · function

```
FText FNiagaraScriptVariableBindingCustomization::GetTooltipText() const
```

AST · строки 2190–2198

```
2192 Если (TargetVariableBinding && TargetVariableBinding->IsValid())
2194   Объявляет — FText TooltipDesc = FText::Format(LOCTEXT("BindingTooltip", "Use the variable \"{0}\" if it is defined, otherwise use the type's default value."), FText::FromName(TargetVariableBinding->Name));
2195   Возвращает TooltipDesc
2197 Возвращает FText::FromString(TEXT("There is no default binding selected."))
```

<a id="sym-381513"></a>

## FNiagaraScriptVariableBindingCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2200 · function

```
TSharedRef<SWidget> FNiagaraScriptVariableBindingCustomization::OnGetMenuContent() const
```

AST · строки 2200–2218

```
2202 Объявляет — FGraphActionMenuBuilder MenuBuilder;
2204 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) [ SNew(SGraphActionMenu) .OnActionSelected(const_cast<FNiagaraScriptVariableBindingCustomization*>(this), &FNiagaraScriptVariableBindingCustomization::OnActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(const_cast<FNiagaraScriptVariableBindingCustomization*>(this), &FNiagaraScriptVariableBindingCustomization::OnCreateWidgetForAction)) .OnCollectAllActions(const_cast<FNiagaraScriptVariableBindingCustomization*>(this), &FNiagaraScriptVariableBindingCustomization::CollectAllActions) .AutoExpandActionMenu(false) .ShowFilterTextBox(true) ] ]
```

<a id="sym-381514"></a>

## FNiagaraScriptVariableBindingCustomization::GetGraphParameterBindingActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2220 · function

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FNiagaraScriptVariableBindingCustomization::GetGraphParameterBindingActions(const UNiagaraGraph * Graph)
```

AST · строки 2220–2267

```
2222 Объявляет — TArray<FName> Names;
2223 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> OutActions;
2225 Перебор — for (const FNiagaraParameterMapHistory& History : UNiagaraNodeParameterMapBase::GetParameterMaps(Graph))
2227   Перебор — for (const FNiagaraVariable& Var : History.Variables)
2229     Объявляет — FString Namespace = FNiagaraParameterUtilities::GetNamespace(Var);
2230     Если (Namespace == TEXT("Module."))
2233       Переходит к следующей итерации — continue;
2235     Если (Var.GetType() == BaseScriptVariable->Variable.GetType())
2237       Вызывает Names.AddUnique(Var.GetName())
2242 Перебор — for (const auto& Var : Graph->GetParameterReferenceMap())
2244   Объявляет — FString Namespace = FNiagaraParameterUtilities::GetNamespace(Var.Key);
2245   Если (Namespace == TEXT("Module."))
2248     Переходит к следующей итерации — continue;
2250   Если (Var.Key.GetType() == BaseScriptVariable->Variable.GetType())
2252     Вызывает Names.AddUnique(Var.Key.GetName())
2256 Перебор — for (const FName& Name : Names)
2258   Объявляет — const FText NameText = FText::FromName(Name);
2259   Объявляет — const FText TooltipDesc = FText::Format(LOCTEXT("SetFunctionPopupTooltip", "Use the variable \"{0}\" "), NameText);
2260   Объявляет — TSharedPtr<FNiagaraStackAssetAction_VarBind> NewNodeAction( new FNiagaraStackAssetAction_VarBind(Name, FText(), NameText, TooltipDesc, 0, FText()) );
2263   Вызывает OutActions.Add(NewNodeAction)
2266 Возвращает OutActions
```

<a id="sym-381515"></a>

## FNiagaraScriptVariableBindingCustomization::GetEngineConstantBindingActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2269 · function

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FNiagaraScriptVariableBindingCustomization::GetEngineConstantBindingActions()
```

AST · строки 2269–2292

```
2271 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> OutActions;
2273 Перебор — for (const FNiagaraVariable& Parameter : FNiagaraConstants::GetEngineConstants())
2275   Если (BaseScriptVariable->Variable.GetType() != Parameter.GetType())
2278     Переходит к следующей итерации — continue;
2281   Объявляет — const FName& Name = Parameter.GetName();
2282   Объявляет — const FText NameText = FText::FromName(Name);
2283   Объявляет — const FText TooltipDesc = FText::Format(LOCTEXT("SetFunctionPopupTooltip", "Use the variable \"{0}\" "), NameText);
2285   Объявляет — TSharedPtr<FNiagaraStackAssetAction_VarBind> NewNodeAction( new FNiagaraStackAssetAction_VarBind(Name, FText(), NameText, TooltipDesc, 0, FText()) );
2288   Вызывает OutActions.Add(NewNodeAction)
2291 Возвращает OutActions
```

<a id="sym-381516"></a>

## FNiagaraScriptVariableBindingCustomization::GetLibraryParameterBindingActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2294 · function

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FNiagaraScriptVariableBindingCustomization::GetLibraryParameterBindingActions()
```

AST · строки 2294–2346

```
2296 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> OutActions;
2298 Объявляет — auto GetAvailableParameterDefinitions = [this]()->TArray<UNiagaraParameterDefinitions*> { const bool bSkipSubscribed = false; if (BaseGraph) { TSharedPtr<INiagaraParameterDefinitionsSubscriberViewModel> ParameterDefinitionsSubscriberViewModel = FNiagaraEditorUtilities::GetOwningLibrarySubscriberViewModelForGraph(BaseGraph); if (ParameterDefinitionsSubscriberViewModel.IsValid()) { return ParameterDefinitionsSubscriberViewModel->GetAvailableParameterDefinitions(bSkipSubscribed); } } else if (BaseLibrary) { return BaseLibrary->GetAvailableParameterDefinitions(bSkipSubscribed); } checkf(false, TEXT("Script variable did not have a valid outer UNiagaraGraph or UNiagaraParameterDefinitions!")); return TArray<UNiagaraParameterDefinitions*>(); };
2316 Объявляет — const TArray<UNiagaraParameterDefinitions*> AvailableParameterDefinitions = GetAvailableParameterDefinitions();
2317 Перебор — for (UNiagaraParameterDefinitions* ParameterDefinitions : AvailableParameterDefinitions)
2319   Перебор — for(const UNiagaraScriptVariable* LibraryScriptVar : ParameterDefinitions->GetParametersConst())
2321     Если (BaseScriptVariable->Variable.GetType() != LibraryScriptVar->Variable.GetType())
2324       Переходит к следующей итерации — continue;
2326     Иначе
2326       Если (BaseScriptVariable->Metadata.GetVariableGuid() == LibraryScriptVar->Metadata.GetVariableGuid())
2329         Переходит к следующей итерации — continue;
2332     Объявляет — const FName& Name = LibraryScriptVar->Variable.GetName();
2333     Объявляет — const FText NameText = FText::FromName(Name);
2334     Объявляет — const FText TooltipDesc = FText::Format(LOCTEXT("SetFunctionPopupTooltip", "Use the variable \"{0}\" "), NameText);
2336     Объявляет — FScriptVarBindingNameSubscriptionArgs SubscriptionArgs(ParameterDefinitions, LibraryScriptVar, BaseScriptVariable);
2338     Объявляет — TSharedPtr<FNiagaraStackAssetAction_VarBind> NewNodeAction( new FNiagaraStackAssetAction_VarBind(Name, FText(), NameText, TooltipDesc, 0, FText(), SubscriptionArgs) );
2341     Вызывает OutActions.Add(NewNodeAction)
2345 Возвращает OutActions
```

<a id="sym-381517"></a>

## FNiagaraScriptVariableBindingCustomization::GetLibraryParameterBindingActions::__anonf176f8850702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2298 · function

```
TArray<UNiagaraParameterDefinitions * > FNiagaraScriptVariableBindingCustomization::GetLibraryParameterBindingActions::__anonf176f8850702()
```

Лямбда AST · строки 2298–2314

```
2298 Захват лямбды — [this]
2299 Объявляет — const bool bSkipSubscribed = false;
2300 Если (BaseGraph)
2302   Объявляет — TSharedPtr<INiagaraParameterDefinitionsSubscriberViewModel> ParameterDefinitionsSubscriberViewModel = FNiagaraEditorUtilities::GetOwningLibrarySubscriberViewModelForGraph(BaseGraph);
2303   Если (ParameterDefinitionsSubscriberViewModel.IsValid())
2305     Возвращает ParameterDefinitionsSubscriberViewModel->GetAvailableParameterDefinitions(bSkipSubscribed)
2308 Иначе
2308   Если (BaseLibrary)
2310     Возвращает BaseLibrary->GetAvailableParameterDefinitions(bSkipSubscribed)
2312 Вызывает checkf(false, TEXT("Script variable did not have a valid outer UNiagaraGraph or UNiagaraParameterDefinitions!"))
2313 Возвращает TArray<UNiagaraParameterDefinitions*>()
```

<a id="sym-381518"></a>

## FNiagaraScriptVariableBindingCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2348 · function

```
void FNiagaraScriptVariableBindingCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 2348–2372

```
2350 Если (BaseGraph)
2352   Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : GetGraphParameterBindingActions(BaseGraph))
2354     Вызывает OutAllActions.AddAction(Action)
2359 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : GetEngineConstantBindingActions())
2361   Вызывает OutAllActions.AddAction(Action)
2365 Если (BaseGraph != nullptr || ALLOW_LIBRARY_TO_LIBRARY_DEFAULT_BINDING)
2367   Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : GetLibraryParameterBindingActions())
2369     Вызывает OutAllActions.AddAction(Action)
```

<a id="sym-381519"></a>

## FNiagaraScriptVariableBindingCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2374 · function

```
TSharedRef<SWidget> FNiagaraScriptVariableBindingCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

AST · строки 2374–2385

```
2376 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SNiagaraParameterName) .ParameterName(((FNiagaraStackAssetAction_VarBind* const)InCreateData->Action.Get())->VarName) .IsReadOnly(true) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ]
```

<a id="sym-381520"></a>

## FNiagaraScriptVariableBindingCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2387 · function

```
void FNiagaraScriptVariableBindingCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 2387–2436

```
2389 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
2391   Перебор — for (auto& CurrentAction : SelectedActions)
2393     Если (CurrentAction.IsValid())
2395       Вызывает FSlateApplication::Get().DismissAllMenus()
2396       Объявляет — FNiagaraStackAssetAction_VarBind* EventSourceAction = (FNiagaraStackAssetAction_VarBind*)CurrentAction.Get();
2397       Объявляет — UNiagaraParameterDefinitions* SourceParameterDefinitions = EventSourceAction->LibraryNameSubscriptionArgs.SourceParameterDefinitions;
2398       Объявляет — const UNiagaraScriptVariable* SourceScriptVar = EventSourceAction->LibraryNameSubscriptionArgs.SourceScriptVar;
2400       Вызывает ChangeSource(EventSourceAction->VarName)
2403       Если (BaseLibrary != nullptr)
2406         Вызывает BaseLibrary->UnsubscribeBindingNameFromExternalParameterDefinitions(BaseScriptVariable->Metadata.GetVariableGuid())
2410         Если (ALLOW_LIBRARY_TO_LIBRARY_DEFAULT_BINDING && SourceParameterDefinitions != nullptr)
2412           Вызывает BaseLibrary->SubscribeBindingNameToExternalParameterDefinitions( SourceParameterDefinitions, SourceScriptVar->Metadata.GetVariableGuid(), BaseScriptVariable->Metadata.GetVariableGuid() )
2419       Иначе
2419         Если (BaseGraph != nullptr && SourceParameterDefinitions != nullptr)
2422           Если (BaseGraph->GetMetaData(EventSourceAction->LibraryNameSubscriptionArgs.SourceScriptVar->Variable).IsSet() == false)
2424             Вызывает BaseGraph->AddParameter(EventSourceAction->LibraryNameSubscriptionArgs.SourceScriptVar)
2426             Объявляет — TSharedPtr<INiagaraParameterDefinitionsSubscriberViewModel> ParameterDefinitionsSubscriberViewModel = FNiagaraEditorUtilities::GetOwningLibrarySubscriberViewModelForGraph(BaseGraph);
2427             Если (ParameterDefinitionsSubscriberViewModel.IsValid() && ParameterDefinitionsSubscriberViewModel->GetSubscribedParameterDefinitions().Contains(SourceParameterDefinitions) == false)
2429               Вызывает ParameterDefinitionsSubscriberViewModel->SubscribeToParameterDefinitions(SourceParameterDefinitions)
```

<a id="sym-381521"></a>

## FNiagaraScriptVariableBindingCustomization::ChangeSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2438 · function

```
void FNiagaraScriptVariableBindingCustomization::ChangeSource(FName InVarName)
```

AST · строки 2438–2452

```
2440 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeBinding", " Change default binding to \"{0}\" "), FText::FromName(InVarName)));
2441 Объявляет — TArray<UObject*> Objects;
2442 Вызывает PropertyHandle->GetOuterObjects(Objects)
2443 Перебор — for (UObject* Obj : Objects)
2445   Вызывает Obj->Modify()
2448 Вызывает PropertyHandle->NotifyPreChange()
2449 Записывает в TargetVariableBinding->Name значение InVarName
2450 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
2451 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381522"></a>

## FNiagaraScriptVariableBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2454 · function

```
void FNiagaraScriptVariableBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 2454–2518

```
2456 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
2457 Записывает в PropertyHandle значение InPropertyHandle
2458 Объявляет — TArray<UObject*> Objects;
2459 Вызывает PropertyHandle->GetOuterObjects(Objects)
2460 Объявляет — bool bAddDefault = true;
2461 Если (Objects.Num() == 1)
2463   Записывает в BaseScriptVariable значение Cast<UNiagaraScriptVariable>(Objects[0])
2464   Если (BaseScriptVariable)
2466     Записывает в BaseGraph значение Cast<UNiagaraGraph>(BaseScriptVariable->GetOuter())
2467     Записывает в BaseLibrary значение Cast<UNiagaraParameterDefinitions>(BaseScriptVariable->GetOuter())
2469     Записывает в TargetVariableBinding значение (FNiagaraScriptVariableBinding*)PropertyHandle->GetValueBaseAddress((uint8*)Objects[0])
2471     Операция — HeaderRow .IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); })) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SNew(SComboButton) .OnGetMenuContent(this, &FNiagaraScriptVariableBindingCustomization::OnGetMenuContent) .ContentPadding(1) .ToolTipText(this, &FNiagaraScriptVariableBindingCustomization::GetTooltipText) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ButtonContent() [ SNew(SNiagaraParameterName) .ParameterName(this, &FNiagaraScriptVariableBindingCustomization::GetVariableName) .IsReadOnly(true) ] ]
2493     Записывает в bAddDefault значение false
2495   Иначе
2497     Записывает в BaseGraph значение nullptr
2498     Записывает в BaseLibrary значение nullptr
2502 Если (bAddDefault)
2504   Операция — HeaderRow .IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); })) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SNew(STextBlock) .Text(FText::FromString(FName::NameToDisplayString(CastField<FStructProperty>(PropertyHandle->GetProperty())->Struct->GetName(), false))) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-381523"></a>

## FNiagaraScriptVariableBindingCustomization::CustomizeHeader::__anonf176f8850802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2472 · function

```
FNiagaraScriptVariableBindingCustomization::CustomizeHeader::__anonf176f8850802
```

Лямбда AST · строки 2472–2472

```
2472 Захват лямбды — [=]
2472 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-381524"></a>

## FNiagaraScriptVariableBindingCustomization::CustomizeHeader::__anonf176f8850902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2505 · function

```
FNiagaraScriptVariableBindingCustomization::CustomizeHeader::__anonf176f8850902
```

Лямбда AST · строки 2505–2505

```
2505 Захват лямбды — [=]
2505 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-381525"></a>

## FNiagaraVariableMetaDataCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2520 · function

```
void FNiagaraVariableMetaDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 2520–2583

```
2522 Объявляет — TArray<UObject*> Objects;
2523 Вызывает PropertyHandle->GetOuterObjects(Objects)
2524 Объявляет — UNiagaraScriptVariable* OwningScriptVariable = nullptr;
2525 Если (Objects.Num() == 1)
2527   Записывает в OwningScriptVariable значение Cast<UNiagaraScriptVariable>(Objects[0])
2530 Объявляет — bool bOwningScriptVariableSubscribedToDefinition = false;
2531 Объявляет — bool bOwningScriptVariableOuteredToDefinitions = false;
2532 Если (OwningScriptVariable != nullptr)
2534   Записывает в bOwningScriptVariableSubscribedToDefinition значение OwningScriptVariable->GetIsSubscribedToParameterDefinitions()
2535   Если (OwningScriptVariable->GetOuter()->IsA<UNiagaraParameterDefinitions>())
2537     Записывает в bOwningScriptVariableOuteredToDefinitions значение true
2541 Объявляет — uint32 NumChildren;
2542 Вызывает PropertyHandle->GetNumChildren(NumChildren)
2543 Объявляет — TArray<TSharedRef<IPropertyHandle>> ChildPropertyHandles;
2544 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
2546   Вызывает ChildPropertyHandles.Add(PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef())
2549 Перебор — for (const TSharedRef<IPropertyHandle>& ChildPropertyHandle : ChildPropertyHandles)
2555   Если (ChildPropertyHandle->IsCustomized())
2557     Переходит к следующей итерации — continue;
2560   Объявляет — const FProperty* ChildProperty = ChildPropertyHandle->GetProperty();
2561   Объявляет — const FName ChildPropertyName = ChildProperty->GetFName();
2563   Если (ChildPropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraVariableMetaData, Description))
2565     Объявляет — IDetailPropertyRow & DetailPropertyRow = ChildBuilder.AddProperty(ChildPropertyHandle);
2566     Если (!bOwningScriptVariableOuteredToDefinitions && bOwningScriptVariableSubscribedToDefinition)
2570       Вызывает DetailPropertyRow.IsEnabled(false)
2573   Иначе
2573     Если (bOwningScriptVariableOuteredToDefinitions)
2576       Переходит к следующей итерации — continue;
2578     Иначе
2580       Вызывает ChildBuilder.AddProperty(ChildPropertyHandle)
```

<a id="sym-381526"></a>

## FNiagaraSystemScalabilityOverrideCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2587 · function

```
void FNiagaraSystemScalabilityOverrideCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 2587–2597

```
2589 Операция — HeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
2593 Операция — HeaderRow.ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-381527"></a>

## FNiagaraSystemScalabilityOverrideCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2599 · function

```
void FNiagaraSystemScalabilityOverrideCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 2599–2646

```
2601 Объявляет — auto AddOverrideProperties = [&](FName MainPropertyName, TArray<FName> OverrideProperties) { if (TSharedPtr<IPropertyHandle> MainProperty = PropertyHandle->GetChildHandle(MainPropertyName)) { TAttribute<EVisibility> VisibilityAttribute = TAttribute<EVisibility>::CreateLambda([MainProperty] { bool bMainProp = false; if(MainProperty->GetValue(bMainProp) == FPropertyAccess::Success && bMainProp) { return EVisibility::Visible; } return EVisibility::Collapsed; }); bool bMainProp; if (MainProperty->GetValue(bMainProp) == FPropertyAccess::Success) { IDetailGroup& PropGroup = ChildBuilder.AddGroup(MainPropertyName, MainProperty->GetPropertyDisplayName()); PropGroup.HeaderProperty(MainProperty.ToSharedRef()); for (FName OverridePropName : OverrideProperties) { if (TSharedPtr<IPropertyHandle> OverrideProp = PropertyHandle->GetChildHandle(OverridePropName)) { PropGroup.AddPropertyRow(OverrideProp.ToSharedRef()) .Visibility(VisibilityAttribute); } } } else { ChildBuilder.AddProperty(MainProperty.ToSharedRef()); } } };
2637 Объявляет — TSharedPtr<IPropertyHandle> PlatformsProperty = PropertyHandle->GetChildHandle(TEXT("Platforms"));
2638 Вызывает ChildBuilder.AddProperty(PlatformsProperty.ToSharedRef())
2640 Вызывает AddOverrideProperties(TEXT("bOverrideDistanceSettings"), { TEXT("bCullByDistance"), TEXT("MaxDistance") })
2641 Вызывает AddOverrideProperties(TEXT("bOverrideInstanceCountSettings"), { TEXT("bCullMaxInstanceCount"), TEXT("MaxInstances") })
2642 Вызывает AddOverrideProperties(TEXT("bOverridePerSystemInstanceCountSettings"), { TEXT("bCullPerSystemMaxInstanceCount"), TEXT("MaxSystemInstances") })
2643 Вызывает AddOverrideProperties(TEXT("bOverrideVisibilitySettings"), { TEXT("VisibilityCulling") })
2644 Вызывает AddOverrideProperties(TEXT("bOverrideGlobalBudgetScalingSettings"), { TEXT("BudgetScaling") })
2645 Вызывает AddOverrideProperties(TEXT("bOverrideCullProxySettings"), { TEXT("CullProxyMode"), TEXT("MaxSystemProxies") })
```

<a id="sym-381528"></a>

## FNiagaraSystemScalabilityOverrideCustomization::CustomizeChildren::__anonf176f8850a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2602 · function

```
FNiagaraSystemScalabilityOverrideCustomization::CustomizeChildren::__anonf176f8850a02(FName MainPropertyName, TArray<FName> OverrideProperties)
```

Лямбда AST · строки 2602–2635

```
2601 Захват лямбды — [&]
2603 Если (TSharedPtr<IPropertyHandle> MainProperty = PropertyHandle->GetChildHandle(MainPropertyName))
2605   Объявляет — TAttribute<EVisibility> VisibilityAttribute = TAttribute<EVisibility>::CreateLambda([MainProperty] { bool bMainProp = false; if(MainProperty->GetValue(bMainProp) == FPropertyAccess::Success && bMainProp) { return EVisibility::Visible; } return EVisibility::Collapsed; });
2616   Объявляет — bool bMainProp;
2617   Если (MainProperty->GetValue(bMainProp) == FPropertyAccess::Success)
2619     Объявляет — IDetailGroup& PropGroup = ChildBuilder.AddGroup(MainPropertyName, MainProperty->GetPropertyDisplayName());
2620     Вызывает PropGroup.HeaderProperty(MainProperty.ToSharedRef())
2621     Перебор — for (FName OverridePropName : OverrideProperties)
2623       Если (TSharedPtr<IPropertyHandle> OverrideProp = PropertyHandle->GetChildHandle(OverridePropName))
2625         Вызывает PropGroup.AddPropertyRow(OverrideProp.ToSharedRef()) .Visibility(VisibilityAttribute)
2630   Иначе
2632     Вызывает ChildBuilder.AddProperty(MainProperty.ToSharedRef())
```

<a id="sym-381529"></a>

## FNiagaraSystemScalabilityOverrideCustomization::CustomizeChildren::__anonf176f8850a02::__anonf176f8850b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2606 · function

```
FNiagaraSystemScalabilityOverrideCustomization::CustomizeChildren::__anonf176f8850a02::__anonf176f8850b02
```

Лямбда AST · строки 2606–2614

```
2605 Захват лямбды — [MainProperty]
2607 Объявляет — bool bMainProp = false;
2608 Если (MainProperty->GetValue(bMainProp) == FPropertyAccess::Success && bMainProp)
2610   Возвращает EVisibility::Visible
2613 Возвращает EVisibility::Collapsed
```

<a id="sym-381530"></a>

## FNiagaraRendererMaterialParameterCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2650 · function

```
void FNiagaraRendererMaterialParameterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 2650–2668

```
2652 Объявляет — TArray<UObject*> Objects;
2653 Вызывает PropertyHandle->GetOuterObjects(Objects)
2654 Если (Objects.Num() > 0)
2656   Записывает в WeakRenderProperties значение Cast<UNiagaraRendererProperties>(Objects[0])
2659 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-381531"></a>

## FNiagaraRendererMaterialParameterCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2670 · function

```
void FNiagaraRendererMaterialParameterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 2670–2707

```
2672 Объявляет — uint32 NumChildren;
2673 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
2675 Объявляет — static const FName NAME_MaterialParameterName("MaterialParameterName");
2676 Цикл — for (uint32 ChildIndex=0; ChildIndex < NumChildren; ++ChildIndex)
2678   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex);
2679   Если ( ChildHandle->GetProperty()->GetFName() == NAME_MaterialParameterName )
2681     Записывает в NamePropertyHandle значение ChildHandle
2682     Операция — ChildBuilder.AddCustomRow(ChildHandle->GetPropertyDisplayName()) .NameWidget [ ChildHandle->CreatePropertyNameWidget() ] .ValueWidget [ SNew(SComboButton) .OnGetMenuContent(this, &FNiagaraRendererMaterialParameterCustomization::OnGetMaterialBindingNameMenuContent, ChildHandle) .ContentPadding(1) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ButtonContent() [ SNew(STextBlock) .Text(this, &FNiagaraRendererMaterialParameterCustomization::GetBindingNameText, ChildHandle) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
2702   Иначе
2702     Если ( CustomizeChildProperty(ChildBuilder, ChildHandle) == false )
2704       Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-381532"></a>

## FNiagaraRendererMaterialParameterCustomization::GetBindingNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2709 · function

```
FText FNiagaraRendererMaterialParameterCustomization::GetBindingNameText(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 2709–2717

```
2711 Объявляет — FName BindingName;
2712 Если (PropertyHandle.IsValid() )
2714   Вызывает PropertyHandle->GetValue(BindingName)
2716 Возвращает FText::FromName(BindingName)
```

<a id="sym-381533"></a>

## FNiagaraRendererMaterialParameterCustomization::GetBindingName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2719 · function

```
FName FNiagaraRendererMaterialParameterCustomization::GetBindingName(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 2719–2727

```
2721 Объявляет — FName BindingName;
2722 Если (PropertyHandle.IsValid())
2724   Вызывает PropertyHandle->GetValue(BindingName)
2726 Возвращает BindingName
```

<a id="sym-381534"></a>

## FNiagaraRendererMaterialParameterCustomization::GetMaterialBindingTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2729 · function

```
FText FNiagaraRendererMaterialParameterCustomization::GetMaterialBindingTooltip(FName ParameterName,const FString & ParameterDesc)
```

AST · строки 2729–2739

```
2731 Если (ParameterDesc.Len() > 0)
2733   Возвращает FText::Format(LOCTEXT("RendererMaterialParameterTooltip", "Set Material Parameter: {0}\nDescription: {1}"), FText::FromName(ParameterName), FText::FromString(ParameterDesc))
2735 Иначе
2737   Возвращает FText::Format(LOCTEXT("BasicRendererMaterialParameterTooltip", "Set Material Parameter: {0}"), FText::FromName(ParameterName))
```

<a id="sym-381535"></a>

## FNiagaraRendererMaterialParameterCustomization::OnGetMaterialBindingNameMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2741 · function

```
TSharedRef<SWidget> FNiagaraRendererMaterialParameterCustomization::OnGetMaterialBindingNameMenuContent(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 2741–2809

```
2743 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
2745 Объявляет — UNiagaraRendererProperties* RenderProperties = WeakRenderProperties.Get();
2746 Если (RenderProperties != nullptr && PropertyHandle.IsValid())
2748   Объявляет — TSet<FName> AddedParameterNames;
2749   Объявляет — TArray<UMaterialInterface*> UsedMaterials;
2750   Вызывает RenderProperties->GetUsedMaterials(nullptr, UsedMaterials)
2752   Перебор — for (UMaterialInterface* Material : UsedMaterials)
2754     Если (Material == nullptr)
2756       Переходит к следующей итерации — continue;
2759     Объявляет — TArray<FMaterialParameterInfo> MaterialParameterInfos;
2760     Вызывает GetMaterialParameterInfos(Material, MaterialParameterInfos)
2762     Перебор — for (const FMaterialParameterInfo& MaterialParameterInfo : MaterialParameterInfos)
2764       Если (MaterialParameterInfo.Association != EMaterialParameterAssociation::GlobalParameter)
2766         Переходит к следующей итерации — continue;
2769       Если (AddedParameterNames.Contains(MaterialParameterInfo.Name))
2771         Переходит к следующей итерации — continue;
2773       Вызывает AddedParameterNames.Add(MaterialParameterInfo.Name)
2775       Объявляет — FString ParameterDesc;
2776       Вызывает Material->GetParameterDesc(MaterialParameterInfo, ParameterDesc)
2778       Вызывает MenuBuilder.AddMenuEntry( FText::FromName(MaterialParameterInfo.Name), GetMaterialBindingTooltip(MaterialParameterInfo.Name, ParameterDesc), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [BindingName=MaterialParameterInfo.Name, PropertyHandle]() { PropertyHandle->SetValue(BindingName); } ) ) )
2794   Если (AddedParameterNames.IsEmpty())
2796     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NoParametersFound", "No Parameters Found"), FText(), FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false;} ) ) )
2808 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-381536"></a>

## FNiagaraRendererMaterialParameterCustomization::OnGetMaterialBindingNameMenuContent::__anonf176f8850c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2785 · function

```
FNiagaraRendererMaterialParameterCustomization::OnGetMaterialBindingNameMenuContent::__anonf176f8850c02()
```

Лямбда AST · строки 2785–2787

```
2784 Захват лямбды — [BindingName=MaterialParameterInfo.Name, PropertyHandle]
2786 Вызывает PropertyHandle->SetValue(BindingName)
```

<a id="sym-381537"></a>

## FNiagaraRendererMaterialParameterCustomization::OnGetMaterialBindingNameMenuContent::__anonf176f8850d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2802 · function

```
FNiagaraRendererMaterialParameterCustomization::OnGetMaterialBindingNameMenuContent::__anonf176f8850d02()
```

Лямбда AST · строки 2802–2802

```
2802 Захват лямбды — []
2802 Возвращает false
```

<a id="sym-381538"></a>

## FNiagaraRendererMaterialScalarParameterCustomization::GetMaterialParameterInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2811 · function

```
void FNiagaraRendererMaterialScalarParameterCustomization::GetMaterialParameterInfos(UMaterialInterface * Material,TArray<FMaterialParameterInfo> & OutMaterialParameterInfos) const
```

AST · строки 2811–2815

```
2813 Объявляет — TArray<FGuid> Guids;
2814 Вызывает Material->GetAllScalarParameterInfo(OutMaterialParameterInfos, Guids)
```

<a id="sym-381539"></a>

## FNiagaraRendererMaterialScalarParameterCustomization::CustomizeChildProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2817 · function

```
bool FNiagaraRendererMaterialScalarParameterCustomization::CustomizeChildProperty(IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 2817–2825

```
2819 Если (NamePropertyHandle.IsValid() && PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraRendererMaterialScalarParameter, Value))
2821   Записывает в ValueHelper значение MakeShared<FNiagaraMaterialParameterValueHelper>(NamePropertyHandle, PropertyHandle, WeakRenderProperties)
2822   Возвращает ValueHelper->CreateWidget<float>(ChildBuilder)
2824 Возвращает false
```

<a id="sym-381540"></a>

## FNiagaraRendererMaterialVectorParameterCustomization::GetMaterialParameterInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2827 · function

```
void FNiagaraRendererMaterialVectorParameterCustomization::GetMaterialParameterInfos(UMaterialInterface * Material,TArray<FMaterialParameterInfo> & OutMaterialParameterInfos) const
```

AST · строки 2827–2831

```
2829 Объявляет — TArray<FGuid> Guids;
2830 Вызывает Material->GetAllVectorParameterInfo(OutMaterialParameterInfos, Guids)
```

<a id="sym-381541"></a>

## FNiagaraRendererMaterialVectorParameterCustomization::CustomizeChildProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2833 · function

```
bool FNiagaraRendererMaterialVectorParameterCustomization::CustomizeChildProperty(IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 2833–2841

```
2835 Если (NamePropertyHandle.IsValid() && PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraRendererMaterialVectorParameter, Value))
2837   Записывает в ValueHelper значение MakeShared<FNiagaraMaterialParameterValueHelper>(NamePropertyHandle, PropertyHandle, WeakRenderProperties)
2838   Возвращает ValueHelper->CreateWidget<FLinearColor>(ChildBuilder)
2840 Возвращает false
```

<a id="sym-381542"></a>

## FNiagaraRendererMaterialTextureParameterCustomization::GetMaterialParameterInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2843 · function

```
void FNiagaraRendererMaterialTextureParameterCustomization::GetMaterialParameterInfos(UMaterialInterface * Material,TArray<FMaterialParameterInfo> & OutMaterialParameterInfos) const
```

AST · строки 2843–2847

```
2845 Объявляет — TArray<FGuid> Guids;
2846 Вызывает Material->GetAllTextureParameterInfo(OutMaterialParameterInfos, Guids)
```

<a id="sym-381543"></a>

## FNiagaraRendererMaterialTextureParameterCustomization::CustomizeChildProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2849 · function

```
bool FNiagaraRendererMaterialTextureParameterCustomization::CustomizeChildProperty(IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 2849–2857

```
2851 Если (NamePropertyHandle.IsValid() && PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraRendererMaterialTextureParameter, Texture))
2853   Записывает в ValueHelper значение MakeShared<FNiagaraMaterialParameterValueHelper>(NamePropertyHandle, PropertyHandle, WeakRenderProperties)
2854   Возвращает ValueHelper->CreateWidget<UTexture*>(ChildBuilder)
2856 Возвращает false
```

<a id="sym-381544"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::CustomizeChildProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2859 · function

```
bool FNiagaraRendererMaterialStaticBoolParameterCustomization::CustomizeChildProperty(class IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 2859–2906

```
2861 Если (PropertyHandle->GetProperty()->GetFName() != GET_MEMBER_NAME_CHECKED(FNiagaraRendererMaterialStaticBoolParameter, StaticVariableName))
2863   Возвращает false
2866 Записывает в StructPropertyHandle значение PropertyHandle ? PropertyHandle->GetParentHandle() : nullptr
2867 Объявляет — FStructProperty* StructProperty = StructPropertyHandle ? CastField<FStructProperty>(StructPropertyHandle->GetProperty()) : nullptr;
2868 Если (StructProperty == nullptr || StructProperty->Struct != FNiagaraRendererMaterialStaticBoolParameter::StaticStruct())
2870   Записывает в StructPropertyHandle значение nullptr
2871   Возвращает false
2874 Операция — ChildBuilder.AddCustomRow(PropertyHandle->GetPropertyDisplayName()) .NameWidget [ PropertyHandle->CreatePropertyNameWidget() ] .ValueWidget [ SNew(SComboButton) .OnGetMenuContent(this, &FNiagaraRendererMaterialStaticBoolParameterCustomization::OnGetStaticVariablelBindingNameMenuContent) .ContentPadding(1) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ButtonContent() [ SNew(SWidgetSwitcher) .WidgetIndex(this, &FNiagaraRendererMaterialStaticBoolParameterCustomization::GetWidgetIndex) +SWidgetSwitcher::Slot() [ SNew(SNiagaraParameterName) .ParameterName(this, &FNiagaraRendererMaterialParameterCustomization::GetBindingName, PropertyHandle) .IsReadOnly(true) ] +SWidgetSwitcher::Slot() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FNiagaraRendererMaterialStaticBoolParameterCustomization::GetCurrentConstantValue) ] ] ]
2905 Возвращает true
```

<a id="sym-381545"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::GetMaterialParameterInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2908 · function

```
void FNiagaraRendererMaterialStaticBoolParameterCustomization::GetMaterialParameterInfos(UMaterialInterface * Material,TArray<FMaterialParameterInfo> & OutMaterialParameterInfos) const
```

AST · строки 2908–2916

```
2910 Объявляет — TArray<FGuid> Guids;
2911 Вызывает Material->GetAllStaticSwitchParameterInfo(OutMaterialParameterInfos, Guids)
2912 Перебор — for (FMaterialParameterInfo& MaterialParameterInfo : OutMaterialParameterInfos)
2914   Записывает в MaterialParameterInfo.Association значение EMaterialParameterAssociation::GlobalParameter
```

<a id="sym-381546"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::OnGetStaticVariablelBindingNameMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2918 · function

```
TSharedRef<SWidget> FNiagaraRendererMaterialStaticBoolParameterCustomization::OnGetStaticVariablelBindingNameMenuContent() const
```

AST · строки 2918–2991

```
2920 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
2922 Объявляет — UNiagaraRendererProperties* RenderProperties = WeakRenderProperties.Get();
2924 Если (RenderProperties != nullptr && StructPropertyHandle.IsValid())
2926   Вызывает MenuBuilder.AddMenuEntry( GetConstantText(true), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue, true)) )
2932   Вызывает MenuBuilder.AddMenuEntry( GetConstantText(false), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue, false)) )
2938   Вызывает MenuBuilder.AddSeparator()
2940   Объявляет — const FVersionedNiagaraEmitter NiagaraEmitter = RenderProperties->GetOuterEmitter();
2941   Объявляет — const FNiagaraTypeDefinition StaticBoolDef = FNiagaraTypeDefinition::GetBoolDef().ToStaticDef();
2942   Объявляет — FNiagaraAliasContext AliasContext;
2944   Объявляет — auto AddStaticVariables = [&](UNiagaraScript* NiagaraScript) { if (NiagaraScript == nullptr) { return; } for ( const FNiagaraVariable& StaticVariable : NiagaraScript->GetVMExecutableData().StaticVariablesWritten ) { if ( StaticVariable.GetType() != StaticBoolDef) { continue; } const FNiagaraVariableBase ResolvedVariable = FNiagaraUtilities::ResolveAliases(StaticVariable, AliasContext); const bool bSystemAttribute = ResolvedVariable.IsInNameSpace(FNiagaraConstants::SystemNamespaceString); const bool bEmitterAttribute = ResolvedVariable.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString); const bool bParticleAttribute = ResolvedVariable.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString); if (!bSystemAttribute && !bEmitterAttribute && !bParticleAttribute) { continue; } MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateSP(this, &FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue, ResolvedVariable.GetName())), SNew(SNiagaraParameterName) .ParameterName(ResolvedVariable.GetName()) .IsReadOnly(true) ); } };
2977   Если (FVersionedNiagaraEmitterData* EmitterData = NiagaraEmitter.GetEmitterData())
2979     Вызывает AliasContext.ChangeEmitterNameToEmitter(NiagaraEmitter.Emitter->GetUniqueEmitterName())
2980     Вызывает EmitterData->ForEachScript(AddStaticVariables)
2983   Если (UNiagaraSystem* NiagaraSystem = RenderProperties->GetTypedOuter<UNiagaraSystem>())
2985     Вызывает AddStaticVariables(NiagaraSystem->GetSystemSpawnScript())
2986     Вызывает AddStaticVariables(NiagaraSystem->GetSystemUpdateScript())
2990 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-381547"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::OnGetStaticVariablelBindingNameMenuContent::__anonf176f8850e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2946 · function

```
FNiagaraRendererMaterialStaticBoolParameterCustomization::OnGetStaticVariablelBindingNameMenuContent::__anonf176f8850e02(UNiagaraScript* NiagaraScript)
```

Лямбда AST · строки 2946–2974

```
2945 Захват лямбды — [&]
2947 Если (NiagaraScript == nullptr)
2949   Завершает вызов без значения
2951 Перебор — for ( const FNiagaraVariable& StaticVariable : NiagaraScript->GetVMExecutableData().StaticVariablesWritten )
2953   Если ( StaticVariable.GetType() != StaticBoolDef)
2955     Переходит к следующей итерации — continue;
2957   Объявляет — const FNiagaraVariableBase ResolvedVariable = FNiagaraUtilities::ResolveAliases(StaticVariable, AliasContext);
2958   Объявляет — const bool bSystemAttribute = ResolvedVariable.IsInNameSpace(FNiagaraConstants::SystemNamespaceString);
2959   Объявляет — const bool bEmitterAttribute = ResolvedVariable.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString);
2960   Объявляет — const bool bParticleAttribute = ResolvedVariable.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString);
2961   Если (!bSystemAttribute && !bEmitterAttribute && !bParticleAttribute)
2963     Переходит к следующей итерации — continue;
2967   Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateSP(this, &FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue, ResolvedVariable.GetName())), SNew(SNiagaraParameterName) .ParameterName(ResolvedVariable.GetName()) .IsReadOnly(true) )
```

<a id="sym-381548"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::ResolveParameterStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 2993 · function

```
FNiagaraRendererMaterialStaticBoolParameter * FNiagaraRendererMaterialStaticBoolParameterCustomization::ResolveParameterStruct() const
```

AST · строки 2993–3000

```
2995 Если (UNiagaraRendererProperties* RenderProperties = WeakRenderProperties.Get())
2997   Возвращает StructPropertyHandle.IsValid() ? reinterpret_cast<FNiagaraRendererMaterialStaticBoolParameter*>(StructPropertyHandle->GetValueBaseAddress(reinterpret_cast<uint8*>(RenderProperties))) : nullptr
2999 Возвращает nullptr
```

<a id="sym-381549"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::GetWidgetIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3002 · function

```
int32 FNiagaraRendererMaterialStaticBoolParameterCustomization::GetWidgetIndex() const
```

AST · строки 3002–3009

```
3004 Если (FNiagaraRendererMaterialStaticBoolParameter* Parameter = ResolveParameterStruct())
3006   Возвращает Parameter->StaticValue.IsSet() ? 1 : 0
3008 Возвращает 0
```

<a id="sym-381550"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3011 · function

```
void FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue(FName ParameterName) const
```

AST · строки 3011–3027

```
3013 Если (UNiagaraRendererProperties* RenderProperties = WeakRenderProperties.Get())
3015   Объявляет — FScopedTransaction Transaction(LOCTEXT("EditStaticBoolBinding", "Edit Static Bool Binding"));
3016   Вызывает RenderProperties->Modify()
3018   Вызывает StructPropertyHandle->NotifyPreChange()
3020   Объявляет — FNiagaraRendererMaterialStaticBoolParameter* Parameter = ResolveParameterStruct();
3021   Записывает в Parameter->StaticVariableName значение ParameterName
3022   Вызывает Parameter->StaticValue.Reset()
3024   Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
3025   Вызывает StructPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381551"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3029 · function

```
void FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue(bool Value) const
```

AST · строки 3029–3045

```
3031 Если (UNiagaraRendererProperties* RenderProperties = WeakRenderProperties.Get())
3033   Объявляет — FScopedTransaction Transaction(LOCTEXT("EditStaticBoolBinding", "Edit Static Bool Binding"));
3034   Вызывает RenderProperties->Modify()
3036   Вызывает StructPropertyHandle->NotifyPreChange()
3038   Объявляет — FNiagaraRendererMaterialStaticBoolParameter* Parameter = ResolveParameterStruct();
3039   Записывает в Parameter->StaticVariableName значение NAME_None
3040   Записывает в Parameter->StaticValue значение Value
3042   Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
3043   Вызывает StructPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381552"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::GetCurrentConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3048 · function

```
FText FNiagaraRendererMaterialStaticBoolParameterCustomization::GetCurrentConstantValue() const
```

AST · строки 3048–3056

```
3050 Объявляет — bool bValue = false;
3051 Если (FNiagaraRendererMaterialStaticBoolParameter* Parameter = ResolveParameterStruct())
3053   Записывает в bValue значение Parameter->StaticValue.Get(false)
3055 Возвращает GetConstantText(bValue)
```

<a id="sym-381553"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::GetConstantText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3058 · function

```
FText FNiagaraRendererMaterialStaticBoolParameterCustomization::GetConstantText(bool bValue) const
```

AST · строки 3058–3061

```
3060 Возвращает bValue ? LOCTEXT("ConstantTrue", "Constant: True") : LOCTEXT("ConstantFalse", "Constant: False")
```

<a id="sym-381554"></a>

## SNiagaraRawVariableTypeSelectMenu::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3070 · function

```
SNiagaraRawVariableTypeSelectMenu::SLATE_BEGIN_ARGS(SNiagaraRawVariableTypeSelectMenu)
```

AST · строки 3070–3072

```
3071 Инициализирует — : _AutoExpandMenu(false)
3072 Пустое тело функции.
```

<a id="sym-381555"></a>

## SNiagaraRawVariableTypeSelectMenu::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3074 · prototype

```
SNiagaraRawVariableTypeSelectMenu::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,PropertyHandle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
~ Begin Required Args
```

<a id="sym-381556"></a>

## SNiagaraRawVariableTypeSelectMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3080 · prototype

```
void SNiagaraRawVariableTypeSelectMenu::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0382.md#sym-381558)

<a id="sym-381557"></a>

## SNiagaraRawVariableTypeSelectMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3083 · prototype

```
void SNiagaraRawVariableTypeSelectMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0382.md#sym-381559)

<a id="sym-381558"></a>

## SNiagaraRawVariableTypeSelectMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3091 · function

```
void SNiagaraRawVariableTypeSelectMenu::Construct(const FArguments & InArgs)
```

AST · строки 3091–3100

```
3093 Вызывает checkf(InArgs._VarToModify != nullptr, TEXT("Tried to construct change var type menu without valid var ptr!"))
3094 Записывает в this->PropertyHandle значение InArgs._PropertyHandle
3095 Записывает в this->VarToModify значение InArgs._VarToModify
3097 Объявляет — SNiagaraParameterMenu::FArguments SuperArgs;
3098 Записывает в SuperArgs._AutoExpandMenu значение InArgs._AutoExpandMenu
3099 Вызывает SNiagaraParameterMenu::Construct(SuperArgs)
```

<a id="sym-381559"></a>

## SNiagaraRawVariableTypeSelectMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3102 · function

```
void SNiagaraRawVariableTypeSelectMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 3102–3147

```
3104 Объявляет — FNiagaraMenuActionCollector Collector;
3106 Объявляет — TArray<FNiagaraTypeDefinition> Types;
3107 Вызывает FNiagaraEditorUtilities::GetAllowedUserVariableTypes(Types)
3108 Перебор — for (const FNiagaraTypeDefinition& Type : Types)
3110   Если (Type.IsDataInterface() || Type.GetClass())
3112     Переходит к следующей итерации — continue;
3115   Объявляет — FNiagaraVariable DefaultVar(Type, FName(*Type.GetName()));
3116   Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(DefaultVar)
3118   Объявляет — FText Category = FNiagaraEditorUtilities::GetVariableTypeCategory(DefaultVar);
3119   Объявляет — const FText DisplayName = Type.GetNameText();
3120   Объявляет — const FText Tooltip = Type.GetNameText();
3121   Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateLambda( [Var=VarToModify, PropHandle=PropertyHandle, Type]() { FScopedTransaction Transaction(LOCTEXT("Set Raw Niagara Variable Type", "Set Variable Type")); check(Var); check(PropHandle.IsValid()); TArray<UObject*> Objects; PropHandle->GetOuterObjects(Objects); for (UObject* Obj : Objects) { Obj->Modify(); } PropHandle->NotifyPreChange(); Var->SetType(Type); PropHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropHandle->NotifyFinishedChangingProperties(); } )));
3143   Вызывает Collector.AddAction(Action, 0)
3146 Вызывает Collector.AddAllActionsTo(OutAllActions)
```

<a id="sym-381560"></a>

## SNiagaraRawVariableTypeSelectMenu::CollectAllActions::__anonf176f8850f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3125 · function

```
SNiagaraRawVariableTypeSelectMenu::CollectAllActions::__anonf176f8850f02()
```

Лямбда AST · строки 3125–3140

```
3124 Захват лямбды — [Var=VarToModify, PropHandle=PropertyHandle, Type]
3126 Объявляет — FScopedTransaction Transaction(LOCTEXT("Set Raw Niagara Variable Type", "Set Variable Type"));
3127 Вызывает check(Var)
3128 Вызывает check(PropHandle.IsValid())
3129 Объявляет — TArray<UObject*> Objects;
3130 Вызывает PropHandle->GetOuterObjects(Objects)
3131 Перебор — for (UObject* Obj : Objects)
3133   Вызывает Obj->Modify()
3136 Вызывает PropHandle->NotifyPreChange()
3137 Вызывает Var->SetType(Type)
3138 Вызывает PropHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
3139 Вызывает PropHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381561"></a>

## SNiagaraConstrainedBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3152 · function

```
SNiagaraConstrainedBox::SLATE_BEGIN_ARGS(SNiagaraConstrainedBox)
```

AST · строки 3152–3152

```
3152 Пустое тело функции.
```

<a id="sym-381562"></a>

## SNiagaraConstrainedBox::SLATE_DEFAULT_SLOT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3153 · function

```
SNiagaraConstrainedBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 3153–3167

```
3160 Записывает в MinWidth значение InArgs._MinWidth
3161 Записывает в MaxWidth значение InArgs._MaxWidth
3163 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-381563"></a>

## SNiagaraConstrainedBox::ComputeDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3169 · function

```
FVector2D SNiagaraConstrainedBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 3169–3190

```
3171 Объявляет — const float MinWidthVal = MinWidth.Get().Get(0.0f);
3172 Объявляет — const float MaxWidthVal = MaxWidth.Get().Get(0.0f);
3174 Если (MinWidthVal == 0.0f && MaxWidthVal == 0.0f)
3176   Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier)
3178 Иначе
3180   Объявляет — FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
3182   Объявляет — double XVal = FMath::Max(MinWidthVal, ChildSize.X);
3183   Если (MaxWidthVal > MinWidthVal)
3185     Записывает в XVal значение FMath::Min(MaxWidthVal, XVal)
3188   Возвращает FVector2D(XVal, ChildSize.Y)
```

<a id="sym-381564"></a>

## FNiagaraVariableDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3197 · function

```
void FNiagaraVariableDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 3197–3200

```
3198 Пустое тело функции.
```

<a id="sym-381565"></a>

## FNiagaraVariableDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3202 · function

```
void FNiagaraVariableDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 3202–3364

```
3204 Объявляет — TSharedPtr<IPropertyHandle> NameHandle = PropertyHandle->GetChildHandle(TEXT("Name"));
3205 Объявляет — TSharedPtr<IPropertyHandle> TypeDefHandleHandle = PropertyHandle->GetChildHandle(TEXT("TypeDefHandle"));
3207 Объявляет — FDetailWidgetRow& Row = ChildBuilder.AddCustomRow(FText::GetEmpty());
3209 Объявляет — TArray<UObject*> Objects;
3210 Вызывает PropertyHandle->GetOuterObjects(Objects)
3211 Если (Objects.Num() > 1)
3213   Операция — Row.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
3217   Операция — Row.ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
3222 Иначе
3224   Объявляет — void* VarPtr = nullptr;
3225   Если (PropertyHandle->GetValueData(VarPtr) == FPropertyAccess::Success)
3227     Объявляет — bool bEnforceUniqueName = PropertyHandle->HasMetaData(TEXT("EnforceUniqueNames"));
3228     Объявляет — FNiagaraVariable* Variable = static_cast<FNiagaraVariable*>(VarPtr);
3230     Операция — Row.NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("DataChannelVarNameText", "Name: ")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ SNew(SNiagaraConstrainedBox) .MinWidth(150.0f) [ SNew( SEditableTextBox ) .Text_Lambda([NameHandle]() -> FText { FText OutText; NameHandle->GetValueAsDisplayText(OutText); return OutText; }) .Font(IDetailLayoutBuilder::GetDetailFont()) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .MaximumLength(NAME_SIZE-1) .OnTextCommitted_Lambda([NameHandle](const FText& NewName, ETextCommit::Type) { FScopedTransaction Transaction(LOCTEXT("ChangeVarName", "Change variable name")); TArray<UObject*> OuterObjects; NameHandle->GetOuterObjects(OuterObjects); for (UObject* OuterObj : OuterObjects) { OuterObj->Modify(); } NameHandle->SetValue(FName(NewName.ToString())); } ) .OnVerifyTextChanged_Lambda([bEnforceUniqueName, PropertyHandle](const FText& InNewText, FText& OutErrorMessage) -> bool { // if necessary, validate that the entered name is unique among all entries of the variable array if (!bEnforceUniqueName) { return true; } FName NewName = FName(InNewText.ToString()); if (TSharedPtr<IPropertyHandle> Handle = PropertyHandle->GetParentHandle()) { if (TSharedPtr<IPropertyHandleArray> PropertyHandleArray = Handle->AsArray()) { uint32 NumElements; PropertyHandleArray->GetNumElements(NumElements); bool bNewNameValid = true; for (uint32 i = 0; i < NumElements; i++) { TSharedRef<IPropertyHandle> ElementHandle = PropertyHandleArray->GetElement(i); void* VarPtr = nullptr; if (!ElementHandle->IsSamePropertyNode(PropertyHandle) && ElementHandle->GetValueData(VarPtr) == FPropertyAccess::Success) { if (NewName == static_cast<FNiagaraVariable*>(VarPtr)->GetName()) { bNewNameValid = false; break; } } } if (!bNewNameValid) { OutErrorMessage = LOCTEXT("DuplicateNameError", "Variable name has to be unique!"); return false; } } } return true; }) .SelectAllTextOnCommit( true ) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 2.0f, 4.0f, 2.0f) [ SNew(SNiagaraConstrainedBox) .MinWidth(150.0f) [ PropertyHandle->CreateDefaultPropertyButtonWidgets() ] ] ]
3319     Операция — Row.ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2.0f, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("DataChannelVarTypeText", "Type: ")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SComboButton) .HasDownArrow(true) .ContentPadding(0) .OnGetMenuContent(this, &FNiagaraVariableDetailsCustomization::GetTypeMenu, TypeDefHandleHandle, Variable) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity_Lambda([Variable]() {return UEdGraphSchema_Niagara::GetTypeColor(Variable->GetType());}) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill")) ] + SHorizontalBox::Slot() .Padding(4, 2, 2, 2) [ SNew(STextBlock) .MinDesiredWidth(150) .Text_Lambda([Variable] {return Variable ? Variable->GetType().GetNameText() : FText::GetEmpty(); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] ]
```

<a id="sym-381566"></a>

## FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3250 · function

```
FText FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851002()
```

Лямбда AST · строки 3250–3250

```
3250 Захват лямбды — [NameHandle]
3250 Объявляет — FText OutText;
3250 Вызывает NameHandle->GetValueAsDisplayText(OutText)
3250 Возвращает OutText
```

<a id="sym-381567"></a>

## FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3256 · function

```
FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851102(const FText& NewName, ETextCommit::Type)
```

Лямбда AST · строки 3256–3265

```
3255 Захват лямбды — [NameHandle]
3257 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeVarName", "Change variable name"));
3258 Объявляет — TArray<UObject*> OuterObjects;
3259 Вызывает NameHandle->GetOuterObjects(OuterObjects)
3260 Перебор — for (UObject* OuterObj : OuterObjects)
3262   Вызывает OuterObj->Modify()
3264 Вызывает NameHandle->SetValue(FName(NewName.ToString()))
```

<a id="sym-381568"></a>

## FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3267 · function

```
bool FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851202(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 3267–3302

```
3266 Захват лямбды — [bEnforceUniqueName, PropertyHandle]
3269 Если (!bEnforceUniqueName)
3271   Возвращает true
3273 Объявляет — FName NewName = FName(InNewText.ToString());
3274 Если (TSharedPtr<IPropertyHandle> Handle = PropertyHandle->GetParentHandle())
3276   Если (TSharedPtr<IPropertyHandleArray> PropertyHandleArray = Handle->AsArray())
3278     Объявляет — uint32 NumElements;
3279     Вызывает PropertyHandleArray->GetNumElements(NumElements)
3280     Объявляет — bool bNewNameValid = true;
3281     Цикл — for (uint32 i = 0; i < NumElements; i++)
3283       Объявляет — TSharedRef<IPropertyHandle> ElementHandle = PropertyHandleArray->GetElement(i);
3284       Объявляет — void* VarPtr = nullptr;
3285       Если (!ElementHandle->IsSamePropertyNode(PropertyHandle) && ElementHandle->GetValueData(VarPtr) == FPropertyAccess::Success)
3287         Если (NewName == static_cast<FNiagaraVariable*>(VarPtr)->GetName())
3289           Записывает в bNewNameValid значение false
3290           Выходит из ближайшего цикла или switch — break;
3294     Если (!bNewNameValid)
3296       Записывает в OutErrorMessage значение LOCTEXT("DuplicateNameError", "Variable name has to be unique!")
3297       Возвращает false
3301 Возвращает true
```

<a id="sym-381569"></a>

## FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3348 · function

```
FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851302()
```

Лямбда AST · строки 3348–3348

```
3348 Захват лямбды — [Variable]
3348 Возвращает UEdGraphSchema_Niagara::GetTypeColor(Variable->GetType())
```

<a id="sym-381570"></a>

## FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3356 · function

```
FNiagaraVariableDetailsCustomization::CustomizeChildren::__anonf176f8851402
```

Лямбда AST · строки 3356–3356

```
3356 Захват лямбды — [Variable]
3356 Возвращает Variable ? Variable->GetType().GetNameText() : FText::GetEmpty()
```

<a id="sym-381571"></a>

## FNiagaraVariableDetailsCustomization::GetTypeMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3366 · function

```
TSharedRef<SWidget> FNiagaraVariableDetailsCustomization::GetTypeMenu(TSharedPtr<IPropertyHandle> InPropertyHandle,FNiagaraVariable * Var)
```

AST · строки 3366–3371

```
3368 Возвращает SNew(SNiagaraRawVariableTypeSelectMenu) .PropertyHandle(InPropertyHandle) .VarToModify(Var)
```

<a id="sym-381572"></a>

## FNiagaraDataChannelVariableDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3373 · function

```
void FNiagaraDataChannelVariableDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 3373–3375

```
3374 Пустое тело функции.
```

<a id="sym-381573"></a>

## FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3377 · function

```
void FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 3377–3539

```
3379 Объявляет — TSharedPtr<IPropertyHandle> NameHandle = PropertyHandle->GetChildHandle(TEXT("Name"));
3380 Объявляет — TSharedPtr<IPropertyHandle> TypeDefHandleHandle = PropertyHandle->GetChildHandle(TEXT("TypeDefHandle"));
3382 Объявляет — FDetailWidgetRow& Row = ChildBuilder.AddCustomRow(FText::GetEmpty());
3384 Объявляет — TArray<UObject*> Objects;
3385 Вызывает PropertyHandle->GetOuterObjects(Objects)
3386 Если (Objects.Num() > 1)
3388   Операция — Row.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
3392   Операция — Row.ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
3397 Иначе
3399   Объявляет — void* VarPtr = nullptr;
3400   Если (PropertyHandle->GetValueData(VarPtr) == FPropertyAccess::Success)
3402     Объявляет — bool bEnforceUniqueName = PropertyHandle->HasMetaData(TEXT("EnforceUniqueNames"));
3403     Объявляет — FNiagaraDataChannelVariable* Variable = static_cast<FNiagaraDataChannelVariable*>(VarPtr);
3405     Операция — Row.NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("DataChannelVarNameText", "Name: ")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ SNew(SNiagaraConstrainedBox) .MinWidth(150.0f) [ SNew( SEditableTextBox ) .Text_Lambda([NameHandle]() -> FText { FText OutText; NameHandle->GetValueAsDisplayText(OutText); return OutText; }) .Font(IDetailLayoutBuilder::GetDetailFont()) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .MaximumLength(NAME_SIZE-1) .OnTextCommitted_Lambda([NameHandle](const FText& NewName, ETextCommit::Type) { FScopedTransaction Transaction(LOCTEXT("ChangeVarName", "Change variable name")); TArray<UObject*> OuterObjects; NameHandle->GetOuterObjects(OuterObjects); for (UObject* OuterObj : OuterObjects) { OuterObj->Modify(); } NameHandle->SetValue(FName(NewName.ToString())); } ) .OnVerifyTextChanged_Lambda([bEnforceUniqueName, PropertyHandle](const FText& InNewText, FText& OutErrorMessage) -> bool { // if necessary, validate that the entered name is unique among all entries of the variable array if (!bEnforceUniqueName) { return true; } FName NewName = FName(InNewText.ToString()); if (TSharedPtr<IPropertyHandle> Handle = PropertyHandle->GetParentHandle()) { if (TSharedPtr<IPropertyHandleArray> PropertyHandleArray = Handle->AsArray()) { uint32 NumElements; PropertyHandleArray->GetNumElements(NumElements); bool bNewNameValid = true; for (uint32 i = 0; i < NumElements; i++) { TSharedRef<IPropertyHandle> ElementHandle = PropertyHandleArray->GetElement(i); void* VarPtr = nullptr; if (!ElementHandle->IsSamePropertyNode(PropertyHandle) && ElementHandle->GetValueData(VarPtr) == FPropertyAccess::Success) { if (NewName == static_cast<FNiagaraVariable*>(VarPtr)->GetName()) { bNewNameValid = false; break; } } } if (!bNewNameValid) { OutErrorMessage = LOCTEXT("DuplicateNameError", "Variable name has to be unique!"); return false; } } } return true; }) .SelectAllTextOnCommit( true ) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 2.0f, 4.0f, 2.0f) [ SNew(SNiagaraConstrainedBox) .MinWidth(150.0f) [ PropertyHandle->CreateDefaultPropertyButtonWidgets() ] ] ]
3494     Операция — Row.ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2.0f, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("DataChannelVarTypeText", "Type: ")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) [ SAssignNew(ChangeTypeButton, SComboButton) .HasDownArrow(true) .ContentPadding(0) .OnGetMenuContent(this, &FNiagaraDataChannelVariableDetailsCustomization::GetTypeMenu, TypeDefHandleHandle, Variable) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity_Lambda([Variable]() {return UEdGraphSchema_Niagara::GetTypeColor(Variable->GetType());}) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill")) ] + SHorizontalBox::Slot() .Padding(4, 2, 2, 2) [ SNew(STextBlock) .MinDesiredWidth(150) .Text_Lambda([Variable] {return Variable ? Variable->GetType().GetNameText() : FText::GetEmpty(); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] ]
```

<a id="sym-381574"></a>

## FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3425 · function

```
FText FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851502()
```

Лямбда AST · строки 3425–3425

```
3425 Захват лямбды — [NameHandle]
3425 Объявляет — FText OutText;
3425 Вызывает NameHandle->GetValueAsDisplayText(OutText)
3425 Возвращает OutText
```

<a id="sym-381575"></a>

## FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3431 · function

```
FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851602(const FText& NewName, ETextCommit::Type)
```

Лямбда AST · строки 3431–3440

```
3430 Захват лямбды — [NameHandle]
3432 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeVarName", "Change variable name"));
3433 Объявляет — TArray<UObject*> OuterObjects;
3434 Вызывает NameHandle->GetOuterObjects(OuterObjects)
3435 Перебор — for (UObject* OuterObj : OuterObjects)
3437   Вызывает OuterObj->Modify()
3439 Вызывает NameHandle->SetValue(FName(NewName.ToString()))
```

<a id="sym-381576"></a>

## FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3442 · function

```
bool FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851702(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 3442–3477

```
3441 Захват лямбды — [bEnforceUniqueName, PropertyHandle]
3444 Если (!bEnforceUniqueName)
3446   Возвращает true
3448 Объявляет — FName NewName = FName(InNewText.ToString());
3449 Если (TSharedPtr<IPropertyHandle> Handle = PropertyHandle->GetParentHandle())
3451   Если (TSharedPtr<IPropertyHandleArray> PropertyHandleArray = Handle->AsArray())
3453     Объявляет — uint32 NumElements;
3454     Вызывает PropertyHandleArray->GetNumElements(NumElements)
3455     Объявляет — bool bNewNameValid = true;
3456     Цикл — for (uint32 i = 0; i < NumElements; i++)
3458       Объявляет — TSharedRef<IPropertyHandle> ElementHandle = PropertyHandleArray->GetElement(i);
3459       Объявляет — void* VarPtr = nullptr;
3460       Если (!ElementHandle->IsSamePropertyNode(PropertyHandle) && ElementHandle->GetValueData(VarPtr) == FPropertyAccess::Success)
3462         Если (NewName == static_cast<FNiagaraVariable*>(VarPtr)->GetName())
3464           Записывает в bNewNameValid значение false
3465           Выходит из ближайшего цикла или switch — break;
3469     Если (!bNewNameValid)
3471       Записывает в OutErrorMessage значение LOCTEXT("DuplicateNameError", "Variable name has to be unique!")
3472       Возвращает false
3476 Возвращает true
```

<a id="sym-381577"></a>

## FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3523 · function

```
FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851802()
```

Лямбда AST · строки 3523–3523

```
3523 Захват лямбды — [Variable]
3523 Возвращает UEdGraphSchema_Niagara::GetTypeColor(Variable->GetType())
```

<a id="sym-381578"></a>

## FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3531 · function

```
FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren::__anonf176f8851902
```

Лямбда AST · строки 3531–3531

```
3531 Захват лямбды — [Variable]
3531 Возвращает Variable ? Variable->GetType().GetNameText() : FText::GetEmpty()
```

<a id="sym-381579"></a>

## SNiagaraDataChannelTypeSelectMenu::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3546 · function

```
SNiagaraDataChannelTypeSelectMenu::SLATE_BEGIN_ARGS(SNiagaraDataChannelTypeSelectMenu)
```

AST · строки 3546–3548

```
3547 Инициализирует — : _AutoExpandMenu(false)
3548 Пустое тело функции.
```

<a id="sym-381580"></a>

## SNiagaraDataChannelTypeSelectMenu::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3550 · prototype

```
SNiagaraDataChannelTypeSelectMenu::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,PropertyHandle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
~ Begin Required Args
```

<a id="sym-381581"></a>

## SNiagaraDataChannelTypeSelectMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3556 · prototype

```
void SNiagaraDataChannelTypeSelectMenu::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0382.md#sym-381583)

<a id="sym-381582"></a>

## SNiagaraDataChannelTypeSelectMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3559 · prototype

```
void SNiagaraDataChannelTypeSelectMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0382.md#sym-381584)

<a id="sym-381583"></a>

## SNiagaraDataChannelTypeSelectMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3567 · function

```
void SNiagaraDataChannelTypeSelectMenu::Construct(const FArguments & InArgs)
```

AST · строки 3567–3576

```
3569 Вызывает checkf(InArgs._VarToModify != nullptr, TEXT("Tried to construct change var type menu without valid var ptr!"))
3570 Записывает в this->PropertyHandle значение InArgs._PropertyHandle
3571 Записывает в this->VarToModify значение InArgs._VarToModify
3573 Объявляет — SNiagaraParameterMenu::FArguments SuperArgs;
3574 Записывает в SuperArgs._AutoExpandMenu значение InArgs._AutoExpandMenu
3575 Вызывает SNiagaraParameterMenu::Construct(SuperArgs)
```

<a id="sym-381584"></a>

## SNiagaraDataChannelTypeSelectMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3578 · function

```
void SNiagaraDataChannelTypeSelectMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 3578–3622

```
3580 Объявляет — FNiagaraMenuActionCollector Collector;
3582 Объявляет — TArray<FNiagaraTypeDefinition> Types;
3583 Вызывает FNiagaraEditorUtilities::GetAllowedUserVariableTypes(Types)
3584 Перебор — for (FNiagaraTypeDefinition& Type : Types)
3586   Если (!FNiagaraDataChannelVariable::IsAllowedType(Type))
3588     Переходит к следующей итерации — continue;
3590   Записывает в Type значение FNiagaraDataChannelVariable::ToDataChannelType(Type)
3592   Объявляет — FText Category = FNiagaraEditorUtilities::GetTypeDefinitionCategory(Type);
3593   Объявляет — const FText DisplayName = Type.GetNameText();
3594   Объявляет — const FText Tooltip = Type.GetNameText();
3595   Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateLambda( [Var=VarToModify, PropHandle=PropertyHandle, Type]() { FScopedTransaction Transaction(LOCTEXT("Set Raw Niagara Variable Type", "Set Variable Type")); check(Var); check(PropHandle.IsValid()); TArray<UObject*> Objects; PropHandle->GetOuterObjects(Objects); for (UObject* Obj : Objects) { Obj->Modify(); } PropHandle->NotifyPreChange(); Var->SetType(Type); Var->Version = FGuid::NewGuid(); PropHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropHandle->NotifyFinishedChangingProperties(); } )));
3618   Вызывает Collector.AddAction(Action, 0)
3621 Вызывает Collector.AddAllActionsTo(OutAllActions)
```

<a id="sym-381585"></a>

## SNiagaraDataChannelTypeSelectMenu::CollectAllActions::__anonf176f8851a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3599 · function

```
SNiagaraDataChannelTypeSelectMenu::CollectAllActions::__anonf176f8851a02()
```

Лямбда AST · строки 3599–3615

```
3598 Захват лямбды — [Var=VarToModify, PropHandle=PropertyHandle, Type]
3600 Объявляет — FScopedTransaction Transaction(LOCTEXT("Set Raw Niagara Variable Type", "Set Variable Type"));
3601 Вызывает check(Var)
3602 Вызывает check(PropHandle.IsValid())
3603 Объявляет — TArray<UObject*> Objects;
3604 Вызывает PropHandle->GetOuterObjects(Objects)
3605 Перебор — for (UObject* Obj : Objects)
3607   Вызывает Obj->Modify()
3610 Вызывает PropHandle->NotifyPreChange()
3611 Вызывает Var->SetType(Type)
3612 Записывает в Var->Version значение FGuid::NewGuid()
3613 Вызывает PropHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
3614 Вызывает PropHandle->NotifyFinishedChangingProperties()
```

<a id="sym-381586"></a>

## FNiagaraDataChannelVariableDetailsCustomization::GetTypeMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3624 · function

```
TSharedRef<SWidget> FNiagaraDataChannelVariableDetailsCustomization::GetTypeMenu(TSharedPtr<IPropertyHandle> InPropertyHandle,FNiagaraDataChannelVariable * Var)
```

AST · строки 3624–3633

```
3626 Объявляет — TSharedRef<SNiagaraDataChannelTypeSelectMenu> TypeSelectMenu = SNew(SNiagaraDataChannelTypeSelectMenu) .PropertyHandle(InPropertyHandle) .VarToModify(Var);
3630 Вызывает ChangeTypeButton->SetMenuContentWidgetToFocus(TypeSelectMenu->GetSearchBox())
3632 Возвращает TypeSelectMenu
```

<a id="sym-381587"></a>

## FNDCAccessContextDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3635 · function

```
void FNDCAccessContextDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 3635–3645

```
3637 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
3641 Операция — HeaderRow.ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-381588"></a>

## FNDCAccessContextDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3647 · function

```
void FNDCAccessContextDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 3647–3708

```
3649 Объявляет — bool bShowInputContext = true;
3650 Объявляет — bool bShowOutputContext = false;
3653 Объявляет — TSharedPtr<IPropertyHandle> ParentPtr = PropertyHandle->GetParentHandle();
3654 Цикл с условием — while(ParentPtr.IsValid())
3656   Если (const FStructProperty* StructProp = CastField<FStructProperty>(ParentPtr->GetProperty()))
3658     Объявляет — UScriptStruct* ParentStruct = StructProp->Struct;
3659     Если (ParentStruct == FNDCAccessContextInst::StaticStruct())
3661       Записывает в bShowInputContext значение PropertyHandle->HasMetaData(TEXT("ShowNDCAccessContextInput"))
3662       Записывает в bShowOutputContext значение PropertyHandle->HasMetaData(TEXT("ShowNDCAccessContextOutput"))
3664       Если (!bShowInputContext && !bShowOutputContext)
3667         Записывает в bShowInputContext значение true
3668         Записывает в bShowOutputContext значение false
3670       Выходит из ближайшего цикла или switch — break;
3674   Записывает в ParentPtr значение ParentPtr->GetParentHandle()
3677 Объявляет — uint32 NumAccessContextChildren = 0;
3678 Вызывает PropertyHandle->GetNumChildren(NumAccessContextChildren)
3680 Цикл — for(uint32 ChildIdx = 0; ChildIdx < NumAccessContextChildren; ++ChildIdx)
3682   Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(ChildIdx);
3683   Если (!ChildPropertyHandle.IsValid())
3685     Переходит к следующей итерации — continue;
3687   Объявляет — FProperty* ChildProperty = ChildPropertyHandle->GetProperty();
3688   Если (!ChildProperty)
3690     Переходит к следующей итерации — continue;
3693   Объявляет — bool bIsInputContext = ChildPropertyHandle->HasMetaData(TEXT("NDCAccessContextInput")) && !ChildPropertyHandle->GetProperty()->HasAnyPropertyFlags(CPF_Transient);
3694   Объявляет — bool bIsOutputContext = ChildPropertyHandle->HasMetaData(TEXT("NDCAccessContextOutput"));
3695   Если (!bIsInputContext && !bIsOutputContext)
3699     Записывает в bIsInputContext значение true
3700     Записывает в bIsOutputContext значение true
3703   Если ((bShowInputContext && bIsInputContext) || (bShowOutputContext && bIsOutputContext))
3705     Вызывает ChildBuilder.AddProperty(ChildPropertyHandle.ToSharedRef())
```

<a id="sym-381589"></a>

## FNiagaraDataChannelReferenceDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3711 · function

```
void FNiagaraDataChannelReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 3711–3721

```
3713 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
3717 Операция — HeaderRow.ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-381590"></a>

## FNiagaraDataChannelReferenceDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3723 · function

```
void FNiagaraDataChannelReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 3723–3747

```
3725 Записывает в PropertyPtr значение PropertyHandle.ToSharedPtr()
3727 Объявляет — uint32 NumChildren = 0;
3728 Вызывает PropertyHandle->GetNumChildren(NumChildren)
3730 Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ++ChildIdx)
3732   Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(ChildIdx);
3733   Если (!ChildPropertyHandle.IsValid())
3735     Переходит к следующей итерации — continue;
3737   Объявляет — FProperty* ChildProperty = ChildPropertyHandle->GetProperty();
3738   Если (!ChildProperty)
3740     Переходит к следующей итерации — continue;
3743   Вызывает ChildBuilder.AddProperty(ChildPropertyHandle.ToSharedRef())
3745   Вызывает ChildPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FNiagaraDataChannelReferenceDetailsCustomization::OnValueChanged))
```

<a id="sym-381591"></a>

## FNiagaraDataChannelReferenceDetailsCustomization::OnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp, строка 3749 · function

```
void FNiagaraDataChannelReferenceDetailsCustomization::OnValueChanged()
```

AST · строки 3749–3757

```
3751 Объявляет — void* DataPtr = nullptr;
3752 Если (PropertyPtr.IsValid() && PropertyPtr->GetValueData(DataPtr) == FPropertyAccess::Success)
3754   Объявляет — FNiagaraDataChannelReference* ValuePtr = static_cast<FNiagaraDataChannelReference*>(DataPtr);
3755   Вызывает ValuePtr->OnValueChanged()
```

<a id="sym-381592"></a>

## FScriptVarBindingNameSubscriptionArgs::FScriptVarBindingNameSubscriptionArgs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 34 · function

```
FScriptVarBindingNameSubscriptionArgs::FScriptVarBindingNameSubscriptionArgs()
```

AST · строки 34–39

```
35 Инициализирует — : SourceParameterDefinitions(nullptr) , SourceScriptVar(nullptr) , DestScriptVar(nullptr)
38 Пустое тело функции.
```

<a id="sym-381593"></a>

## FScriptVarBindingNameSubscriptionArgs::FScriptVarBindingNameSubscriptionArgs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 41 · function

```
FScriptVarBindingNameSubscriptionArgs::FScriptVarBindingNameSubscriptionArgs(UNiagaraParameterDefinitions * InSourceParameterDefinitions,const UNiagaraScriptVariable * InSourceScriptVar,const UNiagaraScriptVariable * InDestScriptVar)
```

AST · строки 41–46

```
42 Инициализирует — : SourceParameterDefinitions(InSourceParameterDefinitions) , SourceScriptVar(InSourceScriptVar) , DestScriptVar(InDestScriptVar)
45 Пустое тело функции.
```

<a id="sym-381594"></a>

## FNiagaraNumericCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 56 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraNumericCustomization::MakeInstance()
```

AST · строки 56–59

```
58 Возвращает MakeShared<FNiagaraNumericCustomization>()
```

<a id="sym-381595"></a>

## FNiagaraNumericCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 61 · prototype

```
void FNiagaraNumericCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381437)

<a id="sym-381596"></a>

## FNiagaraNumericCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 63 · function

```
void FNiagaraNumericCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-381597"></a>

## FNiagaraBoolCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 72 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraBoolCustomization::MakeInstance()
```

AST · строки 72–75

```
74 Возвращает MakeShared<FNiagaraBoolCustomization>()
```

<a id="sym-381598"></a>

## FNiagaraBoolCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 77 · prototype

```
void FNiagaraBoolCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381438)

<a id="sym-381599"></a>

## FNiagaraBoolCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 79 · function

```
void FNiagaraBoolCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 79–80

```
80 Пустое тело функции.
```

<a id="sym-381600"></a>

## FNiagaraBoolCustomization::OnGetCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 84 · prototype

```
ECheckBoxState FNiagaraBoolCustomization::OnGetCheckState() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381439)

<a id="sym-381601"></a>

## FNiagaraBoolCustomization::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 86 · prototype

```
void FNiagaraBoolCustomization::OnCheckStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0382.md#sym-381440)

<a id="sym-381602"></a>

## FNiagaraMatrixCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 96 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraMatrixCustomization::MakeInstance()
```

AST · строки 96–99

```
98 Возвращает MakeShared<FNiagaraMatrixCustomization>()
```

<a id="sym-381603"></a>

## FNiagaraMatrixCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 101 · prototype

```
void FNiagaraMatrixCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381441)

<a id="sym-381604"></a>

## FNiagaraStackAssetAction_VarBind::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 110 · prototype

```
FNiagaraStackAssetAction_VarBind::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-381605"></a>

## FNiagaraStackAssetAction_VarBind::StaticGetTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 119 · function

```
FName FNiagaraStackAssetAction_VarBind::StaticGetTypeId()
```

AST · строки 119–119

```
119 Объявляет — static FName Type("FNiagaraStackAssetAction_VarBind");
119 Возвращает Type
```

<a id="sym-381606"></a>

## FNiagaraStackAssetAction_VarBind::GetTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 120 · function

```
FName FNiagaraStackAssetAction_VarBind::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает StaticGetTypeId()
```

<a id="sym-381607"></a>

## FNiagaraStackAssetAction_VarBind::FNiagaraStackAssetAction_VarBind

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 122 · function

```
FNiagaraStackAssetAction_VarBind::FNiagaraStackAssetAction_VarBind()
```

AST · строки 122–124

```
123 Инициализирует — : FEdGraphSchemaAction()
124 Пустое тело функции.
```

<a id="sym-381608"></a>

## FNiagaraStackAssetAction_VarBind::FNiagaraStackAssetAction_VarBind

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 126 · function

```
FNiagaraStackAssetAction_VarBind::FNiagaraStackAssetAction_VarBind(FName InVarName,FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords)
```

AST · строки 126–136

```
133 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, MoveTemp(InKeywords)) , VarName(InVarName) , LibraryNameSubscriptionArgs(FScriptVarBindingNameSubscriptionArgs())
136 Пустое тело функции.
```

<a id="sym-381609"></a>

## FNiagaraStackAssetAction_VarBind::FNiagaraStackAssetAction_VarBind

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 138 · function

```
FNiagaraStackAssetAction_VarBind::FNiagaraStackAssetAction_VarBind(FName InVarName,FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords,FScriptVarBindingNameSubscriptionArgs InLibraryNameSubscriptionArgs)
```

AST · строки 138–149

```
146 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, MoveTemp(InKeywords)) , VarName(InVarName) , LibraryNameSubscriptionArgs(InLibraryNameSubscriptionArgs)
149 Пустое тело функции.
```

<a id="sym-381610"></a>

## FNiagaraStackAssetAction_VarBind::PerformAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 152 · function

```
UEdGraphNode * FNiagaraStackAssetAction_VarBind::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 152–155

```
154 Возвращает nullptr
```

<a id="sym-381611"></a>

## FNiagaraStackAssetAction_VarBind::FindVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 158 · prototype

```
TArray<FNiagaraVariableBase> FNiagaraStackAssetAction_VarBind::FindVariables(UNiagaraSystem * NiagaraSystem,const FVersionedNiagaraEmitter & InEmitter,bool bSystem,bool bEmitter,bool bParticles,bool bUser,bool bAllowStatic)
```

[Разбор связанной реализации](symbols-0382.md#sym-381442)

<a id="sym-381612"></a>

## FNiagaraVariableAttributeBindingCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 165 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraVariableAttributeBindingCustomization::MakeInstance()
```

AST · строки 165–168

```
167 Возвращает MakeShared<FNiagaraVariableAttributeBindingCustomization>()
```

<a id="sym-381613"></a>

## FNiagaraVariableAttributeBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 171 · prototype

```
void FNiagaraVariableAttributeBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381457)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381614"></a>

## FNiagaraVariableAttributeBindingCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 172 · function

```
void FNiagaraVariableAttributeBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-381615"></a>

## FNiagaraVariableAttributeBindingCustomization::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 175 · prototype

```
bool FNiagaraVariableAttributeBindingCustomization::IsValid() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381443)

<a id="sym-381616"></a>

## FNiagaraVariableAttributeBindingCustomization::GetMissingText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 176 · prototype

```
FText FNiagaraVariableAttributeBindingCustomization::GetMissingText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381444)

<a id="sym-381617"></a>

## FNiagaraVariableAttributeBindingCustomization::IsResetToDefaultsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 178 · prototype

```
EVisibility FNiagaraVariableAttributeBindingCustomization::IsResetToDefaultsVisible() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381455)

<a id="sym-381618"></a>

## FNiagaraVariableAttributeBindingCustomization::OnResetToDefaultsClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 179 · prototype

```
FReply FNiagaraVariableAttributeBindingCustomization::OnResetToDefaultsClicked()
```

[Разбор связанной реализации](symbols-0382.md#sym-381456)

<a id="sym-381619"></a>

## FNiagaraVariableAttributeBindingCustomization::ResetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 180 · prototype

```
void FNiagaraVariableAttributeBindingCustomization::ResetToDefault()
```

[Разбор связанной реализации](symbols-0382.md#sym-381454)

<a id="sym-381620"></a>

## FNiagaraVariableAttributeBindingCustomization::GetVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 181 · prototype

```
FName FNiagaraVariableAttributeBindingCustomization::GetVariableName() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381445)

<a id="sym-381621"></a>

## FNiagaraVariableAttributeBindingCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 182 · prototype

```
FText FNiagaraVariableAttributeBindingCustomization::GetCurrentText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381446)

<a id="sym-381622"></a>

## FNiagaraVariableAttributeBindingCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 183 · prototype

```
FText FNiagaraVariableAttributeBindingCustomization::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381447)

<a id="sym-381623"></a>

## FNiagaraVariableAttributeBindingCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 184 · prototype

```
TSharedRef<SWidget> FNiagaraVariableAttributeBindingCustomization::OnGetMenuContent() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381448)

<a id="sym-381624"></a>

## FNiagaraVariableAttributeBindingCustomization::GetNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 185 · prototype

```
TArray<FName> FNiagaraVariableAttributeBindingCustomization::GetNames() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381449)

<a id="sym-381625"></a>

## FNiagaraVariableAttributeBindingCustomization::ChangeSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 187 · prototype

```
void FNiagaraVariableAttributeBindingCustomization::ChangeSource(FName InVarName)
```

[Разбор связанной реализации](symbols-0382.md#sym-381453)

<a id="sym-381626"></a>

## FNiagaraVariableAttributeBindingCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 188 · prototype

```
void FNiagaraVariableAttributeBindingCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0382.md#sym-381450)

<a id="sym-381627"></a>

## FNiagaraVariableAttributeBindingCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 189 · prototype

```
TSharedRef<SWidget> FNiagaraVariableAttributeBindingCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0382.md#sym-381451)

<a id="sym-381628"></a>

## FNiagaraVariableAttributeBindingCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 190 · prototype

```
void FNiagaraVariableAttributeBindingCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0382.md#sym-381452)

<a id="sym-381629"></a>

## FNiagaraUserParameterBindingCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 208 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraUserParameterBindingCustomization::MakeInstance()
```

AST · строки 208–211

```
210 Возвращает MakeShared<FNiagaraUserParameterBindingCustomization>()
```

<a id="sym-381630"></a>

## FNiagaraUserParameterBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 214 · prototype

```
void FNiagaraUserParameterBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381468)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381631"></a>

## FNiagaraUserParameterBindingCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 215 · function

```
void FNiagaraUserParameterBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-381632"></a>

## FNiagaraUserParameterBindingCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 218 · prototype

```
FText FNiagaraUserParameterBindingCustomization::GetCurrentText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381460)

<a id="sym-381633"></a>

## FNiagaraUserParameterBindingCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 219 · prototype

```
FText FNiagaraUserParameterBindingCustomization::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381461)

<a id="sym-381634"></a>

## FNiagaraUserParameterBindingCustomization::GetVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 220 · prototype

```
FName FNiagaraUserParameterBindingCustomization::GetVariableName() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381459)

<a id="sym-381635"></a>

## FNiagaraUserParameterBindingCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 221 · prototype

```
TSharedRef<SWidget> FNiagaraUserParameterBindingCustomization::OnGetMenuContent() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381462)

<a id="sym-381636"></a>

## FNiagaraUserParameterBindingCustomization::GetNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 222 · prototype

```
TArray<FName> FNiagaraUserParameterBindingCustomization::GetNames() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381463)

<a id="sym-381637"></a>

## FNiagaraUserParameterBindingCustomization::ChangeSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 223 · prototype

```
void FNiagaraUserParameterBindingCustomization::ChangeSource(FName InVarName)
```

[Разбор связанной реализации](symbols-0382.md#sym-381467)

<a id="sym-381638"></a>

## FNiagaraUserParameterBindingCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 224 · prototype

```
void FNiagaraUserParameterBindingCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0382.md#sym-381464)

<a id="sym-381639"></a>

## FNiagaraUserParameterBindingCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 225 · prototype

```
TSharedRef<SWidget> FNiagaraUserParameterBindingCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0382.md#sym-381465)

<a id="sym-381640"></a>

## FNiagaraUserParameterBindingCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 226 · prototype

```
void FNiagaraUserParameterBindingCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0382.md#sym-381466)

<a id="sym-381641"></a>

## FNiagaraUserParameterBindingCustomization::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 228 · function

```
bool FNiagaraUserParameterBindingCustomization::IsValid() const
```

AST · строки 228–228

```
228 Возвращает BaseSystemWeakPtr.IsValid() && ObjectCustomizingWeakPtr.IsValid()
```

<a id="sym-381642"></a>

## FNiagaraMaterialAttributeBindingCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 241 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraMaterialAttributeBindingCustomization::MakeInstance()
```

AST · строки 241–244

```
243 Возвращает MakeShared<FNiagaraMaterialAttributeBindingCustomization>()
```

<a id="sym-381643"></a>

## FNiagaraMaterialAttributeBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 247 · prototype

```
void FNiagaraMaterialAttributeBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381494)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381644"></a>

## FNiagaraMaterialAttributeBindingCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 248 · prototype

```
void FNiagaraMaterialAttributeBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381495)

<a id="sym-381645"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 251 · prototype

```
FText FNiagaraMaterialAttributeBindingCustomization::GetNiagaraCurrentText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381471)

<a id="sym-381646"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 252 · prototype

```
FText FNiagaraMaterialAttributeBindingCustomization::GetNiagaraTooltipText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381473)

<a id="sym-381647"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 253 · prototype

```
FName FNiagaraMaterialAttributeBindingCustomization::GetNiagaraVariableName() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381469)

<a id="sym-381648"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 254 · prototype

```
FText FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381480)

<a id="sym-381649"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 255 · prototype

```
FName FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableName() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381470)

<a id="sym-381650"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 256 · prototype

```
EVisibility FNiagaraMaterialAttributeBindingCustomization::GetNiagaraChildVariableVisibility() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381481)

<a id="sym-381651"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnGetNiagaraMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 258 · prototype

```
TSharedRef<SWidget> FNiagaraMaterialAttributeBindingCustomization::OnGetNiagaraMenuContent() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381474)

<a id="sym-381652"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetNiagaraNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 259 · prototype

```
TArray<TPair<FNiagaraVariableBase,FNiagaraVariableBase>> FNiagaraMaterialAttributeBindingCustomization::GetNiagaraNames() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381477)

<a id="sym-381653"></a>

## FNiagaraMaterialAttributeBindingCustomization::ChangeNiagaraSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 260 · prototype

```
void FNiagaraMaterialAttributeBindingCustomization::ChangeNiagaraSource(FNiagaraStackAssetAction_VarBind * InVar)
```

[Разбор связанной реализации](symbols-0382.md#sym-381484)

<a id="sym-381654"></a>

## FNiagaraMaterialAttributeBindingCustomization::CollectAllNiagaraActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 261 · prototype

```
void FNiagaraMaterialAttributeBindingCustomization::CollectAllNiagaraActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0382.md#sym-381479)

<a id="sym-381655"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForNiagaraAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 262 · prototype

```
TSharedRef<SWidget> FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForNiagaraAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0382.md#sym-381482)

<a id="sym-381656"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnNiagaraActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 263 · prototype

```
void FNiagaraMaterialAttributeBindingCustomization::OnNiagaraActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0382.md#sym-381483)

<a id="sym-381657"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetMaterialCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 265 · prototype

```
FText FNiagaraMaterialAttributeBindingCustomization::GetMaterialCurrentText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381485)

<a id="sym-381658"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetMaterialTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 266 · prototype

```
FText FNiagaraMaterialAttributeBindingCustomization::GetMaterialTooltipText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381486)

<a id="sym-381659"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnGetMaterialMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 267 · prototype

```
TSharedRef<SWidget> FNiagaraMaterialAttributeBindingCustomization::OnGetMaterialMenuContent() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381487)

<a id="sym-381660"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetMaterialParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 268 · prototype

```
void FNiagaraMaterialAttributeBindingCustomization::GetMaterialParameters(TArray<TPair<FName,FString>> & OutBindingNameAndDescription) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381488)

<a id="sym-381661"></a>

## FNiagaraMaterialAttributeBindingCustomization::ChangeMaterialSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 269 · prototype

```
void FNiagaraMaterialAttributeBindingCustomization::ChangeMaterialSource(FName InVarName)
```

[Разбор связанной реализации](symbols-0382.md#sym-381493)

<a id="sym-381662"></a>

## FNiagaraMaterialAttributeBindingCustomization::CollectAllMaterialActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 270 · prototype

```
void FNiagaraMaterialAttributeBindingCustomization::CollectAllMaterialActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0382.md#sym-381490)

<a id="sym-381663"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForMaterialAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 271 · prototype

```
TSharedRef<SWidget> FNiagaraMaterialAttributeBindingCustomization::OnCreateWidgetForMaterialAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0382.md#sym-381491)

<a id="sym-381664"></a>

## FNiagaraMaterialAttributeBindingCustomization::OnMaterialActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 272 · prototype

```
void FNiagaraMaterialAttributeBindingCustomization::OnMaterialActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0382.md#sym-381492)

<a id="sym-381665"></a>

## FNiagaraMaterialAttributeBindingCustomization::GetAllowedVariableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 274 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraMaterialAttributeBindingCustomization::GetAllowedVariableTypes() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381475)

<a id="sym-381666"></a>

## FNiagaraMaterialAttributeBindingCustomization::MakeCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 275 · prototype

```
FText FNiagaraMaterialAttributeBindingCustomization::MakeCurrentText(const FNiagaraVariableBase & BaseVar,const FNiagaraVariableBase & ChildVar)
```

[Разбор связанной реализации](symbols-0382.md#sym-381472)

<a id="sym-381667"></a>

## FNiagaraDataInterfaceBindingCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 295 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDataInterfaceBindingCustomization::MakeInstance()
```

AST · строки 295–298

```
297 Возвращает MakeShared<FNiagaraDataInterfaceBindingCustomization>()
```

<a id="sym-381668"></a>

## FNiagaraDataInterfaceBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 301 · prototype

```
void FNiagaraDataInterfaceBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381507)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381669"></a>

## FNiagaraDataInterfaceBindingCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 302 · function

```
void FNiagaraDataInterfaceBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-381670"></a>

## FNiagaraDataInterfaceBindingCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 305 · prototype

```
FText FNiagaraDataInterfaceBindingCustomization::GetCurrentText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381498)

<a id="sym-381671"></a>

## FNiagaraDataInterfaceBindingCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 306 · prototype

```
FText FNiagaraDataInterfaceBindingCustomization::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381499)

<a id="sym-381672"></a>

## FNiagaraDataInterfaceBindingCustomization::GetVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 307 · prototype

```
FName FNiagaraDataInterfaceBindingCustomization::GetVariableName() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381497)

<a id="sym-381673"></a>

## FNiagaraDataInterfaceBindingCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 308 · prototype

```
TSharedRef<SWidget> FNiagaraDataInterfaceBindingCustomization::OnGetMenuContent() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381500)

<a id="sym-381674"></a>

## FNiagaraDataInterfaceBindingCustomization::GetNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 309 · prototype

```
TArray<FName> FNiagaraDataInterfaceBindingCustomization::GetNames() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381501)

<a id="sym-381675"></a>

## FNiagaraDataInterfaceBindingCustomization::ChangeSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 310 · prototype

```
void FNiagaraDataInterfaceBindingCustomization::ChangeSource(FName InVarName)
```

[Разбор связанной реализации](symbols-0382.md#sym-381506)

<a id="sym-381676"></a>

## FNiagaraDataInterfaceBindingCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 311 · prototype

```
void FNiagaraDataInterfaceBindingCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0382.md#sym-381503)

<a id="sym-381677"></a>

## FNiagaraDataInterfaceBindingCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 312 · prototype

```
TSharedRef<SWidget> FNiagaraDataInterfaceBindingCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0382.md#sym-381504)

<a id="sym-381678"></a>

## FNiagaraDataInterfaceBindingCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 313 · prototype

```
void FNiagaraDataInterfaceBindingCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0382.md#sym-381505)

<a id="sym-381679"></a>

## FNiagaraDataInterfaceBindingCustomization::IsResetToDefaultsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 315 · prototype

```
EVisibility FNiagaraDataInterfaceBindingCustomization::IsResetToDefaultsVisible() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381508)

<a id="sym-381680"></a>

## FNiagaraDataInterfaceBindingCustomization::OnResetToDefaultsClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 316 · prototype

```
FReply FNiagaraDataInterfaceBindingCustomization::OnResetToDefaultsClicked()
```

[Разбор связанной реализации](symbols-0382.md#sym-381509)

<a id="sym-381681"></a>

## FNiagaraScriptVariableBindingCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 330 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraScriptVariableBindingCustomization::MakeInstance()
```

AST · строки 330–333

```
332 Возвращает MakeShared<FNiagaraScriptVariableBindingCustomization>()
```

<a id="sym-381682"></a>

## FNiagaraScriptVariableBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 336 · prototype

```
void FNiagaraScriptVariableBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381522)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381683"></a>

## FNiagaraScriptVariableBindingCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 337 · function

```
void FNiagaraScriptVariableBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-381684"></a>

## FNiagaraScriptVariableBindingCustomization::GetVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 341 · prototype

```
FName FNiagaraScriptVariableBindingCustomization::GetVariableName() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381510)

Комментарий исходника

```
Helpers
```

<a id="sym-381685"></a>

## FNiagaraScriptVariableBindingCustomization::GetCurrentText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 342 · prototype

```
FText FNiagaraScriptVariableBindingCustomization::GetCurrentText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381511)

<a id="sym-381686"></a>

## FNiagaraScriptVariableBindingCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 343 · prototype

```
FText FNiagaraScriptVariableBindingCustomization::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381512)

<a id="sym-381687"></a>

## FNiagaraScriptVariableBindingCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 344 · prototype

```
TSharedRef<SWidget> FNiagaraScriptVariableBindingCustomization::OnGetMenuContent() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381513)

<a id="sym-381688"></a>

## FNiagaraScriptVariableBindingCustomization::GetGraphParameterBindingActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 345 · prototype

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FNiagaraScriptVariableBindingCustomization::GetGraphParameterBindingActions(const UNiagaraGraph * Graph)
```

[Разбор связанной реализации](symbols-0382.md#sym-381514)

<a id="sym-381689"></a>

## FNiagaraScriptVariableBindingCustomization::GetEngineConstantBindingActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 346 · prototype

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FNiagaraScriptVariableBindingCustomization::GetEngineConstantBindingActions()
```

[Разбор связанной реализации](symbols-0382.md#sym-381515)

<a id="sym-381690"></a>

## FNiagaraScriptVariableBindingCustomization::GetLibraryParameterBindingActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 347 · prototype

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FNiagaraScriptVariableBindingCustomization::GetLibraryParameterBindingActions()
```

[Разбор связанной реализации](symbols-0382.md#sym-381516)

<a id="sym-381691"></a>

## FNiagaraScriptVariableBindingCustomization::ChangeSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 348 · prototype

```
void FNiagaraScriptVariableBindingCustomization::ChangeSource(FName InVarName)
```

[Разбор связанной реализации](symbols-0382.md#sym-381521)

<a id="sym-381692"></a>

## FNiagaraScriptVariableBindingCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 349 · prototype

```
void FNiagaraScriptVariableBindingCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0382.md#sym-381518)

<a id="sym-381693"></a>

## FNiagaraScriptVariableBindingCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 350 · prototype

```
TSharedRef<SWidget> FNiagaraScriptVariableBindingCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0382.md#sym-381519)

<a id="sym-381694"></a>

## FNiagaraScriptVariableBindingCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 351 · prototype

```
void FNiagaraScriptVariableBindingCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0382.md#sym-381520)

<a id="sym-381695"></a>

## FNiagaraVariableMetaDataCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 366 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraVariableMetaDataCustomization::MakeInstance()
```

AST · строки 366–369

```
368 Возвращает MakeShared<FNiagaraVariableMetaDataCustomization>()
```

<a id="sym-381696"></a>

## FNiagaraVariableMetaDataCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 371 · function

```
void FNiagaraVariableMetaDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Границы Ctags · строки 371–371

```
371 Пустое тело функции.
```

<a id="sym-381697"></a>

## FNiagaraVariableMetaDataCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 373 · prototype

```
void FNiagaraVariableMetaDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381525)

<a id="sym-381698"></a>

## FNiagaraSystemScalabilityOverrideCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 380 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraSystemScalabilityOverrideCustomization::MakeInstance()
```

AST · строки 380–383

```
382 Возвращает MakeShared<FNiagaraSystemScalabilityOverrideCustomization>()
```

<a id="sym-381699"></a>

## FNiagaraSystemScalabilityOverrideCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 385 · prototype

```
void FNiagaraSystemScalabilityOverrideCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381526)

<a id="sym-381700"></a>

## FNiagaraSystemScalabilityOverrideCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 387 · prototype

```
void FNiagaraSystemScalabilityOverrideCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381527)

<a id="sym-381701"></a>

## FNiagaraRendererMaterialParameterCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 394 · prototype

```
void FNiagaraRendererMaterialParameterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381530)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-381702"></a>

## FNiagaraRendererMaterialParameterCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 395 · prototype

```
void FNiagaraRendererMaterialParameterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381531)

<a id="sym-381703"></a>

## FNiagaraRendererMaterialParameterCustomization::GetBindingNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 398 · prototype

```
FText FNiagaraRendererMaterialParameterCustomization::GetBindingNameText(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381532)

<a id="sym-381704"></a>

## FNiagaraRendererMaterialParameterCustomization::GetBindingName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 399 · prototype

```
FName FNiagaraRendererMaterialParameterCustomization::GetBindingName(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381533)

<a id="sym-381705"></a>

## FNiagaraRendererMaterialParameterCustomization::GetMaterialBindingTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 400 · prototype

```
FText FNiagaraRendererMaterialParameterCustomization::GetMaterialBindingTooltip(FName ParameterName,const FString & ParameterDesc)
```

[Разбор связанной реализации](symbols-0382.md#sym-381534)

<a id="sym-381706"></a>

## FNiagaraRendererMaterialParameterCustomization::OnGetMaterialBindingNameMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 401 · prototype

```
TSharedRef<SWidget> FNiagaraRendererMaterialParameterCustomization::OnGetMaterialBindingNameMenuContent(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381535)

<a id="sym-381707"></a>

## FNiagaraRendererMaterialParameterCustomization::CustomizeChildProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 403 · function

```
bool FNiagaraRendererMaterialParameterCustomization::CustomizeChildProperty(class IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 403–403

```
403 Возвращает false
```

<a id="sym-381708"></a>

## FNiagaraRendererMaterialParameterCustomization::GetMaterialParameterInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 404 · prototype

```
void FNiagaraRendererMaterialParameterCustomization::GetMaterialParameterInfos(UMaterialInterface * Material,TArray<FMaterialParameterInfo> & OutMaterialParameterInfos) const
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-381709"></a>

## FNiagaraRendererMaterialScalarParameterCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 415 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraRendererMaterialScalarParameterCustomization::MakeInstance()
```

AST · строки 415–418

```
417 Возвращает MakeShared<FNiagaraRendererMaterialScalarParameterCustomization>()
```

<a id="sym-381710"></a>

## FNiagaraRendererMaterialScalarParameterCustomization::GetMaterialParameterInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 420 · prototype

```
void FNiagaraRendererMaterialScalarParameterCustomization::GetMaterialParameterInfos(UMaterialInterface * Material,TArray<FMaterialParameterInfo> & OutMaterialParameterInfos) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381538)

<a id="sym-381711"></a>

## FNiagaraRendererMaterialScalarParameterCustomization::CustomizeChildProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 421 · prototype

```
bool FNiagaraRendererMaterialScalarParameterCustomization::CustomizeChildProperty(class IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0382.md#sym-381539)

<a id="sym-381712"></a>

## FNiagaraRendererMaterialVectorParameterCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 427 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraRendererMaterialVectorParameterCustomization::MakeInstance()
```

AST · строки 427–430

```
429 Возвращает MakeShared<FNiagaraRendererMaterialVectorParameterCustomization>()
```

<a id="sym-381713"></a>

## FNiagaraRendererMaterialVectorParameterCustomization::GetMaterialParameterInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 432 · prototype

```
void FNiagaraRendererMaterialVectorParameterCustomization::GetMaterialParameterInfos(UMaterialInterface * Material,TArray<FMaterialParameterInfo> & OutMaterialParameterInfos) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381540)

<a id="sym-381714"></a>

## FNiagaraRendererMaterialVectorParameterCustomization::CustomizeChildProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 433 · prototype

```
bool FNiagaraRendererMaterialVectorParameterCustomization::CustomizeChildProperty(IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0382.md#sym-381541)

<a id="sym-381715"></a>

## FNiagaraRendererMaterialTextureParameterCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 439 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraRendererMaterialTextureParameterCustomization::MakeInstance()
```

AST · строки 439–442

```
441 Возвращает MakeShared<FNiagaraRendererMaterialTextureParameterCustomization>()
```

<a id="sym-381716"></a>

## FNiagaraRendererMaterialTextureParameterCustomization::GetMaterialParameterInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 444 · prototype

```
void FNiagaraRendererMaterialTextureParameterCustomization::GetMaterialParameterInfos(UMaterialInterface * Material,TArray<FMaterialParameterInfo> & OutMaterialParameterInfos) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381542)

<a id="sym-381717"></a>

## FNiagaraRendererMaterialTextureParameterCustomization::CustomizeChildProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 445 · prototype

```
bool FNiagaraRendererMaterialTextureParameterCustomization::CustomizeChildProperty(IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0382.md#sym-381543)

<a id="sym-381718"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 451 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraRendererMaterialStaticBoolParameterCustomization::MakeInstance()
```

AST · строки 451–454

```
453 Возвращает MakeShared<FNiagaraRendererMaterialStaticBoolParameterCustomization>()
```

<a id="sym-381719"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::CustomizeChildProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 456 · prototype

```
bool FNiagaraRendererMaterialStaticBoolParameterCustomization::CustomizeChildProperty(class IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0382.md#sym-381544)

<a id="sym-381720"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::GetMaterialParameterInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 457 · prototype

```
void FNiagaraRendererMaterialStaticBoolParameterCustomization::GetMaterialParameterInfos(UMaterialInterface * Material,TArray<FMaterialParameterInfo> & OutMaterialParameterInfos) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381545)

<a id="sym-381721"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::OnGetStaticVariablelBindingNameMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 458 · prototype

```
TSharedRef<SWidget> FNiagaraRendererMaterialStaticBoolParameterCustomization::OnGetStaticVariablelBindingNameMenuContent() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381546)

<a id="sym-381722"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::ResolveParameterStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 461 · prototype

```
struct:FNiagaraRendererMaterialStaticBoolParameter * FNiagaraRendererMaterialStaticBoolParameterCustomization::ResolveParameterStruct() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381548)

<a id="sym-381723"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::GetWidgetIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 463 · prototype

```
int32 FNiagaraRendererMaterialStaticBoolParameterCustomization::GetWidgetIndex() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381549)

<a id="sym-381724"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 465 · prototype

```
void FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381550)

<a id="sym-381725"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 466 · prototype

```
void FNiagaraRendererMaterialStaticBoolParameterCustomization::SetValue(bool Value) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381551)

<a id="sym-381726"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::GetCurrentConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 468 · prototype

```
FText FNiagaraRendererMaterialStaticBoolParameterCustomization::GetCurrentConstantValue() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381552)

<a id="sym-381727"></a>

## FNiagaraRendererMaterialStaticBoolParameterCustomization::GetConstantText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 469 · prototype

```
FText FNiagaraRendererMaterialStaticBoolParameterCustomization::GetConstantText(bool bValue) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381553)

<a id="sym-381728"></a>

## FNiagaraVariableDetailsCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 478 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraVariableDetailsCustomization::MakeInstance()
```

AST · строки 478–481

```
480 Возвращает MakeShared<FNiagaraVariableDetailsCustomization>()
```

<a id="sym-381729"></a>

## FNiagaraVariableDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 483 · prototype

```
void FNiagaraVariableDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381564)

<a id="sym-381730"></a>

## FNiagaraVariableDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 485 · prototype

```
void FNiagaraVariableDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381565)

<a id="sym-381731"></a>

## FNiagaraVariableDetailsCustomization::GetTypeMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 488 · prototype

```
TSharedRef<SWidget> FNiagaraVariableDetailsCustomization::GetTypeMenu(TSharedPtr<IPropertyHandle> InPropertyHandle,FNiagaraVariable * Var)
```

[Разбор связанной реализации](symbols-0382.md#sym-381571)

<a id="sym-381732"></a>

## FNiagaraDataChannelVariableDetailsCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 495 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDataChannelVariableDetailsCustomization::MakeInstance()
```

AST · строки 495–498

```
497 Возвращает MakeShared<FNiagaraDataChannelVariableDetailsCustomization>()
```

<a id="sym-381733"></a>

## FNiagaraDataChannelVariableDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 500 · prototype

```
void FNiagaraDataChannelVariableDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381572)

<a id="sym-381734"></a>

## FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 502 · prototype

```
void FNiagaraDataChannelVariableDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381573)

<a id="sym-381735"></a>

## FNiagaraDataChannelVariableDetailsCustomization::GetTypeMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 505 · prototype

```
TSharedRef<SWidget> FNiagaraDataChannelVariableDetailsCustomization::GetTypeMenu(TSharedPtr<IPropertyHandle> InPropertyHandle,FNiagaraDataChannelVariable * Var)
```

[Разбор связанной реализации](symbols-0382.md#sym-381586)

<a id="sym-381736"></a>

## FNDCAccessContextDetailsCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 513 · function

```
TSharedRef<IPropertyTypeCustomization> FNDCAccessContextDetailsCustomization::MakeInstance()
```

AST · строки 513–513

```
513 Возвращает MakeShared<FNDCAccessContextDetailsCustomization>()
```

<a id="sym-381737"></a>

## FNDCAccessContextDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 514 · prototype

```
void FNDCAccessContextDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381587)

<a id="sym-381738"></a>

## FNDCAccessContextDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 515 · prototype

```
void FNDCAccessContextDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381588)

<a id="sym-381739"></a>

## FNiagaraDataChannelReferenceDetailsCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 522 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDataChannelReferenceDetailsCustomization::MakeInstance()
```

AST · строки 522–522

```
522 Возвращает MakeShared<FNiagaraDataChannelReferenceDetailsCustomization>()
```

<a id="sym-381740"></a>

## FNiagaraDataChannelReferenceDetailsCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 523 · prototype

```
void FNiagaraDataChannelReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381589)

<a id="sym-381741"></a>

## FNiagaraDataChannelReferenceDetailsCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 524 · prototype

```
void FNiagaraDataChannelReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0382.md#sym-381590)

<a id="sym-381742"></a>

## FNiagaraDataChannelReferenceDetailsCustomization::OnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.h, строка 527 · prototype

```
void FNiagaraDataChannelReferenceDetailsCustomization::OnValueChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381591)

<a id="sym-381743"></a>

## DataChannelVisualizer::GetFrame

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 14 · function

```
const FNDIDataChannelWriteSimCacheFrame & DataChannelVisualizer::GetFrame(TSharedPtr<FNiagaraSimCacheViewModel> SimCacheViewModel,const UNDIDataChannelWriteSimCacheData * DataChannelData)
```

Границы Ctags · строки 14–18

```
16 Объявляет — int32 FrameIndex = FMath::Clamp(SimCacheViewModel->GetFrameIndex(), 0, DataChannelData->FrameData.Num() - 1);
17 Возвращает DataChannelData->FrameData[FrameIndex]
```

<a id="sym-381744"></a>

## DataChannelVisualizer::ChannelVariableToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 20 · function

```
FText DataChannelVisualizer::ChannelVariableToString(const FNiagaraVariable & Var)
```

AST · строки 20–82

```
22 Если (!Var.IsDataAllocated())
24   Возвращает FText()
26 Объявляет — FNumberFormattingOptions NumberFormat = FNumberFormattingOptions() .SetUseGrouping(false) .SetMaximumFractionalDigits(4) .SetMinimumFractionalDigits(0);
31 Если (Var.GetType() == FNiagaraTypeHelper::GetDoubleDef())
33   Объявляет — double Value = Var.GetValue<double>();
34   Возвращает FText::Format(FText::FromString("{0}"), FText::AsNumber(Value, &NumberFormat))
36 Если (Var.GetType() == FNiagaraTypeDefinition::GetBoolDef())
38   Объявляет — bool Value = Var.GetValue<bool>();
39   Возвращает Value ? LOCTEXT("true", "true") : LOCTEXT("false", "false")
41 Если (Var.GetType() == FNiagaraTypeDefinition::GetIntDef())
43   Объявляет — int32 Value = Var.GetValue<int32>();
44   Возвращает FText::AsNumber(Value)
46 Если (Var.GetType() == FNiagaraTypeHelper::GetVectorDef())
48   Объявляет — FVector Value = Var.GetValue<FVector>();
49   Возвращает FText::Format(FText::FromString("X = {0}\nY = {1}\nZ = {2}"), FText::AsNumber(Value.X, &NumberFormat), FText::AsNumber(Value.Y, &NumberFormat), FText::AsNumber(Value.Z, &NumberFormat))
51 Если (Var.GetType() == FNiagaraTypeHelper::GetVector2DDef())
53   Объявляет — FVector2D Value = Var.GetValue<FVector2D>();
54   Возвращает FText::Format(FText::FromString("X = {0}\nY = {1}"), FText::AsNumber(Value.X, &NumberFormat), FText::AsNumber(Value.Y, &NumberFormat))
56 Если (Var.GetType() == FNiagaraTypeHelper::GetVector4Def())
58   Объявляет — FVector4 Value = Var.GetValue<FVector4>();
59   Возвращает FText::Format(FText::FromString("X = {0}, Y = {1}\nZ = {2}, W = {3}"), FText::AsNumber(Value.X, &NumberFormat), FText::AsNumber(Value.Y, &NumberFormat), FText::AsNumber(Value.Z, &NumberFormat), FText::AsNumber(Value.W, &NumberFormat))
61 Если (Var.GetType() == FNiagaraTypeHelper::GetQuatDef())
63   Объявляет — FQuat Value = Var.GetValue<FQuat>();
64   Возвращает FText::Format(FText::FromString("X = {0}, Y = {1}\nZ = {2}, W = {3}"), FText::AsNumber(Value.X, &NumberFormat), FText::AsNumber(Value.Y, &NumberFormat), FText::AsNumber(Value.Z, &NumberFormat), FText::AsNumber(Value.W, &NumberFormat))
66 Если (Var.GetType() == FNiagaraTypeDefinition::GetColorDef())
68   Объявляет — FLinearColor Value = Var.GetValue<FLinearColor>();
69   Возвращает FText::Format(FText::FromString("R = {0}, G = {1}\nB = {2}, A = {3}"), FText::AsNumber(Value.R, &NumberFormat), FText::AsNumber(Value.G, &NumberFormat), FText::AsNumber(Value.B, &NumberFormat), FText::AsNumber(Value.A, &NumberFormat))
71 Если (Var.GetType() == FNiagaraTypeDefinition::GetIDDef())
73   Объявляет — FNiagaraID Value = Var.GetValue<FNiagaraID>();
74   Возвращает FText::Format(LOCTEXT("ID_Format", "{0}/{1}"), FText::AsNumber(Value.Index), FText::AsNumber(Value.AcquireTag))
76 Если (Var.GetType().IsEnum())
78   Объявляет — int32 Value = Var.GetValue<int32>();
79   Возвращает Var.GetType().GetEnum()->GetDisplayNameTextByValue(Value)
81 Возвращает LOCTEXT("UnsupportedType", "Unsupported Type")
```

<a id="sym-381745"></a>

## SNiagaraDataChannelCacheView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 88 · function

```
SNiagaraDataChannelCacheView::SLATE_BEGIN_ARGS(SNiagaraDataChannelCacheView)
```

AST · строки 88–89

```
89 Пустое тело функции.
```

<a id="sym-381746"></a>

## SNiagaraDataChannelCacheView::~SNiagaraDataChannelCacheView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 92 · prototype

```
SLATE_END_ARGS () SNiagaraDataChannelCacheView::~SNiagaraDataChannelCacheView()
```

Реализация для этой записи пока не установлена.

<a id="sym-381747"></a>

## SNiagaraDataChannelCacheView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 94 · prototype

```
void SNiagaraDataChannelCacheView::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraSimCacheViewModel> InViewModel,const UNDIDataChannelWriteSimCacheData * InData)
```

[Разбор связанной реализации](symbols-0382.md#sym-381755)

<a id="sym-381748"></a>

## SNiagaraDataChannelCacheView::MakeRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 96 · prototype

```
TSharedRef<ITableRow> SNiagaraDataChannelCacheView::MakeRowWidget(const TSharedPtr<int32> RowIndexPtr,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381757)

<a id="sym-381749"></a>

## SNiagaraDataChannelCacheView::GetFrame

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 98 · function

```
const FNDIDataChannelWriteSimCacheFrame & SNiagaraDataChannelCacheView::GetFrame() const
```

Границы Ctags · строки 98–101

```
100 Возвращает DataChannelVisualizer::GetFrame(SimCacheViewModel, DataChannelData.Get())
```

<a id="sym-381750"></a>

## SNiagaraDataChannelCacheView::UpdateRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 104 · prototype

```
void SNiagaraDataChannelCacheView::UpdateRows(bool Refresh=true)
```

[Разбор связанной реализации](symbols-0382.md#sym-381758)

<a id="sym-381751"></a>

## SDataChannelVisualizerRowWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 118 · function

```
SDataChannelVisualizerRowWidget::SLATE_BEGIN_ARGS(SDataChannelVisualizerRowWidget)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-381752"></a>

## SDataChannelVisualizerRowWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 119 · prototype

```
SDataChannelVisualizerRowWidget::SLATE_ARGUMENT(TSharedPtr<int32>,RowIndexPtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-381753"></a>

## SDataChannelVisualizerRowWidget::GenerateWidgetForColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 125 · prototype

```
TSharedRef<SWidget> SDataChannelVisualizerRowWidget::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0382.md#sym-381760)

<a id="sym-381754"></a>

## SNiagaraDataChannelCacheView::~SNiagaraDataChannelCacheView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 133 · function

```
SNiagaraDataChannelCacheView::~SNiagaraDataChannelCacheView()
```

AST · строки 133–136

```
135 Вызывает SimCacheViewModel->OnViewDataChanged().RemoveAll(this)
```

<a id="sym-381755"></a>

## SNiagaraDataChannelCacheView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 138 · function

```
void SNiagaraDataChannelCacheView::Construct(const FArguments &,TSharedPtr<FNiagaraSimCacheViewModel> InViewModel,const UNDIDataChannelWriteSimCacheData * InData)
```

AST · строки 138–216

```
140 Записывает в SimCacheViewModel значение InViewModel
141 Вызывает DataChannelData.Reset(InData)
143 Записывает в HeaderRowWidget значение SNew(SHeaderRow)
146 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(FName("_ElementIndex")) .DefaultLabel(LOCTEXT("ElementName", "Element Index")) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Fill) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .ManualWidth(100) .SortMode(EColumnSortMode::None) )
158 Цикл — for (int i = 0; i < GetFrame().VariableData.Num(); i++)
160   Объявляет — const FNDIDataChannelWriteSimCacheFrameBuffer& Buffer = GetFrame().VariableData[i];
161   Вызывает NameToIndexMapping.Add(Buffer.SourceVar.GetName(), i)
162   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(Buffer.SourceVar.GetName()) .DefaultLabel(FText::FromName(Buffer.SourceVar.GetName())) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Fill) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .FillWidth(1) .ManualWidth(150) .SortMode(EColumnSortMode::None) )
175 Вызывает SAssignNew(ListViewWidget, SListView<TSharedPtr<int32>>) .ListItemsSource(&RowItems) .OnGenerateRow(this, &SNiagaraDataChannelCacheView::MakeRowWidget) .Visibility(EVisibility::Visible) .SelectionMode(ESelectionMode::Single) .ConsumeMouseWheel(EConsumeMouseWheel::Never) .ScrollbarVisibility(EVisibility::Collapsed) .HeaderRow(HeaderRowWidget)
184 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Margin(10) .Text_Lambda([this]() { const FNDIDataChannelWriteSimCacheFrame& FrameData = GetFrame(); if (FrameData.NumElements == 0) { return LOCTEXT("NoData", "This frame contains no data channel writes."); } return FText::Format(LOCTEXT("WriteSummary", "This frame writes {0} elements to the data channel {4}.\n[{1}] Visible to Blueprint\n[{2}] Visible to CPU systems\n[{3}] Visible to GPU systems"), FText::AsNumber(FrameData.NumElements), FText::FromString(FrameData.bVisibleToGame ? TEXT("X") : TEXT("  ")), FText::FromString(FrameData.bVisibleToCPUSims ? TEXT("X") : TEXT("  ")), FText::FromString(FrameData.bVisibleToGPUSims ? TEXT("X") : TEXT("  ")), FText::FromString(DataChannelData->DataChannelReference.GetAssetPathString())); }) ] + SVerticalBox::Slot() .AutoHeight() [ ListViewWidget.ToSharedRef() ] ]
214 Вызывает UpdateRows()
215 Вызывает SimCacheViewModel->OnViewDataChanged().AddSP(this, &SNiagaraDataChannelCacheView::UpdateRows)
```

<a id="sym-381756"></a>

## SNiagaraDataChannelCacheView::Construct::__anon5bdb94070102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 193 · function

```
SNiagaraDataChannelCacheView::Construct::__anon5bdb94070102()
```

Лямбда AST · строки 193–205

```
192 Захват лямбды — [this]
194 Объявляет — const FNDIDataChannelWriteSimCacheFrame& FrameData = GetFrame();
195 Если (FrameData.NumElements == 0)
197   Возвращает LOCTEXT("NoData", "This frame contains no data channel writes.")
199 Возвращает FText::Format(LOCTEXT("WriteSummary", "This frame writes {0} elements to the data channel {4}.\n[{1}] Visible to Blueprint\n[{2}] Visible to CPU systems\n[{3}] Visible to GPU systems"), FText::AsNumber(FrameData.NumElements), FText::FromString(FrameData.bVisibleToGame ? TEXT("X") : TEXT("  ")), FText::FromString(FrameData.bVisibleToCPUSims ? TEXT("X") : TEXT("  ")), FText::FromString(FrameData.bVisibleToGPUSims ? TEXT("X") : TEXT("  ")), FText::FromString(DataChannelData->DataChannelReference.GetAssetPathString()))
```

<a id="sym-381757"></a>

## SNiagaraDataChannelCacheView::MakeRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 218 · function

```
TSharedRef<ITableRow> SNiagaraDataChannelCacheView::MakeRowWidget(const TSharedPtr<int32> RowIndexPtr,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 218–225

```
220 Возвращает SNew(SDataChannelVisualizerRowWidget, OwnerTable, NameToIndexMapping) .RowIndexPtr(RowIndexPtr) .SimCacheViewModel(SimCacheViewModel) .Data(DataChannelData.Get())
```

<a id="sym-381758"></a>

## SNiagaraDataChannelCacheView::UpdateRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 227 · function

```
void SNiagaraDataChannelCacheView::UpdateRows(bool)
```

AST · строки 227–236

```
229 Объявляет — const FNDIDataChannelWriteSimCacheFrame& FrameData = GetFrame();
230 Вызывает RowItems.Reset(FrameData.NumElements)
231 Цикл — for (int32 i = 0; i < FrameData.NumElements; ++i)
233   Вызывает RowItems.Emplace(MakeShared<int32>(i))
235 Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-381759"></a>

## SDataChannelVisualizerRowWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 238 · function

```
void SDataChannelVisualizerRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TMap<FName,int32> & NameMapping)
```

AST · строки 238–250

```
240 Записывает в RowIndexPtr значение InArgs._RowIndexPtr
241 Записывает в SimCacheViewModel значение InArgs._SimCacheViewModel
242 Вызывает DataChannelData.Reset(InArgs._Data)
243 Записывает в NameToIndexMapping значение NameMapping
245 Вызывает SMultiColumnTableRow::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow"), InOwnerTableView )
```

<a id="sym-381760"></a>

## SDataChannelVisualizerRowWidget::GenerateWidgetForColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 252 · function

```
TSharedRef<SWidget> SDataChannelVisualizerRowWidget::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 252–301

```
254 Если (!SimCacheViewModel.Get()->IsCacheValid())
256   Возвращает SNullWidget::NullWidget
259 Объявляет — const int32 InstanceIndex = *RowIndexPtr;
260 Если (InColumnName == FName("_ElementIndex"))
262   Возвращает SNew(STextBlock) .Text(FText::AsNumber(InstanceIndex))
266 Объявляет — int32 Index = NameToIndexMapping.FindChecked(InColumnName);
267 Объявляет — const FNDIDataChannelWriteSimCacheFrameBuffer& Buffer = DataChannelVisualizer::GetFrame(SimCacheViewModel, DataChannelData.Get()).VariableData[Index];
268 Объявляет — FNiagaraVariable DataVar = Buffer.SourceVar;
269 Если (DataVar.GetType() == FNiagaraTypeDefinition::GetPositionDef())
271   Вызывает DataVar.SetType(FNiagaraTypeHelper::GetVectorDef())
273 Иначе
275   Вызывает DataVar.SetType(FNiagaraTypeHelper::GetLWCType(DataVar.GetType()))
277 Вызывает DataVar.SetData(Buffer.Data.GetData() + (Buffer.Size * InstanceIndex))
279 Объявляет — FText DisplayText = DataChannelVisualizer::ChannelVariableToString(DataVar);
280 Если (DataVar.GetType() == FNiagaraTypeDefinition::GetColorDef())
282   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(10, 0)) .AutoWidth() [ SNew(SColorBlock) .Color(DataVar.GetValue<FLinearColor>()) .ShowBackgroundForAlpha(true) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Margin(FMargin(0, 0, 15, 0)) .Text(DisplayText) ]
298 Возвращает SNew(STextBlock) .Margin(FMargin(15, 0)) .Text(DisplayText)
```

<a id="sym-381761"></a>

## FNiagaraDataChannelSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.cpp, строка 303 · function

```
TSharedPtr<SWidget> FNiagaraDataChannelSimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

AST · строки 303–310

```
305 Если (const UNDIDataChannelWriteSimCacheData* DataChannelData = Cast<const UNDIDataChannelWriteSimCacheData>(CachedData))
307   Возвращает SNew(SNiagaraDataChannelCacheView, ViewModel, DataChannelData)
309 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-381762"></a>

## FNiagaraDataChannelSimCacheVisualizer::~FNiagaraDataChannelSimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.h, строка 13 · prototype

```
FNiagaraDataChannelSimCacheVisualizer::~FNiagaraDataChannelSimCacheVisualizer()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-381763"></a>

## FNiagaraDataChannelSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/FNiagaraDataChannelSimCacheVisualizer.h, строка 15 · prototype

```
TSharedPtr<SWidget> FNiagaraDataChannelSimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381761)

<a id="sym-381764"></a>

## NDIArraySimCacheVisualizer::SVisualizerRowWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 27 · function

```
NDIArraySimCacheVisualizer::SVisualizerRowWidget::SLATE_BEGIN_ARGS(SVisualizerRowWidget)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-381765"></a>

## NDIArraySimCacheVisualizer::SVisualizerRowWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 28 · function

```
NDIArraySimCacheVisualizer::SVisualizerRowWidget::SLATE_ARGUMENT(TSharedPtr<FNiagaraSimCacheViewModel>,ViewModel)
```

Границы Ctags · строки 28–46

```
36 Записывает в ViewModel значение InArgs._ViewModel
37 Вызывает CacheData.Reset(InArgs._CacheData)
38 Записывает в RowIndexPtr значение InArgs._RowIndexPtr
39 Записывает в DataInterface значение InArgs._DataInterface
41 Вызывает SMultiColumnTableRow::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow"), InOwnerTableView )
```

<a id="sym-381766"></a>

## NDIArraySimCacheVisualizer::SVisualizerRowWidget::GenerateWidgetForColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 48 · function

```
TSharedRef<SWidget> NDIArraySimCacheVisualizer::SVisualizerRowWidget::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 48–81

```
50 Если (InColumnName == NAME_Index)
52   Возвращает SNew(STextBlock) .Text(FText::Format(LOCTEXT("IndexFormat", "{0}"), FText::AsNumber(*RowIndexPtr)))
56 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
57 Объявляет — const int32 ElementIndex = *RowIndexPtr;
60 Если (InColumnName == NAME_CpuValue)
62   Если (CacheData->CpuFrameData.IsValidIndex(FrameIndex))
64     Объявляет — FString Value = DataInterface->SimCacheVisualizerRead(CacheData.Get(), CacheData->CpuFrameData[FrameIndex], ElementIndex);
65     Возвращает SNew(STextBlock) .Text(FText::FromString(Value))
70 Если (InColumnName == NAME_GpuValue)
72   Если (CacheData->GpuFrameData.IsValidIndex(FrameIndex))
74     Объявляет — FString Value = DataInterface->SimCacheVisualizerRead(CacheData.Get(), CacheData->GpuFrameData[FrameIndex], ElementIndex);
75     Возвращает SNew(STextBlock) .Text(FText::FromString(Value))
80 Возвращает SNullWidget::NullWidget
```

<a id="sym-381767"></a>

## NDIArraySimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 92 · function

```
NDIArraySimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS(SSimCacheView)
```

AST · строки 92–93

```
93 Пустое тело функции.
```

<a id="sym-381768"></a>

## NDIArraySimCacheVisualizer::SSimCacheView::~SSimCacheView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 96 · function

```
SLATE_END_ARGS () NDIArraySimCacheVisualizer::SSimCacheView::~SSimCacheView()
```

AST · строки 96–99

```
98 Вызывает ViewModel->OnViewDataChanged().RemoveAll(this)
```

<a id="sym-381769"></a>

## NDIArraySimCacheVisualizer::SSimCacheView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 101 · function

```
void NDIArraySimCacheVisualizer::SSimCacheView::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraSimCacheViewModel> InViewModel,const UNDIArraySimCacheData * InCacheData,UNiagaraDataInterfaceArray * InDataInterface)
```

AST · строки 101–153

```
103 Записывает в ViewModel значение InViewModel
104 Вызывает CacheData.Reset(InCacheData)
105 Записывает в DataInterface значение InDataInterface
107 Вызывает ViewModel->OnViewDataChanged().AddSP(this, &SSimCacheView::UpdateRows)
109 Записывает в HeaderRowWidget значение SNew(SHeaderRow)
110 Вызывает UpdateColumns()
112 Вызывает SAssignNew(ListViewWidget, SListView<TSharedPtr<int32>>) .ListItemsSource(&RowItems) .OnGenerateRow(this, &SSimCacheView::MakeRowWidget) .Visibility(EVisibility::Visible) .SelectionMode(ESelectionMode::Single) .ConsumeMouseWheel(EConsumeMouseWheel::Never) .ScrollbarVisibility(EVisibility::Collapsed) .HeaderRow(HeaderRowWidget)
121 Операция — ChildSlot [ SNew(SVerticalBox) // Display Array Information + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &SSimCacheView::GetCpuArrayInformation) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &SSimCacheView::GetGpuArrayInformation) ] ] // Buffer Data View + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 0.0f, 0.0f) [ ListViewWidget.ToSharedRef() ] ]
```

<a id="sym-381770"></a>

## NDIArraySimCacheVisualizer::SSimCacheView::MakeRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 155 · function

```
TSharedRef<ITableRow> NDIArraySimCacheVisualizer::SSimCacheView::MakeRowWidget(const TSharedPtr<int32> RowIndexPtr,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 155–164

```
157 Возвращает SNew(SVisualizerRowWidget, OwnerTable) .ViewModel(ViewModel) .CacheData(CacheData.Get()) .RowIndexPtr(RowIndexPtr) .DataInterface(DataInterface)
```

<a id="sym-381771"></a>

## NDIArraySimCacheVisualizer::SSimCacheView::UpdateColumns

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 166 · function

```
void NDIArraySimCacheVisualizer::SSimCacheView::UpdateColumns(bool bRefresh=true)
```

AST · строки 166–206

```
168 Вызывает HeaderRowWidget->ClearColumns()
169 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(NAME_Index) .DefaultLabel(LOCTEXT("Index", "Index")) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Fill) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .ManualWidth(100) .SortMode(EColumnSortMode::None) )
180 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(NAME_CpuValue) .DefaultLabel(LOCTEXT("Cpu Value", "Cpu Value")) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Fill) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .ManualWidth(100) .SortMode(EColumnSortMode::None) )
191 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(NAME_GpuValue) .DefaultLabel(LOCTEXT("Gpu Value", "Gpu Value")) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Fill) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .ManualWidth(100) .SortMode(EColumnSortMode::None) )
202 Если (ListViewWidget && bRefresh)
204   Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-381772"></a>

## NDIArraySimCacheVisualizer::SSimCacheView::UpdateRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 208 · function

```
void NDIArraySimCacheVisualizer::SSimCacheView::UpdateRows(bool bRefresh=true)
```

AST · строки 208–232

```
210 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
212 Объявляет — int NumElements = 0;
213 Если (CacheData->CpuFrameData.IsValidIndex(FrameIndex))
215   Записывает в NumElements значение FMath::Max(NumElements, CacheData->CpuFrameData[FrameIndex].NumElements)
217 Если (CacheData->GpuFrameData.IsValidIndex(FrameIndex))
219   Записывает в NumElements значение FMath::Max(NumElements, CacheData->GpuFrameData[FrameIndex].NumElements)
222 Вызывает RowItems.Reset(NumElements)
223 Цикл — for ( int32 i=0; i < NumElements; ++i )
225   Вызывает RowItems.Emplace(MakeShared<int32>(i))
228 Если (ListViewWidget && bRefresh)
230   Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-381773"></a>

## NDIArraySimCacheVisualizer::SSimCacheView::GetCpuArrayInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 235 · function

```
FText NDIArraySimCacheVisualizer::SSimCacheView::GetCpuArrayInformation() const
```

AST · строки 235–246

```
237 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
238 Объявляет — int NumElements = 0;
240 Если (CacheData->CpuFrameData.IsValidIndex(FrameIndex))
242   Записывает в NumElements значение CacheData->CpuFrameData[FrameIndex].NumElements
245 Возвращает FText::Format(LOCTEXT("CpuArrayInfoFormat", "CPU Array Num Elements = {0}"), NumElements)
```

<a id="sym-381774"></a>

## NDIArraySimCacheVisualizer::SSimCacheView::GetGpuArrayInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 248 · function

```
FText NDIArraySimCacheVisualizer::SSimCacheView::GetGpuArrayInformation() const
```

AST · строки 248–259

```
250 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
251 Объявляет — int NumElements = 0;
253 Если (CacheData->GpuFrameData.IsValidIndex(FrameIndex))
255   Записывает в NumElements значение CacheData->GpuFrameData[FrameIndex].NumElements
258 Возвращает FText::Format(LOCTEXT("GpuArrayInfoFormat", "GPU Array Num Elements = {0}"), NumElements)
```

<a id="sym-381775"></a>

## FNiagaraArraySimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.cpp, строка 275 · function

```
TSharedPtr<SWidget> FNiagaraArraySimCacheVisualizer::CreateWidgetFor(const UObject * InCachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

AST · строки 275–286

```
277 Объявляет — using namespace NDIArraySimCacheVisualizer;
279 Если (const UNDIArraySimCacheData* CachedData = Cast<const UNDIArraySimCacheData>(InCachedData))
281   Вызывает check(ArrayDIClass)
282   Объявляет — UNiagaraDataInterfaceArray* DataInterface = CastChecked<UNiagaraDataInterfaceArray>(ArrayDIClass->GetDefaultObject());
283   Возвращает SNew(SSimCacheView, ViewModel, CachedData, DataInterface)
285 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-381776"></a>

## FNiagaraArraySimCacheVisualizer::FNiagaraArraySimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.h, строка 16 · function

```
FNiagaraArraySimCacheVisualizer::FNiagaraArraySimCacheVisualizer(UClass * InArrayDIClass)
```

AST · строки 16–19

```
17 Инициализирует — : ArrayDIClass(InArrayDIClass)
18 Пустое тело функции.
```

<a id="sym-381777"></a>

## FNiagaraArraySimCacheVisualizer::~FNiagaraArraySimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.h, строка 20 · prototype

```
FNiagaraArraySimCacheVisualizer::~FNiagaraArraySimCacheVisualizer()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-381778"></a>

## FNiagaraArraySimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraArraySimCacheVisualizer.h, строка 22 · prototype

```
TSharedPtr<SWidget> FNiagaraArraySimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381775)

<a id="sym-381779"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::FMeshReadHelper

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 44 · function

```
NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::FMeshReadHelper(const FNDIDynamicMeshSimCacheFrame * CacheFrame)
```

AST · строки 44–68

```
46 Записывает в NumVertices значение CacheFrame->NumVertices
47 Записывает в NumTriangles значение CacheFrame->NumTriangles
48 Записывает в NumTexCoords значение CacheFrame->NumTexCoords
50 Записывает в Indicies значение MakeArrayView((const uint32*)CacheFrame->IndexData.GetData(), CacheFrame->IndexData.Num() / sizeof(uint32))
52 Если (CacheFrame->PositionOffset != INDEX_NONE)
54   Записывает в Positions значение MakeArrayView((const FVector3f*)(CacheFrame->VertexData.GetData() + CacheFrame->PositionOffset), NumVertices)
56 Если (CacheFrame->TangentBasisOffset != INDEX_NONE)
58   Записывает в TangentBasis значение MakeArrayView((const FUintVector2*)(CacheFrame->VertexData.GetData() + CacheFrame->TangentBasisOffset), NumVertices)
60 Если (CacheFrame->TexCoordOffset != INDEX_NONE)
62   Записывает в TexCoords значение MakeArrayView((const FVector2f*)(CacheFrame->VertexData.GetData() + CacheFrame->TexCoordOffset), NumVertices * NumTexCoords)
64 Если (CacheFrame->ColorOffset != INDEX_NONE)
66   Записывает в Colors значение MakeArrayView((const FColor*)(CacheFrame->VertexData.GetData() + CacheFrame->ColorOffset), NumVertices)
```

<a id="sym-381780"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetNumVertices

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 70 · function

```
uint32 NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetNumVertices() const
```

AST · строки 70–70

```
70 Возвращает NumVertices
```

<a id="sym-381781"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetNumTriangles

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 71 · function

```
uint32 NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetNumTriangles() const
```

AST · строки 71–71

```
71 Возвращает NumTriangles
```

<a id="sym-381782"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetNumTexCoords

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 72 · function

```
uint32 NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetNumTexCoords() const
```

AST · строки 72–72

```
72 Возвращает NumTexCoords
```

<a id="sym-381783"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetTriangleIndices

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 74 · function

```
FUintVector3 NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetTriangleIndices(uint32 Triangle) const
```

Возвращает результат FUintVector3 с аргументами Indicies[Triangle * 3 + 0], Indicies[Triangle * 3 + 1], Indicies[Triangle * 3 + 2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает FUintVector3(Indicies[Triangle * 3 + 0], Indicies[Triangle * 3 + 1], Indicies[Triangle * 3 + 2])
```

<a id="sym-381784"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetVertexPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 76 · function

```
FVector3f NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetVertexPosition(uint32 VertexIndex) const
```

Возвращает результат индексирования Positions значением VertexIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Positions.

AST · строки 76–76

```
76 Возвращает Positions[VertexIndex]
```

<a id="sym-381785"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GeVertexTangents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 77 · function

```
FTangentBasis NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GeVertexTangents(uint32 VertexIndex) const
```

AST · строки 77–93

```
79 Объявляет — const uint32 PackedTangentX = TangentBasis[VertexIndex].X;
80 Объявляет — const uint32 PackedTangentZ = TangentBasis[VertexIndex].Y;
82 Объявляет — FTangentBasis Tangents;
83 Записывает в Tangents.XAxis значение FVector3f(float((PackedTangentX >> 0) & 0xff), float((PackedTangentX >> 8) & 0xff), float((PackedTangentX >> 16) & 0xff))
84 Записывает в Tangents.ZAxis значение FVector3f(float((PackedTangentZ >> 0) & 0xff), float((PackedTangentZ >> 8) & 0xff), float((PackedTangentZ >> 16) & 0xff))
85 Записывает в Tangents.XAxis значение (Tangents.XAxis / 127.5f) - 1.0f
86 Записывает в Tangents.ZAxis значение (Tangents.ZAxis / 127.5f) - 1.0f
88 Объявляет — const float TangentSign = (float((PackedTangentZ >> 24) & 0xff) / 127.5f) - 1.0f;
90 Записывает в Tangents.YAxis значение FVector3f::CrossProduct(Tangents.ZAxis, Tangents.XAxis) * TangentSign
91 Записывает в Tangents.XAxis значение FVector3f::CrossProduct(Tangents.YAxis, Tangents.ZAxis) * TangentSign
92 Возвращает Tangents
```

<a id="sym-381786"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetVertexTexCoord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 94 · function

```
FVector2f NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetVertexTexCoord(uint32 VertexIndex,uint32 Layer) const
```

AST · строки 94–94

```
94 Возвращает TexCoords[(VertexIndex * NumTexCoords) + Layer]
```

<a id="sym-381787"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetVertexColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 95 · function

```
FColor NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::GetVertexColor(uint32 VertexIndex) const
```

Возвращает результат индексирования Colors значением VertexIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Colors.

AST · строки 95–95

```
95 Возвращает Colors[VertexIndex]
```

<a id="sym-381788"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::HasVertexPositions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 97 · function

```
bool NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::HasVertexPositions() const
```

AST · строки 97–97

```
97 Возвращает Positions.Num() > 0
```

<a id="sym-381789"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::HasVertexTangentBasis

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 98 · function

```
bool NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::HasVertexTangentBasis() const
```

AST · строки 98–98

```
98 Возвращает TangentBasis.Num() > 0
```

<a id="sym-381790"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::HasVertexTexCoords

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 99 · function

```
bool NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::HasVertexTexCoords() const
```

AST · строки 99–99

```
99 Возвращает TexCoords.Num() > 0
```

<a id="sym-381791"></a>

## NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::HasVertexColors

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 100 · function

```
bool NDIDynamicMeshSimCacheVisualizer::FMeshReadHelper::HasVertexColors() const
```

AST · строки 100–100

```
100 Возвращает Colors.Num() > 0
```

<a id="sym-381792"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 119 · function

```
NDIDynamicMeshSimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS(SSimCacheView)
```

AST · строки 119–120

```
120 Пустое тело функции.
```

<a id="sym-381793"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::~SSimCacheView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 123 · function

```
SLATE_END_ARGS () NDIDynamicMeshSimCacheVisualizer::SSimCacheView::~SSimCacheView()
```

AST · строки 123–126

```
125 Вызывает ViewModel->OnViewDataChanged().RemoveAll(this)
```

<a id="sym-381794"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 128 · function

```
void NDIDynamicMeshSimCacheVisualizer::SSimCacheView::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraSimCacheViewModel> InViewModel,const UNiagaraDataInterfaceDynamicMeshSimCacheData * InCacheData)
```

AST · строки 128–179

```
130 Записывает в ViewModel значение InViewModel
131 Вызывает CacheData.Reset(InCacheData)
133 Вызывает ViewModel->OnViewDataChanged().AddSP(this, &SSimCacheView::RefreshContents)
136 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
138 Объявляет — FDetailsViewArgs DetailsViewArgs;
139 Записывает в DetailsViewArgs.bHideSelectionTip значение true
140 Записывает в DetailsViewArgs.bAllowSearch значение false
142 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
143 Записывает в StructureViewArgs.bShowObjects значение true
144 Записывает в StructureViewArgs.bShowAssets значение true
145 Записывает в StructureViewArgs.bShowClasses значение true
146 Записывает в StructureViewArgs.bShowInterfaces значение true
148 Записывает в StructureDetailsView значение PropertyModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr)
149 Вызывает StructureDetailsView->GetDetailsView()->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateLambda([](const FPropertyAndParent&) { return true; }))
152 Вызывает RefreshContents()
154 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MakeToolbar() ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0) [ SNew(STextBlock) .Text(this, &SSimCacheView::GetMeshOverviewText) ] + SVerticalBox::Slot() .AutoHeight() [ StructureDetailsView->GetWidget().ToSharedRef() ] ] ]
```

<a id="sym-381795"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::Construct::__anon697090800102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 149 · function

```
NDIDynamicMeshSimCacheVisualizer::SSimCacheView::Construct::__anon697090800102(const FPropertyAndParent&)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — []
149 Возвращает true
```

<a id="sym-381796"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::GetCurrentMeshFrame

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 181 · function

```
const FNDIDynamicMeshSimCacheFrame * NDIDynamicMeshSimCacheVisualizer::SSimCacheView::GetCurrentMeshFrame() const
```

AST · строки 181–184

```
183 Возвращает CacheData->GetFrameData(ViewModel->GetFrameIndex(), CurrentSimTarget)
```

<a id="sym-381797"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::HasValidMeshData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 186 · function

```
bool NDIDynamicMeshSimCacheVisualizer::SSimCacheView::HasValidMeshData() const
```

AST · строки 186–189

```
188 Возвращает ViewingMeshFrameValid
```

<a id="sym-381798"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::RefreshContents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 191 · function

```
void NDIDynamicMeshSimCacheVisualizer::SSimCacheView::RefreshContents(bool bForceRefesh=true)
```

AST · строки 191–208

```
193 Если (const FNDIDynamicMeshSimCacheFrame* CacheFrame = GetCurrentMeshFrame())
195   Записывает в ViewingMeshFrameValid значение true
196   Записывает в ViewingMeshFrame значение *CacheFrame
197   Вызывает ViewingMeshFrame.IndexData.Empty()
198   Вызывает ViewingMeshFrame.VertexData.Empty()
200   Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FNDIDynamicMeshSimCacheFrame::StaticStruct(), reinterpret_cast<uint8*>(&ViewingMeshFrame));
201   Вызывает StructureDetailsView->SetStructureData(StructOnScope)
203 Иначе
205   Записывает в ViewingMeshFrameValid значение false
206   Вызывает StructureDetailsView->SetStructureData(nullptr)
```

<a id="sym-381799"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::GetMeshOverviewText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 210 · function

```
FText NDIDynamicMeshSimCacheVisualizer::SSimCacheView::GetMeshOverviewText() const
```

AST · строки 210–222

```
212 Если (const FNDIDynamicMeshSimCacheFrame* CacheFrame = GetCurrentMeshFrame())
214   Возвращает FText::Format( LOCTEXT("MeshDataOverviewFmt", "Mesh has {0} Vertices, {1} Triangles and is approximately {2}kb."), FText::AsNumber(CacheFrame->NumVertices), FText::AsNumber(CacheFrame->NumTriangles), FText::AsNumber(FMath::DivideAndRoundUp(CacheFrame->VertexData.Num() + CacheFrame->IndexData.Num(), 1024)) )
221 Возвращает LOCTEXT("NoMeshData", "No mesh data is stored for this simulation type on this frame.")
```

<a id="sym-381800"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::MakeToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 224 · function

```
TSharedRef<SWidget> NDIDynamicMeshSimCacheVisualizer::SSimCacheView::MakeToolbar()
```

AST · строки 224–287

```
226 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(MakeShareable(new FUICommandList), FMultiBoxCustomization::None);
228 Вызывает ToolbarBuilder.BeginSection("SimMode")
230 Объявляет — UEnum* SimTargetEnum = StaticEnum<ENiagaraSimTarget>();
231 Перебор — for (ENiagaraSimTarget SimTarget : {ENiagaraSimTarget::CPUSim, ENiagaraSimTarget::GPUComputeSim})
233   Объявляет — const FName IconName(SimTarget == ENiagaraSimTarget::CPUSim ? "NiagaraEditor.Stack.CPUIcon" : "NiagaraEditor.Stack.GPUIcon");
235   Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this, SimTarget]() { CurrentSimTarget = SimTarget; RefreshContents(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, SimTarget]() { return CurrentSimTarget == SimTarget; }) ), NAME_None, SimTargetEnum->GetDisplayNameTextByValue(int(SimTarget)), SimTargetEnum->GetToolTipTextByIndex(SimTargetEnum->GetIndexByValue(int(SimTarget))), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), IconName), EUserInterfaceActionType::ToggleButton )
249 Вызывает ToolbarBuilder.EndSection()
251 Вызывает ToolbarBuilder.BeginSection("Utils")
253 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SSimCacheView::CopyTrianglesToClipboard), FCanExecuteAction::CreateSP(this, &SSimCacheView::HasValidMeshData) ), NAME_None, LOCTEXT("TrianglesToClipboard", "Triangles to Clipboard"), LOCTEXT("TrianglesToClipboardTooltip", "Copies the mesh triangles indicies into the clipboard in CSV format"), FSlateIcon() )
263 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SSimCacheView::CopyVerticesToClipboard), FCanExecuteAction::CreateSP(this, &SSimCacheView::HasValidMeshData) ), NAME_None, LOCTEXT("VerticesToClipboard", "Vertices to Clipboard"), LOCTEXT("VerticesToClipboardTooltip", "Copies the mesh vertices into the clipboard in CSV format"), FSlateIcon() )
273 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SSimCacheView::ExportAsStaticMesh), FCanExecuteAction::CreateSP(this, &SSimCacheView::HasValidMeshData) ), NAME_None, LOCTEXT("CreateStaticMesh", "Create Static Mesh"), LOCTEXT("CreateStaticMeshTooltip", "Creates a Static Mesh asset from the current mesh data"), FSlateIcon() )
284 Вызывает ToolbarBuilder.EndSection()
286 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-381801"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::MakeToolbar::__anon697090800202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 237 · function

```
NDIDynamicMeshSimCacheVisualizer::SSimCacheView::MakeToolbar::__anon697090800202()
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [this, SimTarget]
237 Записывает в CurrentSimTarget значение SimTarget
237 Вызывает RefreshContents()
```

<a id="sym-381802"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::MakeToolbar::__anon697090800302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 239 · function

```
NDIDynamicMeshSimCacheVisualizer::SSimCacheView::MakeToolbar::__anon697090800302()
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [this, SimTarget]
239 Возвращает CurrentSimTarget == SimTarget
```

<a id="sym-381803"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::CopyTrianglesToClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 289 · function

```
void NDIDynamicMeshSimCacheVisualizer::SSimCacheView::CopyTrianglesToClipboard()
```

AST · строки 289–307

```
291 Объявляет — FString ClipboardString;
292 Вызывает ClipboardString.Append(TEXT("Section,Triangle,Index0,Index1,Index2\n"))
293 Если (const FNDIDynamicMeshSimCacheFrame* CacheFrame = GetCurrentMeshFrame())
295   Объявляет — TConstArrayView<uint32> Indices = MakeArrayView((uint32*)CacheFrame->IndexData.GetData(), CacheFrame->IndexData.Num() / sizeof(uint32));
296   Цикл — for (int32 iSection = 0; iSection < CacheFrame->Sections.Num(); ++iSection)
298     Объявляет — const FNDIDynamicMeshSimCacheSection& Section = CacheFrame->Sections[iSection];
299     Цикл — for (uint32 iTriangle=0; iTriangle < Section.AllocatedTriangles; ++iTriangle)
301       Объявляет — const uint32 IndexOffset = (Section.TriangleOffset + iTriangle) * 3;
302       Вызывает ClipboardString.Appendf(TEXT("%u,%u,%u,%u,%u\n"), iSection, iTriangle, Indices[IndexOffset + 0], Indices[IndexOffset + 1], Indices[IndexOffset + 2])
306 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
```

<a id="sym-381804"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::CopyVerticesToClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 309 · function

```
void NDIDynamicMeshSimCacheVisualizer::SSimCacheView::CopyVerticesToClipboard()
```

AST · строки 309–402

```
311 Объявляет — const FNDIDynamicMeshSimCacheFrame* CacheFrame = GetCurrentMeshFrame();
312 Если (CacheFrame == nullptr)
314   Завершает вызов без значения
317 Объявляет — const FMeshReadHelper MeshReadHelper(CacheFrame);
320 Объявляет — TBitArray<TInlineAllocator<1>> VertexUsed;
322 Вызывает VertexUsed.Add(false, CacheFrame->NumVertices)
324 Цикл — for (int32 iSection = 0; iSection < CacheFrame->Sections.Num(); ++iSection)
326   Объявляет — const FNDIDynamicMeshSimCacheSection& Section = CacheFrame->Sections[iSection];
327   Цикл — for (uint32 iTriangle = 0; iTriangle < Section.AllocatedTriangles; ++iTriangle)
329     Объявляет — const FUintVector3 Indices = MeshReadHelper.GetTriangleIndices(Section.TriangleOffset + iTriangle);
330     Записывает в VertexUsed[Indices.X] значение true
331     Записывает в VertexUsed[Indices.Y] значение true
332     Записывает в VertexUsed[Indices.Z] значение true
338 Объявляет — FString ClipboardString;
339 Вызывает ClipboardString.Append(TEXT("Vertex,"))
340 Если (MeshReadHelper.HasVertexPositions())
342   Вызывает ClipboardString.Append(TEXT("Position.X,Position.Y,Position.Z,"))
344 Если (MeshReadHelper.HasVertexTangentBasis())
346   Вызывает ClipboardString.Append(TEXT("TangentX.X,TangentX.Y,TangentX.Z,"))
347   Вызывает ClipboardString.Append(TEXT("TangentY.X,TangentY.Y,TangentY.Z,"))
348   Вызывает ClipboardString.Append(TEXT("TangentZ.X,TangentZ.Y,TangentZ.Z,"))
350 Если (MeshReadHelper.HasVertexTexCoords())
352   Цикл — for (uint32 iTexCoord = 0; iTexCoord < MeshReadHelper.GetNumTexCoords(); ++iTexCoord)
354     Вызывает ClipboardString.Appendf(TEXT("TexCoord[%d].X,TexCoord[%d].Y,"), iTexCoord, iTexCoord)
357 Если (MeshReadHelper.HasVertexColors())
359   Вызывает ClipboardString.Append(TEXT("Color.R,Color.G,Color.B,Color.A,"))
362 Записывает в ClipboardString[ClipboardString.Len() - 1] значение '\n'
365 Цикл — for (uint32 iVertex=0; iVertex < MeshReadHelper.GetNumVertices(); ++iVertex)
367   Если (VertexUsed[iVertex] == false)
369     Переходит к следующей итерации — continue;
372   Вызывает ClipboardString.Appendf(TEXT("%u,"), iVertex)
373   Если (MeshReadHelper.HasVertexPositions())
375     Объявляет — const FVector3f Position = MeshReadHelper.GetVertexPosition(iVertex);
376     Вызывает ClipboardString.Appendf(TEXT("%f,%f,%f,"), Position.X, Position.Y, Position.Z)
378   Если (MeshReadHelper.HasVertexTangentBasis())
380     Объявляет — const FTangentBasis Tangents = MeshReadHelper.GeVertexTangents(iVertex);
381     Вызывает ClipboardString.Appendf(TEXT("%f,%f,%f,"), Tangents.XAxis.X, Tangents.XAxis.Y, Tangents.XAxis.Z)
382     Вызывает ClipboardString.Appendf(TEXT("%f,%f,%f,"), Tangents.YAxis.X, Tangents.YAxis.Y, Tangents.YAxis.Z)
383     Вызывает ClipboardString.Appendf(TEXT("%f,%f,%f,"), Tangents.ZAxis.X, Tangents.ZAxis.Y, Tangents.ZAxis.Z)
385   Если (MeshReadHelper.HasVertexTexCoords())
387     Цикл — for (uint32 iTexCoord = 0; iTexCoord < MeshReadHelper.GetNumTexCoords(); ++iTexCoord)
389       Объявляет — const FVector2f TexCoord = MeshReadHelper.GetVertexTexCoord(iVertex, iTexCoord);
390       Вызывает ClipboardString.Appendf(TEXT("%f,%f,"), TexCoord.X, TexCoord.Y)
393   Если (MeshReadHelper.HasVertexColors())
395     Объявляет — const FColor Color = MeshReadHelper.GetVertexColor(iVertex);
396     Вызывает ClipboardString.Appendf(TEXT("%d,%d,%d,%d,"), Color.R, Color.G, Color.B, Color.A)
398   Записывает в ClipboardString[ClipboardString.Len() - 1] значение '\n'
401 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
```

<a id="sym-381805"></a>

## NDIDynamicMeshSimCacheVisualizer::SSimCacheView::ExportAsStaticMesh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 404 · function

```
void NDIDynamicMeshSimCacheVisualizer::SSimCacheView::ExportAsStaticMesh()
```

AST · строки 404–517

```
406 Объявляет — const FNDIDynamicMeshSimCacheFrame* CacheFrame = GetCurrentMeshFrame();
407 Если (CacheFrame == nullptr)
409   Завершает вызов без значения
412 Объявляет — const FMeshReadHelper MeshReadHelper(CacheFrame);
418 Объявляет — FMeshDescription MeshDescription;
419 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshDescription.GetVertexPositions();
420 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = MeshDescription.VertexInstanceAttributes().RegisterAttribute<FVector3f>(MeshAttribute::VertexInstance::Normal, 1, FVector3f::ZeroVector, EMeshAttributeFlags::Mandatory);
421 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = MeshDescription.VertexInstanceAttributes().RegisterAttribute<FVector3f>(MeshAttribute::VertexInstance::Tangent, 1, FVector3f::ZeroVector, EMeshAttributeFlags::Mandatory);
422 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = MeshDescription.VertexInstanceAttributes().RegisterAttribute<float>(MeshAttribute::VertexInstance::BinormalSign, 1, 1.0f, EMeshAttributeFlags::Mandatory);
423 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = MeshDescription.VertexInstanceAttributes().RegisterAttribute<FVector4f>(MeshAttribute::VertexInstance::Color, 1, FVector4f(1.0f, 1.0f, 1.0f, 1.0f), EMeshAttributeFlags::Lerpable | EMeshAttributeFlags::Mandatory);
424 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = MeshDescription.VertexInstanceAttributes().RegisterAttribute<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate, MeshReadHelper.GetNumTexCoords(), FVector2f::ZeroVector, EMeshAttributeFlags::Lerpable | EMeshAttributeFlags::Mandatory);
426 Вызывает MeshDescription.EdgeAttributes().RegisterAttribute<bool>(MeshAttribute::Edge::IsHard, 1, false, EMeshAttributeFlags::Mandatory)
427 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupSlotNames = MeshDescription.PolygonGroupAttributes().RegisterAttribute<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName, 1, NAME_None, EMeshAttributeFlags::Mandatory);
430 Вызывает MeshDescription.ReserveNewVertices(MeshReadHelper.GetNumVertices())
431 Вызывает MeshDescription.ReserveNewVertexInstances(MeshReadHelper.GetNumTriangles())
432 Вызывает MeshDescription.ReserveNewEdges(MeshReadHelper.GetNumTriangles())
433 Вызывает MeshDescription.ReserveNewPolygons(MeshReadHelper.GetNumTriangles())
434 Вызывает MeshDescription.ReserveNewPolygonGroups(CacheFrame->Sections.Num())
437 Объявляет — TArray<FVertexInstanceID> VertexInstances;
438 Вызывает VertexInstances.Reserve(MeshReadHelper.GetNumVertices())
439 Цикл — for (uint32 iVertex=0; iVertex < MeshReadHelper.GetNumVertices(); ++iVertex)
441   Объявляет — const FVertexID VertexID = MeshDescription.CreateVertex();
442   Вызывает check(VertexID.GetValue() == iVertex)
443   Записывает в VertexPositions[VertexID] значение MeshReadHelper.HasVertexPositions() ? MeshReadHelper.GetVertexPosition(iVertex) : FVector3f::ZeroVector
445   Объявляет — FVertexInstanceID VertexInstanceID = MeshDescription.CreateVertexInstance(VertexID);
446   Вызывает VertexInstances.Add(VertexInstanceID)
448   Объявляет — const FTangentBasis TangentBasis = MeshReadHelper.HasVertexTangentBasis() ? MeshReadHelper.GeVertexTangents(iVertex) : FTangentBasis();
449   Объявляет — const float TangentSign = FVector3f::DotProduct(FVector3f::CrossProduct(TangentBasis.XAxis, TangentBasis.ZAxis), TangentBasis.YAxis) < 0.0f ? -1.0f : 1.0f;
450   Вызывает VertexInstanceNormals.Set(VertexInstanceID, TangentBasis.XAxis)
451   Вызывает VertexInstanceTangents.Set(VertexInstanceID, TangentBasis.ZAxis)
452   Вызывает VertexInstanceBinormalSigns.Set(VertexInstanceID, TangentSign)
454   Вызывает VertexInstanceColors.Set(VertexInstanceID, MeshReadHelper.HasVertexColors() ? MeshReadHelper.GetVertexColor(iVertex).ReinterpretAsLinear() : FLinearColor::White)
455   Цикл — for (uint32 iTexCoord=0; iTexCoord < MeshReadHelper.GetNumTexCoords(); ++iTexCoord)
457     Вызывает VertexInstanceUVs.Set(VertexInstanceID, iTexCoord, MeshReadHelper.GetVertexTexCoord(iVertex, iTexCoord))
462 Объявляет — TArray<FStaticMaterial> StaticMaterials;
463 Цикл — for (int32 iSection=0; iSection < CacheFrame->Sections.Num(); ++iSection)
465   Объявляет — const FNDIDynamicMeshSimCacheSection& Section = CacheFrame->Sections[iSection];
467   Объявляет — const FName MaterialSlotName(*FString::Printf(TEXT("Section%d"), iSection));
468   Объявляет — const FPolygonGroupID PolyGroupId = MeshDescription.CreatePolygonGroup();
469   Записывает в PolygonGroupSlotNames[PolyGroupId] значение MaterialSlotName
471   Объявляет — FStaticMaterial& StaticMaterial = StaticMaterials.AddDefaulted_GetRef();
472   Записывает в StaticMaterial.MaterialInterface значение Section.Material
473   Записывает в StaticMaterial.MaterialSlotName значение MaterialSlotName
474   Записывает в StaticMaterial.ImportedMaterialSlotName значение MaterialSlotName
476   Цикл — for (uint32 iTriangle=0; iTriangle < Section.AllocatedTriangles; ++iTriangle)
478     Объявляет — const FUintVector3 Indices = MeshReadHelper.GetTriangleIndices(Section.TriangleOffset + iTriangle);
479     Объявляет — const FPolygonID PolygonID = MeshDescription.CreatePolygon(PolyGroupId, { Indices.X, Indices.Y, Indices.Z });
480     Вызывает MeshDescription.ComputePolygonTriangulation(PolygonID)
484 Объявляет — UStaticMesh* StaticMesh = NewObject<UStaticMesh>();
485 Вызывает StaticMesh->SetNumSourceModels(1)
487 Объявляет — FMeshBuildSettings& MeshBuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
488 Записывает в MeshBuildSettings.bRecomputeNormals значение false
489 Записывает в MeshBuildSettings.bRecomputeTangents значение false
492 Вызывает StaticMesh->SetStaticMaterials(StaticMaterials)
495 Объявляет — UStaticMesh::FBuildMeshDescriptionsParams Params;
496 Записывает в Params.bFastBuild значение WITH_EDITOR ? false : true
497 Записывает в Params.bUseHashAsGuid значение true
498 Записывает в Params.bMarkPackageDirty значение false
499 Записывает в Params.bCommitMeshDescription значение true
500 Записывает в Params.bAllowCpuAccess значение false
502 Вызывает StaticMesh->BuildFromMeshDescriptions({ &MeshDescription }, Params)
504 Вызывает StaticMesh->SetFlags(RF_Public | RF_Standalone)
506 Объявляет — TArray<UObject*> AssetsToSave = { StaticMesh };
507 Объявляет — TArray<UObject*> SavedAssets;
508 Вызывает FEditorFileUtils::SaveAssetsAs(AssetsToSave, SavedAssets)
510 Если (SavedAssets.Num() > 0)
512   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
513   Вызывает AssetEditorSubsystem->OpenEditorForAssets_Advanced(SavedAssets, EToolkitMode::Standalone)
516 Вызывает StaticMesh->ClearFlags(RF_Public | RF_Standalone)
```

<a id="sym-381806"></a>

## FNiagaraDynamicMeshSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.cpp, строка 533 · function

```
TSharedPtr<SWidget> FNiagaraDynamicMeshSimCacheVisualizer::CreateWidgetFor(const UObject * InCachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

AST · строки 533–539

```
535 Объявляет — using namespace NDIDynamicMeshSimCacheVisualizer;
537 Объявляет — const UNiagaraDataInterfaceDynamicMeshSimCacheData* CachedData = CastChecked<const UNiagaraDataInterfaceDynamicMeshSimCacheData>(InCachedData);
538 Возвращает SNew(SSimCacheView, ViewModel, CachedData)
```

<a id="sym-381807"></a>

## FNiagaraDynamicMeshSimCacheVisualizer::~FNiagaraDynamicMeshSimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.h, строка 12 · prototype

```
FNiagaraDynamicMeshSimCacheVisualizer::~FNiagaraDynamicMeshSimCacheVisualizer()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-381808"></a>

## FNiagaraDynamicMeshSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraDynamicMeshSimCacheVisualizer.h, строка 14 · prototype

```
TSharedPtr<SWidget> FNiagaraDynamicMeshSimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381806)

<a id="sym-381809"></a>

## NDIMemoryBufferSimCacheVisualizerLocal::GetCurrentData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 25 · function

```
TConstArrayView<TType> NDIMemoryBufferSimCacheVisualizerLocal::GetCurrentData(const TSharedPtr<FNiagaraSimCacheViewModel> & ViewModel,const UNDIMemoryBufferSimCacheData * CacheData,ENiagaraSimTarget SimTarget)
```

AST · строки 25–46

```
27 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
28 Если (CacheData->FrameData.IsValidIndex(FrameIndex))
30   Если (SimTarget == ENiagaraSimTarget::CPUSim)
32     Возвращает MakeArrayView( reinterpret_cast<const TType*>(CacheData->BufferData.GetData() + CacheData->FrameData[FrameIndex].CpuDataOffset), CacheData->FrameData[FrameIndex].CpuBufferSize )
37   Иначе
39     Возвращает MakeArrayView( reinterpret_cast<const TType*>(CacheData->BufferData.GetData() + CacheData->FrameData[FrameIndex].GpuDataOffset), CacheData->FrameData[FrameIndex].GpuBufferSize )
45 Возвращает MakeArrayView<const TType>(nullptr, 0)
```

<a id="sym-381810"></a>

## NDIMemoryBufferSimCacheVisualizer::SVisualizerRowWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 57 · function

```
NDIMemoryBufferSimCacheVisualizer::SVisualizerRowWidget::SLATE_BEGIN_ARGS(SVisualizerRowWidget)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-381811"></a>

## NDIMemoryBufferSimCacheVisualizer::SVisualizerRowWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 58 · function

```
NDIMemoryBufferSimCacheVisualizer::SVisualizerRowWidget::SLATE_ARGUMENT(TSharedPtr<FNiagaraSimCacheViewModel>,ViewModel)
```

Границы Ctags · строки 58–78

```
67 Записывает в ViewModel значение InArgs._ViewModel
68 Вызывает CacheData.Reset(InArgs._CacheData)
69 Записывает в RowIndexPtr значение InArgs._RowIndexPtr
70 Записывает в DisplaySimTarget значение InArgs._DisplaySimTarget
71 Записывает в DisplayAsType значение InArgs._DisplayAsType
73 Вызывает SMultiColumnTableRow::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow"), InOwnerTableView )
```

<a id="sym-381812"></a>

## NDIMemoryBufferSimCacheVisualizer::SVisualizerRowWidget::GenerateWidgetForColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 80 · function

```
TSharedRef<SWidget> NDIMemoryBufferSimCacheVisualizer::SVisualizerRowWidget::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 80–152

```
82 Объявляет — using namespace NDIMemoryBufferSimCacheVisualizerLocal;
83 Если (InColumnName == NAME_ElementOffset)
85   Возвращает SNew(STextBlock) .Text(FText::Format(LOCTEXT("ElementFormat", "Element {0}"), FText::AsNumber(*RowIndexPtr)))
89 Объявляет — const int32 Offset = *RowIndexPtr + InColumnName.GetNumber();
91 Объявляет — FText ItemText;
92 Выбор ветви — switch (DisplayAsType.Get(ENDIMemoryBufferViewType::Integer))
94   Ветка ENDIMemoryBufferViewType::Float
96     Объявляет — TConstArrayView<float> BufferData = GetCurrentData<float>(ViewModel, CacheData.Get(), DisplaySimTarget.Get(ENiagaraSimTarget::CPUSim));
97     Если (BufferData.IsValidIndex(Offset))
99       Объявляет — const float Value = BufferData[Offset];
100       Если (FMath::IsFinite(Value))
102         Объявляет — FNumberFormattingOptions FormatOptions;
103         Вызывает FormatOptions.SetMinimumFractionalDigits(2)
105         Записывает в ItemText значение FText::AsNumber(Value, &FormatOptions)
107       Иначе
109         Записывает в ItemText значение LOCTEXT("InvalidFloat", "Invalid Float")
112     Выходит из ближайшего цикла или switch — break;
114   Ветка ENDIMemoryBufferViewType::Integer
116     Объявляет — TConstArrayView<int32> BufferData = GetCurrentData<int32>(ViewModel, CacheData.Get(), DisplaySimTarget.Get(ENiagaraSimTarget::CPUSim));
117     Если (BufferData.IsValidIndex(Offset))
119       Записывает в ItemText значение FText::AsNumber(BufferData[Offset])
121     Выходит из ближайшего цикла или switch — break;
123   Ветка ENDIMemoryBufferViewType::UnsignedInteger
125     Объявляет — TConstArrayView<uint32> BufferData = GetCurrentData<uint32>(ViewModel, CacheData.Get(), DisplaySimTarget.Get(ENiagaraSimTarget::CPUSim));
126     Если (BufferData.IsValidIndex(Offset))
128       Записывает в ItemText значение FText::AsNumber(BufferData[Offset])
130     Выходит из ближайшего цикла или switch — break;
132   Ветка ENDIMemoryBufferViewType::Hex
134     Объявляет — TConstArrayView<uint32> BufferData = GetCurrentData<uint32>(ViewModel, CacheData.Get(), DisplaySimTarget.Get(ENiagaraSimTarget::CPUSim));
135     Если (BufferData.IsValidIndex(Offset))
137       Записывает в ItemText значение FText::FromString(FString::Printf(TEXT("%08x"), BufferData[Offset]))
139     Выходит из ближайшего цикла или switch — break;
141   Ветка default
142     Выходит из ближайшего цикла или switch — break;
145 Если (!ItemText.IsEmpty())
147   Возвращает SNew(STextBlock) .Text(ItemText)
151 Возвращает SNullWidget::NullWidget
```

<a id="sym-381813"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 164 · function

```
NDIMemoryBufferSimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS(SSimCacheView)
```

AST · строки 164–165

```
165 Пустое тело функции.
```

<a id="sym-381814"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::~SSimCacheView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 168 · function

```
SLATE_END_ARGS () NDIMemoryBufferSimCacheVisualizer::SSimCacheView::~SSimCacheView()
```

AST · строки 168–171

```
170 Вызывает ViewModel->OnViewDataChanged().RemoveAll(this)
```

<a id="sym-381815"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 173 · function

```
void NDIMemoryBufferSimCacheVisualizer::SSimCacheView::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraSimCacheViewModel> InViewModel,const UNDIMemoryBufferSimCacheData * InCacheData)
```

AST · строки 173–284

```
175 Записывает в ViewModel значение InViewModel
176 Вызывает CacheData.Reset(InCacheData)
178 Вызывает ViewModel->OnViewDataChanged().AddSP(this, &SSimCacheView::UpdateRows)
180 Объявляет — const UFNiagaraMemoryBufferSimCacheVisualizerSettings* Settings = GetDefault<UFNiagaraMemoryBufferSimCacheVisualizerSettings>();
181 Записывает в DisplayColumns значение Settings->DisplayColumns
182 Записывает в DisplaySimTarget значение Settings->DisplaySimTarget
183 Записывает в DisplayAsType значение Settings->DisplayAsType
185 Записывает в HeaderRowWidget значение SNew(SHeaderRow)
186 Вызывает UpdateColumns()
188 Вызывает SAssignNew(ListViewWidget, SListView<TSharedPtr<int32>>) .ListItemsSource(&RowItems) .OnGenerateRow(this, &SSimCacheView::MakeRowWidget) .Visibility(EVisibility::Visible) .SelectionMode(ESelectionMode::Single) .ConsumeMouseWheel(EConsumeMouseWheel::Never) .ScrollbarVisibility(EVisibility::Collapsed) .HeaderRow(HeaderRowWidget)
197 Операция — ChildSlot [ SNew(SVerticalBox) // Display Columns +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("DisplayColumns", "Display Columns: ")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<int32>) .MinDesiredWidth(50.0f) .MinValue(1) .MinSliderValue(1) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &SSimCacheView::GetDisplayColumns) .OnValueChanged(this, &SSimCacheView::SetDisplayColumns) ] ] // Display Type +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("DisplayType", "Display Type: ")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SEnumComboBox, StaticEnum<ENDIMemoryBufferViewType>()) .CurrentValue(this, &SSimCacheView::GetDisplayAsTypeInt) .OnEnumSelectionChanged(this, &SSimCacheView::SetDisplayAsType) ] ] // Display Target +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("DisplaySimTarget", "Display SimTarget: ")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SEnumComboBox, StaticEnum<ENiagaraSimTarget>()) .CurrentValue(this, &SSimCacheView::GetDisplaySimTargetAsInt) .OnEnumSelectionChanged(this, &SSimCacheView::SetDisplaySimTarget) ] ] // Number of buffer elements + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("BufferNumElements", "Buffer Num Elements: ")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SSimCacheView::GetBufferNumElementsText) ] ] // Buffer Data View + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 0.0f, 0.0f) [ ListViewWidget.ToSharedRef() ] ]
```

<a id="sym-381816"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::MakeRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 286 · function

```
TSharedRef<ITableRow> NDIMemoryBufferSimCacheVisualizer::SSimCacheView::MakeRowWidget(const TSharedPtr<int32> RowIndexPtr,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 286–296

```
288 Возвращает SNew(SVisualizerRowWidget, OwnerTable) .ViewModel(ViewModel) .CacheData(CacheData.Get()) .RowIndexPtr(RowIndexPtr) .DisplaySimTarget(this, &SSimCacheView::GetDisplaySimTarget) .DisplayAsType(this, &SSimCacheView::GetDisplayAsType)
```

<a id="sym-381817"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::UpdateColumns

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 298 · function

```
void NDIMemoryBufferSimCacheVisualizer::SSimCacheView::UpdateColumns(bool bRefresh=true)
```

AST · строки 298–332

```
300 Объявляет — using namespace NDIMemoryBufferSimCacheVisualizerLocal;
301 Вызывает HeaderRowWidget->ClearColumns()
302 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(NAME_ElementOffset) .DefaultLabel(LOCTEXT("ElementOffset", "Element Offset")) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Fill) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .ManualWidth(100) .SortMode(EColumnSortMode::None) )
313 Цикл — for ( int32 i=0; i < DisplayColumns; ++i )
315   Объявляет — FName ColumnName(*FString::Printf(TEXT("%d"), i), i);
317   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(ColumnName) .DefaultLabel(FText::AsNumber(i)) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Fill) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .ManualWidth(100) .SortMode(EColumnSortMode::None) )
328 Если (ListViewWidget && bRefresh)
330   Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-381818"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::UpdateRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 334 · function

```
void NDIMemoryBufferSimCacheVisualizer::SSimCacheView::UpdateRows(bool bRefresh=true)
```

AST · строки 334–348

```
336 Объявляет — using namespace NDIMemoryBufferSimCacheVisualizerLocal;
337 Объявляет — TConstArrayView<uint32> BufferData = GetCurrentData<uint32>(ViewModel, CacheData.Get(), DisplaySimTarget);
338 Объявляет — const int32 NumRows = FMath::DivideAndRoundUp(BufferData.Num(), DisplayColumns);
339 Вызывает RowItems.Reset(NumRows)
340 Цикл — for ( int32 i=0; i < NumRows; ++i )
342   Вызывает RowItems.Emplace(MakeShared<int32>(i * DisplayColumns))
344 Если (ListViewWidget && bRefresh)
346   Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-381819"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetBufferNumElementsText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 350 · function

```
FText NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetBufferNumElementsText() const
```

AST · строки 350–355

```
352 Объявляет — using namespace NDIMemoryBufferSimCacheVisualizerLocal;
353 Объявляет — TConstArrayView<uint32> BufferData = GetCurrentData<uint32>(ViewModel, CacheData.Get(), DisplaySimTarget);
354 Возвращает FText::AsNumber(BufferData.Num())
```

<a id="sym-381820"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplayColumns

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 357 · function

```
int32 NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplayColumns() const
```

AST · строки 357–357

```
357 Возвращает DisplayColumns
```

<a id="sym-381821"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplaySimTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 359 · function

```
ENiagaraSimTarget NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplaySimTarget() const
```

AST · строки 359–359

```
359 Возвращает DisplaySimTarget
```

<a id="sym-381822"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplaySimTargetAsInt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 360 · function

```
int32 NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplaySimTargetAsInt() const
```

AST · строки 360–360

```
360 Возвращает (int32)DisplaySimTarget
```

<a id="sym-381823"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplayAsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 362 · function

```
ENDIMemoryBufferViewType NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplayAsType() const
```

AST · строки 362–362

```
362 Возвращает DisplayAsType
```

<a id="sym-381824"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplayAsTypeInt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 363 · function

```
int32 NDIMemoryBufferSimCacheVisualizer::SSimCacheView::GetDisplayAsTypeInt() const
```

AST · строки 363–363

```
363 Возвращает (int32)DisplayAsType
```

<a id="sym-381825"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::SetDisplayColumns

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 365 · function

```
void NDIMemoryBufferSimCacheVisualizer::SSimCacheView::SetDisplayColumns(int32 InDisplayColumns)
```

AST · строки 365–378

```
367 Записывает в InDisplayColumns значение FMath::Max(InDisplayColumns, 1)
368 Если (DisplayColumns != InDisplayColumns)
370   Записывает в DisplayColumns значение InDisplayColumns
371   Вызывает UpdateColumns(false)
372   Вызывает UpdateRows()
374   Объявляет — UFNiagaraMemoryBufferSimCacheVisualizerSettings* Settings = GetMutableDefault<UFNiagaraMemoryBufferSimCacheVisualizerSettings>();
375   Записывает в Settings->DisplayColumns значение DisplayColumns
376   Вызывает Settings->SaveConfig()
```

<a id="sym-381826"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::SetDisplaySimTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 380 · function

```
void NDIMemoryBufferSimCacheVisualizer::SSimCacheView::SetDisplaySimTarget(int32 InNewValue,ESelectInfo::Type InInfo)
```

AST · строки 380–392

```
382 Объявляет — const ENiagaraSimTarget NewValue = (ENiagaraSimTarget)InNewValue;
383 Если (DisplaySimTarget != NewValue)
385   Записывает в DisplaySimTarget значение NewValue
386   Вызывает UpdateRows()
388   Объявляет — UFNiagaraMemoryBufferSimCacheVisualizerSettings* Settings = GetMutableDefault<UFNiagaraMemoryBufferSimCacheVisualizerSettings>();
389   Записывает в Settings->DisplaySimTarget значение DisplaySimTarget
390   Вызывает Settings->SaveConfig()
```

<a id="sym-381827"></a>

## NDIMemoryBufferSimCacheVisualizer::SSimCacheView::SetDisplayAsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 394 · function

```
void NDIMemoryBufferSimCacheVisualizer::SSimCacheView::SetDisplayAsType(int32 InNewValue,ESelectInfo::Type InInfo)
```

AST · строки 394–406

```
396 Объявляет — const ENDIMemoryBufferViewType NewValue = (ENDIMemoryBufferViewType)InNewValue;
397 Если (DisplayAsType != NewValue)
399   Записывает в DisplayAsType значение NewValue
400   Вызывает UpdateRows()
402   Объявляет — UFNiagaraMemoryBufferSimCacheVisualizerSettings* Settings = GetMutableDefault<UFNiagaraMemoryBufferSimCacheVisualizerSettings>();
403   Записывает в Settings->DisplayAsType значение DisplayAsType
404   Вызывает Settings->SaveConfig()
```

<a id="sym-381828"></a>

## FNiagaraMemoryBufferSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.cpp, строка 425 · function

```
TSharedPtr<SWidget> FNiagaraMemoryBufferSimCacheVisualizer::CreateWidgetFor(const UObject * InCachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

AST · строки 425–434

```
427 Объявляет — using namespace NDIMemoryBufferSimCacheVisualizer;
429 Если (const UNDIMemoryBufferSimCacheData* CachedData = Cast<const UNDIMemoryBufferSimCacheData>(InCachedData))
431   Возвращает SNew(SSimCacheView, ViewModel, CachedData)
433 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-381829"></a>

## FNiagaraMemoryBufferSimCacheVisualizer::~FNiagaraMemoryBufferSimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.h, строка 41 · prototype

```
FNiagaraMemoryBufferSimCacheVisualizer::~FNiagaraMemoryBufferSimCacheVisualizer()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-381830"></a>

## FNiagaraMemoryBufferSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraMemoryBufferSimCacheVisualizer.h, строка 43 · prototype

```
TSharedPtr<SWidget> FNiagaraMemoryBufferSimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381828)

<a id="sym-381831"></a>

## NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::FTextureViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 33 · function

```
NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::FTextureViewportClient(const TSharedRef<SEditorViewport> & InOwnerViewport,TSharedPtr<FNiagaraSimCacheViewModel> InViewModel,const UNDIRenderTargetSimCacheData * InCacheData)
```

AST · строки 33–41

```
34 Инициализирует — : FEditorViewportClient(nullptr, nullptr, StaticCastSharedRef<SEditorViewport>(InOwnerViewport)) , ViewModel(InViewModel) , CacheData(InCacheData)
38 Вызывает ViewModel->OnViewDataChanged().AddRaw(this, &FTextureViewportClient::OnViewDataChanged)
40 Вызывает UpdateTexture()
```

<a id="sym-381832"></a>

## NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::~FTextureViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 43 · function

```
NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::~FTextureViewportClient()
```

AST · строки 43–46

```
45 Вызывает ViewModel->OnViewDataChanged().RemoveAll(this)
```

<a id="sym-381833"></a>

## NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 48 · function

```
void NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 48–74

```
50 Вызывает Canvas->Clear(FLinearColor::Transparent)
52 Объявляет — const float DPIScaleFactor = ShouldDPIScaleSceneCanvas() ? GetDPIScale() : 1.0f;
53 Объявляет — const FIntRect ViewRect( FMath::Floor(Canvas->GetViewRect().Min.X / DPIScaleFactor) + 2, FMath::Floor(Canvas->GetViewRect().Min.Y / DPIScaleFactor) + 2, FMath::Floor(Canvas->GetViewRect().Max.X / DPIScaleFactor) - 2, FMath::Floor(Canvas->GetViewRect().Max.Y / DPIScaleFactor) - 2 );
59 Если (ViewRect.Width() <= 0 || ViewRect.Height() <= 0)
61   Завершает вызов без значения
64 Объявляет — const FVector2D HalfPixel(0.5f / float(Texture->GetSizeX()), 0.5f / float(Texture->GetSizeY()));
65 Объявляет — FCanvasTileItem TileItem( FVector2D(0.0f, 0.0f), Texture->GetResource(), FVector2D(ViewRect.Width(), ViewRect.Height()), FVector2D(HalfPixel.X, HalfPixel.Y), FVector2D(1.0f - HalfPixel.X, 1.0f - HalfPixel.Y), FLinearColor::White );
73 Вызывает Canvas->DrawItem(TileItem)
```

<a id="sym-381834"></a>

## NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::UpdateTexture

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 76 · function

```
void NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::UpdateTexture()
```

AST · строки 76–109

```
78 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
79 Объявляет — const bool bIsValid = CacheData->HasPixelData(FrameIndex);
80 Объявляет — const FIntVector TextureSize = bIsValid ? CacheData->GetTextureSize(FrameIndex) : FIntVector(1, 1, 1);
81 Объявляет — const EPixelFormat TextureFormat = bIsValid ? CacheData->GetTextureFormat(FrameIndex) : EPixelFormat::PF_B8G8R8A8;
83 Если (Texture == nullptr || Texture->GetSizeX() != TextureSize.X || Texture->GetSizeY() != TextureSize.Y || Texture->GetPixelFormat() != TextureFormat )
85   Вызывает Texture.Reset(UTexture2D::CreateTransient(TextureSize.X, TextureSize.Y, TextureFormat))
86   Записывает в Texture->MipGenSettings значение TMGS_NoMipmaps
87   Вызывает Texture->UpdateResource()
90 Объявляет — void* UntypedMipData = Texture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE);
92 Если (bIsValid)
95   Вызывает checkf(TextureSize.Z == 1, TEXT("Only one texture slice is supported right now"))
96   Объявляет — TArray<uint8> Data = CacheData->GetPixelData(FrameIndex);
97   Вызывает FMemory::Memcpy(UntypedMipData, Data.GetData(), Data.Num())
99 Иначе
101   Объявляет — FColor* TypedMipData = static_cast<FColor*>(UntypedMipData);
102   Записывает в TypedMipData[0] значение FColor::Black
105 Вызывает Texture->GetPlatformData()->Mips[0].BulkData.Unlock()
106 Вызывает Texture->UpdateResource()
108 Записывает в bNeedsRedraw значение true
```

<a id="sym-381835"></a>

## NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::OnViewDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 111 · function

```
void NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::OnViewDataChanged(bool)
```

Передаёт управление UpdateTexture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает UpdateTexture()
```

<a id="sym-381836"></a>

## NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::GetTextureSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 116 · function

```
FVector2D NDIRenderTargetSimCacheVisualizer::FTextureViewportClient::GetTextureSize() const
```

AST · строки 116–119

```
118 Возвращает FVector2D(Texture->GetSizeX(), Texture->GetSizeY())
```

<a id="sym-381837"></a>

## NDIRenderTargetSimCacheVisualizer::STextureViewport::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 130 · function

```
NDIRenderTargetSimCacheVisualizer::STextureViewport::SLATE_BEGIN_ARGS(STextureViewport)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-381838"></a>

## NDIRenderTargetSimCacheVisualizer::STextureViewport::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 131 · function

```
NDIRenderTargetSimCacheVisualizer::STextureViewport::SLATE_ARGUMENT(TSharedPtr<FNiagaraSimCacheViewModel>,ViewModel)
```

Границы Ctags · строки 131–144

```
137 Записывает в ViewModel значение InArgs._ViewModel
138 Вызывает CacheData.Reset(InArgs._CacheData)
140 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .ViewportSize(this, &STextureViewport::GetViewportSize) )
```

<a id="sym-381839"></a>

## NDIRenderTargetSimCacheVisualizer::STextureViewport::~STextureViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 146 · function

```
NDIRenderTargetSimCacheVisualizer::STextureViewport::~STextureViewport()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-381840"></a>

## NDIRenderTargetSimCacheVisualizer::STextureViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 150 · function

```
TSharedRef<FEditorViewportClient> NDIRenderTargetSimCacheVisualizer::STextureViewport::MakeEditorViewportClient()
```

AST · строки 150–154

```
152 Записывает в ViewportClient значение MakeShareable(new FTextureViewportClient(SharedThis(this), ViewModel, CacheData.Get()))
153 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-381841"></a>

## NDIRenderTargetSimCacheVisualizer::STextureViewport::GetViewportSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 156 · function

```
FVector2D NDIRenderTargetSimCacheVisualizer::STextureViewport::GetViewportSize() const
```

AST · строки 156–159

```
158 Возвращает ViewportClient ? ViewportClient->GetTextureSize() * ZoomLevel : FVector2D(1.0f)
```

<a id="sym-381842"></a>

## NDIRenderTargetSimCacheVisualizer::STextureViewport::GetZoomLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 161 · function

```
TOptional<float> NDIRenderTargetSimCacheVisualizer::STextureViewport::GetZoomLevel() const
```

AST · строки 161–164

```
163 Возвращает TOptional<float>(ZoomLevel)
```

<a id="sym-381843"></a>

## NDIRenderTargetSimCacheVisualizer::STextureViewport::SetZoomLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 166 · function

```
void NDIRenderTargetSimCacheVisualizer::STextureViewport::SetZoomLevel(float InZoomLevel)
```

AST · строки 166–174

```
168 Если (FMath::IsNearlyEqual(ZoomLevel, InZoomLevel))
170   Завершает вызов без значения
172 Вызывает ViewportClient->RedrawRequested(nullptr)
173 Записывает в ZoomLevel значение InZoomLevel
```

<a id="sym-381844"></a>

## NDIRenderTargetSimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 187 · function

```
NDIRenderTargetSimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS(SSimCacheView)
```

AST · строки 187–188

```
188 Пустое тело функции.
```

<a id="sym-381845"></a>

## NDIRenderTargetSimCacheVisualizer::SSimCacheView::~SSimCacheView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 191 · function

```
SLATE_END_ARGS () NDIRenderTargetSimCacheVisualizer::SSimCacheView::~SSimCacheView()
```

AST · строки 191–194

```
193 Вызывает ViewModel->OnViewDataChanged().RemoveAll(this)
```

<a id="sym-381846"></a>

## NDIRenderTargetSimCacheVisualizer::SSimCacheView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 196 · function

```
void NDIRenderTargetSimCacheVisualizer::SSimCacheView::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraSimCacheViewModel> InViewModel,const UNDIRenderTargetSimCacheData * InCacheData)
```

AST · строки 196–271

```
198 Записывает в ViewModel значение InViewModel
199 Вызывает CacheData.Reset(InCacheData)
201 Объявляет — TSharedRef<STextureViewport> Viewport = SNew(STextureViewport) .ViewModel(ViewModel) .CacheData(CacheData.Get());
206 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(10.0f) .AutoHeight() [ SNew(SGridPanel) +SGridPanel::Slot(0, 0) .HAlign(HAlign_Right) .Padding(5, 0) [ SNew(STextBlock) .Text(LOCTEXT("TextureDetails", "Texture Details:")) ] +SGridPanel::Slot(1, 0) .Padding(5, 0) [ SNew(STextBlock) .Text(this, &SSimCacheView::GetTextureDetails) ] +SGridPanel::Slot(0, 1) .HAlign(HAlign_Right) .Padding(5, 0) [ SNew(STextBlock) .Text(LOCTEXT("TextureMemory", "Texture Memory:")) ] +SGridPanel::Slot(1, 1) .Padding(5, 0) [ SNew(STextBlock) .Text(this, &SSimCacheView::GetTextureMemoryDetails) ] +SGridPanel::Slot(0, 2) .HAlign(HAlign_Right) .Padding(5, 0) [ SNew(STextBlock) .Text(LOCTEXT("Zoom", "Zoom:")) ] +SGridPanel::Slot(1, 2) .Padding(5, 0) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .MinDesiredValueWidth(80) .MinSliderValue(0.25f) .MaxSliderValue(16.0f) .Delta(0.25f) .Value(Viewport, &STextureViewport::GetZoomLevel) .OnValueChanged(Viewport, &STextureViewport::SetZoomLevel) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ Viewport ] ] ]
```

<a id="sym-381847"></a>

## NDIRenderTargetSimCacheVisualizer::SSimCacheView::GetTextureDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 273 · function

```
FText NDIRenderTargetSimCacheVisualizer::SSimCacheView::GetTextureDetails() const
```

AST · строки 273–284

```
275 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
276 Объявляет — const bool bIsValid = CacheData->IsValidFrame(FrameIndex);
277 Объявляет — const FIntVector TextureSize = bIsValid ? CacheData->GetTextureSize(FrameIndex) : FIntVector(0,0,0);
278 Объявляет — const EPixelFormat TextureFormat = bIsValid ? CacheData->GetTextureFormat(FrameIndex) : EPixelFormat::PF_Unknown;
279 Возвращает FText::Format( LOCTEXT("TextureDetailsFormat", "{0}x{1}x{2} {3}"), TextureSize.X, TextureSize.Y, TextureSize.Z, FText::FromString(GPixelFormats[TextureFormat].Name) )
```

<a id="sym-381848"></a>

## NDIRenderTargetSimCacheVisualizer::SSimCacheView::GetTextureMemoryDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 286 · function

```
FText NDIRenderTargetSimCacheVisualizer::SSimCacheView::GetTextureMemoryDetails() const
```

AST · строки 286–297

```
288 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
289 Объявляет — const bool bIsValid = CacheData->IsValidFrame(FrameIndex);
290 Объявляет — const int32 CompressedSize = CacheData->GetCompressedSize(FrameIndex);
291 Объявляет — const int32 UncompressedSize = CacheData->GetUncompressedSize(FrameIndex);
292 Возвращает FText::Format( LOCTEXT("TextureMemoryDetailsFormat", "{0}mb (Compressed) {1}mb (Decompressed)"), FText::AsNumber(float(CompressedSize) / 1024.0f / 1024.0f), FText::AsNumber(float(UncompressedSize) / 1024.0f / 1024.0f) )
```

<a id="sym-381849"></a>

## FNiagaraRenderTargetSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.cpp, строка 308 · function

```
TSharedPtr<SWidget> FNiagaraRenderTargetSimCacheVisualizer::CreateWidgetFor(const UObject * InCachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

AST · строки 308–317

```
310 Объявляет — using namespace NDIRenderTargetSimCacheVisualizer;
312 Если (const UNDIRenderTargetSimCacheData* CachedData = Cast<const UNDIRenderTargetSimCacheData>(InCachedData))
314   Возвращает SNew(SSimCacheView, ViewModel, CachedData)
316 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-381850"></a>

## FNiagaraRenderTargetSimCacheVisualizer::FNiagaraRenderTargetSimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.h, строка 11 · function

```
FNiagaraRenderTargetSimCacheVisualizer::FNiagaraRenderTargetSimCacheVisualizer()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-381851"></a>

## FNiagaraRenderTargetSimCacheVisualizer::~FNiagaraRenderTargetSimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.h, строка 12 · prototype

```
FNiagaraRenderTargetSimCacheVisualizer::~FNiagaraRenderTargetSimCacheVisualizer()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-381852"></a>

## FNiagaraRenderTargetSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetSimCacheVisualizer.h, строка 14 · prototype

```
TSharedPtr<SWidget> FNiagaraRenderTargetSimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381849)

<a id="sym-381853"></a>

## SNiagaraVolumeTextureViewport::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 40 · function

```
SNiagaraVolumeTextureViewport::SLATE_BEGIN_ARGS(SNiagaraVolumeTextureViewport)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-381854"></a>

## SNiagaraVolumeTextureViewport::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 41 · prototype

```
SNiagaraVolumeTextureViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-381855"></a>

## SNiagaraVolumeTextureViewport::UpdatePreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 46 · prototype

```
void SNiagaraVolumeTextureViewport::UpdatePreviewComponent(bool bReset=true)
```

[Разбор связанной реализации](symbols-0382.md#sym-381883)

<a id="sym-381856"></a>

## SNiagaraVolumeTextureViewport::OnFocusViewportToSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 47 · prototype

```
void SNiagaraVolumeTextureViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0382.md#sym-381892)

<a id="sym-381857"></a>

## SNiagaraVolumeTextureViewport::GetViewportWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 50 · prototype

```
TSharedRef<SEditorViewport> SNiagaraVolumeTextureViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0382.md#sym-381884)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-381858"></a>

## SNiagaraVolumeTextureViewport::GetExtenders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 51 · prototype

```
TSharedPtr<FExtender> SNiagaraVolumeTextureViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381885)

<a id="sym-381859"></a>

## SNiagaraVolumeTextureViewport::OnFloatingButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 52 · prototype

```
void SNiagaraVolumeTextureViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0382.md#sym-381886)

<a id="sym-381860"></a>

## SNiagaraVolumeTextureViewport::SetTemperatureMask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 57 · prototype

```
void SNiagaraVolumeTextureViewport::SetTemperatureMask(ENiagaraRenderTargetVolumeVisualizerMask NewMask)
```

[Разбор связанной реализации](symbols-0382.md#sym-381887)

<a id="sym-381861"></a>

## SNiagaraVolumeTextureViewport::SetDensityScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 60 · prototype

```
void SNiagaraVolumeTextureViewport::SetDensityScale(float NewValue)
```

[Разбор связанной реализации](symbols-0382.md#sym-381888)

<a id="sym-381862"></a>

## SNiagaraVolumeTextureViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 65 · prototype

```
TSharedRef<FEditorViewportClient> SNiagaraVolumeTextureViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0382.md#sym-381889)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-381863"></a>

## SNiagaraVolumeTextureViewport::OnGetViewportContentVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 66 · prototype

```
EVisibility SNiagaraVolumeTextureViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381890)

<a id="sym-381864"></a>

## SNiagaraVolumeTextureViewport::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 67 · prototype

```
void SNiagaraVolumeTextureViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0382.md#sym-381891)

<a id="sym-381865"></a>

## FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 78 · function

```
TSharedPtr<SWidget> FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

AST · строки 78–195

```
80 Объявляет — const UAnimatedSparseVolumeTexture* SparseVolumeTexture = Cast<const UAnimatedSparseVolumeTexture>(CachedData);
81 Если (SparseVolumeTexture == nullptr)
83   Возвращает TSharedPtr<SWidget>()
86 Объявляет — static UEnum* MaskEnum = StaticEnum<ENiagaraRenderTargetVolumeVisualizerMask>();
87 Объявляет — TSharedPtr<SNiagaraVolumeTextureViewport> Viewport = SNew(SNiagaraVolumeTextureViewport, ViewModel, SparseVolumeTexture);
89 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(15) .AutoHeight() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("MaterialAttributes", "Material Attributes")) ] +SVerticalBox::Slot() .Padding(10) .AutoHeight() [ SNew(SGridPanel) +SGridPanel::Slot(0, 0) .Padding(5, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TemperatureMask_Label", "Temperature Mask")) ] +SGridPanel::Slot(1, 0) .Padding(5, 0) [ SNew(SEnumComboBox, MaskEnum) .ContentPadding(FMargin(2, 0)) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .CurrentValue_Lambda([Viewport]() { return static_cast<int32>(Viewport->TemparatureMask); }) .OnEnumSelectionChanged_Lambda([Viewport](int32 NewValue, ESelectInfo::Type) { ENiagaraRenderTargetVolumeVisualizerMask Value = static_cast<ENiagaraRenderTargetVolumeVisualizerMask>(NewValue); Viewport->SetTemperatureMask(Value); }) ] +SGridPanel::Slot(0, 1) .Padding(5, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Density_Label", "Density Scale")) ] +SGridPanel::Slot(1, 1) .Padding(5, 0) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .MinDesiredValueWidth(80) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .Delta(0.01f) .Value_Lambda([Viewport]() { return Viewport->DensityScale; }) .OnValueChanged_Lambda([Viewport](float Val) { Viewport->SetDensityScale(Val); }) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SaveSVT", "Save SVT")) .OnClicked_Lambda( [WeakSparseVolumeTexture =MakeWeakObjectPtr(SparseVolumeTexture)]() { if (const UObject* TextureObject = WeakSparseVolumeTexture.Get()) { FString PackagePath = TEXT("/Game/SimCacheSVT"); UPackage* Package = TextureObject->GetPackage(); if (Package && Package != GetTransientPackage()) { PackagePath = Package->GetPathName() / Package->GetName() + TEXT("_SVT"); } IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get(); AssetTools.DuplicateAssetWithDialogAndTitle( FString(FPathViews::GetCleanFilename(PackagePath)), FString(FPathViews::GetPath(PackagePath)), const_cast<UObject*>(TextureObject), LOCTEXT("SaveSVTAs", "Save SVT as...") ); } return FReply::Handled(); } ) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ Viewport.ToSharedRef() ]
```

<a id="sym-381866"></a>

## FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 120 · function

```
FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0102()
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [Viewport]
121 Возвращает static_cast<int32>(Viewport->TemparatureMask)
```

<a id="sym-381867"></a>

## FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 124 · function

```
FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0202(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — [Viewport]
125 Объявляет — ENiagaraRenderTargetVolumeVisualizerMask Value = static_cast<ENiagaraRenderTargetVolumeVisualizerMask>(NewValue);
126 Вызывает Viewport->SetTemperatureMask(Value)
```

<a id="sym-381868"></a>

## FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 146 · function

```
FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0302()
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [Viewport]
147 Возвращает Viewport->DensityScale
```

<a id="sym-381869"></a>

## FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 150 · function

```
FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0402(float Val)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [Viewport]
151 Вызывает Viewport->SetDensityScale(Val)
```

<a id="sym-381870"></a>

## FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 166 · function

```
FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor::__anon5344162d0502()
```

Лямбда AST · строки 166–185

```
165 Захват лямбды — [WeakSparseVolumeTexture =MakeWeakObjectPtr(SparseVolumeTexture)]
167 Если (const UObject* TextureObject = WeakSparseVolumeTexture.Get())
169   Объявляет — FString PackagePath = TEXT("/Game/SimCacheSVT");
170   Объявляет — UPackage* Package = TextureObject->GetPackage();
171   Если (Package && Package != GetTransientPackage())
173     Записывает в PackagePath значение Package->GetPathName() / Package->GetName() + TEXT("_SVT")
176   Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
177   Вызывает AssetTools.DuplicateAssetWithDialogAndTitle( FString(FPathViews::GetCleanFilename(PackagePath)), FString(FPathViews::GetPath(PackagePath)), const_cast<UObject*>(TextureObject), LOCTEXT("SaveSVTAs", "Save SVT as...") )
184 Возвращает FReply::Handled()
```

<a id="sym-381871"></a>

## FNiagaraVolumeTextureViewportClient::FNiagaraVolumeTextureViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 203 · prototype

```
FNiagaraVolumeTextureViewportClient::FNiagaraVolumeTextureViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SNiagaraVolumeTextureViewport> & InNiagaraEditorViewport)
```

[Разбор связанной реализации](symbols-0382.md#sym-381877)

<a id="sym-381872"></a>

## FNiagaraVolumeTextureViewportClient::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 206 · prototype

```
void FNiagaraVolumeTextureViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0382.md#sym-381878)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-381873"></a>

## FNiagaraVolumeTextureViewportClient::CalcSceneView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 207 · prototype

```
FSceneView * FNiagaraVolumeTextureViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0382.md#sym-381879)

<a id="sym-381874"></a>

## FNiagaraVolumeTextureViewportClient::CanSetWidgetMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 208 · function

```
bool FNiagaraVolumeTextureViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–208

```
208 Возвращает false
```

<a id="sym-381875"></a>

## FNiagaraVolumeTextureViewportClient::CanCycleWidgetMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 209 · function

```
bool FNiagaraVolumeTextureViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–209

```
209 Возвращает false
```

<a id="sym-381876"></a>

## FNiagaraVolumeTextureViewportClient::SetIsSimulateInEditorViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 211 · prototype

```
void FNiagaraVolumeTextureViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

[Разбор связанной реализации](symbols-0382.md#sym-381880)

<a id="sym-381877"></a>

## FNiagaraVolumeTextureViewportClient::FNiagaraVolumeTextureViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 217 · function

```
FNiagaraVolumeTextureViewportClient::FNiagaraVolumeTextureViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SNiagaraVolumeTextureViewport> & InNiagaraEditorViewport)
```

AST · строки 217–242

```
218 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InNiagaraEditorViewport)) , AdvancedPreviewScene(&InPreviewScene)
221 Записывает в NiagaraViewportPtr значение InNiagaraEditorViewport
224 Записывает в DrawHelper.bDrawPivot значение false
225 Записывает в DrawHelper.bDrawWorldBox значение false
226 Записывает в DrawHelper.bDrawKillZ значение false
227 Записывает в DrawHelper.bDrawGrid значение true
228 Записывает в DrawHelper.GridColorAxis значение FColor(80,80,80)
229 Записывает в DrawHelper.GridColorMajor значение FColor(72,72,72)
230 Записывает в DrawHelper.GridColorMinor значение FColor(64,64,64)
231 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
234 Вызывает SetViewMode(VMI_Lit)
236 Вызывает EngineShowFlags.SetSnap(0)
238 Вызывает OverrideNearClipPlane(1.0f)
241 Вызывает FNiagaraVolumeTextureViewportClient::SetIsSimulateInEditorViewport(true)
```

<a id="sym-381878"></a>

## FNiagaraVolumeTextureViewportClient::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 245 · function

```
void FNiagaraVolumeTextureViewportClient::Tick(float DeltaSeconds)
```

AST · строки 245–268

```
247 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
249 Если (UWorld* World = PreviewScene->GetWorld())
251   Если (!World->GetBegunPlay())
253     Цикл — for (FActorIterator It(World); It; ++It)
255       Вызывает It->DispatchBeginPlay()
257     Вызывает World->SetBegunPlay(true)
260     Записывает в World->bWorldWasLoadedThisTick значение false
261     Записывает в World->bTriggerPostLoadMap значение true
262     Вызывает NiagaraViewportPtr.Pin()->OnFocusViewportToSelection()
266   Вызывает World->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-381879"></a>

## FNiagaraVolumeTextureViewportClient::CalcSceneView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 270 · function

```
FSceneView * FNiagaraVolumeTextureViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex)
```

AST · строки 270–277

```
272 Объявляет — FSceneView* SceneView = FEditorViewportClient::CalcSceneView(ViewFamily);
273 Объявляет — FFinalPostProcessSettings::FCubemapEntry& CubemapEntry = *new(SceneView->FinalPostProcessSettings.ContributingCubemaps) FFinalPostProcessSettings::FCubemapEntry;
274 Записывает в CubemapEntry.AmbientCubemap значение GUnrealEd->GetThumbnailManager()->AmbientCubemap
275 Записывает в CubemapEntry.AmbientCubemapTintMulScaleValue значение FLinearColor::White
276 Возвращает SceneView
```

<a id="sym-381880"></a>

## FNiagaraVolumeTextureViewportClient::SetIsSimulateInEditorViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 279 · function

```
void FNiagaraVolumeTextureViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

Выполняет присваивание bIsSimulateInEditorViewport из bInIsSimulateInEditorViewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–282

```
281 Записывает в bIsSimulateInEditorViewport значение bInIsSimulateInEditorViewport
```

<a id="sym-381881"></a>

## SNiagaraVolumeTextureViewport::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 286 · function

```
void SNiagaraVolumeTextureViewport::Construct(const FArguments &,TSharedPtr<FNiagaraSimCacheViewModel> InViewModel,const UAnimatedSparseVolumeTexture * InVolumeTexture)
```

AST · строки 286–327

```
288 Записывает в ViewModel значение InViewModel
289 Вызывает VolumeTexture.Reset(InVolumeTexture)
291 Вызывает PreviewComponent.Reset(NewObject<UHeterogeneousVolumeComponent>(GetTransientPackage(), NAME_None, RF_Transient))
292 Вызывает PostProcessComponent.Reset(NewObject<UPostProcessComponent>(GetTransientPackage(), NAME_None, RF_Transient))
295 Объявляет — UMaterialInterface* MaterialInterface = LoadObject<UMaterialInterface>(nullptr, TEXT("/Engine/EngineMaterials/SparseVolumeMaterial"));
296 Объявляет — UMaterial *Mat = MaterialInterface->GetMaterial();
297 Объявляет — UMaterial *DuplicateMat = DuplicateObject<UMaterial>(Mat, PreviewComponent.Get());
299 Объявляет — FGuid ExprGuid;
300 Объявляет — FGuid SwitchGuid;
301 Вызывает DuplicateMat->SetStaticComponentMaskParameterValueEditorOnly("Temperature Mask", false, true, false, false, ExprGuid)
302 Вызывает DuplicateMat->SetStaticSwitchParameterValueEditorOnly("Temperature (Attributes B)", false, SwitchGuid)
303 Вызывает DuplicateMat->SetScalarParameterValueEditorOnly("Density Scale", DensityScale)
304 Вызывает DuplicateMat->SetSparseVolumeTextureParameterValueEditorOnly("SparseVolumeTexture", const_cast<UAnimatedSparseVolumeTexture*>(InVolumeTexture))
306 Вызывает PreviewComponent->OverrideMaterials.Add(DuplicateMat)
307 Записывает в PreviewComponent->bIssueBlockingRequests значение false
308 Вызывает PreviewComponent->ConditionalPostLoad()
310 Записывает в PostProcessComponent->bUnbound значение true
311 Записывает в PostProcessComponent->bEnabled значение true
312 Записывает в PostProcessComponent->Settings.bOverride_BloomIntensity значение 1
313 Записывает в PostProcessComponent->Settings.BloomIntensity значение 0.1f
315 Записывает в AdvancedPreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues().SetLightBrightness(35)))
316 Вызывает AdvancedPreviewScene->SetFloorVisibility(false)
317 Вызывает AdvancedPreviewScene->AddComponent(PreviewComponent.Get(), PreviewComponent->GetRelativeTransform())
318 Вызывает AdvancedPreviewScene->AddComponent(PostProcessComponent.Get(), PostProcessComponent->GetRelativeTransform(), true)
320 Объявляет — SEditorViewport::FArguments ViewportArgs;
321 Вызывает ViewportArgs.ViewportSize(FVector2D(1024, 768))
322 Вызывает SEditorViewport::Construct(ViewportArgs)
324 Вызывает Client->EngineShowFlags.SetGrid(true)
325 Вызывает UpdatePreviewComponent()
326 Вызывает ViewModel->OnViewDataChanged().AddSP(this, &SNiagaraVolumeTextureViewport::UpdatePreviewComponent)
```

<a id="sym-381882"></a>

## SNiagaraVolumeTextureViewport::~SNiagaraVolumeTextureViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 329 · function

```
SNiagaraVolumeTextureViewport::~SNiagaraVolumeTextureViewport()
```

AST · строки 329–338

```
331 Вызывает ViewModel->OnViewDataChanged().RemoveAll(this)
332 Вызывает AdvancedPreviewScene->RemoveComponent(PreviewComponent.Get())
333 Вызывает AdvancedPreviewScene->RemoveComponent(PostProcessComponent.Get())
334 Если (ViewportClient.IsValid())
336   Записывает в ViewportClient->Viewport значение nullptr
```

<a id="sym-381883"></a>

## SNiagaraVolumeTextureViewport::UpdatePreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 340 · function

```
void SNiagaraVolumeTextureViewport::UpdatePreviewComponent(bool)
```

AST · строки 340–347

```
342 Если (ViewModel.IsValid() && VolumeTexture.IsValid())
344   Объявляет — int32 FrameIndex = FMath::Clamp(ViewModel->GetFrameIndex(), 0, VolumeTexture->GetNumFrames() - 1);
345   Вызывает PreviewComponent->SetFrame(FrameIndex)
```

<a id="sym-381884"></a>

## SNiagaraVolumeTextureViewport::GetViewportWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 349 · function

```
TSharedRef<SEditorViewport> SNiagaraVolumeTextureViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает SharedThis(this)
```

<a id="sym-381885"></a>

## SNiagaraVolumeTextureViewport::GetExtenders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 354 · function

```
TSharedPtr<FExtender> SNiagaraVolumeTextureViewport::GetExtenders() const
```

AST · строки 354–358

```
356 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
357 Возвращает Result
```

<a id="sym-381886"></a>

## SNiagaraVolumeTextureViewport::OnFloatingButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 360 · function

```
void SNiagaraVolumeTextureViewport::OnFloatingButtonClicked()
```

AST · строки 360–362

```
361 Пустое тело функции.
```

<a id="sym-381887"></a>

## SNiagaraVolumeTextureViewport::SetTemperatureMask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 364 · function

```
void SNiagaraVolumeTextureViewport::SetTemperatureMask(ENiagaraRenderTargetVolumeVisualizerMask NewMask)
```

AST · строки 364–385

```
366 Если (PreviewComponent)
368   Если (UMaterial* CurrentMat = Cast<UMaterial>(PreviewComponent->OverrideMaterials[0]))
370     Объявляет — UMaterial *DuplicateMat = DuplicateObject<UMaterial>(CurrentMat, PreviewComponent.Get());
371     Объявляет — FGuid ExprGuid;
372     Вызывает DuplicateMat->SetStaticComponentMaskParameterValueEditorOnly("Temperature Mask", NewMask == ENiagaraRenderTargetVolumeVisualizerMask::R, NewMask == ENiagaraRenderTargetVolumeVisualizerMask::G, NewMask == ENiagaraRenderTargetVolumeVisualizerMask::B, NewMask == ENiagaraRenderTargetVolumeVisualizerMask::A, ExprGuid)
378     Записывает в PreviewComponent->OverrideMaterials[0] значение DuplicateMat
379     Вызывает PreviewComponent->ConditionalPostLoad()
380     Вызывает SetDensityScale(DensityScale)
381     Вызывает PreviewComponent->MarkRenderStateDirty()
382     Записывает в TemparatureMask значение NewMask
```

<a id="sym-381888"></a>

## SNiagaraVolumeTextureViewport::SetDensityScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 387 · function

```
void SNiagaraVolumeTextureViewport::SetDensityScale(float NewValue)
```

AST · строки 387–394

```
389 Записывает в DensityScale значение NewValue
390 Если (PreviewComponent && PreviewComponent->MaterialInstanceDynamic)
392   Вызывает PreviewComponent->MaterialInstanceDynamic->SetScalarParameterValue("Density Scale", NewValue)
```

<a id="sym-381889"></a>

## SNiagaraVolumeTextureViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 396 · function

```
TSharedRef<FEditorViewportClient> SNiagaraVolumeTextureViewport::MakeEditorViewportClient()
```

AST · строки 396–413

```
398 Записывает в ViewportClient значение MakeShareable( new FNiagaraVolumeTextureViewportClient(*AdvancedPreviewScene.Get(), SharedThis(this)) )
400 Вызывает ViewportClient->SetViewLocation( FVector::ZeroVector )
401 Вызывает ViewportClient->SetViewRotation( FRotator(0.0f, 90.0f, 0.0f) )
402 Вызывает ViewportClient->SetViewLocationForOrbiting( FVector::ZeroVector, 750.0f )
403 Вызывает ViewportClient->SetCameraSpeedSettings(FEditorViewportCameraSpeedSettings(0.33f))
404 Записывает в ViewportClient->bSetListenerPosition значение false
405 Вызывает ViewportClient->SetShowGrid()
406 Записывает в ViewportClient->ExposureSettings.bFixed значение true
408 Вызывает ViewportClient->SetRealtime(true)
409 Вызывает ViewportClient->SetGameView(false)
410 Вызывает ViewportClient->VisibilityDelegate.BindSP( this, &SNiagaraVolumeTextureViewport::IsVisible )
412 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-381890"></a>

## SNiagaraVolumeTextureViewport::OnGetViewportContentVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 415 · function

```
EVisibility SNiagaraVolumeTextureViewport::OnGetViewportContentVisibility() const
```

AST · строки 415–423

```
417 Объявляет — EVisibility BaseVisibility = SEditorViewport::OnGetViewportContentVisibility();
418 Если (BaseVisibility != EVisibility::Visible)
420   Возвращает BaseVisibility
422 Возвращает IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-381891"></a>

## SNiagaraVolumeTextureViewport::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 425 · function

```
void SNiagaraVolumeTextureViewport::BindCommands()
```

AST · строки 425–429

```
427 Вызывает SEditorViewport::BindCommands()
428 Вызывает CommandList->UnmapAction(FEditorViewportCommands::Get().CycleTransformGizmos)
```

<a id="sym-381892"></a>

## SNiagaraVolumeTextureViewport::OnFocusViewportToSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.cpp, строка 431 · function

```
void SNiagaraVolumeTextureViewport::OnFocusViewportToSelection()
```

AST · строки 431–437

```
433 Если (PreviewComponent)
435   Вызывает ViewportClient->FocusViewportOnBox(PreviewComponent->Bounds.GetBox(), true)
```

<a id="sym-381893"></a>

## FNiagaraRenderTargetVolumeSimCacheVisualizer::~FNiagaraRenderTargetVolumeSimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.h, строка 19 · prototype

```
FNiagaraRenderTargetVolumeSimCacheVisualizer::~FNiagaraRenderTargetVolumeSimCacheVisualizer()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-381894"></a>

## FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraRenderTargetVolumeSimCacheVisualizer.h, строка 21 · prototype

```
TSharedPtr<SWidget> FNiagaraRenderTargetVolumeSimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381865)

<a id="sym-381895"></a>

## NDISimpleCounterSimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.cpp, строка 23 · function

```
NDISimpleCounterSimCacheVisualizer::SSimCacheView::SLATE_BEGIN_ARGS(SSimCacheView)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-381896"></a>

## NDISimpleCounterSimCacheVisualizer::SSimCacheView::~SSimCacheView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.cpp, строка 27 · function

```
SLATE_END_ARGS () NDISimpleCounterSimCacheVisualizer::SSimCacheView::~SSimCacheView()
```

AST · строки 27–30

```
29 Вызывает ViewModel->OnViewDataChanged().RemoveAll(this)
```

<a id="sym-381897"></a>

## NDISimpleCounterSimCacheVisualizer::SSimCacheView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.cpp, строка 32 · function

```
void NDISimpleCounterSimCacheVisualizer::SSimCacheView::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraSimCacheViewModel> InViewModel,const UNDISimpleCounterSimCacheData * InCacheData)
```

AST · строки 32–61

```
34 Записывает в ViewModel значение InViewModel
35 Вызывает CacheData.Reset(InCacheData)
37 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &SSimCacheView::GetCpuInformation) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &SSimCacheView::GetGpuInformation) ] ] ]
```

<a id="sym-381898"></a>

## NDISimpleCounterSimCacheVisualizer::SSimCacheView::GetValueText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.cpp, строка 63 · function

```
FText NDISimpleCounterSimCacheVisualizer::SSimCacheView::GetValueText(int32 DataOffset) const
```

AST · строки 63–74

```
65 Объявляет — FText DataValue;
66 Если (CacheData->Values.IsValidIndex(DataOffset))
68   Возвращает FText::AsNumber(CacheData->Values[DataOffset])
70 Иначе
72   Возвращает LOCTEXT("DataInvalid", "Invalid")
```

<a id="sym-381899"></a>

## NDISimpleCounterSimCacheVisualizer::SSimCacheView::GetCpuInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.cpp, строка 76 · function

```
FText NDISimpleCounterSimCacheVisualizer::SSimCacheView::GetCpuInformation() const
```

AST · строки 76–81

```
78 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
79 Объявляет — const int32 DataOffset = FrameIndex * 2;
80 Возвращает FText::Format(LOCTEXT("CpuDataFormat", "CPU Visibile Value = {0}"), GetValueText(DataOffset + 0))
```

<a id="sym-381900"></a>

## NDISimpleCounterSimCacheVisualizer::SSimCacheView::GetGpuInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.cpp, строка 83 · function

```
FText NDISimpleCounterSimCacheVisualizer::SSimCacheView::GetGpuInformation() const
```

AST · строки 83–88

```
85 Объявляет — const int32 FrameIndex = ViewModel->GetFrameIndex();
86 Объявляет — const int32 DataOffset = FrameIndex * 2;
87 Возвращает FText::Format(LOCTEXT("GpuDataFormat", "GPU Visibile Value = {0}"), GetValueText(DataOffset + 1))
```

<a id="sym-381901"></a>

## FNiagaraSimpleCounterSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.cpp, строка 99 · function

```
TSharedPtr<SWidget> FNiagaraSimpleCounterSimCacheVisualizer::CreateWidgetFor(const UObject * InCachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

AST · строки 99–108

```
101 Объявляет — using namespace NDISimpleCounterSimCacheVisualizer;
103 Если (const UNDISimpleCounterSimCacheData* CachedData = Cast<const UNDISimpleCounterSimCacheData>(InCachedData))
105   Возвращает SNew(SSimCacheView, ViewModel, CachedData)
107 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-381902"></a>

## FNiagaraSimpleCounterSimCacheVisualizer::FNiagaraSimpleCounterSimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.h, строка 14 · function

```
FNiagaraSimpleCounterSimCacheVisualizer::FNiagaraSimpleCounterSimCacheVisualizer()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-381903"></a>

## FNiagaraSimpleCounterSimCacheVisualizer::~FNiagaraSimpleCounterSimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.h, строка 15 · prototype

```
FNiagaraSimpleCounterSimCacheVisualizer::~FNiagaraSimpleCounterSimCacheVisualizer()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-381904"></a>

## FNiagaraSimpleCounterSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/SimCache/NiagaraSimpleCounterSimCacheVisualizer.h, строка 17 · prototype

```
TSharedPtr<SWidget> FNiagaraSimpleCounterSimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0382.md#sym-381901)

<a id="sym-381905"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.cpp, строка 23 · function

```
FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters()
```

AST · строки 23–33

```
25 Вызывает ParameterIndexMap.Add(FName("Parameter0"), 0)
26 Вызывает ParameterIndexMap.Add(FName("Parameter1"), 1)
27 Вызывает ParameterIndexMap.Add(FName("Parameter2"), 2)
28 Вызывает ParameterIndexMap.Add(FName("Parameter3"), 3)
29 Вызывает ParameterChannelMap.Add(FName("XChannelDistribution"), 0)
30 Вызывает ParameterChannelMap.Add(FName("YChannelDistribution"), 1)
31 Вызывает ParameterChannelMap.Add(FName("ZChannelDistribution"), 2)
32 Вызывает ParameterChannelMap.Add(FName("WChannelDistribution"), 3)
```

<a id="sym-381906"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.cpp, строка 35 · function

```
TSharedRef<FNiagaraStackObjectPropertyCustomization> FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::MakeInstance()
```

AST · строки 35–38

```
37 Возвращает MakeShared<FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters>()
```

<a id="sym-381907"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateNameWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.cpp, строка 40 · function

```
TOptional<TSharedPtr<SWidget>> FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateNameWidget(UNiagaraStackPropertyRow * StackPropertyRow) const
```

AST · строки 40–74

```
42 Объявляет — TSharedRef<FDetailTreeNode> DetailTreeNode = StaticCastSharedRef<FDetailTreeNode>(StackPropertyRow->GetDetailTreeNode());
44 Объявляет — int32 ParameterIndex = INDEX_NONE;
45 Объявляет — int32 ParameterChannel = INDEX_NONE;
46 Вызывает GetParameterIndexAndChannel(DetailTreeNode, ParameterIndex, ParameterChannel)
48 Если (ParameterIndex == INDEX_NONE || ParameterChannel == INDEX_NONE)
50   Возвращает TOptional<TSharedPtr<SWidget>>()
53 Объявляет — TWeakPtr<FDetailTreeNode> ParentNode = DetailTreeNode->GetParentNode();
54 Объявляет — TSharedPtr<IDetailPropertyRow> PropertyRow = DetailTreeNode->GetRow();
56 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = StackPropertyRow->GetSystemViewModel();
57 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = SystemViewModel->GetEmitterHandleViewModelForEmitter(StackPropertyRow->GetEmitterViewModel()->GetEmitter());
59 Объявляет — TOptional<FText> DisplayName = TryGetDisplayNameForDynamicMaterialParameter(EmitterHandleViewModel, ParameterIndex, ParameterChannel);
61 Если (DisplayName.IsSet())
63   Объявляет — TOptional<float> MaterialDefault = TryGetDefaultValueForDynamicMaterialParameter(EmitterHandleViewModel, ParameterIndex, ParameterChannel);
65   Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .Text(DisplayName.GetValue()) .ToolTipText(MaterialDefault.IsSet() ? FText::FormatOrdered(LOCTEXT("MaterialDefaultTooltipFormat", "Material Default: {0}"), FText::AsNumber(MaterialDefault.GetValue())) : FText::GetEmpty());
70   Возвращает Widget
73 Возвращает TOptional<TSharedPtr<SWidget>>()
```

<a id="sym-381908"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::TryGetDisplayNameForDynamicMaterialParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.cpp, строка 76 · function

```
TOptional<FText> FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::TryGetDisplayNameForDynamicMaterialParameter(TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel,int32 ParameterIndex,int32 ParameterChannel) const
```

AST · строки 76–190

```
78 Объявляет — UNiagaraStatelessEmitter* OwningStatelessEmitter = EmitterHandleViewModel->GetEmitterHandle()->GetStatelessEmitter();
79 Объявляет — FNiagaraEmitterInstance* ThisEmitterInstance = EmitterHandleViewModel->GetEmitterViewModel()->GetSimulation().Pin().Get();
80 Объявляет — TArray<UMaterial*> Materials = NiagaraDynamicMaterialParameterUtils::GetMaterialsFromRenderers(OwningStatelessEmitter->GetRenderers(), ThisEmitterInstance);
82 Объявляет — TMap<UMaterialExpressionDynamicParameter*, TStaticBitArray<4>> DynamicParameterExpressionToOutputMaskMap;
83 Объявляет — TArray<FExpressionInput*> ExpressionInputsToProcess;
86 Перебор — for (UMaterial* Material : Materials)
88   Если (Material == nullptr)
90     Переходит к следующей итерации — continue;
93   Цикл — for (int32 MaterialPropertyIndex = 0; MaterialPropertyIndex < MP_MAX; ++MaterialPropertyIndex)
95     Объявляет — FExpressionInput* ExpressionInput = Material->GetExpressionInputForProperty(EMaterialProperty(MaterialPropertyIndex));
96     Если (ExpressionInput != nullptr)
98       Вызывает ExpressionInputsToProcess.Add(ExpressionInput)
102   Объявляет — TArray<UMaterialExpression*> Expressions;
103   Вызывает Material->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpression>(Expressions)
104   Перебор — for (UMaterialExpression* Expression : Expressions)
106     Цикл — for (FExpressionInputIterator It{ Expression}; It; ++It)
108       Вызывает ExpressionInputsToProcess.Push(It.Input)
114 Объявляет — bool bAnyDynamicParametersFound = false;
115 Перебор — for (FExpressionInput* ExpressionInput : ExpressionInputsToProcess)
117   Если (ExpressionInput->Expression == nullptr)
119     Переходит к следующей итерации — continue;
122   Объявляет — UMaterialExpressionDynamicParameter* DynamicParameterExpression = Cast<UMaterialExpressionDynamicParameter>(ExpressionInput->Expression);
123   Если (DynamicParameterExpression == nullptr)
125     Переходит к следующей итерации — continue;
128   Записывает в bAnyDynamicParametersFound значение true
130   Вызывает GetChannelUsedBitMask(ExpressionInput, DynamicParameterExpressionToOutputMaskMap.FindOrAdd(DynamicParameterExpression))
133 Объявляет — FName ParameterName = NAME_None;
134 Объявляет — bool bMultipleNamesFound = false;
135 Объявляет — TOptional<bool> bIsParameterUsed;
136 Цикл — for (auto It = DynamicParameterExpressionToOutputMaskMap.CreateConstIterator(); It; ++It)
138   Объявляет — UMaterialExpressionDynamicParameter* ExpressionDynamicParameter = It.Key();
139   Объявляет — const TStaticBitArray<4>& ExpressionOutputMask = It.Value();
141   Если (ExpressionDynamicParameter->ParameterIndex != ParameterIndex)
143     Переходит к следующей итерации — continue;
146   Объявляет — const FExpressionOutput& Output = ExpressionDynamicParameter->GetOutputs()[ParameterChannel];
147   Если (ParameterName == NAME_None)
150     Записывает в ParameterName значение Output.OutputName
152     Если (bIsParameterUsed.IsSet() == false)
154       Записывает в bIsParameterUsed значение ExpressionOutputMask[ParameterChannel]
158   Иначе
158     Если (ParameterName != Output.OutputName)
160       Записывает в bMultipleNamesFound значение true
165 Если (bAnyDynamicParametersFound == false)
167   Возвращает FText::FromString("(No material found using dynamic params)")
169 Иначе
169   Если (ParameterName != NAME_None)
171     Если (bMultipleNamesFound == false && bIsParameterUsed.IsSet())
173       Объявляет — FText ParameterNameAsText = FText::FromName(ParameterName);
174       Если (bIsParameterUsed.GetValue() == true)
176         Возвращает ParameterNameAsText
178       Иначе
180         Возвращает FText::FormatOrdered(FText::FromString("{0} - {1}"), ParameterNameAsText, FText::FromString("Unused in Material"))
183     Иначе
185       Возвращает FText::FromString(ParameterName.ToString() + TEXT(" (Multiple Aliases Found)"))
189 Возвращает TOptional<FText>()
```

<a id="sym-381909"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::TryGetDefaultValueForDynamicMaterialParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.cpp, строка 192 · function

```
TOptional<float> FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::TryGetDefaultValueForDynamicMaterialParameter(TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel,int32 ParameterIndex,int32 ParameterChannel) const
```

AST · строки 192–198

```
194 Объявляет — UNiagaraStatelessEmitter* OwningStatelessEmitter = EmitterHandleViewModel->GetEmitterHandle()->GetStatelessEmitter();
195 Объявляет — FNiagaraEmitterInstance* ThisEmitterInstance = EmitterHandleViewModel->GetEmitterViewModel()->GetSimulation().Pin().Get();
196 Объявляет — TArray<UMaterial*> Materials = NiagaraDynamicMaterialParameterUtils::GetMaterialsFromRenderers(OwningStatelessEmitter->GetRenderers(), ThisEmitterInstance);
197 Возвращает NiagaraDynamicMaterialParameterUtils::GetDynamicParameterDefaultValue(Materials, ParameterIndex, ParameterChannel)
```

<a id="sym-381910"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.cpp, строка 200 · function

```
void FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateContextMenuActions(UNiagaraStackPropertyRow * StackPropertyRow,FMenuBuilder & MenuBuilder) const
```

AST · строки 200–294

```
202 Вызывает Super::GenerateContextMenuActions(StackPropertyRow, MenuBuilder)
204 Объявляет — TSharedRef<FDetailTreeNode> DetailTreeNode = StaticCastSharedRef<FDetailTreeNode>(StackPropertyRow->GetDetailTreeNode());
206 Объявляет — int32 ParameterIndex = INDEX_NONE;
207 Объявляет — int32 ParameterChannel = INDEX_NONE;
208 Вызывает GetParameterIndexAndChannel(DetailTreeNode, ParameterIndex, ParameterChannel)
210 Если (ParameterIndex == INDEX_NONE || ParameterChannel == INDEX_NONE)
212   Завершает вызов без значения
215 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = StackPropertyRow->GetSystemViewModel();
216 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = SystemViewModel->GetEmitterHandleViewModelForEmitter(StackPropertyRow->GetEmitterViewModel()->GetEmitter());
218 Объявляет — TOptional<float> MaterialDefault = TryGetDefaultValueForDynamicMaterialParameter(EmitterHandleViewModel, ParameterIndex, ParameterChannel);
219 Если (!MaterialDefault.IsSet())
221   Завершает вызов без значения
224 Объявляет — const float DefaultValue = MaterialDefault.GetValue();
225 Объявляет — TWeakObjectPtr<UNiagaraStackPropertyRow> WeakPropertyRow(StackPropertyRow);
227 Объявляет — FUIAction SetToDefaultAction( FExecuteAction::CreateLambda([WeakPropertyRow, ParameterIndex, ParameterChannel, DefaultValue]() { UNiagaraStackPropertyRow* PropertyRow = WeakPropertyRow.Get(); if (PropertyRow == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = PropertyRow->GetDetailTreeNode()->CreatePropertyHandle(); if (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle()) { return; } TArray<UObject*> OuterObjects; PropertyHandle->GetOuterObjects(OuterObjects); for (UObject* OuterObject : OuterObjects) { UNiagaraStatelessModule_DynamicMaterialParameters* Module = Cast<UNiagaraStatelessModule_DynamicMaterialParameters>(OuterObject); if (Module == nullptr) { continue; } FNiagaraStatelessDynamicParameterSet* ParameterSet = nullptr; switch (ParameterIndex) { case 0: ParameterSet = &Module->Parameter0; break; case 1: ParameterSet = &Module->Parameter1; break; case 2: ParameterSet = &Module->Parameter2; break; case 3: ParameterSet = &Module->Parameter3; break; default: break; } if (ParameterSet == nullptr) { continue; } FNiagaraDistributionFloat* Distribution = nullptr; switch (ParameterChannel) { case 0: Distribution = &ParameterSet->XChannelDistribution; break; case 1: Distribution = &ParameterSet->YChannelDistribution; break; case 2: Distribution = &ParameterSet->ZChannelDistribution; break; case 3: Distribution = &ParameterSet->WChannelDistribution; break; default: break; } if (Distribution != nullptr) { FScopedTransaction Transaction(LOCTEXT("SetToMaterialDefault", "Set Channel to Material Default")); PropertyHandle->NotifyPreChange(); Distribution->InitConstant(DefaultValue); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); } } }) );
289 Вызывает MenuBuilder.AddMenuEntry( FText::FormatOrdered(LOCTEXT("SetMaterialDefaultFormat", "Set to Material Default ({0})"), FText::AsNumber(DefaultValue)), LOCTEXT("SetMaterialDefaultFormatTooltip", "Sets the channel constant to the default value defined in the material's Dynamic Parameter node"), FSlateIcon(), SetToDefaultAction)
```

<a id="sym-381911"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateContextMenuActions::__anonce419deb0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.cpp, строка 229 · function

```
FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateContextMenuActions::__anonce419deb0102()
```

Лямбда AST · строки 229–286

```
228 Захват лямбды — [WeakPropertyRow, ParameterIndex, ParameterChannel, DefaultValue]
230 Объявляет — UNiagaraStackPropertyRow* PropertyRow = WeakPropertyRow.Get();
231 Если (PropertyRow == nullptr)
233   Завершает вызов без значения
236 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyRow->GetDetailTreeNode()->CreatePropertyHandle();
237 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
239   Завершает вызов без значения
242 Объявляет — TArray<UObject*> OuterObjects;
243 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
245 Перебор — for (UObject* OuterObject : OuterObjects)
247   Объявляет — UNiagaraStatelessModule_DynamicMaterialParameters* Module = Cast<UNiagaraStatelessModule_DynamicMaterialParameters>(OuterObject);
248   Если (Module == nullptr)
250     Переходит к следующей итерации — continue;
253   Объявляет — FNiagaraStatelessDynamicParameterSet* ParameterSet = nullptr;
254   Выбор ветви — switch (ParameterIndex)
256     Ветка 0
256       Записывает в ParameterSet значение &Module->Parameter0
256       Выходит из ближайшего цикла или switch — break;
257     Ветка 1
257       Записывает в ParameterSet значение &Module->Parameter1
257       Выходит из ближайшего цикла или switch — break;
258     Ветка 2
258       Записывает в ParameterSet значение &Module->Parameter2
258       Выходит из ближайшего цикла или switch — break;
259     Ветка 3
259       Записывает в ParameterSet значение &Module->Parameter3
259       Выходит из ближайшего цикла или switch — break;
260     Ветка default
260       Выходит из ближайшего цикла или switch — break;
263   Если (ParameterSet == nullptr)
265     Переходит к следующей итерации — continue;
268   Объявляет — FNiagaraDistributionFloat* Distribution = nullptr;
269   Выбор ветви — switch (ParameterChannel)
271     Ветка 0
271       Записывает в Distribution значение &ParameterSet->XChannelDistribution
271       Выходит из ближайшего цикла или switch — break;
272     Ветка 1
272       Записывает в Distribution значение &ParameterSet->YChannelDistribution
272       Выходит из ближайшего цикла или switch — break;
273     Ветка 2
273       Записывает в Distribution значение &ParameterSet->ZChannelDistribution
273       Выходит из ближайшего цикла или switch — break;
274     Ветка 3
274       Записывает в Distribution значение &ParameterSet->WChannelDistribution
274       Выходит из ближайшего цикла или switch — break;
275     Ветка default
275       Выходит из ближайшего цикла или switch — break;
278   Если (Distribution != nullptr)
280     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetToMaterialDefault", "Set Channel to Material Default"));
281     Вызывает PropertyHandle->NotifyPreChange()
282     Вызывает Distribution->InitConstant(DefaultValue)
283     Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-381912"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GetChannelUsedBitMask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.cpp, строка 296 · function

```
void FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GetChannelUsedBitMask(FExpressionInput * Input,TStaticBitArray<4> & ChannelUsedMask) const
```

AST · строки 296–329

```
298 Если (Input->Expression)
300   Объявляет — TArray<FExpressionOutput>& Outputs = Input->Expression->GetOutputs();
302   Если (Outputs.Num() > 0)
304     Объявляет — const bool bOutputIndexIsValid = Outputs.IsValidIndex(Input->OutputIndex) // Attempt to handle legacy connections before OutputIndex was used that had a mask && (Input->OutputIndex != 0 || Input->Mask == 0);
308     Цикл — for (int32 OutputIndex=0; OutputIndex < Outputs.Num(); ++OutputIndex)
310       Объявляет — const FExpressionOutput& Output = Outputs[OutputIndex];
312       Если ((bOutputIndexIsValid && OutputIndex == Input->OutputIndex) || (!bOutputIndexIsValid && Output.Mask == Input->Mask && Output.MaskR == Input->MaskR && Output.MaskG == Input->MaskG && Output.MaskB == Input->MaskB && Output.MaskA == Input->MaskA))
320         Записывает в ChannelUsedMask[0] значение ChannelUsedMask[0] || (Input->MaskR != 0)
321         Записывает в ChannelUsedMask[1] значение ChannelUsedMask[1] || (Input->MaskG != 0)
322         Записывает в ChannelUsedMask[2] значение ChannelUsedMask[2] || (Input->MaskB != 0)
323         Записывает в ChannelUsedMask[3] значение ChannelUsedMask[3] || (Input->MaskA != 0)
324         Завершает вызов без значения
```

<a id="sym-381913"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GetParameterIndexAndChannel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.cpp, строка 332 · function

```
void FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GetParameterIndexAndChannel(TSharedRef<FDetailTreeNode> DetailTreeNode,int32 & OutParameterIndex,int32 & OutParameterChannel) const
```

AST · строки 332–351

```
334 Записывает в OutParameterIndex значение INDEX_NONE
335 Записывает в OutParameterChannel значение INDEX_NONE
337 Объявляет — FName NodeName = DetailTreeNode->GetNodeName();
339 Если (ParameterChannelMap.Contains(NodeName))
341   Записывает в OutParameterChannel значение ParameterChannelMap[NodeName]
343   Объявляет — TSharedPtr<FDetailTreeNode> ParentTreeNode = DetailTreeNode->GetParentNode().Pin();
344   Объявляет — FName ParentNodeName = ParentTreeNode->GetNodeName();
346   Если (ensure(ParameterIndexMap.Contains(ParentNodeName)))
348     Записывает в OutParameterIndex значение ParameterIndexMap[ParentNodeName]
```

<a id="sym-381914"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.h, строка 23 · prototype

```
UE_API FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters()
```

[Разбор связанной реализации](symbols-0382.md#sym-381905)

<a id="sym-381915"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.h, строка 25 · prototype

```
UE_API TSharedRef<FNiagaraStackObjectPropertyCustomization> FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::MakeInstance()
```

[Разбор связанной реализации](symbols-0382.md#sym-381906)

<a id="sym-381916"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateNameWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.h, строка 27 · prototype

```
UE_API TOptional<TSharedPtr<SWidget>> FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateNameWidget(UNiagaraStackPropertyRow * PropertyRow) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381907)

<a id="sym-381917"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.h, строка 28 · prototype

```
UE_API void FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GenerateContextMenuActions(UNiagaraStackPropertyRow * PropertyRow,FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381910)

<a id="sym-381918"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::TryGetDisplayNameForDynamicMaterialParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.h, строка 31 · prototype

```
UE_API TOptional<FText> FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::TryGetDisplayNameForDynamicMaterialParameter(TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel,int32 ParameterIndex,int32 ParameterChannel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381908)

<a id="sym-381919"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::TryGetDefaultValueForDynamicMaterialParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.h, строка 32 · prototype

```
UE_API TOptional<float> FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::TryGetDefaultValueForDynamicMaterialParameter(TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel,int32 ParameterIndex,int32 ParameterChannel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381909)

<a id="sym-381920"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GetChannelUsedBitMask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.h, строка 34 · prototype

```
UE_API void FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GetChannelUsedBitMask(FExpressionInput * Input,TStaticBitArray<4> & ChannelUsedMask) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381912)

<a id="sym-381921"></a>

## FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GetParameterIndexAndChannel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/Stack/NiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters.h, строка 35 · prototype

```
UE_API void FNiagaraStackObjectPropertyCustomization_StatelessModule_DynamicMaterialParameters::GetParameterIndexAndChannel(TSharedRef<FDetailTreeNode> DetailTreeNode,int32 & OutParameterIndex,int32 & OutParameterChannel) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381913)

<a id="sym-381922"></a>

## FNiagaraParameterProxy::FNiagaraParameterProxy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 30 · function

```
FNiagaraParameterProxy::FNiagaraParameterProxy(TWeakObjectPtr<UNiagaraComponent> InComponent,const FNiagaraVariableBase & InKey,const FNiagaraVariant & InValue,const FSimpleDelegate & InOnRebuild,TArray<TSharedPtr<IPropertyHandle>> InPropertyHandles)
```

AST · строки 30–38

```
32 Записывает в bResettingToDefault значение false
33 Записывает в Component значение InComponent
34 Записывает в ParameterKey значение InKey
35 Записывает в ParameterValue значение InValue
36 Записывает в OnRebuild значение InOnRebuild
37 Записывает в OverridePropertyHandles значение InPropertyHandles
```

<a id="sym-381923"></a>

## FNiagaraParameterProxy::OnPropertyResetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 40 · function

```
void FNiagaraParameterProxy::OnPropertyResetToDefault(TSharedPtr<IPropertyHandle> ResetPropertyHandle)
```

AST · строки 40–65

```
42 Объявляет — TWeakObjectPtr<UNiagaraComponent> RawComponent = GetComponent();
43 Если (RawComponent != nullptr)
45   Объявляет — FScopedTransaction ScopedTransaction(FNiagaraUserParameterNodeBuilder::ResetUserParameterTransactionText);
46   Вызывает RawComponent->Modify()
48   Записывает в bResettingToDefault значение true
50   Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : OverridePropertyHandles)
52     Вызывает PropertyHandle->NotifyPreChange()
55   Вызывает RawComponent->RemoveParameterOverride(ParameterKey)
57   Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : OverridePropertyHandles)
59     Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
62   Вызывает OnRebuild.ExecuteIfBound()
63   Записывает в bResettingToDefault значение false
```

<a id="sym-381924"></a>

## FNiagaraParameterProxy::OnObjectAssetResetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 67 · function

```
void FNiagaraParameterProxy::OnObjectAssetResetToDefault()
```

Передаёт управление OnPropertyResetToDefault с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает OnPropertyResetToDefault(nullptr)
```

<a id="sym-381925"></a>

## FNiagaraParameterProxy::IsPropertyResetToDefaultVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 72 · function

```
bool FNiagaraParameterProxy::IsPropertyResetToDefaultVisible(TSharedPtr<IPropertyHandle> ResetPropertyHandle) const
```

AST · строки 72–81

```
74 Объявляет — TWeakObjectPtr<UNiagaraComponent> RawComponent = GetComponent();
75 Если (RawComponent.IsValid())
77   Объявляет — bool bHasParameterOverride = RawComponent->HasParameterOverride(ParameterKey);
78   Возвращает bHasParameterOverride
80 Возвращает false
```

<a id="sym-381926"></a>

## FNiagaraParameterProxy::IsObjectAssetResetToDefaultVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 83 · function

```
bool FNiagaraParameterProxy::IsObjectAssetResetToDefaultVisible() const
```

Возвращает результат IsPropertyResetToDefaultVisible с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает IsPropertyResetToDefaultVisible(nullptr)
```

<a id="sym-381927"></a>

## FNiagaraParameterProxy::FindExistingOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 88 · function

```
FNiagaraVariant FNiagaraParameterProxy::FindExistingOverride() const
```

AST · строки 88–96

```
90 Объявляет — TWeakObjectPtr<UNiagaraComponent> RawComponent = GetComponent();
91 Если (RawComponent.IsValid())
93   Возвращает RawComponent->FindParameterOverride(ParameterKey)
95 Возвращает FNiagaraVariant()
```

<a id="sym-381928"></a>

## FNiagaraParameterProxy::OnParameterPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 98 · function

```
void FNiagaraParameterProxy::OnParameterPreChange()
```

AST · строки 98–110

```
100 Объявляет — TWeakObjectPtr<UNiagaraComponent> RawComponent = GetComponent();
101 Если (RawComponent.IsValid())
103   Вызывает RawComponent->Modify()
105   Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : OverridePropertyHandles)
107     Вызывает PropertyHandle->NotifyPreChange()
```

<a id="sym-381929"></a>

## FNiagaraParameterProxy::OnParameterEditorValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 113 · function

```
void FNiagaraParameterProxy::OnParameterEditorValueChanged()
```

AST · строки 113–151

```
115 Если (!ensure(DisplayData.IsValid() && DisplayDataPropertyHandle.IsValid()))
117   Завершает вызов без значения
120 Объявляет — TSharedRef<FStructOnScope> ParameterEditorData = MakeShared<FStructOnScope>(ParameterKey.GetType().GetStruct());
121 Вызывает ParameterEditor->UpdateStructFromInternalValue(ParameterEditorData)
123 Если (GIsTransacting)
126   Завершает вызов без значения
129 Объявляет — FScopedTransaction ScopedTransaction(FNiagaraUserParameterNodeBuilder::ChangedUserParameterTransactionText);
131 Объявляет — bool bCancelTransaction = true;
133 Если (FMemory::Memcmp(DisplayData->GetStructMemory(), ParameterEditorData->GetStructMemory(), ParameterKey.GetType().GetSize()) != 0)
135   Записывает в bCancelTransaction значение false
136   Вызывает Component->Modify()
139 Вызывает ParameterValue.SetBytes(ParameterEditorData->GetStructMemory(), ParameterKey.GetType().GetSize())
141 Вызывает DisplayDataPropertyHandle->NotifyPreChange()
142 Вызывает ParameterEditor->UpdateStructFromInternalValue(DisplayData.ToSharedRef())
144 Вызывает DisplayDataPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
145 Вызывает DisplayDataPropertyHandle->NotifyFinishedChangingProperties()
147 Если (bCancelTransaction == true)
149   Вызывает ScopedTransaction.Cancel()
```

<a id="sym-381930"></a>

## FNiagaraParameterProxy::OnParameterPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 153 · function

```
void FNiagaraParameterProxy::OnParameterPostChange(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 153–182

```
155 Если (bResettingToDefault)
157   Завершает вызов без значения
160 Объявляет — TWeakObjectPtr<UNiagaraComponent> RawComponent = GetComponent();
161 Если (RawComponent.IsValid())
164   Если (DisplayData.IsValid())
166     Если (ParameterEditor.IsValid())
169       Вызывает ParameterEditor->UpdateInternalValueFromStruct(DisplayData.ToSharedRef())
172     Вызывает ParameterValue.SetBytes(DisplayData->GetStructMemory(), ParameterValue.GetNumBytes())
175   Вызывает RawComponent->SetParameterOverride(ParameterKey, ParameterValue)
177   Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : OverridePropertyHandles)
179     Вызывает PropertyHandle->NotifyPostChange(PropertyChangedEvent.ChangeType)
```

<a id="sym-381931"></a>

## FNiagaraParameterProxy::OnAssetSelectedFromPicker

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 184 · function

```
void FNiagaraParameterProxy::OnAssetSelectedFromPicker(const FAssetData & InAssetData)
```

AST · строки 184–203

```
186 Объявляет — TWeakObjectPtr<UNiagaraComponent> RawComponent = GetComponent();
188 Если (RawComponent.IsValid())
190   Объявляет — UObject* Asset = InAssetData.GetAsset();
191   Если (Asset == nullptr || Asset->GetClass()->IsChildOf(ParameterKey.GetType().GetClass()))
193     Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ChangeAsset", "Change asset"));
194     Вызывает RawComponent->Modify()
195     Вызывает RawComponent->SetParameterOverride(ParameterKey, FNiagaraVariant(Asset))
197     Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : OverridePropertyHandles)
199       Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-381932"></a>

## FNiagaraParameterProxy::GetCurrentAssetPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 205 · function

```
FString FNiagaraParameterProxy::GetCurrentAssetPath() const
```

AST · строки 205–231

```
207 Объявляет — TObjectPtr<UObject> CurrentObject = nullptr;
209 Объявляет — TWeakObjectPtr<UNiagaraComponent> RawComponent = GetComponent();
211 Если (RawComponent.IsValid())
213   Объявляет — FNiagaraVariant CurrentValue = FindExistingOverride();
214   Если (CurrentValue.IsValid())
216     Записывает в CurrentObject значение CurrentValue.GetUObject()
218   Иначе
221     Объявляет — UNiagaraSystem* System = RawComponent->GetAsset();
222     Если (System != nullptr)
224       Объявляет — FNiagaraUserRedirectionParameterStore& AssetParamStore = System->GetExposedParameters();
225       Записывает в CurrentObject значение AssetParamStore.GetUObject(ParameterKey)
230 Возвращает CurrentObject != nullptr ? CurrentObject.GetPathName() : FString()
```

<a id="sym-381933"></a>

## FNiagaraParameterProxy::SetParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 233 · function

```
void FNiagaraParameterProxy::SetParameterEditor(TSharedRef<SNiagaraParameterEditor> InParameterEditor)
```

Выполняет присваивание ParameterEditor из InParameterEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в ParameterEditor значение InParameterEditor
```

<a id="sym-381934"></a>

## FNiagaraParameterProxy::SetDisplayData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 238 · function

```
void FNiagaraParameterProxy::SetDisplayData(TSharedRef<FStructOnScope> InDisplayData)
```

Выполняет присваивание DisplayData из InDisplayData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в DisplayData значение InDisplayData
```

<a id="sym-381935"></a>

## FNiagaraParameterProxy::SetDisplayDataPropertyHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 243 · function

```
void FNiagaraParameterProxy::SetDisplayDataPropertyHandle(TSharedPtr<IPropertyHandle> InDisplayDataPropertyHandle)
```

Выполняет присваивание DisplayDataPropertyHandle из InDisplayDataPropertyHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в DisplayDataPropertyHandle значение InDisplayDataPropertyHandle
```

<a id="sym-381936"></a>

## FNiagaraParameterProxy::Key

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 248 · function

```
const FNiagaraVariableBase & FNiagaraParameterProxy::Key() const
```

Границы Ctags · строки 248–248

```
248 Возвращает ParameterKey
```

<a id="sym-381937"></a>

## FNiagaraParameterProxy::Value

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 249 · function

```
FNiagaraVariant & FNiagaraParameterProxy::Value()
```

Границы Ctags · строки 249–249

```
249 Возвращает ParameterValue
```

<a id="sym-381938"></a>

## FNiagaraParameterProxy::GetComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 251 · function

```
TWeakObjectPtr<UNiagaraComponent> FNiagaraParameterProxy::GetComponent() const
```

AST · строки 251–251

```
251 Возвращает Component
```

<a id="sym-381939"></a>

## FNiagaraComponentUserParametersNodeBuilder::FNiagaraComponentUserParametersNodeBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 265 · function

```
FNiagaraComponentUserParametersNodeBuilder::FNiagaraComponentUserParametersNodeBuilder(UNiagaraComponent * InComponent,TArray<TSharedPtr<IPropertyHandle>> InOverridePropertyHandles,FName InCustomBuilderRowName)
```

AST · строки 265–272

```
267 Записывает в OverridePropertyHandles значение InOverridePropertyHandles
268 Записывает в CustomBuilderRowName значение InCustomBuilderRowName
270 Записывает в Component значение InComponent
271 Записывает в bDelegatesInitialized значение false
```

<a id="sym-381940"></a>

## FNiagaraComponentUserParametersNodeBuilder::~FNiagaraComponentUserParametersNodeBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 274 · function

```
FNiagaraComponentUserParametersNodeBuilder::~FNiagaraComponentUserParametersNodeBuilder()
```

AST · строки 274–290

```
276 Если (Component.IsValid() && bDelegatesInitialized)
278   Вызывает Component->OnSynchronizedWithAssetParameters().RemoveAll(this)
279   Вызывает Component->GetOverrideParameters().RemoveAllOnChangedHandlers(this)
281   Если (UNiagaraSystem* System = Component->GetAsset())
283     Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = TNiagaraViewModelManager<UNiagaraSystem, FNiagaraSystemViewModel>::GetExistingViewModelForObject(System);
284     Если (SystemViewModel.IsValid() && SystemViewModel->GetUserParametersHierarchyViewModel())
286       Вызывает SystemViewModel->GetUserParametersHierarchyViewModel()->GetOnHierarchyChangedDelegate().RemoveAll(this)
```

<a id="sym-381941"></a>

## FNiagaraComponentUserParametersNodeBuilder::GenerateChildContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 292 · function

```
void FNiagaraComponentUserParametersNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 292–319

```
294 Если (Component.IsValid())
296   Если (bDelegatesInitialized == false)
298     Вызывает Component->OnSynchronizedWithAssetParameters().AddSP(this, &FNiagaraComponentUserParametersNodeBuilder::Rebuild)
300     Вызывает RegisterRebuildOnHierarchyChanged()
301     Записывает в bDelegatesInitialized значение true
304   Вызывает ParameterProxies.Reset()
306   Объявляет — UNiagaraSystem* SystemAsset = Component->GetAsset();
307   Если (SystemAsset == nullptr)
309     Завершает вызов без значения
312   Объявляет — TArray<FNiagaraVariable> UserParameters;
313   Вызывает SystemAsset->GetExposedParameters().GetUserParameters(UserParameters)
315   Вызывает ParameterProxies.Reserve(UserParameters.Num())
317   Вызывает GenerateUserParameterRows(ChildrenBuilder, *Cast<UNiagaraSystemEditorData>(SystemAsset->GetEditorData())->UserParameterHierarchy.Get())
```

<a id="sym-381942"></a>

## FNiagaraComponentUserParametersNodeBuilder::GetCurrentParameterValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 321 · function

```
FNiagaraVariant FNiagaraComponentUserParametersNodeBuilder::GetCurrentParameterValue(const FNiagaraVariableBase & UserParameter) const
```

AST · строки 321–330

```
323 Объявляет — FNiagaraVariant CurrentValue = Component->GetCurrentParameterValue(UserParameter);
324 Если (CurrentValue.IsValid())
326   Возвращает CurrentValue
329 Возвращает GetParameterValueFromSystem(UserParameter, *Component->GetAsset())
```

<a id="sym-381943"></a>

## FNiagaraComponentUserParametersNodeBuilder::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 332 · function

```
UNiagaraSystem * FNiagaraComponentUserParametersNodeBuilder::GetSystem() const
```

Возвращает результат Component->GetAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает Component->GetAsset()
```

<a id="sym-381944"></a>

## FNiagaraComponentUserParametersNodeBuilder::GenerateRowForUserParameterInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 337 · function

```
void FNiagaraComponentUserParametersNodeBuilder::GenerateRowForUserParameterInternal(IDetailChildrenBuilder & ChildrenBuilder,FNiagaraVariable UserParameter)
```

AST · строки 337–474

```
339 Объявляет — UNiagaraSystem* SystemAsset = GetSystem();
341 Если (SystemAsset == nullptr)
343   Завершает вызов без значения
346 Объявляет — FNiagaraVariable ChoppedUserParameter(UserParameter);
347 Если (UserParameter.IsInNameSpace(FNiagaraConstants::UserNamespaceString))
349   Вызывает ChoppedUserParameter.SetName(FName(UserParameter.GetName().ToString().RightChop(5)))
352 Объявляет — FNiagaraVariant CurrentParameterValue = GetCurrentParameterValue(ChoppedUserParameter);
353 Если (!CurrentParameterValue.IsValid())
355   Завершает вызов без значения
359 Если (UserParameter.IsDataInterface())
361   Записывает в CurrentParameterValue значение FNiagaraVariant(DuplicateObject(CurrentParameterValue.GetDataInterface(), Component.Get()))
364 Объявляет — TSharedPtr<FNiagaraParameterProxy> ParameterProxy = ParameterProxies.Add_GetRef(MakeShared<FNiagaraParameterProxy>(Component.Get(), UserParameter, CurrentParameterValue, OnRebuildChildren, OverridePropertyHandles));
366 Если (UserParameter.IsDataInterface())
369   Объявляет — TArray<UObject*> Objects { CurrentParameterValue.GetDataInterface() };
371   Объявляет — FAddPropertyParams Params = FAddPropertyParams() .UniqueId(ChoppedUserParameter.GetName()) .AllowChildren(true) .CreateCategoryNodes(false);
376   Объявляет — IDetailPropertyRow* DataInterfaceRow = ChildrenBuilder.AddExternalObjectProperty(Objects, NAME_None, Params);
377   Вызывает DataInterfaceRow->DisplayName(FText::FromName(ChoppedUserParameter.GetName()))
379   Объявляет — FDetailWidgetRow& CustomWidget = DataInterfaceRow->CustomWidget(true);
381   Вызывает DataInterfaceRow->GetPropertyHandle()->SetPropertyDisplayName(FText::FromName(ChoppedUserParameter.GetName()))
382   Вызывает DataInterfaceRow->GetPropertyHandle()->SetOnPropertyValuePreChange(FSimpleDelegate::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterPreChange))
383   Вызывает DataInterfaceRow->GetPropertyHandle()->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterPreChange))
384   Вызывает DataInterfaceRow->GetPropertyHandle()->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterPostChange))
385   Вызывает DataInterfaceRow->GetPropertyHandle()->SetOnChildPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterPostChange))
386   Вызывает DataInterfaceRow->OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::IsPropertyResetToDefaultVisible), FResetToDefaultHandler::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnPropertyResetToDefault)))
391   Операция — CustomWidget .FilterString(FText::FromName(ChoppedUserParameter.GetName())) .NameContent() .HAlign(HAlign_Left) [ CreateUserParameterNameWidget(ChoppedUserParameter) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(4.0f) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(FText::FromString(FName::NameToDisplayString(UserParameter.GetType().GetClass()->GetName(), false))) ] ]
411   Вызывает AddCustomMenuActionsForParameter(CustomWidget, UserParameter)
413 Иначе
413   Если (UserParameter.IsUObject())
415     Объявляет — TAttribute<bool> IsObjectAssetResetVisible;
416     Вызывает IsObjectAssetResetVisible.Bind(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::IsObjectAssetResetToDefaultVisible)
418     Объявляет — FDetailWidgetRow& DetailWidgetRow = ChildrenBuilder.AddCustomRow(FText::FromName(ChoppedUserParameter.GetName()));
419     Вызывает DetailWidgetRow.OverrideResetToDefault( FResetToDefaultOverride::Create( IsObjectAssetResetVisible, FSimpleDelegate::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnObjectAssetResetToDefault)))
424     Операция — DetailWidgetRow .NameContent() [ CreateUserParameterNameWidget(ChoppedUserParameter) ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .ObjectPath(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::GetCurrentAssetPath) .AllowedClass(UserParameter.GetType().GetClass()) .OnObjectChanged(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnAssetSelectedFromPicker) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .NewAssetFactories(TArray<UFactory*>()) .OwnerAssetDataArray({ FAssetData(SystemAsset) }) ]
442     Вызывает AddCustomMenuActionsForParameter(DetailWidgetRow, UserParameter)
444   Иначе
446     Объявляет — IDetailPropertyRow* DetailPropertyRow = AddValueParameterAsRow(ChildrenBuilder, ChoppedUserParameter);
449     Если (ensure(DisplayData.Contains(ChoppedUserParameter)))
452       Если (NiagaraParameterEditors.Contains(ChoppedUserParameter))
454         Вызывает NiagaraParameterEditors[ChoppedUserParameter]->SetOnBeginValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterPreChange))
455         Вызывает NiagaraParameterEditors[ChoppedUserParameter]->SetOnEndValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterEditorValueChanged))
456         Вызывает ParameterProxy->SetParameterEditor(NiagaraParameterEditors[ChoppedUserParameter])
459       Вызывает ParameterProxy->SetDisplayData(DisplayData[ChoppedUserParameter])
460       Вызывает ParameterProxy->SetDisplayDataPropertyHandle(DetailPropertyRow->GetPropertyHandle())
463     Вызывает DetailPropertyRow->GetPropertyHandle()->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterPreChange))
464     Вызывает DetailPropertyRow->GetPropertyHandle()->SetOnPropertyValuePreChange(FSimpleDelegate::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterPreChange))
466     Вызывает DetailPropertyRow->GetPropertyHandle()->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterPostChange))
467     Вызывает DetailPropertyRow->GetPropertyHandle()->SetOnChildPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnParameterPostChange))
468     Вызывает DetailPropertyRow->GetPropertyHandle()->SetPropertyDisplayName(FText::FromName(ChoppedUserParameter.GetName()))
469     Вызывает DetailPropertyRow->OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::IsPropertyResetToDefaultVisible), FResetToDefaultHandler::CreateSP(ParameterProxy.ToSharedRef(), &FNiagaraParameterProxy::OnPropertyResetToDefault)))
```

<a id="sym-381945"></a>

## FNiagaraComponentUserParametersNodeBuilder::OnParameterEditorValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 476 · function

```
void FNiagaraComponentUserParametersNodeBuilder::OnParameterEditorValueChanged(FNiagaraVariable UserParameter)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 476–480

```
479 Вызывает ensure(false)
```

<a id="sym-381946"></a>

## FNiagaraComponentUserParametersNodeBuilder::OnObjectAssetChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 482 · function

```
void FNiagaraComponentUserParametersNodeBuilder::OnObjectAssetChanged(const FAssetData & NewObject,FNiagaraVariable UserParameter)
```

AST · строки 482–492

```
484 Перебор — for(TSharedPtr<FNiagaraParameterProxy> Proxy : ParameterProxies)
486   Если (Proxy->Key() == UserParameter)
488     Вызывает Proxy->OnAssetSelectedFromPicker(NewObject)
489     Завершает вызов без значения
```

<a id="sym-381947"></a>

## FNiagaraComponentUserParametersNodeBuilder::RegisterRebuildOnHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.cpp, строка 494 · function

```
void FNiagaraComponentUserParametersNodeBuilder::RegisterRebuildOnHierarchyChanged()
```

AST · строки 494–508

```
496 Если (Component.IsValid())
498   Если (UNiagaraSystem* Asset = Component->GetAsset())
500     Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = TNiagaraViewModelManager<UNiagaraSystem, FNiagaraSystemViewModel>::GetExistingViewModelForObject(Asset);
501     Если (SystemViewModel.IsValid())
503       Вызывает SystemViewModel->GetUserParametersHierarchyViewModel()->GetOnHierarchyChangedDelegate().RemoveAll(this)
504       Вызывает SystemViewModel->GetUserParametersHierarchyViewModel()->GetOnHierarchyChangedDelegate().Add(UDataHierarchyViewModelBase::FOnHierarchyChanged::FDelegate::CreateSP(this, &FNiagaraComponentUserParametersNodeBuilder::RebuildOnHierarchyChanged))
```

<a id="sym-381948"></a>

## FNiagaraComponentUserParametersNodeBuilder::FNiagaraComponentUserParametersNodeBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.h, строка 23 · prototype

```
FNiagaraComponentUserParametersNodeBuilder::FNiagaraComponentUserParametersNodeBuilder(UNiagaraComponent * InComponent,TArray<TSharedPtr<IPropertyHandle>> InOverridePropertyHandles,FName InCustomBuilderRowName)
```

[Разбор связанной реализации](symbols-0382.md#sym-381939)

<a id="sym-381949"></a>

## FNiagaraComponentUserParametersNodeBuilder::GenerateChildContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.h, строка 26 · prototype

```
void FNiagaraComponentUserParametersNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0382.md#sym-381941)

<a id="sym-381950"></a>

## FNiagaraComponentUserParametersNodeBuilder::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.h, строка 30 · prototype

```
UNiagaraSystem * FNiagaraComponentUserParametersNodeBuilder::GetSystem() const
```

[Разбор связанной реализации](symbols-0382.md#sym-381943)

Комментарий исходника

```
NiagaraUserParameterNodeBuilder Interface
```

<a id="sym-381951"></a>

## FNiagaraComponentUserParametersNodeBuilder::GetCurrentParameterValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.h, строка 31 · prototype

```
FNiagaraVariant FNiagaraComponentUserParametersNodeBuilder::GetCurrentParameterValue(const FNiagaraVariableBase & UserParameter) const
```

[Разбор связанной реализации](symbols-0382.md#sym-381942)

<a id="sym-381952"></a>

## FNiagaraComponentUserParametersNodeBuilder::GenerateRowForUserParameterInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.h, строка 32 · prototype

```
void FNiagaraComponentUserParametersNodeBuilder::GenerateRowForUserParameterInternal(IDetailChildrenBuilder & ChildrenBuilder,FNiagaraVariable UserParameter)
```

[Разбор связанной реализации](symbols-0382.md#sym-381944)

<a id="sym-381953"></a>

## FNiagaraComponentUserParametersNodeBuilder::OnParameterEditorValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.h, строка 33 · prototype

```
void FNiagaraComponentUserParametersNodeBuilder::OnParameterEditorValueChanged(FNiagaraVariable UserParameter)
```

[Разбор связанной реализации](symbols-0382.md#sym-381945)

<a id="sym-381954"></a>

## FNiagaraComponentUserParametersNodeBuilder::OnObjectAssetChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.h, строка 34 · prototype

```
void FNiagaraComponentUserParametersNodeBuilder::OnObjectAssetChanged(const FAssetData & NewObject,FNiagaraVariable UserParameter)
```

[Разбор связанной реализации](symbols-0382.md#sym-381946)

<a id="sym-381955"></a>

## FNiagaraComponentUserParametersNodeBuilder::RegisterRebuildOnHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraComponentUserParametersBuilder.h, строка 36 · prototype

```
void FNiagaraComponentUserParametersNodeBuilder::RegisterRebuildOnHierarchyChanged()
```

[Разбор связанной реализации](symbols-0382.md#sym-381947)

<a id="sym-381956"></a>

## FNiagaraSystemUserParameterBuilder::FNiagaraSystemUserParameterBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 35 · function

```
FNiagaraSystemUserParameterBuilder::FNiagaraSystemUserParameterBuilder(TSharedPtr<FNiagaraSystemViewModel> InSystemViewModel,FName InCustomBuilderRowName)
```

AST · строки 35–46

```
37 Записывает в CustomBuilderRowName значение InCustomBuilderRowName
38 Записывает в System значение &InSystemViewModel->GetSystem()
39 Записывает в SystemViewModel значение InSystemViewModel
40 Записывает в bDelegatesInitialized значение false
42 Если (INiagaraModule* NiagaraModule = FModuleManager::Get().LoadModulePtr<INiagaraModule>(TEXT("Niagara")))
44   Записывает в VerseReflectionUtilities значение NiagaraModule->GetVerseReflectionUtilities()
```

<a id="sym-381957"></a>

## FNiagaraSystemUserParameterBuilder::~FNiagaraSystemUserParameterBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 48 · function

```
FNiagaraSystemUserParameterBuilder::~FNiagaraSystemUserParameterBuilder()
```

AST · строки 48–71

```
50 Если (System.IsValid() && bDelegatesInitialized)
52   Вызывает System->GetExposedParameters().OnStructureChanged().RemoveAll(this)
53   Вызывает System->GetExposedParameters().RemoveOnChangedHandler(SystemExposedParametersOnChangedHandle)
55   Если (SystemViewModel.IsValid() && SystemViewModel.Pin()->GetUserParameterPanelViewModel().IsValid())
57     Если (TSharedPtr<FNiagaraUserParameterPanelViewModel> PanelViewModel = SystemViewModel.Pin()->GetUserParameterPanelViewModel())
59       Вызывает PanelViewModel->OnRefreshRequested().Unbind()
63   Если (SystemViewModel.IsValid() && SystemViewModel.Pin()->GetUserParametersHierarchyViewModel())
65     Если (UNiagaraUserParametersHierarchyViewModel* HierarchyViewModel = SystemViewModel.Pin()->GetUserParametersHierarchyViewModel())
67       Вызывает HierarchyViewModel->GetOnHierarchyChangedDelegate().RemoveAll(this)
```

<a id="sym-381958"></a>

## FNiagaraSystemUserParameterBuilder::GenerateChildContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 73 · function

```
void FNiagaraSystemUserParameterBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 73–101

```
75 Вызывает check(System.IsValid())
77 Если (System.IsValid())
79   Если (bDelegatesInitialized == false)
81     Вызывает System->GetExposedParameters().OnStructureChanged().Add(FNiagaraParameterStore::FOnStructureChanged::FDelegate::CreateSP(this, &FNiagaraSystemUserParameterBuilder::Rebuild))
82     Записывает в SystemExposedParametersOnChangedHandle значение System->GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateSP(this, &FNiagaraSystemUserParameterBuilder::SystemExposedParametersChanged))
85     Вызывает SystemViewModel.Pin()->GetUserParametersHierarchyViewModel()->GetOnHierarchyChangedDelegate().RemoveAll(this)
86     Вызывает SystemViewModel.Pin()->GetUserParametersHierarchyViewModel()->GetOnHierarchyChangedDelegate().Add(UDataHierarchyViewModelBase::FOnHierarchyChanged::FDelegate::CreateSP(this, &FNiagaraSystemUserParameterBuilder::RebuildOnHierarchyChanged))
88     Объявляет — TSharedPtr<FNiagaraUserParameterPanelViewModel> UserParameterPanelViewModel = SystemViewModel.Pin()->GetUserParameterPanelViewModel();
89     Если (ensure(UserParameterPanelViewModel.IsValid()))
91       Вызывает UserParameterPanelViewModel->OnRefreshRequested().BindSP(this, &FNiagaraSystemUserParameterBuilder::Rebuild)
92       Вызывает UserParameterPanelViewModel->OnParameterAdded().BindSP(this, &FNiagaraSystemUserParameterBuilder::OnParameterAdded)
95     Записывает в bDelegatesInitialized значение true
98   Объявляет — UHierarchyRoot* Root = Cast<UNiagaraSystemEditorData>(System->GetEditorData())->UserParameterHierarchy;
99   Вызывает GenerateUserParameterRows(ChildrenBuilder, *Root)
```

<a id="sym-381959"></a>

## FNiagaraSystemUserParameterBuilder::AddCustomMenuActionsForParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 103 · function

```
void FNiagaraSystemUserParameterBuilder::AddCustomMenuActionsForParameter(FDetailWidgetRow & WidgetRow,FNiagaraVariable UserParameter)
```

AST · строки 103–117

```
107 Вызывает FNiagaraUserParameterNodeBuilder::AddCustomMenuActionsForParameter(WidgetRow, UserParameter)
109 Объявляет — FUIAction RenameAction(FExecuteAction::CreateSP(this, &FNiagaraSystemUserParameterBuilder::RequestRename, UserParameter));
110 Вызывает WidgetRow.AddCustomContextMenuAction(RenameAction, LOCTEXT("RenameParameterAction", "Rename"), LOCTEXT("RenameParameterActionTooltip", "Rename this user parameter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"))
112 Объявляет — FUIAction DuplicateAction(FExecuteAction::CreateSP(this, &FNiagaraSystemUserParameterBuilder::RequestDuplication, UserParameter));
113 Вызывает WidgetRow.AddCustomContextMenuAction(DuplicateAction, LOCTEXT("DuplicateParameterAction", "Duplicate"), LOCTEXT("DuplicateParameterActionTooltip", "Duplicate this user parameter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"))
115 Объявляет — FUIAction DeleteAction(FExecuteAction::CreateSP(this, &FNiagaraSystemUserParameterBuilder::DeleteParameter, UserParameter));
116 Вызывает WidgetRow.AddCustomContextMenuAction(DeleteAction, LOCTEXT("DeleteParameterAction", "Delete"), LOCTEXT("DeleteParameterActionTooltip", "Delete this user parameter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"))
```

<a id="sym-381960"></a>

## FNiagaraSystemUserParameterBuilder::GetAdditionalHeaderWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 119 · function

```
TSharedRef<SWidget> FNiagaraSystemUserParameterBuilder::GetAdditionalHeaderWidgets()
```

AST · строки 119–170

```
121 Если (!AdditionalHeaderWidgetsContainer.IsValid())
123   Записывает в AdditionalHeaderWidgetsContainer значение SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f, 1.f) [ SNew(SButton) .OnClicked(this, &FNiagaraSystemUserParameterBuilder::SummonHierarchyEditor) .Text(LOCTEXT("SummonUserParametersHierarchyButtonLabel", "Edit Hierarchy")) .ButtonStyle(FAppStyle::Get(), "RoundButton") .ToolTipText(LOCTEXT("SummonUserParametersHierarchyButtonTooltip", "Summon the Hierarchy Editor to add categories, sections and tooltips to User Parameters.")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f) [ SAssignNew(AddParameterButton, SComboButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "RoundButton") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 3.5)) .ToolTipText(LOCTEXT("AddUserParameterButtonTooltip", "Add a new User Parameter to this system.\nUser Parameters exist once for the entire system and their values can be changed at runtime from Blueprints, C++ or the sequencer, among other systems.")) .OnGetMenuContent(this, &FNiagaraSystemUserParameterBuilder::GetAddParameterMenu) .OnComboBoxOpened_Lambda([this] { AddParameterButton->SetMenuContentWidgetToFocus(AddParameterMenu->GetSearchBox()); }) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] ] ]
169 Возвращает AdditionalHeaderWidgetsContainer.ToSharedRef()
```

<a id="sym-381961"></a>

## FNiagaraSystemUserParameterBuilder::GetAdditionalHeaderWidgets::__anon065e77780102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 156 · function

```
FNiagaraSystemUserParameterBuilder::GetAdditionalHeaderWidgets::__anon065e77780102
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [this]
157 Вызывает AddParameterButton->SetMenuContentWidgetToFocus(AddParameterMenu->GetSearchBox())
```

<a id="sym-381962"></a>

## FNiagaraSystemUserParameterBuilder::GetCurrentParameterValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 172 · function

```
FNiagaraVariant FNiagaraSystemUserParameterBuilder::GetCurrentParameterValue(const FNiagaraVariableBase & UserParameter) const
```

AST · строки 172–175

```
174 Возвращает GetParameterValueFromSystem(UserParameter, *System.Get())
```

<a id="sym-381963"></a>

## FNiagaraSystemUserParameterBuilder::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 177 · function

```
UNiagaraSystem * FNiagaraSystemUserParameterBuilder::GetSystem() const
```

Возвращает результат System.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает System.Get()
```

<a id="sym-381964"></a>

## FNiagaraSystemUserParameterBuilder::GenerateRowForUserParameterInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 182 · function

```
void FNiagaraSystemUserParameterBuilder::GenerateRowForUserParameterInternal(IDetailChildrenBuilder & ChildrenBuilder,FNiagaraVariable UserParameter)
```

AST · строки 182–289

```
184 Объявляет — UNiagaraSystem* SystemAsset = GetSystem();
186 Если (SystemAsset == nullptr)
188   Завершает вызов без значения
191 Объявляет — FNiagaraVariable ChoppedUserParameter(UserParameter);
192 Если (UserParameter.IsInNameSpace(FNiagaraConstants::UserNamespaceString))
194   Вызывает ChoppedUserParameter.SetName(FName(UserParameter.GetName().ToString().RightChop(5)))
197 Объявляет — FNiagaraVariant CurrentParameterValue = GetCurrentParameterValue(ChoppedUserParameter);
198 Если (!CurrentParameterValue.IsValid())
200   Завершает вызов без значения
203 Если (UserParameter.IsDataInterface())
206   Объявляет — TArray<UObject*> Objects { CurrentParameterValue.GetDataInterface() };
208   Объявляет — FAddPropertyParams Params = FAddPropertyParams() .UniqueId(ChoppedUserParameter.GetName()) .AllowChildren(true) .CreateCategoryNodes(false);
213   Объявляет — IDetailPropertyRow* DataInterfaceRow = ChildrenBuilder.AddExternalObjectProperty(Objects, NAME_None, Params);
214   Вызывает DataInterfaceRow->DisplayName(FText::FromName(ChoppedUserParameter.GetName()))
216   Объявляет — FDetailWidgetRow& CustomWidget = DataInterfaceRow->CustomWidget(true);
218   Вызывает DataInterfaceRow->GetPropertyHandle()->SetPropertyDisplayName(FText::FromName(ChoppedUserParameter.GetName()))
219   Вызывает DataInterfaceRow->GetPropertyHandle()->SetOnPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FNiagaraSystemUserParameterBuilder::OnDataInterfacePropertyValuePreChange))
220   Вызывает DataInterfaceRow->GetPropertyHandle()->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FNiagaraSystemUserParameterBuilder::OnDataInterfacePropertyValuePreChange))
221   Вызывает DataInterfaceRow->GetPropertyHandle()->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FNiagaraSystemUserParameterBuilder::OnDataInterfacePropertyValueChangedWithData))
222   Вызывает DataInterfaceRow->GetPropertyHandle()->SetOnChildPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FNiagaraSystemUserParameterBuilder::OnDataInterfacePropertyValueChangedWithData))
223   Вызывает DataInterfaceRow->OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FNiagaraSystemUserParameterBuilder::IsDataInterfaceResetToDefaultVisible, ChoppedUserParameter), FResetToDefaultHandler::CreateSP(this, &FNiagaraSystemUserParameterBuilder::OnHandleDataInterfaceReset, ChoppedUserParameter)))
228   Операция — CustomWidget .FilterString(FText::FromName(ChoppedUserParameter.GetName())) .NameContent() .HAlign(HAlign_Left) [ CreateUserParameterNameWidget(UserParameter) ] .ValueContent() [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(FText::FromString(FName::NameToDisplayString(UserParameter.GetType().GetClass()->GetName(), false))) ]
242   Вызывает AddCustomMenuActionsForParameter(CustomWidget, UserParameter)
244 Иначе
244   Если (UserParameter.IsUObject())
246     Объявляет — FDetailWidgetRow& DetailWidgetRow = ChildrenBuilder.AddCustomRow(FText::FromName(ChoppedUserParameter.GetName()));
247     Вызывает DetailWidgetRow.OverrideResetToDefault( FResetToDefaultOverride::Create( TAttribute<bool>::CreateSP(this, &FNiagaraSystemUserParameterBuilder::IsObjectAssetCustomRowResetToDefaultVisible, ChoppedUserParameter), FSimpleDelegate::CreateSP(this, &FNiagaraSystemUserParameterBuilder::OnHandleObjectAssetReset, ChoppedUserParameter)))
252     Операция — DetailWidgetRow .NameContent() [ CreateUserParameterNameWidget(UserParameter) ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .ObjectPath(TAttribute<FString>::CreateSP(this, &FNiagaraSystemUserParameterBuilder::GetObjectAssetPathForUserParameter, ChoppedUserParameter)) .AllowedClass(UserParameter.GetType().GetClass()) .OnObjectChanged(this, &FNiagaraSystemUserParameterBuilder::OnObjectAssetChanged, ChoppedUserParameter) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .NewAssetFactories(TArray<UFactory*>()) .OwnerAssetDataArray({ FAssetData(SystemAsset) }) ]
270     Вызывает AddCustomMenuActionsForParameter(DetailWidgetRow, UserParameter)
272   Иначе
274     Объявляет — IDetailPropertyRow* DetailPropertyRow = AddValueParameterAsRow(ChildrenBuilder, ChoppedUserParameter);
275     Если (!ensure(DisplayData.Contains(ChoppedUserParameter) && DisplayDataPropertyHandles.Contains(ChoppedUserParameter)))
277       Завершает вызов без значения
281     Вызывает DetailPropertyRow->GetPropertyHandle()->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FNiagaraSystemUserParameterBuilder::OnDisplayDataPostChange, ChoppedUserParameter))
282     Вызывает DetailPropertyRow->GetPropertyHandle()->SetOnChildPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FNiagaraSystemUserParameterBuilder::OnDisplayDataPostChange, ChoppedUserParameter))
283     Вызывает DetailPropertyRow->GetPropertyHandle()->SetPropertyDisplayName(FText::FromName(ChoppedUserParameter.GetName()))
284     Вызывает DetailPropertyRow->OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FNiagaraSystemUserParameterBuilder::IsLocalPropertyResetToDefaultVisible, ChoppedUserParameter), FResetToDefaultHandler::CreateSP(this, &FNiagaraSystemUserParameterBuilder::OnHandleLocalPropertyReset, ChoppedUserParameter)))
```

<a id="sym-381965"></a>

## FNiagaraSystemUserParameterBuilder::GetAddParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 291 · function

```
TSharedRef<SWidget> FNiagaraSystemUserParameterBuilder::GetAddParameterMenu()
```

AST · строки 291–304

```
293 Объявляет — FNiagaraParameterPanelCategory UserCategory = GetDefault<UNiagaraEditorSettings>()->GetMetaDataForNamespaces({FNiagaraConstants::UserNamespace});
294 Записывает в AddParameterMenu значение SNew(SNiagaraAddParameterFromPanelMenu) .Graphs(SystemViewModel.Pin()->GetParameterPanelViewModel()->GetEditableGraphsConst()) .OnNewParameterRequested(this, &FNiagaraSystemUserParameterBuilder::AddParameter) .OnAllowMakeType(this, &FNiagaraSystemUserParameterBuilder::OnAllowMakeType) .NamespaceId(UserCategory.NamespaceMetaData.GetGuid()) .ShowNamespaceCategory(false) .ShowGraphParameters(false) .AutoExpandMenu(false)
303 Возвращает AddParameterMenu.ToSharedRef()
```

<a id="sym-381966"></a>

## FNiagaraSystemUserParameterBuilder::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 306 · function

```
void FNiagaraSystemUserParameterBuilder::AddParameter(FNiagaraVariable NewParameter) const
```

AST · строки 306–310

```
308 Объявляет — TGuardValue<bool> UpdateSystemGuard(bUpdatingSystem, true);
309 Вызывает SystemViewModel.Pin()->AddParameter(NewParameter)
```

<a id="sym-381967"></a>

## FNiagaraSystemUserParameterBuilder::OnAllowMakeType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 312 · function

```
bool FNiagaraSystemUserParameterBuilder::OnAllowMakeType(const FNiagaraTypeDefinition & InType) const
```

AST · строки 312–317

```
314 Объявляет — FNiagaraNamespaceMetadata UserNameSpaceMetaData = GetDefault<UNiagaraEditorSettings>()->GetMetaDataForNamespaces({FNiagaraConstants::UserNamespace});
315 Объявляет — FNiagaraParameterPanelCategory Category(UserNameSpaceMetaData);
316 Возвращает SystemViewModel.Pin()->GetParameterPanelViewModel()->CanAddType(InType, Category)
```

<a id="sym-381968"></a>

## FNiagaraSystemUserParameterBuilder::SummonHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 319 · function

```
FReply FNiagaraSystemUserParameterBuilder::SummonHierarchyEditor() const
```

AST · строки 319–328

```
321 Если (TSharedPtr<FNiagaraSystemViewModel> SystemViewModelPinned = SystemViewModel.Pin())
323   Вызывает SystemViewModelPinned->FocusTab(FNiagaraSystemToolkitModeBase::UserParametersHierarchyTabID, true)
324   Возвращает FReply::Handled()
327 Возвращает FReply::Unhandled()
```

<a id="sym-381969"></a>

## FNiagaraSystemUserParameterBuilder::DeleteParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 330 · function

```
void FNiagaraSystemUserParameterBuilder::DeleteParameter(FNiagaraVariable UserParameter)
```

AST · строки 330–349

```
333 Если (!UserParameter.IsInNameSpace(FNiagaraConstants::UserNamespace))
335   Вызывает UserParameter.SetNamespacedName(FNiagaraConstants::UserNamespaceString, UserParameter.GetName())
338 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteParameterTransaction", "Deleted user parameter"));
339 Объявляет — TGuardValue<bool> UpdateSystemGuard(bUpdatingSystem, true);
340 Вызывает System->Modify()
342 Вызывает Cast<UNiagaraSystemEditorData>(System->GetEditorData())->UserParameterHierarchy->Modify()
344 Вызывает SystemViewModel.Pin()->DeleteParameter(UserParameter)
346 Вызывает UserParamToWidgetMap.Empty()
348 Вызывает Rebuild()
```

<a id="sym-381970"></a>

## FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 351 · function

```
TSharedRef<SWidget> FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget(FNiagaraVariable UserParameter)
```

AST · строки 351–434

```
353 Объявляет — TSharedPtr<SWidget> VerseWidget = SNullWidget::NullWidget;
354 Если (VerseReflectionUtilities)
356   Записывает в VerseWidget значение SNew(SImage) .ToolTipText(TAttribute<FText>::CreateSP(this, &FNiagaraSystemUserParameterBuilder::GetParameterAccessLevelTooltip, UserParameter)) .Image(TAttribute<const FSlateBrush*>::CreateSP(this, &FNiagaraSystemUserParameterBuilder::GetParameterAccessLevelBrush, UserParameter)) .ColorAndOpacity(FSlateColor::UseForeground())
363 Вызывает FNiagaraUserRedirectionParameterStore::MakeUserVariable(UserParameter)
366 Объявляет — TSharedRef<SNiagaraParameterNameTextBlock> ParameterName = SNew(SNiagaraParameterNameTextBlock) // if this is specified, we avoid the default behavior, which is "when clicked when the widget had keyboard focus already, enter editing mode" // we don't want to be able to rename by clicking, only by context menu
		.IsSelected_Lambda([]() { return false; })
		.ParameterText(FText::FromName(UserParameter.GetName()))
		.OnDragDetected(this, &FNiagaraSystemUserParameterBuilder::GenerateParameterDragDropOp, UserParameter)
		.OnVerifyTextChanged_Lambda([this, UserParameter](const FText& InNewName, FText& OutErrorMessage)
		{
			if(InNewName.IsEmptyOrWhitespace())
			{
				OutErrorMessage = LOCTEXT("UserParameterNameCantBeEmpty", "Can not accept empty name");
				return false;
			}
			
			FNiagaraVariable NewUserParameter = UserParameter;
			NewUserParameter.SetName(FName(InNewName.ToString()));
			if(UserParameter == NewUserParameter)
			{
				// we return true, but renaming won't do anything if the name is the same as before return true; } TArray<FNiagaraVariable> ExistingParameters; UserParamToWidgetMap.GenerateKeyArray(ExistingParameters); // Check to see if it already exists { const FString NewNameString = InNewName.ToString(); bool bNameExistsAlready = false; for (FNiagaraVariable& ExistingUserParameter : ExistingParameters) { if (ExistingUserParameter.GetName().ToString().Equals(NewNameString, ESearchCase::IgnoreCase)) { bNameExistsAlready = true; break; } } if (bNameExistsAlready) { OutErrorMessage = LOCTEXT("UserParameterAlreadyExists", "A User Parameter with the same name already exists"); return false; } } return true; }) .OnTextCommitted_Lambda([this, UserParameter](const FText& InText, ETextCommit::Type Type) { RenameParameter(UserParameter, FName(InText.ToString())); }) .DecoratorLocation(ENiagaraParameterDecoratorLocation::BeforeName) .Decorator() [ VerseWidget.ToSharedRef() ];
421 Вызывает UserParamToWidgetMap.Add(UserParameter, ParameterName)
423 Объявляет — TAttribute<FText> Tooltip = FText::GetEmpty();
424 Если (UNiagaraScriptVariable* ScriptVariable = FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter(UserParameter, *GetSystem()))
426   Записывает в Tooltip значение TAttribute<FText>::CreateLambda([ScriptVariable] { return ScriptVariable->Metadata.Description; })
431 Вызывает ParameterName->SetToolTipText(Tooltip)
433 Возвращает ParameterName
```

<a id="sym-381971"></a>

## FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget::__anon065e77780202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 369 · function

```
FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget::__anon065e77780202()
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — []
369 Возвращает false
```

<a id="sym-381972"></a>

## FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget::__anon065e77780302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 373 · function

```
FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget::__anon065e77780302(const FText& InNewName, FText& OutErrorMessage)
```

Лямбда AST · строки 373–413

```
372 Захват лямбды — [this, UserParameter]
374 Если (InNewName.IsEmptyOrWhitespace())
376   Записывает в OutErrorMessage значение LOCTEXT("UserParameterNameCantBeEmpty", "Can not accept empty name")
377   Возвращает false
380 Объявляет — FNiagaraVariable NewUserParameter = UserParameter;
381 Вызывает NewUserParameter.SetName(FName(InNewName.ToString()))
382 Если (UserParameter == NewUserParameter)
385   Возвращает true
388 Объявляет — TArray<FNiagaraVariable> ExistingParameters;
389 Вызывает UserParamToWidgetMap.GenerateKeyArray(ExistingParameters)
393 Объявляет — const FString NewNameString = InNewName.ToString();
395 Объявляет — bool bNameExistsAlready = false;
396 Перебор — for (FNiagaraVariable& ExistingUserParameter : ExistingParameters)
398   Если (ExistingUserParameter.GetName().ToString().Equals(NewNameString, ESearchCase::IgnoreCase))
400     Записывает в bNameExistsAlready значение true
401     Выходит из ближайшего цикла или switch — break;
405 Если (bNameExistsAlready)
407   Записывает в OutErrorMessage значение LOCTEXT("UserParameterAlreadyExists", "A User Parameter with the same name already exists")
408   Возвращает false
412 Возвращает true
```

<a id="sym-381973"></a>

## FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget::__anon065e77780402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 414 · function

```
FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget::__anon065e77780402(const FText& InText, ETextCommit::Type Type)
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — [this, UserParameter]
414 Вызывает RenameParameter(UserParameter, FName(InText.ToString()))
```

<a id="sym-381974"></a>

## FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget::__anon065e77780502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 427 · function

```
FNiagaraSystemUserParameterBuilder::CreateUserParameterNameWidget::__anon065e77780502
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [ScriptVariable]
428 Возвращает ScriptVariable->Metadata.Description
```

<a id="sym-381975"></a>

## FNiagaraSystemUserParameterBuilder::SelectAllSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 436 · function

```
void FNiagaraSystemUserParameterBuilder::SelectAllSection()
```

AST · строки 436–443

```
438 Если (ActiveSection != nullptr)
440   Записывает в ActiveSection значение nullptr
441   Вызывает OnRebuildChildren.Execute()
```

<a id="sym-381976"></a>

## FNiagaraSystemUserParameterBuilder::OnParameterAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 445 · function

```
void FNiagaraSystemUserParameterBuilder::OnParameterAdded(FNiagaraVariable UserParameter)
```

AST · строки 445–450

```
448 Вызывает SelectAllSection()
449 Вызывает RequestRename(UserParameter)
```

<a id="sym-381977"></a>

## FNiagaraSystemUserParameterBuilder::RequestRename

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 452 · function

```
void FNiagaraSystemUserParameterBuilder::RequestRename(FNiagaraVariable UserParameter)
```

AST · строки 452–462

```
454 Вызывает FNiagaraUserRedirectionParameterStore::MakeUserVariable(UserParameter)
457 Вызывает UserParamToWidgetMap[UserParameter]->RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this, UserParameter](double CurrentTime, float DeltaTime) { UserParamToWidgetMap[UserParameter]->EnterEditingMode(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-381978"></a>

## FNiagaraSystemUserParameterBuilder::RequestRename::__anon065e77780602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 458 · function

```
FNiagaraSystemUserParameterBuilder::RequestRename::__anon065e77780602(double CurrentTime, float DeltaTime)
```

Лямбда AST · строки 458–461

```
457 Захват лямбды — [this, UserParameter]
459 Вызывает UserParamToWidgetMap[UserParameter]->EnterEditingMode()
460 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-381979"></a>

## FNiagaraSystemUserParameterBuilder::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 464 · function

```
void FNiagaraSystemUserParameterBuilder::RenameParameter(FNiagaraVariable UserParameter,FName NewName)
```

AST · строки 464–480

```
466 Если (UserParameter.GetName() == NewName)
468   Завершает вызов без значения
471 Если (System->GetExposedParameters().IndexOf(UserParameter) != INDEX_NONE)
473   Объявляет — TGuardValue<bool> UpdateSystemGuard(bUpdatingSystem, true);
474   Вызывает SystemViewModel.Pin()->RenameParameter(UserParameter, NewName, ENiagaraGetGraphParameterReferencesMode::AllGraphs)
477 Вызывает UserParamToWidgetMap.Empty()
479 Вызывает Rebuild()
```

<a id="sym-381980"></a>

## FNiagaraSystemUserParameterBuilder::RequestDuplication

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 482 · function

```
void FNiagaraSystemUserParameterBuilder::RequestDuplication(FNiagaraVariable UserParameter)
```

AST · строки 482–489

```
484 Объявляет — FNiagaraVariable DuplicatedParameter = FNiagaraEditorUtilities::UserParameters::DuplicateUserParameter(UserParameter,*System.Get());
485 Если (DuplicatedParameter.IsValid())
487   Вызывает RequestRename(DuplicatedParameter)
```

<a id="sym-381981"></a>

## FNiagaraSystemUserParameterBuilder::GenerateParameterDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 491 · function

```
FReply FNiagaraSystemUserParameterBuilder::GenerateParameterDragDropOp(const FGeometry & Geometry,const FPointerEvent & MouseEvent,FNiagaraVariable UserParameter) const
```

AST · строки 491–498

```
493 Объявляет — TSharedPtr<FEdGraphSchemaAction> ParameterDragAction = MakeShared<FNiagaraParameterAction>(UserParameter, FText::GetEmpty(), FText::GetEmpty(), FText::GetEmpty(), 0, FText(), nullptr, 0/*SectionID*/);
494 Объявляет — TSharedRef<FNiagaraParameterDragOperation> ParameterDragOperation = MakeShared<FNiagaraParameterDragOperation>(ParameterDragAction);
495 Вызывает ParameterDragOperation->SetupDefaults()
496 Вызывает ParameterDragOperation->Construct()
497 Возвращает FReply::Handled().BeginDragDrop(ParameterDragOperation)
```

<a id="sym-381982"></a>

## FNiagaraSystemUserParameterBuilder::OnParameterEditorValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 500 · function

```
void FNiagaraSystemUserParameterBuilder::OnParameterEditorValueChanged(FNiagaraVariable UserParameter)
```

AST · строки 500–525

```
502 Объявляет — UNiagaraSystem* SystemAsset = GetSystem();
504 Если (UserParameter.IsDataInterface() || UserParameter.IsUObject())
506   Вызывает ensure(false)
507   Завершает вызов без значения
510 Объявляет — TSharedRef<FStructOnScope> ParameterEditorData = MakeShared<FStructOnScope>(UserParameter.GetType().GetStruct());
511 Вызывает NiagaraParameterEditors[UserParameter]->UpdateStructFromInternalValue(ParameterEditorData)
512 Если (FMemory::Memcmp(ParameterEditorData->GetStructMemory(), DisplayData[UserParameter]->GetStructMemory(), UserParameter.GetType().GetSize()) == 0)
514   Завершает вызов без значения
517 Объявляет — FScopedTransaction ScopedTransaction(ChangedUserParameterTransactionText, GIsTransacting == false);
518 Вызывает SystemAsset->Modify()
521 Вызывает DisplayDataPropertyHandles[UserParameter]->NotifyPreChange()
522 Вызывает NiagaraParameterEditors[UserParameter]->UpdateStructFromInternalValue(DisplayData[UserParameter])
523 Вызывает DisplayDataPropertyHandles[UserParameter]->NotifyPostChange(EPropertyChangeType::ValueSet)
524 Вызывает DisplayDataPropertyHandles[UserParameter]->NotifyFinishedChangingProperties()
```

<a id="sym-381983"></a>

## FNiagaraSystemUserParameterBuilder::OnDisplayDataPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 527 · function

```
void FNiagaraSystemUserParameterBuilder::OnDisplayDataPostChange(const FPropertyChangedEvent & ChangedEvent,FNiagaraVariable UserParameter)
```

AST · строки 527–553

```
529 Если (ChangedEvent.ChangeType != EPropertyChangeType::Interactive)
531   Объявляет — UNiagaraSystem* SystemAsset = GetSystem();
533   Если (NiagaraParameterEditors.Contains(UserParameter))
536     Вызывает NiagaraParameterEditors[UserParameter]->UpdateInternalValueFromStruct(DisplayData[UserParameter])
539   Объявляет — TGuardValue<bool> UpdateSystemGuard(bUpdatingSystem, true);
540   Объявляет — TSharedRef<FStructOnScope> UserParameterDisplayData = DisplayData[UserParameter];
543   Если (UserParameter.GetType() == FNiagaraTypeDefinition::GetPositionDef())
545     Объявляет — FVector Value = *reinterpret_cast<const FVector*>(UserParameterDisplayData->GetStructMemory());
546     Вызывает SystemAsset->GetExposedParameters().SetPositionParameterValue(Value, UserParameter.GetName())
548   Иначе
550     Вызывает SystemAsset->GetExposedParameters().SetParameterData(UserParameterDisplayData ->GetStructMemory(), UserParameter)
```

<a id="sym-381984"></a>

## FNiagaraSystemUserParameterBuilder::OnObjectAssetChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 555 · function

```
void FNiagaraSystemUserParameterBuilder::OnObjectAssetChanged(const FAssetData & NewObject,FNiagaraVariable UserParameter)
```

AST · строки 555–569

```
557 Объявляет — UNiagaraSystem* SystemAsset = GetSystem();
559 Если (UserParameter.IsUObject() == false || UserParameter.IsDataInterface())
561   Вызывает ensure(false)
562   Завершает вызов без значения
565 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ChangeAsset", "Changed User Parameter Asset"));
566 Объявляет — TGuardValue<bool> UpdateSystemGuard(bUpdatingSystem, true);
567 Вызывает SystemAsset->Modify()
568 Вызывает SystemAsset->GetExposedParameters().SetUObject(NewObject.GetAsset(), UserParameter)
```

<a id="sym-381985"></a>

## FNiagaraSystemUserParameterBuilder::GetObjectAssetPathForUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 571 · function

```
FString FNiagaraSystemUserParameterBuilder::GetObjectAssetPathForUserParameter(FNiagaraVariable UserParameter) const
```

AST · строки 571–587

```
573 Вызывает ensure(UserParameter.GetType().IsUObject() && UserParameter.GetType().IsDataInterface() == false)
574 Объявляет — FNiagaraVariant Variant = GetCurrentParameterValue(UserParameter);
576 Если (Variant.IsValid() == false)
578   Возвращает FString()
581 Если (TObjectPtr<UObject> Object = Variant.GetUObject())
583   Возвращает Object.GetPathName()
586 Возвращает FString()
```

<a id="sym-381986"></a>

## FNiagaraSystemUserParameterBuilder::IsDataInterfaceResetToDefaultVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 589 · function

```
bool FNiagaraSystemUserParameterBuilder::IsDataInterfaceResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle,FNiagaraVariable UserParameter) const
```

AST · строки 589–616

```
591 Объявляет — UNiagaraDataInterface* DataInterface = GetSystem()->GetExposedParameters().GetDataInterface(UserParameter);
593 Если (DataInterface == nullptr)
595   Возвращает false
598 Объявляет — bool bIdentical = true;
599 Объявляет — UObject* DataInterfaceCDO = DataInterface->GetClass()->GetDefaultObject();
600 Цикл — for(TFieldIterator<FProperty> It(DataInterface->GetClass()); It; ++It)
602   Если (It->HasAnyPropertyFlags(CPF_Edit) == false)
604     Переходит к следующей итерации — continue;
607   Обновляет bIdentical операцией &= с It->Identical_InContainer(DataInterface, DataInterfaceCDO, 0, PPF_DeepComparison)
609   Если (bIdentical == false)
611     Выходит из ближайшего цикла или switch — break;
615 Возвращает bIdentical == false
```

<a id="sym-381987"></a>

## FNiagaraSystemUserParameterBuilder::OnHandleDataInterfaceReset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 618 · function

```
void FNiagaraSystemUserParameterBuilder::OnHandleDataInterfaceReset(TSharedPtr<IPropertyHandle> PropertyHandle,FNiagaraVariable UserParameter)
```

AST · строки 618–640

```
620 Объявляет — UNiagaraDataInterface* DataInterface = GetSystem()->GetExposedParameters().GetDataInterface(UserParameter);
622 Если (DataInterface == nullptr)
624   Завершает вызов без значения
627 Объявляет — UObject* DataInterfaceCDO = DataInterface->GetClass()->GetDefaultObject();
628 Цикл — for(TFieldIterator<FProperty> It(DataInterface->GetClass()); It; ++It)
630   Если (It->HasAnyPropertyFlags(CPF_Edit) == false)
632     Переходит к следующей итерации — continue;
635   Вызывает It->CopyCompleteValue_InContainer(DataInterface, DataInterfaceCDO)
639 Вызывает Rebuild()
```

<a id="sym-381988"></a>

## FNiagaraSystemUserParameterBuilder::IsLocalPropertyResetToDefaultVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 642 · function

```
bool FNiagaraSystemUserParameterBuilder::IsLocalPropertyResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle,FNiagaraVariable UserParameter) const
```

AST · строки 642–656

```
644 Если (UserParameter.GetType() == FNiagaraTypeDefinition::GetPositionDef())
646   Объявляет — static UPackage* CoreUObjectPkg = FindObjectChecked<UPackage>(nullptr, TEXT("/Script/CoreUObject"));
647   Объявляет — static UScriptStruct* VectorStruct = FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("Vector"));
649   Объявляет — TSharedRef<FStructOnScope> VectorData = MakeShared<FStructOnScope>(VectorStruct);
650   Вызывает VectorStruct->InitializeDefaultValue(VectorData->GetStructMemory())
651   Возвращает FMemory::Memcmp(DisplayData[UserParameter]->GetStructMemory(), VectorData->GetStructMemory(), VectorStruct->GetStructureSize()) != 0
654 Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(UserParameter)
655 Возвращает FMemory::Memcmp(DisplayData[UserParameter]->GetStructMemory(), UserParameter.GetData(), UserParameter.GetType().GetSize()) != 0
```

<a id="sym-381989"></a>

## FNiagaraSystemUserParameterBuilder::OnHandleLocalPropertyReset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 658 · function

```
void FNiagaraSystemUserParameterBuilder::OnHandleLocalPropertyReset(TSharedPtr<IPropertyHandle> PropertyHandle,FNiagaraVariable UserParameter)
```

AST · строки 658–694

```
660 Объявляет — FScopedTransaction Transaction(ResetUserParameterTransactionText);
661 Вызывает GetSystem()->Modify()
663 Объявляет — FNiagaraTypeDefinition Type = UserParameter.GetType();
665 Объявляет — UStruct* Struct = Type.GetStruct();
666 Объявляет — TSharedPtr<FStructOnScope> DefaultData;
667 Если (UserParameter.GetType() == FNiagaraTypeDefinition::GetPositionDef())
669   Объявляет — static UPackage* CoreUObjectPkg = FindObjectChecked<UPackage>(nullptr, TEXT("/Script/CoreUObject"));
670   Объявляет — static UScriptStruct* VectorStruct = FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("Vector"));
672   Записывает в DefaultData значение MakeShared<FStructOnScope>(VectorStruct)
673   Вызывает VectorStruct->InitializeDefaultValue(DefaultData->GetStructMemory())
674   Записывает в Struct значение VectorStruct
676   Объявляет — FVector* Vector = reinterpret_cast<FVector*>(DefaultData->GetStructMemory());
677   Объявляет — FVector* CurrentVector = reinterpret_cast<FVector*>(DisplayData[UserParameter]->GetStructMemory());
679   Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Current: %ls", *CurrentVector->ToString())
680   Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Default: %ls", *Vector->ToString())
683 Иначе
685   Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(UserParameter)
686   Записывает в DefaultData значение MakeShared<FStructOnScope>(Struct, UserParameter.GetData())
690 Вызывает DisplayDataPropertyHandles[UserParameter]->NotifyPreChange()
691 Вызывает FMemory::Memcpy(DisplayData[UserParameter]->GetStructMemory(), DefaultData->GetStructMemory(), Struct->GetStructureSize())
692 Вызывает DisplayDataPropertyHandles[UserParameter]->NotifyPostChange(EPropertyChangeType::ValueSet)
693 Вызывает DisplayDataPropertyHandles[UserParameter]->NotifyFinishedChangingProperties()
```

<a id="sym-381990"></a>

## FNiagaraSystemUserParameterBuilder::IsObjectAssetCustomRowResetToDefaultVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 696 · function

```
bool FNiagaraSystemUserParameterBuilder::IsObjectAssetCustomRowResetToDefaultVisible(FNiagaraVariable UserParameter) const
```

AST · строки 696–699

```
698 Возвращает GetSystem()->GetExposedParameters().GetUObject(UserParameter) != nullptr
```

<a id="sym-381991"></a>

## FNiagaraSystemUserParameterBuilder::OnHandleObjectAssetReset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 701 · function

```
void FNiagaraSystemUserParameterBuilder::OnHandleObjectAssetReset(FNiagaraVariable UserParameter)
```

AST · строки 701–708

```
703 Объявляет — FScopedTransaction Transaction(ResetUserParameterTransactionText);
704 Объявляет — TGuardValue<bool> UpdateSystemGuard(bUpdatingSystem, true);
705 Вызывает GetSystem()->Modify()
707 Вызывает GetSystem()->GetExposedParameters().SetUObject(nullptr, UserParameter)
```

<a id="sym-381992"></a>

## FNiagaraSystemUserParameterBuilder::OnDataInterfacePropertyValuePreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 710 · function

```
void FNiagaraSystemUserParameterBuilder::OnDataInterfacePropertyValuePreChange()
```

AST · строки 710–713

```
712 Вызывает GetSystem()->Modify()
```

<a id="sym-381993"></a>

## FNiagaraSystemUserParameterBuilder::OnDataInterfacePropertyValueChangedWithData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 715 · function

```
void FNiagaraSystemUserParameterBuilder::OnDataInterfacePropertyValueChangedWithData(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 715–718

```
717 Вызывает GetSystem()->GetExposedParameters().OnInterfaceChange()
```

<a id="sym-381994"></a>

## FNiagaraSystemUserParameterBuilder::IsParameterExposedToVerse

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 720 · function

```
bool FNiagaraSystemUserParameterBuilder::IsParameterExposedToVerse(FNiagaraVariable UserParameter) const
```

AST · строки 720–723

```
722 Возвращает GetParameterAccessLevel(UserParameter) != ENiagaraParameterAccessLevel::Private
```

<a id="sym-381995"></a>

## FNiagaraSystemUserParameterBuilder::GetParameterAccessLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 725 · function

```
ENiagaraParameterAccessLevel FNiagaraSystemUserParameterBuilder::GetParameterAccessLevel(FNiagaraVariable UserParameter) const
```

AST · строки 725–737

```
727 Объявляет — TOptional<ENiagaraParameterAccessLevel> AccessValue;
728 Если ( VerseReflectionUtilities )
730   Вызывает UserParameter.RemoveRootNamespace(FNiagaraConstants::UserNamespaceString)
731   Если (!VerseReflectionUtilities->IsValidVariable(UserParameter).IsSet())
733     Возвращает ENiagaraParameterAccessLevel::Public
736 Возвращает AccessValue.Get(ENiagaraParameterAccessLevel::Private)
```

<a id="sym-381996"></a>

## FNiagaraSystemUserParameterBuilder::GetParameterAccessLevelBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 739 · function

```
const FSlateBrush * FNiagaraSystemUserParameterBuilder::GetParameterAccessLevelBrush(FNiagaraVariable UserParameter) const
```

AST · строки 739–750

```
741 Выбор ветви — switch (GetParameterAccessLevel(UserParameter))
743   Ветка ENiagaraParameterAccessLevel::Public
744     Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Verse.Public")
746   Ветка default
747   Ветка ENiagaraParameterAccessLevel::Private
748     Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Verse.Private")
```

<a id="sym-381997"></a>

## FNiagaraSystemUserParameterBuilder::GetParameterAccessLevelTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 752 · function

```
FText FNiagaraSystemUserParameterBuilder::GetParameterAccessLevelTooltip(FNiagaraVariable UserParameter) const
```

AST · строки 752–766

```
754 Если (VerseReflectionUtilities)
756   Вызывает UserParameter.RemoveRootNamespace(FNiagaraConstants::UserNamespaceString)
757   Объявляет — TOptional<FText> ErrorText = VerseReflectionUtilities->IsValidVariable(UserParameter);
758   Если (ErrorText.IsSet())
760     Возвращает ErrorText.GetValue()
764 Объявляет — const UEnum* Enum = StaticEnum<ENiagaraParameterAccessLevel>();
765 Возвращает Enum ? Enum->GetToolTipTextByIndex(static_cast<int32>(GetParameterAccessLevel(UserParameter))) : FText()
```

<a id="sym-381998"></a>

## FNiagaraSystemUserParameterBuilder::CanExposeParameterToVerse

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 768 · function

```
bool FNiagaraSystemUserParameterBuilder::CanExposeParameterToVerse(FNiagaraVariable UserParameter) const
```

AST · строки 768–771

```
770 Возвращает VerseReflectionUtilities ? !VerseReflectionUtilities->IsValidVariable(UserParameter).IsSet() : false
```

<a id="sym-381999"></a>

## FNiagaraSystemUserParameterBuilder::SystemExposedParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.cpp, строка 773 · function

```
void FNiagaraSystemUserParameterBuilder::SystemExposedParametersChanged()
```

AST · строки 773–779

```
775 Если (bUpdatingSystem == false)
777   Вызывает Rebuild()
```

<a id="sym-382000"></a>

## FNiagaraSystemUserParameterBuilder::FNiagaraSystemUserParameterBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/UserParameters/NiagaraSystemUserParametersBuilder.h, строка 26 · prototype

```
FNiagaraSystemUserParameterBuilder::FNiagaraSystemUserParameterBuilder(TSharedPtr<FNiagaraSystemViewModel> InSystemViewModel,FName InCustomBuilderRowName)
```

[Разбор связанной реализации](symbols-0382.md#sym-381956)

