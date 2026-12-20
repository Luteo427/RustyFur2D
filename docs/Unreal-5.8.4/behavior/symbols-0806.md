# Записи 805001–806000

[По модулям](README.md) · [Предыдущий том](symbols-0805.md) · [Следующий том](symbols-0807.md)

<a id="sym-805001"></a>

## SMediaTilesConfigurationDialog::InitializeInternals

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 155 · function

```
void SMediaTilesConfigurationDialog::InitializeInternals()
```

AST · строки 155–190

```
158 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : Parameters.ConfigData->Cluster->Nodes)
160   Если (Node.Value)
163     Вызывает ClusterNodeIds.Add(Node.Key)
165     Вызывает NodeToHostMap.Emplace(Node.Key, Node.Value->Host)
167     Вызывает HostToNodesMap.FindOrAdd(Node.Value->Host).Add(Node.Key)
169     Вызывает NodesAllowedForOutput.Add(Node.Key)
171     Вызывает NodesAllowedForInput.Add(Node.Key)
174     Если (Node.Value->bRenderHeadless)
176       Вызывает OffscreenNodes.Add(Node.Key)
182 Цикл — for (int32 TileX = 0; TileX < MaxTilesAmount; ++TileX)
184   Цикл — for (int32 TileY = 0; TileY < MaxTilesAmount; ++TileY)
186     Объявляет — FOutputMappingData& TileData = OutputMapping.Emplace({TileX, TileY});
187     Вызывает TileData.ClusterNodes.Reserve(NodesAllowedForOutput.Num())
```

<a id="sym-805002"></a>

## SMediaTilesConfigurationDialog::IsFinishButtonEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 192 · function

```
bool SMediaTilesConfigurationDialog::IsFinishButtonEnabled() const
```

AST · строки 192–200

```
195 Объявляет — const bool bConfigValid = PageLayout_IsConfigurationValid() && PageMedia_IsConfigurationValid() && PageNodes_IsConfigurationValid() && PageFinalization_IsConfigurationValid();
197 Объявляет — const bool bOnLastPage = Wizard->GetCurrentPageIndex() == Wizard->GetNumPages() - 1;
199 Возвращает bConfigValid && bOnLastPage
```

<a id="sym-805003"></a>

## SMediaTilesConfigurationDialog::OnFinishButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 202 · function

```
void SMediaTilesConfigurationDialog::OnFinishButtonClicked()
```

AST · строки 202–227

```
204 Объявляет — TArray<FString> Errors;
205 Объявляет — TArray<FString> Warnings;
207 Записывает в bConfigurationCompleted значение ApplyConfiguration(Errors, Warnings)
210 Если (bConfigurationCompleted && (!Errors.IsEmpty() || !Warnings.IsEmpty()))
212   Объявляет — FText Message;
213   Вызывает GenerateIssuesFoundMessage(Errors, Warnings, Message)
216   Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Message);
219   Если (Result == EAppReturnType::No)
221     Завершает вызов без значения
226 Вызывает RequestDestroyWindow()
```

<a id="sym-805004"></a>

## SMediaTilesConfigurationDialog::OnCancelButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 229 · function

```
void SMediaTilesConfigurationDialog::OnCancelButtonClicked()
```

AST · строки 229–233

```
231 Записывает в bConfigurationCompleted значение false
232 Вызывает RequestDestroyWindow()
```

<a id="sym-805005"></a>

## SMediaTilesConfigurationDialog::ApplyConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 235 · function

```
bool SMediaTilesConfigurationDialog::ApplyConfiguration(TArray<FString> & OutErrors,TArray<FString> & OutWarnings)
```

AST · строки 235–255

```
237 Если (!Parameters.Validate())
239   Возвращает false
243 Если (EnumHasAnyFlags(MediaPropagationTypes, EMediaStreamPropagationType::Multicast))
245   Возвращает ApplyConfiguration_Multicast(OutErrors, OutWarnings)
247 Иначе
247   Если (EnumHasAnyFlags(MediaPropagationTypes, EMediaStreamPropagationType::LocalMulticast))
249     Возвращает ApplyConfiguration_LocalMulticast(OutErrors, OutWarnings)
251   Иначе
253     Возвращает false
```

<a id="sym-805006"></a>

## SMediaTilesConfigurationDialog::ApplyConfiguration_Multicast

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 257 · function

```
bool SMediaTilesConfigurationDialog::ApplyConfiguration_Multicast(TArray<FString> & OutErrors,TArray<FString> & OutWarnings)
```

AST · строки 257–395

```
304 Записывает в *Parameters.SplitLayout значение Accepted + FIntPoint{ 1, 1 }
307 Объявляет — const EObjectFlags MediaObjectFlags = Parameters.Owner->IsInBlueprint() ? RF_Public | RF_Transactional | RF_ArchetypeObject : RF_Public | RF_Transactional;
311 Объявляет — const int32 TilesAmount = Parameters.SplitLayout->X * Parameters.SplitLayout->Y;
317 Если (InputSelection.IsEmpty())
319   Вызывает OutErrors.Add(TEXT("No receivers found"))
323 Вызывает Parameters.InputGroups->Reset(InputSelection.Num())
324 Перебор — for (const FString& ReceiverId : InputSelection)
326   Объявляет — FDisplayClusterConfigurationMediaTiledInputGroup& NewInputGroup = Parameters.InputGroups->AddDefaulted_GetRef();
329   Вызывает NewInputGroup.ClusterNodes.ItemNames.Add(ReceiverId)
332   Цикл — for (int32 TileX = 0; TileX < Parameters.SplitLayout->X; ++TileX)
334     Цикл — for (int32 TileY = 0; TileY < Parameters.SplitLayout->Y; ++TileY)
336       Объявляет — const FIntPoint Tile{ TileX, TileY };
339       Объявляет — const bool bReceiverHasOutputAssignedForThisTile = OutputMapping[Tile].ClusterNodes.Contains(ReceiverId);
340       Если (!bReceiverHasOutputAssignedForThisTile)
342         Объявляет — FDisplayClusterConfigurationMediaUniformTileInput& NewTile = NewInputGroup.Tiles.AddDefaulted_GetRef();
344         Записывает в NewTile.Position значение Tile
345         Записывает в NewTile.MediaSource значение NewObject<UMediaSource>(Parameters.Owner, MediaSource->GetClass(), NAME_None, MediaObjectFlags)
356 Вызывает Parameters.OutputGroups->Reset(TilesAmount)
359 Цикл — for (int32 TileX = 0; TileX < Parameters.SplitLayout->X; ++TileX)
361   Цикл — for (int32 TileY = 0; TileY < Parameters.SplitLayout->Y; ++TileY)
364     Объявляет — FDisplayClusterConfigurationMediaTiledOutputGroup& NewOutputGroup = Parameters.OutputGroups->AddDefaulted_GetRef();
367     Объявляет — const FIntPoint Tile{ TileX, TileY };
368     Объявляет — const int32 SenderNodesAmount = OutputMapping[Tile].ClusterNodes.Num();
370     Если (SenderNodesAmount >= 1)
372       Объявляет — const FString& SenderNodeId = *OutputMapping[Tile].ClusterNodes.CreateConstIterator();
373       Вызывает NewOutputGroup.ClusterNodes.ItemNames.Add(SenderNodeId)
376       Если (SenderNodesAmount > 1)
378         Вызывает OutWarnings.Add(FString::Printf(TEXT("Too many (%d) senders found for tile '%dx%d'. A single one is set up: %s"), SenderNodesAmount, TileX, TileY, *SenderNodeId))
382     Иначе
384       Вызывает OutErrors.Add(FString::Printf(TEXT("No senders found for tile '%dx%d'"), TileX, TileY))
388     Объявляет — FDisplayClusterConfigurationMediaUniformTileOutput& NewTileInGroup = NewOutputGroup.Tiles.AddDefaulted_GetRef();
389     Записывает в NewTileInGroup.Position значение Tile
390     Записывает в NewTileInGroup.MediaOutput значение NewObject<UMediaOutput>(Parameters.Owner, MediaOutput->GetClass(), NAME_None, MediaObjectFlags)
394 Возвращает true
```

<a id="sym-805007"></a>

## SMediaTilesConfigurationDialog::ApplyConfiguration_LocalMulticast

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 397 · function

```
bool SMediaTilesConfigurationDialog::ApplyConfiguration_LocalMulticast(TArray<FString> & OutErrors,TArray<FString> & OutWarnings)
```

AST · строки 397–554

```
425 Записывает в *Parameters.SplitLayout значение Accepted + FIntPoint{ 1, 1 }
428 Объявляет — const TSet<FString>& AllReceivers = InputSelection;
431 Объявляет — TSet<FString> AllSenders;
432 Перебор — for (const TPair<FIntPoint, FOutputMappingData>& TileData : OutputMapping)
434   Вызывает AllSenders.Append(TileData.Value.ClusterNodes)
438 Объявляет — TSet<FString> HostsWithMedia;
440 Объявляет — const TSet<FString> AllNodes = AllSenders.Union(AllReceivers);
441 Перебор — for (const FString& NodeId : AllNodes)
443   Если (const FString* Host = NodeToHostMap.Find(NodeId))
445     Вызывает HostsWithMedia.Add(*Host)
451 Объявляет — const EObjectFlags MediaObjectFlags = Parameters.Owner->IsInBlueprint() ? RF_Public | RF_Transactional | RF_ArchetypeObject : RF_Public | RF_Transactional;
455 Объявляет — const int32 TilesAmount = Parameters.SplitLayout->X * Parameters.SplitLayout->Y;
458 Вызывает Parameters.InputGroups->Reset(AllReceivers.Num())
459 Вызывает Parameters.OutputGroups->Reset(HostsWithMedia.Num() * TilesAmount)
462 Перебор — for (const FString& Host : HostsWithMedia)
469   Объявляет — const TSet<FString> ReceiversOnThisHost = HostToNodesMap[Host].Intersect(AllReceivers);
472   Если (ReceiversOnThisHost.IsEmpty())
474     Вызывает OutErrors.Add(FString::Printf(TEXT("No receivers found on host '%s'"), *Host))
478   Перебор — for (const FString& ReceiverId : ReceiversOnThisHost)
481     Объявляет — FDisplayClusterConfigurationMediaTiledInputGroup& NewInputGroup = Parameters.InputGroups->AddDefaulted_GetRef();
484     Вызывает NewInputGroup.ClusterNodes.ItemNames.Add(ReceiverId)
487     Цикл — for (int32 TileX = 0; TileX < Parameters.SplitLayout->X; ++TileX)
489       Цикл — for (int32 TileY = 0; TileY < Parameters.SplitLayout->Y; ++TileY)
491         Объявляет — const FIntPoint Tile{ TileX, TileY };
494         Объявляет — const bool bReceiverHasOutputAssignedForThisTile = OutputMapping[Tile].ClusterNodes.Contains(ReceiverId);
495         Если (!bReceiverHasOutputAssignedForThisTile)
497           Объявляет — FDisplayClusterConfigurationMediaUniformTileInput& NewTile = NewInputGroup.Tiles.AddDefaulted_GetRef();
499           Записывает в NewTile.Position значение Tile
500           Записывает в NewTile.MediaSource значение NewObject<UMediaSource>(Parameters.Owner, MediaSource->GetClass(), NAME_None, MediaObjectFlags)
511   Цикл — for (int32 TileX = 0; TileX < Parameters.SplitLayout->X; ++TileX)
513     Цикл — for (int32 TileY = 0; TileY < Parameters.SplitLayout->Y; ++TileY)
515       Объявляет — const FIntPoint Tile{ TileX, TileY };
518       Объявляет — FDisplayClusterConfigurationMediaTiledOutputGroup& NewOutputGroup = Parameters.OutputGroups->AddDefaulted_GetRef();
521       Объявляет — const TSet<FString>& AllSendersMappedToThisTile = OutputMapping[Tile].ClusterNodes;
522       Объявляет — const TSet<FString> AllSendersOnThisHost = AllSenders.Intersect(HostToNodesMap[Host]);
523       Объявляет — const TSet<FString> SendersOfThisTile = AllSendersOnThisHost.Intersect(AllSendersMappedToThisTile);
526       Объявляет — const int32 AmountOfSendersAssignedForThisTile = SendersOfThisTile.Num();
527       Если (AmountOfSendersAssignedForThisTile >= 1)
529         Объявляет — const FString& SenderNodeId = *SendersOfThisTile.CreateConstIterator();
530         Вызывает NewOutputGroup.ClusterNodes.ItemNames.Add(SenderNodeId)
533         Если (AmountOfSendersAssignedForThisTile > 1)
535           Вызывает OutWarnings.Add(FString::Printf(TEXT("Too many (%d) senders found for tile '%dx%d' on host '%s'"), AmountOfSendersAssignedForThisTile, TileX, TileY, *Host))
539       Иначе
541         Вызывает OutErrors.Add(FString::Printf(TEXT("No senders found for tile '%dx%d' on host '%s'"), TileX, TileY, *Host))
546       Объявляет — FDisplayClusterConfigurationMediaUniformTileOutput& NewTileInGroup = NewOutputGroup.Tiles.AddDefaulted_GetRef();
547       Записывает в NewTileInGroup.Position значение Tile
548       Записывает в NewTileInGroup.MediaOutput значение NewObject<UMediaOutput>(Parameters.Owner, MediaOutput->GetClass(), NAME_None, MediaObjectFlags)
553 Возвращает true
```

<a id="sym-805008"></a>

## SMediaTilesConfigurationDialog::GenerateIssuesFoundMessage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 556 · function

```
void SMediaTilesConfigurationDialog::GenerateIssuesFoundMessage(const TArray<FString> & Errors,const TArray<FString> & Warnings,FText & OutMessage) const
```

AST · строки 556–586

```
558 Объявляет — FString Temp;
559 Вызывает Temp.Reserve(512)
561 Обновляет Temp операцией += с UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextMsgConfigurationFeedbackBegin.ToString()
562 Обновляет Temp операцией += с TEXT("\n\n")
564 Если (!Errors.IsEmpty())
566   Обновляет Temp операцией += с TEXT("Errors:\n")
567   Перебор — for (const FString& Message : Errors)
569     Обновляет Temp операцией += с FString::Printf(TEXT("- %s\n"), *Message)
573 Если (!Warnings.IsEmpty())
575   Обновляет Temp операцией += с TEXT("Warnings:\n")
576   Перебор — for (const FString& Message : Warnings)
578     Обновляет Temp операцией += с FString::Printf(TEXT("- %s\n"), *Message)
582 Обновляет Temp операцией += с TEXT("\n\n")
583 Обновляет Temp операцией += с UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextMsgConfigurationFeedbackEnd.ToString()
585 Записывает в OutMessage значение FText::FromString(Temp)
```

<a id="sym-805009"></a>

## SMediaTilesConfigurationDialog::IsMediaObjectSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 588 · function

```
bool SMediaTilesConfigurationDialog::IsMediaObjectSupported(const UObject * MediaObject) const
```

AST · строки 588–597

```
590 Объявляет — const TArray<IDisplayClusterModularFeatureMediaInitializer*> MediaInitializers = FDisplayClusterConfiguratorMediaUtils::Get().GetMediaInitializers();
591 Объявляет — const bool bSupported = MediaInitializers.ContainsByPredicate([MediaObject](IDisplayClusterModularFeatureMediaInitializer* Initializer) { return Initializer ? Initializer->IsMediaObjectSupported(MediaObject) : false; });
596 Возвращает bSupported
```

<a id="sym-805010"></a>

## SMediaTilesConfigurationDialog::IsMediaObjectSupported::__anon2250e5ae0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 592 · function

```
SMediaTilesConfigurationDialog::IsMediaObjectSupported::__anon2250e5ae0102(IDisplayClusterModularFeatureMediaInitializer* Initializer)
```

Лямбда AST · строки 592–594

```
591 Захват лямбды — [MediaObject]
593 Возвращает Initializer ? Initializer->IsMediaObjectSupported(MediaObject) : false
```

<a id="sym-805011"></a>

## SMediaTilesConfigurationDialog::AreMediaObjectsCompatible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 599 · function

```
bool SMediaTilesConfigurationDialog::AreMediaObjectsCompatible(const UObject * InMediaSource,const UObject * InMediaOutput) const
```

AST · строки 599–608

```
601 Объявляет — const TArray<IDisplayClusterModularFeatureMediaInitializer*> MediaInitializers = FDisplayClusterConfiguratorMediaUtils::Get().GetMediaInitializers();
602 Объявляет — const bool bCompatible = MediaInitializers.ContainsByPredicate([InMediaSource, InMediaOutput](IDisplayClusterModularFeatureMediaInitializer* Initializer) { return Initializer ? Initializer->AreMediaObjectsCompatible(InMediaSource, InMediaOutput) : false; });
607 Возвращает bCompatible
```

<a id="sym-805012"></a>

## SMediaTilesConfigurationDialog::AreMediaObjectsCompatible::__anon2250e5ae0202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 603 · function

```
SMediaTilesConfigurationDialog::AreMediaObjectsCompatible::__anon2250e5ae0202(IDisplayClusterModularFeatureMediaInitializer* Initializer)
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [InMediaSource, InMediaOutput]
604 Возвращает Initializer ? Initializer->AreMediaObjectsCompatible(InMediaSource, InMediaOutput) : false
```

<a id="sym-805013"></a>

## SMediaTilesConfigurationDialog::GetMediaPropagationTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 610 · function

```
bool SMediaTilesConfigurationDialog::GetMediaPropagationTypes(const UObject * InMediaSource,const UObject * InMediaOutput,EMediaStreamPropagationType & OutPropagationFlags) const
```

AST · строки 610–624

```
613 Объявляет — const TArray<IDisplayClusterModularFeatureMediaInitializer*>& MediaInitializers = FDisplayClusterConfiguratorMediaUtils::Get().GetMediaInitializers();
614 Перебор — for (IDisplayClusterModularFeatureMediaInitializer* MediaInitializer : MediaInitializers)
617   Если (MediaInitializer && MediaInitializer->GetSupportedMediaPropagationTypes(InMediaSource, InMediaOutput, OutPropagationFlags))
619     Возвращает true
623 Возвращает false
```

<a id="sym-805014"></a>

## SMediaTilesConfigurationDialog::PageLayout_Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 630 · function

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageLayout_Build()
```

AST · строки 630–679

```
632 Объявляет — TSharedRef<SUniformGridPanel> LayoutGrid = SNew(SUniformGridPanel) .SlotPadding(1) .MinDesiredSlotWidth(LayoutGridCellSize) .MinDesiredSlotHeight(LayoutGridCellSize);
638 Цикл — for (int32 TileX = 0; TileX < MaxTilesAmount; ++TileX)
640   Цикл — for (int32 TileY = 0; TileY < MaxTilesAmount; ++TileY)
643     Объявляет — const FIntPoint Tile = { TileX, TileY };
646     Объявляет — TSharedRef<SButton> GridButton = SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(FText::FromString(FString::Printf(TEXT("%dx%d"), TileX + 1, TileY + 1))) .OnClicked(FOnClicked::CreateLambda([this, Tile]() { PageLayout_OnGridCellClicked(Tile); return FReply::Handled(); })) .OnHovered(FSimpleDelegate::CreateLambda([this, Tile]() { PageLayout_OnGridCellHovered(Tile); })) .OnUnhovered(FSimpleDelegate::CreateLambda([this]() { PageLayout_OnGridCellUnhovered(); }));
665     Вызывает LayoutGridButtons.Emplace(Tile, GridButton)
668     Операция — LayoutGrid->AddSlot(TileX, TileY) [ SNew(SBox) [ GridButton ] ]
678 Возвращает LayoutGrid
```

<a id="sym-805015"></a>

## SMediaTilesConfigurationDialog::PageLayout_Build::__anon2250e5ae0302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 651 · function

```
SMediaTilesConfigurationDialog::PageLayout_Build::__anon2250e5ae0302()
```

Лямбда AST · строки 651–654

```
650 Захват лямбды — [this, Tile]
652 Вызывает PageLayout_OnGridCellClicked(Tile)
653 Возвращает FReply::Handled()
```

<a id="sym-805016"></a>

## SMediaTilesConfigurationDialog::PageLayout_Build::__anon2250e5ae0402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 656 · function

```
SMediaTilesConfigurationDialog::PageLayout_Build::__anon2250e5ae0402()
```

Лямбда AST · строки 656–658

```
655 Захват лямбды — [this, Tile]
657 Вызывает PageLayout_OnGridCellHovered(Tile)
```

<a id="sym-805017"></a>

## SMediaTilesConfigurationDialog::PageLayout_Build::__anon2250e5ae0502

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 660 · function

```
SMediaTilesConfigurationDialog::PageLayout_Build::__anon2250e5ae0502()
```

Лямбда AST · строки 660–662

```
659 Захват лямбды — [this]
661 Вызывает PageLayout_OnGridCellUnhovered()
```

<a id="sym-805018"></a>

## SMediaTilesConfigurationDialog::PageLayout_OnEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 681 · function

```
void SMediaTilesConfigurationDialog::PageLayout_OnEnter()
```

Передаёт управление PageHint->SetText с аргументами UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageLayoutHeader. Сам вызов записан как отдельная инструкция.

AST · строки 681–684

```
683 Вызывает PageHint->SetText(UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageLayoutHeader)
```

<a id="sym-805019"></a>

## SMediaTilesConfigurationDialog::PageLayout_IsConfigurationValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 686 · function

```
bool SMediaTilesConfigurationDialog::PageLayout_IsConfigurationValid() const
```

AST · строки 686–690

```
689 Возвращает Accepted.X > 0 || Accepted.Y > 0
```

<a id="sym-805020"></a>

## SMediaTilesConfigurationDialog::PageLayout_OnGridCellClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 692 · function

```
void SMediaTilesConfigurationDialog::PageLayout_OnGridCellClicked(const FIntPoint & Tile)
```

AST · строки 692–699

```
694 Объявляет — const bool bInvalidChoice = (Tile == FIntPoint::ZeroValue);
696 Записывает в Accepted значение bInvalidChoice ? FIntPoint{ -1, -1 } : Tile
698 Вызывает PageLayout_RefreshGridLayout()
```

<a id="sym-805021"></a>

## SMediaTilesConfigurationDialog::PageLayout_OnGridCellHovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 701 · function

```
void SMediaTilesConfigurationDialog::PageLayout_OnGridCellHovered(const FIntPoint & Tile)
```

AST · строки 701–705

```
703 Записывает в Hovered значение Tile
704 Вызывает PageLayout_RefreshGridLayout()
```

<a id="sym-805022"></a>

## SMediaTilesConfigurationDialog::PageLayout_OnGridCellUnhovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 707 · function

```
void SMediaTilesConfigurationDialog::PageLayout_OnGridCellUnhovered()
```

AST · строки 707–711

```
709 Записывает в Hovered значение { -1, -1 }
710 Вызывает PageLayout_RefreshGridLayout()
```

<a id="sym-805023"></a>

## SMediaTilesConfigurationDialog::PageLayout_RefreshGridLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 713 · function

```
void SMediaTilesConfigurationDialog::PageLayout_RefreshGridLayout()
```

AST · строки 713–760

```
715 Объявляет — const FButtonStyle& ButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
717 Объявляет — const FSlateColor ColorAccepted { COLOR("#00FF00FF") };
718 Объявляет — const FSlateColor ColorProposed1 { COLOR("#00FF0080") };
719 Объявляет — const FSlateColor ColorProposed2 { FStyleColors::Foreground };
720 Объявляет — const FSlateColor ColorDefault { ButtonStyle.NormalForeground };
721 Объявляет — const FSlateColor ColorInvalid { FLinearColor::Red };
723 Объявляет — const bool bMatchesAccepted = (Accepted == Hovered);
725 Цикл — for (int32 XPos = 0; XPos < MaxTilesAmount; ++XPos)
727   Цикл — for (int32 YPos = 0; YPos < MaxTilesAmount; ++YPos)
729     Объявляет — const FSlateColor* NewColor = nullptr;
732     Если (XPos == 0 && YPos == 0 && Hovered == FIntPoint::ZeroValue)
734       Записывает в NewColor значение &ColorInvalid
737     Иначе
737       Если (XPos <= Hovered.X && YPos <= Hovered.Y && XPos <= Accepted.X && YPos <= Accepted.Y && !bMatchesAccepted)
739         Записывает в NewColor значение &ColorProposed1
742       Иначе
742         Если (XPos <= Hovered.X && YPos <= Hovered.Y && !bMatchesAccepted)
744           Записывает в NewColor значение &ColorProposed2
747         Иначе
747           Если (XPos <= Accepted.X && YPos <= Accepted.Y)
749             Записывает в NewColor значение &ColorAccepted
752           Иначе
754             Записывает в NewColor значение &ColorDefault
757     Вызывает LayoutGridButtons[{XPos, YPos}]->SetBorderBackgroundColor(*NewColor)
```

<a id="sym-805024"></a>

## SMediaTilesConfigurationDialog::PageMedia_Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 766 · function

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageMedia_Build()
```

AST · строки 766–860

```
768 Объявляет — TSharedRef<SVerticalBox> MediaObjectsPage = SNew(SVerticalBox);
771 Цикл — for (int32 Idx = 0; Idx < 2; ++Idx)
773   Операция — MediaObjectsPage->AddSlot() .Padding(5, 5) [ SNew(SBorder) .Visibility(EVisibility::All) .Content() [ SNew(SVerticalBox) // Media object row +SVerticalBox::Slot() .Padding(5, 5) [ SNew(SHorizontalBox) // Field name +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text( Idx == 0 ? UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaSource : UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaOutput) ] +SHorizontalBox::Slot() .MaxWidth(20) [ SNew(SSpacer) ] // Field value +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ContentPadding(0) .HasDownArrow(true) .OnGetMenuContent_Lambda([this, Idx]() { return PageMedia_BuildClassPicker(Idx == 0 ? UMediaSource::StaticClass() : UMediaOutput::StaticClass()); }) .ButtonContent() [ SAssignNew(Idx == 0 ? MediaSourceSelectedName : MediaOutputSelectedName, STextBlock) .Text(UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaComboboxNone) .ColorAndOpacity(FStyleColors::Foreground) ] ] ] // Media object status +SVerticalBox::Slot() .Padding(5, 5) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.f) [ SAssignNew(Idx == 0 ? MediaSourceStatusImage : MediaOutputStatusImage, SImage) .Image(nullptr) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SAssignNew(Idx == 0 ? MediaSourceStatusText : MediaOutputStatusText, STextBlock) ] ] ] ]
859 Возвращает MediaObjectsPage
```

<a id="sym-805025"></a>

## SMediaTilesConfigurationDialog::PageMedia_Build::__anon2250e5ae0602

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 818 · function

```
SMediaTilesConfigurationDialog::PageMedia_Build::__anon2250e5ae0602()
```

Лямбда AST · строки 818–820

```
817 Захват лямбды — [this, Idx]
819 Возвращает PageMedia_BuildClassPicker(Idx == 0 ? UMediaSource::StaticClass() : UMediaOutput::StaticClass())
```

<a id="sym-805026"></a>

## SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 862 · function

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker(UClass * FilterClass)
```

AST · строки 862–912

```
865 Операция — class FDisplayClusterConfiguratorMediaTypeFilter final : public IClassViewerFilter { public: explicit FDisplayClusterConfiguratorMediaTypeFilter(UClass* InRequiredBaseClass = nullptr) : RequiredBaseClass(InRequiredBaseClass) { } virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef<FClassViewerFilterFuncs> InFilterFuncs) override { static const EClassFlags FilterFlags = EClassFlags::CLASS_Abstract | EClassFlags::CLASS_Deprecated | EClassFlags::CLASS_Hidden | EClassFlags::CLASS_HideDropDown; return InClass && !InClass->HasAnyClassFlags(FilterFlags) && (RequiredBaseClass ? InClass->IsChildOf(RequiredBaseClass) : true); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData, TSharedRef<FClassViewerFilterFuncs> InFilterFuncs) override { return false; } private: /** Classes must have this base class to pass the filter. */ UClass* RequiredBaseClass = nullptr; }
888 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
890 Объявляет — FClassViewerInitializationOptions Options;
891 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
892 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
893 Записывает в Options.bShowNoneOption значение true
894 Записывает в Options.bIsActorsOnly значение false
895 Записывает в Options.bShowUnloadedBlueprints значение false
896 Вызывает Options.ClassFilters.Add(MakeShared<FDisplayClusterConfiguratorMediaTypeFilter>(FilterClass))
898 Объявляет — const bool bIsMediaSource = (FilterClass == UMediaSource::StaticClass());
901 Объявляет — const TSharedRef<SWidget> ClassViewer = ClassViewerModule.CreateClassViewer( Options, FOnClassPicked::CreateSP(this, FilterClass == UMediaSource::StaticClass() ? &SMediaTilesConfigurationDialog::PageMedia_OnMediaSourceChanged : &SMediaTilesConfigurationDialog::PageMedia_OnMediaOutputChanged) );
908 Возвращает SNew(SBox) [ ClassViewer ]
```

<a id="sym-805027"></a>

## SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker::FDisplayClusterConfiguratorMediaTypeFilter::FDisplayClusterConfiguratorMediaTypeFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 868 · function

```
SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker::FDisplayClusterConfiguratorMediaTypeFilter::FDisplayClusterConfiguratorMediaTypeFilter(UClass * InRequiredBaseClass=nullptr)
```

AST · строки 868–870

```
869 Инициализирует — : RequiredBaseClass(InRequiredBaseClass)
870 Пустое тело функции.
```

<a id="sym-805028"></a>

## SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker::FDisplayClusterConfiguratorMediaTypeFilter::IsClassAllowed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 872 · function

```
bool SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker::FDisplayClusterConfiguratorMediaTypeFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 872–876

```
874 Объявляет — static const EClassFlags FilterFlags = EClassFlags::CLASS_Abstract | EClassFlags::CLASS_Deprecated | EClassFlags::CLASS_Hidden | EClassFlags::CLASS_HideDropDown;
875 Возвращает InClass && !InClass->HasAnyClassFlags(FilterFlags) && (RequiredBaseClass ? InClass->IsChildOf(RequiredBaseClass) : true)
```

<a id="sym-805029"></a>

## SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker::FDisplayClusterConfiguratorMediaTypeFilter::IsUnloadedClassAllowed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 878 · function

```
bool SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker::FDisplayClusterConfiguratorMediaTypeFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 878–881

```
880 Возвращает false
```

<a id="sym-805030"></a>

## SMediaTilesConfigurationDialog::PageMedia_OnCanShow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 914 · function

```
bool SMediaTilesConfigurationDialog::PageMedia_OnCanShow() const
```

Возвращает результат PageLayout_IsConfigurationValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает PageLayout_IsConfigurationValid()
```

<a id="sym-805031"></a>

## SMediaTilesConfigurationDialog::PageMedia_OnEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 919 · function

```
void SMediaTilesConfigurationDialog::PageMedia_OnEnter()
```

Передаёт управление PageHint->SetText с аргументами UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaHeader. Сам вызов записан как отдельная инструкция.

AST · строки 919–922

```
921 Вызывает PageHint->SetText(UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaHeader)
```

<a id="sym-805032"></a>

## SMediaTilesConfigurationDialog::PageMedia_IsConfigurationValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 924 · function

```
bool SMediaTilesConfigurationDialog::PageMedia_IsConfigurationValid() const
```

AST · строки 924–929

```
927 Объявляет — const bool bMediaObjectsCompatible = AreMediaObjectsCompatible(MediaSource.Get(), MediaOutput.Get());
928 Возвращает bMediaObjectsCompatible
```

<a id="sym-805033"></a>

## SMediaTilesConfigurationDialog::PageMedia_OnMediaSourceChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 931 · function

```
void SMediaTilesConfigurationDialog::PageMedia_OnMediaSourceChanged(UClass * InNewClass)
```

AST · строки 931–949

```
934 Если (InNewClass && InNewClass->IsChildOf<UMediaSource>())
936   Вызывает MediaSource.Reset(NewObject<UMediaSource>(GetTransientPackage(), InNewClass))
937   Вызывает MediaSourceSelectedName->SetText(InNewClass->GetDisplayNameText())
939 Иначе
941   Вызывает MediaSource.Reset()
942   Вызывает MediaSourceSelectedName->SetText(UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaComboboxNone)
946 Вызывает PageMedia_UpdateMessage()
948 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-805034"></a>

## SMediaTilesConfigurationDialog::PageMedia_OnMediaOutputChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 951 · function

```
void SMediaTilesConfigurationDialog::PageMedia_OnMediaOutputChanged(UClass * InNewClass)
```

AST · строки 951–969

```
954 Если (InNewClass && InNewClass->IsChildOf<UMediaOutput>())
956   Вызывает MediaOutput.Reset(NewObject<UMediaOutput>(GetTransientPackage(), InNewClass))
957   Вызывает MediaOutputSelectedName->SetText(InNewClass->GetDisplayNameText())
959 Иначе
961   Вызывает MediaOutput.Reset()
962   Вызывает MediaOutputSelectedName->SetText(UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaComboboxNone)
966 Вызывает PageMedia_UpdateMessage()
968 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-805035"></a>

## SMediaTilesConfigurationDialog::PageMedia_UpdateMessage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 971 · function

```
void SMediaTilesConfigurationDialog::PageMedia_UpdateMessage()
```

AST · строки 971–1035

```
973 Если (!MediaSource)
975   Вызывает MediaSourceStatusImage->SetImage(nullptr)
976   Вызывает MediaSourceStatusText->SetText(FText::GetEmpty())
979 Если (!MediaOutput)
981   Вызывает MediaOutputStatusImage->SetImage(nullptr)
982   Вызывает MediaOutputStatusText->SetText(FText::GetEmpty())
985 Объявляет — const FSlateBrush* StatusImageOk = FAppStyle::Get().GetBrush("EditorViewport.LightingOnlyMode");
986 Объявляет — const FSlateBrush* StatusImageWarn = FAppStyle::Get().GetBrush("Level.LightingScenarioNotIcon16x");
989 Записывает в MediaPropagationTypes значение EMediaStreamPropagationType::None
992 Если ((MediaSource && !MediaOutput) || (!MediaSource && MediaOutput))
994   Объявляет — const UObject* CurrentObject = (MediaSource.IsValid() ? Cast<UObject>(MediaSource.Get()) : Cast<UObject>(MediaOutput.Get()));
996   Объявляет — const TSharedPtr<SImage>& StatusImage = (MediaSource.IsValid() ? MediaSourceStatusImage : MediaOutputStatusImage);
997   Объявляет — const TSharedPtr<STextBlock>& StatusText = (MediaSource.IsValid() ? MediaSourceStatusText : MediaOutputStatusText);
999   Объявляет — const bool bIsObjectSupported = IsMediaObjectSupported(CurrentObject);
1001   Вызывает StatusImage->SetImage(bIsObjectSupported ? StatusImageOk : StatusImageWarn)
1003   Вызывает StatusText->SetColorAndOpacity(bIsObjectSupported ? FLinearColor::Green : FLinearColor::Yellow)
1005   Вызывает StatusText->SetText(bIsObjectSupported ? UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaStatusOk : UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaStatusNotSupp)
1011 Иначе
1011   Если (MediaSource && MediaOutput)
1013     Объявляет — const bool bAreObjectsCompatible = AreMediaObjectsCompatible(MediaSource.Get(), MediaOutput.Get());
1015     Объявляет — TSharedPtr<SImage>* StatusImage[] = { &MediaSourceStatusImage, &MediaOutputStatusImage };
1016     Объявляет — TSharedPtr<STextBlock>* StatusText[] = { &MediaSourceStatusText , &MediaOutputStatusText };
1018     Цикл — for (int32 Idx = 0; Idx < 2; ++Idx)
1020       Вызывает (*StatusImage[Idx])->SetImage(bAreObjectsCompatible ? StatusImageOk : StatusImageWarn)
1022       Вызывает (*StatusText[Idx])->SetColorAndOpacity(bAreObjectsCompatible ? FLinearColor::Green : FLinearColor::Yellow)
1024       Вызывает (*StatusText[Idx])->SetText(bAreObjectsCompatible ? UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaStatusOk : UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageMediaNotCompatOrNotSupp)
1030     Если (bAreObjectsCompatible)
1032       Вызывает GetMediaPropagationTypes(MediaSource.Get(), MediaOutput.Get(), MediaPropagationTypes)
```

<a id="sym-805036"></a>

## SMediaTilesConfigurationDialog::PageNodes_Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1041 · function

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageNodes_Build()
```

AST · строки 1041–1078

```
1043 Возвращает SNew(SHorizontalBox) // Output nodes that produce the tiles +SHorizontalBox::Slot() .Padding(2) [ SNew(SBorder) .OnMouseButtonDown_Lambda([this](const FGeometry& Geometry, const FPointerEvent& MouseEvent) { return PageNodes_OnMouseButtonDown(Geometry, MouseEvent, true); }) [ PageNodes_BuildSelSection( UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesSectionOutputHeader, NodesAllowedForOutput, OutputSelection) ] ] // Input nodes that receive all the tiles and compose the full frame +SHorizontalBox::Slot() .Padding(2) [ SNew(SBorder) .OnMouseButtonDown_Lambda([this](const FGeometry& Geometry, const FPointerEvent& MouseEvent) { return PageNodes_OnMouseButtonDown(Geometry, MouseEvent, false); }) [ PageNodes_BuildSelSection( UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesSectionInputHeader, NodesAllowedForInput, InputSelection) ] ]
```

<a id="sym-805037"></a>

## SMediaTilesConfigurationDialog::PageNodes_Build::__anon2250e5ae0702

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1051 · function

```
SMediaTilesConfigurationDialog::PageNodes_Build::__anon2250e5ae0702(const FGeometry& Geometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 1051–1053

```
1050 Захват лямбды — [this]
1052 Возвращает PageNodes_OnMouseButtonDown(Geometry, MouseEvent, true)
```

<a id="sym-805038"></a>

## SMediaTilesConfigurationDialog::PageNodes_Build::__anon2250e5ae0802

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1068 · function

```
SMediaTilesConfigurationDialog::PageNodes_Build::__anon2250e5ae0802(const FGeometry& Geometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 1068–1070

```
1067 Захват лямбды — [this]
1069 Возвращает PageNodes_OnMouseButtonDown(Geometry, MouseEvent, false)
```

<a id="sym-805039"></a>

## SMediaTilesConfigurationDialog::PageNodes_BuildSelSection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1080 · function

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageNodes_BuildSelSection(const FText & Header,const TSet<FString> & AllowedItems,TSet<FString> & CurrentSelection)
```

AST · строки 1080–1118

```
1082 Объявляет — TSharedRef<SVerticalBox> Section = SNew(SVerticalBox);
1085 Операция — Section->AddSlot() .Padding(5) .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(Header) ]
1096 Операция — Section->AddSlot() .MaxHeight(10) [ SNew(SSpacer) ]
1103 Операция — Section->AddSlot() .Padding(5, 3) .MaxHeight(400) .AutoHeight() [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) +SScrollBox::Slot() [ PageNodes_BuildNodePicker(AllowedItems, CurrentSelection) ] ]
1117 Возвращает Section
```

<a id="sym-805040"></a>

## SMediaTilesConfigurationDialog::PageNodes_BuildNodePicker

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1120 · function

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageNodes_BuildNodePicker(const TSet<FString> & AllowedItems,TSet<FString> & CurrentSelection)
```

AST · строки 1120–1160

```
1122 Объявляет — TSharedRef<SVerticalBox> NodePicker = SNew(SVerticalBox);
1125 Перебор — for (const FString& NodeId : AllowedItems)
1127   Операция — NodePicker->AddSlot() .AutoHeight() .Padding(3) [ SNew(SCheckBox) .Padding(5) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .CheckBoxContentUsesAutoWidth(true) .IsChecked_Lambda([NodeId, &CurrentSelection]() { return CurrentSelection.Contains(NodeId) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([NodeId, &CurrentSelection](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { CurrentSelection.Add(NodeId); } else { CurrentSelection.Remove(NodeId); } }) .Content() [ SNew(STextBlock) .Text(FText::FromString(NodeId)) .AutoWrapText(true) ] ]
1159 Возвращает NodePicker
```

<a id="sym-805041"></a>

## SMediaTilesConfigurationDialog::PageNodes_BuildNodePicker::__anon2250e5ae0902

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1136 · function

```
SMediaTilesConfigurationDialog::PageNodes_BuildNodePicker::__anon2250e5ae0902()
```

Лямбда AST · строки 1136–1138

```
1135 Захват лямбды — [NodeId, &CurrentSelection]
1137 Возвращает CurrentSelection.Contains(NodeId) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-805042"></a>

## SMediaTilesConfigurationDialog::PageNodes_BuildNodePicker::__anon2250e5ae0a02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1140 · function

```
SMediaTilesConfigurationDialog::PageNodes_BuildNodePicker::__anon2250e5ae0a02(ECheckBoxState NewState)
```

Лямбда AST · строки 1140–1149

```
1139 Захват лямбды — [NodeId, &CurrentSelection]
1141 Если (NewState == ECheckBoxState::Checked)
1143   Вызывает CurrentSelection.Add(NodeId)
1145 Иначе
1147   Вызывает CurrentSelection.Remove(NodeId)
```

<a id="sym-805043"></a>

## SMediaTilesConfigurationDialog::PageNodes_OnMouseButtonDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1162 · function

```
FReply SMediaTilesConfigurationDialog::PageNodes_OnMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & PointerEvent,bool bOutputSelection)
```

AST · строки 1162–1171

```
1164 Если (PointerEvent.GetEffectingButton() == EKeys::RightMouseButton)
1166   Вызывает PageNodes_CreateContextMenu(PointerEvent.GetScreenSpacePosition(), bOutputSelection)
1167   Возвращает FReply::Handled()
1170 Возвращает FReply::Unhandled()
```

<a id="sym-805044"></a>

## SMediaTilesConfigurationDialog::PageNodes_CreateContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1173 · function

```
void SMediaTilesConfigurationDialog::PageNodes_CreateContextMenu(const FVector2D & CursorPosition,bool bOutputSelection)
```

AST · строки 1173–1333

```
1175 Объявляет — constexpr bool bCloseAfterSelection = true;
1176 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
1180 Объявляет — const FName SectionName = TEXT("General");
1182 Вызывает MenuBuilder.BeginSection(SectionName)
1184 Вызывает MenuBuilder.AddWidget( SNew(STextBlock) .Text(FText::FromName(SectionName)), FText(), true )
1192 Вызывает MenuBuilder.AddMenuEntry( UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuSelectAll, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaTilesConfigurationDialog::PageNodes_Menu_OnChangeSelectionAll, bOutputSelection, true) ) )
1202 Вызывает MenuBuilder.AddMenuEntry( UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuDeselectAll, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaTilesConfigurationDialog::PageNodes_Menu_OnChangeSelectionAll, bOutputSelection, false) ) )
1211 Вызывает MenuBuilder.EndSection()
1216 Объявляет — const FName SectionName = TEXT("On-screen nodes");
1218 Вызывает MenuBuilder.BeginSection(SectionName)
1220 Вызывает MenuBuilder.AddWidget( SNew(STextBlock) .Text(FText::FromName(SectionName)), FText(), true )
1228 Вызывает MenuBuilder.AddMenuEntry( UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuSelectAll, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectDeselectAllOnOffscreen, bOutputSelection, true, false) ) )
1238 Вызывает MenuBuilder.AddMenuEntry( UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuDeselectAll, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectDeselectAllOnOffscreen, bOutputSelection, false, false) ) )
1247 Вызывает MenuBuilder.EndSection()
1252 Объявляет — const FName SectionName = TEXT("Off-screen nodes");
1254 Вызывает MenuBuilder.BeginSection(SectionName)
1256 Вызывает MenuBuilder.AddWidget( SNew(STextBlock) .Text(FText::FromName(SectionName)), FText(), true )
1264 Вызывает MenuBuilder.AddMenuEntry( UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuSelectAll, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectDeselectAllOnOffscreen, bOutputSelection, true, true) ) )
1274 Вызывает MenuBuilder.AddMenuEntry( UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuDeselectAll, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectDeselectAllOnOffscreen, bOutputSelection, false, true) ) )
1283 Вызывает MenuBuilder.EndSection()
1288 Объявляет — const FName SectionName = TEXT("Extra");
1290 Вызывает MenuBuilder.BeginSection(SectionName)
1292 Вызывает MenuBuilder.AddWidget( SNew(STextBlock) .Text(FText::FromName(SectionName)), FText(), true )
1300 Вызывает MenuBuilder.AddMenuEntry( bOutputSelection ? UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuSelectAllNoReceivers : UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuSelectAllNoSenders, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectAllExceptOfCounterpart, bOutputSelection) ) )
1312 Вызывает MenuBuilder.AddMenuEntry( bOutputSelection ? UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuDeselectReceivers : UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesMenuDeselectSenders, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaTilesConfigurationDialog::PageNodes_Menu_OnDeselectAllFromCounterpart, bOutputSelection) ) )
1323 Вызывает MenuBuilder.EndSection()
1327 Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), MenuBuilder.MakeWidget(), CursorPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-805045"></a>

## SMediaTilesConfigurationDialog::PageNodes_Menu_OnChangeSelectionAll

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1335 · function

```
void SMediaTilesConfigurationDialog::PageNodes_Menu_OnChangeSelectionAll(bool bOutputSelection,bool bSelected)
```

AST · строки 1335–1350

```
1338 Объявляет — TSet<FString>& CurrentSet = bOutputSelection ? OutputSelection : InputSelection;
1340 Объявляет — const TSet<FString>& AllowedSet = bOutputSelection ? NodesAllowedForOutput : NodesAllowedForInput;
1343 Вызывает CurrentSet.Reset()
1346 Если (bSelected)
1348   Записывает в CurrentSet значение AllowedSet
```

<a id="sym-805046"></a>

## SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectAllExceptOfCounterpart

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1352 · function

```
void SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectAllExceptOfCounterpart(bool bOutputSelection)
```

AST · строки 1352–1364

```
1355 Объявляет — TSet<FString>& SetA = bOutputSelection ? OutputSelection : InputSelection;
1357 Объявляет — const TSet<FString>& SetB = bOutputSelection ? InputSelection : OutputSelection;
1359 Объявляет — const TSet<FString>& AllowedSetA = bOutputSelection ? NodesAllowedForOutput : NodesAllowedForInput;
1363 Записывает в SetA значение AllowedSetA.Difference(SetB)
```

<a id="sym-805047"></a>

## SMediaTilesConfigurationDialog::PageNodes_Menu_OnDeselectAllFromCounterpart

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1366 · function

```
void SMediaTilesConfigurationDialog::PageNodes_Menu_OnDeselectAllFromCounterpart(bool bOutputSelection)
```

AST · строки 1366–1375

```
1369 Объявляет — TSet<FString>& SetA = bOutputSelection ? OutputSelection : InputSelection;
1371 Объявляет — const TSet<FString>& SetB = bOutputSelection ? InputSelection : OutputSelection;
1374 Записывает в SetA значение SetA.Difference(SetB)
```

<a id="sym-805048"></a>

## SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectDeselectAllOnOffscreen

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1377 · function

```
void SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectDeselectAllOnOffscreen(bool bOutputSelection,bool bSelect,bool bOffscreen)
```

AST · строки 1377–1401

```
1380 Объявляет — TSet<FString>& CurrentSet = bOutputSelection ? OutputSelection : InputSelection;
1382 Объявляет — const TSet<FString>& AllowedSet = bOutputSelection ? NodesAllowedForOutput : NodesAllowedForInput;
1385 Объявляет — const TSet<FString> DesiredNodes = bOffscreen ? // All offscreen nodes allowed for this section (input or output) AllowedSet.Intersect(OffscreenNodes) : // All onscreen nodes allowed for this section (input or output) AllowedSet.Intersect(ClusterNodeIds.Difference(OffscreenNodes));
1391 Если (bSelect)
1394   Вызывает CurrentSet.Append(DesiredNodes)
1396 Иначе
1399   Записывает в CurrentSet значение CurrentSet.Difference(DesiredNodes)
```

<a id="sym-805049"></a>

## SMediaTilesConfigurationDialog::PageNodes_OnCanShow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1403 · function

```
bool SMediaTilesConfigurationDialog::PageNodes_OnCanShow() const
```

Возвращает результат PageMedia_IsConfigurationValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1403–1406

```
1405 Возвращает PageMedia_IsConfigurationValid()
```

<a id="sym-805050"></a>

## SMediaTilesConfigurationDialog::PageNodes_OnEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1408 · function

```
void SMediaTilesConfigurationDialog::PageNodes_OnEnter()
```

Передаёт управление PageHint->SetText с аргументами UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesHeader. Сам вызов записан как отдельная инструкция.

AST · строки 1408–1411

```
1410 Вызывает PageHint->SetText(UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageNodesHeader)
```

<a id="sym-805051"></a>

## SMediaTilesConfigurationDialog::PageNodes_IsConfigurationValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1413 · function

```
bool SMediaTilesConfigurationDialog::PageNodes_IsConfigurationValid() const
```

AST · строки 1413–1420

```
1417 Объявляет — const bool bHasInputAssigned = !InputSelection.IsEmpty();
1419 Возвращает bHasInputAssigned
```

<a id="sym-805052"></a>

## SMediaTilesConfigurationDialog::PageFinalization_Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1426 · function

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageFinalization_Build()
```

AST · строки 1426–1436

```
1429 Возвращает SNew(SBorder) [ SAssignNew(OutputMappingGrid, SUniformGridPanel) .SlotPadding(2) .MinDesiredSlotWidth(OutputMappingGridCellSize) .MinDesiredSlotHeight(OutputMappingGridCellSize) ]
```

<a id="sym-805053"></a>

## SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1438 · function

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonContent(const FIntPoint & Tile)
```

AST · строки 1438–1452

```
1440 Возвращает SNew(SBox) .MaxDesiredHeight(OutputMappingGridCellSize) .Content() [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) +SScrollBox::Slot() [ SAssignNew(OutputMapping[Tile].ButtonContentWidget, SVerticalBox) ] ]
```

<a id="sym-805054"></a>

## SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonDropdownContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1454 · function

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonDropdownContent(const FIntPoint & Tile)
```

AST · строки 1454–1517

```
1456 Объявляет — TSharedRef<SVerticalBox> NodePicker = SNew(SVerticalBox);
1459 Перебор — for (const FString& NodeId : ClusterNodeIds)
1461   Операция — NodePicker->AddSlot() .AutoHeight() .Padding(1) [ SNew(SCheckBox) .Padding(1) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .CheckBoxContentUsesAutoWidth(true) .IsChecked_Lambda([this, Tile, NodeId]() { const bool bSelected = OutputMapping[Tile].ClusterNodes.Contains(NodeId); return bSelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, Tile, NodeId](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { OutputMapping[Tile].ClusterNodes.Add(NodeId); } else { OutputMapping[Tile].ClusterNodes.Remove(NodeId); } // Update grid cell content PageFinalization_UpdateTileButtonContent(Tile); }) .Content() [ SNew(SBox) .Padding(3) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(STextBlock) .Text(FText::FromString(NodeId)) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .Font(FAppStyle::GetFontStyle("TinyText")) .AutoWrapText(true) ] ] ]
1505 Возвращает SNew(SBox) .MaxDesiredHeight(600) .Content() [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) +SScrollBox::Slot() [ NodePicker ] ]
```

<a id="sym-805055"></a>

## SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonDropdownContent::__anon2250e5ae0b02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1470 · function

```
SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonDropdownContent::__anon2250e5ae0b02()
```

Лямбда AST · строки 1470–1473

```
1469 Захват лямбды — [this, Tile, NodeId]
1471 Объявляет — const bool bSelected = OutputMapping[Tile].ClusterNodes.Contains(NodeId);
1472 Возвращает bSelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-805056"></a>

## SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonDropdownContent::__anon2250e5ae0c02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1475 · function

```
SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonDropdownContent::__anon2250e5ae0c02(ECheckBoxState NewState)
```

Лямбда AST · строки 1475–1487

```
1474 Захват лямбды — [this, Tile, NodeId]
1476 Если (NewState == ECheckBoxState::Checked)
1478   Вызывает OutputMapping[Tile].ClusterNodes.Add(NodeId)
1480 Иначе
1482   Вызывает OutputMapping[Tile].ClusterNodes.Remove(NodeId)
1486 Вызывает PageFinalization_UpdateTileButtonContent(Tile)
```

<a id="sym-805057"></a>

## SMediaTilesConfigurationDialog::PageFinalization_OnCanShow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1519 · function

```
bool SMediaTilesConfigurationDialog::PageFinalization_OnCanShow() const
```

Возвращает результат PageNodes_IsConfigurationValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1519–1522

```
1521 Возвращает PageNodes_IsConfigurationValid()
```

<a id="sym-805058"></a>

## SMediaTilesConfigurationDialog::PageFinalization_OnEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1524 · function

```
void SMediaTilesConfigurationDialog::PageFinalization_OnEnter()
```

AST · строки 1524–1539

```
1526 Вызывает PageHint->SetText(UE::DisplayClusterConfigurator::MediaTilesConfigurationDialog::Private::TextPageFinalizationHeader)
1529 Вызывает PageFinalization_ResetOutputMapping()
1532 Если (Parameters.bAutoPreconfigureOutputMapping)
1534   Вызывает PageFinalization_PresetupOutputs()
1538 Вызывает PageFinalization_RegenerateGrid()
```

<a id="sym-805059"></a>

## SMediaTilesConfigurationDialog::PageFinalization_ResetOutputMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1541 · function

```
void SMediaTilesConfigurationDialog::PageFinalization_ResetOutputMapping()
```

AST · строки 1541–1548

```
1544 Перебор — for (TPair<FIntPoint, FOutputMappingData>& TileData : OutputMapping)
1546   Вызывает TileData.Value.ClusterNodes.Reset()
```

<a id="sym-805060"></a>

## SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1550 · function

```
void SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs()
```

AST · строки 1550–1565

```
1553 Если (EnumHasAnyFlags(MediaPropagationTypes, EMediaStreamPropagationType::Multicast))
1555   Вызывает PageFinalization_PresetupOutputs_Multicast()
1557 Иначе
1557   Если (EnumHasAnyFlags(MediaPropagationTypes, EMediaStreamPropagationType::LocalMulticast))
1559     Вызывает PageFinalization_PresetupOutputs_LocalMulticast()
1561   Иначе
1563     Вызывает unimplemented()
```

<a id="sym-805061"></a>

## SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs_LocalMulticast

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1567 · function

```
void SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs_LocalMulticast()
```

AST · строки 1567–1620

```
1574 Объявляет — const int32 MaxSendersPerHost = (Accepted.X + 1) * (Accepted.Y + 1);
1577 Объявляет — TMultiMap<FString, FString> HostToSendersMap;
1578 Перебор — for (const FString& NodeId : OutputSelection)
1580   Если (const FString* Host = NodeToHostMap.Find(NodeId))
1582     Вызывает HostToSendersMap.Add(*Host, NodeId)
1587 Объявляет — TSet<FString> SenderHosts;
1588 Вызывает HostToSendersMap.GetKeys(SenderHosts)
1591 Перебор — for (const FString& SenderHost : SenderHosts)
1593   Объявляет — TArray<FString> SenderNodes;
1594   Вызывает HostToSendersMap.MultiFind(SenderHost, SenderNodes)
1597   Вызывает SenderNodes.Sort()
1600   Объявляет — int32 AssignedAmount = 0;
1603   Перебор — for (const FString& SenderNodeId : SenderNodes)
1606     Объявляет — const int32 TileX = AssignedAmount % (Accepted.X + 1);
1607     Объявляет — const int32 TileY = AssignedAmount / (Accepted.X + 1);
1608     Объявляет — const FIntPoint Tile { TileX, TileY };
1611     Вызывает OutputMapping[Tile].ClusterNodes.Add(SenderNodeId)
1614     Если (++AssignedAmount >= MaxSendersPerHost)
1616       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-805062"></a>

## SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs_Multicast

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1622 · function

```
void SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs_Multicast()
```

AST · строки 1622–1652

```
1630 Объявляет — const int32 MaxSendersPerHost = (Accepted.X + 1) * (Accepted.Y + 1);
1633 Объявляет — int32 AssignedAmount = 0;
1636 Перебор — for (const FString& SenderNodeId : OutputSelection)
1639   Объявляет — const int32 TileX = AssignedAmount % (Accepted.X + 1);
1640   Объявляет — const int32 TileY = AssignedAmount / (Accepted.X + 1);
1641   Объявляет — const FIntPoint Tile{ TileX, TileY };
1644   Вызывает OutputMapping[Tile].ClusterNodes.Add(SenderNodeId)
1647   Если (++AssignedAmount >= MaxSendersPerHost)
1649     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-805063"></a>

## SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1654 · function

```
void SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid()
```

AST · строки 1654–1706

```
1657 Вызывает OutputMappingGrid->ClearChildren()
1660 Цикл — for (int32 TileX = 0; TileX <= Accepted.X; ++TileX)
1662   Цикл — for (int32 TileY = 0; TileY <= Accepted.Y; ++TileY)
1664     Объявляет — const FIntPoint Tile{ TileX, TileY };
1665     Объявляет — FOutputMappingData& TileOutputMapping = OutputMapping[Tile];
1668     Объявляет — TSharedRef<SComboButton> GridButton = SNew(SComboButton) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .ContentPadding(3) .HasDownArrow(true) .ForegroundColor_Lambda([this, Tile]() { return PageFinalization_GetButtonColor(Tile); }) .ButtonColorAndOpacity_Lambda([this, Tile]() { return PageFinalization_GetButtonColor(Tile); }) .OnGetMenuContent_Lambda([this, Tile]() { return PageFinalization_BuildOutputTileButtonDropdownContent(Tile); }) .ButtonContent() [ PageFinalization_BuildOutputTileButtonContent(Tile) ];
1691     Записывает в TileOutputMapping.ButtonWidget значение GridButton
1694     Операция — OutputMappingGrid->AddSlot(TileX, TileY) [ SNew(SBox) [ GridButton ] ]
1703     Вызывает PageFinalization_UpdateTileButtonContent(Tile)
```

<a id="sym-805064"></a>

## SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid::__anon2250e5ae0d02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1674 · function

```
SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid::__anon2250e5ae0d02()
```

Лямбда AST · строки 1674–1676

```
1673 Захват лямбды — [this, Tile]
1675 Возвращает PageFinalization_GetButtonColor(Tile)
```

<a id="sym-805065"></a>

## SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid::__anon2250e5ae0e02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1678 · function

```
SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid::__anon2250e5ae0e02()
```

Лямбда AST · строки 1678–1680

```
1677 Захват лямбды — [this, Tile]
1679 Возвращает PageFinalization_GetButtonColor(Tile)
```

<a id="sym-805066"></a>

## SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid::__anon2250e5ae0f02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1682 · function

```
SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid::__anon2250e5ae0f02()
```

Лямбда AST · строки 1682–1684

```
1681 Захват лямбды — [this, Tile]
1683 Возвращает PageFinalization_BuildOutputTileButtonDropdownContent(Tile)
```

<a id="sym-805067"></a>

## SMediaTilesConfigurationDialog::PageFinalization_IsConfigurationValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1708 · function

```
bool SMediaTilesConfigurationDialog::PageFinalization_IsConfigurationValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1708–1715

```
1714 Возвращает true
```

<a id="sym-805068"></a>

## SMediaTilesConfigurationDialog::PageFinalization_UpdateTileButtonContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1717 · function

```
void SMediaTilesConfigurationDialog::PageFinalization_UpdateTileButtonContent(const FIntPoint & Tile)
```

AST · строки 1717–1734

```
1719 Объявляет — FOutputMappingData& TileData = OutputMapping[Tile];
1722 Вызывает TileData.ButtonContentWidget->ClearChildren()
1725 Перебор — for (const FString& NodeId : TileData.ClusterNodes)
1727   Операция — TileData.ButtonContentWidget->AddSlot() [ SNew(STextBlock) .Text(FText::FromString(NodeId)) .TextStyle(FAppStyle::Get(), "SmallButtonText") ]
```

<a id="sym-805069"></a>

## SMediaTilesConfigurationDialog::PageFinalization_GetButtonColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.cpp, строка 1736 · function

```
FSlateColor SMediaTilesConfigurationDialog::PageFinalization_GetButtonColor(const FIntPoint & Tile)
```

AST · строки 1736–1741

```
1739 Объявляет — const bool bNodesAssigned = !OutputMapping[Tile].ClusterNodes.IsEmpty();
1740 Возвращает bNodesAssigned ? FLinearColor::Green : FLinearColor::Yellow
```

<a id="sym-805070"></a>

## FMediaTilesConfigurationDialogParameters::Validate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 52 · function

```
bool FMediaTilesConfigurationDialogParameters::Validate() const
```

AST · строки 52–57

```
54 Объявляет — const bool bIsValid = ConfigData && Owner && SplitLayout && InputGroups && OutputGroups;
55 Вызывает checkSlow(bIsValid)
56 Возвращает bIsValid
```

<a id="sym-805071"></a>

## SMediaTilesConfigurationDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 68 · function

```
SMediaTilesConfigurationDialog::SLATE_BEGIN_ARGS(SMediaTilesConfigurationDialog)
```

AST · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-805072"></a>

## SMediaTilesConfigurationDialog::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 70 · prototype

```
SMediaTilesConfigurationDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-805073"></a>

## SMediaTilesConfigurationDialog::WasConfigurationCompleted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 77 · prototype

```
bool SMediaTilesConfigurationDialog::WasConfigurationCompleted() const
```

[Разбор связанной реализации](symbols-0805.md#sym-805000)

Комментарий исходника

```
Returns true if configuration was completed.
```

<a id="sym-805074"></a>

## SMediaTilesConfigurationDialog::InitializeInternals

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 82 · prototype

```
void SMediaTilesConfigurationDialog::InitializeInternals()
```

[Разбор связанной реализации](symbols-0806.md#sym-805001)

Комментарий исходника

```
Initializes internal data.
```

<a id="sym-805075"></a>

## SMediaTilesConfigurationDialog::IsFinishButtonEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 85 · prototype

```
bool SMediaTilesConfigurationDialog::IsFinishButtonEnabled() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805002)

Комментарий исходника

```
Returns true if 'Finish' button should be active.
```

<a id="sym-805076"></a>

## SMediaTilesConfigurationDialog::OnFinishButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 88 · prototype

```
void SMediaTilesConfigurationDialog::OnFinishButtonClicked()
```

[Разбор связанной реализации](symbols-0806.md#sym-805003)

Комментарий исходника

```
'Finish' button handler.
```

<a id="sym-805077"></a>

## SMediaTilesConfigurationDialog::OnCancelButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 91 · prototype

```
void SMediaTilesConfigurationDialog::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0806.md#sym-805004)

Комментарий исходника

```
'Cancel' button handler.
```

<a id="sym-805078"></a>

## SMediaTilesConfigurationDialog::ApplyConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 96 · prototype

```
bool SMediaTilesConfigurationDialog::ApplyConfiguration(TArray<FString> & OutErrors,TArray<FString> & OutWarnings)
```

[Разбор связанной реализации](symbols-0806.md#sym-805005)

Комментарий исходника

```
Apply configuration entry point.
```

<a id="sym-805079"></a>

## SMediaTilesConfigurationDialog::ApplyConfiguration_Multicast

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 99 · prototype

```
bool SMediaTilesConfigurationDialog::ApplyConfiguration_Multicast(TArray<FString> & OutErrors,TArray<FString> & OutWarnings)
```

[Разбор связанной реализации](symbols-0806.md#sym-805006)

Комментарий исходника

```
Apply configuration for 'Multicast' media.
```

<a id="sym-805080"></a>

## SMediaTilesConfigurationDialog::ApplyConfiguration_LocalMulticast

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 102 · prototype

```
bool SMediaTilesConfigurationDialog::ApplyConfiguration_LocalMulticast(TArray<FString> & OutErrors,TArray<FString> & OutWarnings)
```

[Разбор связанной реализации](symbols-0806.md#sym-805007)

Комментарий исходника

```
Apply configuration for 'LocalMulticast' media.
```

<a id="sym-805081"></a>

## SMediaTilesConfigurationDialog::GenerateIssuesFoundMessage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 107 · prototype

```
void SMediaTilesConfigurationDialog::GenerateIssuesFoundMessage(const TArray<FString> & Errors,const TArray<FString> & Warnings,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805008)

Комментарий исходника

```
Helper function to generate a message with the issues found.
```

<a id="sym-805082"></a>

## SMediaTilesConfigurationDialog::IsMediaObjectSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 110 · prototype

```
bool SMediaTilesConfigurationDialog::IsMediaObjectSupported(const UObject * MediaObject) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805009)

Комментарий исходника

```
Helper function to check if specific media object is supported for auto-configuration
```

<a id="sym-805083"></a>

## SMediaTilesConfigurationDialog::AreMediaObjectsCompatible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 113 · prototype

```
bool SMediaTilesConfigurationDialog::AreMediaObjectsCompatible(const UObject * InMediaSource,const UObject * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805011)

Комментарий исходника

```
Helper function to check if specific media objects are compatible to each other
```

<a id="sym-805084"></a>

## SMediaTilesConfigurationDialog::GetMediaPropagationTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 116 · prototype

```
bool SMediaTilesConfigurationDialog::GetMediaPropagationTypes(const UObject * InMediaSource,const UObject * InMediaOutput,EMediaStreamPropagationType & OutPropagationFlags) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805013)

Комментарий исходника

```
Helper function to get media propagation types from a media initializer
```

<a id="sym-805085"></a>

## SMediaTilesConfigurationDialog::PageLayout_Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 125 · prototype

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageLayout_Build()
```

[Разбор связанной реализации](symbols-0806.md#sym-805014)

Комментарий исходника

```
Builds layout page.
```

<a id="sym-805086"></a>

## SMediaTilesConfigurationDialog::PageLayout_OnEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 128 · prototype

```
void SMediaTilesConfigurationDialog::PageLayout_OnEnter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805018)

Комментарий исходника

```
Callback on layout page enter.
```

<a id="sym-805087"></a>

## SMediaTilesConfigurationDialog::PageLayout_IsConfigurationValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 131 · prototype

```
bool SMediaTilesConfigurationDialog::PageLayout_IsConfigurationValid() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805019)

Комментарий исходника

```
Returns true if layout configuration is valid.
```

<a id="sym-805088"></a>

## SMediaTilesConfigurationDialog::PageLayout_OnGridCellClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 134 · prototype

```
void SMediaTilesConfigurationDialog::PageLayout_OnGridCellClicked(const FIntPoint & Tile)
```

[Разбор связанной реализации](symbols-0806.md#sym-805020)

Комментарий исходника

```
Cell click handler.
```

<a id="sym-805089"></a>

## SMediaTilesConfigurationDialog::PageLayout_OnGridCellHovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 137 · prototype

```
void SMediaTilesConfigurationDialog::PageLayout_OnGridCellHovered(const FIntPoint & Tile)
```

[Разбор связанной реализации](symbols-0806.md#sym-805021)

Комментарий исходника

```
Cell hover handler.
```

<a id="sym-805090"></a>

## SMediaTilesConfigurationDialog::PageLayout_OnGridCellUnhovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 140 · prototype

```
void SMediaTilesConfigurationDialog::PageLayout_OnGridCellUnhovered()
```

[Разбор связанной реализации](symbols-0806.md#sym-805022)

Комментарий исходника

```
Cell unhover handler.
```

<a id="sym-805091"></a>

## SMediaTilesConfigurationDialog::PageLayout_RefreshGridLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 143 · prototype

```
void SMediaTilesConfigurationDialog::PageLayout_RefreshGridLayout()
```

[Разбор связанной реализации](symbols-0806.md#sym-805023)

Комментарий исходника

```
Refresh current cell states.
```

<a id="sym-805092"></a>

## SMediaTilesConfigurationDialog::PageMedia_Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 151 · prototype

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageMedia_Build()
```

[Разбор связанной реализации](symbols-0806.md#sym-805024)

Комментарий исходника

```
Builds media objects page.
```

<a id="sym-805093"></a>

## SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 154 · prototype

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageMedia_BuildClassPicker(UClass * FilterClass)
```

[Разбор связанной реализации](symbols-0806.md#sym-805026)

Комментарий исходника

```
Builds media class picker widget.
```

<a id="sym-805094"></a>

## SMediaTilesConfigurationDialog::PageMedia_OnCanShow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 157 · prototype

```
bool SMediaTilesConfigurationDialog::PageMedia_OnCanShow() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805030)

Комментарий исходника

```
Callback to check if we can switch to the media objects configuration page.
```

<a id="sym-805095"></a>

## SMediaTilesConfigurationDialog::PageMedia_OnEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 160 · prototype

```
void SMediaTilesConfigurationDialog::PageMedia_OnEnter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805031)

Комментарий исходника

```
Callback on media objects page enter.
```

<a id="sym-805096"></a>

## SMediaTilesConfigurationDialog::PageMedia_IsConfigurationValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 163 · prototype

```
bool SMediaTilesConfigurationDialog::PageMedia_IsConfigurationValid() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805032)

Комментарий исходника

```
Returns true if media objects configuration is valid.
```

<a id="sym-805097"></a>

## SMediaTilesConfigurationDialog::PageMedia_OnMediaSourceChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 166 · prototype

```
void SMediaTilesConfigurationDialog::PageMedia_OnMediaSourceChanged(UClass * InNewClass)
```

[Разбор связанной реализации](symbols-0806.md#sym-805033)

Комментарий исходника

```
Media source change handler.
```

<a id="sym-805098"></a>

## SMediaTilesConfigurationDialog::PageMedia_OnMediaOutputChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 169 · prototype

```
void SMediaTilesConfigurationDialog::PageMedia_OnMediaOutputChanged(UClass * InNewClass)
```

[Разбор связанной реализации](symbols-0806.md#sym-805034)

Комментарий исходника

```
Media output change handler.
```

<a id="sym-805099"></a>

## SMediaTilesConfigurationDialog::PageMedia_UpdateMessage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 172 · prototype

```
void SMediaTilesConfigurationDialog::PageMedia_UpdateMessage()
```

[Разбор связанной реализации](symbols-0806.md#sym-805035)

Комментарий исходника

```
Updates configuration message/feedback.
```

<a id="sym-805100"></a>

## SMediaTilesConfigurationDialog::PageNodes_Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 180 · prototype

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageNodes_Build()
```

[Разбор связанной реализации](symbols-0806.md#sym-805036)

Комментарий исходника

```
Builds nodes selection page.
```

<a id="sym-805101"></a>

## SMediaTilesConfigurationDialog::PageNodes_BuildSelSection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 183 · prototype

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageNodes_BuildSelSection(const FText & Header,const TSet<FString> & AllowedItems,TSet<FString> & CurrentSelection)
```

[Разбор связанной реализации](symbols-0806.md#sym-805039)

Комментарий исходника

```
Builds intput/output section.
```

<a id="sym-805102"></a>

## SMediaTilesConfigurationDialog::PageNodes_BuildNodePicker

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 186 · prototype

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageNodes_BuildNodePicker(const TSet<FString> & AllowedItems,TSet<FString> & CurrentSelection)
```

[Разбор связанной реализации](symbols-0806.md#sym-805040)

Комментарий исходника

```
Builds node picker widget for input/output mapping.
```

<a id="sym-805103"></a>

## SMediaTilesConfigurationDialog::PageNodes_OnMouseButtonDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 189 · prototype

```
FReply SMediaTilesConfigurationDialog::PageNodes_OnMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & PointerEvent,bool bOutputSelection)
```

[Разбор связанной реализации](symbols-0806.md#sym-805043)

Комментарий исходника

```
Mouse click handler (for context menu).
```

<a id="sym-805104"></a>

## SMediaTilesConfigurationDialog::PageNodes_CreateContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 192 · prototype

```
void SMediaTilesConfigurationDialog::PageNodes_CreateContextMenu(const FVector2D & CursorPosition,bool bOutputSelection)
```

[Разбор связанной реализации](symbols-0806.md#sym-805044)

Комментарий исходника

```
Mouse click handler (for context menu).
```

<a id="sym-805105"></a>

## SMediaTilesConfigurationDialog::PageNodes_Menu_OnChangeSelectionAll

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 195 · prototype

```
void SMediaTilesConfigurationDialog::PageNodes_Menu_OnChangeSelectionAll(bool bOutputSelection,bool bSelected)
```

[Разбор связанной реализации](symbols-0806.md#sym-805045)

Комментарий исходника

```
Context menu handler: Select/Deselect All.
```

<a id="sym-805106"></a>

## SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectAllExceptOfCounterpart

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 198 · prototype

```
void SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectAllExceptOfCounterpart(bool bOutputSelection)
```

[Разбор связанной реализации](symbols-0806.md#sym-805046)

Комментарий исходника

```
Context menu handler: Select all items in A that aren't selected in B (A-Bsel).
```

<a id="sym-805107"></a>

## SMediaTilesConfigurationDialog::PageNodes_Menu_OnDeselectAllFromCounterpart

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 201 · prototype

```
void SMediaTilesConfigurationDialog::PageNodes_Menu_OnDeselectAllFromCounterpart(bool bOutputSelection)
```

[Разбор связанной реализации](symbols-0806.md#sym-805047)

Комментарий исходника

```
Context menu handler: Deselect all items in A that are selected in B (Asel-Bsel).
```

<a id="sym-805108"></a>

## SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectDeselectAllOnOffscreen

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 204 · prototype

```
void SMediaTilesConfigurationDialog::PageNodes_Menu_OnSelectDeselectAllOnOffscreen(bool bOutputSelection,bool bSelect,bool bOffscreen)
```

[Разбор связанной реализации](symbols-0806.md#sym-805048)

Комментарий исходника

```
Context menu handler: Select all onscreen/offscreen nodes.
```

<a id="sym-805109"></a>

## SMediaTilesConfigurationDialog::PageNodes_OnCanShow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 207 · prototype

```
bool SMediaTilesConfigurationDialog::PageNodes_OnCanShow() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805049)

Комментарий исходника

```
Callback to check if we can switch to the nodes selection page.
```

<a id="sym-805110"></a>

## SMediaTilesConfigurationDialog::PageNodes_OnEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 210 · prototype

```
void SMediaTilesConfigurationDialog::PageNodes_OnEnter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805050)

Комментарий исходника

```
Callback on nodes selection page enter.
```

<a id="sym-805111"></a>

## SMediaTilesConfigurationDialog::PageNodes_IsConfigurationValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 213 · prototype

```
bool SMediaTilesConfigurationDialog::PageNodes_IsConfigurationValid() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805051)

Комментарий исходника

```
Returns true if nodes selection is valid.
```

<a id="sym-805112"></a>

## SMediaTilesConfigurationDialog::PageFinalization_Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 221 · prototype

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageFinalization_Build()
```

[Разбор связанной реализации](symbols-0806.md#sym-805052)

Комментарий исходника

```
Builds finalization page.
```

<a id="sym-805113"></a>

## SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 224 · prototype

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonContent(const FIntPoint & Tile)
```

[Разбор связанной реализации](symbols-0806.md#sym-805053)

Комментарий исходника

```
Builds tile button content.
```

<a id="sym-805114"></a>

## SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonDropdownContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 227 · prototype

```
TSharedRef<SWidget> SMediaTilesConfigurationDialog::PageFinalization_BuildOutputTileButtonDropdownContent(const FIntPoint & Tile)
```

[Разбор связанной реализации](symbols-0806.md#sym-805054)

Комментарий исходника

```
Builds output mapping dropdown content.
```

<a id="sym-805115"></a>

## SMediaTilesConfigurationDialog::PageFinalization_OnCanShow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 230 · prototype

```
bool SMediaTilesConfigurationDialog::PageFinalization_OnCanShow() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805057)

Комментарий исходника

```
Callback to check if we can switch to the media groups configuration page.
```

<a id="sym-805116"></a>

## SMediaTilesConfigurationDialog::PageFinalization_OnEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 233 · prototype

```
void SMediaTilesConfigurationDialog::PageFinalization_OnEnter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805058)

Комментарий исходника

```
Callback on media groups page enter.
```

<a id="sym-805117"></a>

## SMediaTilesConfigurationDialog::PageFinalization_ResetOutputMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 236 · prototype

```
void SMediaTilesConfigurationDialog::PageFinalization_ResetOutputMapping()
```

[Разбор связанной реализации](symbols-0806.md#sym-805059)

Комментарий исходника

```
Reset current output mapping.
```

<a id="sym-805118"></a>

## SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 239 · prototype

```
void SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs()
```

[Разбор связанной реализации](symbols-0806.md#sym-805060)

Комментарий исходника

```
Pre-configures output mapping.
```

<a id="sym-805119"></a>

## SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs_LocalMulticast

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 242 · prototype

```
void SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs_LocalMulticast()
```

[Разбор связанной реализации](symbols-0806.md#sym-805061)

Комментарий исходника

```
Pre-configures output mapping for local multicast (like SharedMemoryMedia).
```

<a id="sym-805120"></a>

## SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs_Multicast

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 245 · prototype

```
void SMediaTilesConfigurationDialog::PageFinalization_PresetupOutputs_Multicast()
```

[Разбор связанной реализации](symbols-0806.md#sym-805062)

Комментарий исходника

```
Pre-configures output mapping for multicast (like Rivermax).
```

<a id="sym-805121"></a>

## SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 248 · prototype

```
void SMediaTilesConfigurationDialog::PageFinalization_RegenerateGrid()
```

[Разбор связанной реализации](symbols-0806.md#sym-805063)

Комментарий исходника

```
Regenerates grid data to match current layout.
```

<a id="sym-805122"></a>

## SMediaTilesConfigurationDialog::PageFinalization_IsConfigurationValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 251 · prototype

```
bool SMediaTilesConfigurationDialog::PageFinalization_IsConfigurationValid() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805067)

Комментарий исходника

```
Returns true if media groups configuration is valid.
```

<a id="sym-805123"></a>

## SMediaTilesConfigurationDialog::PageFinalization_UpdateTileButtonContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 254 · prototype

```
void SMediaTilesConfigurationDialog::PageFinalization_UpdateTileButtonContent(const FIntPoint & Tile)
```

[Разбор связанной реализации](symbols-0806.md#sym-805068)

Комментарий исходника

```
Updates cell content.
```

<a id="sym-805124"></a>

## SMediaTilesConfigurationDialog::PageFinalization_GetButtonColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Media/SMediaTilesConfigurationDialog.h, строка 257 · prototype

```
FSlateColor SMediaTilesConfigurationDialog::PageFinalization_GetButtonColor(const FIntPoint & Tile)
```

[Разбор связанной реализации](symbols-0806.md#sym-805069)

Комментарий исходника

```
Returns cell color for its current state.
```

<a id="sym-805125"></a>

## FDisplayClusterConfiguratorProjectionCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 46 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 46–78

```
48 Вызывает FDisplayClusterConfiguratorPolymorphicEntityCustomization::Initialize(InPropertyHandle, CustomizationUtils)
50 Записывает в CustomOption значение MakeShared<FString>("Custom")
53 Если (!EditingObject->IsA<UDisplayClusterConfigurationViewport>())
57   Завершает вызов без значения
60 Записывает в ConfigurationViewportPtr значение CastChecked<UDisplayClusterConfigurationViewport>(EditingObject)
62 Перебор — for (const TWeakObjectPtr<UObject>& Object : EditingObjects)
64   Объявляет — UDisplayClusterConfigurationViewport* Viewport = CastChecked<UDisplayClusterConfigurationViewport>(Object.Get());
65   Вызывает ConfigurationViewports.Add(Viewport)
69 Записывает в CurrentSelectedPolicy значение ConfigurationViewportPtr->ProjectionPolicy.Type
71 Объявляет — const bool bRequireCustomPolicy = true;
72 Записывает в bIsCustomPolicy значение IsCustomTypeInConfig() && IsPolicyIdenticalAcrossEditedObjects(bRequireCustomPolicy)
73 Если (bIsCustomPolicy)
76   Записывает в CustomPolicy значение ConfigurationViewportPtr->ProjectionPolicy.Type
```

<a id="sym-805126"></a>

## FDisplayClusterConfiguratorProjectionCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 80 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 80–98

```
83 Вызывает TypeHandle->MarkHiddenByCustomization()
84 Вызывает ParametersHandle->MarkHiddenByCustomization()
87 Вызывает ResetProjectionPolicyOptions()
88 Вызывает AddProjectionPolicyRow(InChildBuilder)
89 Вызывает AddCustomPolicyRow(InChildBuilder)
91 Вызывает BuildParametersForPolicy(GetCurrentPolicy(), InChildBuilder)
94 Вызывает InChildBuilder .AddProperty(ParametersHandle.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FDisplayClusterConfiguratorProjectionCustomization::GetCustomRowsVisibility))) .ShouldAutoExpand(true)
```

<a id="sym-805127"></a>

## FDisplayClusterConfiguratorProjectionCustomization::MakeProjectionPolicyOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 100 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorProjectionCustomization::MakeProjectionPolicyOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 100–105

```
102 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-805128"></a>

## FDisplayClusterConfiguratorProjectionCustomization::GetCustomRowsVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 107 · function

```
EVisibility FDisplayClusterConfiguratorProjectionCustomization::GetCustomRowsVisibility() const
```

AST · строки 107–110

```
109 Возвращает bIsCustomPolicy && IsPolicyIdenticalAcrossEditedObjects() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-805129"></a>

## FDisplayClusterConfiguratorProjectionCustomization::ResetProjectionPolicyOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 112 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::ResetProjectionPolicyOptions()
```

AST · строки 112–136

```
114 Вызывает ProjectionPolicyOptions.Reset()
116 Если (UDisplayClusterConfigurationViewport* ConfigurationViewport = ConfigurationViewportPtr.Get())
118   Перебор — for (const FString& ProjectionPolicy : UDisplayClusterConfigurationData::ProjectionPolicies)
120     Вызывает ProjectionPolicyOptions.Add(MakeShared<FString>(ProjectionPolicy))
124   Если (!bIsCustomPolicy)
126     Вызывает ProjectionPolicyOptions.Add(CustomOption)
129   Если (ProjectionPolicyComboBox.IsValid())
133     Вызывает ProjectionPolicyComboBox->ResetOptionsSource()
```

<a id="sym-805130"></a>

## FDisplayClusterConfiguratorProjectionCustomization::AddProjectionPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 138 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::AddProjectionPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 138–165

```
140 Если (ProjectionPolicyComboBox.IsValid())
142   Завершает вызов без значения
145 Операция — InChildBuilder.AddCustomRow(TypeHandle->GetPropertyDisplayName()) .NameContent() [ TypeHandle->CreatePropertyNameWidget(FText::GetEmpty(), LOCTEXT("ProjectionPolicyTypeTooltip", "Type of Projection Policy")) ] .ValueContent() [ SAssignNew(ProjectionPolicyComboBox, SDisplayClusterConfigurationSearchableComboBox) .OptionsSource(&ProjectionPolicyOptions) .OnGenerateWidget(this, &FDisplayClusterConfiguratorProjectionCustomization::MakeProjectionPolicyOptionComboWidget) .OnSelectionChanged(this, &FDisplayClusterConfiguratorProjectionCustomization::OnProjectionPolicySelected) .ContentPadding(2) .MaxListHeight(200.0f) .Content() [ SNew(STextBlock) .Text(this, &FDisplayClusterConfiguratorProjectionCustomization::GetSelectedProjectionPolicyText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-805131"></a>

## FDisplayClusterConfiguratorProjectionCustomization::AddCustomPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 167 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::AddCustomPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 167–189

```
169 Если (CustomPolicyRow.IsValid())
171   Завершает вызов без значения
174 Объявляет — FText SyncProjectionName = LOCTEXT("SyncProjectionName", "Name");
176 Операция — InChildBuilder.AddCustomRow(SyncProjectionName) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FDisplayClusterConfiguratorProjectionCustomization::GetCustomRowsVisibility))) .NameContent() [ SNew(STextBlock).Text(SyncProjectionName) ] .ValueContent() [ SAssignNew(CustomPolicyRow, SEditableTextBox) .Text(this, &FDisplayClusterConfiguratorProjectionCustomization::GetCustomPolicyText) .OnTextCommitted(this, &FDisplayClusterConfiguratorProjectionCustomization::OnTextCommittedInCustomPolicyText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-805132"></a>

## FDisplayClusterConfiguratorProjectionCustomization::OnProjectionPolicySelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 191 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::OnProjectionPolicySelected(TSharedPtr<FString> InPolicy,ESelectInfo::Type SelectInfo)
```

AST · строки 191–232

```
193 Если (InPolicy.IsValid())
195   Объявляет — FString SelectedPolicy = *InPolicy.Get();
197   Если (UDisplayClusterConfigurationViewport* ConfigurationViewport = ConfigurationViewportPtr.Get())
199     Вызывает ConfigurationViewport->Modify()
200     Вызывает ModifyBlueprint()
202     Если (SelectedPolicy.Equals(*CustomOption.Get()) && IsPolicyIdenticalAcrossEditedObjects())
204       Записывает в bIsCustomPolicy значение true
205       Записывает в CustomPolicy значение ConfigurationViewport->ProjectionPolicy.Type
206       Вызывает IsCustomHandle->SetValue(true)
208     Иначе
210       Записывает в bIsCustomPolicy значение false
211       Вызывает IsCustomHandle->SetValue(false)
213       Вызывает TypeHandle->SetValue(SelectedPolicy)
215       Если (CurrentSelectedPolicy.ToLower() != SelectedPolicy.ToLower())
218         Вызывает ensure(ParametersHandle->AsMap()->Empty() == FPropertyAccess::Result::Success)
222     Записывает в CurrentSelectedPolicy значение SelectedPolicy
224     Вызывает RefreshBlueprint()
225     Вызывает PropertyUtilities.Pin()->ForceRefresh()
228 Иначе
230   Вызывает CurrentSelectedPolicy.Reset()
```

<a id="sym-805133"></a>

## FDisplayClusterConfiguratorProjectionCustomization::GetSelectedProjectionPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 234 · function

```
FText FDisplayClusterConfiguratorProjectionCustomization::GetSelectedProjectionPolicyText() const
```

AST · строки 234–242

```
236 Если (IsPolicyIdenticalAcrossEditedObjects())
238   Возвращает FText::FromString(GetCurrentPolicy())
241 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-805134"></a>

## FDisplayClusterConfiguratorProjectionCustomization::GetCustomPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 244 · function

```
FText FDisplayClusterConfiguratorProjectionCustomization::GetCustomPolicyText() const
```

Возвращает результат FText::FromString с аргументами CustomPolicy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FText::FromString(CustomPolicy)
```

<a id="sym-805135"></a>

## FDisplayClusterConfiguratorProjectionCustomization::GetCurrentPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 249 · function

```
const FString & FDisplayClusterConfiguratorProjectionCustomization::GetCurrentPolicy() const
```

Границы Ctags · строки 249–263

```
251 Если (bIsCustomPolicy)
253   Возвращает *CustomOption.Get()
256 Если (UDisplayClusterConfigurationViewport* ConfigurationViewport = ConfigurationViewportPtr.Get())
258   Возвращает ConfigurationViewport->ProjectionPolicy.Type
261 Объявляет — static FString Empty;
262 Возвращает Empty
```

<a id="sym-805136"></a>

## FDisplayClusterConfiguratorProjectionCustomization::IsCustomTypeInConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 265 · function

```
bool FDisplayClusterConfiguratorProjectionCustomization::IsCustomTypeInConfig() const
```

AST · строки 265–284

```
267 Если (UDisplayClusterConfigurationViewport* ConfigurationViewport = ConfigurationViewportPtr.Get())
269   Если (ConfigurationViewport->ProjectionPolicy.bIsCustom)
271     Возвращает true
274   Перебор — for (const FString& ProjectionPolicy : UDisplayClusterConfigurationData::ProjectionPolicies)
276     Если (ConfigurationViewport->ProjectionPolicy.Type.ToLower().Equals(ProjectionPolicy.ToLower()))
278       Возвращает false
283 Возвращает true
```

<a id="sym-805137"></a>

## FDisplayClusterConfiguratorProjectionCustomization::OnTextCommittedInCustomPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 286 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::OnTextCommittedInCustomPolicyText(const FText & InValue,ETextCommit::Type CommitType)
```

AST · строки 286–313

```
288 Если (!bIsCustomPolicy)
291   Завершает вызов без значения
294 Записывает в CustomPolicy значение InValue.ToString()
295 Вызывает TypeHandle->SetValue(CustomPolicy)
```

<a id="sym-805138"></a>

## FDisplayClusterConfiguratorProjectionCustomization::IsPolicyIdenticalAcrossEditedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 315 · function

```
bool FDisplayClusterConfiguratorProjectionCustomization::IsPolicyIdenticalAcrossEditedObjects(bool bRequireCustomPolicy) const
```

AST · строки 315–333

```
317 Если (ConfigurationViewports.Num() <= 1)
319   Возвращает true
321 Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
323   Если (Viewport.IsValid() && (Viewport->ProjectionPolicy.Type != CurrentSelectedPolicy || (bRequireCustomPolicy && !Viewport->ProjectionPolicy.bIsCustom) || (!bRequireCustomPolicy && Viewport->ProjectionPolicy.bIsCustom != bIsCustomPolicy)))
328     Возвращает false
332 Возвращает true
```

<a id="sym-805139"></a>

## FDisplayClusterConfiguratorProjectionCustomization::BuildParametersForPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 335 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::BuildParametersForPolicy(const FString & Policy,IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 335–414

```
337 Вызывает CustomPolicyParameters.Reset()
339 Если (!IsPolicyIdenticalAcrossEditedObjects())
341   Завершает вызов без значения
344 Объявляет — UDisplayClusterBlueprint* Blueprint = FDisplayClusterConfiguratorUtils::FindBlueprintFromObject(EditingObject.Get());
345 Если (Blueprint == nullptr)
347   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Details policy selection blueprint invalid.")
348   Завершает вызов без значения
351 Объявляет — const FString PolicyLower = Policy.ToLower();
355 Если (PolicyLower == DisplayClusterProjectionStrings::projection::Camera)
357   Вызывает CreateCameraPolicy(Blueprint)
362 Иначе
362   Если (PolicyLower == DisplayClusterProjectionStrings::projection::Mesh)
364     Вызывает CreateMeshPolicy(Blueprint)
369   Иначе
369     Если (PolicyLower == DisplayClusterProjectionStrings::projection::Domeprojection)
371       Вызывает CreateDomePolicy(Blueprint)
376     Иначе
376       Если (PolicyLower == DisplayClusterProjectionStrings::projection::VIOSO)
378         Вызывает CreateVIOSOPolicy(Blueprint)
383       Иначе
383         Если (PolicyLower == DisplayClusterProjectionStrings::projection::EasyBlend)
385           Вызывает CreateEasyBlendPolicy(Blueprint)
390         Иначе
390           Если (PolicyLower == DisplayClusterProjectionStrings::projection::Reference)
392             Вызывает CreateReferencePolicy(Blueprint)
397           Иначе
397             Если (PolicyLower == DisplayClusterProjectionStrings::projection::Manual)
399               Вызывает CreateManualPolicy(Blueprint)
404             Иначе
404               Если (PolicyLower == DisplayClusterProjectionStrings::projection::MPCDI)
406                 Вызывает CreateMPCDIPolicy(Blueprint)
410 Перебор — for (TSharedPtr<FPolicyParameterInfo>& Param : CustomPolicyParameters)
412   Вызывает Param->CreateCustomRowWidget(InChildBuilder)
```

<a id="sym-805140"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateCameraPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 416 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateCameraPolicy(UDisplayClusterBlueprint * Blueprint)
```

AST · строки 416–431

```
418 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoComponentCombo>( "Camera", DisplayClusterProjectionStrings::cfg::camera::Component, Blueprint, ConfigurationViewports, TArray<TSubclassOf<UActorComponent>>{ UCameraComponent::StaticClass() } ))
425 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoBool>( "Use nDisplay Renderer", DisplayClusterProjectionStrings::cfg::camera::Native, Blueprint, ConfigurationViewports, true))
```

<a id="sym-805141"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateMeshPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 433 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateMeshPolicy(UDisplayClusterBlueprint * Blueprint)
```

AST · строки 433–466

```
435 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoComponentCombo>( "Mesh", DisplayClusterProjectionStrings::cfg::mesh::Component, Blueprint, ConfigurationViewports, TArray<TSubclassOf<UActorComponent>>{ UStaticMeshComponent::StaticClass(), UProceduralMeshComponent::StaticClass()}))
442 Объявляет — TSharedPtr<FPolicyParameterInfo> SectionIndexParameterRef = MakeShared<FPolicyParameterInfoNumber<int32>>( "Section Index", DisplayClusterProjectionStrings::cfg::mesh::SectionIndex, Blueprint, ConfigurationViewports, 0, 0);
447 Вызывает SectionIndexParameterRef->SetParameterTooltip(LOCTEXT("MeshPolicySectionIndexTooltip", "Section index with geometry in the ProceduralMesh component"))
449 Объявляет — TSharedPtr<FPolicyParameterInfo> BaseUVIndexParameterRef = MakeShared<FPolicyParameterInfoNumber<int32>>( "Warp UVs", DisplayClusterProjectionStrings::cfg::mesh::BaseUVIndex, Blueprint, ConfigurationViewports, INDEX_NONE, INDEX_NONE);
454 Вызывает BaseUVIndexParameterRef->SetParameterTooltip(LOCTEXT("MeshPolicyBaseUVIndexTooltip", "Define custom UV channel in the original geometry as UV for warp. The default is -1."))
456 Объявляет — TSharedPtr<FPolicyParameterInfo> ChromakeyUVIndexParameterRef = MakeShared<FPolicyParameterInfoNumber<int32>>( "Chromakey UVs", DisplayClusterProjectionStrings::cfg::mesh::ChromakeyUVIndex, Blueprint, ConfigurationViewports, INDEX_NONE, INDEX_NONE);
461 Вызывает ChromakeyUVIndexParameterRef->SetParameterTooltip(LOCTEXT("MeshPolicyChromakeyUVIndexTooltip", "Define custom UV channel in the original geometry as UV for ChromakeyMarkers. The default is -1."))
463 Вызывает CustomPolicyParameters.Add(SectionIndexParameterRef)
464 Вызывает CustomPolicyParameters.Add(BaseUVIndexParameterRef)
465 Вызывает CustomPolicyParameters.Add(ChromakeyUVIndexParameterRef)
```

<a id="sym-805142"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateDomePolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 468 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateDomePolicy(UDisplayClusterBlueprint * Blueprint)
```

AST · строки 468–489

```
470 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFile>( "File", DisplayClusterProjectionStrings::cfg::domeprojection::File, Blueprint, ConfigurationViewports, TArray<FString>{"xml"}))
477 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoComponentCombo>( "Origin", DisplayClusterProjectionStrings::cfg::domeprojection::Origin, Blueprint, ConfigurationViewports, TArray<TSubclassOf<UActorComponent>>{ USceneComponent::StaticClass() }))
484 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoNumber<int32>>( "Channel", DisplayClusterProjectionStrings::cfg::domeprojection::Channel, Blueprint, ConfigurationViewports))
```

<a id="sym-805143"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateVIOSOPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 491 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateVIOSOPolicy(UDisplayClusterBlueprint * Blueprint)
```

AST · строки 491–575

```
493 Объявляет — const FString VIOSOTypeKey = "VIOSOType";
494 Объявляет — const FString TypeVIOSO = "VIOSO";
495 Объявляет — const FString TypeVWF = "Explicit VWF";
497 Объявляет — auto RefreshPolicy = [this](const FString& SelectedItem) { PropertyUtilities.Pin()->ForceRefresh(); };
502 Объявляет — const bool bSort = false;
504 Объявляет — const TSharedPtr<FPolicyParameterInfoCombo> VIOSOCombo = MakeShared<FPolicyParameterInfoCombo>( "VIOSO Type", VIOSOTypeKey, Blueprint, ConfigurationViewports, TArray<FString>{TypeVIOSO, TypeVWF}, &TypeVWF, bSort);
512 Вызывает VIOSOCombo->SetOnSelectedDelegate(FPolicyParameterInfoCombo::FOnItemSelected::CreateLambda(RefreshPolicy))
513 Вызывает CustomPolicyParameters.Add(VIOSOCombo)
515 Объявляет — const FString Setting = VIOSOCombo->GetOrAddCustomParameterValueText().ToString();
516 Если (Setting == TypeVIOSO)
518   Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFile>( "INI File", DisplayClusterProjectionStrings::cfg::VIOSO::INIFile, Blueprint, ConfigurationViewports, TArray<FString>{"ini"}))
524   Вызывает CustomPolicyParameters.Last()->SetParameterTooltip(LOCTEXT("DisplayClusterProjectionVIOSOPolicyFileINI", "File containing calibration settings."))
527   Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoNumber<int32>>( "Channel Name", DisplayClusterProjectionStrings::cfg::VIOSO::ChannelName, Blueprint, ConfigurationViewports))
532   Вызывает CustomPolicyParameters.Last()->SetParameterTooltip(LOCTEXT("DisplayClusterProjectionVIOSOPolicyChannelName", "The VIOSO calibration file contains several instances of geometry (for several screens in one file), so we must use this parameter to be able to select the right one."))
534 Иначе
534   Если (Setting == TypeVWF)
536     Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFile>( "VWF File", DisplayClusterProjectionStrings::cfg::VIOSO::File, Blueprint, ConfigurationViewports, TArray<FString>{"vwf"}))
542     Вызывает CustomPolicyParameters.Last()->SetParameterTooltip(LOCTEXT("DisplayClusterProjectionVIOSOPolicyFile", "File containing one or more geometries created in the VIOSO calibration app."))
544     Объявляет — const float DefaultUnitsInMeter = 1000.f;
545     Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoNumber<float>>( "Units In Meter", DisplayClusterProjectionStrings::cfg::VIOSO::UnitsInMeter, Blueprint, ConfigurationViewports, DefaultUnitsInMeter))
550     Вызывает CustomPolicyParameters.Last()->SetParameterTooltip(LOCTEXT("DisplayClusterProjectionVIOSOPolicyUnitsInMeter", "How many VIOSO units in meter. Specifies the unit of the calibration geometry in meters."))
554     Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoNumber<int32>>( "Calib Index", DisplayClusterProjectionStrings::cfg::VIOSO::CalibIndex, Blueprint, ConfigurationViewports))
559     Вызывает CustomPolicyParameters.Last()->SetParameterTooltip(LOCTEXT("DisplayClusterProjectionVIOSOPolicyCalibIndex", "The VIOSO calibration file contains several instances of geometry (for several screens in one file), so we must use this parameter to be able to select the right one."))
562 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoComponentCombo>( "Origin", DisplayClusterProjectionStrings::cfg::VIOSO::Origin, Blueprint, ConfigurationViewports, TArray<TSubclassOf<UActorComponent>>{ USceneComponent::StaticClass() }))
568 Вызывает CustomPolicyParameters.Last()->SetParameterTooltip(LOCTEXT("DisplayClusterProjectionVIOSOPolicyOrigin", "The VIOSO calibration app uses a special point in real world space and uses it as zero. The same point must be defined on the UE side inside DCRA."))
570 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoBool>( "Enable Preview", DisplayClusterProjectionStrings::cfg::VIOSO::EnablePreview, Blueprint, ConfigurationViewports))
```

<a id="sym-805144"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateVIOSOPolicy::__anon63a99a910102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 498 · function

```
FDisplayClusterConfiguratorProjectionCustomization::CreateVIOSOPolicy::__anon63a99a910102(const FString& SelectedItem)
```

Лямбда AST · строки 498–500

```
497 Захват лямбды — [this]
499 Вызывает PropertyUtilities.Pin()->ForceRefresh()
```

<a id="sym-805145"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateEasyBlendPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 577 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateEasyBlendPolicy(UDisplayClusterBlueprint * Blueprint)
```

AST · строки 577–612

```
579 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFile>( "File", DisplayClusterProjectionStrings::cfg::easyblend::File, Blueprint, ConfigurationViewports, TArray<FString>{"pol*", "ol*"}))
586 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoComponentCombo>( "Origin Component", DisplayClusterProjectionStrings::cfg::easyblend::Origin, Blueprint, ConfigurationViewports, TArray<TSubclassOf<UActorComponent>>{ USceneComponent::StaticClass() }))
593 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoVector>( "Origin Location", DisplayClusterProjectionStrings::cfg::easyblend::OriginOffset, Blueprint, ConfigurationViewports))
599 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoNumber<float>>( "Scale", DisplayClusterProjectionStrings::cfg::easyblend::Scale, Blueprint, ConfigurationViewports, 1.f, 0.0001f))
607 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoBool>( "Enable Preview", DisplayClusterProjectionStrings::cfg::mpcdi::EnablePreview, Blueprint, ConfigurationViewports))
```

<a id="sym-805146"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateReferencePolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 614 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateReferencePolicy(UDisplayClusterBlueprint * Blueprint)
```

AST · строки 614–627

```
616 Объявляет — TSharedPtr<FPolicyParameterInfoViewportCombo> ViewportCombo = MakeShared<FPolicyParameterInfoViewportCombo>( "Source Viewport", DisplayClusterProjectionStrings::cfg::reference::ViewportId, Blueprint, ConfigurationViewports);
622 Вызывает ViewportCombo->SetParameterTooltip(LOCTEXT("ReferencePolicySourceViewportTooltip", "The viewport to reference for this projection. Only viewports within the same cluster node can be referenced. " "This option is disabled when editing viewports from different cluster nodes."))
626 Вызывает CustomPolicyParameters.Add(ViewportCombo)
```

<a id="sym-805147"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 629 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy(UDisplayClusterBlueprint * Blueprint)
```

AST · строки 629–786

```
631 Вызывает check(Blueprint)
633 Объявляет — const FString RenderingKey = DisplayClusterProjectionStrings::cfg::manual::Rendering;
634 Объявляет — const FString RenderingMono = DisplayClusterProjectionStrings::cfg::manual::RenderingType::Mono;
635 Объявляет — const FString RenderingStereo = DisplayClusterProjectionStrings::cfg::manual::RenderingType::Stereo;
636 Объявляет — const FString RenderingMonoStereo = DisplayClusterProjectionStrings::cfg::manual::RenderingType::MonoStereo;
638 Объявляет — const FString FrustumKey = DisplayClusterProjectionStrings::cfg::manual::Type;
639 Объявляет — const FString FrustumMatrix = DisplayClusterProjectionStrings::cfg::manual::FrustumType::Matrix;
640 Объявляет — const FString FrustumAngles = DisplayClusterProjectionStrings::cfg::manual::FrustumType::Angles;
642 Объявляет — auto RefreshPolicy = [this](const FString& SelectedItem) { PropertyUtilities.Pin()->ForceRefresh(); };
647 Объявляет — const bool bSort = false;
649 Объявляет — const TSharedPtr<FPolicyParameterInfoCombo> RenderingCombo = MakeShared<FPolicyParameterInfoCombo>( "Rendering", RenderingKey, Blueprint, ConfigurationViewports, //TArray<FString>{RenderingMono, RenderingStereo, RenderingMonoStereo}, temporarily disabled MonoStereo, not supported implementation from projection policy side TArray<FString>{RenderingMono, RenderingStereo}, & RenderingMono, bSort);
658 Вызывает RenderingCombo->SetOnSelectedDelegate(FPolicyParameterInfoCombo::FOnItemSelected::CreateLambda(RefreshPolicy))
659 Вызывает CustomPolicyParameters.Add(RenderingCombo)
661 Объявляет — const TSharedPtr<FPolicyParameterInfoCombo> FrustumCombo = MakeShared<FPolicyParameterInfoCombo>( "Frustum", FrustumKey, Blueprint, ConfigurationViewports, TArray<FString>{FrustumMatrix, FrustumAngles}, & FrustumMatrix, bSort);
669 Вызывает FrustumCombo->SetOnSelectedDelegate(FPolicyParameterInfoCombo::FOnItemSelected::CreateLambda(RefreshPolicy))
670 Вызывает CustomPolicyParameters.Add(FrustumCombo)
676 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoRotator>( "Rotation", DisplayClusterProjectionStrings::cfg::manual::Rotation, Blueprint, ConfigurationViewports))
687 Объявляет — auto IsMatrixVisible = [RenderingCombo, RenderingMono, RenderingMonoStereo, FrustumCombo, FrustumMatrix]() -> bool { const FString RenderSetting = RenderingCombo->GetOrAddCustomParameterValueText().ToString(); const FString FrustumSetting = FrustumCombo->GetOrAddCustomParameterValueText().ToString(); const bool bVisible = (*RenderSetting == RenderingMono && *FrustumSetting == FrustumMatrix) || (*RenderSetting == RenderingMonoStereo && *FrustumSetting == FrustumMatrix); return bVisible; };
698 Если (IsMatrixVisible())
700   Объявляет — const TSharedPtr<FPolicyParameterInfo4x4Matrix> MatrixPolicy = MakeShared<FPolicyParameterInfo4x4Matrix>( "Matrix", DisplayClusterProjectionStrings::cfg::manual::Matrix, Blueprint, ConfigurationViewports);
705   Вызывает CustomPolicyParameters.Add(MatrixPolicy)
710 Объявляет — auto IsMatrixLeftRightVisible = [RenderingCombo, RenderingStereo, RenderingMonoStereo, FrustumCombo, FrustumMatrix]() -> bool { const FString RenderSetting = RenderingCombo->GetOrAddCustomParameterValueText().ToString(); const FString FrustumSetting = FrustumCombo->GetOrAddCustomParameterValueText().ToString(); const bool bVisible = (*RenderSetting == RenderingStereo && *FrustumSetting == FrustumMatrix) || (*RenderSetting == RenderingMonoStereo && *FrustumSetting == FrustumMatrix); return bVisible; };
721 Если (IsMatrixLeftRightVisible())
723   Объявляет — const TSharedPtr<FPolicyParameterInfo4x4Matrix> MatrixLeftPolicy = MakeShared<FPolicyParameterInfo4x4Matrix>( "MatrixLeft", DisplayClusterProjectionStrings::cfg::manual::MatrixLeft, Blueprint, ConfigurationViewports);
728   Вызывает CustomPolicyParameters.Add(MatrixLeftPolicy)
730   Объявляет — const TSharedPtr<FPolicyParameterInfo4x4Matrix> MatrixRightPolicy = MakeShared<FPolicyParameterInfo4x4Matrix>( "MatrixRight", DisplayClusterProjectionStrings::cfg::manual::MatrixRight, Blueprint, ConfigurationViewports);
736   Вызывает CustomPolicyParameters.Add(MatrixRightPolicy)
744 Объявляет — auto IsFrustumVisible = [RenderingCombo, RenderingMono, RenderingMonoStereo, FrustumCombo, FrustumAngles]() -> bool { const FString RenderSetting = RenderingCombo->GetOrAddCustomParameterValueText().ToString(); const FString FrustumSetting = FrustumCombo->GetOrAddCustomParameterValueText().ToString(); const bool bVisible = ((*RenderSetting == RenderingMono || *RenderSetting == RenderingMonoStereo) && *FrustumSetting == FrustumAngles); return bVisible; };
753 Если (IsFrustumVisible())
755   Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFrustumAngle>( "Frustum", DisplayClusterProjectionStrings::cfg::manual::Frustum, Blueprint, ConfigurationViewports))
762 Объявляет — auto IsLeftRightFrustumVisible = [RenderingCombo, RenderingStereo, RenderingMonoStereo, FrustumCombo, FrustumAngles]() -> bool { const FString RenderSetting = RenderingCombo->GetOrAddCustomParameterValueText().ToString(); const FString FrustumSetting = FrustumCombo->GetOrAddCustomParameterValueText().ToString(); const bool bVisible = ((*RenderSetting == RenderingStereo || *RenderSetting == RenderingMonoStereo) && *FrustumSetting == FrustumAngles); return bVisible; };
771 Если (IsLeftRightFrustumVisible())
773   Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFrustumAngle>( "FrustumLeft", DisplayClusterProjectionStrings::cfg::manual::FrustumLeft, Blueprint, ConfigurationViewports))
779   Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFrustumAngle>( "FrustumRight", DisplayClusterProjectionStrings::cfg::manual::FrustumRight, Blueprint, ConfigurationViewports))
```

<a id="sym-805148"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 643 · function

```
FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910202(const FString& SelectedItem)
```

Лямбда AST · строки 643–645

```
642 Захват лямбды — [this]
644 Вызывает PropertyUtilities.Pin()->ForceRefresh()
```

<a id="sym-805149"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 688 · function

```
bool FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910302()
```

Лямбда AST · строки 688–696

```
687 Захват лямбды — [RenderingCombo, RenderingMono, RenderingMonoStereo, FrustumCombo, FrustumMatrix]
689 Объявляет — const FString RenderSetting = RenderingCombo->GetOrAddCustomParameterValueText().ToString();
690 Объявляет — const FString FrustumSetting = FrustumCombo->GetOrAddCustomParameterValueText().ToString();
692 Объявляет — const bool bVisible = (*RenderSetting == RenderingMono && *FrustumSetting == FrustumMatrix) || (*RenderSetting == RenderingMonoStereo && *FrustumSetting == FrustumMatrix);
695 Возвращает bVisible
```

<a id="sym-805150"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 711 · function

```
bool FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910402()
```

Лямбда AST · строки 711–719

```
710 Захват лямбды — [RenderingCombo, RenderingStereo, RenderingMonoStereo, FrustumCombo, FrustumMatrix]
712 Объявляет — const FString RenderSetting = RenderingCombo->GetOrAddCustomParameterValueText().ToString();
713 Объявляет — const FString FrustumSetting = FrustumCombo->GetOrAddCustomParameterValueText().ToString();
715 Объявляет — const bool bVisible = (*RenderSetting == RenderingStereo && *FrustumSetting == FrustumMatrix) || (*RenderSetting == RenderingMonoStereo && *FrustumSetting == FrustumMatrix);
718 Возвращает bVisible
```

<a id="sym-805151"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910502

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 745 · function

```
bool FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910502()
```

Лямбда AST · строки 745–751

```
744 Захват лямбды — [RenderingCombo, RenderingMono, RenderingMonoStereo, FrustumCombo, FrustumAngles]
746 Объявляет — const FString RenderSetting = RenderingCombo->GetOrAddCustomParameterValueText().ToString();
747 Объявляет — const FString FrustumSetting = FrustumCombo->GetOrAddCustomParameterValueText().ToString();
749 Объявляет — const bool bVisible = ((*RenderSetting == RenderingMono || *RenderSetting == RenderingMonoStereo) && *FrustumSetting == FrustumAngles);
750 Возвращает bVisible
```

<a id="sym-805152"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910602

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 763 · function

```
bool FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy::__anon63a99a910602()
```

Лямбда AST · строки 763–769

```
762 Захват лямбды — [RenderingCombo, RenderingStereo, RenderingMonoStereo, FrustumCombo, FrustumAngles]
764 Объявляет — const FString RenderSetting = RenderingCombo->GetOrAddCustomParameterValueText().ToString();
765 Объявляет — const FString FrustumSetting = FrustumCombo->GetOrAddCustomParameterValueText().ToString();
767 Объявляет — const bool bVisible = ((*RenderSetting == RenderingStereo || *RenderSetting == RenderingMonoStereo) && *FrustumSetting == FrustumAngles);
768 Возвращает bVisible
```

<a id="sym-805153"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateMPCDIPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 788 · function

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateMPCDIPolicy(UDisplayClusterBlueprint * Blueprint)
```

AST · строки 788–940

```
790 Вызывает check(Blueprint)
792 Объявляет — const FString MPCDITypeKey = "MPCDIType";
793 Объявляет — const FString TypeMPCDI = "MPCDI";
794 Объявляет — const FString TypePFM = "Explicit PFM";
796 Объявляет — auto RefreshPolicy = [this](const FString& SelectedItem) { PropertyUtilities.Pin()->ForceRefresh(); };
801 Объявляет — const bool bSort = false;
803 Объявляет — const TSharedPtr<FPolicyParameterInfoCombo> MPCDICombo = MakeShared<FPolicyParameterInfoCombo>( "MPCDI Type", MPCDITypeKey, Blueprint, ConfigurationViewports, TArray<FString>{TypeMPCDI, TypePFM}, &TypeMPCDI, bSort);
811 Вызывает MPCDICombo->SetOnSelectedDelegate(FPolicyParameterInfoCombo::FOnItemSelected::CreateLambda(RefreshPolicy))
812 Вызывает CustomPolicyParameters.Add(MPCDICombo)
814 Объявляет — const FString Setting = MPCDICombo->GetOrAddCustomParameterValueText().ToString();
815 Если (Setting == TypeMPCDI)
817   Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFile>( "File", DisplayClusterProjectionStrings::cfg::mpcdi::File, Blueprint, ConfigurationViewports, TArray<FString>{"mpcdi"}))
824   Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoText>( "Buffer", DisplayClusterProjectionStrings::cfg::mpcdi::Buffer, Blueprint, ConfigurationViewports))
830   Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoText>( "Region", DisplayClusterProjectionStrings::cfg::mpcdi::Region, Blueprint, ConfigurationViewports))
836   Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoText>( "Screen", DisplayClusterProjectionStrings::cfg::mpcdi::Component, Blueprint, ConfigurationViewports))
842 Иначе
842   Если (Setting == TypePFM)
844     Объявляет — const FString MPCDIProfile = DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_a3d;
845     Объявляет — const TSharedPtr<FPolicyParameterInfoCombo> MPCDIProfilesCombo = MakeShared<FPolicyParameterInfoCombo>( "Profile", DisplayClusterProjectionStrings::cfg::mpcdi::MPCDIType, Blueprint, ConfigurationViewports, TArray<FString>{ // Note: The MPCDI/PFM configuration currently supports only 2 mpcdi profiles. DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_2d, DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_a3d }, & MPCDIProfile, false);
858     Вызывает CustomPolicyParameters.Add(MPCDIProfilesCombo)
859     Вызывает MPCDIProfilesCombo->SetOnSelectedDelegate(FPolicyParameterInfoCombo::FOnItemSelected::CreateLambda(RefreshPolicy))
860     Объявляет — const FString CurrentMPCDIProfile = MPCDIProfilesCombo->GetOrAddCustomParameterValueText().ToString();
862     Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFile>( "File", DisplayClusterProjectionStrings::cfg::mpcdi::FilePFM, Blueprint, ConfigurationViewports, TArray<FString>{"pfm"}))
869     Если (CurrentMPCDIProfile == DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_2d)
874       Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoResolution>( "Buffer Resolution", DisplayClusterProjectionStrings::cfg::mpcdi::Attributes::Buffer::Resolution, Blueprint, ConfigurationViewports))
880       Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoNormalizedVector2D>( "Region Pos", DisplayClusterProjectionStrings::cfg::mpcdi::Attributes::Region::Pos, Blueprint, ConfigurationViewports))
886       Объявляет — const FString RegionDefaultSize("X=1, Y=1");
887       Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoNormalizedVector2D>( "Region Size", DisplayClusterProjectionStrings::cfg::mpcdi::Attributes::Region::Size, Blueprint, ConfigurationViewports,&RegionDefaultSize))
894     Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFile>( "Alpha Mask", DisplayClusterProjectionStrings::cfg::mpcdi::FileAlpha, Blueprint, ConfigurationViewports, TArray<FString>{"png"}))
901     Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoNumber<float>>( "Alpha Gamma", DisplayClusterProjectionStrings::cfg::mpcdi::AlphaGamma, Blueprint, ConfigurationViewports, 1.f))
908     Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoFile>( "Beta Mask", DisplayClusterProjectionStrings::cfg::mpcdi::FileBeta, Blueprint, ConfigurationViewports, TArray<FString>{"png"}))
915     Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoNumber<float>>( "Scale", DisplayClusterProjectionStrings::cfg::mpcdi::WorldScale, Blueprint, ConfigurationViewports, 1.f))
922     Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoBool>( "Use Unreal Axis", DisplayClusterProjectionStrings::cfg::mpcdi::UseUnrealAxis, Blueprint, ConfigurationViewports))
929 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoComponentCombo>( "Origin", DisplayClusterProjectionStrings::cfg::mpcdi::Origin, Blueprint, ConfigurationViewports, TArray<TSubclassOf<UActorComponent>>{ USceneComponent::StaticClass() }))
935 Вызывает CustomPolicyParameters.Add(MakeShared<FPolicyParameterInfoBool>( "Enable Preview", DisplayClusterProjectionStrings::cfg::mpcdi::EnablePreview, Blueprint, ConfigurationViewports))
```

<a id="sym-805154"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateMPCDIPolicy::__anon63a99a910702

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 797 · function

```
FDisplayClusterConfiguratorProjectionCustomization::CreateMPCDIPolicy::__anon63a99a910702(const FString& SelectedItem)
```

Лямбда AST · строки 797–799

```
796 Захват лямбды — [this]
798 Вызывает PropertyUtilities.Pin()->ForceRefresh()
```

<a id="sym-805155"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 950 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 950–990

```
952 Вызывает FDisplayClusterConfiguratorPolymorphicEntityCustomization::Initialize(InPropertyHandle, CustomizationUtils)
954 Записывает в SwapGroupValue значение SwapBarrierValue = 1
955 Записывает в NvidiaOption значение MakeShared<FString>("Nvidia")
956 Записывает в CustomOption значение MakeShared<FString>("Custom")
959 Объявляет — TArray<UObject*> OuterObjects;
960 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
961 Если (OuterObjects.Num())
963   Записывает в ConfigurationClusterPtr значение Cast<UDisplayClusterConfigurationCluster>(OuterObjects[0])
965 Вызывает check(ConfigurationClusterPtr != nullptr)
969 Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
970 Объявляет — FString* SwapGroupParam = ConfigurationCluster->Sync.RenderSyncPolicy.Parameters.Find(SwapGroupName);
971 Если (SwapGroupParam != nullptr)
973   Вызывает LexTryParseString<int32>(SwapGroupValue, **SwapGroupParam)
976 Объявляет — FString* SwapBarrierParam = ConfigurationCluster->Sync.RenderSyncPolicy.Parameters.Find(SwapBarrierName);
977 Если (SwapBarrierParam != nullptr)
979   Вызывает LexTryParseString<int32>(SwapBarrierValue, **SwapBarrierParam)
983 Записывает в bIsCustomPolicy значение IsCustomTypeInConfig()
984 Если (bIsCustomPolicy)
987   Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
988   Записывает в CustomPolicy значение ConfigurationCluster->Sync.RenderSyncPolicy.Type
```

<a id="sym-805156"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 992 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 992–1008

```
995 Вызывает TypeHandle->MarkHiddenByCustomization()
998 Вызывает ResetRenderSyncPolicyOptions()
999 Вызывает AddRenderSyncPolicyRow(InChildBuilder)
1000 Вызывает AddNvidiaPolicyRows(InChildBuilder)
1001 Вызывает AddCustomPolicyRow(InChildBuilder)
1004 Вызывает InChildBuilder .AddProperty(ParametersHandle.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomRowsVisibility))) .ShouldAutoExpand(true)
```

<a id="sym-805157"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomRowsVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1010 · function

```
EVisibility FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomRowsVisibility() const
```

AST · строки 1010–1018

```
1012 Если (bIsCustomPolicy)
1014   Возвращает EVisibility::Visible
1017 Возвращает EVisibility::Collapsed
```

<a id="sym-805158"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetNvidiaPolicyRowsVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1020 · function

```
EVisibility FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetNvidiaPolicyRowsVisibility() const
```

AST · строки 1020–1031

```
1022 Если (UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get())
1024   Если (ConfigurationCluster->Sync.RenderSyncPolicy.Type.Equals(*NvidiaOption.Get()))
1026     Возвращает EVisibility::Visible
1030 Возвращает EVisibility::Collapsed
```

<a id="sym-805159"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::ResetRenderSyncPolicyOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1033 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::ResetRenderSyncPolicyOptions()
```

AST · строки 1033–1049

```
1035 Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1036 Вызывает check(ConfigurationCluster != nullptr)
1038 Вызывает RenderSyncPolicyOptions.Reset()
1039 Перебор — for (const FString& RenderSyncPolicy : UDisplayClusterConfigurationData::RenderSyncPolicies)
1041   Вызывает RenderSyncPolicyOptions.Add(MakeShared<FString>(RenderSyncPolicy))
1045 Если (!bIsCustomPolicy)
1047   Вызывает RenderSyncPolicyOptions.Add(CustomOption)
```

<a id="sym-805160"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddRenderSyncPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1051 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddRenderSyncPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 1051–1078

```
1053 Если (RenderSyncPolicyComboBox.IsValid())
1055   Завершает вызов без значения
1058 Операция — InChildBuilder.AddCustomRow(TypeHandle->GetPropertyDisplayName()) .NameContent() [ TypeHandle->CreatePropertyNameWidget(FText::GetEmpty(), LOCTEXT("RenderSyncPolicyToolTip", "Specify your nDisplay Render Sync Policy")) ] .ValueContent() [ SAssignNew(RenderSyncPolicyComboBox, SDisplayClusterConfigurationSearchableComboBox) .OptionsSource(&RenderSyncPolicyOptions) .OnGenerateWidget(this, &FDisplayClusterConfiguratorRenderSyncPolicyCustomization::MakeRenderSyncPolicyOptionComboWidget) .OnSelectionChanged(this, &FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnRenderSyncPolicySelected) .ContentPadding(2) .MaxListHeight(200.0f) .Content() [ SNew(STextBlock) .Text(this, &FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetSelectedRenderSyncPolicyText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-805161"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1080 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows(IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 1080–1131

```
1082 Операция — InChildBuilder.AddCustomRow(TypeHandle->GetPropertyDisplayName()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetNvidiaPolicyRowsVisibility))) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SwapGroup", "Swap Group")) ] .ValueContent() [ SAssignNew(SwapGroupSpinBox, SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(1) .MaxValue(9) .Value_Lambda([this]() { return SwapGroupValue; }) .OnValueChanged_Lambda([this](int32 InValue) { SwapGroupValue = InValue; AddToParameterMap(SwapGroupName, FString::FromInt(SwapGroupValue)); }) ]
1107 Операция — InChildBuilder.AddCustomRow(TypeHandle->GetPropertyDisplayName()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetNvidiaPolicyRowsVisibility))) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SwapBarrier", "Swap Barrier")) ] .ValueContent() [ SAssignNew(SwapBarrierSpinBox, SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(1) .MaxValue(9) .Value_Lambda([this]() { return SwapBarrierValue; }) .OnValueChanged_Lambda([this](int32 InValue) { SwapBarrierValue = InValue; AddToParameterMap(SwapBarrierName, FString::FromInt(SwapBarrierValue)); }) ]
```

<a id="sym-805162"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows::__anon63a99a910802

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1097 · function

```
FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows::__anon63a99a910802()
```

Лямбда AST · строки 1097–1099

```
1096 Захват лямбды — [this]
1098 Возвращает SwapGroupValue
```

<a id="sym-805163"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows::__anon63a99a910902

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1101 · function

```
FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows::__anon63a99a910902(int32 InValue)
```

Лямбда AST · строки 1101–1104

```
1100 Захват лямбды — [this]
1102 Записывает в SwapGroupValue значение InValue
1103 Вызывает AddToParameterMap(SwapGroupName, FString::FromInt(SwapGroupValue))
```

<a id="sym-805164"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows::__anon63a99a910a02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1122 · function

```
FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows::__anon63a99a910a02()
```

Лямбда AST · строки 1122–1124

```
1121 Захват лямбды — [this]
1123 Возвращает SwapBarrierValue
```

<a id="sym-805165"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows::__anon63a99a910b02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1126 · function

```
FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows::__anon63a99a910b02(int32 InValue)
```

Лямбда AST · строки 1126–1129

```
1125 Захват лямбды — [this]
1127 Записывает в SwapBarrierValue значение InValue
1128 Вызывает AddToParameterMap(SwapBarrierName, FString::FromInt(SwapBarrierValue))
```

<a id="sym-805166"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddCustomPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1133 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddCustomPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 1133–1155

```
1135 Если (CustomPolicyRow.IsValid())
1137   Завершает вызов без значения
1140 Объявляет — FText SyncProjectionName = LOCTEXT("SyncProjectionName", "Name");
1142 Операция — InChildBuilder.AddCustomRow(SyncProjectionName) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomRowsVisibility))) .NameContent() [ SNew(STextBlock).Text(SyncProjectionName) ] .ValueContent() [ SAssignNew(CustomPolicyRow, SEditableTextBox) .Text(this, &FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomPolicyText) .OnTextCommitted(this, &FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnTextCommittedInCustomPolicyText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-805167"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::MakeRenderSyncPolicyOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1157 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorRenderSyncPolicyCustomization::MakeRenderSyncPolicyOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 1157–1175

```
1159 Объявляет — FString TypeStr = *InItem;
1160 Объявляет — int32 TypeIndex = GetPolicyTypeIndex(TypeStr);
1162 Объявляет — FText DisplayText;
1163 Если (TypeIndex > INDEX_NONE)
1165   Записывает в DisplayText значение FText::Format(LOCTEXT("RenderPolicyTypeDisplayFormat", "{0} ({1})"), FText::FromString(TypeStr), FText::AsNumber(TypeIndex))
1167 Иначе
1169   Записывает в DisplayText значение FText::FromString(TypeStr)
1172 Возвращает SNew(STextBlock) .Text(DisplayText) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-805168"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnRenderSyncPolicySelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1177 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnRenderSyncPolicySelected(TSharedPtr<FString> InPolicy,ESelectInfo::Type SelectInfo)
```

AST · строки 1177–1218

```
1179 Если (InPolicy.IsValid())
1181   Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1182   Вызывает check(ConfigurationCluster != nullptr)
1184   Объявляет — const FString SelectedPolicy = *InPolicy.Get();
1186   Вызывает ConfigurationCluster->Modify()
1187   Вызывает ModifyBlueprint()
1189   Если (SelectedPolicy.Equals(*CustomOption.Get()))
1191     Записывает в bIsCustomPolicy значение true
1192     Вызывает TypeHandle->SetValue(CustomPolicy)
1193     Вызывает IsCustomHandle->SetValue(true)
1195   Иначе
1197     Записывает в bIsCustomPolicy значение false
1198     Вызывает TypeHandle->SetValue(SelectedPolicy)
1199     Вызывает IsCustomHandle->SetValue(false)
1202   Если (ConfigurationCluster->Sync.RenderSyncPolicy.Type.Equals(*NvidiaOption.Get()))
1204     Вызывает AddToParameterMap(SwapGroupName, FString::FromInt(SwapGroupValue))
1205     Вызывает AddToParameterMap(SwapBarrierName, FString::FromInt(SwapBarrierValue))
1207   Иначе
1209     Вызывает RemoveFromParameterMap(SwapGroupName)
1210     Вызывает RemoveFromParameterMap(SwapBarrierName)
1214   Вызывает ResetRenderSyncPolicyOptions()
1215   Вызывает RenderSyncPolicyComboBox->ResetOptionsSource(&RenderSyncPolicyOptions)
1216   Вызывает RenderSyncPolicyComboBox->SetIsOpen(false)
```

<a id="sym-805169"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetSelectedRenderSyncPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1220 · function

```
FText FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetSelectedRenderSyncPolicyText() const
```

AST · строки 1220–1244

```
1222 Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1223 Если (ConfigurationCluster == nullptr)
1225   Возвращает FText::GetEmpty()
1228 Если (bIsCustomPolicy)
1230   Возвращает FText::FromString(*CustomOption.Get())
1233 Объявляет — FString TypeStr = ConfigurationCluster->Sync.RenderSyncPolicy.Type;
1234 Объявляет — int32 TypeIndex = GetPolicyTypeIndex(TypeStr);
1236 Если (TypeIndex > INDEX_NONE)
1238   Возвращает FText::Format(LOCTEXT("RenderPolicyTypeDisplayFormat", "{0} ({1})"), FText::FromString(TypeStr), FText::AsNumber(TypeIndex))
1240 Иначе
1242   Возвращает FText::FromString(TypeStr)
```

<a id="sym-805170"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1246 · function

```
FText FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomPolicyText() const
```

Возвращает результат FText::FromString с аргументами CustomPolicy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1246–1249

```
1248 Возвращает FText::FromString(CustomPolicy)
```

<a id="sym-805171"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::IsCustomTypeInConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1251 · function

```
bool FDisplayClusterConfiguratorRenderSyncPolicyCustomization::IsCustomTypeInConfig() const
```

AST · строки 1251–1270

```
1253 Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1254 Вызывает check(ConfigurationCluster != nullptr)
1256 Если (ConfigurationCluster->Sync.RenderSyncPolicy.bIsCustom)
1258   Возвращает true
1261 Перебор — for (const FString& Policy : UDisplayClusterConfigurationData::RenderSyncPolicies)
1263   Если (ConfigurationCluster->Sync.RenderSyncPolicy.Type.ToLower().Equals(Policy.ToLower()))
1265     Возвращает false
1269 Возвращает true
```

<a id="sym-805172"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetPolicyTypeIndex

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1272 · function

```
int32 FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetPolicyTypeIndex(const FString & Type) const
```

AST · строки 1272–1290

```
1274 Объявляет — int32 TypeIndex = INDEX_NONE;
1276 Если (Type.ToLower().Equals(DisplayClusterConfigurationStrings::config::cluster::render_sync::None))
1278   Записывает в TypeIndex значение 0
1280 Иначе
1280   Если (Type.ToLower().Equals(DisplayClusterConfigurationStrings::config::cluster::render_sync::Ethernet))
1282     Записывает в TypeIndex значение 1
1284   Иначе
1284     Если (Type.ToLower().Equals(DisplayClusterConfigurationStrings::config::cluster::render_sync::Nvidia))
1286       Записывает в TypeIndex значение 2
1289 Возвращает TypeIndex
```

<a id="sym-805173"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnTextCommittedInCustomPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1292 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnTextCommittedInCustomPolicyText(const FText & InValue,ETextCommit::Type CommitType)
```

AST · строки 1292–1315

```
1294 Записывает в CustomPolicy значение InValue.ToString()
1297 Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1298 Вызывает check(ConfigurationCluster != nullptr)
1300 Вызывает TypeHandle->SetValue(CustomPolicy)
1303 Записывает в bIsCustomPolicy значение true
1304 Перебор — for (const FString& ProjectionPolicy : UDisplayClusterConfigurationData::ProjectionPolicies)
1306   Если (CustomPolicy.Equals(ProjectionPolicy))
1308     Записывает в bIsCustomPolicy значение false
1310     Вызывает RenderSyncPolicyComboBox->SetSelectedItem(MakeShared<FString>(CustomPolicy))
1312     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-805174"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddToParameterMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1317 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddToParameterMap(const FString & Key,const FString & Value)
```

AST · строки 1317–1331

```
1320 Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1321 Вызывает check(ConfigurationCluster != nullptr)
1323 Объявляет — FStructProperty* SyncStructProperty = FindFProperty<FStructProperty>(ConfigurationCluster->GetClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationCluster, Sync));
1324 Вызывает check(SyncStructProperty)
1326 Объявляет — FStructProperty* RenderStructProperty = FindFProperty<FStructProperty>(SyncStructProperty->Struct, GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationClusterSync, RenderSyncPolicy));
1327 Вызывает check(RenderStructProperty)
1329 Объявляет — uint8* MapContainer = RenderStructProperty->ContainerPtrToValuePtr<uint8>(&ConfigurationCluster->Sync);
1330 Вызывает UE::DisplayClusterConfiguratorPropertyUtils::AddKeyValueToMap(MapContainer, ParametersHandle, Key, Value)
```

<a id="sym-805175"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::RemoveFromParameterMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1333 · function

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::RemoveFromParameterMap(const FString & Key)
```

AST · строки 1333–1346

```
1335 Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1336 Вызывает check(ConfigurationCluster != nullptr)
1338 Объявляет — FStructProperty* SyncStructProperty = FindFProperty<FStructProperty>(ConfigurationCluster->GetClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationCluster, Sync));
1339 Вызывает check(SyncStructProperty)
1341 Объявляет — FStructProperty* RenderStructProperty = FindFProperty<FStructProperty>(SyncStructProperty->Struct, GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationClusterSync, RenderSyncPolicy));
1342 Вызывает check(RenderStructProperty)
1344 Объявляет — uint8* MapContainer = RenderStructProperty->ContainerPtrToValuePtr<uint8>(&ConfigurationCluster->Sync);
1345 Вызывает UE::DisplayClusterConfiguratorPropertyUtils::RemoveKeyFromMap(MapContainer, ParametersHandle, Key)
```

<a id="sym-805176"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1351 · function

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 1351–1363

```
1353 Вызывает FDisplayClusterConfiguratorPolymorphicEntityCustomization::Initialize(InPropertyHandle, CustomizationUtils)
1356 Объявляет — TArray<UObject*> OuterObjects;
1357 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
1358 Если (OuterObjects.Num())
1360   Записывает в ConfigurationClusterPtr значение Cast<UDisplayClusterConfigurationCluster>(OuterObjects[0])
1362 Вызывает check(ConfigurationClusterPtr != nullptr)
```

<a id="sym-805177"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1365 · function

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 1365–1374

```
1368 Вызывает TypeHandle->MarkHiddenByCustomization()
1369 Вызывает ParametersHandle->MarkHiddenByCustomization()
1372 Вызывает ResetInputSyncPolicyOptions()
1373 Вызывает AddInputSyncPolicyRow(InChildBuilder)
```

<a id="sym-805178"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::ResetInputSyncPolicyOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1376 · function

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::ResetInputSyncPolicyOptions()
```

AST · строки 1376–1387

```
1378 Вызывает InputSyncPolicyOptions.Reset()
1380 Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1381 Вызывает check(ConfigurationCluster != nullptr)
1383 Перебор — for (const FString& InputSyncPolicy : UDisplayClusterConfigurationData::InputSyncPolicies)
1385   Вызывает InputSyncPolicyOptions.Add(MakeShared<FString>(InputSyncPolicy))
```

<a id="sym-805179"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::AddInputSyncPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1389 · function

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::AddInputSyncPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 1389–1416

```
1391 Если (InputSyncPolicyComboBox.IsValid())
1393   Завершает вызов без значения
1396 Операция — InChildBuilder.AddCustomRow(TypeHandle->GetPropertyDisplayName()) .NameContent() [ TypeHandle->CreatePropertyNameWidget(FText::GetEmpty(), LOCTEXT("InputSyncPolicyTooltip", "Specify your nDisplay Input Sync Policy")) ] .ValueContent() [ SAssignNew(InputSyncPolicyComboBox, SDisplayClusterConfigurationSearchableComboBox) .OptionsSource(&InputSyncPolicyOptions) .OnGenerateWidget(this, &FDisplayClusterConfiguratorInputSyncPolicyCustomization::MakeInputSyncPolicyOptionComboWidget) .OnSelectionChanged(this, &FDisplayClusterConfiguratorInputSyncPolicyCustomization::OnInputSyncPolicySelected) .ContentPadding(2) .MaxListHeight(200.0f) .Content() [ SNew(STextBlock) .Text(this, &FDisplayClusterConfiguratorInputSyncPolicyCustomization::GetSelectedInputSyncPolicyText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-805180"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::MakeInputSyncPolicyOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1418 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorInputSyncPolicyCustomization::MakeInputSyncPolicyOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 1418–1423

```
1420 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-805181"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::OnInputSyncPolicySelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1425 · function

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::OnInputSyncPolicySelected(TSharedPtr<FString> InPolicy,ESelectInfo::Type SelectInfo)
```

AST · строки 1425–1443

```
1427 Если (InPolicy.IsValid())
1429   Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1430   Вызывает check(ConfigurationCluster != nullptr)
1432   Вызывает ConfigurationCluster->Modify()
1433   Вызывает ModifyBlueprint()
1435   Вызывает TypeHandle->SetValue(*InPolicy.Get())
1438   Вызывает ResetInputSyncPolicyOptions()
1439   Вызывает InputSyncPolicyComboBox->ResetOptionsSource(&InputSyncPolicyOptions)
1441   Вызывает InputSyncPolicyComboBox->SetIsOpen(false)
```

<a id="sym-805182"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::GetSelectedInputSyncPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.cpp, строка 1445 · function

```
FText FDisplayClusterConfiguratorInputSyncPolicyCustomization::GetSelectedInputSyncPolicyText() const
```

AST · строки 1445–1454

```
1447 Объявляет — UDisplayClusterConfigurationCluster* ConfigurationCluster = ConfigurationClusterPtr.Get();
1448 Если (ConfigurationCluster == nullptr)
1450   Возвращает FText::GetEmpty()
1453 Возвращает FText::FromString(ConfigurationCluster->Sync.InputSyncPolicy.Type)
```

<a id="sym-805183"></a>

## FDisplayClusterConfiguratorProjectionCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 32 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorProjectionCustomization::MakeInstance()
```

AST · строки 32–35

```
34 Возвращает MakeShared<FDisplayClusterConfiguratorProjectionCustomization>()
```

<a id="sym-805184"></a>

## FDisplayClusterConfiguratorProjectionCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 38 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0806.md#sym-805125)

<a id="sym-805185"></a>

## FDisplayClusterConfiguratorProjectionCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 39 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0806.md#sym-805126)

<a id="sym-805186"></a>

## FDisplayClusterConfiguratorProjectionCustomization::GetCustomRowsVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 43 · prototype

```
EVisibility FDisplayClusterConfiguratorProjectionCustomization::GetCustomRowsVisibility() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805128)

<a id="sym-805187"></a>

## FDisplayClusterConfiguratorProjectionCustomization::MakeProjectionPolicyOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 44 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorProjectionCustomization::MakeProjectionPolicyOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0806.md#sym-805127)

<a id="sym-805188"></a>

## FDisplayClusterConfiguratorProjectionCustomization::ResetProjectionPolicyOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 45 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::ResetProjectionPolicyOptions()
```

[Разбор связанной реализации](symbols-0806.md#sym-805129)

<a id="sym-805189"></a>

## FDisplayClusterConfiguratorProjectionCustomization::AddProjectionPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 46 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::AddProjectionPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0806.md#sym-805130)

<a id="sym-805190"></a>

## FDisplayClusterConfiguratorProjectionCustomization::AddCustomPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 47 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::AddCustomPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0806.md#sym-805131)

<a id="sym-805191"></a>

## FDisplayClusterConfiguratorProjectionCustomization::OnProjectionPolicySelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 48 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::OnProjectionPolicySelected(TSharedPtr<FString> InPolicy,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0806.md#sym-805132)

<a id="sym-805192"></a>

## FDisplayClusterConfiguratorProjectionCustomization::GetSelectedProjectionPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 49 · prototype

```
FText FDisplayClusterConfiguratorProjectionCustomization::GetSelectedProjectionPolicyText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805133)

<a id="sym-805193"></a>

## FDisplayClusterConfiguratorProjectionCustomization::GetCustomPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 50 · prototype

```
FText FDisplayClusterConfiguratorProjectionCustomization::GetCustomPolicyText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805134)

<a id="sym-805194"></a>

## FDisplayClusterConfiguratorProjectionCustomization::GetCurrentPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 52 · prototype

```
const FString & FDisplayClusterConfiguratorProjectionCustomization::GetCurrentPolicy() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805135)

Комментарий исходника

```
Return either custom policy or selected policy.
```

<a id="sym-805195"></a>

## FDisplayClusterConfiguratorProjectionCustomization::IsCustomTypeInConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 53 · prototype

```
bool FDisplayClusterConfiguratorProjectionCustomization::IsCustomTypeInConfig() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805136)

<a id="sym-805196"></a>

## FDisplayClusterConfiguratorProjectionCustomization::OnTextCommittedInCustomPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 54 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::OnTextCommittedInCustomPolicyText(const FText & InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0806.md#sym-805137)

<a id="sym-805197"></a>

## FDisplayClusterConfiguratorProjectionCustomization::IsPolicyIdenticalAcrossEditedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 55 · prototype

```
bool FDisplayClusterConfiguratorProjectionCustomization::IsPolicyIdenticalAcrossEditedObjects(bool bRequireCustomPolicy=false) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805138)

<a id="sym-805198"></a>

## FDisplayClusterConfiguratorProjectionCustomization::BuildParametersForPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 69 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::BuildParametersForPolicy(const FString & Policy,IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0806.md#sym-805139)

Комментарий исходника

```
Given a policy create all parameters.
```

<a id="sym-805199"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateSimplePolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 71 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateSimplePolicy(UDisplayClusterBlueprint * Blueprint)
```

Реализация для этой записи пока не установлена.

<a id="sym-805200"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateCameraPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 72 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateCameraPolicy(UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0806.md#sym-805140)

<a id="sym-805201"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateMeshPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 73 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateMeshPolicy(UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0806.md#sym-805141)

<a id="sym-805202"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateDomePolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 74 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateDomePolicy(UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0806.md#sym-805142)

<a id="sym-805203"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateVIOSOPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 75 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateVIOSOPolicy(UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0806.md#sym-805143)

<a id="sym-805204"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateEasyBlendPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 76 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateEasyBlendPolicy(UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0806.md#sym-805145)

<a id="sym-805205"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 77 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateManualPolicy(UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0806.md#sym-805147)

<a id="sym-805206"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateMPCDIPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 78 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateMPCDIPolicy(UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0806.md#sym-805153)

<a id="sym-805207"></a>

## FDisplayClusterConfiguratorProjectionCustomization::CreateReferencePolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 79 · prototype

```
void FDisplayClusterConfiguratorProjectionCustomization::CreateReferencePolicy(UDisplayClusterBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0806.md#sym-805146)

<a id="sym-805208"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 99 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorRenderSyncPolicyCustomization::MakeInstance()
```

AST · строки 99–102

```
101 Возвращает MakeShared<FDisplayClusterConfiguratorRenderSyncPolicyCustomization>()
```

<a id="sym-805209"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 105 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0806.md#sym-805155)

<a id="sym-805210"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 106 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0806.md#sym-805156)

<a id="sym-805211"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomRowsVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 109 · prototype

```
EVisibility FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomRowsVisibility() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805157)

<a id="sym-805212"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetNvidiaPolicyRowsVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 110 · prototype

```
EVisibility FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetNvidiaPolicyRowsVisibility() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805158)

<a id="sym-805213"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::ResetRenderSyncPolicyOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 112 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::ResetRenderSyncPolicyOptions()
```

[Разбор связанной реализации](symbols-0806.md#sym-805159)

<a id="sym-805214"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddRenderSyncPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 113 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddRenderSyncPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0806.md#sym-805160)

<a id="sym-805215"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 114 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddNvidiaPolicyRows(IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0806.md#sym-805161)

<a id="sym-805216"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddCustomPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 115 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddCustomPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0806.md#sym-805166)

<a id="sym-805217"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::MakeRenderSyncPolicyOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 117 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorRenderSyncPolicyCustomization::MakeRenderSyncPolicyOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0806.md#sym-805167)

<a id="sym-805218"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnRenderSyncPolicySelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 118 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnRenderSyncPolicySelected(TSharedPtr<FString> InPolicy,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0806.md#sym-805168)

<a id="sym-805219"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetSelectedRenderSyncPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 120 · prototype

```
FText FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetSelectedRenderSyncPolicyText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805169)

<a id="sym-805220"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 121 · prototype

```
FText FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetCustomPolicyText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805170)

<a id="sym-805221"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::IsCustomTypeInConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 123 · prototype

```
bool FDisplayClusterConfiguratorRenderSyncPolicyCustomization::IsCustomTypeInConfig() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805171)

<a id="sym-805222"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetPolicyTypeIndex

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 125 · prototype

```
int32 FDisplayClusterConfiguratorRenderSyncPolicyCustomization::GetPolicyTypeIndex(const FString & Type) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805172)

<a id="sym-805223"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnTextCommittedInCustomPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 127 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::OnTextCommittedInCustomPolicyText(const FText & InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0806.md#sym-805173)

<a id="sym-805224"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddToParameterMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 129 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::AddToParameterMap(const FString & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-0806.md#sym-805174)

<a id="sym-805225"></a>

## FDisplayClusterConfiguratorRenderSyncPolicyCustomization::RemoveFromParameterMap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 130 · prototype

```
void FDisplayClusterConfiguratorRenderSyncPolicyCustomization::RemoveFromParameterMap(const FString & Key)
```

[Разбор связанной реализации](symbols-0806.md#sym-805175)

<a id="sym-805226"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 163 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfiguratorInputSyncPolicyCustomization::MakeInstance()
```

AST · строки 163–166

```
165 Возвращает MakeShared<FDisplayClusterConfiguratorInputSyncPolicyCustomization>()
```

<a id="sym-805227"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 169 · prototype

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0806.md#sym-805176)

<a id="sym-805228"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 170 · prototype

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0806.md#sym-805177)

<a id="sym-805229"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::ResetInputSyncPolicyOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 173 · prototype

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::ResetInputSyncPolicyOptions()
```

[Разбор связанной реализации](symbols-0806.md#sym-805178)

<a id="sym-805230"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::AddInputSyncPolicyRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 175 · prototype

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::AddInputSyncPolicyRow(IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0806.md#sym-805179)

<a id="sym-805231"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::MakeInputSyncPolicyOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 177 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorInputSyncPolicyCustomization::MakeInputSyncPolicyOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0806.md#sym-805180)

<a id="sym-805232"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::OnInputSyncPolicySelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 178 · prototype

```
void FDisplayClusterConfiguratorInputSyncPolicyCustomization::OnInputSyncPolicySelected(TSharedPtr<FString> InPolicy,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0806.md#sym-805181)

<a id="sym-805233"></a>

## FDisplayClusterConfiguratorInputSyncPolicyCustomization::GetSelectedInputSyncPolicyText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyDetailCustomization.h, строка 180 · prototype

```
FText FDisplayClusterConfiguratorInputSyncPolicyCustomization::GetSelectedInputSyncPolicyText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805182)

<a id="sym-805234"></a>

## FPolicyParameterInfo::FPolicyParameterInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 58 · function

```
FPolicyParameterInfo::FPolicyParameterInfo(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const FString * InInitialValue)
```

AST · строки 58–77

```
65 Записывает в ParamDisplayName значение InDisplayName
66 Записывает в ParamTooltip значение FText::GetEmpty()
67 Записывает в ParamKey значение InKey
68 Записывает в BlueprintOwnerPtr значение InBlueprint
69 Записывает в ConfigurationViewports значение InConfigurationViewports
71 Записывает в BlueprintEditorPtrCached значение FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(InBlueprint)
73 Если (InInitialValue)
75   Записывает в InitialValue значение MakeShared<FString>(*InInitialValue)
```

<a id="sym-805235"></a>

## FPolicyParameterInfo::SetParameterVisibilityDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 79 · function

```
void FPolicyParameterInfo::SetParameterVisibilityDelegate(FParameterVisible InDelegate)
```

Выполняет присваивание OnParameterVisibilityCheck из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в OnParameterVisibilityCheck значение InDelegate
```

<a id="sym-805236"></a>

## FPolicyParameterInfo::GetOrAddCustomParameterValueText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 84 · function

```
FText FPolicyParameterInfo::GetOrAddCustomParameterValueText() const
```

AST · строки 84–111

```
86 Если (!DoParametersMatchForAllViewports())
88   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
91 Объявляет — FString* ParameterValue = nullptr;
93 Если (ConfigurationViewports.Num() > 0)
95   Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = ConfigurationViewports[0].Get();
96   Вызывает check(ConfigurationViewport != nullptr)
98   Записывает в ParameterValue значение ConfigurationViewport->ProjectionPolicy.Parameters.Find(GetParameterKey())
99   Если (ParameterValue == nullptr)
101     Вызывает UpdateCustomParameterValueText(InitialValue.IsValid() ? *InitialValue : TEXT(""), false)
102     Записывает в ParameterValue значение ConfigurationViewport->ProjectionPolicy.Parameters.Find(GetParameterKey())
106 Если (ParameterValue == nullptr)
108   Возвращает FText::GetEmpty()
110 Возвращает FText::FromString(*ParameterValue)
```

<a id="sym-805237"></a>

## FPolicyParameterInfo::IsParameterAlreadyAdded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 113 · function

```
bool FPolicyParameterInfo::IsParameterAlreadyAdded() const
```

AST · строки 113–127

```
115 Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
117   Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = Viewport.Get();
118   Вызывает check(ConfigurationViewport != nullptr)
120   Если (ConfigurationViewport->ProjectionPolicy.Parameters.Contains(GetParameterKey()))
122     Возвращает true
126 Возвращает false
```

<a id="sym-805238"></a>

## FPolicyParameterInfo::DoParametersMatchForAllViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 129 · function

```
bool FPolicyParameterInfo::DoParametersMatchForAllViewports() const
```

AST · строки 129–154

```
131 Объявляет — FString LastParameterValue;
132 Объявляет — bool bFirstParamFound = false;
133 Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
135   Если (!Viewport.IsValid())
137     Переходит к следующей итерации — continue;
140   Если (FString* ParameterValue = Viewport->ProjectionPolicy.Parameters.Find(GetParameterKey()))
142     Если (bFirstParamFound && LastParameterValue != *ParameterValue)
144       Возвращает false
147     Записывает в LastParameterValue значение *ParameterValue
150   Записывает в bFirstParamFound значение true
153 Возвращает true
```

<a id="sym-805239"></a>

## FPolicyParameterInfo::UpdateCustomParameterValueText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 156 · function

```
void FPolicyParameterInfo::UpdateCustomParameterValueText(const FString & NewValue,bool bNotify) const
```

AST · строки 156–205

```
158 Объявляет — bool bHasChanged = false;
159 Объявляет — FScopedTransaction Transaction(LOCTEXT("UpdateParameterText", "Update Parameter"));
160 Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
162   Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = Viewport.Get();
163   Вызывает check(ConfigurationViewport != nullptr)
165   Объявляет — const FString& Key = GetParameterKey();
167   Если (const FString *OldValue = ConfigurationViewport->ProjectionPolicy.Parameters.Find(Key))
169     Если (*OldValue == NewValue)
171       Переходит к следующей итерации — continue;
175   Записывает в bHasChanged значение true
176   Вызывает ConfigurationViewport->Modify()
178   Объявляет — FStructProperty* StructProperty = FindFProperty<FStructProperty>(ConfigurationViewport->GetClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ProjectionPolicy));
179   Вызывает check(StructProperty)
181   Объявляет — const TSharedPtr<ISinglePropertyView> ProjectionPolicyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( ConfigurationViewport, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, ProjectionPolicy));
184   Вызывает check(ProjectionPolicyView.IsValid())
186   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = ProjectionPolicyView->GetPropertyHandle()->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationPolymorphicEntity, Parameters));
187   Вызывает check(PropertyHandle.IsValid())
189   Объявляет — uint8* MapContainer = StructProperty->ContainerPtrToValuePtr<uint8>(ConfigurationViewport);
190   Вызывает UE::DisplayClusterConfiguratorPropertyUtils::AddKeyValueToMap(MapContainer, PropertyHandle, Key, NewValue)
193 Если (bNotify && bHasChanged)
195   Если (FDisplayClusterConfiguratorBlueprintEditor* BlueprintEditor = FDisplayClusterConfiguratorUtils::GetBlueprintEditorForObject(BlueprintOwnerPtr.Get()))
197     Вызывает BlueprintEditor->ClusterChanged(true)
198     Вызывает BlueprintEditor->RefreshDisplayClusterPreviewActor()
201 Если (!bHasChanged)
203   Вызывает Transaction.Cancel()
```

<a id="sym-805240"></a>

## FPolicyParameterInfo::IsParameterVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 207 · function

```
EVisibility FPolicyParameterInfo::IsParameterVisible() const
```

AST · строки 207–210

```
209 Возвращает OnParameterVisibilityCheck.IsBound() ? OnParameterVisibilityCheck.Execute(GetOrAddCustomParameterValueText()) : EVisibility::Visible
```

<a id="sym-805241"></a>

## FPolicyParameterInfoCombo::FPolicyParameterInfoCombo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 212 · function

```
FPolicyParameterInfoCombo::FPolicyParameterInfoCombo(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const TArray<FString> & InValues,const FString * InInitialItem,bool bSort)
```

AST · строки 212–229

```
214 Инициализирует — : FPolicyParameterInfo(InDisplayName, InKey, InBlueprint, InConfigurationViewports, InInitialItem)
216 Перебор — for (const FString& Value : InValues)
218   Вызывает CustomParameterOptions.Add(MakeShared<FString>(Value))
221 Если (bSort)
223   Вызывает CustomParameterOptions.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { // Default sort isn't compatible with TSharedPtr<FString>. return *A < *B; })
```

<a id="sym-805242"></a>

## FPolicyParameterInfoCombo::FPolicyParameterInfoCombo::__anon13753c3f0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 224 · function

```
FPolicyParameterInfoCombo::FPolicyParameterInfoCombo::__anon13753c3f0102(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 224–227

```
223 Захват лямбды — []
226 Возвращает *A < *B
```

<a id="sym-805243"></a>

## FPolicyParameterInfoCombo::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 231 · function

```
void FPolicyParameterInfoCombo::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 231–258

```
233 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FPolicyParameterInfo::GetParameterDisplayName) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() [ SAssignNew(GetCustomParameterValueComboBox(), SDisplayClusterConfigurationSearchableComboBox) .OptionsSource(&GetCustomParameterOptions()) .InitiallySelectedItem(InitialValue) .OnGenerateWidget(this, &FPolicyParameterInfoCombo::MakeCustomParameterValueComboWidget) .OnSelectionChanged(this, &FPolicyParameterInfoCombo::OnCustomParameterValueSelected) .Visibility(this, &FPolicyParameterInfoCombo::IsParameterVisible) .ContentPadding(2) .MaxListHeight(200.0f) .Content() [ SNew(STextBlock) .Text(this, &FPolicyParameterInfoCombo::GetOrAddCustomParameterValueText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-805244"></a>

## FPolicyParameterInfoCombo::SetOnSelectedDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 260 · function

```
void FPolicyParameterInfoCombo::SetOnSelectedDelegate(FOnItemSelected InDelegate)
```

Выполняет присваивание OnItemSelected из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–263

```
262 Записывает в OnItemSelected значение InDelegate
```

<a id="sym-805245"></a>

## FPolicyParameterInfoCombo::MakeCustomParameterValueComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 265 · function

```
TSharedRef<SWidget> FPolicyParameterInfoCombo::MakeCustomParameterValueComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 265–270

```
267 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-805246"></a>

## FPolicyParameterInfoCombo::OnCustomParameterValueSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 272 · function

```
void FPolicyParameterInfoCombo::OnCustomParameterValueSelected(TSharedPtr<FString> InValue,ESelectInfo::Type SelectInfo)
```

AST · строки 272–277

```
274 Объявляет — const FString ValueString = InValue.IsValid() ? *InValue.Get() : "";
275 Вызывает UpdateCustomParameterValueText(ValueString)
276 Вызывает OnItemSelected.ExecuteIfBound(ValueString)
```

<a id="sym-805247"></a>

## FPolicyParameterInfoComponentCombo::FPolicyParameterInfoComponentCombo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 280 · function

```
FPolicyParameterInfoComponentCombo::FPolicyParameterInfoComponentCombo(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const TArray<TSubclassOf<UActorComponent>> & InComponentClasses)
```

AST · строки 280–296

```
285 Инициализирует — : FPolicyParameterInfoCombo(InDisplayName, InKey, InBlueprint, InConfigurationViewports, {}, nullptr)
287 Записывает в ComponentTypes значение InComponentClasses
288 Если (BlueprintEditorPtrCached)
293   Объявляет — ADisplayClusterRootActor* RootActor = CastChecked<ADisplayClusterRootActor>(BlueprintEditorPtrCached->GetPreviewActor());
294   Вызывает CreateParameterValues(RootActor)
```

<a id="sym-805248"></a>

## FPolicyParameterInfoComponentCombo::CreateParameterValues

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 298 · function

```
void FPolicyParameterInfoComponentCombo::CreateParameterValues(ADisplayClusterRootActor * RootActor)
```

AST · строки 298–322

```
300 Перебор — for (const TSubclassOf<UActorComponent>& ComponentType : ComponentTypes)
302   Объявляет — TArray<UActorComponent*> ActorComponents;
303   Вызывает RootActor->GetComponents(ComponentType, ActorComponents)
304   Перебор — for (UActorComponent* ActorComponent : ActorComponents)
309     Объявляет — const bool bIsImplicitComponent = ActorComponent->GetName().EndsWith(FDisplayClusterConfiguratorUtils::GetImplSuffix());
310     Объявляет — const bool bIsVisualizationComponent = ActorComponent->IsA<UStaticMeshComponent>() && ActorComponent->IsVisualizationComponent();
311     Объявляет — const bool bIsScreenComponent = ActorComponent->IsA<UDisplayClusterScreenComponent>();
313     Если (bIsImplicitComponent || (bIsVisualizationComponent && !bIsScreenComponent))
316       Переходит к следующей итерации — continue;
318     Объявляет — const FString ComponentName = ActorComponent->GetName();
319     Вызывает CustomParameterOptions.Add(MakeShared<FString>(ComponentName))
```

<a id="sym-805249"></a>

## FPolicyParameterInfoViewportCombo::FPolicyParameterInfoViewportCombo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 324 · function

```
FPolicyParameterInfoViewportCombo::FPolicyParameterInfoViewportCombo(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

AST · строки 324–332

```
329 Инициализирует — : FPolicyParameterInfoCombo(InDisplayName, InKey, InBlueprint, InConfigurationViewports, {}, nullptr)
331 Вызывает CreateParameterValues()
```

<a id="sym-805250"></a>

## FPolicyParameterInfoViewportCombo::CreateParameterValues

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 334 · function

```
void FPolicyParameterInfoViewportCombo::CreateParameterValues()
```

AST · строки 334–399

```
340 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = nullptr;
341 Объявляет — TSet<FString> EditedViewportIds;
344 Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
346   Если (Viewport.IsValid())
348     Объявляет — UDisplayClusterConfigurationClusterNode* CurrentClusterNode = Viewport->GetTypedOuter<UDisplayClusterConfigurationClusterNode>();
349     Если (CurrentClusterNode)
352       Если (!ClusterNode)
354         Записывает в ClusterNode значение CurrentClusterNode
359       Если (ClusterNode == CurrentClusterNode)
361         Перебор — for (const auto& ViewportPair : ClusterNode->Viewports)
363           Если (ViewportPair.Value == Viewport.Get())
365             Вызывает EditedViewportIds.Add(ViewportPair.Key)
366             Выходит из ближайшего цикла или switch — break;
375 Если (!ClusterNode)
377   Завершает вызов без значения
381 Перебор — for (const auto& ViewportPair : ClusterNode->Viewports)
383   Объявляет — const FString& ViewportId = ViewportPair.Key;
386   Если (EditedViewportIds.Contains(ViewportId))
388     Переходит к следующей итерации — continue;
391   Вызывает CustomParameterOptions.Add(MakeShared<FString>(ViewportId))
395 Вызывает CustomParameterOptions.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { return *A < *B; })
```

<a id="sym-805251"></a>

## FPolicyParameterInfoViewportCombo::CreateParameterValues::__anon13753c3f0202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 396 · function

```
FPolicyParameterInfoViewportCombo::CreateParameterValues::__anon13753c3f0202(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — []
397 Возвращает *A < *B
```

<a id="sym-805252"></a>

## FPolicyParameterInfoViewportCombo::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 401 · function

```
void FPolicyParameterInfoViewportCombo::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 401–438

```
403 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FPolicyParameterInfo::GetParameterDisplayName) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() [ SAssignNew(GetCustomParameterValueComboBox(), SDisplayClusterConfigurationSearchableComboBox) .OptionsSource(&GetCustomParameterOptions()) .InitiallySelectedItem(InitialValue) .OnGenerateWidget_Lambda([this](TSharedPtr<FString> InItem) { return MakeCustomParameterValueComboWidget(InItem); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> InValue, ESelectInfo::Type SelectInfo) { OnCustomParameterValueSelected(InValue, SelectInfo); }) .Visibility_Lambda([this]() { return IsParameterVisible(); }) .IsEnabled(this, &FPolicyParameterInfoViewportCombo::AreAllViewportsInSameClusterNode) .ContentPadding(2) .MaxListHeight(200.0f) .Content() [ SNew(STextBlock) .Text(this, &FPolicyParameterInfoCombo::GetOrAddCustomParameterValueText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-805253"></a>

## FPolicyParameterInfoViewportCombo::CreateCustomRowWidget::__anon13753c3f0302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 417 · function

```
FPolicyParameterInfoViewportCombo::CreateCustomRowWidget::__anon13753c3f0302(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [this]
418 Возвращает MakeCustomParameterValueComboWidget(InItem)
```

<a id="sym-805254"></a>

## FPolicyParameterInfoViewportCombo::CreateCustomRowWidget::__anon13753c3f0402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 421 · function

```
FPolicyParameterInfoViewportCombo::CreateCustomRowWidget::__anon13753c3f0402(TSharedPtr<FString> InValue, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [this]
422 Вызывает OnCustomParameterValueSelected(InValue, SelectInfo)
```

<a id="sym-805255"></a>

## FPolicyParameterInfoViewportCombo::CreateCustomRowWidget::__anon13753c3f0502

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 425 · function

```
FPolicyParameterInfoViewportCombo::CreateCustomRowWidget::__anon13753c3f0502()
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [this]
426 Возвращает IsParameterVisible()
```

<a id="sym-805256"></a>

## FPolicyParameterInfoViewportCombo::AreAllViewportsInSameClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 440 · function

```
bool FPolicyParameterInfoViewportCombo::AreAllViewportsInSameClusterNode() const
```

AST · строки 440–470

```
442 Объявляет — UDisplayClusterConfigurationClusterNode* FirstClusterNode = nullptr;
444 Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
446   Если (Viewport.IsValid())
448     Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = Viewport->GetTypedOuter<UDisplayClusterConfigurationClusterNode>();
450     Если (!ClusterNode)
453       Возвращает false
456     Если (!FirstClusterNode)
458       Записывает в FirstClusterNode значение ClusterNode
460     Иначе
460       Если (FirstClusterNode != ClusterNode)
463         Возвращает false
469 Возвращает FirstClusterNode != nullptr
```

<a id="sym-805257"></a>

## FPolicyParameterInfoText::FPolicyParameterInfoText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 473 · function

```
FPolicyParameterInfoText::FPolicyParameterInfoText(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

AST · строки 473–478

```
475 Инициализирует — : FPolicyParameterInfo(InDisplayName, InKey, InBlueprint, InConfigurationViewports)
477 Пустое тело функции.
```

<a id="sym-805258"></a>

## FPolicyParameterInfoText::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 480 · function

```
void FPolicyParameterInfoText::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 480–500

```
482 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FPolicyParameterInfoText::GetOrAddCustomParameterValueText) .OnTextCommitted_Lambda([this](const FText& InValue, ETextCommit::Type InCommitType) { UpdateCustomParameterValueText(InValue.ToString()); }) ]
```

<a id="sym-805259"></a>

## FPolicyParameterInfoText::CreateCustomRowWidget::__anon13753c3f0602

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 496 · function

```
FPolicyParameterInfoText::CreateCustomRowWidget::__anon13753c3f0602(const FText& InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 496–498

```
495 Захват лямбды — [this]
497 Вызывает UpdateCustomParameterValueText(InValue.ToString())
```

<a id="sym-805260"></a>

## FPolicyParameterInfoBool::FPolicyParameterInfoBool

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 502 · function

```
FPolicyParameterInfoBool::FPolicyParameterInfoBool(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,bool bInvertValue)
```

AST · строки 502–507

```
503 Инициализирует — : FPolicyParameterInfo(InDisplayName, InKey, InBlueprint, InConfigurationViewports), bInvertValue(bInvertValue)
506 Пустое тело функции.
```

<a id="sym-805261"></a>

## FPolicyParameterInfoBool::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 509 · function

```
void FPolicyParameterInfoBool::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 509–529

```
511 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FPolicyParameterInfoBool::IsChecked) .OnCheckStateChanged_Lambda([this](ECheckBoxState InValue) { const bool bIsChecked = InValue == ECheckBoxState::Checked; UpdateCustomParameterValueText(DisplayClusterTypesConverter::template ToString(bInvertValue ? !bIsChecked : bIsChecked)); }) ]
```

<a id="sym-805262"></a>

## FPolicyParameterInfoBool::CreateCustomRowWidget::__anon13753c3f0702

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 524 · function

```
FPolicyParameterInfoBool::CreateCustomRowWidget::__anon13753c3f0702(ECheckBoxState InValue)
```

Лямбда AST · строки 524–527

```
523 Захват лямбды — [this]
525 Объявляет — const bool bIsChecked = InValue == ECheckBoxState::Checked;
526 Вызывает UpdateCustomParameterValueText(DisplayClusterTypesConverter::template ToString(bInvertValue ? !bIsChecked : bIsChecked))
```

<a id="sym-805263"></a>

## FPolicyParameterInfoBool::IsChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 531 · function

```
ECheckBoxState FPolicyParameterInfoBool::IsChecked() const
```

AST · строки 531–543

```
533 Если (!DoParametersMatchForAllViewports())
535   Возвращает ECheckBoxState::Undetermined
538 Объявляет — const FString StrValue = GetOrAddCustomParameterValueText().ToString().ToLower();
539 Объявляет — const bool bValue = DisplayClusterTypesConverter::template FromString<bool>(StrValue);
540 Объявляет — const bool bIsChecked = bInvertValue ? !bValue : bValue;
542 Возвращает bIsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-805264"></a>

## FPolicyParameterInfoFile::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 546 · function

```
void FPolicyParameterInfoFile::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 546–579

```
548 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .IsReadOnly(true) .Text(this, &FPolicyParameterInfoFile::GetOrAddCustomParameterValueText) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .OnClicked(this, &FPolicyParameterInfoFile::OnChangePathClicked) .ToolTipText(LOCTEXT("ChangeSourcePath_Tooltip", "Browse for file")) [ SNew(STextBlock) .Text(LOCTEXT("...", "...")) ] ] ]
```

<a id="sym-805265"></a>

## FPolicyParameterInfoFile::OpenSelectFileDialogue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 581 · function

```
void FPolicyParameterInfoFile::OpenSelectFileDialogue()
```

AST · строки 581–651

```
583 Объявляет — FString FileTypes;
584 Объявляет — FString AllExtensions;
586 Перебор — for (const FString& Format : FileExtensions)
588   Объявляет — TArray<FString> FormatComponents;
589   Вызывает Format.ParseIntoArray(FormatComponents, TEXT(";"), false)
591   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < FormatComponents.Num(); ComponentIndex += 2)
593     Объявляет — const FString& Extension = FormatComponents[ComponentIndex];
595     Если (!AllExtensions.IsEmpty())
597       Вызывает AllExtensions.AppendChar(TEXT(';'))
599     Вызывает AllExtensions.Append(TEXT("*."))
600     Вызывает AllExtensions.Append(Extension)
602     Если (!FileTypes.IsEmpty())
604       Вызывает FileTypes.AppendChar(TEXT('|'))
607     Вызывает FileTypes.Append(FString::Printf(TEXT("(*.%s)|*.%s"), *Extension, *Extension))
611 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
613   Объявляет — const FString SupportedExtensions(FString::Printf(TEXT("All Files (%s)|%s|%s"), *AllExtensions, *AllExtensions, *FileTypes));
614   Объявляет — const FString DefaultLocation(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT));
616   Объявляет — TArray<FString> OpenedFiles;
618   Объявляет — const bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("FileDialogTitle", "Open file").ToString(), DefaultLocation, TEXT(""), SupportedExtensions, EFileDialogFlags::None, OpenedFiles );
628   Если (bOpened)
630     Объявляет — FString NewPathToFile;
631     Если (!OpenedFiles.IsEmpty())
633       Объявляет — const FString& OpenedFile = OpenedFiles[0];
634       Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_IMPORT, FPaths::GetPath(OpenedFile))
637       Объявляет — const FString OutFullPath = FPaths::ConvertRelativePathToFull(OpenedFile);
640       Записывает в NewPathToFile значение DisplayClusterHelpers::filesystem::GetRelativePathForConfigResource(OutFullPath)
644     Вызывает UpdateCustomParameterValueText(NewPathToFile)
646   Иначе
```

<a id="sym-805266"></a>

## FPolicyParameterInfoFile::OnChangePathClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 653 · function

```
FReply FPolicyParameterInfoFile::OnChangePathClicked()
```

AST · строки 653–658

```
655 Вызывает OpenSelectFileDialogue()
657 Возвращает FReply::Handled()
```

<a id="sym-805267"></a>

## FPolicyParameterInfoFloatReference::MakeFloatInputWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 663 · function

```
TSharedRef<SWidget> FPolicyParameterInfoFloatReference::MakeFloatInputWidget(TSharedRef<TOptional<float>> & ProxyValue,const FText & Label,const bool bRotationInDegrees,const FLinearColor & LabelColor,const FLinearColor & LabelBackgroundColor,const float * InMinValue,const float * InMaxValue)
```

AST · строки 663–702

```
668 Объявляет — TOptional<float> MinValue, MaxValue;
670 Если (bRotationInDegrees)
672   Записывает в MinValue значение 0
673   Записывает в MaxValue значение 360
676 Если (InMinValue)
678   Записывает в MinValue значение *InMinValue
681 Если (InMaxValue)
683   Записывает в MaxValue значение *InMaxValue
687 Возвращает SNew(SNumericEntryBox<float>) .Value(this, &FPolicyParameterInfoFloatReference::OnGetValue, ProxyValue) .Font(IDetailLayoutBuilder::GetDetailFont()) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueCommitted(this, &FPolicyParameterInfoFloatReference::OnValueCommitted, ProxyValue) .LabelVAlign(VAlign_Fill) .LabelPadding(0) .AllowSpin(bRotationInDegrees) .MaxSliderValue(MaxValue) .MinSliderValue(MinValue) .Label() [ SNumericEntryBox<float>::BuildLabel(Label, LabelColor, LabelBackgroundColor) ]
```

<a id="sym-805268"></a>

## FPolicyParameterInfoIntReference::MakeIntInputWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 707 · function

```
TSharedRef<SWidget> FPolicyParameterInfoIntReference::MakeIntInputWidget(TSharedRef<TOptional<int32>> & ProxyValue,const FText & Label,const FLinearColor & LabelColor,const FLinearColor & LabelBackgroundColor,const int32 * InMinValue,const int32 * InMaxValue)
```

AST · строки 707–736

```
711 Объявляет — TOptional<int32> MinValue, MaxValue;
713 Если (InMinValue)
715   Записывает в MinValue значение *InMinValue
718 Если (InMaxValue)
720   Записывает в MaxValue значение *InMaxValue
722 Возвращает SNew(SNumericEntryBox<int32>) .Value(this, &FPolicyParameterInfoIntReference::OnGetValue, ProxyValue) .Font(IDetailLayoutBuilder::GetDetailFont()) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueCommitted(this, &FPolicyParameterInfoIntReference::OnValueCommitted, ProxyValue) .LabelVAlign(VAlign_Fill) .LabelPadding(0) .MaxSliderValue(MaxValue) .MinSliderValue(MinValue) .Label() [ SNumericEntryBox<float>::BuildLabel(Label, LabelColor, LabelBackgroundColor) ]
```

<a id="sym-805269"></a>

## FPolicyParameterInfoMatrix::FPolicyParameterInfoMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 743 · function

```
FPolicyParameterInfoMatrix::FPolicyParameterInfoMatrix(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

AST · строки 743–777

```
745 Инициализирует — : FPolicyParameterInfoFloatReference(InDisplayName, InKey, InBlueprint, InConfigurationViewports, &BaseMatrixString), CachedTranslationX(MakeShared<TOptional<float>>()), CachedTranslationY(MakeShared<TOptional<float>>()), CachedTranslationZ(MakeShared<TOptional<float>>()), CachedRotationYaw(MakeShared<TOptional<float>>()), CachedRotationPitch(MakeShared<TOptional<float>>()), CachedRotationRoll(MakeShared<TOptional<float>>()), CachedScaleX(MakeShared<TOptional<float>>()), CachedScaleY(MakeShared<TOptional<float>>()), CachedScaleZ(MakeShared<TOptional<float>>())
757 Объявляет — const FText TextValue = GetOrAddCustomParameterValueText();
758 Объявляет — const FMatrix Matrix = DisplayClusterTypesConverter::template FromString<FMatrix>(TextValue.ToString());
760 Объявляет — const FVector Translation = Matrix.GetOrigin();
761 Объявляет — const FRotator Rotation = Matrix.Rotator();
762 Объявляет — const FVector Scale = Matrix.GetScaleVector();
764 Записывает в *CachedTranslationX значение Translation.X
765 Записывает в *CachedTranslationY значение Translation.Y
766 Записывает в *CachedTranslationZ значение Translation.Z
768 Записывает в *CachedRotationYaw значение Rotation.Yaw
769 Записывает в *CachedRotationPitch значение Rotation.Pitch
770 Записывает в *CachedRotationRoll значение Rotation.Roll
772 Записывает в *CachedScaleX значение Scale.X
773 Записывает в *CachedScaleY значение Scale.Y
774 Записывает в *CachedScaleZ значение Scale.Z
```

<a id="sym-805270"></a>

## FPolicyParameterInfoMatrix::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 780 · function

```
void FPolicyParameterInfoMatrix::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 780–798

```
782 Объявляет — IDetailGroup& Group = InDetailWidgetRow.AddGroup(*GetParameterKey(), GetParameterDisplayName());
783 Вызывает Group.HeaderRow() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) .Visibility(this, &FPolicyParameterInfoMatrix::IsParameterVisible) ] .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfoMatrix::IsParameterVisible))
793 Вызывает CustomizeLocation(Group.AddWidgetRow())
794 Вызывает CustomizeRotation(Group.AddWidgetRow())
795 Вызывает CustomizeScale(Group.AddWidgetRow())
797 Вызывает Group.ToggleExpansion(true)
```

<a id="sym-805271"></a>

## FPolicyParameterInfoMatrix::CustomizeLocation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 800 · function

```
void FPolicyParameterInfoMatrix::CustomizeLocation(FDetailWidgetRow & InDetailWidgetRow)
```

AST · строки 800–831

```
802 Операция — InDetailWidgetRow .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfoMatrix::IsParameterVisible)) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("LocationLabel", "Location")) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedTranslationX, LOCTEXT("TranslationX", "X"), false, FLinearColor::White, SNumericEntryBox<float>::RedLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedTranslationY, LOCTEXT("TranslationY", "Y"), false, FLinearColor::White, SNumericEntryBox<float>::GreenLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedTranslationZ, LOCTEXT("TranslationZ", "Z"), false, FLinearColor::White, SNumericEntryBox<float>::BlueLabelBackgroundColor) ] ]
```

<a id="sym-805272"></a>

## FPolicyParameterInfoMatrix::CustomizeRotation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 833 · function

```
void FPolicyParameterInfoMatrix::CustomizeRotation(FDetailWidgetRow & InDetailWidgetRow)
```

AST · строки 833–864

```
835 Операция — InDetailWidgetRow .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfoMatrix::IsParameterVisible)) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("RotationLabel", "Rotation")) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedRotationRoll, LOCTEXT("RotationX", "X"), true, FLinearColor::White, SNumericEntryBox<float>::RedLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedRotationPitch, LOCTEXT("RotationY", "Y"), true, FLinearColor::White, SNumericEntryBox<float>::GreenLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedRotationYaw, LOCTEXT("RotationZ", "Z"), true, FLinearColor::White, SNumericEntryBox<float>::BlueLabelBackgroundColor) ] ]
```

<a id="sym-805273"></a>

## FPolicyParameterInfoMatrix::CustomizeScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 866 · function

```
void FPolicyParameterInfoMatrix::CustomizeScale(FDetailWidgetRow & InDetailWidgetRow)
```

AST · строки 866–897

```
868 Операция — InDetailWidgetRow .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfoMatrix::IsParameterVisible)) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ScaleLabel", "Scale")) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedScaleX, LOCTEXT("ScaleX", "X"), false, FLinearColor::White, SNumericEntryBox<float>::RedLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedScaleY, LOCTEXT("ScaleY", "Y"), false, FLinearColor::White, SNumericEntryBox<float>::GreenLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedScaleZ, LOCTEXT("ScaleZ", "Z"), false, FLinearColor::White, SNumericEntryBox<float>::BlueLabelBackgroundColor) ] ]
```

<a id="sym-805274"></a>

## FPolicyParameterInfoMatrix::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 899 · function

```
void FPolicyParameterInfoMatrix::FormatTextAndUpdateParameter()
```

AST · строки 899–922

```
901 Объявляет — const bool bAllValuesSet = CachedTranslationX->IsSet() && CachedTranslationY->IsSet() && CachedTranslationZ->IsSet() && CachedRotationPitch->IsSet() && CachedRotationYaw->IsSet() && CachedRotationRoll->IsSet() && CachedScaleX->IsSet() && CachedScaleY->IsSet() && CachedScaleZ->IsSet();
906 Если (!bAllValuesSet)
911   Завершает вызов без значения
914 Объявляет — const FVector Translation(*CachedTranslationX.Get(), *CachedTranslationY.Get(), *CachedTranslationZ.Get());
915 Объявляет — const FRotator Rotation(*CachedRotationPitch.Get(), *CachedRotationYaw.Get(), *CachedRotationRoll.Get());
916 Объявляет — const FVector Scale(*CachedScaleX.Get(), *CachedScaleY.Get(), *CachedScaleZ.Get());
918 Объявляет — const FMatrix Matrix = FScaleRotationTranslationMatrix(Scale, Rotation, Translation);
920 Объявляет — const FString MatrixString = DisplayClusterTypesConverter::template ToString(Matrix);
921 Вызывает UpdateCustomParameterValueText(MatrixString)
```

<a id="sym-805275"></a>

## FPolicyParameterInfo4x4Matrix::FPolicyParameterInfo4x4Matrix

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 926 · function

```
FPolicyParameterInfo4x4Matrix::FPolicyParameterInfo4x4Matrix(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const FString * DefaultMatrixString)
```

AST · строки 926–992

```
928 Инициализирует — : FPolicyParameterInfoFloatReference(InDisplayName, InKey, InBlueprint, InConfigurationViewports, DefaultMatrixString ? DefaultMatrixString : &BaseMatrixString) , A(MakeShared<TOptional<float>>()), B(MakeShared<TOptional<float>>()), C(MakeShared<TOptional<float>>()), D(MakeShared<TOptional<float>>()), E(MakeShared<TOptional<float>>()) , F(MakeShared<TOptional<float>>()), G(MakeShared<TOptional<float>>()), H(MakeShared<TOptional<float>>()), I(MakeShared<TOptional<float>>()), J(MakeShared<TOptional<float>>()) , K(MakeShared<TOptional<float>>()), L(MakeShared<TOptional<float>>()), M(MakeShared<TOptional<float>>()), N(MakeShared<TOptional<float>>()), O(MakeShared<TOptional<float>>()) , P(MakeShared<TOptional<float>>())
934 Если (!DoParametersMatchForAllViewports())
936   Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
938     Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = Viewport.Get();
939     Вызывает check(ConfigurationViewport != nullptr)
941     Объявляет — FString* ParameterValue = ConfigurationViewport->ProjectionPolicy.Parameters.Find(GetParameterKey());
942     Вызывает check(ParameterValue)
944     Объявляет — const FText TextValue = FText::FromString(*ParameterValue);
945     Объявляет — const FMatrix Matrix = DisplayClusterTypesConverter::template FromString<FMatrix>(TextValue.ToString());
947     Вызывает ResetOrSetCachedValue(A, Matrix.M[0][0])
948     Вызывает ResetOrSetCachedValue(B, Matrix.M[0][1])
949     Вызывает ResetOrSetCachedValue(C, Matrix.M[0][2])
950     Вызывает ResetOrSetCachedValue(D, Matrix.M[0][3])
952     Вызывает ResetOrSetCachedValue(E, Matrix.M[1][0])
953     Вызывает ResetOrSetCachedValue(F, Matrix.M[1][1])
954     Вызывает ResetOrSetCachedValue(G, Matrix.M[1][2])
955     Вызывает ResetOrSetCachedValue(H, Matrix.M[1][3])
957     Вызывает ResetOrSetCachedValue(I, Matrix.M[2][0])
958     Вызывает ResetOrSetCachedValue(J, Matrix.M[2][1])
959     Вызывает ResetOrSetCachedValue(K, Matrix.M[2][2])
960     Вызывает ResetOrSetCachedValue(L, Matrix.M[2][3])
962     Вызывает ResetOrSetCachedValue(M, Matrix.M[3][0])
963     Вызывает ResetOrSetCachedValue(N, Matrix.M[3][1])
964     Вызывает ResetOrSetCachedValue(O, Matrix.M[3][2])
965     Вызывает ResetOrSetCachedValue(P, Matrix.M[3][3])
968 Иначе
970   Объявляет — const FText TextValue = GetOrAddCustomParameterValueText();
971   Объявляет — const FMatrix Matrix = DisplayClusterTypesConverter::template FromString<FMatrix>(TextValue.ToString());
972   Записывает в *A значение Matrix.M[0][0]
973   Записывает в *B значение Matrix.M[0][1]
974   Записывает в *C значение Matrix.M[0][2]
975   Записывает в *D значение Matrix.M[0][3]
977   Записывает в *E значение Matrix.M[1][0]
978   Записывает в *F значение Matrix.M[1][1]
979   Записывает в *G значение Matrix.M[1][2]
980   Записывает в *H значение Matrix.M[1][3]
982   Записывает в *I значение Matrix.M[2][0]
983   Записывает в *J значение Matrix.M[2][1]
984   Записывает в *K значение Matrix.M[2][2]
985   Записывает в *L значение Matrix.M[2][3]
987   Записывает в *M значение Matrix.M[3][0]
988   Записывает в *N значение Matrix.M[3][1]
989   Записывает в *O значение Matrix.M[3][2]
990   Записывает в *P значение Matrix.M[3][3]
```

<a id="sym-805276"></a>

## FPolicyParameterInfo4x4Matrix::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 994 · function

```
void FPolicyParameterInfo4x4Matrix::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 994–1013

```
996 Объявляет — IDetailGroup& Group = InDetailWidgetRow.AddGroup(*GetParameterKey(), GetParameterDisplayName());
997 Вызывает Group.HeaderRow() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) .Visibility(this, &FPolicyParameterInfo4x4Matrix::IsParameterVisible) ] .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfo4x4Matrix::IsParameterVisible))
1007 Вызывает CustomizeRow(LOCTEXT("RowX", "X"), A, B, C, D, Group.AddWidgetRow())
1008 Вызывает CustomizeRow(LOCTEXT("RowY", "Y"), E, F, G, H, Group.AddWidgetRow())
1009 Вызывает CustomizeRow(LOCTEXT("RowZ", "Z"), I, J, K, L, Group.AddWidgetRow())
1010 Вызывает CustomizeRow(LOCTEXT("RowW", "W"), M, N, O, P, Group.AddWidgetRow())
1012 Вызывает Group.ToggleExpansion(true)
```

<a id="sym-805277"></a>

## FPolicyParameterInfo4x4Matrix::CustomizeRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1015 · function

```
void FPolicyParameterInfo4x4Matrix::CustomizeRow(const FText & InHeaderText,TSharedRef<TOptional<float>> & InX,TSharedRef<TOptional<float>> & InY,TSharedRef<TOptional<float>> & InZ,TSharedRef<TOptional<float>> & InW,FDetailWidgetRow & InDetailWidgetRow)
```

AST · строки 1015–1052

```
1018 Операция — InDetailWidgetRow .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfo4x4Matrix::IsParameterVisible)) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InHeaderText) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(InX, LOCTEXT("MatrixX", "X"), false, FLinearColor::White, SNumericEntryBox<float>::RedLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(InY, LOCTEXT("MatrixY", "Y"), false, FLinearColor::White, SNumericEntryBox<float>::GreenLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(InZ, LOCTEXT("MatrixZ", "Z"), false, FLinearColor::White, SNumericEntryBox<float>::BlueLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(InW, LOCTEXT("MatrixW", "W"), false, FLinearColor::White, OrangeLabelBackgroundColor) ] ]
```

<a id="sym-805278"></a>

## FPolicyParameterInfo4x4Matrix::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1054 · function

```
void FPolicyParameterInfo4x4Matrix::FormatTextAndUpdateParameter()
```

AST · строки 1054–1079

```
1056 Объявляет — const bool bAllValuesSet = A->IsSet() && B->IsSet() && C->IsSet() && D->IsSet() && E->IsSet() && F->IsSet() && G->IsSet() && H->IsSet() && I->IsSet() && J->IsSet() && K->IsSet() && L->IsSet() && M->IsSet() && N->IsSet() && O->IsSet() && P->IsSet();
1062 Если (!bAllValuesSet)
1067   Завершает вызов без значения
1070 Объявляет — const FPlane PlaneX(*A.Get(), *B.Get(), *C.Get(), *D.Get());
1071 Объявляет — const FPlane PlaneY(*E.Get(), *F.Get(), *G.Get(), *H.Get());
1072 Объявляет — const FPlane PlaneZ(*I.Get(), *J.Get(), *K.Get(), *L.Get());
1073 Объявляет — const FPlane PlaneW(*M.Get(), *N.Get(), *O.Get(), *P.Get());
1075 Объявляет — const FMatrix Matrix(PlaneX, PlaneY, PlaneZ, PlaneW);
1077 Объявляет — const FString MatrixString = DisplayClusterTypesConverter::template ToString(Matrix);
1078 Вызывает UpdateCustomParameterValueText(MatrixString)
```

<a id="sym-805279"></a>

## FPolicyParameterInfoRotator::FPolicyParameterInfoRotator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1083 · function

```
FPolicyParameterInfoRotator::FPolicyParameterInfoRotator(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

AST · строки 1083–1119

```
1085 Инициализирует — : FPolicyParameterInfoFloatReference(InDisplayName, InKey, InBlueprint, InConfigurationViewports, &BaseRotatorString), CachedRotationYaw(MakeShared<TOptional<float>>()), CachedRotationPitch(MakeShared<TOptional<float>>()), CachedRotationRoll(MakeShared<TOptional<float>>())
1092 Если (!DoParametersMatchForAllViewports())
1094   Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
1096     Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = Viewport.Get();
1097     Вызывает check(ConfigurationViewport != nullptr)
1099     Объявляет — FString* ParameterValue = ConfigurationViewport->ProjectionPolicy.Parameters.Find(GetParameterKey());
1100     Вызывает check(ParameterValue)
1102     Объявляет — const FText TextValue = FText::FromString(*ParameterValue);
1103     Объявляет — const FRotator Rotation = DisplayClusterTypesConverter::template FromString<FRotator>(TextValue.ToString());
1105     Вызывает ResetOrSetCachedValue(CachedRotationYaw, Rotation.Yaw)
1106     Вызывает ResetOrSetCachedValue(CachedRotationPitch, Rotation.Pitch)
1107     Вызывает ResetOrSetCachedValue(CachedRotationRoll, Rotation.Roll)
1110 Иначе
1112   Объявляет — const FText TextValue = GetOrAddCustomParameterValueText();
1113   Объявляет — const FRotator Rotation = DisplayClusterTypesConverter::template FromString<FRotator>(TextValue.ToString());
1115   Записывает в *CachedRotationYaw значение Rotation.Yaw
1116   Записывает в *CachedRotationPitch значение Rotation.Pitch
1117   Записывает в *CachedRotationRoll значение Rotation.Roll
```

<a id="sym-805280"></a>

## FPolicyParameterInfoRotator::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1121 · function

```
void FPolicyParameterInfoRotator::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 1121–1153

```
1123 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfoRotator::IsParameterVisible)) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedRotationRoll, LOCTEXT("RotationX", "X"), true, FLinearColor::White, SNumericEntryBox<float>::RedLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedRotationPitch, LOCTEXT("RotationY", "Y"), true, FLinearColor::White, SNumericEntryBox<float>::GreenLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedRotationYaw, LOCTEXT("RotationZ", "Z"), true, FLinearColor::White, SNumericEntryBox<float>::BlueLabelBackgroundColor) ] ]
```

<a id="sym-805281"></a>

## FPolicyParameterInfoRotator::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1155 · function

```
void FPolicyParameterInfoRotator::FormatTextAndUpdateParameter()
```

AST · строки 1155–1167

```
1157 Объявляет — const bool bAllValuesSet = CachedRotationPitch->IsSet() && CachedRotationYaw->IsSet() && CachedRotationRoll->IsSet();
1158 Если (!bAllValuesSet)
1160   Завершает вызов без значения
1163 Объявляет — const FRotator Rotation(*CachedRotationPitch.Get(), *CachedRotationYaw.Get(), *CachedRotationRoll.Get());
1165 Объявляет — const FString RotationString = DisplayClusterTypesConverter::template ToString(Rotation);
1166 Вызывает UpdateCustomParameterValueText(RotationString)
```

<a id="sym-805282"></a>

## FPolicyParameterInfoVector::FPolicyParameterInfoVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1172 · function

```
FPolicyParameterInfoVector::FPolicyParameterInfoVector(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

AST · строки 1172–1208

```
1174 Инициализирует — : FPolicyParameterInfoFloatReference(InDisplayName, InKey, InBlueprint, InConfigurationViewports, &BaseVectorString), CachedVectorX(MakeShared<TOptional<float>>()), CachedVectorY(MakeShared<TOptional<float>>()), CachedVectorZ(MakeShared<TOptional<float>>())
1181 Если (!DoParametersMatchForAllViewports())
1183   Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
1185     Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = Viewport.Get();
1186     Вызывает check(ConfigurationViewport != nullptr)
1188     Объявляет — FString* ParameterValue = ConfigurationViewport->ProjectionPolicy.Parameters.Find(GetParameterKey());
1189     Вызывает check(ParameterValue)
1191     Объявляет — const FText TextValue = FText::FromString(*ParameterValue);
1192     Объявляет — const FVector Location = DisplayClusterTypesConverter::template FromString<FVector>(TextValue.ToString());
1194     Вызывает ResetOrSetCachedValue(CachedVectorX, Location.X)
1195     Вызывает ResetOrSetCachedValue(CachedVectorY, Location.Y)
1196     Вызывает ResetOrSetCachedValue(CachedVectorZ, Location.Z)
1199 Иначе
1201   Объявляет — const FText TextValue = GetOrAddCustomParameterValueText();
1202   Объявляет — const FVector Location = DisplayClusterTypesConverter::template FromString<FVector>(TextValue.ToString());
1204   Записывает в *CachedVectorX значение Location.X
1205   Записывает в *CachedVectorY значение Location.Y
1206   Записывает в *CachedVectorZ значение Location.Z
```

<a id="sym-805283"></a>

## FPolicyParameterInfoVector::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1210 · function

```
void FPolicyParameterInfoVector::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 1210–1242

```
1212 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfoVector::IsParameterVisible)) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedVectorX, LOCTEXT("LocationX", "X"), true, FLinearColor::White, SNumericEntryBox<float>::RedLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedVectorY, LOCTEXT("LocationY", "Y"), true, FLinearColor::White, SNumericEntryBox<float>::GreenLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedVectorZ, LOCTEXT("LocationZ", "Z"), true, FLinearColor::White, SNumericEntryBox<float>::BlueLabelBackgroundColor) ] ]
```

<a id="sym-805284"></a>

## FPolicyParameterInfoVector::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1244 · function

```
void FPolicyParameterInfoVector::FormatTextAndUpdateParameter()
```

AST · строки 1244–1256

```
1246 Объявляет — const bool bAllValuesSet = CachedVectorX->IsSet() && CachedVectorY->IsSet() && CachedVectorZ->IsSet();
1247 Если (!bAllValuesSet)
1249   Завершает вызов без значения
1252 Объявляет — const FVector Location(*CachedVectorX.Get(), *CachedVectorY.Get(), *CachedVectorZ.Get());
1254 Объявляет — const FString LocationString = DisplayClusterTypesConverter::template ToString(Location);
1255 Вызывает UpdateCustomParameterValueText(LocationString)
```

<a id="sym-805285"></a>

## FPolicyParameterInfoFrustumAngle::FPolicyParameterInfoFrustumAngle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1260 · function

```
FPolicyParameterInfoFrustumAngle::FPolicyParameterInfoFrustumAngle(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

AST · строки 1260–1332

```
1261 Инициализирует — : FPolicyParameterInfoFloatReference(InDisplayName, InKey, InBlueprint, InConfigurationViewports, &BaseFrustumPlanesString), CachedAngleL(MakeShared<TOptional<float>>()), CachedAngleR(MakeShared<TOptional<float>>()), CachedAngleT(MakeShared<TOptional<float>>()), CachedAngleB(MakeShared<TOptional<float>>())
1268 Если (!DoParametersMatchForAllViewports())
1270   Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
1272     Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = Viewport.Get();
1273     Вызывает check(ConfigurationViewport != nullptr)
1275     Если (const FString* ParameterValue = ConfigurationViewport->ProjectionPolicy.Parameters.Find(GetParameterKey()))
1277       Объявляет — const FString TextValue = *ParameterValue;
1278       Объявляет — float Left;
1279       Если (DisplayClusterHelpers::str::ExtractValue(TextValue, FString(DisplayClusterProjectionStrings::cfg::manual::AngleL), Left))
1281         Вызывает ResetOrSetCachedValue(CachedAngleL, Left)
1284       Объявляет — float Right;
1285       Если (DisplayClusterHelpers::str::ExtractValue(TextValue, FString(DisplayClusterProjectionStrings::cfg::manual::AngleR), Right))
1287         Вызывает ResetOrSetCachedValue(CachedAngleR, Right)
1290       Объявляет — float Top;
1291       Если (DisplayClusterHelpers::str::ExtractValue(TextValue, FString(DisplayClusterProjectionStrings::cfg::manual::AngleT), Top))
1293         Вызывает ResetOrSetCachedValue(CachedAngleT, Top)
1296       Объявляет — float Bottom;
1297       Если (DisplayClusterHelpers::str::ExtractValue(TextValue, FString(DisplayClusterProjectionStrings::cfg::manual::AngleB), Bottom))
1299         Вызывает ResetOrSetCachedValue(CachedAngleB, Bottom)
1304 Иначе
1306   Объявляет — const FString TextValue = GetOrAddCustomParameterValueText().ToString();
1308   Объявляет — float Left;
1309   Если (DisplayClusterHelpers::str::ExtractValue(TextValue, FString(DisplayClusterProjectionStrings::cfg::manual::AngleL), Left))
1311     Записывает в *CachedAngleL значение Left
1314   Объявляет — float Right;
1315   Если (DisplayClusterHelpers::str::ExtractValue(TextValue, FString(DisplayClusterProjectionStrings::cfg::manual::AngleR), Right))
1317     Записывает в *CachedAngleR значение Right
1320   Объявляет — float Top;
1321   Если (DisplayClusterHelpers::str::ExtractValue(TextValue, FString(DisplayClusterProjectionStrings::cfg::manual::AngleT), Top))
1323     Записывает в *CachedAngleT значение Top
1326   Объявляет — float Bottom;
1327   Если (DisplayClusterHelpers::str::ExtractValue(TextValue, FString(DisplayClusterProjectionStrings::cfg::manual::AngleB), Bottom))
1329     Записывает в *CachedAngleB значение Bottom
```

<a id="sym-805286"></a>

## FPolicyParameterInfoFrustumAngle::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1334 · function

```
void FPolicyParameterInfoFrustumAngle::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 1334–1371

```
1336 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfoFrustumAngle::IsParameterVisible)) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedAngleL, LOCTEXT("AngleL", "L"), true, FLinearColor::White, SNumericEntryBox<float>::RedLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedAngleR, LOCTEXT("AngleR", "R"), true, FLinearColor::White, SNumericEntryBox<float>::GreenLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedAngleT, LOCTEXT("AngleT", "T"), true, FLinearColor::White, SNumericEntryBox<float>::BlueLabelBackgroundColor) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedAngleB, LOCTEXT("AngleB", "B"), true, FLinearColor::White, OrangeLabelBackgroundColor) ] ]
```

<a id="sym-805287"></a>

## FPolicyParameterInfoFrustumAngle::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1373 · function

```
void FPolicyParameterInfoFrustumAngle::FormatTextAndUpdateParameter()
```

AST · строки 1373–1389

```
1375 Объявляет — const bool bAllValuesSet = CachedAngleL->IsSet() && CachedAngleR->IsSet() && CachedAngleT->IsSet() && CachedAngleB->IsSet();
1376 Если (!bAllValuesSet)
1378   Завершает вызов без значения
1381 Объявляет — const FString AngleLStr = FString::SanitizeFloat(*CachedAngleL.Get());
1382 Объявляет — const FString AngleRStr = FString::SanitizeFloat(*CachedAngleR.Get());
1383 Объявляет — const FString AngleTStr = FString::SanitizeFloat(*CachedAngleT.Get());
1384 Объявляет — const FString AngleBStr = FString::SanitizeFloat(*CachedAngleB.Get());
1386 Объявляет — const FString AngleString = FString::Printf(TEXT("l=%s, r=%s, t=%s, b=%s"), *AngleLStr, *AngleRStr, *AngleTStr, *AngleBStr);
1388 Вызывает UpdateCustomParameterValueText(AngleString)
```

<a id="sym-805288"></a>

## FPolicyParameterInfoResolution::FPolicyParameterInfoResolution

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1396 · function

```
FPolicyParameterInfoResolution::FPolicyParameterInfoResolution(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

AST · строки 1396–1426

```
1398 Инициализирует — : FPolicyParameterInfoIntReference(InDisplayName, InKey, InBlueprint, InConfigurationViewports, &BaseResolutionString) , CachedX(MakeShared<TOptional<int32>>()) , CachedY(MakeShared<TOptional<int32>>())
1402 Если (!DoParametersMatchForAllViewports())
1404   Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
1406     Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = Viewport.Get();
1407     Вызывает check(ConfigurationViewport != nullptr)
1409     Если (const FString* ParameterValue = ConfigurationViewport->ProjectionPolicy.Parameters.Find(GetParameterKey()))
1411       Объявляет — const FIntPoint Resolution = DisplayClusterTypesConverter::template FromString<FIntPoint>(*ParameterValue);
1413       Вызывает ResetOrSetCachedValue(CachedX, FMath::Max(0, Resolution.X))
1414       Вызывает ResetOrSetCachedValue(CachedY, FMath::Max(0, Resolution.Y))
1418 Иначе
1420   Объявляет — const FString TextValue = GetOrAddCustomParameterValueText().ToString();
1421   Объявляет — const FIntPoint Resolution = DisplayClusterTypesConverter::template FromString<FIntPoint>(*TextValue);
1423   Записывает в *CachedX значение FMath::Max(0, Resolution.X)
1424   Записывает в *CachedY значение FMath::Max(0, Resolution.Y)
```

<a id="sym-805289"></a>

## FPolicyParameterInfoResolution::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1428 · function

```
void FPolicyParameterInfoResolution::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 1428–1459

```
1430 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfoResolution::IsParameterVisible)) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeIntInputWidget(CachedX, LOCTEXT("Width", "W"), FLinearColor::White, SNumericEntryBox<float>::RedLabelBackgroundColor, &GDisplayClusterConfiguratorMinResolution, &GDisplayClusterConfiguratorMaxResolution) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeIntInputWidget(CachedY, LOCTEXT("Height", "H"), FLinearColor::White, SNumericEntryBox<float>::GreenLabelBackgroundColor, &GDisplayClusterConfiguratorMinResolution, &GDisplayClusterConfiguratorMaxResolution) ] ]
```

<a id="sym-805290"></a>

## FPolicyParameterInfoResolution::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1461 · function

```
void FPolicyParameterInfoResolution::FormatTextAndUpdateParameter()
```

AST · строки 1461–1471

```
1463 Объявляет — const bool bAllValuesSet = CachedX->IsSet() && CachedY->IsSet();
1464 Если (!bAllValuesSet)
1466   Завершает вызов без значения
1469 Объявляет — const FIntPoint Resolution(*CachedX.Get(), *CachedY.Get());
1470 Вызывает UpdateCustomParameterValueText(Resolution.ToString())
```

<a id="sym-805291"></a>

## FPolicyParameterInfoNormalizedVector2D::FPolicyParameterInfoNormalizedVector2D

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1478 · function

```
FPolicyParameterInfoNormalizedVector2D::FPolicyParameterInfoNormalizedVector2D(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const FString * InDefaultValue)
```

AST · строки 1478–1508

```
1480 Инициализирует — : FPolicyParameterInfoFloatReference(InDisplayName, InKey, InBlueprint, InConfigurationViewports, InDefaultValue ? InDefaultValue : &BaseVectorValueStr) , CachedX(MakeShared<TOptional<float>>()) , CachedY(MakeShared<TOptional<float>>())
1484 Если (!DoParametersMatchForAllViewports())
1486   Перебор — for (const TWeakObjectPtr<UDisplayClusterConfigurationViewport>& Viewport : ConfigurationViewports)
1488     Объявляет — UDisplayClusterConfigurationViewport* ConfigurationViewport = Viewport.Get();
1489     Вызывает check(ConfigurationViewport != nullptr)
1491     Если (const FString* ParameterValue = ConfigurationViewport->ProjectionPolicy.Parameters.Find(GetParameterKey()))
1493       Объявляет — const FVector2D Pts = DisplayClusterTypesConverter::template FromString<FVector2D>(*ParameterValue);
1495       Вызывает ResetOrSetCachedValue(CachedX, FMath::Max(0.f, FMath::Min(1.f, Pts.X)))
1496       Вызывает ResetOrSetCachedValue(CachedY, FMath::Max(0.f, FMath::Min(1.f, Pts.Y)))
1500 Иначе
1502   Объявляет — const FString TextValue = GetOrAddCustomParameterValueText().ToString();
1503   Объявляет — const FVector2D Pts = DisplayClusterTypesConverter::template FromString<FVector2D>(*TextValue);
1505   Записывает в *CachedX значение FMath::Max(0.f, FMath::Min(1.f, Pts.X))
1506   Записывает в *CachedY значение FMath::Max(0.f, FMath::Min(1.f, Pts.Y))
```

<a id="sym-805292"></a>

## FPolicyParameterInfoNormalizedVector2D::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1510 · function

```
void FPolicyParameterInfoNormalizedVector2D::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 1510–1540

```
1512 Объявляет — const float MinVectorComponentValue = 0.f;
1513 Объявляет — const float MaxVectorComponentValue = 1.0f;
1515 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .Visibility(MakeAttributeRaw(this, &FPolicyParameterInfoNormalizedVector2D::IsParameterVisible)) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedX, LOCTEXT("NormV2D_X", "X"), false, FLinearColor::White, SNumericEntryBox<float>::RedLabelBackgroundColor, &MinVectorComponentValue, &MaxVectorComponentValue) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 3.0f, 2.0f)) [ MakeFloatInputWidget(CachedY, LOCTEXT("NormV2D_Y", "Y"), false, FLinearColor::White, SNumericEntryBox<float>::GreenLabelBackgroundColor, &MinVectorComponentValue, &MaxVectorComponentValue) ] ]
```

<a id="sym-805293"></a>

## FPolicyParameterInfoNormalizedVector2D::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.cpp, строка 1542 · function

```
void FPolicyParameterInfoNormalizedVector2D::FormatTextAndUpdateParameter()
```

AST · строки 1542–1552

```
1544 Объявляет — const bool bAllValuesSet = CachedX->IsSet() && CachedY->IsSet();
1545 Если (!bAllValuesSet)
1547   Завершает вызов без значения
1550 Объявляет — const FVector2D Pts(*CachedX.Get(), *CachedY.Get());
1551 Вызывает UpdateCustomParameterValueText(DisplayClusterTypesConverter::ToString(Pts))
```

<a id="sym-805294"></a>

## FPolicyParameterInfo::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 31 · prototype

```
FPolicyParameterInfo::DECLARE_DELEGATE_RetVal_OneParam(EVisibility,FParameterVisible,FText)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (EVisibility,FParameterVisible,FText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-805295"></a>

## FPolicyParameterInfo::FPolicyParameterInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 34 · prototype

```
FPolicyParameterInfo::FPolicyParameterInfo(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const FString * InInitialValue=nullptr)
```

[Разбор связанной реализации](symbols-0806.md#sym-805234)

<a id="sym-805296"></a>

## FPolicyParameterInfo::~FPolicyParameterInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 41 · function

```
FPolicyParameterInfo::~FPolicyParameterInfo()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-805297"></a>

## FPolicyParameterInfo::GetParameterDisplayName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 44 · function

```
FText FPolicyParameterInfo::GetParameterDisplayName() const
```

Возвращает результат FText::FromString с аргументами ParamDisplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FText::FromString(ParamDisplayName)
```

<a id="sym-805298"></a>

## FPolicyParameterInfo::GetParameterTooltip

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 47 · function

```
FText FPolicyParameterInfo::GetParameterTooltip() const
```

AST · строки 47–47

```
47 Возвращает ParamTooltip
```

<a id="sym-805299"></a>

## FPolicyParameterInfo::SetParameterTooltip

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 50 · function

```
void FPolicyParameterInfo::SetParameterTooltip(const FText & NewTooltip)
```

Выполняет присваивание ParamTooltip из NewTooltip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в ParamTooltip значение NewTooltip
```

<a id="sym-805300"></a>

## FPolicyParameterInfo::GetParameterKey

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 53 · function

```
const FString & FPolicyParameterInfo::GetParameterKey() const
```

Границы Ctags · строки 53–53

```
53 Возвращает ParamKey
```

<a id="sym-805301"></a>

## FPolicyParameterInfo::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 56 · prototype

```
void FPolicyParameterInfo::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-805302"></a>

## FPolicyParameterInfo::SetParameterVisibilityDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 59 · prototype

```
void FPolicyParameterInfo::SetParameterVisibilityDelegate(FParameterVisible InDelegate)
```

[Разбор связанной реализации](symbols-0806.md#sym-805235)

Комментарий исходника

```
This delegate will be used to determine visibility.
```

<a id="sym-805303"></a>

## FPolicyParameterInfo::GetOrAddCustomParameterValueText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 62 · prototype

```
FText FPolicyParameterInfo::GetOrAddCustomParameterValueText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805236)

Комментарий исходника

```
Retrieve (or add) the parameter information from the viewport data object.
```

<a id="sym-805304"></a>

## FPolicyParameterInfo::IsParameterAlreadyAdded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 66 · prototype

```
bool FPolicyParameterInfo::IsParameterAlreadyAdded() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805237)

Комментарий исходника

```
Checks the data model if the parameter exists.
```

<a id="sym-805305"></a>

## FPolicyParameterInfo::DoParametersMatchForAllViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 69 · prototype

```
bool FPolicyParameterInfo::DoParametersMatchForAllViewports() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805238)

Комментарий исходника

```
Compares all selected viewport values.
```

<a id="sym-805306"></a>

## FPolicyParameterInfo::UpdateCustomParameterValueText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 72 · prototype

```
void FPolicyParameterInfo::UpdateCustomParameterValueText(const FString & NewValue,bool bNotify=true) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805239)

Комментарий исходника

```
Update the parameter value in the viewport data object.
```

<a id="sym-805307"></a>

## FPolicyParameterInfo::IsParameterVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 75 · prototype

```
EVisibility FPolicyParameterInfo::IsParameterVisible() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805240)

Комментарий исходника

```
Visibility of this parameter. Uses OnParameterVisibilityCheck to check.
```

<a id="sym-805308"></a>

## FPolicyParameterInfoCombo::FPolicyParameterInfoCombo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 113 · prototype

```
FPolicyParameterInfoCombo::FPolicyParameterInfoCombo(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const TArray<FString> & InValues,const FString * InInitialItem=nullptr,bool bSort=true)
```

[Разбор связанной реализации](symbols-0806.md#sym-805241)

<a id="sym-805309"></a>

## FPolicyParameterInfoCombo::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 123 · prototype

```
void FPolicyParameterInfoCombo::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805243)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805310"></a>

## FPolicyParameterInfoCombo::GetCustomParameterValueComboBox

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 127 · function

```
TSharedPtr<SDisplayClusterConfigurationSearchableComboBox> & FPolicyParameterInfoCombo::GetCustomParameterValueComboBox()
```

Границы Ctags · строки 127–127

```
127 Возвращает CustomParameterValueComboBox
```

<a id="sym-805311"></a>

## FPolicyParameterInfoCombo::GetCustomParameterOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 130 · function

```
TArray<TSharedPtr<FString>> & FPolicyParameterInfoCombo::GetCustomParameterOptions()
```

Границы Ctags · строки 130–130

```
130 Возвращает CustomParameterOptions
```

<a id="sym-805312"></a>

## FPolicyParameterInfoCombo::SetOnSelectedDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 132 · prototype

```
void FPolicyParameterInfoCombo::SetOnSelectedDelegate(FOnItemSelected InDelegate)
```

[Разбор связанной реализации](symbols-0806.md#sym-805244)

<a id="sym-805313"></a>

## FPolicyParameterInfoCombo::MakeCustomParameterValueComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 136 · prototype

```
TSharedRef<SWidget> FPolicyParameterInfoCombo::MakeCustomParameterValueComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0806.md#sym-805245)

Комментарий исходника

```
Widget used for each option.
```

<a id="sym-805314"></a>

## FPolicyParameterInfoCombo::OnCustomParameterValueSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 139 · prototype

```
void FPolicyParameterInfoCombo::OnCustomParameterValueSelected(TSharedPtr<FString> InValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0806.md#sym-805246)

Комментарий исходника

```
When a custom parameter value option has been selected.
```

<a id="sym-805315"></a>

## FPolicyParameterInfoComponentCombo::FPolicyParameterInfoComponentCombo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 157 · prototype

```
FPolicyParameterInfoComponentCombo::FPolicyParameterInfoComponentCombo(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const TArray<TSubclassOf<UActorComponent>> & InComponentClasses)
```

[Разбор связанной реализации](symbols-0806.md#sym-805247)

<a id="sym-805316"></a>

## FPolicyParameterInfoComponentCombo::CreateParameterValues

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 165 · prototype

```
void FPolicyParameterInfoComponentCombo::CreateParameterValues(ADisplayClusterRootActor * RootActor)
```

[Разбор связанной реализации](symbols-0806.md#sym-805248)

Комментарий исходника

```
Populate CustomParameterOptions based on this parameter.
```

<a id="sym-805317"></a>

## FPolicyParameterInfoComponentCombo::GetComponentTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 168 · function

```
const TArray<TSubclassOf<UActorComponent>> & FPolicyParameterInfoComponentCombo::GetComponentTypes() const
```

Границы Ctags · строки 168–168

```
168 Возвращает ComponentTypes
```

<a id="sym-805318"></a>

## FPolicyParameterInfoViewportCombo::FPolicyParameterInfoViewportCombo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 181 · prototype

```
FPolicyParameterInfoViewportCombo::FPolicyParameterInfoViewportCombo(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

[Разбор связанной реализации](symbols-0806.md#sym-805249)

<a id="sym-805319"></a>

## FPolicyParameterInfoViewportCombo::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 188 · prototype

```
void FPolicyParameterInfoViewportCombo::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805252)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805320"></a>

## FPolicyParameterInfoViewportCombo::CreateParameterValues

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 192 · prototype

```
void FPolicyParameterInfoViewportCombo::CreateParameterValues()
```

[Разбор связанной реализации](symbols-0806.md#sym-805250)

Комментарий исходника

```
Populate CustomParameterOptions with all viewports except the currently edited ones.
```

<a id="sym-805321"></a>

## FPolicyParameterInfoViewportCombo::AreAllViewportsInSameClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 196 · prototype

```
bool FPolicyParameterInfoViewportCombo::AreAllViewportsInSameClusterNode() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805256)

Комментарий исходника

```
Check if all edited viewports belong to the same cluster node.
```

<a id="sym-805322"></a>

## FPolicyParameterInfoNumber::FPolicyParameterInfoNumber

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 206 · function

```
FPolicyParameterInfoNumber::FPolicyParameterInfoNumber(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,T InDefaultValue=0,TOptional<T> InMinValue=TOptional<T> (),TOptional<T> InMaxValue=TOptional<T> ())
```

AST · строки 206–233

```
211 Инициализирует — : FPolicyParameterInfo(InDisplayName, InKey, InBlueprint, InConfigurationViewports)
213 Записывает в MinValue значение InMinValue
214 Записывает в MaxValue значение InMaxValue
216 Если (!DoParametersMatchForAllViewports())
218   Записывает в bIsMultipleValues значение true
221 Если (IsParameterAlreadyAdded())
223   Объявляет — const FText TextValue = GetOrAddCustomParameterValueText();
224   Записывает в NumberValue значение static_cast<T>(FCString::Atof(*TextValue.ToString()))
226 Иначе
228   Записывает в NumberValue значение InDefaultValue
229   Вызывает GetOrAddCustomParameterValueText()
230   Вызывает UpdateCustomParameterValueText(FString::SanitizeFloat(static_cast<float>(NumberValue)), /*bNotify*/ false)
```

<a id="sym-805323"></a>

## FPolicyParameterInfoNumber::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 236 · function

```
void FPolicyParameterInfoNumber::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

AST · строки 236–264

```
238 Операция — InDetailWidgetRow.AddCustomRow(GetParameterDisplayName()) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(GetParameterDisplayName()) .ToolTipText(this, &FPolicyParameterInfo::GetParameterTooltip) ] .ValueContent() [ SNew(SNumericEntryBox<T>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FPolicyParameterInfoNumber::OnGetValue) .AllowSpin(true) .MinValue(MinValue) .MaxValue(MaxValue) .MinSliderValue(MinValue) .MaxSliderValue(MaxValue) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueChanged_Lambda([this](T InValue) { NumberValue = InValue; bIsMultipleValues = false; UpdateCustomParameterValueText(FString::SanitizeFloat(static_cast<float>(NumberValue))); }) ]
```

<a id="sym-805324"></a>

## FPolicyParameterInfoNumber::CreateCustomRowWidget::__anon533c49a40102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 258 · function

```
FPolicyParameterInfoNumber::CreateCustomRowWidget::__anon533c49a40102(T InValue)
```

Лямбда AST · строки 258–262

```
257 Захват лямбды — [this]
259 Записывает в NumberValue значение InValue
260 Записывает в bIsMultipleValues значение false
261 Вызывает UpdateCustomParameterValueText(FString::SanitizeFloat(static_cast<float>(NumberValue)))
```

<a id="sym-805325"></a>

## FPolicyParameterInfoNumber::OnGetValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 267 · function

```
TOptional<T> FPolicyParameterInfoNumber::OnGetValue() const
```

AST · строки 267–275

```
269 Объявляет — TOptional<T> Result(NumberValue);
270 Если (bIsMultipleValues)
272   Вызывает Result.Reset()
274 Возвращает Result
```

<a id="sym-805326"></a>

## FPolicyParameterInfoText::FPolicyParameterInfoText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 290 · prototype

```
FPolicyParameterInfoText::FPolicyParameterInfoText(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

[Разбор связанной реализации](symbols-0806.md#sym-805257)

<a id="sym-805327"></a>

## FPolicyParameterInfoText::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 297 · prototype

```
void FPolicyParameterInfoText::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805258)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805328"></a>

## FPolicyParameterInfoBool::FPolicyParameterInfoBool

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 307 · prototype

```
FPolicyParameterInfoBool::FPolicyParameterInfoBool(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,bool bInvertValue=false)
```

[Разбор связанной реализации](symbols-0806.md#sym-805260)

<a id="sym-805329"></a>

## FPolicyParameterInfoBool::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 316 · prototype

```
void FPolicyParameterInfoBool::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805261)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805330"></a>

## FPolicyParameterInfoBool::IsChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 320 · prototype

```
ECheckBoxState FPolicyParameterInfoBool::IsChecked() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805263)

<a id="sym-805331"></a>

## FPolicyParameterInfoFile::FPolicyParameterInfoFile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 331 · function

```
FPolicyParameterInfoFile::FPolicyParameterInfoFile(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const TArray<FString> & InFileExtensions)
```

AST · строки 331–339

```
336 Инициализирует — : FPolicyParameterInfo(InDisplayName, InKey, InBlueprint, InConfigurationViewports)
338 Записывает в FileExtensions значение InFileExtensions
```

<a id="sym-805332"></a>

## FPolicyParameterInfoFile::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 342 · prototype

```
void FPolicyParameterInfoFile::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805264)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805333"></a>

## FPolicyParameterInfoFile::OpenSelectFileDialogue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 347 · prototype

```
void FPolicyParameterInfoFile::OpenSelectFileDialogue()
```

[Разбор связанной реализации](symbols-0806.md#sym-805265)

Комментарий исходника

```
Prompts user to select a file.
```

<a id="sym-805334"></a>

## FPolicyParameterInfoFile::OnChangePathClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 348 · prototype

```
FReply FPolicyParameterInfoFile::OnChangePathClicked()
```

[Разбор связанной реализации](symbols-0806.md#sym-805266)

<a id="sym-805335"></a>

## FPolicyParameterInfoFloatReference::FPolicyParameterInfoFloatReference

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 360 · function

```
FPolicyParameterInfoFloatReference::FPolicyParameterInfoFloatReference(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const FString * InInitialValue=nullptr)
```

AST · строки 360–368

```
365 Инициализирует — : FPolicyParameterInfo(InDisplayName, InKey, InBlueprint, InConfigurationViewports, InInitialValue)
367 Пустое тело функции.
```

<a id="sym-805336"></a>

## FPolicyParameterInfoFloatReference::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 372 · prototype

```
void FPolicyParameterInfoFloatReference::FormatTextAndUpdateParameter()
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-805337"></a>

## FPolicyParameterInfoFloatReference::MakeFloatInputWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 375 · prototype

```
TSharedRef<SWidget> FPolicyParameterInfoFloatReference::MakeFloatInputWidget(TSharedRef<TOptional<float>> & ProxyValue,const FText & Label,const bool bRotationInDegrees,const FLinearColor & LabelColor,const FLinearColor & LabelBackgroundColor,const float * InMinValue=nullptr,const float * InMaxValue=nullptr)
```

[Разбор связанной реализации](symbols-0806.md#sym-805267)

Комментарий исходника

```
Creates SNumericEntryBox<float> widget instance.
```

<a id="sym-805338"></a>

## FPolicyParameterInfoFloatReference::OnGetValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 381 · function

```
TOptional<float> FPolicyParameterInfoFloatReference::OnGetValue(TSharedRef<TOptional<float>> Value) const
```

Возвращает результат Value.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает Value.Get()
```

<a id="sym-805339"></a>

## FPolicyParameterInfoFloatReference::OnValueCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 387 · function

```
void FPolicyParameterInfoFloatReference::OnValueCommitted(float NewValue,ETextCommit::Type CommitType,TSharedRef<TOptional<float>> Value)
```

AST · строки 387–391

```
389 Записывает в *Value значение NewValue
390 Вызывает FormatTextAndUpdateParameter()
```

<a id="sym-805340"></a>

## FPolicyParameterInfoFloatReference::ResetOrSetCachedValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 397 · function

```
void FPolicyParameterInfoFloatReference::ResetOrSetCachedValue(TSharedRef<TOptional<float>> & InCachedValue,float InCompareValue)
```

AST · строки 397–407

```
399 Если (InCachedValue->IsSet() && InCachedValue.Get() != InCompareValue)
401   Вызывает InCachedValue->Reset()
403 Иначе
405   Записывает в *InCachedValue значение InCompareValue
```

<a id="sym-805341"></a>

## FPolicyParameterInfoIntReference::FPolicyParameterInfoIntReference

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 416 · function

```
FPolicyParameterInfoIntReference::FPolicyParameterInfoIntReference(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const FString * InInitialValue=nullptr)
```

AST · строки 416–424

```
421 Инициализирует — : FPolicyParameterInfo(InDisplayName, InKey, InBlueprint, InConfigurationViewports, InInitialValue)
423 Пустое тело функции.
```

<a id="sym-805342"></a>

## FPolicyParameterInfoIntReference::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 428 · prototype

```
void FPolicyParameterInfoIntReference::FormatTextAndUpdateParameter()
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-805343"></a>

## FPolicyParameterInfoIntReference::MakeIntInputWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 431 · prototype

```
TSharedRef<SWidget> FPolicyParameterInfoIntReference::MakeIntInputWidget(TSharedRef<TOptional<int32>> & ProxyValue,const FText & Label,const FLinearColor & LabelColor,const FLinearColor & LabelBackgroundColor,const int32 * InMinValue=nullptr,const int32 * InMaxValue=nullptr)
```

[Разбор связанной реализации](symbols-0806.md#sym-805268)

Комментарий исходника

```
Creates SNumericEntryBox<int32> widget instance.
```

<a id="sym-805344"></a>

## FPolicyParameterInfoIntReference::OnGetValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 436 · function

```
TOptional<int32> FPolicyParameterInfoIntReference::OnGetValue(TSharedRef<TOptional<int32>> Value) const
```

Возвращает результат Value.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает Value.Get()
```

<a id="sym-805345"></a>

## FPolicyParameterInfoIntReference::OnValueCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 442 · function

```
void FPolicyParameterInfoIntReference::OnValueCommitted(int32 NewValue,ETextCommit::Type CommitType,TSharedRef<TOptional<int32>> Value)
```

AST · строки 442–446

```
444 Записывает в *Value значение NewValue
445 Вызывает FormatTextAndUpdateParameter()
```

<a id="sym-805346"></a>

## FPolicyParameterInfoIntReference::ResetOrSetCachedValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 452 · function

```
void FPolicyParameterInfoIntReference::ResetOrSetCachedValue(TSharedRef<TOptional<int32>> & InCachedValue,int32 InCompareValue)
```

AST · строки 452–462

```
454 Если (InCachedValue->IsSet() && InCachedValue.Get() != InCompareValue)
456   Вызывает InCachedValue->Reset()
458 Иначе
460   Записывает в *InCachedValue значение InCompareValue
```

<a id="sym-805347"></a>

## FPolicyParameterInfoMatrix::FPolicyParameterInfoMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 471 · prototype

```
FPolicyParameterInfoMatrix::FPolicyParameterInfoMatrix(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

[Разбор связанной реализации](symbols-0806.md#sym-805269)

<a id="sym-805348"></a>

## FPolicyParameterInfoMatrix::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 478 · prototype

```
void FPolicyParameterInfoMatrix::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805270)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805349"></a>

## FPolicyParameterInfoMatrix::CustomizeLocation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 482 · prototype

```
void FPolicyParameterInfoMatrix::CustomizeLocation(FDetailWidgetRow & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805271)

<a id="sym-805350"></a>

## FPolicyParameterInfoMatrix::CustomizeRotation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 483 · prototype

```
void FPolicyParameterInfoMatrix::CustomizeRotation(FDetailWidgetRow & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805272)

<a id="sym-805351"></a>

## FPolicyParameterInfoMatrix::CustomizeScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 484 · prototype

```
void FPolicyParameterInfoMatrix::CustomizeScale(FDetailWidgetRow & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805273)

<a id="sym-805352"></a>

## FPolicyParameterInfoMatrix::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 485 · prototype

```
void FPolicyParameterInfoMatrix::FormatTextAndUpdateParameter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805274)

<a id="sym-805353"></a>

## FPolicyParameterInfo4x4Matrix::FPolicyParameterInfo4x4Matrix

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 509 · prototype

```
FPolicyParameterInfo4x4Matrix::FPolicyParameterInfo4x4Matrix(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const FString * DefaultMatrixString=nullptr)
```

[Разбор связанной реализации](symbols-0806.md#sym-805275)

<a id="sym-805354"></a>

## FPolicyParameterInfo4x4Matrix::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 517 · prototype

```
void FPolicyParameterInfo4x4Matrix::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805276)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805355"></a>

## FPolicyParameterInfo4x4Matrix::CustomizeRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 521 · prototype

```
void FPolicyParameterInfo4x4Matrix::CustomizeRow(const FText & InHeaderText,TSharedRef<TOptional<float>> & InX,TSharedRef<TOptional<float>> & InY,TSharedRef<TOptional<float>> & InZ,TSharedRef<TOptional<float>> & InW,FDetailWidgetRow & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805277)

<a id="sym-805356"></a>

## FPolicyParameterInfo4x4Matrix::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 523 · prototype

```
void FPolicyParameterInfo4x4Matrix::FormatTextAndUpdateParameter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805278)

<a id="sym-805357"></a>

## FPolicyParameterInfoRotator::FPolicyParameterInfoRotator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 555 · prototype

```
FPolicyParameterInfoRotator::FPolicyParameterInfoRotator(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

[Разбор связанной реализации](symbols-0806.md#sym-805279)

<a id="sym-805358"></a>

## FPolicyParameterInfoRotator::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 562 · prototype

```
void FPolicyParameterInfoRotator::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805280)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805359"></a>

## FPolicyParameterInfoRotator::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 566 · prototype

```
void FPolicyParameterInfoRotator::FormatTextAndUpdateParameter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805281)

<a id="sym-805360"></a>

## FPolicyParameterInfoVector::FPolicyParameterInfoVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 582 · prototype

```
FPolicyParameterInfoVector::FPolicyParameterInfoVector(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

[Разбор связанной реализации](symbols-0806.md#sym-805282)

<a id="sym-805361"></a>

## FPolicyParameterInfoVector::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 589 · prototype

```
void FPolicyParameterInfoVector::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805283)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805362"></a>

## FPolicyParameterInfoVector::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 593 · prototype

```
void FPolicyParameterInfoVector::FormatTextAndUpdateParameter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805284)

<a id="sym-805363"></a>

## FPolicyParameterInfoFrustumAngle::FPolicyParameterInfoFrustumAngle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 609 · prototype

```
FPolicyParameterInfoFrustumAngle::FPolicyParameterInfoFrustumAngle(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

[Разбор связанной реализации](symbols-0806.md#sym-805285)

<a id="sym-805364"></a>

## FPolicyParameterInfoFrustumAngle::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 616 · prototype

```
void FPolicyParameterInfoFrustumAngle::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805286)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805365"></a>

## FPolicyParameterInfoFrustumAngle::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 620 · prototype

```
void FPolicyParameterInfoFrustumAngle::FormatTextAndUpdateParameter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805287)

<a id="sym-805366"></a>

## FPolicyParameterInfoResolution::FPolicyParameterInfoResolution

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 637 · prototype

```
FPolicyParameterInfoResolution::FPolicyParameterInfoResolution(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports)
```

[Разбор связанной реализации](symbols-0806.md#sym-805288)

<a id="sym-805367"></a>

## FPolicyParameterInfoResolution::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 644 · prototype

```
void FPolicyParameterInfoResolution::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805289)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805368"></a>

## FPolicyParameterInfoResolution::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 648 · prototype

```
void FPolicyParameterInfoResolution::FormatTextAndUpdateParameter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805290)

<a id="sym-805369"></a>

## FPolicyParameterInfoNormalizedVector2D::FPolicyParameterInfoNormalizedVector2D

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 663 · prototype

```
FPolicyParameterInfoNormalizedVector2D::FPolicyParameterInfoNormalizedVector2D(const FString & InDisplayName,const FString & InKey,UDisplayClusterBlueprint * InBlueprint,const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & InConfigurationViewports,const FString * InDefaultValue=nullptr)
```

[Разбор связанной реализации](symbols-0806.md#sym-805291)

<a id="sym-805370"></a>

## FPolicyParameterInfoNormalizedVector2D::CreateCustomRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 672 · prototype

```
void FPolicyParameterInfoNormalizedVector2D::CreateCustomRowWidget(IDetailChildrenBuilder & InDetailWidgetRow)
```

[Разбор связанной реализации](symbols-0806.md#sym-805292)

Комментарий исходника

```
FPolicyParameterInfo
```

<a id="sym-805371"></a>

## FPolicyParameterInfoNormalizedVector2D::FormatTextAndUpdateParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolicyParameterCustomization.h, строка 676 · prototype

```
void FPolicyParameterInfoNormalizedVector2D::FormatTextAndUpdateParameter()
```

[Разбор связанной реализации](symbols-0806.md#sym-805293)

<a id="sym-805372"></a>

## FDisplayClusterConfiguratorPolymorphicEntityCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolymorphicEntityCustomization.cpp, строка 10 · function

```
void FDisplayClusterConfiguratorPolymorphicEntityCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 10–19

```
12 Вызывает FDisplayClusterConfiguratorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
14 Записывает в TypeHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationPolymorphicEntity, Type)
15 Записывает в ParametersHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationPolymorphicEntity, Parameters)
16 Записывает в IsCustomHandle значение GET_CHILD_HANDLE(FDisplayClusterConfigurationPolymorphicEntity, bIsCustom)
18 Вызывает IsCustomHandle->MarkHiddenByCustomization()
```

<a id="sym-805373"></a>

## FDisplayClusterConfiguratorPolymorphicEntityCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Policies/DisplayClusterConfiguratorPolymorphicEntityCustomization.h, строка 13 · prototype

```
void FDisplayClusterConfiguratorPolymorphicEntityCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0806.md#sym-805372)

Комментарий исходника

```
~ FDisplayClusterConfiguratorBaseTypeCustomization overrides begin
```

<a id="sym-805374"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::ShouldShowOnlyEnabledUpscalingMethods

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 38 · function

```
bool UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::ShouldShowOnlyEnabledUpscalingMethods()
```

AST · строки 38–47

```
40 Объявляет — static IConsoleVariable* const ICVar = IConsoleManager::Get().FindConsoleVariable(TEXT("nDisplay.render.upscaling.HideDisabledMethods"));
41 Если (ICVar && ICVar->GetInt() == 0)
43   Возвращает false
46 Возвращает true
```

<a id="sym-805375"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::IsUpscalingMethodEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 50 · function

```
bool UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::IsUpscalingMethodEnabled(const EDisplayClusterConfigurationUpscalingMethod InMethod)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-805376"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::ForeachDefaultUpscalerMethod

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 56 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::ForeachDefaultUpscalerMethod(TFunction<void (const UEnum &,const int32,const EDisplayClusterConfigurationUpscalingMethod)> IteratorFunc)
```

AST · строки 56–74

```
59 Если (const UEnum* EnumSource = StaticEnum<EDisplayClusterConfigurationUpscalingMethod>())
61   Цикл — for (int32 EnumIndex = 0; EnumIndex < EnumSource->NumEnums() - 1; ++EnumIndex)
63     Объявляет — const bool bIsHidden = EnumSource->HasMetaData(TEXT("Hidden"), EnumIndex);
64     Если (!bIsHidden)
66       Объявляет — const EDisplayClusterConfigurationUpscalingMethod UpscalingMethod = static_cast<EDisplayClusterConfigurationUpscalingMethod>(EnumIndex);
67       Если (!ShouldShowOnlyEnabledUpscalingMethods() || IsUpscalingMethodEnabled(UpscalingMethod))
69         Вызывает IteratorFunc(*EnumSource, EnumIndex, UpscalingMethod)
```

<a id="sym-805377"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::ForeachUpscaler

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 77 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::ForeachUpscaler(TFunction<void (IUpscalerModularFeature &)> IteratorFunc)
```

AST с фрагментами · строки 77–97

```
79 Объявляет — static IModularFeatures& ModularFeatures = IModularFeatures::Get();
81 Вызывает ModularFeatures.LockModularFeatureList()
82 Операция — ON_SCOPE_EXIT { ModularFeatures.UnlockModularFeatureList(); }
87 Объявляет — const TArray<IUpscalerModularFeature*> Extenders = ModularFeatures.GetModularFeatureImplementations<IUpscalerModularFeature>(IUpscalerModularFeature::ModularFeatureName);
88 Перебор — for (IUpscalerModularFeature* Extender : Extenders)
91   Если (Extender && (!ShouldShowOnlyEnabledUpscalingMethods() || Extender->IsFeatureEnabled()))
94     Вызывает IteratorFunc(*Extender)
```

<a id="sym-805378"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::GetMethodSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 100 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::GetMethodSettings(const FName & InMethodName,FInstancedPropertyBag & InOutEditableData)
```

AST · строки 100–115

```
102 Если (InMethodName.IsNone())
104   Завершает вызов без значения
108 Вызывает ForeachUpscaler([&](IUpscalerModularFeature& Upscaler) { if (Upscaler.GetName() == InMethodName) { Upscaler.GetSettings(InOutEditableData); } })
```

<a id="sym-805379"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::GetMethodSettings::__anon623bc0fd0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 109 · function

```
UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::GetMethodSettings::__anon623bc0fd0102(IUpscalerModularFeature& Upscaler)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [&]
110 Если (Upscaler.GetName() == InMethodName)
112   Вызывает Upscaler.GetSettings(InOutEditableData)
```

<a id="sym-805380"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::FPropertyBagCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 120 · function

```
UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::FPropertyBagCustomization(const TArray<TWeakObjectPtr<UObject>> & InOwningObjects,TSharedPtr<IPropertyHandle> InParentStructProperty,TSharedPtr<IPropertyHandle> InPropertyBagHandle,const TSharedPtr<IPropertyUtilities> & InPropUtils,bool bInIsOverridable)
```

AST · строки 120–130

```
126 Инициализирует — : FPropertyBagInstanceDataDetails(InPropertyBagHandle, InPropUtils, /* bInFixedLayout */ true) , OwningObjects(InOwningObjects) , ParentStructProperty(InParentStructProperty) , bIsOverridable(bInIsOverridable)
130 Пустое тело функции.
```

<a id="sym-805381"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::OnChildRowAdded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 132 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 132–157

```
134 Вызывает FPropertyBagInstanceDataDetails::OnChildRowAdded(ChildRow)
136 Если (!bIsOverridable)
138   Вызывает ChildRow.OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle> PropertyHandle) { const FName PropertyName = PropertyHandle->GetProperty()->GetFName(); return !IsPropertyDefaultValue(PropertyName); }), FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> PropertyHandle) { const FName PropertyName = PropertyHandle->GetProperty()->GetFName(); FScopedTransaction Transaction(FText::Format(LOCTEXT("ResetToDefault", "Reset {0} to default value"), FText::FromName(PropertyName))); PropertyHandle->NotifyPreChange(); SetPropertyToDefaultValue(PropertyName); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyHandle->NotifyFinishedChangingProperties(); })))
```

<a id="sym-805382"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::OnChildRowAdded::__anon623bc0fd0202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 140 · function

```
UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::OnChildRowAdded::__anon623bc0fd0202(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [this]
141 Объявляет — const FName PropertyName = PropertyHandle->GetProperty()->GetFName();
142 Возвращает !IsPropertyDefaultValue(PropertyName)
```

<a id="sym-805383"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::OnChildRowAdded::__anon623bc0fd0302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 145 · function

```
UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::OnChildRowAdded::__anon623bc0fd0302(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 145–155

```
144 Захват лямбды — [this]
146 Объявляет — const FName PropertyName = PropertyHandle->GetProperty()->GetFName();
148 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ResetToDefault", "Reset {0} to default value"), FText::FromName(PropertyName)));
149 Вызывает PropertyHandle->NotifyPreChange()
151 Вызывает SetPropertyToDefaultValue(PropertyName)
153 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
154 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-805384"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::HasPropertyOverrides

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 159 · function

```
bool UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::HasPropertyOverrides() const
```

AST · строки 159–159

```
159 Возвращает bIsOverridable
```

<a id="sym-805385"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::PreChangeOverrides

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 161 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::PreChangeOverrides()
```

Передаёт управление ParentStructProperty->NotifyPreChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает ParentStructProperty->NotifyPreChange()
```

<a id="sym-805386"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::PostChangeOverrides

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 166 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::PostChangeOverrides()
```

AST · строки 166–170

```
168 Вызывает ParentStructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
169 Вызывает ParentStructProperty->NotifyFinishedChangingProperties()
```

<a id="sym-805387"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 172 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags(TSharedPtr<IPropertyHandle> PropertyBagHandle,const EnumeratePropertyBagFuncRef & Func) const
```

AST · строки 172–230

```
174 Операция — struct FUpscalerSettingsOverrideProvider : public IPropertyBagOverrideProvider { public: FUpscalerSettingsOverrideProvider(FDisplayClusterConfigurationUpscalerSettings& InUpscalerSettings) : UpscalerSettings(InUpscalerSettings) { } virtual bool IsPropertyOverridden(const FGuid PropertyID) const override { return UpscalerSettings.ParameterOverrideGuids.Contains(PropertyID); } virtual void SetPropertyOverride(const FGuid PropertyID, const bool bIsOverridden) const override { if (bIsOverridden) { UpscalerSettings.ParameterOverrideGuids.AddUnique(PropertyID); } else { UpscalerSettings.ParameterOverrideGuids.Remove(PropertyID); } } private: FDisplayClusterConfigurationUpscalerSettings& UpscalerSettings; }
203 Вызывает ParentStructProperty->EnumerateRawData([this, Func](void* RawData, const int32 DataIndex, const int32 NumDatas) { if (!OwningObjects.IsValidIndex(DataIndex) || !OwningObjects[DataIndex].IsValid()) { return true; } UObject* OwningObject = OwningObjects[DataIndex].Get(); if (FDisplayClusterConfigurationUpscalerSettings* UpscalerSettings = static_cast<FDisplayClusterConfigurationUpscalerSettings*>(RawData)) { if (ParentStructProperty->GetProperty()->GetNameCPP() == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_RenderSettings, UpscalerSettings)) { if (ADisplayClusterRootActor* OwningRootActor = Cast<ADisplayClusterRootActor>(OwningObject)) { const FDisplayClusterConfigurationUpscalerSettings& GlobalUpscalerSettings = OwningRootActor->GetConfigData()->StageSettings.OuterViewportUpscalerSettings; const FInstancedPropertyBag& DefaultParameters = GlobalUpscalerSettings.EditingData; FInstancedPropertyBag& Parameters = UpscalerSettings->EditingData; FUpscalerSettingsOverrideProvider OverrideProvider(*UpscalerSettings); if (!Func(DefaultParameters, Parameters, OverrideProvider)) { return false; } } } } return true; })
```

<a id="sym-805388"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags::FUpscalerSettingsOverrideProvider::FUpscalerSettingsOverrideProvider

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 177 · function

```
UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags::FUpscalerSettingsOverrideProvider::FUpscalerSettingsOverrideProvider(FDisplayClusterConfigurationUpscalerSettings & InUpscalerSettings)
```

AST · строки 177–180

```
178 Инициализирует — : UpscalerSettings(InUpscalerSettings)
179 Пустое тело функции.
```

<a id="sym-805389"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags::FUpscalerSettingsOverrideProvider::IsPropertyOverridden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 182 · function

```
bool UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags::FUpscalerSettingsOverrideProvider::IsPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат UpscalerSettings.ParameterOverrideGuids.Contains с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает UpscalerSettings.ParameterOverrideGuids.Contains(PropertyID)
```

<a id="sym-805390"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags::FUpscalerSettingsOverrideProvider::SetPropertyOverride

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 187 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags::FUpscalerSettingsOverrideProvider::SetPropertyOverride(const FGuid PropertyID,const bool bIsOverridden) const
```

AST · строки 187–197

```
189 Если (bIsOverridden)
191   Вызывает UpscalerSettings.ParameterOverrideGuids.AddUnique(PropertyID)
193 Иначе
195   Вызывает UpscalerSettings.ParameterOverrideGuids.Remove(PropertyID)
```

<a id="sym-805391"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags::__anon623bc0fd0402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 204 · function

```
UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::EnumeratePropertyBags::__anon623bc0fd0402(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 204–229

```
203 Захват лямбды — [this, Func]
205 Если (!OwningObjects.IsValidIndex(DataIndex) || !OwningObjects[DataIndex].IsValid())
207   Возвращает true
210 Объявляет — UObject* OwningObject = OwningObjects[DataIndex].Get();
211 Если (FDisplayClusterConfigurationUpscalerSettings* UpscalerSettings = static_cast<FDisplayClusterConfigurationUpscalerSettings*>(RawData))
213   Если (ParentStructProperty->GetProperty()->GetNameCPP() == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_RenderSettings, UpscalerSettings))
215     Если (ADisplayClusterRootActor* OwningRootActor = Cast<ADisplayClusterRootActor>(OwningObject))
217       Объявляет — const FDisplayClusterConfigurationUpscalerSettings& GlobalUpscalerSettings = OwningRootActor->GetConfigData()->StageSettings.OuterViewportUpscalerSettings;
218       Объявляет — const FInstancedPropertyBag& DefaultParameters = GlobalUpscalerSettings.EditingData;
219       Объявляет — FInstancedPropertyBag& Parameters = UpscalerSettings->EditingData;
220       Объявляет — FUpscalerSettingsOverrideProvider OverrideProvider(*UpscalerSettings);
221       Если (!Func(DefaultParameters, Parameters, OverrideProvider))
223         Возвращает false
228 Возвращает true
```

<a id="sym-805392"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::IsPropertyDefaultValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 233 · function

```
bool UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::IsPropertyDefaultValue(const FName & PropertyName)
```

AST · строки 233–261

```
235 Объявляет — TSharedPtr<IPropertyHandle> MethodNameHandle = ParentStructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationUpscalerSettings, MethodName));
237 Объявляет — FName MethodName;
238 Вызывает MethodNameHandle->GetValue(MethodName)
240 Объявляет — FInstancedPropertyBag DefaultPropertyBag;
241 Вызывает GetMethodSettings(MethodName, DefaultPropertyBag)
243 Объявляет — const FPropertyBagPropertyDesc* DefaultPropertyDesc = DefaultPropertyBag.FindPropertyDescByName(PropertyName);
245 Объявляет — bool bIsDifferent = false;
246 Вызывает ParentStructProperty->EnumerateRawData([this, &PropertyName, &bIsDifferent, &DefaultPropertyBag, &DefaultPropertyDesc](void* RawData, const int32 DataIndex, const int32 NumDatas) { if (FDisplayClusterConfigurationUpscalerSettings* UpscalerSettings = static_cast<FDisplayClusterConfigurationUpscalerSettings*>(RawData)) { const FPropertyBagPropertyDesc* PropertyDesc = UpscalerSettings->EditingData.FindPropertyDescByName(PropertyName); if (!ArePropertiesIdentical(DefaultPropertyDesc, DefaultPropertyBag, PropertyDesc, UpscalerSettings->EditingData)) { bIsDifferent = true; } } return true; })
260 Возвращает !bIsDifferent
```

<a id="sym-805393"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::IsPropertyDefaultValue::__anon623bc0fd0502

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 247 · function

```
UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::IsPropertyDefaultValue::__anon623bc0fd0502(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 247–258

```
246 Захват лямбды — [this, &PropertyName, &bIsDifferent, &DefaultPropertyBag, &DefaultPropertyDesc]
248 Если (FDisplayClusterConfigurationUpscalerSettings* UpscalerSettings = static_cast<FDisplayClusterConfigurationUpscalerSettings*>(RawData))
250   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = UpscalerSettings->EditingData.FindPropertyDescByName(PropertyName);
251   Если (!ArePropertiesIdentical(DefaultPropertyDesc, DefaultPropertyBag, PropertyDesc, UpscalerSettings->EditingData))
253     Записывает в bIsDifferent значение true
257 Возвращает true
```

<a id="sym-805394"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::SetPropertyToDefaultValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 263 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::SetPropertyToDefaultValue(const FName & PropertyName)
```

AST · строки 263–287

```
265 Объявляет — TSharedPtr<IPropertyHandle> MethodNameHandle = ParentStructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationUpscalerSettings, MethodName));
267 Объявляет — FName MethodName;
268 Вызывает MethodNameHandle->GetValue(MethodName)
270 Объявляет — FInstancedPropertyBag DefaultPropertyBag;
271 Вызывает GetMethodSettings(MethodName, DefaultPropertyBag)
273 Объявляет — const FPropertyBagPropertyDesc* DefaultPropertyDesc = DefaultPropertyBag.FindPropertyDescByName(PropertyName);
276 Объявляет — bool bIsDifferent = false;
277 Вызывает ParentStructProperty->EnumerateRawData([this, &PropertyName, &bIsDifferent, &DefaultPropertyBag, &DefaultPropertyDesc](void* RawData, const int32 DataIndex, const int32 NumDatas) { if (FDisplayClusterConfigurationUpscalerSettings* UpscalerSettings = static_cast<FDisplayClusterConfigurationUpscalerSettings*>(RawData)) { const FPropertyBagPropertyDesc* PropertyDesc = UpscalerSettings->EditingData.FindPropertyDescByName(PropertyName); CopyPropertyValue(DefaultPropertyDesc, DefaultPropertyBag, PropertyDesc, UpscalerSettings->EditingData); } return true; })
```

<a id="sym-805395"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::SetPropertyToDefaultValue::__anon623bc0fd0602

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 278 · function

```
UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::SetPropertyToDefaultValue::__anon623bc0fd0602(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 278–286

```
277 Захват лямбды — [this, &PropertyName, &bIsDifferent, &DefaultPropertyBag, &DefaultPropertyDesc]
279 Если (FDisplayClusterConfigurationUpscalerSettings* UpscalerSettings = static_cast<FDisplayClusterConfigurationUpscalerSettings*>(RawData))
281   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = UpscalerSettings->EditingData.FindPropertyDescByName(PropertyName);
282   Вызывает CopyPropertyValue(DefaultPropertyDesc, DefaultPropertyBag, PropertyDesc, UpscalerSettings->EditingData)
285 Возвращает true
```

<a id="sym-805396"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::ArePropertiesIdentical

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 289 · function

```
bool UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::ArePropertiesIdentical(const FPropertyBagPropertyDesc * InSourcePropertyDesc,const FInstancedPropertyBag & InSourceInstance,const FPropertyBagPropertyDesc * InTargetPropertyDesc,const FInstancedPropertyBag & InTargetInstance)
```

AST · строки 289–305

```
291 Если (!InSourceInstance.IsValid() || !InTargetInstance.IsValid() || !InSourcePropertyDesc || !InSourcePropertyDesc->CachedProperty || !InTargetPropertyDesc || !InTargetPropertyDesc->CachedProperty)
293   Возвращает false
296 Если (!InSourcePropertyDesc->CompatibleType(*InTargetPropertyDesc))
298   Возвращает false
301 Объявляет — const uint8* SourceValueAddress = InSourceInstance.GetValue().GetMemory() + InSourcePropertyDesc->CachedProperty->GetOffset_ForInternal();
302 Объявляет — const uint8* TargetValueAddress = InTargetInstance.GetValue().GetMemory() + InTargetPropertyDesc->CachedProperty->GetOffset_ForInternal();
304 Возвращает InSourcePropertyDesc->CachedProperty->Identical(SourceValueAddress, TargetValueAddress)
```

<a id="sym-805397"></a>

## UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::CopyPropertyValue

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 307 · function

```
void UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization::FPropertyBagCustomization::CopyPropertyValue(const FPropertyBagPropertyDesc * InSourcePropertyDesc,const FInstancedPropertyBag & InSourceInstance,const FPropertyBagPropertyDesc * InTargetPropertyDesc,FInstancedPropertyBag & InTargetInstance)
```

AST · строки 307–324

```
309 Если (!InSourceInstance.IsValid() || !InTargetInstance.IsValid() || !InSourcePropertyDesc || !InSourcePropertyDesc->CachedProperty || !InTargetPropertyDesc || !InTargetPropertyDesc->CachedProperty)
311   Завершает вызов без значения
315 Если (!InSourcePropertyDesc->CompatibleType(*InTargetPropertyDesc))
317   Завершает вызов без значения
320 Объявляет — const uint8* SourceValueAddress = InSourceInstance.GetValue().GetMemory() + InSourcePropertyDesc->CachedProperty->GetOffset_ForInternal();
321 Объявляет — uint8* TargetValueAddress = InTargetInstance.GetMutableValue().GetMemory() + InTargetPropertyDesc->CachedProperty->GetOffset_ForInternal();
323 Вызывает InSourcePropertyDesc->CachedProperty->CopyCompleteValue(TargetValueAddress, SourceValueAddress)
```

<a id="sym-805398"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::FDisplayClusterConfigurationUpscalerSettingsDetailCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 334 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::FDisplayClusterConfigurationUpscalerSettingsDetailCustomization()
```

AST · строки 334–335

```
335 Пустое тело функции.
```

<a id="sym-805399"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 337 · function

```
void FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 337–339

```
339 Пустое тело функции.
```

<a id="sym-805400"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 341 · function

```
void FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 341–530

```
346 Объявляет — using namespace UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization;
350 Объявляет — const bool bWithOverrides = InPropertyHandle->HasMetaData(TEXT("WithOverrides"));
352 Записывает в MethodNameHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationUpscalerSettings, MethodName))
353 Записывает в EditingDataHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationUpscalerSettings, EditingData))
355 Если (!MethodNameHandle.IsValid() || !EditingDataHandle.IsValid())
357   Вызывает MethodNameHandle.Reset()
358   Вызывает EditingDataHandle.Reset()
360   Завершает вызов без значения
364 Объявляет — auto FindUpscalingMethod = [&](const FName& InMethodName) { for (const TSharedPtr<FUpscalerMethodEntry>& UpscalerMethod : UpscalerMethods) { if (UpscalerMethod.IsValid() && UpscalerMethod->Name == InMethodName) { return UpscalerMethod; } } // Method is not available. // When the DCRA configuration is from another project, but the current project/hardware does not have this method. // return first possible return !UpscalerMethods.IsEmpty() ? UpscalerMethods[0] : nullptr; };
381 Объявляет — auto RebuildUpscalerMethods = [&]() { // Collect embedded values from the EDisplayClusterConfigurationUpscalingMethod ForeachDefaultUpscalerMethod([&]( const UEnum& StaticEnum, const int32 ElementIndex, const EDisplayClusterConfigurationUpscalingMethod InUpscalingMethod) { TSharedPtr<FUpscalerMethodEntry> NewElement = MakeShared<FUpscalerMethodEntry>( FName(StaticEnum.GetNameStringByIndex(ElementIndex)), StaticEnum.GetDisplayNameTextByIndex(ElementIndex), StaticEnum.GetToolTipTextByIndex(ElementIndex)); UpscalerMethods.Add(NewElement); }); // Collect custom upscalers ForeachUpscaler([&](IUpscalerModularFeature& Upscaler) { TSharedPtr<FUpscalerMethodEntry> NewElement = MakeShared<FUpscalerMethodEntry>( Upscaler.GetName(), Upscaler.GetDisplayName(), Upscaler.GetTooltipText()); UpscalerMethods.Add(NewElement); }); };
409 Объявляет — FName CurrentMethodName;
413 Вызывает RebuildUpscalerMethods()
416 Вызывает MethodNameHandle->GetValue(CurrentMethodName)
417 Записывает в CurrentUpscalerMethod значение FindUpscalingMethod(CurrentMethodName)
419 Если (!bWithOverrides)
422   Вызывает InChildBuilder.AddCustomRow(FText::FromString("Selected Option")) .NameContent() [ MethodNameHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboBox<TSharedPtr<FUpscalerMethodEntry>>) .OptionsSource(&UpscalerMethods) .OnGenerateWidget_Lambda([](TSharedPtr<FUpscalerMethodEntry> InMethod) { if (InMethod.IsValid()) { return SNew(STextBlock) .Text(InMethod->DisplayName.IsEmpty() ? FText::FromName(InMethod->Name) : InMethod->DisplayName) .ToolTipText(InMethod->Tooltip); } //@todo return SNew(STextBlock).Text(FText::GetEmpty()); }) .OnSelectionChanged_Lambda([&](TSharedPtr<FUpscalerMethodEntry> NewUpscalerMethod, ESelectInfo::Type) { // Create a transaction around the whole process of setting the method name so that changing the editor data property bag // also gets serialized to the transaction buffer FScopedTransaction Transaction(LOCTEXT("EditMethodNameTransaction", "Edit Method Name")); CurrentUpscalerMethod = NewUpscalerMethod; FName MethodName = CurrentUpscalerMethod.IsValid() ? CurrentUpscalerMethod->Name : NAME_None; // When MethodName changes, copy from PerMethodData[MethodName] to EditingData const bool bResetEditingData = true; UpdateEditingData(bResetEditingData); MethodNameHandle->SetValue(MethodName); }) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([&]() -> FText { return CurrentUpscalerMethod.IsValid() ? CurrentUpscalerMethod->DisplayName : FText::FromString(TEXT("Default")); }) .ToolTipText_Lambda([&]() -> FText { return CurrentUpscalerMethod.IsValid() ? CurrentUpscalerMethod->Tooltip : FText::GetEmpty(); }) ] ] .OverrideResetToDefault(FResetToDefaultOverride::Create( TAttribute<bool>::CreateLambda([this] { FName MethodName; MethodNameHandle->GetValue(MethodName); FName DefaultName = !UpscalerMethods.IsEmpty() ? UpscalerMethods[0]->Name : NAME_None; return MethodName != NAME_None && MethodName != DefaultName; }), FSimpleDelegate::CreateLambda([this] { CurrentUpscalerMethod = !UpscalerMethods.IsEmpty() ? UpscalerMethods[0] : nullptr; const FName MethodName = CurrentUpscalerMethod ? CurrentUpscalerMethod->Name : NAME_None; const bool bResetEditingData = true; UpdateEditingData(bResetEditingData); MethodNameHandle->SetValue(MethodName, EPropertyValueSetFlags::ResetToDefault); }) ))
494 Иначе
496   Вызывает MethodNameHandle->MarkHiddenByCustomization()
500 Объявляет — const bool bResetEditingData = !CurrentUpscalerMethod.IsValid() || CurrentMethodName != CurrentUpscalerMethod->Name;
503 Если (CurrentUpscalerMethod.IsValid() && CurrentMethodName != CurrentUpscalerMethod->Name)
506   Вызывает MethodNameHandle->SetValue(CurrentUpscalerMethod->Name, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable)
510 Вызывает UpdateEditingData(bResetEditingData)
512 Объявляет — uint32 NumFields = 0;
513 Вызывает EditingDataHandle->GetNumChildren(NumFields)
514 Вызывает EditingDataHandle->MarkResetToDefaultCustomized(true)
517 Если (NumFields > 0)
519   Объявляет — TSharedRef<FPropertyBagCustomization> EditingDataDetails = MakeShared<FPropertyBagCustomization>( InCustomizationUtils.GetPropertyUtilities()->GetSelectedObjects(), InPropertyHandle , EditingDataHandle , InCustomizationUtils.GetPropertyUtilities() , bWithOverrides);
527   Вызывает InChildBuilder .AddCustomBuilder(EditingDataDetails)
```

<a id="sym-805401"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0702

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 365 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0702(const FName& InMethodName)
```

Лямбда AST · строки 365–379

```
364 Захват лямбды — [&]
366 Перебор — for (const TSharedPtr<FUpscalerMethodEntry>& UpscalerMethod : UpscalerMethods)
368   Если (UpscalerMethod.IsValid() && UpscalerMethod->Name == InMethodName)
370     Возвращает UpscalerMethod
378 Возвращает !UpscalerMethods.IsEmpty() ? UpscalerMethods[0] : nullptr
```

<a id="sym-805402"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0802

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 382 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0802()
```

Лямбда AST · строки 382–407

```
381 Захват лямбды — [&]
384 Вызывает ForeachDefaultUpscalerMethod([&]( const UEnum& StaticEnum, const int32 ElementIndex, const EDisplayClusterConfigurationUpscalingMethod InUpscalingMethod) { TSharedPtr<FUpscalerMethodEntry> NewElement = MakeShared<FUpscalerMethodEntry>( FName(StaticEnum.GetNameStringByIndex(ElementIndex)), StaticEnum.GetDisplayNameTextByIndex(ElementIndex), StaticEnum.GetToolTipTextByIndex(ElementIndex)); UpscalerMethods.Add(NewElement); })
398 Вызывает ForeachUpscaler([&](IUpscalerModularFeature& Upscaler) { TSharedPtr<FUpscalerMethodEntry> NewElement = MakeShared<FUpscalerMethodEntry>( Upscaler.GetName(), Upscaler.GetDisplayName(), Upscaler.GetTooltipText()); UpscalerMethods.Add(NewElement); })
```

<a id="sym-805403"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0802::__anon623bc0fd0902

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 388 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0802::__anon623bc0fd0902( const UEnum& StaticEnum, const int32 ElementIndex, const EDisplayClusterConfigurationUpscalingMethod InUpscalingMethod)
```

Лямбда AST · строки 388–395

```
384 Захват лямбды — [&]
389 Объявляет — TSharedPtr<FUpscalerMethodEntry> NewElement = MakeShared<FUpscalerMethodEntry>( FName(StaticEnum.GetNameStringByIndex(ElementIndex)), StaticEnum.GetDisplayNameTextByIndex(ElementIndex), StaticEnum.GetToolTipTextByIndex(ElementIndex));
394 Вызывает UpscalerMethods.Add(NewElement)
```

<a id="sym-805404"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0802::__anon623bc0fd0a02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 399 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0802::__anon623bc0fd0a02(IUpscalerModularFeature& Upscaler)
```

Лямбда AST · строки 399–406

```
398 Захват лямбды — [&]
400 Объявляет — TSharedPtr<FUpscalerMethodEntry> NewElement = MakeShared<FUpscalerMethodEntry>( Upscaler.GetName(), Upscaler.GetDisplayName(), Upscaler.GetTooltipText());
405 Вызывает UpscalerMethods.Add(NewElement)
```

<a id="sym-805405"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0b02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 432 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0b02(TSharedPtr<FUpscalerMethodEntry> InMethod)
```

Лямбда AST · строки 432–444

```
431 Захват лямбды — []
433 Если (InMethod.IsValid())
435   Возвращает SNew(STextBlock) .Text(InMethod->DisplayName.IsEmpty() ? FText::FromName(InMethod->Name) : InMethod->DisplayName) .ToolTipText(InMethod->Tooltip)
443 Возвращает SNew(STextBlock).Text(FText::GetEmpty())
```

<a id="sym-805406"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0c02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 446 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0c02(TSharedPtr<FUpscalerMethodEntry> NewUpscalerMethod, ESelectInfo::Type)
```

Лямбда AST · строки 446–459

```
445 Захват лямбды — [&]
449 Объявляет — FScopedTransaction Transaction(LOCTEXT("EditMethodNameTransaction", "Edit Method Name"));
451 Записывает в CurrentUpscalerMethod значение NewUpscalerMethod
452 Объявляет — FName MethodName = CurrentUpscalerMethod.IsValid() ? CurrentUpscalerMethod->Name : NAME_None;
455 Объявляет — const bool bResetEditingData = true;
456 Вызывает UpdateEditingData(bResetEditingData)
458 Вызывает MethodNameHandle->SetValue(MethodName)
```

<a id="sym-805407"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0d02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 464 · function

```
FText FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0d02()
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — [&]
465 Возвращает CurrentUpscalerMethod.IsValid() ? CurrentUpscalerMethod->DisplayName : FText::FromString(TEXT("Default"))
```

<a id="sym-805408"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0e02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 468 · function

```
FText FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0e02()
```

Лямбда AST · строки 468–470

```
467 Захват лямбды — [&]
469 Возвращает CurrentUpscalerMethod.IsValid() ? CurrentUpscalerMethod->Tooltip : FText::GetEmpty()
```

<a id="sym-805409"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0f02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 475 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd0f02
```

Лямбда AST · строки 475–481

```
474 Захват лямбды — [this]
476 Объявляет — FName MethodName;
477 Вызывает MethodNameHandle->GetValue(MethodName)
479 Объявляет — FName DefaultName = !UpscalerMethods.IsEmpty() ? UpscalerMethods[0]->Name : NAME_None;
480 Возвращает MethodName != NAME_None && MethodName != DefaultName
```

<a id="sym-805410"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd1002

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 483 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren::__anon623bc0fd1002
```

Лямбда AST · строки 483–491

```
482 Захват лямбды — [this]
484 Записывает в CurrentUpscalerMethod значение !UpscalerMethods.IsEmpty() ? UpscalerMethods[0] : nullptr
485 Объявляет — const FName MethodName = CurrentUpscalerMethod ? CurrentUpscalerMethod->Name : NAME_None;
487 Объявляет — const bool bResetEditingData = true;
488 Вызывает UpdateEditingData(bResetEditingData)
490 Вызывает MethodNameHandle->SetValue(MethodName, EPropertyValueSetFlags::ResetToDefault)
```

<a id="sym-805411"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::UpdateEditingData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.cpp, строка 532 · function

```
bool FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::UpdateEditingData(bool bResetEditingData)
```

AST · строки 532–591

```
534 Если (!EditingDataHandle.IsValid() || !CurrentUpscalerMethod.IsValid())
536   Возвращает false
540 Объявляет — using namespace UE::DisplayClusterConfigurator::UpscalerSettingsDetailCustomization;
544 Объявляет — void* StructPointer = nullptr;
545 Если (EditingDataHandle->GetValueData(StructPointer) == FPropertyAccess::Success && StructPointer)
547   Объявляет — bool bEditingDataChanged = false;
548   Объявляет — bool bNewUpscalerMethodApplied = false;
550   Объявляет — FInstancedPropertyBag* EditingDataBag = static_cast<FInstancedPropertyBag*>(StructPointer);
551   Если (bResetEditingData)
553     Вызывает EditingDataHandle->NotifyPreChange()
554     Вызывает EditingDataBag->Reset()
555     Записывает в bEditingDataChanged значение true
558   Если (!EditingDataBag->IsValid() || EditingDataBag->GetNumPropertiesInBag()==0)
561     Объявляет — FInstancedPropertyBag NewSettingsBag;
562     Вызывает GetMethodSettings(CurrentUpscalerMethod->Name, NewSettingsBag)
564     Объявляет — const bool bTheSame = NewSettingsBag.Identical(EditingDataBag, PPF_None);
565     Если (!bTheSame)
568       Если (!bEditingDataChanged)
570         Вызывает EditingDataHandle->NotifyPreChange()
573       Вызывает EditingDataBag->MigrateToNewBagInstance(NewSettingsBag)
574       Записывает в bEditingDataChanged значение true
575       Записывает в bNewUpscalerMethodApplied значение true
579   Если (bEditingDataChanged)
582     Вызывает EditingDataHandle->NotifyPostChange(EPropertyChangeType::Interactive)
583     Вызывает EditingDataHandle->NotifyFinishedChangingProperties()
586   Возвращает bNewUpscalerMethodApplied
590 Возвращает false
```

<a id="sym-805412"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::FDisplayClusterConfigurationUpscalerSettingsDetailCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.h, строка 15 · prototype

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::FDisplayClusterConfigurationUpscalerSettingsDetailCustomization()
```

[Разбор связанной реализации](symbols-0806.md#sym-805398)

<a id="sym-805413"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDisplayClusterConfigurationUpscalerSettingsDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FDisplayClusterConfigurationUpscalerSettingsDetailCustomization)
```

<a id="sym-805414"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.h, строка 23 · prototype

```
void FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0806.md#sym-805399)

Комментарий исходника

```
~Begin IDetailCustomization
```

<a id="sym-805415"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.h, строка 24 · prototype

```
void FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0806.md#sym-805400)

<a id="sym-805416"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::UpdateEditingData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.h, строка 29 · prototype

```
bool FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::UpdateEditingData(bool bResetBag)
```

[Разбор связанной реализации](symbols-0806.md#sym-805411)

Комментарий исходника

```
Initialize EditingDataHandle
```

<a id="sym-805417"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::FUpscalerMethodEntry::FUpscalerMethodEntry

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.h, строка 36 · prototype

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::FUpscalerMethodEntry::FUpscalerMethodEntry()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-805418"></a>

## FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::FUpscalerMethodEntry::FUpscalerMethodEntry

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Upscaler/DisplayClusterConfigurationUpscalerSettingsDetailCustomization.h, строка 37 · function

```
FDisplayClusterConfigurationUpscalerSettingsDetailCustomization::FUpscalerMethodEntry::FUpscalerMethodEntry(const FName & InName,const FText & InDisplayName,const FText & InTooltip)
```

AST · строки 37–42

```
41 Инициализирует — : Name(InName), DisplayName(InDisplayName), Tooltip(InTooltip)
42 Пустое тело функции.
```

<a id="sym-805419"></a>

## SDisplayClusterConfigurationSearchableComboBox::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfigurationSearchableComboBox.cpp, строка 5 · function

```
void SDisplayClusterConfigurationSearchableComboBox::Construct(const FArguments & InArgs)
```

AST · строки 5–39

```
8 Объявляет — TSharedPtr<SWidget> ButtonContent = InArgs._Content.Widget;
9 Если (InArgs._Content.Widget == SNullWidget::NullWidget)
11   Вызывает SAssignNew(ButtonContent, STextBlock) .Text(NSLOCTEXT("SDisplayClusterConfigurationSearchableComboBox", "ContentWarning", "No Content Provided")) .ColorAndOpacity(FLinearColor::Red)
16 Записывает в DisplayClusterOptionsSource значение InArgs._OptionsSource
18 Вызывает SSearchableComboBox::Construct(SSearchableComboBox::FArguments() .ComboBoxStyle(InArgs._ComboBoxStyle) .ButtonStyle(InArgs._ButtonStyle) .ItemStyle(InArgs._ItemStyle) .ContentPadding(InArgs._ContentPadding) .ForegroundColor(InArgs._ForegroundColor) .OptionsSource(InArgs._OptionsSource) .OnSelectionChanged(InArgs._OnSelectionChanged) .OnGenerateWidget(InArgs._OnGenerateWidget) .OnComboBoxOpening(InArgs._OnComboBoxOpening) .CustomScrollbar(InArgs._CustomScrollbar) .InitiallySelectedItem(InArgs._InitiallySelectedItem) .Method(InArgs._Method) .MaxListHeight(InArgs._MaxListHeight) .HasDownArrow(InArgs._HasDownArrow) .SearchVisibility(InArgs._SearchVisibility) .Content() [ ButtonContent.ToSharedRef() ] )
```

<a id="sym-805420"></a>

## SDisplayClusterConfigurationSearchableComboBox::ResetOptionsSource

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfigurationSearchableComboBox.cpp, строка 41 · function

```
void SDisplayClusterConfigurationSearchableComboBox::ResetOptionsSource(const TArray<TSharedPtr<FString>> * NewOptionsSource)
```

AST · строки 41–64

```
43 Если (NewOptionsSource && NewOptionsSource != DisplayClusterOptionsSource)
45   Записывает в DisplayClusterOptionsSource значение NewOptionsSource
46   Вызывает SetOptionsSource(NewOptionsSource)
49 Вызывает RefreshOptions()
54 Объявляет — const TSharedPtr<FString> CurrentSelectedItem = GetSelectedItem();
55 Если (CurrentSelectedItem.IsValid() && DisplayClusterOptionsSource && DisplayClusterOptionsSource->Contains(CurrentSelectedItem))
57   Вызывает SetSelectedItem(CurrentSelectedItem)
59 Иначе
61   Вызывает ClearSelection()
```

<a id="sym-805421"></a>

## SDisplayClusterConfigurationSearchableComboBox::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfigurationSearchableComboBox.h, строка 17 · function

```
SDisplayClusterConfigurationSearchableComboBox::SLATE_BEGIN_ARGS(SDisplayClusterConfigurationSearchableComboBox)
```

AST · строки 17–32

```
18 Инициализирует — : _Content() , _ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>("ComboBox")) , _ButtonStyle(nullptr) , _ItemStyle(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")) , _ContentPadding(_ComboBoxStyle->ContentPadding) , _ForegroundColor(FSlateColor::UseStyle()) , _OptionsSource() , _OnSelectionChanged() , _OnGenerateWidget() , _InitiallySelectedItem(nullptr) , _Method() , _MaxListHeight(450.0f) , _HasDownArrow(true) , _SearchVisibility()
32 Пустое тело функции.
```

<a id="sym-805422"></a>

## SDisplayClusterConfigurationSearchableComboBox::SLATE_DEFAULT_SLOT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfigurationSearchableComboBox.h, строка 35 · prototype

```
SDisplayClusterConfigurationSearchableComboBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-805423"></a>

## SDisplayClusterConfigurationSearchableComboBox::ResetOptionsSource

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfigurationSearchableComboBox.h, строка 88 · prototype

```
void SDisplayClusterConfigurationSearchableComboBox::ResetOptionsSource(const TArray<TSharedPtr<FString>> * NewOptionsSource=nullptr)
```

[Разбор связанной реализации](symbols-0806.md#sym-805420)

Комментарий исходника

```
Reset the source in the Combo Box List. The options source is intelligently refreshed based on if the Source is the same or not.

@param NewOptionsSource The options data to use. If null the original will be used.
```

<a id="sym-805424"></a>

## SDisplayClusterConfiguratorComponentPicker::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.cpp, строка 10 · function

```
void SDisplayClusterConfiguratorComponentPicker::Construct(const FArguments & InArgs,const TSubclassOf<UActorComponent> & InComponentClass,const TWeakObjectPtr<AActor> & InOwningActor,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 10–29

```
16 Записывает в ComponentClass значение InComponentClass
17 Записывает в PropertyHandle значение InPropertyHandle
18 Записывает в OwningActor значение InOwningActor
20 Записывает в DefaultOptionText значение InArgs._DefaultOptionText
21 Записывает в DefaultOptionValue значение InArgs._DefaultOptionValue
23 Вызывает RefreshComponentOptions()
25 Операция — ChildSlot [ CreateComboBoxWidget() ]
```

<a id="sym-805425"></a>

## SDisplayClusterConfiguratorComponentPicker::CreateComboBoxWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.cpp, строка 31 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorComponentPicker::CreateComboBoxWidget()
```

AST · строки 31–50

```
33 Если (ComponentComboBox.IsValid())
35   Возвращает ComponentComboBox.ToSharedRef()
38 Возвращает SAssignNew(ComponentComboBox, SDisplayClusterConfigurationSearchableComboBox) .OptionsSource(&AvailableComponentOptions) .OnGenerateWidget(this, &SDisplayClusterConfiguratorComponentPicker::MakeOptionComboWidget) .OnSelectionChanged(this, &SDisplayClusterConfiguratorComponentPicker::OnComponentSelected) .ContentPadding(2) .MaxListHeight(200.0f) .Content() [ SNew(STextBlock) .Text(this, &SDisplayClusterConfiguratorComponentPicker::GetSelectedComponentText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-805426"></a>

## SDisplayClusterConfiguratorComponentPicker::MakeOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.cpp, строка 52 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorComponentPicker::MakeOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 52–57

```
54 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-805427"></a>

## SDisplayClusterConfiguratorComponentPicker::GetSelectedComponentText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.cpp, строка 59 · function

```
FText SDisplayClusterConfiguratorComponentPicker::GetSelectedComponentText() const
```

AST · строки 59–84

```
61 Объявляет — FString SelectedOption;
62 Если (PropertyHandle.IsValid())
64   Если (FPropertyAccess::Result::MultipleValues == PropertyHandle->GetValue(SelectedOption))
66     Записывает в SelectedOption значение TEXT("Multiple Values")
69   Если (PropertyHandle->GetPropertyClass()->IsChildOf(FNameProperty::StaticClass()))
71     Если (FName(SelectedOption) == NAME_None)
73       Вызывает SelectedOption.Empty()
78 Если (SelectedOption.IsEmpty())
80   Возвращает DefaultOptionText
83 Возвращает FText::FromString(SelectedOption)
```

<a id="sym-805428"></a>

## SDisplayClusterConfiguratorComponentPicker::OnComponentSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.cpp, строка 86 · function

```
void SDisplayClusterConfiguratorComponentPicker::OnComponentSelected(TSharedPtr<FString> InComponentName,ESelectInfo::Type SelectInfo)
```

AST · строки 86–107

```
89 Если (InComponentName.IsValid())
91   Если (*InComponentName == DefaultOptionText.ToString() && DefaultOptionValue.IsSet())
94     Объявляет — const FString& StrValue = DefaultOptionValue.GetValue();
95     Вызывает PropertyHandle->SetValue(*StrValue)
97   Иначе
99     Вызывает PropertyHandle->SetValue(*InComponentName.Get())
103   Вызывает RefreshComponentOptions()
104   Вызывает ComponentComboBox->ResetOptionsSource(&AvailableComponentOptions)
105   Вызывает ComponentComboBox->SetIsOpen(false)
```

<a id="sym-805429"></a>

## SDisplayClusterConfiguratorComponentPicker::RefreshComponentOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.cpp, строка 109 · function

```
void SDisplayClusterConfiguratorComponentPicker::RefreshComponentOptions()
```

AST · строки 109–139

```
111 Вызывает AvailableComponentOptions.Reset()
113 Объявляет — FString DefaultOption = DefaultOptionText.ToString();
114 Если (!DefaultOption.IsEmpty())
116   Вызывает AvailableComponentOptions.Add(MakeShared<FString>(DefaultOption))
119 Если (OwningActor.IsValid())
121   Объявляет — TArray<UActorComponent*> AvailableComponents;
122   Вызывает OwningActor->GetComponents(ComponentClass, AvailableComponents)
123   Перебор — for (const UActorComponent* Component : AvailableComponents)
125     Объявляет — const FString ComponentName = Component->GetName();
126     Если (ComponentName != DefaultOption)
128       Вызывает AvailableComponentOptions.Add(MakeShared<FString>(ComponentName))
133   Вызывает AvailableComponentOptions.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { // Default sort isn't compatible with TSharedPtr<FString>. return *A < *B; })
```

<a id="sym-805430"></a>

## SDisplayClusterConfiguratorComponentPicker::RefreshComponentOptions::__anon9c654c180102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.cpp, строка 134 · function

```
SDisplayClusterConfiguratorComponentPicker::RefreshComponentOptions::__anon9c654c180102(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 134–137

```
133 Захват лямбды — []
136 Возвращает *A < *B
```

<a id="sym-805431"></a>

## SDisplayClusterConfiguratorComponentPicker::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.h, строка 22 · function

```
SDisplayClusterConfiguratorComponentPicker::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorComponentPicker)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-805432"></a>

## SDisplayClusterConfiguratorComponentPicker::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.h, строка 24 · prototype

```
SDisplayClusterConfiguratorComponentPicker::SLATE_ARGUMENT(FText,DefaultOptionText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-805433"></a>

## SDisplayClusterConfiguratorComponentPicker::CreateComboBoxWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.h, строка 41 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorComponentPicker::CreateComboBoxWidget()
```

[Разбор связанной реализации](symbols-0806.md#sym-805425)

Комментарий исходника

```
Creates a combo box widget to represent components
```

<a id="sym-805434"></a>

## SDisplayClusterConfiguratorComponentPicker::MakeOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.h, строка 47 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorComponentPicker::MakeOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0806.md#sym-805426)

Комментарий исходника

```
Creates a text block widget to use to display the specified item in the dropdown menu
@param InItem - The string item to make the text block for
```

<a id="sym-805435"></a>

## SDisplayClusterConfiguratorComponentPicker::GetSelectedComponentText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.h, строка 50 · prototype

```
FText SDisplayClusterConfiguratorComponentPicker::GetSelectedComponentText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805427)

Комментарий исходника

```
Gets the text to display for the currently selected component
```

<a id="sym-805436"></a>

## SDisplayClusterConfiguratorComponentPicker::OnComponentSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.h, строка 57 · prototype

```
void SDisplayClusterConfiguratorComponentPicker::OnComponentSelected(TSharedPtr<FString> InComponentName,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0806.md#sym-805428)

Комментарий исходника

```
Raised when a component is selected from the dropdown menu
@param InComponentName - The component name that was selected
@param SelectInfo - Flag to indicate through what interface the selection was made
```

<a id="sym-805437"></a>

## SDisplayClusterConfiguratorComponentPicker::RefreshComponentOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Details/Widgets/SDisplayClusterConfiguratorComponentPicker.h, строка 60 · prototype

```
void SDisplayClusterConfiguratorComponentPicker::RefreshComponentOptions()
```

[Разбор связанной реализации](symbols-0806.md#sym-805429)

Комментарий исходника

```
Rebuilds the list of components to show in the dropdown menu
```

<a id="sym-805438"></a>

## SDisplayClusterConfiguratorModeSeparator::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.cpp, строка 21 · function

```
SDisplayClusterConfiguratorModeSeparator::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorModeSeparator)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-805439"></a>

## SDisplayClusterConfiguratorModeSeparator::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.cpp, строка 22 · function

```
SDisplayClusterConfiguratorModeSeparator::SLATE_END_ARGS()
```

Границы Ctags · строки 22–31

```
26 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("BlueprintEditor.PipelineSeparator")) .Padding(0.0f) )
```

<a id="sym-805440"></a>

## SDisplayClusterConfiguratorModeSeparator::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.cpp, строка 34 · function

```
FVector2D SDisplayClusterConfiguratorModeSeparator::ComputeDesiredSize(float) const
```

AST · строки 34–39

```
36 Объявляет — const float Height = 20.0f;
37 Объявляет — const float Thickness = 16.0f;
38 Возвращает FVector2D(Thickness, Height)
```

<a id="sym-805441"></a>

## FDisplayClusterConfiguratorToolbar::AddModesToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.cpp, строка 44 · function

```
void FDisplayClusterConfiguratorToolbar::AddModesToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 44–51

```
46 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, Editor.Pin()->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FDisplayClusterConfiguratorToolbar::FillModesToolbar))
```

<a id="sym-805442"></a>

## FDisplayClusterConfiguratorToolbar::FillModesToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.cpp, строка 53 · function

```
void FDisplayClusterConfiguratorToolbar::FillModesToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 53–117

```
55 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> EditorPtr = Editor.Pin();
57 Объявляет — const FDisplayClusterConfiguratorCommands& Commands = IDisplayClusterConfigurator::Get().GetCommands();
59 Вызывает ToolbarBuilder.BeginSection("nDisplay")
60 Вызывает ToolbarBuilder.AddToolBarButton(Commands.Import, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDisplayClusterConfiguratorStyle::Get().GetStyleSetName(), "DisplayClusterConfigurator.Toolbar.Import"))
66 Вызывает ToolbarBuilder.AddToolBarButton(Commands.Export, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDisplayClusterConfiguratorStyle::Get().GetStyleSetName(), "DisplayClusterConfigurator.Toolbar.SaveToFile"))
72 Вызывает ToolbarBuilder.AddComboButton(FUIAction(), FOnGetContent::CreateRaw(this, &FDisplayClusterConfiguratorToolbar::GenerateExportMenu), TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), /*bSimpleComboBox =*/true )
80 Вызывает ToolbarBuilder.AddToolBarButton(Commands.ImportMPCDI)
81 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-805443"></a>

## FDisplayClusterConfiguratorToolbar::GenerateExportMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.cpp, строка 119 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorToolbar::GenerateExportMenu()
```

AST · строки 119–147

```
121 Вызывает check(Editor.IsValid())
122 Объявляет — const TSharedRef<FUICommandList> CommandList = Editor.Pin()->GetToolkitCommands();
124 Объявляет — const FDisplayClusterConfiguratorCommands& Commands = IDisplayClusterConfigurator::Get().GetCommands();
125 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
127 Объявляет — const TSharedRef<SWidget> ExportPathWidget = SNew(SBox) .Padding(FMargin(16.0f, 3.0f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(this, &FDisplayClusterConfiguratorToolbar::GetExportPath) .ToolTipText(LOCTEXT("ExportPath_Tooltip", "Export to change the path")) .WrapTextAt(300) ];
138 Вызывает MenuBuilder.BeginSection("ExportPath", LOCTEXT("ExportPath_Header", "Path"))
139 Вызывает MenuBuilder.AddWidget(ExportPathWidget, FText::GetEmpty())
140 Вызывает MenuBuilder.EndSection()
141 Вызывает MenuBuilder.AddSeparator()
142 Вызывает MenuBuilder.BeginSection("ExportOptions")
143 Вызывает MenuBuilder.AddMenuEntry(Commands.ExportConfigOnSave)
144 Вызывает MenuBuilder.EndSection()
146 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-805444"></a>

## FDisplayClusterConfiguratorToolbar::GetExportPath

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.cpp, строка 149 · function

```
FText FDisplayClusterConfiguratorToolbar::GetExportPath() const
```

AST · строки 149–174

```
151 Если (Editor.IsValid())
153   Если (UDisplayClusterBlueprint* Blueprint = Cast<UDisplayClusterBlueprint>(Editor.Pin()->GetBlueprintObj()))
155     Объявляет — FString ConfigPath = Blueprint->GetConfigPath();
156     Если (!ConfigPath.IsEmpty())
158       Объявляет — const FString CorrectExtension = DisplayClusterConfigurationStrings::file::FileExtJson;
160       Если (FPaths::GetExtension(ConfigPath) != CorrectExtension)
162         Записывает в ConfigPath значение FPaths::ChangeExtension(ConfigPath, CorrectExtension)
164       Если (FPaths::IsRelative(ConfigPath))
166         Записывает в ConfigPath значение FPaths::ConvertRelativePathToFull(ConfigPath)
168       Возвращает FText::FromString(ConfigPath)
173 Возвращает LOCTEXT("NoPath", "No path set - Export to set a path")
```

<a id="sym-805445"></a>

## FDisplayClusterConfiguratorToolbar::FDisplayClusterConfiguratorToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.h, строка 15 · function

```
FDisplayClusterConfiguratorToolbar::FDisplayClusterConfiguratorToolbar(TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> InEditor)
```

AST · строки 15–17

```
16 Инициализирует — : Editor(InEditor)
16 Пустое тело функции.
```

<a id="sym-805446"></a>

## FDisplayClusterConfiguratorToolbar::AddModesToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.h, строка 19 · prototype

```
void FDisplayClusterConfiguratorToolbar::AddModesToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0806.md#sym-805441)

<a id="sym-805447"></a>

## FDisplayClusterConfiguratorToolbar::FillModesToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.h, строка 22 · prototype

```
void FDisplayClusterConfiguratorToolbar::FillModesToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0806.md#sym-805442)

<a id="sym-805448"></a>

## FDisplayClusterConfiguratorToolbar::GenerateExportMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.h, строка 23 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorToolbar::GenerateExportMenu()
```

[Разбор связанной реализации](symbols-0806.md#sym-805443)

<a id="sym-805449"></a>

## FDisplayClusterConfiguratorToolbar::GetExportPath

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DisplayClusterConfiguratorToolbar.h, строка 25 · prototype

```
FText FDisplayClusterConfiguratorToolbar::GetExportPath() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805444)

<a id="sym-805450"></a>

## FDisplayClusterConfiguratorClusterNodeDragDropOp::New

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorClusterNodeDragDropOp.cpp, строка 12 · function

```
TSharedRef<FDisplayClusterConfiguratorClusterNodeDragDropOp> FDisplayClusterConfiguratorClusterNodeDragDropOp::New(const TArray<UDisplayClusterConfigurationClusterNode * > & ClusterNodesToDrag)
```

AST · строки 12–24

```
14 Объявляет — TSharedRef<FDisplayClusterConfiguratorClusterNodeDragDropOp> NewOperation = MakeShareable(new FDisplayClusterConfiguratorClusterNodeDragDropOp());
16 Перебор — for (UDisplayClusterConfigurationClusterNode* ClusterNode : ClusterNodesToDrag)
18   Вызывает NewOperation->DraggedClusterNodes.Add(ClusterNode)
21 Вызывает NewOperation->Construct()
23 Возвращает NewOperation
```

<a id="sym-805451"></a>

## FDisplayClusterConfiguratorClusterNodeDragDropOp::GetHoverText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorClusterNodeDragDropOp.cpp, строка 26 · function

```
FText FDisplayClusterConfiguratorClusterNodeDragDropOp::GetHoverText() const
```

AST · строки 26–51

```
28 Если (DraggedClusterNodes.Num() > 1)
30   Возвращает LOCTEXT("MultipleClusterNodesLabel", "Multiple Cluster Nodes")
32 Иначе
32   Если (DraggedClusterNodes.Num() == 1 && DraggedClusterNodes[0].IsValid())
34     Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = DraggedClusterNodes[0].Get();
35     Объявляет — FString ClusterNodeId = "Cluster Nodes";
37     Если (UDisplayClusterConfigurationCluster* ParentCluster = Cast<UDisplayClusterConfigurationCluster>(ClusterNode->GetOuter()))
39       Если (const FString* KeyPtr = ParentCluster->Nodes.FindKey(ClusterNode))
41         Записывает в ClusterNodeId значение *KeyPtr
45     Возвращает FText::Format(LOCTEXT("SingleClusterNodeLabel", "{0}"), FText::FromString(ClusterNodeId))
47   Иначе
49     Возвращает FText::GetEmpty()
```

<a id="sym-805452"></a>

## FDisplayClusterConfiguratorClusterNodeDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorClusterNodeDragDropOp.h, строка 16 · prototype

```
FDisplayClusterConfiguratorClusterNodeDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDisplayClusterConfiguratorClusterNodeDragDropOp,FDisplayClusterConfiguratorValidatedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-805453"></a>

## FDisplayClusterConfiguratorClusterNodeDragDropOp::GetDraggedClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorClusterNodeDragDropOp.h, строка 20 · function

```
const TArray<TWeakObjectPtr<UDisplayClusterConfigurationClusterNode>> & FDisplayClusterConfiguratorClusterNodeDragDropOp::GetDraggedClusterNodes() const
```

Границы Ctags · строки 20–20

```
20 Возвращает DraggedClusterNodes
```

<a id="sym-805454"></a>

## FDisplayClusterConfiguratorClusterNodeDragDropOp::GetHoverText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorClusterNodeDragDropOp.h, строка 23 · prototype

```
FText FDisplayClusterConfiguratorClusterNodeDragDropOp::GetHoverText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805451)

<a id="sym-805455"></a>

## FDisplayClusterConfiguratorValidatedDragDropOp::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorValidatedDragDropOp.cpp, строка 11 · function

```
void FDisplayClusterConfiguratorValidatedDragDropOp::Construct()
```

AST · строки 11–17

```
13 Записывает в DefaultHoverText значение GetHoverText()
14 Вызывает ResetToDefaultToolTip()
16 Вызывает FDecoratedDragDropOp::Construct()
```

<a id="sym-805456"></a>

## FDisplayClusterConfiguratorValidatedDragDropOp::SetDropAsInvalid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorValidatedDragDropOp.cpp, строка 19 · function

```
void FDisplayClusterConfiguratorValidatedDragDropOp::SetDropAsInvalid(FText Message)
```

AST · строки 19–25

```
21 Записывает в bCanBeDropped значение false
22 Записывает в CurrentHoverText значение !Message.IsEmpty() ? FText::Format(LOCTEXT("HoverText_Formatted", "{0}: {1}"), GetHoverText(), Message) : DefaultHoverText
24 Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
```

<a id="sym-805457"></a>

## FDisplayClusterConfiguratorValidatedDragDropOp::SetDropAsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorValidatedDragDropOp.cpp, строка 27 · function

```
void FDisplayClusterConfiguratorValidatedDragDropOp::SetDropAsValid(FText Message)
```

AST · строки 27–33

```
29 Записывает в bCanBeDropped значение true
30 Записывает в CurrentHoverText значение !Message.IsEmpty() ? FText::Format(LOCTEXT("HoverText_Formatted", "{0}: {1}"), GetHoverText(), Message) : DefaultHoverText
32 Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
```

<a id="sym-805458"></a>

## FDisplayClusterConfiguratorValidatedDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorValidatedDragDropOp.h, строка 13 · function

```
FDisplayClusterConfiguratorValidatedDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDisplayClusterConfiguratorValidatedDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 13–17

```
17 Пустое тело функции.
```

<a id="sym-805459"></a>

## FDisplayClusterConfiguratorValidatedDragDropOp::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorValidatedDragDropOp.h, строка 21 · prototype

```
void FDisplayClusterConfiguratorValidatedDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-0806.md#sym-805455)

<a id="sym-805460"></a>

## FDisplayClusterConfiguratorValidatedDragDropOp::SetDropAsInvalid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorValidatedDragDropOp.h, строка 25 · prototype

```
void FDisplayClusterConfiguratorValidatedDragDropOp::SetDropAsInvalid(FText Message=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0806.md#sym-805456)

<a id="sym-805461"></a>

## FDisplayClusterConfiguratorValidatedDragDropOp::SetDropAsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorValidatedDragDropOp.h, строка 26 · prototype

```
void FDisplayClusterConfiguratorValidatedDragDropOp::SetDropAsValid(FText Message=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0806.md#sym-805457)

<a id="sym-805462"></a>

## FDisplayClusterConfiguratorValidatedDragDropOp::CanBeDropped

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorValidatedDragDropOp.h, строка 27 · function

```
bool FDisplayClusterConfiguratorValidatedDragDropOp::CanBeDropped() const
```

AST · строки 27–27

```
27 Возвращает bCanBeDropped
```

<a id="sym-805463"></a>

## FDisplayClusterConfiguratorValidatedDragDropOp::GetHoverText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorValidatedDragDropOp.h, строка 30 · function

```
FText FDisplayClusterConfiguratorValidatedDragDropOp::GetHoverText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FText::GetEmpty()
```

<a id="sym-805464"></a>

## FDisplayClusterConfiguratorViewportDragDropOp::New

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorViewportDragDropOp.cpp, строка 12 · function

```
TSharedRef<FDisplayClusterConfiguratorViewportDragDropOp> FDisplayClusterConfiguratorViewportDragDropOp::New(const TArray<UDisplayClusterConfigurationViewport * > & ViewportsToDrag)
```

AST · строки 12–24

```
14 Объявляет — TSharedRef<FDisplayClusterConfiguratorViewportDragDropOp> NewOperation = MakeShareable(new FDisplayClusterConfiguratorViewportDragDropOp());
16 Перебор — for (UDisplayClusterConfigurationViewport* Viewport : ViewportsToDrag)
18   Вызывает NewOperation->DraggedViewports.Add(Viewport)
21 Вызывает NewOperation->Construct()
23 Возвращает NewOperation
```

<a id="sym-805465"></a>

## FDisplayClusterConfiguratorViewportDragDropOp::GetHoverText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorViewportDragDropOp.cpp, строка 26 · function

```
FText FDisplayClusterConfiguratorViewportDragDropOp::GetHoverText() const
```

AST · строки 26–51

```
28 Если (DraggedViewports.Num() > 1)
30   Возвращает LOCTEXT("MultipleViewportsLabel", "Multiple Viewports")
32 Иначе
32   Если (DraggedViewports.Num() == 1 && DraggedViewports[0].IsValid())
34     Объявляет — UDisplayClusterConfigurationViewport* Viewport = DraggedViewports[0].Get();
35     Объявляет — FString ViewportId = "Viewport";
37     Если (UDisplayClusterConfigurationClusterNode* ParentNode = Cast<UDisplayClusterConfigurationClusterNode>(Viewport->GetOuter()))
39       Если (const FString* KeyPtr = ParentNode->Viewports.FindKey(Viewport))
41         Записывает в ViewportId значение *KeyPtr
45     Возвращает FText::Format(LOCTEXT("SingleViewportLabel", "{0}"), FText::FromString(ViewportId))
47   Иначе
49     Возвращает FText::GetEmpty()
```

<a id="sym-805466"></a>

## FDisplayClusterConfiguratorViewportDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorViewportDragDropOp.h, строка 16 · prototype

```
FDisplayClusterConfiguratorViewportDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDisplayClusterConfiguratorViewportDragDropOp,FDisplayClusterConfiguratorValidatedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-805467"></a>

## FDisplayClusterConfiguratorViewportDragDropOp::GetDraggedViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorViewportDragDropOp.h, строка 20 · function

```
const TArray<TWeakObjectPtr<UDisplayClusterConfigurationViewport>> & FDisplayClusterConfiguratorViewportDragDropOp::GetDraggedViewports() const
```

Границы Ctags · строки 20–20

```
20 Возвращает DraggedViewports
```

<a id="sym-805468"></a>

## FDisplayClusterConfiguratorViewportDragDropOp::GetHoverText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/DragDrop/DisplayClusterConfiguratorViewportDragDropOp.h, строка 23 · prototype

```
FText FDisplayClusterConfiguratorViewportDragDropOp::GetHoverText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805465)

<a id="sym-805469"></a>

## IDisplayClusterConfiguratorViewBase::~IDisplayClusterConfiguratorViewBase

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/IDisplayClusterConfiguratorViewBase.h, строка 13 · prototype

```
IDisplayClusterConfiguratorViewBase::~IDisplayClusterConfiguratorViewBase()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-805470"></a>

## IDisplayClusterConfiguratorViewBase::ConstructChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/IDisplayClusterConfiguratorViewBase.h, строка 16 · prototype

```
void IDisplayClusterConfiguratorViewBase::ConstructChildren(const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-805471"></a>

## FDisplayClusterConfiguratorViewLog::FDisplayClusterConfiguratorViewLog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.cpp, строка 13 · function

```
FDisplayClusterConfiguratorViewLog::FDisplayClusterConfiguratorViewLog(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 13–16

```
14 Инициализирует — : ToolkitPtr(InToolkit)
15 Пустое тело функции.
```

<a id="sym-805472"></a>

## FDisplayClusterConfiguratorViewLog::CreateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.cpp, строка 18 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewLog::CreateWidget()
```

AST · строки 18–29

```
20 Если (!ViewLog.IsValid())
22   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
23   Записывает в LogListingWidget значение MessageLogModule.CreateLogListingWidget(CreateLogListing())
25   Вызывает SAssignNew(ViewLog, SDisplayClusterConfiguratorViewLog, ToolkitPtr.Pin().ToSharedRef(), LogListingWidget.ToSharedRef())
28 Возвращает ViewLog.ToSharedRef()
```

<a id="sym-805473"></a>

## FDisplayClusterConfiguratorViewLog::GetWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.cpp, строка 31 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewLog::GetWidget()
```

Возвращает результат ViewLog.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает ViewLog.ToSharedRef()
```

<a id="sym-805474"></a>

## FDisplayClusterConfiguratorViewLog::GetMessageLogListing

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.cpp, строка 36 · function

```
TSharedRef<IMessageLogListing> FDisplayClusterConfiguratorViewLog::GetMessageLogListing() const
```

AST с фрагментами · строки 36–41

```
38 Вызывает check(MessageLogListing.IsValid())
40 Возвращает MessageLogListing.ToSharedRef()
```

<a id="sym-805475"></a>

## FDisplayClusterConfiguratorViewLog::CreateLogListing

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.cpp, строка 43 · function

```
TSharedRef<IMessageLogListing> FDisplayClusterConfiguratorViewLog::CreateLogListing()
```

AST · строки 43–57

```
45 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
46 Объявляет — FMessageLogInitializationOptions LogOptions;
48 Записывает в LogOptions.bShowPages значение false
49 Записывает в LogOptions.bShowFilters значение false
50 Записывает в LogOptions.bAllowClear значение true
51 Записывает в LogOptions.MaxPageCount значение 1
52 Записывает в MessageLogListing значение MessageLogModule.CreateLogListing("DisplayClusterConfiguratorLog", LogOptions)
54 Вызывает Log(FText(NSLOCTEXT("FDisplayClusterConfiguratorViewLog", "LoggingStarted", "Logging started")))
56 Возвращает MessageLogListing.ToSharedRef()
```

<a id="sym-805476"></a>

## FDisplayClusterConfiguratorViewLog::Log

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.cpp, строка 59 · function

```
void FDisplayClusterConfiguratorViewLog::Log(const FText & Message,EVerbosityLevel Verbosity)
```

AST · строки 59–76

```
61 Объявляет — static TArray<TSharedRef<FTokenizedMessage>> Messages;
63 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create( Verbosity == EVerbosityLevel::Log ? EMessageSeverity::Info : (Verbosity == EVerbosityLevel::Warning ? EMessageSeverity::Warning : EMessageSeverity::Error));
67 Вызывает Line->AddToken(FTextToken::Create(FText::Format(LOCTEXT("null", "{0}"), FText::FromString(FDateTime::Now().ToString(TEXT("%H:%M:%S - "))))))
68 Вызывает Line->AddToken(FTextToken::Create(Message))
69 Вызывает Messages.Add(Line)
71 Если (MessageLogListing.IsValid())
73   Вызывает MessageLogListing->AddMessages(Messages)
74   Вызывает Messages.Reset()
```

<a id="sym-805477"></a>

## FDisplayClusterConfiguratorViewLog::FDisplayClusterConfiguratorViewLog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.h, строка 19 · prototype

```
FDisplayClusterConfiguratorViewLog::FDisplayClusterConfiguratorViewLog(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0806.md#sym-805471)

<a id="sym-805478"></a>

## FDisplayClusterConfiguratorViewLog::CreateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.h, строка 22 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewLog::CreateWidget()
```

[Разбор связанной реализации](symbols-0806.md#sym-805472)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorView Interface
```

<a id="sym-805479"></a>

## FDisplayClusterConfiguratorViewLog::GetWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.h, строка 23 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewLog::GetWidget()
```

[Разбор связанной реализации](symbols-0806.md#sym-805473)

<a id="sym-805480"></a>

## FDisplayClusterConfiguratorViewLog::GetMessageLogListing

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.h, строка 27 · prototype

```
TSharedRef<IMessageLogListing> FDisplayClusterConfiguratorViewLog::GetMessageLogListing() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805474)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorViewLog Interface
```

<a id="sym-805481"></a>

## FDisplayClusterConfiguratorViewLog::CreateLogListing

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.h, строка 28 · prototype

```
TSharedRef<IMessageLogListing> FDisplayClusterConfiguratorViewLog::CreateLogListing()
```

[Разбор связанной реализации](symbols-0806.md#sym-805475)

<a id="sym-805482"></a>

## FDisplayClusterConfiguratorViewLog::Log

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/DisplayClusterConfiguratorViewLog.h, строка 29 · prototype

```
void FDisplayClusterConfiguratorViewLog::Log(const FText & Message,EVerbosityLevel Verbosity=EVerbosityLevel::Log)
```

[Разбор связанной реализации](symbols-0806.md#sym-805476)

<a id="sym-805483"></a>

## SDisplayClusterConfiguratorViewLog::~SDisplayClusterConfiguratorViewLog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/SDisplayClusterConfiguratorViewLog.cpp, строка 12 · function

```
SDisplayClusterConfiguratorViewLog::~SDisplayClusterConfiguratorViewLog()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-805484"></a>

## SDisplayClusterConfiguratorViewLog::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/SDisplayClusterConfiguratorViewLog.cpp, строка 16 · function

```
void SDisplayClusterConfiguratorViewLog::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,const TSharedRef<SWidget> & InListingWidget)
```

AST · строки 16–32

```
18 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
20 Вызывает SDisplayClusterConfiguratorViewBase::Construct( SDisplayClusterConfiguratorViewBase::FArguments() .Padding(0.0f) .Content() [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ModuleStats"))) [ InListingWidget ] ], InToolkit)
```

<a id="sym-805485"></a>

## SDisplayClusterConfiguratorViewLog::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/SDisplayClusterConfiguratorViewLog.h, строка 19 · function

```
SDisplayClusterConfiguratorViewLog::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorViewLog)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-805486"></a>

## SDisplayClusterConfiguratorViewLog::SDisplayClusterConfiguratorViewLog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/SDisplayClusterConfiguratorViewLog.h, строка 25 · function

```
SDisplayClusterConfiguratorViewLog::SDisplayClusterConfiguratorViewLog()
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-805487"></a>

## SDisplayClusterConfiguratorViewLog::~SDisplayClusterConfiguratorViewLog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/SDisplayClusterConfiguratorViewLog.h, строка 28 · prototype

```
SDisplayClusterConfiguratorViewLog::~SDisplayClusterConfiguratorViewLog()
```

[Разбор связанной реализации](symbols-0806.md#sym-805483)

<a id="sym-805488"></a>

## SDisplayClusterConfiguratorViewLog::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Log/SDisplayClusterConfiguratorViewLog.h, строка 30 · prototype

```
void SDisplayClusterConfiguratorViewLog::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,const TSharedRef<SWidget> & InListingWidget)
```

[Разбор связанной реализации](symbols-0806.md#sym-805484)

<a id="sym-805489"></a>

## SDisplayClusterConfiguratorAssetPickerList::~SDisplayClusterConfiguratorAssetPickerList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.cpp, строка 14 · function

```
SDisplayClusterConfiguratorAssetPickerList::~SDisplayClusterConfiguratorAssetPickerList()
```

Передаёт управление OnAssetSelectedEvent.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает OnAssetSelectedEvent.Unbind()
```

<a id="sym-805490"></a>

## SDisplayClusterConfiguratorAssetPickerList::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.cpp, строка 19 · function

```
void SDisplayClusterConfiguratorAssetPickerList::Construct(const FArguments & InArgs)
```

AST · строки 19–48

```
21 Записывает в OnAssetSelectedEvent значение InArgs._OnAssetSelected
23 Объявляет — FAssetPickerConfig AssetPickerConfig;
25 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SDisplayClusterConfiguratorAssetPickerList::OnAssetSelected)
26 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SDisplayClusterConfiguratorAssetPickerList::OnShouldFilterAsset)
27 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Tile
28 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
29 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
30 Записывает в AssetPickerConfig.bAllowNullSelection значение false
31 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
32 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
33 Записывает в AssetPickerConfig.bAllowDragging значение false
34 Записывает в AssetPickerConfig.bCanShowClasses значение false
35 Записывает в AssetPickerConfig.ThumbnailLabel значение EThumbnailLabel::AssetName
37 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UDisplayClusterBlueprint::StaticClass()->GetClassPathName())
38 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
41 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
42 Объявляет — const TSharedRef<SWidget> AssetPickerWidget = ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig);
44 Операция — ChildSlot [ AssetPickerWidget ]
```

<a id="sym-805491"></a>

## SDisplayClusterConfiguratorAssetPickerList::OnAssetSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.cpp, строка 50 · function

```
void SDisplayClusterConfiguratorAssetPickerList::OnAssetSelected(const FAssetData & InAssetData)
```

AST · строки 50–58

```
52 Вызывает SelectedAssets.Add(InAssetData)
54 Если (UDisplayClusterBlueprint* Blueprint = Cast<UDisplayClusterBlueprint>(InAssetData.GetAsset()))
56   Вызывает OnAssetSelectedEvent.ExecuteIfBound(Blueprint)
```

<a id="sym-805492"></a>

## SDisplayClusterConfiguratorAssetPickerList::OnShouldFilterAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.cpp, строка 60 · function

```
bool SDisplayClusterConfiguratorAssetPickerList::OnShouldFilterAsset(const FAssetData & InAssetData)
```

AST · строки 60–76

```
62 Если (InAssetData.AssetClassPath == UDisplayClusterBlueprint::StaticClass()->GetClassPathName())
64   Объявляет — const FString ParentClassPath = InAssetData.GetTagValueRef<FString>("ParentClass");
65   Если (!ParentClassPath.IsEmpty())
67     Объявляет — UClass* ParentClass = FindObject<UClass>(nullptr, *ParentClassPath);
68     Если (ParentClass && ParentClass->IsChildOf<ADisplayClusterRootActor>())
70       Возвращает false
75 Возвращает true
```

<a id="sym-805493"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDisplayClusterAssetSelected,UDisplayClusterBlueprint *)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDisplayClusterAssetSelected,UDisplayClusterBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-805494"></a>

## SDisplayClusterConfiguratorAssetPickerList::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.h, строка 18 · function

```
SDisplayClusterConfiguratorAssetPickerList::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorAssetPickerList)
```

AST · строки 18–20

```
19 Инициализирует — : _OnAssetSelected()
20 Пустое тело функции.
```

<a id="sym-805495"></a>

## SDisplayClusterConfiguratorAssetPickerList::SLATE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.h, строка 21 · prototype

```
SDisplayClusterConfiguratorAssetPickerList::SLATE_EVENT(FOnDisplayClusterAssetSelected,OnAssetSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-805496"></a>

## SDisplayClusterConfiguratorAssetPickerList::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.h, строка 25 · prototype

```
void SDisplayClusterConfiguratorAssetPickerList::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0806.md#sym-805490)

<a id="sym-805497"></a>

## SDisplayClusterConfiguratorAssetPickerList::GetSelectedAssets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.h, строка 27 · function

```
const TArray<FAssetData> & SDisplayClusterConfiguratorAssetPickerList::GetSelectedAssets() const
```

Границы Ctags · строки 27–27

```
27 Возвращает SelectedAssets
```

<a id="sym-805498"></a>

## SDisplayClusterConfiguratorAssetPickerList::OnAssetSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.h, строка 30 · prototype

```
void SDisplayClusterConfiguratorAssetPickerList::OnAssetSelected(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0806.md#sym-805491)

<a id="sym-805499"></a>

## SDisplayClusterConfiguratorAssetPickerList::OnShouldFilterAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorAssetPickerList.h, строка 31 · prototype

```
bool SDisplayClusterConfiguratorAssetPickerList::OnShouldFilterAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0806.md#sym-805492)

<a id="sym-805500"></a>

## SDisplayClusterConfiguratorNewAssetDialog::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 19 · function

```
void SDisplayClusterConfiguratorNewAssetDialog::Construct(const FArguments & InArgs,FText AssetTypeDisplayName,TArray<FDisplayClusterConfiguratorNewAssetDialogOption> InOptions)
```

AST · строки 19–133

```
21 Записывает в bUserConfirmedSelection значение false
23 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
24 Записывает в SelectedOptionIndex значение Settings->NewAssetIndex
26 Записывает в Options значение InOptions
28 Вызывает SetOnWindowClosed(FOnWindowClosed::CreateSP(this, &SDisplayClusterConfiguratorNewAssetDialog::OnWindowClosed))
30 Объявляет — TSharedPtr<SVerticalBox> OptionsBox;
31 Объявляет — TSharedPtr<SOverlay> AssetPickerOverlay;
33 Объявляет — TSharedRef<SVerticalBox> RootBox = SNew(SVerticalBox) // Creation mode toggle buttons. + SVerticalBox::Slot() .Padding(0, 5, 0, 5) .AutoHeight() [ SNew(SBox) .Padding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(7)) [ SAssignNew(OptionsBox, SVerticalBox) ] ] ];
55 Объявляет — int32 OptionIndex = 0;
56 Перебор — for (FDisplayClusterConfiguratorNewAssetDialogOption& Option : Options)
58   Операция — OptionsBox->AddSlot() .Padding(0, 0, 0, OptionIndex < Options.Num() - 1 ? 7 : 0) .AutoHeight() [ SNew(SBorder) .BorderImage(FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.NewAssetDialog.SubBorder")) .BorderBackgroundColor(this, &SDisplayClusterConfiguratorNewAssetDialog::GetOptionBorderColor, OptionIndex) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .CheckBoxContentUsesAutoWidth(false) .IsChecked(this, &SDisplayClusterConfiguratorNewAssetDialog::GetOptionCheckBoxState, OptionIndex) .OnCheckStateChanged(this, &SDisplayClusterConfiguratorNewAssetDialog::OptionCheckBoxStateChanged, OptionIndex) .Content() [ // this border catches the double click before the checkbox can SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .OnMouseDoubleClick(this, &SDisplayClusterConfiguratorNewAssetDialog::OnOptionDoubleClicked, OptionIndex) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5, 2) [ SNew(STextBlock) .TextStyle(FDisplayClusterConfiguratorStyle::Get(), "DisplayClusterConfigurator.NewAssetDialog.OptionText") .ColorAndOpacity(this, &SDisplayClusterConfiguratorNewAssetDialog::GetOptionTextColor, OptionIndex) .Text(Option.OptionText) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(5, 2, 5, 7) [ SNew(STextBlock) .ColorAndOpacity(this, &SDisplayClusterConfiguratorNewAssetDialog::GetOptionTextColor, OptionIndex) .Text(Option.OptionDescription) .AutoWrapText(true) ] ] ] ] ]
104   Операция — OptionIndex++
106 Вызывает SWindow::Construct(SWindow::FArguments() .Title(FText::Format(LOCTEXT("NewConfigurationDialogTitle", "Pick a starting point for your {0}"), AssetTypeDisplayName)) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(480.f, 600.f)) .SupportsMaximize(false) .SupportsMinimize(false) [ SAssignNew(Wizard, SWizard) .OnCanceled(this, &SDisplayClusterConfiguratorNewAssetDialog::OnCancelButtonClicked) .OnFinished(this, &SDisplayClusterConfiguratorNewAssetDialog::OnOkButtonClicked) .CanFinish(this, &SDisplayClusterConfiguratorNewAssetDialog::IsOkButtonEnabled) .ShowPageList(false) +SWizard::Page() .CanShow(true) .OnEnter(this, &SDisplayClusterConfiguratorNewAssetDialog::ResetStage) [ RootBox ] +SWizard::Page() .CanShow(this, &SDisplayClusterConfiguratorNewAssetDialog::HasAssetPage) .OnEnter(this, &SDisplayClusterConfiguratorNewAssetDialog::GetAssetPicker) [ SAssignNew(AssetSettingsPage, SBox) ] ])
```

<a id="sym-805501"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetAssetPicker

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 135 · function

```
void SDisplayClusterConfiguratorNewAssetDialog::GetAssetPicker()
```

AST · строки 135–153

```
137 Записывает в bOnAssetStage значение true
138 Вызывает AssetSettingsPage->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 2.5f) .FillHeight(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Fill) .FillWidth(1.f) [ Options[SelectedOptionIndex].AssetPicker ] ] )
```

<a id="sym-805502"></a>

## SDisplayClusterConfiguratorNewAssetDialog::ResetStage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 155 · function

```
void SDisplayClusterConfiguratorNewAssetDialog::ResetStage()
```

Выполняет присваивание bOnAssetStage из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в bOnAssetStage значение false
```

<a id="sym-805503"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetUserConfirmedSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 160 · function

```
bool SDisplayClusterConfiguratorNewAssetDialog::GetUserConfirmedSelection() const
```

AST · строки 160–163

```
162 Возвращает bUserConfirmedSelection
```

<a id="sym-805504"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetSelectedAssets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 165 · function

```
const TArray<FAssetData> & SDisplayClusterConfiguratorNewAssetDialog::GetSelectedAssets() const
```

Границы Ctags · строки 165–168

```
167 Возвращает SelectedAssets
```

<a id="sym-805505"></a>

## SDisplayClusterConfiguratorNewAssetDialog::ConfirmSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 170 · function

```
void SDisplayClusterConfiguratorNewAssetDialog::ConfirmSelection()
```

AST · строки 170–182

```
172 Объявляет — const FDisplayClusterConfiguratorNewAssetDialogOption& SelectedOption = Options[SelectedOptionIndex];
173 Если (SelectedOption.OnGetSelectedAssetsFromPicker.IsBound())
175   Вызывает SelectedOption.OnGetSelectedAssetsFromPicker.Execute(SelectedAssets)
176   Вызывает ensureMsgf(SelectedAssets.Num() > 0, TEXT("No assets selected when dialog was confirmed."))
178 Вызывает SelectedOption.OnSelectionConfirmed.ExecuteIfBound()
179 Записывает в bUserConfirmedSelection значение true
181 Вызывает RequestDestroyWindow()
```

<a id="sym-805506"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OnWindowClosed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 184 · function

```
void SDisplayClusterConfiguratorNewAssetDialog::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 184–186

```
185 Пустое тело функции.
```

<a id="sym-805507"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetOptionBorderColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 188 · function

```
FSlateColor SDisplayClusterConfiguratorNewAssetDialog::GetOptionBorderColor(int32 OptionIndex) const
```

AST · строки 188–193

```
190 Возвращает SelectedOptionIndex == OptionIndex ? FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.NewAssetDialog.ActiveOptionBorderColor") : FSlateColor(FLinearColor::Transparent)
```

<a id="sym-805508"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetOptionTextColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 195 · function

```
FSlateColor SDisplayClusterConfiguratorNewAssetDialog::GetOptionTextColor(int32 OptionIndex) const
```

AST · строки 195–200

```
197 Возвращает SelectedOptionIndex == OptionIndex ? FSlateColor(FLinearColor::White) : FSlateColor::UseForeground()
```

<a id="sym-805509"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetOptionCheckBoxState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 202 · function

```
ECheckBoxState SDisplayClusterConfiguratorNewAssetDialog::GetOptionCheckBoxState(int32 OptionIndex) const
```

AST · строки 202–205

```
204 Возвращает SelectedOptionIndex == OptionIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-805510"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OptionCheckBoxStateChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 207 · function

```
void SDisplayClusterConfiguratorNewAssetDialog::OptionCheckBoxStateChanged(ECheckBoxState InCheckBoxState,int32 OptionIndex)
```

AST · строки 207–217

```
209 Если (InCheckBoxState == ECheckBoxState::Checked)
211   Записывает в SelectedOptionIndex значение OptionIndex
213   Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
214   Записывает в Settings->NewAssetIndex значение SelectedOptionIndex
```

<a id="sym-805511"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OnOptionDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 219 · function

```
FReply SDisplayClusterConfiguratorNewAssetDialog::OnOptionDoubleClicked(const FGeometry & Geometry,const FPointerEvent & PointerEvent,int32 OptionIndex)
```

AST · строки 219–238

```
221 Записывает в SelectedOptionIndex значение OptionIndex
222 Если (Wizard->CanShowPage(Wizard->GetCurrentPageIndex() + 1))
224   Вызывает Wizard->AdvanceToPage(Wizard->GetCurrentPageIndex() + 1)
225   Возвращает FReply::Handled()
228 Иначе
230   Если (IsOkButtonEnabled())
232     Вызывает OnOkButtonClicked()
233     Возвращает FReply::Handled()
237 Возвращает FReply::Unhandled()
```

<a id="sym-805512"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetAssetPickersLabelText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 240 · function

```
FText SDisplayClusterConfiguratorNewAssetDialog::GetAssetPickersLabelText() const
```

AST · строки 240–247

```
242 Если (SelectedOptionIndex < 0 || SelectedOptionIndex >= Options.Num())
244   Возвращает FText::GetEmpty()
246 Возвращает Options[SelectedOptionIndex].AssetPickerHeader
```

<a id="sym-805513"></a>

## SDisplayClusterConfiguratorNewAssetDialog::IsOkButtonEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 249 · function

```
bool SDisplayClusterConfiguratorNewAssetDialog::IsOkButtonEnabled() const
```

AST · строки 249–262

```
251 Объявляет — const FDisplayClusterConfiguratorNewAssetDialogOption& SelectedOption = Options[SelectedOptionIndex];
252 Если (SelectedOption.OnGetSelectedAssetsFromPicker.IsBound())
254   Объявляет — TArray<FAssetData> TempSelectedAssets;
255   Вызывает SelectedOption.OnGetSelectedAssetsFromPicker.Execute(TempSelectedAssets)
256   Возвращает bOnAssetStage && TempSelectedAssets.Num() != 0
258 Иначе
260   Возвращает true
```

<a id="sym-805514"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OnOkButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 264 · function

```
void SDisplayClusterConfiguratorNewAssetDialog::OnOkButtonClicked()
```

Передаёт управление ConfirmSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает ConfirmSelection()
```

<a id="sym-805515"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OnCancelButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 269 · function

```
void SDisplayClusterConfiguratorNewAssetDialog::OnCancelButtonClicked()
```

AST · строки 269–275

```
271 Записывает в bUserConfirmedSelection значение false
272 Вызывает SelectedAssets.Empty()
274 Вызывает RequestDestroyWindow()
```

<a id="sym-805516"></a>

## SDisplayClusterConfiguratorNewAssetDialog::HasAssetPage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.cpp, строка 277 · function

```
bool SDisplayClusterConfiguratorNewAssetDialog::HasAssetPage() const
```

AST · строки 277–280

```
279 Возвращает !IsOkButtonEnabled()
```

<a id="sym-805517"></a>

## SDisplayClusterConfiguratorNewAssetDialog::DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 19 · prototype

```
SDisplayClusterConfiguratorNewAssetDialog::DECLARE_DELEGATE_OneParam(FOnGetSelectedAssetsFromPicker,TArray<FAssetData> &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetSelectedAssetsFromPicker,TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-805518"></a>

## SDisplayClusterConfiguratorNewAssetDialog::DECLARE_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 20 · prototype

```
SDisplayClusterConfiguratorNewAssetDialog::DECLARE_DELEGATE(FOnSelectionConfirmed)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionConfirmed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-805519"></a>

## SDisplayClusterConfiguratorNewAssetDialog::FDisplayClusterConfiguratorNewAssetDialogOption::FDisplayClusterConfiguratorNewAssetDialogOption

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 33 · function

```
SDisplayClusterConfiguratorNewAssetDialog::FDisplayClusterConfiguratorNewAssetDialogOption::FDisplayClusterConfiguratorNewAssetDialogOption(FText InOptionText,FText InOptionDescription,FText InAssetPickerHeader,FOnGetSelectedAssetsFromPicker InOnGetSelectedAssetsFromPicker,FOnSelectionConfirmed InOnSelecitonConfirmed,TSharedRef<SWidget> InAssetPicker)
```

AST · строки 33–41

```
34 Инициализирует — : OptionText(InOptionText) , OptionDescription(InOptionDescription) , AssetPickerHeader(InAssetPickerHeader) , AssetPicker(InAssetPicker) , OnGetSelectedAssetsFromPicker(InOnGetSelectedAssetsFromPicker) , OnSelectionConfirmed(InOnSelecitonConfirmed)
40 Пустое тело функции.
```

<a id="sym-805520"></a>

## SDisplayClusterConfiguratorNewAssetDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 45 · function

```
SDisplayClusterConfiguratorNewAssetDialog::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorNewAssetDialog)
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-805521"></a>

## SDisplayClusterConfiguratorNewAssetDialog::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 47 · prototype

```
SDisplayClusterConfiguratorNewAssetDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-805522"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetAssetPicker

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 50 · prototype

```
void SDisplayClusterConfiguratorNewAssetDialog::GetAssetPicker()
```

[Разбор связанной реализации](symbols-0806.md#sym-805501)

<a id="sym-805523"></a>

## SDisplayClusterConfiguratorNewAssetDialog::ResetStage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 51 · prototype

```
void SDisplayClusterConfiguratorNewAssetDialog::ResetStage()
```

[Разбор связанной реализации](symbols-0806.md#sym-805502)

<a id="sym-805524"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetUserConfirmedSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 52 · prototype

```
bool SDisplayClusterConfiguratorNewAssetDialog::GetUserConfirmedSelection() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805503)

<a id="sym-805525"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetSelectedAssets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 55 · prototype

```
const TArray<FAssetData> & SDisplayClusterConfiguratorNewAssetDialog::GetSelectedAssets() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805504)

<a id="sym-805526"></a>

## SDisplayClusterConfiguratorNewAssetDialog::ConfirmSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 57 · prototype

```
void SDisplayClusterConfiguratorNewAssetDialog::ConfirmSelection()
```

[Разбор связанной реализации](symbols-0806.md#sym-805505)

<a id="sym-805527"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetSelectedObjectIndex

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 58 · function

```
int32 SDisplayClusterConfiguratorNewAssetDialog::GetSelectedObjectIndex() const
```

AST · строки 58–58

```
58 Возвращает SelectedOptionIndex
```

<a id="sym-805528"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OnWindowClosed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 65 · prototype

```
void SDisplayClusterConfiguratorNewAssetDialog::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0806.md#sym-805506)

<a id="sym-805529"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetOptionBorderColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 67 · prototype

```
FSlateColor SDisplayClusterConfiguratorNewAssetDialog::GetOptionBorderColor(int32 OptionIndex) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805507)

<a id="sym-805530"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetOptionCheckBoxState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 69 · prototype

```
ECheckBoxState SDisplayClusterConfiguratorNewAssetDialog::GetOptionCheckBoxState(int32 OptionIndex) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805509)

<a id="sym-805531"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OptionCheckBoxStateChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 71 · prototype

```
void SDisplayClusterConfiguratorNewAssetDialog::OptionCheckBoxStateChanged(ECheckBoxState InCheckBoxState,int32 OptionIndex)
```

[Разбор связанной реализации](symbols-0806.md#sym-805510)

<a id="sym-805532"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetOptionTextColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 72 · prototype

```
FSlateColor SDisplayClusterConfiguratorNewAssetDialog::GetOptionTextColor(int32 OptionIndex) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805508)

<a id="sym-805533"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OnOptionDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 74 · prototype

```
FReply SDisplayClusterConfiguratorNewAssetDialog::OnOptionDoubleClicked(const FGeometry & Geometry,const FPointerEvent & PointerEvent,int32 OptionIndex)
```

[Разбор связанной реализации](symbols-0806.md#sym-805511)

<a id="sym-805534"></a>

## SDisplayClusterConfiguratorNewAssetDialog::GetAssetPickersLabelText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 76 · prototype

```
FText SDisplayClusterConfiguratorNewAssetDialog::GetAssetPickersLabelText() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805512)

<a id="sym-805535"></a>

## SDisplayClusterConfiguratorNewAssetDialog::IsOkButtonEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 77 · prototype

```
bool SDisplayClusterConfiguratorNewAssetDialog::IsOkButtonEnabled() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805513)

<a id="sym-805536"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OnOkButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 78 · prototype

```
void SDisplayClusterConfiguratorNewAssetDialog::OnOkButtonClicked()
```

[Разбор связанной реализации](symbols-0806.md#sym-805514)

<a id="sym-805537"></a>

## SDisplayClusterConfiguratorNewAssetDialog::OnCancelButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 79 · prototype

```
void SDisplayClusterConfiguratorNewAssetDialog::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0806.md#sym-805515)

<a id="sym-805538"></a>

## SDisplayClusterConfiguratorNewAssetDialog::HasAssetPage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewAssetDialog.h, строка 80 · prototype

```
bool SDisplayClusterConfiguratorNewAssetDialog::HasAssetPage() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805516)

<a id="sym-805539"></a>

## SDisplayClusterConfiguratorNewBlueprintDialog::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewBlueprintDialog.cpp, строка 17 · function

```
void SDisplayClusterConfiguratorNewBlueprintDialog::Construct(const FArguments & InArgs)
```

AST · строки 17–42

```
19 Вызывает SDisplayClusterConfiguratorNewAssetDialog::Construct(SDisplayClusterConfiguratorNewAssetDialog::FArguments(), LOCTEXT("AssetTypeName", "nDisplay Config"), { SDisplayClusterConfiguratorNewAssetDialog::FDisplayClusterConfiguratorNewAssetDialogOption( LOCTEXT("CreateFromOtherSystemLabel", "Copy Existing Configuration"), LOCTEXT("CreateFromOtherSystemDescription", "Copies an existing nDisplay configuration."), LOCTEXT("ProjectSystemsLabel", "Select a Project System"), SDisplayClusterConfiguratorNewAssetDialog::FOnGetSelectedAssetsFromPicker::CreateSP(this, &SDisplayClusterConfiguratorNewBlueprintDialog::GetSelectedProjectSystemAssets), SDisplayClusterConfiguratorNewAssetDialog::FOnSelectionConfirmed(), SAssignNew(SystemAssetPicker, SDisplayClusterConfiguratorAssetPickerList)), SDisplayClusterConfiguratorNewAssetDialog::FDisplayClusterConfiguratorNewAssetDialogOption( LOCTEXT("CreateEmptyLabel", "Create New Config"), LOCTEXT("CreateEmptyDescription", "Create a new nDisplay configuration."), LOCTEXT("EmptyLabel", "New Display Cluster"), SDisplayClusterConfiguratorNewAssetDialog::FOnGetSelectedAssetsFromPicker(), SDisplayClusterConfiguratorNewAssetDialog::FOnSelectionConfirmed(), SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoOptionsLabel", "No Options")) ]) })
```

<a id="sym-805540"></a>

## SDisplayClusterConfiguratorNewBlueprintDialog::GetSelectedSystemAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewBlueprintDialog.cpp, строка 44 · function

```
TOptional<FAssetData> SDisplayClusterConfiguratorNewBlueprintDialog::GetSelectedSystemAsset() const
```

AST · строки 44–60

```
46 Объявляет — const TArray<FAssetData>& AllSelectedAssets = GetSelectedAssets();
47 Объявляет — TArray<FAssetData> SelectedSystemAssets;
48 Перебор — for (const FAssetData& SelectedAsset : AllSelectedAssets)
50   Если (SelectedAsset.AssetClassPath == UDisplayClusterBlueprint::StaticClass()->GetClassPathName())
52     Вызывает SelectedSystemAssets.Add(SelectedAsset)
55 Если (SelectedSystemAssets.Num() == 1)
57   Возвращает TOptional<FAssetData>(SelectedSystemAssets[0])
59 Возвращает TOptional<FAssetData>()
```

<a id="sym-805541"></a>

## SDisplayClusterConfiguratorNewBlueprintDialog::GetSelectedProjectSystemAssets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewBlueprintDialog.cpp, строка 62 · function

```
void SDisplayClusterConfiguratorNewBlueprintDialog::GetSelectedProjectSystemAssets(TArray<FAssetData> & OutSelectedAssets)
```

AST · строки 62–65

```
64 Вызывает OutSelectedAssets.Append(SystemAssetPicker->GetSelectedAssets())
```

<a id="sym-805542"></a>

## SDisplayClusterConfiguratorNewBlueprintDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewBlueprintDialog.h, строка 17 · function

```
SDisplayClusterConfiguratorNewBlueprintDialog::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorNewBlueprintDialog)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-805543"></a>

## SDisplayClusterConfiguratorNewBlueprintDialog::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewBlueprintDialog.h, строка 19 · prototype

```
SDisplayClusterConfiguratorNewBlueprintDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-805544"></a>

## SDisplayClusterConfiguratorNewBlueprintDialog::GetSelectedSystemAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewBlueprintDialog.h, строка 23 · prototype

```
TOptional<FAssetData> SDisplayClusterConfiguratorNewBlueprintDialog::GetSelectedSystemAsset() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805540)

<a id="sym-805545"></a>

## SDisplayClusterConfiguratorNewBlueprintDialog::GetSelectedProjectSystemAssets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/NewAsset/SDisplayClusterConfiguratorNewBlueprintDialog.h, строка 26 · prototype

```
void SDisplayClusterConfiguratorNewBlueprintDialog::GetSelectedProjectSystemAssets(TArray<FAssetData> & OutSelectedAssets)
```

[Разбор связанной реализации](symbols-0806.md#sym-805541)

<a id="sym-805546"></a>

## FNodePlacer::FNodePlacer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 13 · function

```
FNodePlacer::FNodePlacer()
```

AST · строки 13–15

```
13 Инициализирует — : NextAvailablePosition(FVector2D::ZeroVector)
15 Пустое тело функции.
```

<a id="sym-805547"></a>

## FNodePlacer::~FNodePlacer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 16 · function

```
FNodePlacer::~FNodePlacer()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-805548"></a>

## FNodePlacer::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 18 · function

```
void FNodePlacer::Initialize(const TArray<UDisplayClusterConfiguratorHostNode * > & ManuallyPlacedNodes,const TArray<UDisplayClusterConfiguratorHostNode * > & AutomaticallyPlacedNodes)
```

Границы Ctags · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-805549"></a>

## FNodePlacer::GetNextPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 19 · function

```
FVector2D FNodePlacer::GetNextPosition(UDisplayClusterConfiguratorHostNode * Node)
```

AST · строки 19–19

```
19 Возвращает NextAvailablePosition
```

<a id="sym-805550"></a>

## FNodePlacer::AdvancePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 20 · function

```
void FNodePlacer::AdvancePosition(UDisplayClusterConfiguratorHostNode * Node)
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-805551"></a>

## FNodePlacer::CheckForIntersections

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 21 · function

```
bool FNodePlacer::CheckForIntersections() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-805552"></a>

## FNodeHorizontalPlacer::AdvancePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 30 · function

```
void FNodeHorizontalPlacer::AdvancePosition(UDisplayClusterConfiguratorHostNode * Node)
```

AST · строки 30–33

```
32 Записывает в NextAvailablePosition.X значение Node->NodePosX + Node->NodeWidth + UDisplayClusterConfiguratorHostNode::HorizontalSpanBetweenHosts
```

<a id="sym-805553"></a>

## FNodeVerticalPlacer::AdvancePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 39 · function

```
void FNodeVerticalPlacer::AdvancePosition(UDisplayClusterConfiguratorHostNode * Node)
```

AST · строки 39–42

```
41 Записывает в NextAvailablePosition.Y значение Node->NodePosY + Node->NodeHeight + UDisplayClusterConfiguratorHostNode::VerticalSpanBetweenHosts
```

<a id="sym-805554"></a>

## FNodeWrapPlacer::FNodeWrapPlacer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 48 · function

```
FNodeWrapPlacer::FNodeWrapPlacer(float InWrapThreshold)
```

AST · строки 48–51

```
48 Инициализирует — : WrapThreshold(InWrapThreshold), MaxRowHeight(0)
51 Пустое тело функции.
```

<a id="sym-805555"></a>

## FNodeWrapPlacer::GetNextPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 53 · function

```
FVector2D FNodeWrapPlacer::GetNextPosition(UDisplayClusterConfiguratorHostNode * Node)
```

AST · строки 53–64

```
56 Если (NextAvailablePosition.X > 0 && NextAvailablePosition.X + Node->NodeWidth > WrapThreshold)
58   Записывает в NextAvailablePosition.X значение 0
59   Обновляет NextAvailablePosition.Y операцией += с MaxRowHeight + UDisplayClusterConfiguratorHostNode::VerticalSpanBetweenHosts
60   Записывает в MaxRowHeight значение Node->NodeHeight
63 Возвращает NextAvailablePosition
```

<a id="sym-805556"></a>

## FNodeWrapPlacer::AdvancePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 66 · function

```
void FNodeWrapPlacer::AdvancePosition(UDisplayClusterConfiguratorHostNode * Node)
```

AST · строки 66–77

```
68 Записывает в NextAvailablePosition.X значение Node->NodePosX + Node->NodeWidth + UDisplayClusterConfiguratorHostNode::HorizontalSpanBetweenHosts
70 Если (!Node->CanUserMoveNode())
72   Если (Node->NodeHeight > MaxRowHeight)
74     Записывает в MaxRowHeight значение Node->NodeHeight
```

<a id="sym-805557"></a>

## FNodeGridPlacer::FNodeGridPlacer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 87 · function

```
FNodeGridPlacer::FNodeGridPlacer(int InGridSize)
```

AST · строки 87–90

```
87 Инициализирует — : NextGridIndex(0), GridSize(InGridSize)
90 Пустое тело функции.
```

<a id="sym-805558"></a>

## FNodeGridPlacer::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 92 · function

```
void FNodeGridPlacer::Initialize(const TArray<UDisplayClusterConfiguratorHostNode * > & ManuallyPlacedNodes,const TArray<UDisplayClusterConfiguratorHostNode * > & AutomaticallyPlacedNodes)
```

AST · строки 92–185

```
94 Если (!AutomaticallyPlacedNodes.Num())
96   Завершает вызов без значения
99 Объявляет — const int32 NumRows = AutomaticallyPlacedNodes.Num() / GridSize + 1;
100 Вызывает ColumnCells.AddZeroed(GridSize)
101 Вызывает RowCells.AddZeroed(NumRows)
103 Объявляет — const FMargin& VisualMargin = UDisplayClusterConfiguratorHostNode::VisualMargin;
104 Объявляет — const FVector2D SpanBetweenHosts = FVector2D(UDisplayClusterConfiguratorHostNode::HorizontalSpanBetweenHosts, UDisplayClusterConfiguratorHostNode::VerticalSpanBetweenHosts);
106 Цикл — for (int GridIndex = 0; GridIndex < AutomaticallyPlacedNodes.Num(); ++GridIndex)
108   Объявляет — UDisplayClusterConfiguratorHostNode* Node = AutomaticallyPlacedNodes[GridIndex];
109   Объявляет — int Column = GridIndex % GridSize;
110   Объявляет — int Row = GridIndex / GridSize;
112   Если (Node->IsUserInteractingWithNode(true))
114     Записывает в ColumnCells[Column].Position значение Node->NodePosX
115     Записывает в RowCells[Row].Position значение Node->NodePosY
119   Если (Column > 0 && (ColumnCells[Column - 1].Position + ColumnCells[Column - 1].Size + SpanBetweenHosts.X) > ColumnCells[Column].Position)
121     Записывает в ColumnCells[Column].Position значение ColumnCells[Column - 1].Position + ColumnCells[Column - 1].Size + SpanBetweenHosts.X
125   Если (Row > 0 && (RowCells[Row - 1].Position + RowCells[Row - 1].Size + SpanBetweenHosts.Y) > RowCells[Row].Position)
127     Записывает в RowCells[Row].Position значение RowCells[Row - 1].Position + RowCells[Row - 1].Size + SpanBetweenHosts.Y
130   Если (Node->NodeWidth > ColumnCells[Column].Size)
132     Записывает в ColumnCells[Column].Size значение Node->NodeWidth
135   Если (Node->NodeHeight > RowCells[Row].Size)
137     Записывает в RowCells[Row].Size значение Node->NodeHeight
143 Цикл — for (int GridIndex = AutomaticallyPlacedNodes.Num(); GridIndex < ColumnCells.Num() * RowCells.Num(); ++GridIndex)
145   Объявляет — int Column = GridIndex % GridSize;
148   Если (Column > 0 && ColumnCells[Column - 1].Position + ColumnCells[Column - 1].Size > ColumnCells[Column].Position)
150     Записывает в ColumnCells[Column].Position значение ColumnCells[Column - 1].Position + ColumnCells[Column - 1].Size + UDisplayClusterConfiguratorHostNode::HorizontalSpanBetweenHosts
155 Цикл — for (int GridIndex = 0; GridIndex < AutomaticallyPlacedNodes.Num(); ++GridIndex)
157   Объявляет — UDisplayClusterConfiguratorHostNode* Node = AutomaticallyPlacedNodes[GridIndex];
158   Объявляет — int Column = GridIndex % GridSize;
159   Объявляет — int Row = GridIndex / GridSize;
161   Объявляет — const FVector2D CellMin = FVector2D(ColumnCells[Column].Position, RowCells[Row].Position) - VisualMargin.GetTopLeft();
162   Объявляет — const FVector2D CellMax = CellMin + FVector2D(ColumnCells[Column].Size, RowCells[Row].Size) + VisualMargin.GetDesiredSize();
163   Объявляет — const FBox2D CellBounds = FBox2D(CellMin, CellMax);
165   Если (!Node->IsUserInteractingWithNode(true))
167     Перебор — for (UDisplayClusterConfiguratorHostNode* ManualNode : ManuallyPlacedNodes)
171       Объявляет — const FBox2D NodeBounds = ManualNode->IsUserInteractingWithNode() ? ManualNode->GetNodeBounds() : ManualNode->GetNodeBounds().ExpandBy(-1);
172       Если (CellBounds.Intersect(NodeBounds))
174         Записывает в ColumnCells[Column].Position значение ManualNode->NodePosX + ManualNode->NodeWidth + SpanBetweenHosts.X
177         Цикл — for (int NextColumn = Column + 1; NextColumn < ColumnCells.Num(); ++NextColumn)
179           Записывает в ColumnCells[NextColumn].Position значение ColumnCells[NextColumn - 1].Position + ColumnCells[NextColumn - 1].Size + SpanBetweenHosts.Y
```

<a id="sym-805559"></a>

## FNodeGridPlacer::GetNextPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 187 · function

```
FVector2D FNodeGridPlacer::GetNextPosition(UDisplayClusterConfiguratorHostNode * Node)
```

AST · строки 187–193

```
189 Объявляет — int Column = NextGridIndex % GridSize;
190 Объявляет — int Row = NextGridIndex / GridSize;
192 Возвращает FVector2D(ColumnCells[Column].Position, RowCells[Row].Position)
```

<a id="sym-805560"></a>

## FNodeGridPlacer::AdvancePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 195 · function

```
void FNodeGridPlacer::AdvancePosition(UDisplayClusterConfiguratorHostNode * Node)
```

AST · строки 195–201

```
197 Если (!Node->CanUserMoveNode())
199   Операция — ++NextGridIndex
```

<a id="sym-805561"></a>

## FNodeGridPlacer::CheckForIntersections

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 203 · function

```
bool FNodeGridPlacer::CheckForIntersections() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 203–203

```
203 Возвращает false
```

<a id="sym-805562"></a>

## FDisplayClusterConfiguratorHostNodeArrangementHelper::PlaceNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 218 · function

```
void FDisplayClusterConfiguratorHostNodeArrangementHelper::PlaceNodes(const TArray<UDisplayClusterConfiguratorHostNode * > & HostNodes)
```

AST · строки 218–313

```
220 Объявляет — TUniquePtr<FNodePlacer> Placer;
221 Выбор ветви — switch (ArrangementSettings.ArrangementType)
223   Ветка EHostArrangementType::Horizontal
224     Записывает в Placer значение MakeUnique<FNodeHorizontalPlacer>()
225     Выходит из ближайшего цикла или switch — break;
227   Ветка EHostArrangementType::Vertical
228     Записывает в Placer значение MakeUnique<FNodeVerticalPlacer>()
229     Выходит из ближайшего цикла или switch — break;
231   Ветка EHostArrangementType::Wrap
232     Записывает в Placer значение MakeUnique<FNodeWrapPlacer>(ArrangementSettings.WrapThreshold)
233     Выходит из ближайшего цикла или switch — break;
235   Ветка EHostArrangementType::Grid
236     Записывает в Placer значение MakeUnique<FNodeGridPlacer>(ArrangementSettings.GridSize)
237     Выходит из ближайшего цикла или switch — break;
240 Перебор — for (UDisplayClusterConfiguratorHostNode* HostNode : HostNodes)
243   Если (!HostNode->CanUserResizeNode())
245     Объявляет — FBox2D ChildBounds;
246     Вызывает ChildBounds.Init()
248     Перебор — for (UDisplayClusterConfiguratorBaseNode* ChildNode : HostNode->GetChildren())
250       Если (UDisplayClusterConfiguratorWindowNode* WindowNode = Cast<UDisplayClusterConfiguratorWindowNode>(ChildNode))
254         Объявляет — const FDisplayClusterConfigurationRectangle& WindowRect = WindowNode->GetCfgWindowRect();
255         Если (WindowRect.W > 0 && WindowRect.H > 0)
257           Обновляет ChildBounds операцией += с FBox2D(FVector2D(WindowRect.X, WindowRect.Y), FVector2D(WindowRect.X + WindowRect.W, WindowRect.Y + WindowRect.H))
260       Иначе
262         Если (!ChildNode->GetNodeSize().IsZero())
264           Обновляет ChildBounds операцией += с ChildNode->GetNodeBounds()
269     Объявляет — FVector2D Size = HostNode->TransformSizeToGlobal(FVector2D::Max(ChildBounds.Max + HostNode->GetHostOrigin(), FVector2D::ZeroVector));
271     Записывает в HostNode->NodeWidth значение Size.X
272     Записывает в HostNode->NodeHeight значение Size.Y
275   Если (HostNode->CanUserMoveNode())
277     Вызывает ManuallyPlacedNodes.Add(HostNode)
279   Иначе
281     Вызывает AutomaticallyPlacedNodes.Add(HostNode)
285 Вызывает Placer->Initialize(ManuallyPlacedNodes, AutomaticallyPlacedNodes)
287 Перебор — for (UDisplayClusterConfiguratorHostNode* Node : AutomaticallyPlacedNodes)
291   Объявляет — FVector2D NodePosition = Node->IsUserInteractingWithNode(true) ? Node->GetNodePosition() : Placer->GetNextPosition(Node);
295   Если (Placer->CheckForIntersections() && !Node->IsUserInteractingWithNode(true))
297     Объявляет — UDisplayClusterConfiguratorHostNode* IntersectingNode = CheckForOverlap(Node, NodePosition);
298     Цикл с условием — while (IntersectingNode)
300       Вызывает Placer->AdvancePosition(IntersectingNode)
301       Записывает в NodePosition значение Placer->GetNextPosition(Node)
302       Записывает в IntersectingNode значение CheckForOverlap(Node, NodePosition)
306   Записывает в Node->NodePosX значение NodePosition.X
307   Записывает в Node->NodePosY значение NodePosition.Y
309   Вызывает Node->UpdateChildNodes()
311   Вызывает Placer->AdvancePosition(Node)
```

<a id="sym-805563"></a>

## FDisplayClusterConfiguratorHostNodeArrangementHelper::CheckForOverlap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.cpp, строка 315 · function

```
UDisplayClusterConfiguratorHostNode * FDisplayClusterConfiguratorHostNodeArrangementHelper::CheckForOverlap(UDisplayClusterConfiguratorHostNode * HostNode,FVector2D DesiredPosition)
```

AST · строки 315–332

```
317 Объявляет — FBox2D HostBounds = HostNode->GetNodeBounds().ShiftBy(DesiredPosition - HostNode->GetNodePosition());
319 Перебор — for (UDisplayClusterConfiguratorHostNode* ManuallyPlacedNode : ManuallyPlacedNodes)
323   Объявляет — FBox2D ManuallyPlacedBounds = ManuallyPlacedNode->IsUserInteractingWithNode() ? ManuallyPlacedNode->GetNodeBounds() : ManuallyPlacedNode->GetNodeBounds().ExpandBy(-1);
325   Если (ManuallyPlacedBounds.Intersect(HostBounds))
327     Возвращает ManuallyPlacedNode
331 Возвращает nullptr
```

<a id="sym-805564"></a>

## FDisplayClusterConfiguratorHostNodeArrangementHelper::FDisplayClusterConfiguratorHostNodeArrangementHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.h, строка 14 · function

```
FDisplayClusterConfiguratorHostNodeArrangementHelper::FDisplayClusterConfiguratorHostNodeArrangementHelper(const FHostNodeArrangementSettings & InArrangementSettings)
```

AST · строки 14–16

```
14 Инициализирует — : ArrangementSettings(InArrangementSettings)
16 Пустое тело функции.
```

<a id="sym-805565"></a>

## FDisplayClusterConfiguratorHostNodeArrangementHelper::PlaceNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.h, строка 18 · prototype

```
void FDisplayClusterConfiguratorHostNodeArrangementHelper::PlaceNodes(const TArray<UDisplayClusterConfiguratorHostNode * > & HostNodes)
```

[Разбор связанной реализации](symbols-0806.md#sym-805562)

<a id="sym-805566"></a>

## FDisplayClusterConfiguratorHostNodeArrangementHelper::CheckForOverlap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorHostNodeArrangementHelper.h, строка 21 · prototype

```
UDisplayClusterConfiguratorHostNode * FDisplayClusterConfiguratorHostNodeArrangementHelper::CheckForOverlap(UDisplayClusterConfiguratorHostNode * HostNode,FVector2D DesiredPosition)
```

[Разбор связанной реализации](symbols-0806.md#sym-805563)

<a id="sym-805567"></a>

## FNodeAlignmentAnchors::GetAnchorPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 13 · function

```
const FVector2D & FNodeAlignmentAnchors::GetAnchorPosition(EAlignmentAnchor Anchor) const
```

Границы Ctags · строки 13–24

```
15 Выбор ветви — switch (Anchor)
17   Ветка EAlignmentAnchor::Center
17     Возвращает Center
18   Ветка EAlignmentAnchor::Top
18     Возвращает Top
19   Ветка EAlignmentAnchor::Bottom
19     Возвращает Bottom
20   Ветка EAlignmentAnchor::Left
20     Возвращает Left
21   Ветка EAlignmentAnchor::Right
21     Возвращает Right
22   Ветка default
22     Возвращает Center
```

<a id="sym-805568"></a>

## FNodeAlignmentAnchors::GetAdjacentAnchorPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 26 · function

```
const FVector2D & FNodeAlignmentAnchors::GetAdjacentAnchorPosition(EAlignmentAnchor Anchor) const
```

Границы Ctags · строки 26–37

```
28 Выбор ветви — switch (Anchor)
30   Ветка EAlignmentAnchor::Center
30     Возвращает Center
31   Ветка EAlignmentAnchor::Top
31     Возвращает Bottom
32   Ветка EAlignmentAnchor::Bottom
32     Возвращает Top
33   Ветка EAlignmentAnchor::Left
33     Возвращает Right
34   Ветка EAlignmentAnchor::Right
34     Возвращает Left
35   Ветка default
35     Возвращает Center
```

<a id="sym-805569"></a>

## FNodeAlignmentAnchors::ShiftBy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 39 · function

```
FNodeAlignmentAnchors FNodeAlignmentAnchors::ShiftBy(const FVector2D & Offset)
```

AST · строки 39–50

```
41 Объявляет — FNodeAlignmentAnchors NewAnchors;
43 Записывает в NewAnchors.Center значение Center + Offset
44 Записывает в NewAnchors.Top значение Top + Offset
45 Записывает в NewAnchors.Bottom значение Bottom + Offset
46 Записывает в NewAnchors.Left значение Left + Offset
47 Записывает в NewAnchors.Right значение Right + Offset
49 Возвращает NewAnchors
```

<a id="sym-805570"></a>

## FNodeAlignmentAnchors::ExpandBy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 52 · function

```
FNodeAlignmentAnchors FNodeAlignmentAnchors::ExpandBy(const FVector2D & SizeChange)
```

AST · строки 52–63

```
54 Объявляет — FNodeAlignmentAnchors NewAnchors;
56 Записывает в NewAnchors.Center значение Center + 0.5f * SizeChange
57 Записывает в NewAnchors.Top значение Top
58 Записывает в NewAnchors.Bottom значение Bottom + FVector2D(0, SizeChange.Y)
59 Записывает в NewAnchors.Left значение Left
60 Записывает в NewAnchors.Right значение Right + FVector2D(SizeChange.X, 0)
62 Возвращает NewAnchors
```

<a id="sym-805571"></a>

## FNodeAlignmentPair::GetOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 65 · function

```
FVector2D FNodeAlignmentPair::GetOffset() const
```

Возвращает результат FVector2D с аргументами XAlignment.AlignmentOffset, YAlignment.AlignmentOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FVector2D(XAlignment.AlignmentOffset, YAlignment.AlignmentOffset)
```

<a id="sym-805572"></a>

## FNodeAlignmentPair::HasAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 70 · function

```
bool FNodeAlignmentPair::HasAlignments() const
```

AST · строки 70–73

```
72 Возвращает XAlignment.IsValid() || YAlignment.IsValid()
```

<a id="sym-805573"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::FDisplayClusterConfiguratorNodeAlignmentHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 75 · function

```
FDisplayClusterConfiguratorNodeAlignmentHelper::FDisplayClusterConfiguratorNodeAlignmentHelper(const UDisplayClusterConfiguratorBaseNode * InNodeToAlign,const FNodeAlignmentAnchors & InNodeAnchors,const FNodeAlignmentParams & InAlignmentParams)
```

AST · строки 75–81

```
75 Инициализирует — : NodeToAlign(InNodeToAlign), NodeAnchors(InNodeAnchors), AlignmentParams(InAlignmentParams)
80 Вызывает check(NodeToAlign.IsValid())
```

<a id="sym-805574"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignmentsToNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 83 · function

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignmentsToNode(const UDisplayClusterConfiguratorBaseNode * TargetNode)
```

AST · строки 83–105

```
89 Если (AlignmentParams.bCanSnapAdjacentEdges)
91   Вызывает TryAlignAjacentEdge(TargetNode, EAlignmentAnchor::Bottom, false)
92   Вызывает TryAlignAjacentEdge(TargetNode, EAlignmentAnchor::Top, false)
93   Вызывает TryAlignAjacentEdge(TargetNode, EAlignmentAnchor::Right, false)
94   Вызывает TryAlignAjacentEdge(TargetNode, EAlignmentAnchor::Left, false)
97 Если (AlignmentParams.bCanSnapSameEdges)
99   Вызывает TryAlignSameEdge(TargetNode, EAlignmentAnchor::Bottom, false)
100   Вызывает TryAlignSameEdge(TargetNode, EAlignmentAnchor::Top, false)
101   Вызывает TryAlignSameEdge(TargetNode, EAlignmentAnchor::Right, false)
102   Вызывает TryAlignSameEdge(TargetNode, EAlignmentAnchor::Left, false)
103   Вызывает TryAlignSameEdge(TargetNode, EAlignmentAnchor::Center, false)
```

<a id="sym-805575"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignmentsToParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 107 · function

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignmentsToParent(const UDisplayClusterConfiguratorBaseNode * TargetParent)
```

AST · строки 107–117

```
109 Если (AlignmentParams.bCanSnapSameEdges)
111   Вызывает TryAlignSameEdge(TargetParent, EAlignmentAnchor::Bottom, true)
112   Вызывает TryAlignSameEdge(TargetParent, EAlignmentAnchor::Top, true)
113   Вызывает TryAlignSameEdge(TargetParent, EAlignmentAnchor::Right, true)
114   Вызывает TryAlignSameEdge(TargetParent, EAlignmentAnchor::Left, true)
115   Вызывает TryAlignSameEdge(TargetParent, EAlignmentAnchor::Center, true)
```

<a id="sym-805576"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::GetAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 119 · function

```
FNodeAlignmentPair FDisplayClusterConfiguratorNodeAlignmentHelper::GetAlignments() const
```

AST · строки 119–125

```
121 Объявляет — FNodeAlignment XAlignment = XAxisAlignments.Num() > 0 ? XAxisAlignments[0] : FNodeAlignment();
122 Объявляет — FNodeAlignment YAlignment = YAxisAlignments.Num() > 0 ? YAxisAlignments[0] : FNodeAlignment();
124 Возвращает FNodeAlignmentPair(XAlignment, YAlignment)
```

<a id="sym-805577"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::HasAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 127 · function

```
bool FDisplayClusterConfiguratorNodeAlignmentHelper::HasAlignments() const
```

AST · строки 127–130

```
129 Возвращает XAxisAlignments.Num() > 0 || YAxisAlignments.Num() > 0
```

<a id="sym-805578"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignment

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 132 · function

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignment(FNodeAlignment NewAlignment,int32 AlignmentAxis)
```

AST · строки 132–144

```
134 Объявляет — TArray<FNodeAlignment>& AlignmentList = AlignmentAxis == X_AXIS ? XAxisAlignments : YAxisAlignments;
138 Объявляет — int32 Index = AlignmentList.FindLastByPredicate([=](const FNodeAlignment& Alignment) { return FMath::Abs(Alignment.AlignmentOffset) < FMath::Abs(NewAlignment.AlignmentOffset); });
143 Вызывает AlignmentList.Insert(NewAlignment, Index + 1)
```

<a id="sym-805579"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignment::__anon6d53af780202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 139 · function

```
FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignment::__anon6d53af780202(const FNodeAlignment& Alignment)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [=]
140 Возвращает FMath::Abs(Alignment.AlignmentOffset) < FMath::Abs(NewAlignment.AlignmentOffset)
```

<a id="sym-805580"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::TryAlignAjacentEdge

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 146 · function

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::TryAlignAjacentEdge(const UDisplayClusterConfiguratorBaseNode * TargetNode,EAlignmentAnchor Anchor,bool bIsParent)
```

AST · строки 146–195

```
148 Если (Anchor == EAlignmentAnchor::Center)
150   Завершает вызов без значения
153 Если (AlignmentParams.AnchorsToIgnore.Contains(Anchor))
155   Завершает вызов без значения
158 Объявляет — const FNodeAlignmentAnchors TargetAnchors = TargetNode->GetNodeAlignmentAnchors(bIsParent);
160 Объявляет — const FVector2D NodeAnchorPosition = NodeAnchors.GetAnchorPosition(Anchor);
161 Объявляет — const FVector2D TargetAnchorPosition = TargetAnchors.GetAdjacentAnchorPosition(Anchor);
163 Если (FVector2D::Distance(NodeAnchorPosition, TargetAnchorPosition) > AlignmentParams.MaxSnapRadius)
165   Завершает вызов без значения
169 Объявляет — int32 Axis = Anchor == EAlignmentAnchor::Top || Anchor == EAlignmentAnchor::Bottom ? Y_AXIS : X_AXIS;
172 Объявляет — EAlignmentAnchor MinBoundAnchor = (Anchor == EAlignmentAnchor::Top || Anchor == EAlignmentAnchor::Bottom) ? EAlignmentAnchor::Left : EAlignmentAnchor::Top;
173 Объявляет — EAlignmentAnchor MaxBoundAnchor = (Anchor == EAlignmentAnchor::Top || Anchor == EAlignmentAnchor::Bottom) ? EAlignmentAnchor::Right : EAlignmentAnchor::Bottom;
175 Объявляет — float MinBoundValue = TargetAnchors.GetAnchorPosition(MinBoundAnchor)[1 - Axis];
176 Объявляет — float MaxBoundValue = TargetAnchors.GetAnchorPosition(MaxBoundAnchor)[1 - Axis];
177 Объявляет — float CurrentMinValue = NodeAnchors.GetAnchorPosition(MinBoundAnchor)[1 - Axis];
178 Объявляет — float CurrentMaxValue = NodeAnchors.GetAnchorPosition(MaxBoundAnchor)[1 - Axis];
180 Если (CurrentMaxValue < MinBoundValue || CurrentMinValue > MaxBoundValue)
182   Завершает вызов без значения
185 Объявляет — float PaddingDirection = Anchor == EAlignmentAnchor::Top || Anchor == EAlignmentAnchor::Left ? 1 : -1;
187 Объявляет — float CurrentValue = NodeAnchorPosition[Axis];
188 Объявляет — float TargetValue = TargetAnchorPosition[Axis] + AlignmentParams.SnapAdjacentEdgesPadding * PaddingDirection;
190 Если (FMath::Abs(TargetValue - CurrentValue) <= AlignmentParams.SnapProximity)
192   Объявляет — float AlignOffset = TargetValue - CurrentValue;
193   Вызывает AddAlignment(FNodeAlignment(TargetNode, Anchor, true, AlignOffset), Axis)
```

<a id="sym-805581"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::TryAlignSameEdge

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.cpp, строка 197 · function

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::TryAlignSameEdge(const UDisplayClusterConfiguratorBaseNode * TargetNode,EAlignmentAnchor Anchor,bool bIsParent)
```

AST · строки 197–245

```
199 Если (AlignmentParams.AnchorsToIgnore.Contains(Anchor))
201   Завершает вызов без значения
204 Объявляет — const FNodeAlignmentAnchors TargetAnchors = TargetNode->GetNodeAlignmentAnchors(bIsParent);
206 Объявляет — const FVector2D NodeAnchorPosition = NodeAnchors.GetAnchorPosition(Anchor);
207 Объявляет — const FVector2D TargetAnchorPosition = TargetAnchors.GetAnchorPosition(Anchor);
209 Если (FVector2D::Distance(NodeAnchorPosition, TargetAnchorPosition) > AlignmentParams.MaxSnapRadius)
211   Завершает вызов без значения
214 Если (Anchor == EAlignmentAnchor::Center)
218   Если (FMath::Abs(TargetAnchorPosition.X - NodeAnchorPosition.X) <= AlignmentParams.SnapProximity)
220     Объявляет — float AlignXOffset = TargetAnchorPosition.X - NodeAnchorPosition.X;
221     Вызывает AddAlignment(FNodeAlignment(TargetNode, Anchor, false, AlignXOffset), X_AXIS)
224   Если (FMath::Abs(TargetAnchorPosition.Y - NodeAnchorPosition.Y) <= AlignmentParams.SnapProximity)
226     Объявляет — float AlignYOffset = TargetAnchorPosition.Y - NodeAnchorPosition.Y;
227     Вызывает AddAlignment(FNodeAlignment(TargetNode, Anchor, false, AlignYOffset), Y_AXIS)
230 Иначе
233   Объявляет — int32 Axis = X_AXIS;
234   Записывает в Axis значение Anchor == EAlignmentAnchor::Top || Anchor == EAlignmentAnchor::Bottom ? Y_AXIS : X_AXIS
236   Объявляет — float CurrentValue = NodeAnchorPosition[Axis];
237   Объявляет — float TargetValue = TargetAnchorPosition[Axis];
239   Если (FMath::Abs(TargetValue - CurrentValue) <= AlignmentParams.SnapProximity)
241     Объявляет — float AlignOffset = TargetValue - CurrentValue;
242     Вызывает AddAlignment(FNodeAlignment(TargetNode, Anchor, false, AlignOffset), Axis)
```

<a id="sym-805582"></a>

## FNodeAlignmentAnchors::GetAnchorPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 33 · prototype

```
const FVector2D & FNodeAlignmentAnchors::GetAnchorPosition(EAlignmentAnchor Anchor) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805567)

<a id="sym-805583"></a>

## FNodeAlignmentAnchors::GetAdjacentAnchorPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 34 · prototype

```
const FVector2D & FNodeAlignmentAnchors::GetAdjacentAnchorPosition(EAlignmentAnchor Anchor) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805568)

<a id="sym-805584"></a>

## FNodeAlignmentAnchors::ShiftBy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 36 · prototype

```
FNodeAlignmentAnchors FNodeAlignmentAnchors::ShiftBy(const FVector2D & Offset)
```

[Разбор связанной реализации](symbols-0806.md#sym-805569)

<a id="sym-805585"></a>

## FNodeAlignmentAnchors::ExpandBy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 37 · prototype

```
FNodeAlignmentAnchors FNodeAlignmentAnchors::ExpandBy(const FVector2D & SizeChange)
```

[Разбор связанной реализации](symbols-0806.md#sym-805570)

<a id="sym-805586"></a>

## FNodeAlignmentParams::FNodeAlignmentParams

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 62 · function

```
FNodeAlignmentParams::FNodeAlignmentParams()
```

AST · строки 62–68

```
62 Инициализирует — : SnapProximity(10), MaxSnapRadius(FLT_MAX), SnapAdjacentEdgesPadding(10), bCanSnapAdjacentEdges(true), bCanSnapSameEdges(true)
68 Пустое тело функции.
```

<a id="sym-805587"></a>

## FNodeAlignment::FNodeAlignment

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 79 · function

```
FNodeAlignment::FNodeAlignment()
```

AST · строки 79–84

```
79 Инициализирует — : TargetNode(nullptr), AlignedAnchor(EAlignmentAnchor::Center), bIsAdjacent(false), AlignmentOffset(0)
84 Пустое тело функции.
```

<a id="sym-805588"></a>

## FNodeAlignment::FNodeAlignment

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 86 · function

```
FNodeAlignment::FNodeAlignment(const UDisplayClusterConfiguratorBaseNode * InTargetNode,EAlignmentAnchor InAlignedAnchor,bool bInIsAdjacent,float InAlignmentOffset)
```

AST · строки 86–91

```
86 Инициализирует — : TargetNode(InTargetNode), AlignedAnchor(InAlignedAnchor), bIsAdjacent(bInIsAdjacent), AlignmentOffset(InAlignmentOffset)
91 Пустое тело функции.
```

<a id="sym-805589"></a>

## FNodeAlignment::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 93 · function

```
bool FNodeAlignment::IsValid() const
```

Возвращает результат TargetNode.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает TargetNode.IsValid()
```

<a id="sym-805590"></a>

## FNodeAlignmentPair::FNodeAlignmentPair

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 102 · function

```
FNodeAlignmentPair::FNodeAlignmentPair(FNodeAlignment InXAlignment,FNodeAlignment InYAlignment)
```

AST · строки 102–105

```
102 Инициализирует — : XAlignment(InXAlignment), YAlignment(InYAlignment)
105 Пустое тело функции.
```

<a id="sym-805591"></a>

## FNodeAlignmentPair::GetOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 107 · prototype

```
FVector2D FNodeAlignmentPair::GetOffset() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805571)

<a id="sym-805592"></a>

## FNodeAlignmentPair::HasAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 108 · prototype

```
bool FNodeAlignmentPair::HasAlignments() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805572)

<a id="sym-805593"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::FDisplayClusterConfiguratorNodeAlignmentHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 118 · prototype

```
FDisplayClusterConfiguratorNodeAlignmentHelper::FDisplayClusterConfiguratorNodeAlignmentHelper(const UDisplayClusterConfiguratorBaseNode * InNodeToAlign,const FNodeAlignmentAnchors & InNodeAnchors,const FNodeAlignmentParams & InAlignmentParams)
```

[Разбор связанной реализации](symbols-0806.md#sym-805573)

<a id="sym-805594"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignmentsToNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 120 · prototype

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignmentsToNode(const UDisplayClusterConfiguratorBaseNode * TargetNode)
```

[Разбор связанной реализации](symbols-0806.md#sym-805574)

<a id="sym-805595"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignmentsToParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 121 · prototype

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignmentsToParent(const UDisplayClusterConfiguratorBaseNode * TargetParent)
```

[Разбор связанной реализации](symbols-0806.md#sym-805575)

<a id="sym-805596"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::GetAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 123 · prototype

```
FNodeAlignmentPair FDisplayClusterConfiguratorNodeAlignmentHelper::GetAlignments() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805576)

<a id="sym-805597"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::HasAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 124 · prototype

```
bool FDisplayClusterConfiguratorNodeAlignmentHelper::HasAlignments() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805577)

<a id="sym-805598"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignment

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 127 · prototype

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::AddAlignment(FNodeAlignment NewAlignment,int32 AlignmentAxis)
```

[Разбор связанной реализации](symbols-0806.md#sym-805578)

<a id="sym-805599"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::TryAlignAjacentEdge

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 129 · prototype

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::TryAlignAjacentEdge(const UDisplayClusterConfiguratorBaseNode * TargetNode,EAlignmentAnchor Anchor,bool bIsParent)
```

[Разбор связанной реализации](symbols-0806.md#sym-805580)

<a id="sym-805600"></a>

## FDisplayClusterConfiguratorNodeAlignmentHelper::TryAlignSameEdge

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Alignment/DisplayClusterConfiguratorNodeAlignmentHelper.h, строка 130 · prototype

```
void FDisplayClusterConfiguratorNodeAlignmentHelper::TryAlignSameEdge(const UDisplayClusterConfiguratorBaseNode * TargetNode,EAlignmentAnchor Anchor,bool bIsParent)
```

[Разбор связанной реализации](symbols-0806.md#sym-805581)

<a id="sym-805601"></a>

## UDisplayClusterConfiguratorGraph::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 18 · function

```
void UDisplayClusterConfiguratorGraph::Initialize(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

Выполняет присваивание ToolkitPtr из InToolkit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в ToolkitPtr значение InToolkit
```

<a id="sym-805602"></a>

## UDisplayClusterConfiguratorGraph::PostEditUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 23 · function

```
void UDisplayClusterConfiguratorGraph::PostEditUndo()
```

AST · строки 23–28

```
25 Вызывает Super::PostEditUndo()
27 Вызывает NotifyGraphChanged()
```

<a id="sym-805603"></a>

## UDisplayClusterConfiguratorGraph::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 30 · function

```
void UDisplayClusterConfiguratorGraph::Cleanup()
```

AST · строки 30–39

```
32 Перебор — for (UEdGraphNode* Node : Nodes)
34   Если (UDisplayClusterConfiguratorBaseNode* BaseNode = Cast<UDisplayClusterConfiguratorBaseNode>(Node))
36     Вызывает BaseNode->Cleanup()
```

<a id="sym-805604"></a>

## UDisplayClusterConfiguratorGraph::Empty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 41 · function

```
void UDisplayClusterConfiguratorGraph::Empty()
```

AST · строки 41–54

```
45 Вызывает Modify()
47 Перебор — for (UEdGraphNode* Node : Nodes)
49   Вызывает Node->Modify()
52 Вызывает Nodes.Empty()
53 Вызывает NotifyGraphChanged()
```

<a id="sym-805605"></a>

## UDisplayClusterConfiguratorGraph::RebuildGraph

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 56 · function

```
void UDisplayClusterConfiguratorGraph::RebuildGraph()
```

AST · строки 56–96

```
58 Вызывает Empty()
60 Если (UDisplayClusterConfigurationData* Config = ToolkitPtr.Pin()->GetConfig())
62   Объявляет — UDisplayClusterConfiguratorCanvasNode* CanvasNode = BuildCanvasNode(Config->Cluster);
64   Объявляет — TMap<FString, TMap<FString, UDisplayClusterConfigurationClusterNode*>> SortedClusterNodes;
65   Вызывает UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost(Config->Cluster->Nodes, SortedClusterNodes)
68   Объявляет — int HostIndex = 0;
69   Объявляет — int WindowIndex = 0;
70   Объявляет — int ViewportIndex = 0;
72   Перебор — for (const TPair<FString, TMap<FString, UDisplayClusterConfigurationClusterNode*>>& SortedPair : SortedClusterNodes)
74     Объявляет — UDisplayClusterConfigurationHostDisplayData* DisplayData = UE::DisplayClusterConfiguratorClusterUtils::FindOrCreateHostDisplayData(Config->Cluster, SortedPair.Key);
75     Объявляет — UDisplayClusterConfiguratorHostNode* HostNode = BuildHostNode(CanvasNode, SortedPair.Key, HostIndex, DisplayData);
76     Операция — ++HostIndex
78     Перебор — for (const TPair<FString, UDisplayClusterConfigurationClusterNode*>& ClusterNodePair : SortedPair.Value)
80       Объявляет — UDisplayClusterConfiguratorWindowNode* WindowNode = BuildWindowNode(HostNode, ClusterNodePair.Key, WindowIndex, ClusterNodePair.Value);
81       Операция — ++WindowIndex
83       Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportPair : ClusterNodePair.Value->Viewports)
85         Вызывает BuildViewportNode(WindowNode, ViewportPair.Key, ViewportIndex, ViewportPair.Value)
86         Операция — ++ViewportIndex
91   Если (TSharedPtr<IDisplayClusterConfiguratorViewOutputMapping> OutputMappingView = ToolkitPtr.Pin()->GetViewOutputMapping())
93     Вызывает OutputMappingView->GetOnOutputMappingBuiltDelegate().Broadcast()
```

<a id="sym-805606"></a>

## UDisplayClusterConfiguratorGraph::TickNodePositions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 98 · function

```
void UDisplayClusterConfiguratorGraph::TickNodePositions()
```

AST · строки 98–104

```
100 Вызывает ForEachGraphNode([](UDisplayClusterConfiguratorBaseNode* Node) { Node->TickPosition(); })
```

<a id="sym-805607"></a>

## UDisplayClusterConfiguratorGraph::TickNodePositions::__anonf3d511970102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 101 · function

```
UDisplayClusterConfiguratorGraph::TickNodePositions::__anonf3d511970102(UDisplayClusterConfiguratorBaseNode* Node)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — []
102 Вызывает Node->TickPosition()
```

<a id="sym-805608"></a>

## UDisplayClusterConfiguratorGraph::RefreshNodePositions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 106 · function

```
void UDisplayClusterConfiguratorGraph::RefreshNodePositions()
```

AST · строки 106–112

```
108 Вызывает ForEachGraphNode([](UDisplayClusterConfiguratorBaseNode* Node) { Node->UpdateNode(); })
```

<a id="sym-805609"></a>

## UDisplayClusterConfiguratorGraph::RefreshNodePositions::__anonf3d511970202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 109 · function

```
UDisplayClusterConfiguratorGraph::RefreshNodePositions::__anonf3d511970202(UDisplayClusterConfiguratorBaseNode* Node)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — []
110 Вызывает Node->UpdateNode()
```

<a id="sym-805610"></a>

## UDisplayClusterConfiguratorGraph::GetNodeFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 114 · function

```
UDisplayClusterConfiguratorBaseNode * UDisplayClusterConfiguratorGraph::GetNodeFromObject(UObject * InObject)
```

AST · строки 114–128

```
116 Перебор — for (UEdGraphNode* Node : Nodes)
118   Если (UDisplayClusterConfiguratorBaseNode* BaseNode = Cast<UDisplayClusterConfiguratorBaseNode>(Node))
120     Если (BaseNode->GetObject() == InObject)
122       Возвращает BaseNode
127 Возвращает nullptr
```

<a id="sym-805611"></a>

## UDisplayClusterConfiguratorGraph::GetRootNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 130 · function

```
UDisplayClusterConfiguratorCanvasNode * UDisplayClusterConfiguratorGraph::GetRootNode() const
```

AST · строки 130–141

```
132 Перебор — for (UEdGraphNode* Node : Nodes)
134   Если (UDisplayClusterConfiguratorCanvasNode* CanvasNode = Cast<UDisplayClusterConfiguratorCanvasNode>(Node))
136     Возвращает CanvasNode
140 Возвращает nullptr
```

<a id="sym-805612"></a>

## UDisplayClusterConfiguratorGraph::ForEachGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 143 · function

```
void UDisplayClusterConfiguratorGraph::ForEachGraphNode(TFunction<void (UDisplayClusterConfiguratorBaseNode * Node)> Predicate)
```

AST · строки 143–150

```
145 Если (UDisplayClusterConfiguratorCanvasNode* RootNode = GetRootNode())
147   Вызывает Predicate(RootNode)
148   Вызывает ForEachChildNode(RootNode, Predicate)
```

<a id="sym-805613"></a>

## UDisplayClusterConfiguratorGraph::ForEachChildNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 152 · function

```
void UDisplayClusterConfiguratorGraph::ForEachChildNode(UDisplayClusterConfiguratorBaseNode * Node,TFunction<void (UDisplayClusterConfiguratorBaseNode * Node)> Predicate)
```

AST · строки 152–159

```
154 Перебор — for (UDisplayClusterConfiguratorBaseNode* ChildNode : Node->GetChildren())
156   Вызывает Predicate(ChildNode)
157   Вызывает ForEachChildNode(ChildNode, Predicate)
```

<a id="sym-805614"></a>

## UDisplayClusterConfiguratorGraph::BuildCanvasNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 161 · function

```
UDisplayClusterConfiguratorCanvasNode * UDisplayClusterConfiguratorGraph::BuildCanvasNode(UDisplayClusterConfigurationCluster * ClusterConfig)
```

AST · строки 161–170

```
163 Объявляет — FGraphNodeCreator<UDisplayClusterConfiguratorCanvasNode> NodeCreator(*this);
164 Объявляет — UDisplayClusterConfiguratorCanvasNode* NewNode = NodeCreator.CreateNode(false);
165 Вызывает NewNode->Initialize(FString(), 0, ClusterConfig, ToolkitPtr.Pin().ToSharedRef())
167 Вызывает NodeCreator.Finalize()
169 Возвращает NewNode
```

<a id="sym-805615"></a>

## UDisplayClusterConfiguratorGraph::BuildHostNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 172 · function

```
UDisplayClusterConfiguratorHostNode * UDisplayClusterConfiguratorGraph::BuildHostNode(UDisplayClusterConfiguratorBaseNode * ParentNode,FString NodeName,int32 NodeIndex,UDisplayClusterConfigurationHostDisplayData * HostDisplayData)
```

AST · строки 172–183

```
174 Объявляет — FGraphNodeCreator<UDisplayClusterConfiguratorHostNode> NodeCreator(*this);
175 Объявляет — UDisplayClusterConfiguratorHostNode* NewNode = NodeCreator.CreateNode(false);
176 Вызывает NewNode->Initialize(NodeName, NodeIndex, HostDisplayData, ToolkitPtr.Pin().ToSharedRef())
178 Вызывает ParentNode->AddChild(NewNode)
180 Вызывает NodeCreator.Finalize()
182 Возвращает NewNode
```

<a id="sym-805616"></a>

## UDisplayClusterConfiguratorGraph::BuildWindowNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 185 · function

```
UDisplayClusterConfiguratorWindowNode * UDisplayClusterConfiguratorGraph::BuildWindowNode(UDisplayClusterConfiguratorBaseNode * ParentNode,FString NodeName,int32 NodeIndex,UDisplayClusterConfigurationClusterNode * ClusterNodeConfig)
```

AST · строки 185–196

```
187 Объявляет — FGraphNodeCreator<UDisplayClusterConfiguratorWindowNode> NodeCreator(*this);
188 Объявляет — UDisplayClusterConfiguratorWindowNode* NewNode = NodeCreator.CreateNode(false);
189 Вызывает NewNode->Initialize(NodeName, NodeIndex, ClusterNodeConfig, ToolkitPtr.Pin().ToSharedRef())
191 Вызывает ParentNode->AddChild(NewNode)
193 Вызывает NodeCreator.Finalize()
195 Возвращает NewNode
```

<a id="sym-805617"></a>

## UDisplayClusterConfiguratorGraph::BuildViewportNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.cpp, строка 198 · function

```
UDisplayClusterConfiguratorViewportNode * UDisplayClusterConfiguratorGraph::BuildViewportNode(UDisplayClusterConfiguratorBaseNode * ParentNode,FString NodeName,int32 NodeIndex,UDisplayClusterConfigurationViewport * ViewportConfig)
```

AST · строки 198–215

```
200 Если (!ensure(ViewportConfig))
203   Возвращает nullptr
206 Объявляет — FGraphNodeCreator<UDisplayClusterConfiguratorViewportNode> NodeCreator(*this);
207 Объявляет — UDisplayClusterConfiguratorViewportNode* NewNode = NodeCreator.CreateNode(false);
208 Вызывает NewNode->Initialize(NodeName, NodeIndex, ViewportConfig, ToolkitPtr.Pin().ToSharedRef())
210 Вызывает ParentNode->AddChild(NewNode)
212 Вызывает NodeCreator.Finalize()
214 Возвращает NewNode
```

<a id="sym-805618"></a>

## UDisplayClusterConfiguratorGraph::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 30 · prototype

```
void UDisplayClusterConfiguratorGraph::Initialize(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0806.md#sym-805601)

<a id="sym-805619"></a>

## UDisplayClusterConfiguratorGraph::PostEditUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 33 · prototype

```
void UDisplayClusterConfiguratorGraph::PostEditUndo()
```

[Разбор связанной реализации](symbols-0806.md#sym-805602)

Комментарий исходника

```
Beign UObject Interface
```

<a id="sym-805620"></a>

## UDisplayClusterConfiguratorGraph::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 37 · prototype

```
void UDisplayClusterConfiguratorGraph::Cleanup()
```

[Разбор связанной реализации](symbols-0806.md#sym-805603)

Комментарий исходника

```
Cleans up the graph and its nodes.
```

<a id="sym-805621"></a>

## UDisplayClusterConfiguratorGraph::Empty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 40 · prototype

```
void UDisplayClusterConfiguratorGraph::Empty()
```

[Разбор связанной реализации](symbols-0806.md#sym-805604)

Комментарий исходника

```
Removes all nodes from the graph.
```

<a id="sym-805622"></a>

## UDisplayClusterConfiguratorGraph::RebuildGraph

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 43 · prototype

```
void UDisplayClusterConfiguratorGraph::RebuildGraph()
```

[Разбор связанной реализации](symbols-0806.md#sym-805605)

Комментарий исходника

```
Rebuilds the graph using the current cluster configuration.
```

<a id="sym-805623"></a>

## UDisplayClusterConfiguratorGraph::TickNodePositions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 46 · prototype

```
void UDisplayClusterConfiguratorGraph::TickNodePositions()
```

[Разбор связанной реализации](symbols-0806.md#sym-805606)

Комментарий исходника

```
Allows each node on the graph to reposition itself during a tick.
```

<a id="sym-805624"></a>

## UDisplayClusterConfiguratorGraph::RefreshNodePositions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 49 · prototype

```
void UDisplayClusterConfiguratorGraph::RefreshNodePositions()
```

[Разбор связанной реализации](symbols-0806.md#sym-805608)

Комментарий исходника

```
Recomputes the global positions of all graph nodes.
```

<a id="sym-805625"></a>

## UDisplayClusterConfiguratorGraph::GetNodeFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 52 · prototype

```
UDisplayClusterConfiguratorBaseNode * UDisplayClusterConfiguratorGraph::GetNodeFromObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0806.md#sym-805610)

Комментарий исходника

```
Gets the graph node that contains the specified object.
```

<a id="sym-805626"></a>

## UDisplayClusterConfiguratorGraph::GetRootNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 55 · prototype

```
UDisplayClusterConfiguratorCanvasNode * UDisplayClusterConfiguratorGraph::GetRootNode() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805611)

Комментарий исходника

```
@return The root canvas node of the graph.
```

<a id="sym-805627"></a>

## UDisplayClusterConfiguratorGraph::ForEachGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 58 · prototype

```
void UDisplayClusterConfiguratorGraph::ForEachGraphNode(TFunction<void (UDisplayClusterConfiguratorBaseNode * Node)> Predicate)
```

[Разбор связанной реализации](symbols-0806.md#sym-805612)

Комментарий исходника

```
Iterates over all nodes in the graph through the node hierarchy and applies the specified predicate.
```

<a id="sym-805628"></a>

## UDisplayClusterConfiguratorGraph::ForEachChildNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 61 · prototype

```
void UDisplayClusterConfiguratorGraph::ForEachChildNode(UDisplayClusterConfiguratorBaseNode * Node,TFunction<void (UDisplayClusterConfiguratorBaseNode * Node)> Predicate)
```

[Разбор связанной реализации](symbols-0806.md#sym-805613)

Комментарий исходника

```
Iterates over the child nodes of the specified node and applies the specified predicate.
```

<a id="sym-805629"></a>

## UDisplayClusterConfiguratorGraph::GetToolkit

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 64 · function

```
TWeakPtr<FDisplayClusterConfiguratorBlueprintEditor> UDisplayClusterConfiguratorGraph::GetToolkit() const
```

AST · строки 64–64

```
64 Возвращает ToolkitPtr
```

<a id="sym-805630"></a>

## UDisplayClusterConfiguratorGraph::BuildCanvasNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 67 · prototype

```
UDisplayClusterConfiguratorCanvasNode * UDisplayClusterConfiguratorGraph::BuildCanvasNode(UDisplayClusterConfigurationCluster * ClusterConfig)
```

[Разбор связанной реализации](symbols-0806.md#sym-805614)

<a id="sym-805631"></a>

## UDisplayClusterConfiguratorGraph::BuildHostNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 68 · prototype

```
UDisplayClusterConfiguratorHostNode * UDisplayClusterConfiguratorGraph::BuildHostNode(UDisplayClusterConfiguratorBaseNode * ParentNode,FString NodeName,int32 NodeIndex,UDisplayClusterConfigurationHostDisplayData * HostDisplayData)
```

[Разбор связанной реализации](symbols-0806.md#sym-805615)

<a id="sym-805632"></a>

## UDisplayClusterConfiguratorGraph::BuildWindowNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 69 · prototype

```
UDisplayClusterConfiguratorWindowNode * UDisplayClusterConfiguratorGraph::BuildWindowNode(UDisplayClusterConfiguratorBaseNode * ParentNode,FString NodeName,int32 NodeIndex,UDisplayClusterConfigurationClusterNode * ClusterNodeConfig)
```

[Разбор связанной реализации](symbols-0806.md#sym-805616)

<a id="sym-805633"></a>

## UDisplayClusterConfiguratorGraph::BuildViewportNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraph.h, строка 70 · prototype

```
UDisplayClusterConfiguratorViewportNode * UDisplayClusterConfiguratorGraph::BuildViewportNode(UDisplayClusterConfiguratorBaseNode * ParentNode,FString NodeName,int32 NodeIndex,UDisplayClusterConfigurationViewport * ViewportConfig)
```

[Разбор связанной реализации](symbols-0806.md#sym-805617)

<a id="sym-805634"></a>

## FDisplayClusterConfiguratorSchemaAction_NewNode::FDisplayClusterConfiguratorSchemaAction_NewNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraphSchema.cpp, строка 15 · function

```
FDisplayClusterConfiguratorSchemaAction_NewNode::FDisplayClusterConfiguratorSchemaAction_NewNode()
```

AST · строки 15–19

```
15 Инициализирует — : FEdGraphSchemaAction(), ItemType(EClusterItemType::ClusterNode), PresetSize(FVector2f::ZeroVector)
19 Пустое тело функции.
```

<a id="sym-805635"></a>

## FDisplayClusterConfiguratorSchemaAction_NewNode::FDisplayClusterConfiguratorSchemaAction_NewNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraphSchema.cpp, строка 21 · function

```
FDisplayClusterConfiguratorSchemaAction_NewNode::FDisplayClusterConfiguratorSchemaAction_NewNode(EClusterItemType InItemType,const UE::Slate::FDeprecateVector2DParameter & InPresetSize,FText InDescription,FText InTooltip)
```

AST · строки 21–25

```
21 Инициализирует — : FEdGraphSchemaAction(LOCTEXT("NewNodeActionCategory", "nDisplay"), MoveTemp(InDescription), MoveTemp(InTooltip), 0), ItemType(InItemType), PresetSize(InPresetSize)
25 Пустое тело функции.
```

<a id="sym-805636"></a>

## FDisplayClusterConfiguratorSchemaAction_NewNode::PerformAction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraphSchema.cpp, строка 27 · function

```
UEdGraphNode * FDisplayClusterConfiguratorSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 27–57

```
29 Объявляет — const UDisplayClusterConfiguratorGraph* ClusterGraph = CastChecked<UDisplayClusterConfiguratorGraph>(ParentGraph);
30 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ClusterGraph->GetToolkit().Pin();
31 Объявляет — UDisplayClusterConfigurationCluster* Cluster = Toolkit->GetEditorData()->Cluster;
33 Объявляет — TSharedPtr<FScopedTransaction> Transaction;
34 Объявляет — UObject* CreatedObject = nullptr;
35 Объявляет — FDisplayClusterConfigurationRectangle PresetRect = FDisplayClusterConfigurationRectangle(0, 0, PresetSize.X, PresetSize.Y);
36 Выбор ветви — switch (ItemType)
38   Ветка EClusterItemType::ClusterNode
39     Записывает в CreatedObject значение UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog(Toolkit.ToSharedRef(), Cluster, PresetRect, Transaction)
40     Выходит из ближайшего цикла или switch — break;
42   Ветка EClusterItemType::Viewport
43     Записывает в CreatedObject значение UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog(Toolkit.ToSharedRef(), nullptr, PresetRect, Transaction)
44     Выходит из ближайшего цикла или switch — break;
47 Если (CreatedObject)
49   Вызывает Toolkit->GetEditorData()->MarkPackageDirty()
50   Вызывает Toolkit->ClusterChanged()
53 Вызывает Transaction.Reset()
56 Возвращает nullptr
```

<a id="sym-805637"></a>

## UDisplayClusterConfiguratorGraphSchema::GetGraphContextActions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraphSchema.cpp, строка 59 · function

```
void UDisplayClusterConfiguratorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 59–82

```
61 Объявляет — const FVector2f PresetSize = UE::Slate::CastToVector2f(FDisplayClusterConfiguratorPresetSize::CommonPresets[FDisplayClusterConfiguratorPresetSize::DefaultPreset].Size);
65 Объявляет — FText Desc = LOCTEXT("NewClusterNode_Desc", "New Cluster Node");
66 Объявляет — FText Tooltip = LOCTEXT("NewClusterNode_Tooltip", "Add a new cluster node");
68 Объявляет — TSharedPtr<FDisplayClusterConfiguratorSchemaAction_NewNode> NewClusterNodeAction = TSharedPtr<FDisplayClusterConfiguratorSchemaAction_NewNode>(new FDisplayClusterConfiguratorSchemaAction_NewNode(EClusterItemType::ClusterNode, PresetSize, Desc, Tooltip));
69 Вызывает ContextMenuBuilder.AddAction(NewClusterNodeAction)
73 Объявляет — const UDisplayClusterConfiguratorGraph* ClusterGraph = CastChecked<UDisplayClusterConfiguratorGraph>(ContextMenuBuilder.CurrentGraph);
74 Если (UE::DisplayClusterConfiguratorClusterEditorUtils::CanAddNewViewportToToolkit(ClusterGraph->GetToolkit()))
76   Объявляет — FText Desc = LOCTEXT("NewViewport_Desc", "New Viewport");
77   Объявляет — FText Tooltip = LOCTEXT("NewViewport_Tooltip", "Add a new viewport");
79   Объявляет — TSharedPtr<FDisplayClusterConfiguratorSchemaAction_NewNode> NewViewportAction = TSharedPtr<FDisplayClusterConfiguratorSchemaAction_NewNode>(new FDisplayClusterConfiguratorSchemaAction_NewNode(EClusterItemType::Viewport, PresetSize, Desc, Tooltip));
80   Вызывает ContextMenuBuilder.AddAction(NewViewportAction)
```

<a id="sym-805638"></a>

## FDisplayClusterConfiguratorSchemaAction_NewNode::FDisplayClusterConfiguratorSchemaAction_NewNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraphSchema.h, строка 27 · prototype

```
FDisplayClusterConfiguratorSchemaAction_NewNode::FDisplayClusterConfiguratorSchemaAction_NewNode()
```

[Разбор связанной реализации](symbols-0806.md#sym-805634)

<a id="sym-805639"></a>

## FDisplayClusterConfiguratorSchemaAction_NewNode::FDisplayClusterConfiguratorSchemaAction_NewNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraphSchema.h, строка 28 · prototype

```
FDisplayClusterConfiguratorSchemaAction_NewNode::FDisplayClusterConfiguratorSchemaAction_NewNode(EClusterItemType InItemType,const UE::Slate::FDeprecateVector2DParameter & InPresetSize,FText InDescription,FText InTooltip)
```

[Разбор связанной реализации](symbols-0806.md#sym-805635)

<a id="sym-805640"></a>

## FDisplayClusterConfiguratorSchemaAction_NewNode::PerformAction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraphSchema.h, строка 31 · prototype

```
UEdGraphNode * FDisplayClusterConfiguratorSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0806.md#sym-805636)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction Interface
```

<a id="sym-805641"></a>

## UDisplayClusterConfiguratorGraphSchema::GetGraphContextActions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorGraphSchema.h, строка 50 · prototype

```
void UDisplayClusterConfiguratorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805637)

<a id="sym-805642"></a>

## FDisplayClusterConfiguratorOutputMappingCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorOutputMappingCommands.cpp, строка 8 · function

```
void FDisplayClusterConfiguratorOutputMappingCommands::RegisterCommands()
```

AST · строки 8–33

```
10 Вызывает UI_COMMAND(ShowWindowInfo, "Info Bar", "Shows the information bar on cluster nodes", EUserInterfaceActionType::RadioButton, FInputChord())
11 Вызывает UI_COMMAND(ShowWindowCorner, "Corner", "Shows only the corner nub on cluster nodes", EUserInterfaceActionType::RadioButton, FInputChord())
12 Вызывает UI_COMMAND(ShowWindowNone, "None", "Hides both the information bar and corner nub on cluster nodes", EUserInterfaceActionType::RadioButton, FInputChord())
13 Вызывает UI_COMMAND(ToggleOutsideViewports, "Show Viewports outside the Window", "Toggles displaying viewports that are entirely outside a cluster node", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::R))
14 Вызывает UI_COMMAND(ToggleClusterItemOverlap, "Allow Cluster Item Overlap", "Enables or disables allowing cluster items to overlap when being manipulated", EUserInterfaceActionType::ToggleButton, FInputChord())
15 Вызывает UI_COMMAND(ToggleLockClusterNodesInHosts, "Keep Cluster Nodes inside Hosts", "Prevents cluster nodes from being moved outside of hosts when being manipulated", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(ToggleTintViewports, "Tint Selected Viewports", "Toggles tinting selected viewports orange to better indicate that they are selected", EUserInterfaceActionType::ToggleButton, FInputChord())
17 Вызывает UI_COMMAND(ZoomToFit, "Zoom To Fit", "Zoom To Fit In Graph", EUserInterfaceActionType::Button, FInputChord(EKeys::Z))
19 Вызывает UI_COMMAND(BrowseDocumentation, "Documentation", "Opens the documentation reference documentation", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(ToggleAdjacentEdgeSnapping, "Toggle Adjacent Edge Snapping", "Enables or disables snapping adjacent viewport edges together", EUserInterfaceActionType::ToggleButton, FInputChord())
22 Вызывает UI_COMMAND(ToggleSameEdgeSnapping, "Toggle Same Edge Snapping", "Enables or disables snapping equivalent viewport edges together", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND(FillParentNode, "Fill Parent", "Resizes and positions this node to fill its parent", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Shift))
25 Вызывает UI_COMMAND(SizeToChildNodes, "Size to Children", "Resizes this node to completely wrap its children", EUserInterfaceActionType::Button, FInputChord(EKeys::C, EModifierKey::Shift))
27 Вызывает UI_COMMAND(RotateViewport90CW, "Rotate 90\u00b0 Clockwise", "Rotates this viewport clockwise by 90 degrees", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(RotateViewport90CCW, "Rotate 90\u00b0 Counter Clockwise", "Rotates this viewport counter-clockwise by 90 degrees", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(RotateViewport180, "Rotate 180\u00b0", "Rotates this viewport by 180 degrees", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(FlipViewportHorizontal, "Flip Horizontal", "Flips this viewport horizontally", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(FlipViewportVertical, "Flip Vertical", "Flips this viewport vertically", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(ResetViewportTransform, "Reset Transform", "Resets the viewport's transform", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-805643"></a>

## FDisplayClusterConfiguratorOutputMappingCommands::FDisplayClusterConfiguratorOutputMappingCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorOutputMappingCommands.h, строка 14 · function

```
FDisplayClusterConfiguratorOutputMappingCommands::FDisplayClusterConfiguratorOutputMappingCommands()
```

AST · строки 14–17

```
15 Инициализирует — : TCommands<FDisplayClusterConfiguratorOutputMappingCommands>(TEXT("DisplayClusterConfigurator.OutputMapping"), NSLOCTEXT("Contexts", "DisplayClusterConfiguratorOutputMapping", "Display Cluster Configurator Output Mapping"), NAME_None, FDisplayClusterConfiguratorStyle::Get().GetStyleSetName())
17 Пустое тело функции.
```

<a id="sym-805644"></a>

## FDisplayClusterConfiguratorOutputMappingCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorOutputMappingCommands.h, строка 19 · prototype

```
void FDisplayClusterConfiguratorOutputMappingCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0806.md#sym-805642)

<a id="sym-805645"></a>

## FDisplayClusterConfiguratorViewOutputMapping::FDisplayClusterConfiguratorViewOutputMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 22 · function

```
FDisplayClusterConfiguratorViewOutputMapping::FDisplayClusterConfiguratorViewOutputMapping(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 22–33

```
23 Инициализирует — : ToolkitPtr(InToolkit)
26 Объявляет — FName UniqueGraphName = MakeUniqueObjectName(GetTransientPackage(), UWorld::StaticClass(), FName(*(LOCTEXT("DisplayClusterConfiguratorGraph", "Graph").ToString())));
27 Записывает в GraphObj значение TStrongObjectPtr<UDisplayClusterConfiguratorGraph>(NewObject< UDisplayClusterConfiguratorGraph >(GetTransientPackage(), UniqueGraphName, RF_Transactional))
28 Записывает в GraphObj->Schema значение UDisplayClusterConfiguratorGraphSchema::StaticClass()
29 Вызывает GraphObj->Initialize(InToolkit)
31 Вызывает LoadSettings()
32 Вызывает BindCommands()
```

<a id="sym-805646"></a>

## FDisplayClusterConfiguratorViewOutputMapping::~FDisplayClusterConfiguratorViewOutputMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 35 · function

```
FDisplayClusterConfiguratorViewOutputMapping::~FDisplayClusterConfiguratorViewOutputMapping()
```

Передаёт управление SaveSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает SaveSettings()
```

<a id="sym-805647"></a>

## FDisplayClusterConfiguratorViewOutputMapping::CreateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 40 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewOutputMapping::CreateWidget()
```

AST · строки 40–52

```
42 Если (!ViewOutputMapping.IsValid())
44   Записывает в GraphEditor значение SNew(SDisplayClusterConfiguratorGraphEditor, ToolkitPtr.Pin().ToSharedRef(), SharedThis(this)) .GraphToEdit(GraphObj.Get())
47   Вызывает SAssignNew(ViewOutputMapping, SDisplayClusterConfiguratorViewOutputMapping, ToolkitPtr.Pin().ToSharedRef(), GraphEditor.ToSharedRef(), SharedThis(this)) .AdditionalCommands(CommandList)
51 Возвращает ViewOutputMapping.ToSharedRef()
```

<a id="sym-805648"></a>

## FDisplayClusterConfiguratorViewOutputMapping::GetWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 54 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewOutputMapping::GetWidget()
```

Возвращает результат ViewOutputMapping.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает ViewOutputMapping.ToSharedRef()
```

<a id="sym-805649"></a>

## FDisplayClusterConfiguratorViewOutputMapping::SetEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 59 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::SetEnabled(bool bInEnabled)
```

AST · строки 59–65

```
61 Если (GraphEditor.IsValid())
63   Вызывает GraphEditor->SetEnabled(bInEnabled)
```

<a id="sym-805650"></a>

## FDisplayClusterConfiguratorViewOutputMapping::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 67 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::Cleanup()
```

AST · строки 67–73

```
69 Если (GraphObj.IsValid())
71   Вызывает GraphObj->Cleanup()
```

<a id="sym-805651"></a>

## FDisplayClusterConfiguratorViewOutputMapping::RegisterOnOutputMappingBuilt

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 75 · function

```
FDelegateHandle FDisplayClusterConfiguratorViewOutputMapping::RegisterOnOutputMappingBuilt(const FOnOutputMappingBuiltDelegate & Delegate)
```

Возвращает результат OnOutputMappingBuilt.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает OnOutputMappingBuilt.Add(Delegate)
```

<a id="sym-805652"></a>

## FDisplayClusterConfiguratorViewOutputMapping::UnregisterOnOutputMappingBuilt

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 80 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::UnregisterOnOutputMappingBuilt(FDelegateHandle DelegateHandle)
```

Передаёт управление OnOutputMappingBuilt.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает OnOutputMappingBuilt.Remove(DelegateHandle)
```

<a id="sym-805653"></a>

## FDisplayClusterConfiguratorViewOutputMapping::FindAndSelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 85 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::FindAndSelectObjects(const TArray<UObject * > & ObjectsToSelect)
```

AST · строки 85–91

```
87 Если (GraphEditor.IsValid())
89   Вызывает GraphEditor->FindAndSelectObjects(ObjectsToSelect)
```

<a id="sym-805654"></a>

## FDisplayClusterConfiguratorViewOutputMapping::JumpToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 93 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::JumpToObject(UObject * InObject)
```

AST · строки 93–99

```
95 Если (GraphEditor.IsValid())
97   Вызывает GraphEditor->JumpToObject(InObject)
```

<a id="sym-805655"></a>

## FDisplayClusterConfiguratorViewOutputMapping::RefreshNodePositions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 101 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::RefreshNodePositions()
```

AST · строки 101–107

```
103 Если (GraphObj.IsValid())
105   Вызывает GraphObj->RefreshNodePositions()
```

<a id="sym-805656"></a>

## FDisplayClusterConfiguratorViewOutputMapping::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 109 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::BindCommands()
```

AST · строки 109–140

```
111 Записывает в CommandList значение MakeShareable(new FUICommandList)
113 Объявляет — const FDisplayClusterConfiguratorOutputMappingCommands& Commands = FDisplayClusterConfiguratorOutputMappingCommands::Get();
115 Вызывает CommandList->MapAction( Commands.ShowWindowInfo, FExecuteAction::CreateLambda([this]() { OutputMappingSettings.bShowWindowInfo = true; OutputMappingSettings.bShowWindowCornerImage = true; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return OutputMappingSettings.bShowWindowInfo && OutputMappingSettings.bShowWindowCornerImage; }))
121 Вызывает CommandList->MapAction( Commands.ShowWindowCorner, FExecuteAction::CreateLambda([this]() { OutputMappingSettings.bShowWindowInfo = false; OutputMappingSettings.bShowWindowCornerImage = true; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return !OutputMappingSettings.bShowWindowInfo && OutputMappingSettings.bShowWindowCornerImage; }))
127 Вызывает CommandList->MapAction( Commands.ShowWindowNone, FExecuteAction::CreateLambda([this]() { OutputMappingSettings.bShowWindowInfo = false; OutputMappingSettings.bShowWindowCornerImage = false; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return !OutputMappingSettings.bShowWindowInfo && !OutputMappingSettings.bShowWindowCornerImage; }))
133 Вызывает MAP_TOGGLE_COMMAND(Commands.ToggleOutsideViewports, OutputMappingSettings.bShowOutsideViewports)
134 Вызывает MAP_TOGGLE_COMMAND(Commands.ToggleClusterItemOverlap, OutputMappingSettings.bAllowClusterItemOverlap)
135 Вызывает MAP_TOGGLE_COMMAND(Commands.ToggleLockClusterNodesInHosts, OutputMappingSettings.bKeepClusterNodesInHosts)
136 Вызывает MAP_TOGGLE_COMMAND(Commands.ToggleTintViewports, OutputMappingSettings.bTintSelectedViewports)
138 Вызывает MAP_TOGGLE_COMMAND(Commands.ToggleAdjacentEdgeSnapping, NodeAlignmentSettings.bSnapAdjacentEdges)
139 Вызывает MAP_TOGGLE_COMMAND(Commands.ToggleSameEdgeSnapping, NodeAlignmentSettings.bSnapSameEdges)
```

<a id="sym-805657"></a>

## FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 117 · function

```
FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0102()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Записывает в OutputMappingSettings.bShowWindowInfo значение true
117 Записывает в OutputMappingSettings.bShowWindowCornerImage значение true
```

<a id="sym-805658"></a>

## FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 119 · function

```
FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0202()
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Возвращает OutputMappingSettings.bShowWindowInfo && OutputMappingSettings.bShowWindowCornerImage
```

<a id="sym-805659"></a>

## FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 123 · function

```
FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0302()
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [this]
123 Записывает в OutputMappingSettings.bShowWindowInfo значение false
123 Записывает в OutputMappingSettings.bShowWindowCornerImage значение true
```

<a id="sym-805660"></a>

## FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 125 · function

```
FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0402()
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [this]
125 Возвращает !OutputMappingSettings.bShowWindowInfo && OutputMappingSettings.bShowWindowCornerImage
```

<a id="sym-805661"></a>

## FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0502

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 129 · function

```
FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0502()
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [this]
129 Записывает в OutputMappingSettings.bShowWindowInfo значение false
129 Записывает в OutputMappingSettings.bShowWindowCornerImage значение false
```

<a id="sym-805662"></a>

## FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0602

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 131 · function

```
FDisplayClusterConfiguratorViewOutputMapping::BindCommands::__anon8581375d0602()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Возвращает !OutputMappingSettings.bShowWindowInfo && !OutputMappingSettings.bShowWindowCornerImage
```

<a id="sym-805663"></a>

## FDisplayClusterConfiguratorViewOutputMapping::LoadSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 142 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::LoadSettings()
```

AST · строки 142–165

```
144 Вызывает LOAD_SETTING(Bool, OutputMappingSettings.bShowRuler)
145 Вызывает LOAD_SETTING(Bool, OutputMappingSettings.bShowWindowInfo)
146 Вызывает LOAD_SETTING(Bool, OutputMappingSettings.bShowWindowCornerImage)
147 Вызывает LOAD_SETTING(Bool, OutputMappingSettings.bShowOutsideViewports)
148 Вызывает LOAD_SETTING(Bool, OutputMappingSettings.bAllowClusterItemOverlap)
149 Вызывает LOAD_SETTING(Bool, OutputMappingSettings.bKeepClusterNodesInHosts)
150 Вызывает LOAD_SETTING(Bool, OutputMappingSettings.bLockViewports)
151 Вызывает LOAD_SETTING(Bool, OutputMappingSettings.bLockClusterNodes)
152 Вызывает LOAD_SETTING(Bool, OutputMappingSettings.bTintSelectedViewports)
153 Вызывает LOAD_SETTING(Float, OutputMappingSettings.ViewScale)
155 Объявляет — int32 EnumSetting = 0;
156 Вызывает GConfig->GetInt(TEXT("nDisplay.OutputMapping"), TEXT("HostArrangementSettings.ArrnagementType"), EnumSetting, GEditorPerProjectIni)
157 Записывает в HostArrangementSettings.ArrangementType значение (EHostArrangementType)EnumSetting
158 Вызывает LOAD_SETTING(Float, HostArrangementSettings.WrapThreshold)
159 Вызывает LOAD_SETTING(Int, HostArrangementSettings.GridSize)
161 Вызывает LOAD_SETTING(Int, NodeAlignmentSettings.SnapProximity)
162 Вызывает LOAD_SETTING(Int, NodeAlignmentSettings.AdjacentEdgesSnapPadding)
163 Вызывает LOAD_SETTING(Bool, NodeAlignmentSettings.bSnapAdjacentEdges)
164 Вызывает LOAD_SETTING(Bool, NodeAlignmentSettings.bSnapSameEdges)
```

<a id="sym-805664"></a>

## FDisplayClusterConfiguratorViewOutputMapping::SaveSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 167 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::SaveSettings()
```

AST · строки 167–189

```
169 Вызывает SAVE_SETTING(Bool, OutputMappingSettings.bShowRuler)
170 Вызывает SAVE_SETTING(Bool, OutputMappingSettings.bShowWindowInfo)
171 Вызывает SAVE_SETTING(Bool, OutputMappingSettings.bShowWindowCornerImage)
172 Вызывает SAVE_SETTING(Bool, OutputMappingSettings.bShowOutsideViewports)
173 Вызывает SAVE_SETTING(Bool, OutputMappingSettings.bAllowClusterItemOverlap)
174 Вызывает SAVE_SETTING(Bool, OutputMappingSettings.bKeepClusterNodesInHosts)
175 Вызывает SAVE_SETTING(Bool, OutputMappingSettings.bLockViewports)
176 Вызывает SAVE_SETTING(Bool, OutputMappingSettings.bLockClusterNodes)
177 Вызывает SAVE_SETTING(Bool, OutputMappingSettings.bTintSelectedViewports)
178 Вызывает SAVE_SETTING(Float, OutputMappingSettings.ViewScale)
180 Объявляет — int32 EnumSetting = (int32)HostArrangementSettings.ArrangementType;
181 Вызывает GConfig->SetInt(TEXT("nDisplay.OutputMapping"), TEXT("HostArrangementSettings.ArrnagementType"), EnumSetting, GEditorPerProjectIni)
182 Вызывает SAVE_SETTING(Float, HostArrangementSettings.WrapThreshold)
183 Вызывает SAVE_SETTING(Int, HostArrangementSettings.GridSize)
185 Вызывает SAVE_SETTING(Int, NodeAlignmentSettings.SnapProximity)
186 Вызывает SAVE_SETTING(Int, NodeAlignmentSettings.AdjacentEdgesSnapPadding)
187 Вызывает SAVE_SETTING(Bool, NodeAlignmentSettings.bSnapAdjacentEdges)
188 Вызывает SAVE_SETTING(Bool, NodeAlignmentSettings.bSnapSameEdges)
```

<a id="sym-805665"></a>

## FDisplayClusterConfiguratorViewOutputMapping::ToggleFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 191 · function

```
void FDisplayClusterConfiguratorViewOutputMapping::ToggleFlag(bool & bFlag)
```

AST · строки 191–194

```
193 Записывает в bFlag значение !bFlag
```

<a id="sym-805666"></a>

## FDisplayClusterConfiguratorViewOutputMapping::FlagToCheckBoxState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.cpp, строка 196 · function

```
ECheckBoxState FDisplayClusterConfiguratorViewOutputMapping::FlagToCheckBoxState(bool bFlag) const
```

Выбирает возвращаемое выражение по условию bFlag. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 196–199

```
198 Возвращает bFlag ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-805667"></a>

## FDisplayClusterConfiguratorViewOutputMapping::FDisplayClusterConfiguratorViewOutputMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 20 · prototype

```
FDisplayClusterConfiguratorViewOutputMapping::FDisplayClusterConfiguratorViewOutputMapping(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0806.md#sym-805645)

<a id="sym-805668"></a>

## FDisplayClusterConfiguratorViewOutputMapping::~FDisplayClusterConfiguratorViewOutputMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 21 · prototype

```
FDisplayClusterConfiguratorViewOutputMapping::~FDisplayClusterConfiguratorViewOutputMapping()
```

[Разбор связанной реализации](symbols-0806.md#sym-805646)

<a id="sym-805669"></a>

## FDisplayClusterConfiguratorViewOutputMapping::CreateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 24 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewOutputMapping::CreateWidget()
```

[Разбор связанной реализации](symbols-0806.md#sym-805647)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorView Interface
```

<a id="sym-805670"></a>

## FDisplayClusterConfiguratorViewOutputMapping::GetWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 25 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewOutputMapping::GetWidget()
```

[Разбор связанной реализации](symbols-0806.md#sym-805648)

<a id="sym-805671"></a>

## FDisplayClusterConfiguratorViewOutputMapping::SetEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 26 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0806.md#sym-805649)

<a id="sym-805672"></a>

## FDisplayClusterConfiguratorViewOutputMapping::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 30 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::Cleanup()
```

[Разбор связанной реализации](symbols-0806.md#sym-805650)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorView Interface
```

<a id="sym-805673"></a>

## FDisplayClusterConfiguratorViewOutputMapping::GetOnOutputMappingBuiltDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 32 · function

```
FOnOutputMappingBuilt & FDisplayClusterConfiguratorViewOutputMapping::GetOnOutputMappingBuiltDelegate()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnOutputMappingBuilt
```

<a id="sym-805674"></a>

## FDisplayClusterConfiguratorViewOutputMapping::RegisterOnOutputMappingBuilt

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 33 · prototype

```
FDelegateHandle FDisplayClusterConfiguratorViewOutputMapping::RegisterOnOutputMappingBuilt(const FOnOutputMappingBuiltDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0806.md#sym-805651)

<a id="sym-805675"></a>

## FDisplayClusterConfiguratorViewOutputMapping::UnregisterOnOutputMappingBuilt

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 34 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::UnregisterOnOutputMappingBuilt(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0806.md#sym-805652)

<a id="sym-805676"></a>

## FDisplayClusterConfiguratorViewOutputMapping::GetOutputMappingSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 36 · function

```
const FOutputMappingSettings & FDisplayClusterConfiguratorViewOutputMapping::GetOutputMappingSettings() const
```

Границы Ctags · строки 36–36

```
36 Возвращает OutputMappingSettings
```

<a id="sym-805677"></a>

## FDisplayClusterConfiguratorViewOutputMapping::GetOutputMappingSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 37 · function

```
FOutputMappingSettings & FDisplayClusterConfiguratorViewOutputMapping::GetOutputMappingSettings()
```

Границы Ctags · строки 37–37

```
37 Возвращает OutputMappingSettings
```

<a id="sym-805678"></a>

## FDisplayClusterConfiguratorViewOutputMapping::GetHostArrangementSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 39 · function

```
const FHostNodeArrangementSettings & FDisplayClusterConfiguratorViewOutputMapping::GetHostArrangementSettings() const
```

Границы Ctags · строки 39–39

```
39 Возвращает HostArrangementSettings
```

<a id="sym-805679"></a>

## FDisplayClusterConfiguratorViewOutputMapping::GetHostArrangementSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 40 · function

```
FHostNodeArrangementSettings & FDisplayClusterConfiguratorViewOutputMapping::GetHostArrangementSettings()
```

Границы Ctags · строки 40–40

```
40 Возвращает HostArrangementSettings
```

<a id="sym-805680"></a>

## FDisplayClusterConfiguratorViewOutputMapping::GetNodeAlignmentSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 42 · function

```
const FNodeAlignmentSettings & FDisplayClusterConfiguratorViewOutputMapping::GetNodeAlignmentSettings() const
```

Границы Ctags · строки 42–42

```
42 Возвращает NodeAlignmentSettings
```

<a id="sym-805681"></a>

## FDisplayClusterConfiguratorViewOutputMapping::GetNodeAlignmentSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 43 · function

```
FNodeAlignmentSettings & FDisplayClusterConfiguratorViewOutputMapping::GetNodeAlignmentSettings()
```

Границы Ctags · строки 43–43

```
43 Возвращает NodeAlignmentSettings
```

<a id="sym-805682"></a>

## FDisplayClusterConfiguratorViewOutputMapping::FindAndSelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 45 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::FindAndSelectObjects(const TArray<UObject * > & ObjectsToSelect)
```

[Разбор связанной реализации](symbols-0806.md#sym-805653)

<a id="sym-805683"></a>

## FDisplayClusterConfiguratorViewOutputMapping::JumpToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 47 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::JumpToObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0806.md#sym-805654)

<a id="sym-805684"></a>

## FDisplayClusterConfiguratorViewOutputMapping::RefreshNodePositions

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 51 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::RefreshNodePositions()
```

[Разбор связанной реализации](symbols-0806.md#sym-805655)

<a id="sym-805685"></a>

## FDisplayClusterConfiguratorViewOutputMapping::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 54 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::BindCommands()
```

[Разбор связанной реализации](symbols-0806.md#sym-805656)

<a id="sym-805686"></a>

## FDisplayClusterConfiguratorViewOutputMapping::LoadSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 56 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::LoadSettings()
```

[Разбор связанной реализации](symbols-0806.md#sym-805663)

<a id="sym-805687"></a>

## FDisplayClusterConfiguratorViewOutputMapping::SaveSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 57 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::SaveSettings()
```

[Разбор связанной реализации](symbols-0806.md#sym-805664)

<a id="sym-805688"></a>

## FDisplayClusterConfiguratorViewOutputMapping::ToggleFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 59 · prototype

```
void FDisplayClusterConfiguratorViewOutputMapping::ToggleFlag(bool & bFlag)
```

[Разбор связанной реализации](symbols-0806.md#sym-805665)

<a id="sym-805689"></a>

## FDisplayClusterConfiguratorViewOutputMapping::FlagToCheckBoxState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/DisplayClusterConfiguratorViewOutputMapping.h, строка 60 · prototype

```
ECheckBoxState FDisplayClusterConfiguratorViewOutputMapping::FlagToCheckBoxState(bool bFlag) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805666)

<a id="sym-805690"></a>

## UDisplayClusterConfiguratorBaseNode::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 12 · function

```
void UDisplayClusterConfiguratorBaseNode::Initialize(const FString & InNodeName,int32 InNodeZIndex,UObject * InObject,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 12–18

```
14 Записывает в ObjectToEdit значение InObject
15 Записывает в NodeName значение InNodeName
16 Записывает в NodeZIndex значение InNodeZIndex
17 Записывает в ToolkitPtr значение InToolkit
```

<a id="sym-805691"></a>

## UDisplayClusterConfiguratorBaseNode::BeginDestroy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 20 · function

```
void UDisplayClusterConfiguratorBaseNode::BeginDestroy()
```

AST · строки 20–25

```
22 Вызывает Super::BeginDestroy()
24 Вызывает Cleanup()
```

<a id="sym-805692"></a>

## UDisplayClusterConfiguratorBaseNode::PostEditUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 28 · function

```
void UDisplayClusterConfiguratorBaseNode::PostEditUndo()
```

AST · строки 28–51

```
30 Вызывает Super::PostEditUndo()
37 Если (IsObjectValid() && ToolkitPtr.IsValid())
39   Вызывает CleanupChildrenNodes()
41   Вызывает UpdateObject()
46   Если (!IsNodeAutoPositioned())
48     Вызывает UpdateChildNodes()
```

<a id="sym-805693"></a>

## UDisplayClusterConfiguratorBaseNode::PostPlacedNewNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 54 · function

```
void UDisplayClusterConfiguratorBaseNode::PostPlacedNewNode()
```

AST · строки 54–59

```
56 Вызывает Super::PostPlacedNewNode()
58 Вызывает ReadNodeStateFromObject()
```

<a id="sym-805694"></a>

## UDisplayClusterConfiguratorBaseNode::ResizeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 61 · function

```
void UDisplayClusterConfiguratorBaseNode::ResizeNode(const FVector2f & NewSize)
```

AST · строки 61–69

```
63 Вызывает Modify()
65 Записывает в NodeHeight значение UE::LWC::FloatToIntCastChecked<int32>(NewSize.Y)
66 Записывает в NodeWidth значение UE::LWC::FloatToIntCastChecked<int32>(NewSize.X)
68 Вызывает UpdateObject()
```

<a id="sym-805695"></a>

## UDisplayClusterConfiguratorBaseNode::OnSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 71 · function

```
void UDisplayClusterConfiguratorBaseNode::OnSelection()
```

AST · строки 71–80

```
73 Объявляет — TArray<UObject*> SelectedObjects;
74 Если (UObject* Object = GetObject())
76   Вызывает SelectedObjects.Add(Object)
79 Вызывает ToolkitPtr.Pin()->SelectObjects(SelectedObjects)
```

<a id="sym-805696"></a>

## UDisplayClusterConfiguratorBaseNode::IsSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 82 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsSelected()
```

AST · строки 82–99

```
84 Объявляет — const TArray<UObject*>& SelectedObjects = ToolkitPtr.Pin()->GetSelectedObjects();
86 Объявляет — UObject* const* SelectedObject = SelectedObjects.FindByPredicate([this](const UObject* InObject) { return InObject == GetObject(); });
91 Если (SelectedObject != nullptr)
93   Объявляет — UObject* Obj = *SelectedObject;
95   Возвращает Obj != nullptr
98 Возвращает false
```

<a id="sym-805697"></a>

## UDisplayClusterConfiguratorBaseNode::IsSelected::__anonc0aedcd70102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 87 · function

```
UDisplayClusterConfiguratorBaseNode::IsSelected::__anonc0aedcd70102(const UObject* InObject)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [this]
88 Возвращает InObject == GetObject()
```

<a id="sym-805698"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 101 · function

```
const FString & UDisplayClusterConfiguratorBaseNode::GetNodeName() const
```

Границы Ctags · строки 101–104

```
103 Возвращает NodeName
```

<a id="sym-805699"></a>

## UDisplayClusterConfiguratorBaseNode::SetParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 106 · function

```
void UDisplayClusterConfiguratorBaseNode::SetParent(UDisplayClusterConfiguratorBaseNode * InParent)
```

Выполняет присваивание Parent из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в Parent значение InParent
```

<a id="sym-805700"></a>

## UDisplayClusterConfiguratorBaseNode::GetParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 111 · function

```
UDisplayClusterConfiguratorBaseNode * UDisplayClusterConfiguratorBaseNode::GetParent() const
```

AST · строки 111–119

```
113 Если (Parent.IsValid())
115   Возвращает Parent.Get()
118 Возвращает nullptr
```

<a id="sym-805701"></a>

## UDisplayClusterConfiguratorBaseNode::AddChild

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 121 · function

```
void UDisplayClusterConfiguratorBaseNode::AddChild(UDisplayClusterConfiguratorBaseNode * InChild)
```

AST · строки 121–125

```
123 Вызывает InChild->SetParent(this)
124 Вызывает Children.Add(InChild)
```

<a id="sym-805702"></a>

## UDisplayClusterConfiguratorBaseNode::GetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 127 · function

```
const TArray<UDisplayClusterConfiguratorBaseNode * > & UDisplayClusterConfiguratorBaseNode::GetChildren() const
```

Границы Ctags · строки 127–130

```
129 Возвращает Children
```

<a id="sym-805703"></a>

## UDisplayClusterConfiguratorBaseNode::TransformPointToLocal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 132 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::TransformPointToLocal(FVector2D GlobalPosition) const
```

AST · строки 132–137

```
134 Объявляет — const FVector2D ParentPosition = Parent.IsValid() ? Parent->GetNodePosition() + Parent->GetTranslationOffset() : FVector2D::ZeroVector;
135 Объявляет — const float ViewScale = GetViewScale();
136 Возвращает (GlobalPosition - ParentPosition) / ViewScale
```

<a id="sym-805704"></a>

## UDisplayClusterConfiguratorBaseNode::TransformPointToGlobal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 139 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::TransformPointToGlobal(FVector2D LocalPosition) const
```

AST · строки 139–144

```
141 Объявляет — FVector2D ParentPosition = Parent.IsValid() ? Parent->GetNodePosition() + Parent->GetTranslationOffset() : FVector2D::ZeroVector;
142 Объявляет — const float ViewScale = GetViewScale();
143 Возвращает LocalPosition * ViewScale + ParentPosition
```

<a id="sym-805705"></a>

## UDisplayClusterConfiguratorBaseNode::TransformSizeToLocal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 146 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::TransformSizeToLocal(FVector2D GlobalSize) const
```

AST · строки 146–150

```
148 Объявляет — const float ViewScale = GetViewScale();
149 Возвращает GlobalSize / ViewScale
```

<a id="sym-805706"></a>

## UDisplayClusterConfiguratorBaseNode::TransformSizeToGlobal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 152 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::TransformSizeToGlobal(FVector2D LocalSize) const
```

AST · строки 152–156

```
154 Объявляет — const float ViewScale = GetViewScale();
155 Возвращает LocalSize * ViewScale
```

<a id="sym-805707"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 158 · function

```
FBox2D UDisplayClusterConfiguratorBaseNode::GetNodeBounds(bool bAsParent) const
```

AST · строки 158–163

```
160 Объявляет — FVector2D Min = FVector2D(NodePosX, NodePosY);
161 Объявляет — FVector2D Max = Min + FVector2D(NodeWidth, NodeHeight);
162 Возвращает FBox2D(Min, Max)
```

<a id="sym-805708"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 165 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::GetNodePosition() const
```

Возвращает результат FVector2D с аргументами NodePosX, NodePosY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает FVector2D(NodePosX, NodePosY)
```

<a id="sym-805709"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeLocalPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 170 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::GetNodeLocalPosition() const
```

AST · строки 170–173

```
172 Возвращает TransformPointToLocal(GetNodePosition())
```

<a id="sym-805710"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 175 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::GetNodeSize() const
```

Возвращает результат FVector2D с аргументами NodeWidth, NodeHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает FVector2D(NodeWidth, NodeHeight)
```

<a id="sym-805711"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeLocalSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 180 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::GetNodeLocalSize() const
```

AST · строки 180–183

```
182 Возвращает TransformSizeToLocal(GetNodeSize())
```

<a id="sym-805712"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeAlignmentAnchors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 185 · function

```
FNodeAlignmentAnchors UDisplayClusterConfiguratorBaseNode::GetNodeAlignmentAnchors(bool bAsParent) const
```

AST · строки 185–199

```
187 Объявляет — FNodeAlignmentAnchors Anchors;
189 Объявляет — const FVector2D NodePos = GetNodePosition();
190 Объявляет — const FVector2D NodeExtent = 0.5f * GetNodeSize();
192 Записывает в Anchors.Center значение NodePos + NodeExtent
193 Записывает в Anchors.Top значение Anchors.Center - FVector2D(0, NodeExtent.Y)
194 Записывает в Anchors.Bottom значение Anchors.Center + FVector2D(0, NodeExtent.Y)
195 Записывает в Anchors.Left значение Anchors.Center - FVector2D(NodeExtent.X, 0)
196 Записывает в Anchors.Right значение Anchors.Center + FVector2D(NodeExtent.X, 0)
198 Возвращает Anchors
```

<a id="sym-805713"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 201 · function

```
int32 UDisplayClusterConfiguratorBaseNode::GetNodeLayer(const TSet<UObject * > & SelectionSet,bool bIncludeZIndex) const
```

AST · строки 201–225

```
203 Объявляет — int32 ZIndex = 0;
204 Если (bIncludeZIndex)
207   Записывает в ZIndex значение FMath::Min(NodeZIndex * DisplayClusterConfiguratorGraphLayers::ZIndexSize, DisplayClusterConfiguratorGraphLayers::LayerSize - DisplayClusterConfiguratorGraphLayers::ZIndexSize)
210 Объявляет — bool bIsSelected = SelectionSet.Contains(this);
212 Если (Parent.IsValid())
214   Объявляет — int32 LayerIndex = Parent->GetNodeLayer(SelectionSet, false) + DisplayClusterConfiguratorGraphLayers::LayerSize + ZIndex;
216   Если (bIsSelected && LayerIndex < DisplayClusterConfiguratorGraphLayers::SelectedLayerIndex)
218     Обновляет LayerIndex операцией += с DisplayClusterConfiguratorGraphLayers::SelectedLayerIndex
221   Возвращает LayerIndex
224 Возвращает bIsSelected ? DisplayClusterConfiguratorGraphLayers::SelectedLayerIndex + ZIndex : DisplayClusterConfiguratorGraphLayers::BaseLayerIndex + ZIndex
```

<a id="sym-805714"></a>

## UDisplayClusterConfiguratorBaseNode::GetAuxiliaryLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 227 · function

```
int32 UDisplayClusterConfiguratorBaseNode::GetAuxiliaryLayer(const TSet<UObject * > & SelectionSet) const
```

AST · строки 227–248

```
229 Объявляет — bool bIsChildSelected = false;
230 Перебор — for (UDisplayClusterConfiguratorBaseNode* Child : Children)
232   Если (SelectionSet.Contains(Child))
234     Записывает в bIsChildSelected значение true
235     Выходит из ближайшего цикла или switch — break;
239 Объявляет — int32 LayerIndex = GetNodeLayer(SelectionSet);
240 Объявляет — int32 AuxLayerIndex = DisplayClusterConfiguratorGraphLayers::AuxiliaryLayerIndex;
242 Если (LayerIndex >= DisplayClusterConfiguratorGraphLayers::SelectedLayerIndex || bIsChildSelected)
244   Обновляет AuxLayerIndex операцией += с DisplayClusterConfiguratorGraphLayers::SelectedLayerIndex
247 Возвращает AuxLayerIndex
```

<a id="sym-805715"></a>

## UDisplayClusterConfiguratorBaseNode::FillParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 250 · function

```
void UDisplayClusterConfiguratorBaseNode::FillParent(bool bRepositionNode)
```

AST · строки 250–279

```
252 Если (Parent.IsValid())
254   Объявляет — const FBox2D ParentBounds = Parent->GetNodeBounds(true);
255   Объявляет — const FVector2D ParentSize = ParentBounds.GetSize();
257   Вызывает Modify()
259   Записывает в NodeWidth значение ParentSize.X
260   Записывает в NodeHeight значение ParentSize.Y
262   Если (bRepositionNode)
264     Записывает в NodePosX значение ParentBounds.Min.X
265     Записывает в NodePosY значение ParentBounds.Min.Y
270     Перебор — for (UDisplayClusterConfiguratorBaseNode* Child : Children)
272       Вызывает Child->Modify()
273       Вызывает Child->UpdateObject()
277   Вызывает UpdateObject()
```

<a id="sym-805716"></a>

## UDisplayClusterConfiguratorBaseNode::SizeToChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 281 · function

```
void UDisplayClusterConfiguratorBaseNode::SizeToChildren(bool bRepositionNode)
```

AST · строки 281–308

```
283 Объявляет — const FBox2D ChildBounds = GetChildBounds();
284 Если (ChildBounds.bIsValid)
286   Вызывает Modify()
288   Записывает в NodeWidth значение ChildBounds.GetSize().X
289   Записывает в NodeHeight значение ChildBounds.GetSize().Y
291   Если (bRepositionNode)
293     Записывает в NodePosX значение ChildBounds.Min.X
294     Записывает в NodePosY значение ChildBounds.Min.Y
299     Перебор — for (UDisplayClusterConfiguratorBaseNode* Child : Children)
301       Вызывает Child->Modify()
302       Вызывает Child->UpdateObject()
306   Вызывает UpdateObject()
```

<a id="sym-805717"></a>

## UDisplayClusterConfiguratorBaseNode::GetChildBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 310 · function

```
FBox2D UDisplayClusterConfiguratorBaseNode::GetChildBounds() const
```

AST · строки 310–326

```
312 Объявляет — FBox2D ChildBounds;
313 Вызывает ChildBounds.Init()
315 Перебор — for (const UDisplayClusterConfiguratorBaseNode* ChildNode : Children)
319   Если (!ChildNode->GetNodeSize().IsZero())
321     Обновляет ChildBounds операцией += с ChildNode->GetNodeBounds()
325 Возвращает ChildBounds
```

<a id="sym-805718"></a>

## UDisplayClusterConfiguratorBaseNode::GetDescendentBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 328 · function

```
FBox2D UDisplayClusterConfiguratorBaseNode::GetDescendentBounds() const
```

AST · строки 328–347

```
331 Объявляет — FBox2D ChildBounds;
332 Вызывает ChildBounds.Init()
334 Перебор — for (const UDisplayClusterConfiguratorBaseNode* ChildNode : Children)
338   Если (!ChildNode->GetNodeSize().IsZero())
340     Обновляет ChildBounds операцией += с ChildNode->GetNodeBounds()
343   Обновляет ChildBounds операцией += с ChildNode->GetDescendentBounds()
346 Возвращает ChildBounds
```

<a id="sym-805719"></a>

## UDisplayClusterConfiguratorBaseNode::IsOutsideParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 349 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsOutsideParent() const
```

AST · строки 349–373

```
351 Если (Parent.IsValid())
353   Объявляет — FBox2D Bounds = GetNodeBounds();
354   Объявляет — FBox2D ParentBounds = Parent->GetNodeBounds();
356   Если (ParentBounds.GetSize().IsZero())
358     Возвращает false
361   Если (Bounds.Min.X > ParentBounds.Max.X || Bounds.Min.Y > ParentBounds.Max.Y)
363     Возвращает true
366   Если (Bounds.Max.X < ParentBounds.Min.X || Bounds.Max.Y < ParentBounds.Min.Y)
368     Возвращает true
372 Возвращает false
```

<a id="sym-805720"></a>

## UDisplayClusterConfiguratorBaseNode::IsOutsideParentBoundary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 375 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsOutsideParentBoundary() const
```

AST · строки 375–399

```
377 Если (Parent.IsValid())
379   Объявляет — FBox2D Bounds = GetNodeBounds();
380   Объявляет — FBox2D ParentBounds = Parent->GetNodeBounds();
382   Если (ParentBounds.GetSize().IsZero())
384     Возвращает false
387   Если (Bounds.Min.X < ParentBounds.Min.X || Bounds.Min.Y < ParentBounds.Min.Y)
389     Возвращает true
392   Если (Bounds.Max.X > ParentBounds.Max.X || Bounds.Max.Y > ParentBounds.Max.Y)
394     Возвращает true
398 Возвращает false
```

<a id="sym-805721"></a>

## UDisplayClusterConfiguratorBaseNode::UpdateChildNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 401 · function

```
void UDisplayClusterConfiguratorBaseNode::UpdateChildNodes()
```

AST · строки 401–409

```
403 Вызывает CleanupChildrenNodes()
405 Перебор — for (UDisplayClusterConfiguratorBaseNode* ChildNode : Children)
407   Вызывает ChildNode->UpdateNode()
```

<a id="sym-805722"></a>

## UDisplayClusterConfiguratorBaseNode::IsUserInteractingWithNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 411 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsUserInteractingWithNode(bool bCheckDescendents) const
```

AST · строки 411–429

```
413 Если (!bCheckDescendents)
415   Возвращает bIsUserInteractingWithNode
418 Объявляет — bool bIsInteractingWithDescendents = false;
419 Перебор — for (UDisplayClusterConfiguratorBaseNode* ChildNode : Children)
421   Если (ChildNode->IsUserInteractingWithNode(bCheckDescendents))
423     Записывает в bIsInteractingWithDescendents значение true
424     Выходит из ближайшего цикла или switch — break;
428 Возвращает bIsUserInteractingWithNode || bIsInteractingWithDescendents
```

<a id="sym-805723"></a>

## UDisplayClusterConfiguratorBaseNode::UpdateNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 431 · function

```
void UDisplayClusterConfiguratorBaseNode::UpdateNode()
```

AST · строки 431–439

```
433 Если (IsObjectValid())
435   Вызывает ReadNodeStateFromObject()
437   Вызывает UpdateChildNodes()
```

<a id="sym-805724"></a>

## UDisplayClusterConfiguratorBaseNode::UpdateObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 441 · function

```
void UDisplayClusterConfiguratorBaseNode::UpdateObject()
```

AST · строки 441–452

```
443 Если (IsObjectValid())
445   Вызывает WriteNodeStateToObject()
447   Если (ObjectToEdit.IsValid())
449     Вызывает ObjectToEdit->MarkPackageDirty()
```

<a id="sym-805725"></a>

## UDisplayClusterConfiguratorBaseNode::IsObjectValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 454 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsObjectValid() const
```

AST · строки 454–457

```
456 Возвращает IsValidChecked(this) && ObjectToEdit.IsValid()
```

<a id="sym-805726"></a>

## UDisplayClusterConfiguratorBaseNode::OnNodeAligned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 459 · function

```
void UDisplayClusterConfiguratorBaseNode::OnNodeAligned(bool bUpdateChildren)
```

AST · строки 459–467

```
461 Вызывает UpdateObject()
463 Если (bUpdateChildren)
465   Вызывает UpdateChildNodes()
```

<a id="sym-805727"></a>

## __anonc0aedcd70211::Intrudes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 471 · function

```
bool __anonc0aedcd70211::Intrudes(FBox2D BoxA,FBox2D BoxB)
```

AST · строки 471–492

```
476 Если (BoxA == BoxB)
478   Возвращает true
481 Если ((BoxA.Min.X >= BoxB.Max.X) || (BoxB.Min.X >= BoxA.Max.X))
483   Возвращает false
486 Если ((BoxA.Min.Y >= BoxB.Max.Y) || (BoxB.Min.Y >= BoxA.Max.Y))
488   Возвращает false
491 Возвращает true
```

<a id="sym-805728"></a>

## __anonc0aedcd70211::IsOutside

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 494 · function

```
bool __anonc0aedcd70211::IsOutside(FVector2D Point,FBox2D Box)
```

AST · строки 494–497

```
496 Возвращает (Point.X < Box.Min.X) || (Point.X > Box.Max.X) || (Point.Y < Box.Min.Y) || (Point.Y > Box.Min.Y)
```

<a id="sym-805729"></a>

## __anonc0aedcd70211::IsOutside

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 499 · function

```
bool __anonc0aedcd70211::IsOutside(FBox2D BoxA,FBox2D BoxB)
```

AST · строки 499–502

```
501 Возвращает IsOutside(BoxA.Min, BoxB) || IsOutside(BoxA.Max, BoxB)
```

<a id="sym-805730"></a>

## UDisplayClusterConfiguratorBaseNode::WillOverlap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 505 · function

```
bool UDisplayClusterConfiguratorBaseNode::WillOverlap(UDisplayClusterConfiguratorBaseNode * InNode,const FVector2D & InDesiredOffset,const FVector2D & InDesiredSizeChange) const
```

AST · строки 505–514

```
507 Объявляет — const FBox2D Bounds = GetNodeBounds();
509 Объявляет — FBox2D NodeBounds = InNode->GetNodeBounds();
510 Обновляет NodeBounds.Min операцией += с InDesiredOffset
511 Обновляет NodeBounds.Max операцией += с InDesiredOffset + InDesiredSizeChange
513 Возвращает Intrudes(NodeBounds, Bounds)
```

<a id="sym-805731"></a>

## UDisplayClusterConfiguratorBaseNode::FindNonOverlappingOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 516 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindNonOverlappingOffset(UDisplayClusterConfiguratorBaseNode * InNode,const FVector2D & InDesiredOffset) const
```

AST · строки 516–544

```
518 Объявляет — FVector2D BestOffset = InDesiredOffset;
520 Объявляет — const FBox2D NodeBounds = InNode->GetNodeBounds().ShiftBy(BestOffset);
521 Объявляет — const FVector2D NodeCenter = NodeBounds.GetCenter();
523 Объявляет — const FBox2D Bounds = GetNodeBounds();
524 Объявляет — const FVector2D Center = Bounds.GetCenter();
526 Если (Intrudes(NodeBounds, Bounds))
531   Объявляет — const FBox2D IntersectionBox = FBox2D(FVector2D::Max(NodeBounds.Min, Bounds.Min), FVector2D::Min(NodeBounds.Max, Bounds.Max));
532   Объявляет — const FVector2D AxisDepths = IntersectionBox.GetSize();
536   Объявляет — const FVector2D Direction = FVector2D(FMath::Sign(NodeCenter.X - Center.X), FMath::Sign(NodeCenter.Y - Center.Y));
537   Объявляет — const FVector2D XShift = BestOffset + Direction.X * FVector2D(AxisDepths.X, 0);
538   Объявляет — const FVector2D YShift = BestOffset + Direction.Y * FVector2D(0, AxisDepths.Y);
540   Записывает в BestOffset значение XShift.Size() < YShift.Size() ? XShift : YShift
543 Возвращает BestOffset
```

<a id="sym-805732"></a>

## UDisplayClusterConfiguratorBaseNode::FindNonOverlappingSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 546 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindNonOverlappingSize(UDisplayClusterConfiguratorBaseNode * InNode,const FVector2D & InDesiredSize,const bool bFixedApsectRatio) const
```

AST · строки 546–580

```
548 Объявляет — FVector2D BestSize = InDesiredSize;
550 Объявляет — const FVector2D OriginalSlotSize = InNode->GetNodeSize();
551 Объявляет — const float AspectRatio = OriginalSlotSize.X / OriginalSlotSize.Y;
552 Объявляет — FVector2D SizeChange = BestSize - OriginalSlotSize;
554 Если (SizeChange.GetMax() < 0)
556   Возвращает BestSize
559 Объявляет — const FBox2D Bounds = GetNodeBounds();
560 Объявляет — FBox2D NodeBounds = InNode->GetNodeBounds();
561 Обновляет NodeBounds.Max операцией += с SizeChange
563 Если (Intrudes(NodeBounds, Bounds))
569   Объявляет — const FBox2D IntersectionBox = FBox2D(Bounds.Min, NodeBounds.Max);
570   Объявляет — const FVector2D AxisDepths = IntersectionBox.GetSize();
572   Объявляет — const FVector2D XShift = SizeChange - FVector2D(AxisDepths.X, bFixedApsectRatio ? AxisDepths.X / AspectRatio : 0);
573   Объявляет — const FVector2D YShift = SizeChange - FVector2D(bFixedApsectRatio ? AxisDepths.Y * AspectRatio : 0, AxisDepths.Y);
575   Записывает в SizeChange значение XShift.Size() < YShift.Size() ? XShift : YShift
576   Записывает в BestSize значение OriginalSlotSize + SizeChange
579 Возвращает BestSize
```

<a id="sym-805733"></a>

## UDisplayClusterConfiguratorBaseNode::FindNonOverlappingOffsetFromParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 582 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindNonOverlappingOffsetFromParent(const FVector2D & InDesiredOffset,const TSet<UDisplayClusterConfiguratorBaseNode * > & NodesToIgnore)
```

AST · строки 582–635

```
584 Объявляет — FVector2D BestOffset = InDesiredOffset;
586 Если (!Parent.IsValid())
588   Возвращает BestOffset
591 Перебор — for (const UDisplayClusterConfiguratorBaseNode* SiblingNode : Parent->GetChildren())
593   Если (SiblingNode == this)
595     Переходит к следующей итерации — continue;
599   Если (!SiblingNode->IsNodeEnabled() || !SiblingNode->IsNodeVisible() || NodesToIgnore.Contains(SiblingNode))
601     Переходит к следующей итерации — continue;
604   Записывает в BestOffset значение SiblingNode->FindNonOverlappingOffset(this, BestOffset)
607   Если (BestOffset.IsNearlyZero())
609     Возвращает FVector2D::ZeroVector
615 Перебор — for (const UDisplayClusterConfiguratorBaseNode* SiblingNode : Parent->GetChildren())
617   Если (SiblingNode == this)
619     Переходит к следующей итерации — continue;
623   Если (!SiblingNode->IsNodeEnabled() || !SiblingNode->IsNodeVisible() || NodesToIgnore.Contains(SiblingNode))
625     Переходит к следующей итерации — continue;
628   Если (SiblingNode->WillOverlap(this, BestOffset))
630     Возвращает FVector2D::ZeroVector
634 Возвращает BestOffset
```

<a id="sym-805734"></a>

## UDisplayClusterConfiguratorBaseNode::FindBoundedOffsetFromParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 637 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindBoundedOffsetFromParent(const FVector2D & InDesiredOffset)
```

AST · строки 637–712

```
639 Объявляет — FVector2D BestOffset = InDesiredOffset;
641 Если (!Parent.IsValid())
643   Возвращает BestOffset
646 Объявляет — const FBox2D ParentBounds = Parent->GetNodeBounds(true);
647 Объявляет — const FVector2D NodeCenter = ParentBounds.GetCenter();
649 Объявляет — const FBox2D Bounds = GetNodeBounds().ShiftBy(BestOffset);
650 Объявляет — const FVector2D Center = Bounds.GetCenter();
652 Объявляет — const bool bIsParentAutosized = Parent->IsNodeAutosized();
653 Объявляет — const bool bCanExceedBottomRightBounds = CanNodeExceedParentBounds() && !CanNodeHaveNegativePosition();
655 Если (IsOutside(Bounds, ParentBounds))
661   Объявляет — FVector2D DesiredParentSizeChange = FVector2D::ZeroVector;
663   Объявляет — float XShift = 0;
664   Если (Bounds.Min.X < ParentBounds.Min.X)
666     Записывает в XShift значение ParentBounds.Min.X - Bounds.Min.X
668   Иначе
668     Если (Bounds.Max.X > ParentBounds.Max.X)
670       Если (bIsParentAutosized)
672         Записывает в DesiredParentSizeChange.X значение Bounds.Max.X - ParentBounds.Max.X
674       Иначе
674         Если (!bCanExceedBottomRightBounds)
676           Записывает в XShift значение ParentBounds.Max.X - Bounds.Max.X
680   Объявляет — float YShift = 0;
681   Если (Bounds.Min.Y < ParentBounds.Min.Y)
683     Записывает в YShift значение ParentBounds.Min.Y - Bounds.Min.Y
685   Иначе
685     Если (Bounds.Max.Y > ParentBounds.Max.Y)
687       Если (bIsParentAutosized)
689         Записывает в DesiredParentSizeChange.Y значение Bounds.Max.Y - ParentBounds.Max.Y
691       Иначе
691         Если (!bCanExceedBottomRightBounds)
693           Записывает в YShift значение ParentBounds.Max.Y - Bounds.Max.Y
697   Если (!DesiredParentSizeChange.IsZero())
701     Объявляет — const FVector2D ParentCurrentSize = Parent->GetNodeSize();
702     Объявляет — const FVector2D ParentMaxSize = Parent->FindNonOverlappingSizeFromParent(ParentCurrentSize + DesiredParentSizeChange, false);
703     Объявляет — const FVector2D AllowedParentSizeChange = ParentMaxSize - ParentCurrentSize;
704     Обновляет XShift операцией -= с DesiredParentSizeChange.X - AllowedParentSizeChange.X
705     Обновляет YShift операцией -= с DesiredParentSizeChange.Y - AllowedParentSizeChange.Y
708   Обновляет BestOffset операцией += с FVector2D(XShift, YShift)
711 Возвращает BestOffset
```

<a id="sym-805735"></a>

## UDisplayClusterConfiguratorBaseNode::FindNonOverlappingSizeFromParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 714 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindNonOverlappingSizeFromParent(const FVector2D & InDesiredSize,const bool bFixedApsectRatio)
```

AST · строки 714–750

```
716 Объявляет — FVector2D BestSize = InDesiredSize;
717 Объявляет — const FVector2D NodeSize = GetNodeSize();
720 Если (BestSize.ComponentwiseAllLessThan(NodeSize))
722   Возвращает BestSize
725 Перебор — for (const UDisplayClusterConfiguratorBaseNode* SiblingNode : Parent->GetChildren())
727   Если (SiblingNode == this)
729     Переходит к следующей итерации — continue;
734   Если (!SiblingNode->IsNodeEnabled() || !SiblingNode->IsNodeVisible() || SiblingNode->IsNodeAutoPositioned())
736     Переходит к следующей итерации — continue;
739   Записывает в BestSize значение SiblingNode->FindNonOverlappingSize(this, BestSize, bFixedApsectRatio)
743   Если (BestSize.Equals(NodeSize))
745     Выходит из ближайшего цикла или switch — break;
749 Возвращает BestSize
```

<a id="sym-805736"></a>

## UDisplayClusterConfiguratorBaseNode::FindBoundedSizeFromParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 752 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindBoundedSizeFromParent(const FVector2D & InDesiredSize,const bool bFixedApsectRatio)
```

AST · строки 752–839

```
754 Объявляет — FVector2D BestSize = InDesiredSize;
755 Объявляет — const FVector2D NodeSize = GetNodeSize();
756 Объявляет — const float AspectRatio = NodeSize.X / NodeSize.Y;
757 Объявляет — FVector2D SizeChange = BestSize - NodeSize;
760 Если (SizeChange.GetMax() < 0)
762   Возвращает BestSize
765 Если (!Parent.IsValid())
768   Возвращает BestSize
771 Объявляет — const FBox2D ParentBounds = Parent->GetNodeBounds(true);
772 Объявляет — FBox2D Bounds = GetNodeBounds();
773 Обновляет Bounds.Max операцией += с SizeChange
775 Объявляет — const bool bIsParentAutosized = Parent->IsNodeAutosized();
777 Если (IsOutside(Bounds, ParentBounds))
780   Объявляет — FVector2D DesiredParentSizeChange = FVector2D::ZeroVector;
782   Объявляет — float XShift = 0;
783   Если (Bounds.Max.X > ParentBounds.Max.X)
785     Если (bIsParentAutosized)
787       Записывает в DesiredParentSizeChange.X значение Bounds.Max.X - ParentBounds.Max.X
789     Иначе
791       Записывает в XShift значение ParentBounds.Max.X - Bounds.Max.X
795   Объявляет — float YShift = 0;
796   Если (Bounds.Max.Y > ParentBounds.Max.Y)
798     Если (bIsParentAutosized)
800       Записывает в DesiredParentSizeChange.Y значение Bounds.Max.Y - ParentBounds.Max.Y
802     Иначе
804       Записывает в YShift значение ParentBounds.Max.Y - Bounds.Max.Y
808   Если (!DesiredParentSizeChange.IsZero())
812     Объявляет — const FVector2D ParentCurrentSize = Parent->GetNodeSize();
813     Объявляет — const FVector2D ParentMaxSize = Parent->FindNonOverlappingSizeFromParent(ParentCurrentSize + DesiredParentSizeChange, false);
814     Объявляет — const FVector2D AllowedParentSizeChange = ParentMaxSize - ParentCurrentSize;
815     Обновляет XShift операцией -= с DesiredParentSizeChange.X - AllowedParentSizeChange.X
816     Обновляет YShift операцией -= с DesiredParentSizeChange.Y - AllowedParentSizeChange.Y
819   Если (bFixedApsectRatio)
821     Если (YShift * AspectRatio < XShift)
823       Записывает в SizeChange значение FVector2D(YShift * AspectRatio, YShift)
825     Иначе
827       Записывает в SizeChange значение FVector2D(XShift, XShift / AspectRatio)
830   Иначе
832     Записывает в SizeChange значение FVector2D(XShift, YShift)
835   Обновляет BestSize операцией += с SizeChange
838 Возвращает BestSize
```

<a id="sym-805737"></a>

## UDisplayClusterConfiguratorBaseNode::FindBoundedSizeFromChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 841 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindBoundedSizeFromChildren(const FVector2D & InDesiredSize,const bool bFixedApsectRatio)
```

AST · строки 841–894

```
843 Объявляет — FVector2D BestSize = InDesiredSize;
844 Объявляет — const FVector2D NodeSize = GetNodeSize();
845 Объявляет — const float AspectRatio = NodeSize.X / NodeSize.Y;
846 Объявляет — FVector2D SizeChange = BestSize - NodeSize;
849 Если (SizeChange.GetMin() > 0)
851   Возвращает BestSize
854 Объявляет — const FBox2D ChildBounds = GetChildBounds();
855 Объявляет — FBox2D Bounds = GetNodeBounds(true);
856 Обновляет Bounds.Max операцией += с SizeChange
858 Объявляет — const bool bIsParentAutosized = Parent->IsNodeAutosized();
860 Если (Bounds.Max.X < ChildBounds.Max.X || Bounds.Max.Y < ChildBounds.Max.Y)
862   Объявляет — float XShift = 0;
863   Если (Bounds.Max.X < ChildBounds.Max.X)
865     Записывает в XShift значение ChildBounds.Max.X - Bounds.Max.X
868   Объявляет — float YShift = 0;
869   Если (Bounds.Max.Y < ChildBounds.Max.Y)
871     Записывает в YShift значение ChildBounds.Max.Y - Bounds.Max.Y
874   Если (bFixedApsectRatio)
876     Если (YShift * AspectRatio < XShift)
878       Записывает в SizeChange значение FVector2D(YShift * AspectRatio, YShift)
880     Иначе
882       Записывает в SizeChange значение FVector2D(XShift, XShift / AspectRatio)
885   Иначе
887     Записывает в SizeChange значение FVector2D(XShift, YShift)
890   Обновляет BestSize операцией += с SizeChange
893 Возвращает BestSize
```

<a id="sym-805738"></a>

## UDisplayClusterConfiguratorBaseNode::GetTranslationAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 896 · function

```
FNodeAlignmentPair UDisplayClusterConfiguratorBaseNode::GetTranslationAlignments(const FVector2D & InOffset,const FNodeAlignmentParams & AlignmentParams,const TSet<UDisplayClusterConfiguratorBaseNode * > & NodesToIgnore) const
```

AST · строки 896–900

```
898 Объявляет — const FNodeAlignmentAnchors ShiftedAnchors = GetNodeAlignmentAnchors().ShiftBy(InOffset);
899 Возвращает GetAlignments(ShiftedAnchors, AlignmentParams, NodesToIgnore)
```

<a id="sym-805739"></a>

## UDisplayClusterConfiguratorBaseNode::GetResizeAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 902 · function

```
FNodeAlignmentPair UDisplayClusterConfiguratorBaseNode::GetResizeAlignments(const FVector2D & InSizeChange,const FNodeAlignmentParams & AlignmentParams,const TSet<UDisplayClusterConfiguratorBaseNode * > & NodesToIgnore) const
```

AST · строки 902–914

```
904 Объявляет — const FNodeAlignmentAnchors ExpandedAnchors = GetNodeAlignmentAnchors().ExpandBy(InSizeChange);
907 Объявляет — FNodeAlignmentParams NewParams(AlignmentParams);
909 Вызывает NewParams.AnchorsToIgnore.Add(EAlignmentAnchor::Center)
910 Вызывает NewParams.AnchorsToIgnore.Add(EAlignmentAnchor::Top)
911 Вызывает NewParams.AnchorsToIgnore.Add(EAlignmentAnchor::Left)
913 Возвращает GetAlignments(ExpandedAnchors, NewParams, NodesToIgnore)
```

<a id="sym-805740"></a>

## UDisplayClusterConfiguratorBaseNode::GetAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 916 · function

```
FNodeAlignmentPair UDisplayClusterConfiguratorBaseNode::GetAlignments(const FNodeAlignmentAnchors & TransformedAnchors,const FNodeAlignmentParams & AlignmentParams,const TSet<UDisplayClusterConfiguratorBaseNode * > & NodesToIgnore) const
```

AST · строки 916–943

```
918 Объявляет — FDisplayClusterConfiguratorNodeAlignmentHelper AlignmentHelper(this, TransformedAnchors, AlignmentParams);
921 Если (CanAlignWithParent() && Parent.IsValid())
923   Вызывает AlignmentHelper.AddAlignmentsToParent(Parent.Get())
926 Перебор — for (const UDisplayClusterConfiguratorBaseNode* SiblingNode : Parent->GetChildren())
928   Если (SiblingNode == this)
930     Переходит к следующей итерации — continue;
934   Если (!SiblingNode->IsNodeEnabled() || !SiblingNode->IsNodeVisible() || NodesToIgnore.Contains(SiblingNode))
936     Переходит к следующей итерации — continue;
939   Вызывает AlignmentHelper.AddAlignmentsToNode(SiblingNode)
942 Возвращает AlignmentHelper.GetAlignments()
```

<a id="sym-805741"></a>

## UDisplayClusterConfiguratorBaseNode::GetViewScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 945 · function

```
float UDisplayClusterConfiguratorBaseNode::GetViewScale() const
```

AST · строки 945–953

```
947 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
948 Вызывает check(Toolkit.IsValid())
950 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
952 Возвращает OutputMapping->GetOutputMappingSettings().ViewScale
```

<a id="sym-805742"></a>

## UDisplayClusterConfiguratorBaseNode::CleanupChildrenNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 955 · function

```
void UDisplayClusterConfiguratorBaseNode::CleanupChildrenNodes()
```

AST · строки 955–963

```
959 Вызывает Children.RemoveAll([](UDisplayClusterConfiguratorBaseNode* Child) { return !IsValid(Child); })
```

<a id="sym-805743"></a>

## UDisplayClusterConfiguratorBaseNode::CleanupChildrenNodes::__anonc0aedcd70302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.cpp, строка 960 · function

```
UDisplayClusterConfiguratorBaseNode::CleanupChildrenNodes::__anonc0aedcd70302(UDisplayClusterConfiguratorBaseNode* Child)
```

Лямбда AST · строки 960–962

```
959 Захват лямбды — []
961 Возвращает !IsValid(Child)
```

<a id="sym-805744"></a>

## UDisplayClusterConfiguratorBaseNode::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 56 · prototype

```
void UDisplayClusterConfiguratorBaseNode::Initialize(const FString & InNodeName,int32 InNodeZIndex,UObject * InObject,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0806.md#sym-805690)

<a id="sym-805745"></a>

## UDisplayClusterConfiguratorBaseNode::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 57 · function

```
void UDisplayClusterConfiguratorBaseNode::Cleanup()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-805746"></a>

## UDisplayClusterConfiguratorBaseNode::BeginDestroy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 60 · prototype

```
void UDisplayClusterConfiguratorBaseNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0806.md#sym-805691)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-805747"></a>

## UDisplayClusterConfiguratorBaseNode::PostEditUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 63 · prototype

```
void UDisplayClusterConfiguratorBaseNode::PostEditUndo()
```

[Разбор связанной реализации](symbols-0806.md#sym-805692)

<a id="sym-805748"></a>

## UDisplayClusterConfiguratorBaseNode::PostPlacedNewNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 68 · prototype

```
void UDisplayClusterConfiguratorBaseNode::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0806.md#sym-805693)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-805749"></a>

## UDisplayClusterConfiguratorBaseNode::ResizeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 69 · prototype

```
void UDisplayClusterConfiguratorBaseNode::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-0806.md#sym-805694)

<a id="sym-805750"></a>

## UDisplayClusterConfiguratorBaseNode::CanDuplicateNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 70 · function

```
bool UDisplayClusterConfiguratorBaseNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-805751"></a>

## UDisplayClusterConfiguratorBaseNode::CanUserDeleteNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 71 · function

```
bool UDisplayClusterConfiguratorBaseNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-805752"></a>

## UDisplayClusterConfiguratorBaseNode::OnSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 75 · prototype

```
void UDisplayClusterConfiguratorBaseNode::OnSelection()
```

[Разбор связанной реализации](symbols-0806.md#sym-805695)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorItem Interface
```

<a id="sym-805753"></a>

## UDisplayClusterConfiguratorBaseNode::GetObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 76 · function

```
UObject * UDisplayClusterConfiguratorBaseNode::GetObject() const
```

Возвращает результат ObjectToEdit.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает ObjectToEdit.Get()
```

<a id="sym-805754"></a>

## UDisplayClusterConfiguratorBaseNode::IsSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 77 · prototype

```
bool UDisplayClusterConfiguratorBaseNode::IsSelected()
```

[Разбор связанной реализации](symbols-0806.md#sym-805696)

<a id="sym-805755"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 81 · prototype

```
const FString & UDisplayClusterConfiguratorBaseNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805698)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorOutputMappingItem Interface
```

<a id="sym-805756"></a>

## UDisplayClusterConfiguratorBaseNode::SetParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 84 · prototype

```
void UDisplayClusterConfiguratorBaseNode::SetParent(UDisplayClusterConfiguratorBaseNode * InParent)
```

[Разбор связанной реализации](symbols-0806.md#sym-805699)

<a id="sym-805757"></a>

## UDisplayClusterConfiguratorBaseNode::GetParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 85 · prototype

```
UDisplayClusterConfiguratorBaseNode * UDisplayClusterConfiguratorBaseNode::GetParent() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805700)

<a id="sym-805758"></a>

## UDisplayClusterConfiguratorBaseNode::AddChild

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 86 · prototype

```
void UDisplayClusterConfiguratorBaseNode::AddChild(UDisplayClusterConfiguratorBaseNode * InChild)
```

[Разбор связанной реализации](symbols-0806.md#sym-805701)

<a id="sym-805759"></a>

## UDisplayClusterConfiguratorBaseNode::GetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 87 · prototype

```
const TArray<UDisplayClusterConfiguratorBaseNode * > & UDisplayClusterConfiguratorBaseNode::GetChildren() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805702)

<a id="sym-805760"></a>

## UDisplayClusterConfiguratorBaseNode::TransformPointToLocal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 89 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::TransformPointToLocal(FVector2D GlobalPosition) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805703)

<a id="sym-805761"></a>

## UDisplayClusterConfiguratorBaseNode::TransformPointToGlobal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 90 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::TransformPointToGlobal(FVector2D LocalPosition) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805704)

<a id="sym-805762"></a>

## UDisplayClusterConfiguratorBaseNode::TransformSizeToLocal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 91 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::TransformSizeToLocal(FVector2D GlobalSize) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805705)

<a id="sym-805763"></a>

## UDisplayClusterConfiguratorBaseNode::TransformSizeToGlobal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 92 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::TransformSizeToGlobal(FVector2D LocalSize) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805706)

<a id="sym-805764"></a>

## UDisplayClusterConfiguratorBaseNode::GetTranslationOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 93 · function

```
FVector2D UDisplayClusterConfiguratorBaseNode::GetTranslationOffset() const
```

AST · строки 93–93

```
93 Возвращает FVector2D::ZeroVector
```

<a id="sym-805765"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 95 · prototype

```
FBox2D UDisplayClusterConfiguratorBaseNode::GetNodeBounds(bool bAsParent=false) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805707)

<a id="sym-805766"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 96 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::GetNodePosition() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805708)

<a id="sym-805767"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeLocalPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 97 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::GetNodeLocalPosition() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805709)

<a id="sym-805768"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 98 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::GetNodeSize() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805710)

<a id="sym-805769"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeLocalSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 99 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::GetNodeLocalSize() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805711)

<a id="sym-805770"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeAlignmentAnchors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 100 · prototype

```
FNodeAlignmentAnchors UDisplayClusterConfiguratorBaseNode::GetNodeAlignmentAnchors(bool bAsParent=false) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805712)

<a id="sym-805771"></a>

## UDisplayClusterConfiguratorBaseNode::GetNodeLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 101 · prototype

```
int32 UDisplayClusterConfiguratorBaseNode::GetNodeLayer(const TSet<UObject * > & SelectionSet,bool bIncludeZIndex=true) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805713)

<a id="sym-805772"></a>

## UDisplayClusterConfiguratorBaseNode::GetAuxiliaryLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 102 · prototype

```
int32 UDisplayClusterConfiguratorBaseNode::GetAuxiliaryLayer(const TSet<UObject * > & SelectionSet) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805714)

<a id="sym-805773"></a>

## UDisplayClusterConfiguratorBaseNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 103 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsNodeVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-805774"></a>

## UDisplayClusterConfiguratorBaseNode::IsNodeEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 104 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsNodeEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–104

```
104 Возвращает true
```

<a id="sym-805775"></a>

## UDisplayClusterConfiguratorBaseNode::IsNodeUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 105 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsNodeUnlocked() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-805776"></a>

## UDisplayClusterConfiguratorBaseNode::IsNodeAutoPositioned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 106 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsNodeAutoPositioned() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-805777"></a>

## UDisplayClusterConfiguratorBaseNode::IsNodeAutosized

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 107 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsNodeAutosized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–107

```
107 Возвращает false
```

<a id="sym-805778"></a>

## UDisplayClusterConfiguratorBaseNode::CanNodeOverlapSiblings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 108 · function

```
bool UDisplayClusterConfiguratorBaseNode::CanNodeOverlapSiblings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–108

```
108 Возвращает true
```

<a id="sym-805779"></a>

## UDisplayClusterConfiguratorBaseNode::CanNodeExceedParentBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 109 · function

```
bool UDisplayClusterConfiguratorBaseNode::CanNodeExceedParentBounds() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-805780"></a>

## UDisplayClusterConfiguratorBaseNode::CanNodeHaveNegativePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 110 · function

```
bool UDisplayClusterConfiguratorBaseNode::CanNodeHaveNegativePosition() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-805781"></a>

## UDisplayClusterConfiguratorBaseNode::CanNodeEncroachChildBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 111 · function

```
bool UDisplayClusterConfiguratorBaseNode::CanNodeEncroachChildBounds() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–111

```
111 Возвращает true
```

<a id="sym-805782"></a>

## UDisplayClusterConfiguratorBaseNode::FillParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 113 · prototype

```
void UDisplayClusterConfiguratorBaseNode::FillParent(bool bRepositionNode=true)
```

[Разбор связанной реализации](symbols-0806.md#sym-805715)

<a id="sym-805783"></a>

## UDisplayClusterConfiguratorBaseNode::SizeToChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 114 · prototype

```
void UDisplayClusterConfiguratorBaseNode::SizeToChildren(bool bRepositionNode=true)
```

[Разбор связанной реализации](symbols-0806.md#sym-805716)

<a id="sym-805784"></a>

## UDisplayClusterConfiguratorBaseNode::GetChildBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 116 · prototype

```
FBox2D UDisplayClusterConfiguratorBaseNode::GetChildBounds() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805717)

<a id="sym-805785"></a>

## UDisplayClusterConfiguratorBaseNode::GetDescendentBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 117 · prototype

```
FBox2D UDisplayClusterConfiguratorBaseNode::GetDescendentBounds() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805718)

<a id="sym-805786"></a>

## UDisplayClusterConfiguratorBaseNode::IsOutsideParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 118 · prototype

```
bool UDisplayClusterConfiguratorBaseNode::IsOutsideParent() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805719)

<a id="sym-805787"></a>

## UDisplayClusterConfiguratorBaseNode::IsOutsideParentBoundary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 119 · prototype

```
bool UDisplayClusterConfiguratorBaseNode::IsOutsideParentBoundary() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805720)

<a id="sym-805788"></a>

## UDisplayClusterConfiguratorBaseNode::UpdateChildNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 120 · prototype

```
void UDisplayClusterConfiguratorBaseNode::UpdateChildNodes()
```

[Разбор связанной реализации](symbols-0806.md#sym-805721)

<a id="sym-805789"></a>

## UDisplayClusterConfiguratorBaseNode::TickPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 122 · function

```
void UDisplayClusterConfiguratorBaseNode::TickPosition()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-805790"></a>

## UDisplayClusterConfiguratorBaseNode::IsUserInteractingWithNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 124 · prototype

```
bool UDisplayClusterConfiguratorBaseNode::IsUserInteractingWithNode(bool bCheckDescendents=false) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805722)

<a id="sym-805791"></a>

## UDisplayClusterConfiguratorBaseNode::IsUserDirectlyInteractingWithNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 125 · function

```
bool UDisplayClusterConfiguratorBaseNode::IsUserDirectlyInteractingWithNode() const
```

AST · строки 125–125

```
125 Возвращает bIsDirectInteraction
```

<a id="sym-805792"></a>

## UDisplayClusterConfiguratorBaseNode::MarkUserInteractingWithNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 126 · function

```
void UDisplayClusterConfiguratorBaseNode::MarkUserInteractingWithNode(bool bInIsDirectInteraction)
```

AST · строки 126–126

```
126 Записывает в bIsUserInteractingWithNode значение true
126 Записывает в bIsDirectInteraction значение bInIsDirectInteraction
```

<a id="sym-805793"></a>

## UDisplayClusterConfiguratorBaseNode::ClearUserInteractingWithNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 127 · function

```
void UDisplayClusterConfiguratorBaseNode::ClearUserInteractingWithNode()
```

AST · строки 127–127

```
127 Записывает в bIsUserInteractingWithNode значение bIsDirectInteraction = false
```

<a id="sym-805794"></a>

## UDisplayClusterConfiguratorBaseNode::UpdateNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 129 · prototype

```
void UDisplayClusterConfiguratorBaseNode::UpdateNode()
```

[Разбор связанной реализации](symbols-0806.md#sym-805723)

<a id="sym-805795"></a>

## UDisplayClusterConfiguratorBaseNode::UpdateObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 130 · prototype

```
void UDisplayClusterConfiguratorBaseNode::UpdateObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805724)

<a id="sym-805796"></a>

## UDisplayClusterConfiguratorBaseNode::DeleteObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 131 · function

```
void UDisplayClusterConfiguratorBaseNode::DeleteObject()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-805797"></a>

## UDisplayClusterConfiguratorBaseNode::IsObjectValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 132 · prototype

```
bool UDisplayClusterConfiguratorBaseNode::IsObjectValid() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805725)

<a id="sym-805798"></a>

## UDisplayClusterConfiguratorBaseNode::OnNodeAligned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 134 · prototype

```
void UDisplayClusterConfiguratorBaseNode::OnNodeAligned(bool bUpdateChildren=false)
```

[Разбор связанной реализации](symbols-0806.md#sym-805726)

<a id="sym-805799"></a>

## UDisplayClusterConfiguratorBaseNode::WillOverlap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 136 · prototype

```
bool UDisplayClusterConfiguratorBaseNode::WillOverlap(UDisplayClusterConfiguratorBaseNode * InNode,const FVector2D & InDesiredOffset=FVector2D::ZeroVector,const FVector2D & InDesiredSizeChange=FVector2D::ZeroVector) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805730)

<a id="sym-805800"></a>

## UDisplayClusterConfiguratorBaseNode::FindNonOverlappingOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 137 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindNonOverlappingOffset(UDisplayClusterConfiguratorBaseNode * InNode,const FVector2D & InDesiredOffset) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805731)

<a id="sym-805801"></a>

## UDisplayClusterConfiguratorBaseNode::FindNonOverlappingSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 138 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindNonOverlappingSize(UDisplayClusterConfiguratorBaseNode * InNode,const FVector2D & InDesiredSize,const bool bFixedApsectRatio) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805732)

<a id="sym-805802"></a>

## UDisplayClusterConfiguratorBaseNode::FindNonOverlappingOffsetFromParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 140 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindNonOverlappingOffsetFromParent(const FVector2D & InDesiredOffset,const TSet<UDisplayClusterConfiguratorBaseNode * > & NodesToIgnore=TSet<UDisplayClusterConfiguratorBaseNode * > ())
```

[Разбор связанной реализации](symbols-0806.md#sym-805733)

<a id="sym-805803"></a>

## UDisplayClusterConfiguratorBaseNode::FindBoundedOffsetFromParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 141 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindBoundedOffsetFromParent(const FVector2D & InDesiredOffset)
```

[Разбор связанной реализации](symbols-0806.md#sym-805734)

<a id="sym-805804"></a>

## UDisplayClusterConfiguratorBaseNode::FindNonOverlappingSizeFromParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 142 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindNonOverlappingSizeFromParent(const FVector2D & InDesiredSize,const bool bFixedApsectRatio)
```

[Разбор связанной реализации](symbols-0806.md#sym-805735)

<a id="sym-805805"></a>

## UDisplayClusterConfiguratorBaseNode::FindBoundedSizeFromParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 143 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindBoundedSizeFromParent(const FVector2D & InDesiredSize,const bool bFixedApsectRatio)
```

[Разбор связанной реализации](symbols-0806.md#sym-805736)

<a id="sym-805806"></a>

## UDisplayClusterConfiguratorBaseNode::FindBoundedSizeFromChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 144 · prototype

```
FVector2D UDisplayClusterConfiguratorBaseNode::FindBoundedSizeFromChildren(const FVector2D & InDesiredSize,const bool bFixedApsectRatio)
```

[Разбор связанной реализации](symbols-0806.md#sym-805737)

<a id="sym-805807"></a>

## UDisplayClusterConfiguratorBaseNode::GetTranslationAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 146 · prototype

```
FNodeAlignmentPair UDisplayClusterConfiguratorBaseNode::GetTranslationAlignments(const FVector2D & InOffset,const FNodeAlignmentParams & AlignmentParams,const TSet<UDisplayClusterConfiguratorBaseNode * > & NodesToIgnore=TSet<UDisplayClusterConfiguratorBaseNode * > ()) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805738)

<a id="sym-805808"></a>

## UDisplayClusterConfiguratorBaseNode::GetResizeAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 147 · prototype

```
FNodeAlignmentPair UDisplayClusterConfiguratorBaseNode::GetResizeAlignments(const FVector2D & InSizeChange,const FNodeAlignmentParams & AlignmentParams,const TSet<UDisplayClusterConfiguratorBaseNode * > & NodesToIgnore=TSet<UDisplayClusterConfiguratorBaseNode * > ()) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805739)

<a id="sym-805809"></a>

## UDisplayClusterConfiguratorBaseNode::CanAlignWithParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 150 · function

```
bool UDisplayClusterConfiguratorBaseNode::CanAlignWithParent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–150

```
150 Возвращает false
```

<a id="sym-805810"></a>

## UDisplayClusterConfiguratorBaseNode::GetAlignments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 151 · prototype

```
FNodeAlignmentPair UDisplayClusterConfiguratorBaseNode::GetAlignments(const FNodeAlignmentAnchors & TransformedAnchors,const FNodeAlignmentParams & AlignmentParams,const TSet<UDisplayClusterConfiguratorBaseNode * > & NodesToIgnore) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805740)

<a id="sym-805811"></a>

## UDisplayClusterConfiguratorBaseNode::WriteNodeStateToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 153 · function

```
void UDisplayClusterConfiguratorBaseNode::WriteNodeStateToObject()
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-805812"></a>

## UDisplayClusterConfiguratorBaseNode::ReadNodeStateFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 154 · function

```
void UDisplayClusterConfiguratorBaseNode::ReadNodeStateFromObject()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-805813"></a>

## UDisplayClusterConfiguratorBaseNode::GetViewScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 156 · prototype

```
float UDisplayClusterConfiguratorBaseNode::GetViewScale() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805741)

<a id="sym-805814"></a>

## UDisplayClusterConfiguratorBaseNode::CleanupChildrenNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 159 · prototype

```
void UDisplayClusterConfiguratorBaseNode::CleanupChildrenNodes()
```

[Разбор связанной реализации](symbols-0806.md#sym-805742)

Комментарий исходника

```
Remove invalid nodes.
```

<a id="sym-805815"></a>

## UDisplayClusterConfiguratorBaseNode::GetObjectChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 163 · function

```
TObjectType * UDisplayClusterConfiguratorBaseNode::GetObjectChecked() const
```

AST · строки 163–168

```
165 Объявляет — TObjectType* CastedObject = Cast<TObjectType>(ObjectToEdit.Get());
166 Вызывает check(CastedObject)
167 Возвращает CastedObject
```

<a id="sym-805816"></a>

## UDisplayClusterConfiguratorBaseNode::GetParentChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorBaseNode.h, строка 171 · function

```
TParentType * UDisplayClusterConfiguratorBaseNode::GetParentChecked() const
```

AST · строки 171–176

```
173 Объявляет — TParentType* CastedParent = Cast<TParentType>(Parent.Get());
174 Вызывает check(CastedParent)
175 Возвращает CastedParent
```

<a id="sym-805817"></a>

## UDisplayClusterConfiguratorCanvasNode::CreateVisualWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorCanvasNode.cpp, строка 14 · function

```
TSharedPtr<SGraphNode> UDisplayClusterConfiguratorCanvasNode::CreateVisualWidget()
```

AST · строки 14–17

```
16 Возвращает SNew(SDisplayClusterConfiguratorCanvasNode, this, ToolkitPtr.Pin().ToSharedRef())
16 Операция — ;
```

<a id="sym-805818"></a>

## UDisplayClusterConfiguratorCanvasNode::TickPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorCanvasNode.cpp, строка 19 · function

```
void UDisplayClusterConfiguratorCanvasNode::TickPosition()
```

AST · строки 19–60

```
22 Объявляет — FBox2D CanvasBounds = GetChildBounds();
25 Если (!CanvasBounds.bIsValid)
27   Записывает в CanvasBounds значение GetDescendentBounds()
30 Записывает в NodePosX значение CanvasBounds.Min.X
31 Записывает в NodePosY значение CanvasBounds.Min.Y
32 Записывает в NodeWidth значение CanvasBounds.Max.X - CanvasBounds.Min.X
33 Записывает в NodeHeight значение CanvasBounds.Max.Y - CanvasBounds.Min.Y
35 Записывает в Resolution значение FVector2D::ZeroVector
37 Перебор — for (UDisplayClusterConfiguratorBaseNode* Child : Children)
39   Обновляет Resolution операцией += с Child->GetNodeLocalSize()
43 Объявляет — TArray<UDisplayClusterConfiguratorHostNode*> ChildHosts;
44 Перебор — for (UDisplayClusterConfiguratorBaseNode* Child : Children)
46   Если (UDisplayClusterConfiguratorHostNode* HostChild = Cast<UDisplayClusterConfiguratorHostNode>(Child))
48     Вызывает ChildHosts.Add(HostChild)
52 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
53 Вызывает check(Toolkit.IsValid())
55 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
56 Объявляет — const FHostNodeArrangementSettings& HostArrangementSettings = OutputMapping->GetHostArrangementSettings();
58 Объявляет — FDisplayClusterConfiguratorHostNodeArrangementHelper ArrangementHelper(HostArrangementSettings);
59 Вызывает ArrangementHelper.PlaceNodes(ChildHosts)
```

<a id="sym-805819"></a>

## UDisplayClusterConfiguratorCanvasNode::CreateVisualWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorCanvasNode.h, строка 20 · prototype

```
TSharedPtr<SGraphNode> UDisplayClusterConfiguratorCanvasNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0806.md#sym-805817)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-805820"></a>

## UDisplayClusterConfiguratorCanvasNode::TickPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorCanvasNode.h, строка 24 · prototype

```
void UDisplayClusterConfiguratorCanvasNode::TickPosition()
```

[Разбор связанной реализации](symbols-0806.md#sym-805818)

Комментарий исходника

```
~ Begin UDisplayClusterConfiguratorBaseNode Interface
```

<a id="sym-805821"></a>

## UDisplayClusterConfiguratorCanvasNode::IsNodeAutoPositioned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorCanvasNode.h, строка 25 · function

```
bool UDisplayClusterConfiguratorCanvasNode::IsNodeAutoPositioned() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-805822"></a>

## UDisplayClusterConfiguratorCanvasNode::IsNodeAutosized

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorCanvasNode.h, строка 26 · function

```
bool UDisplayClusterConfiguratorCanvasNode::IsNodeAutosized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-805823"></a>

## UDisplayClusterConfiguratorCanvasNode::GetResolution

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorCanvasNode.h, строка 29 · function

```
const FVector2D & UDisplayClusterConfiguratorCanvasNode::GetResolution() const
```

Границы Ctags · строки 29–29

```
29 Возвращает Resolution
```

<a id="sym-805824"></a>

## UDisplayClusterConfiguratorHostNode::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 20 · function

```
void UDisplayClusterConfiguratorHostNode::Initialize(const FString & InNodeName,int32 InNodeZIndex,UObject * InObject,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 20–26

```
22 Вызывает UDisplayClusterConfiguratorBaseNode::Initialize(InNodeName, InNodeZIndex, InObject, InToolkit)
24 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
25 Вызывает HostDisplayData->OnPostEditChangeChainProperty.Add(UDisplayClusterConfigurationHostDisplayData::FOnPostEditChangeChainProperty::FDelegate::CreateUObject(this, &UDisplayClusterConfiguratorHostNode::OnPostEditChangeChainProperty))
```

<a id="sym-805825"></a>

## UDisplayClusterConfiguratorHostNode::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 28 · function

```
void UDisplayClusterConfiguratorHostNode::Cleanup()
```

AST · строки 28–35

```
30 Если (ObjectToEdit.IsValid())
32   Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
33   Вызывает HostDisplayData->OnPostEditChangeChainProperty.RemoveAll(this)
```

<a id="sym-805826"></a>

## UDisplayClusterConfiguratorHostNode::CreateVisualWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 37 · function

```
TSharedPtr<SGraphNode> UDisplayClusterConfiguratorHostNode::CreateVisualWidget()
```

AST · строки 37–41

```
39 Возвращает SNew(SDisplayClusterConfiguratorHostNode, this, ToolkitPtr.Pin().ToSharedRef()) .BorderThickness(VisualMargin)
```

<a id="sym-805827"></a>

## UDisplayClusterConfiguratorHostNode::GetHostColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 43 · function

```
FLinearColor UDisplayClusterConfiguratorHostNode::GetHostColor() const
```

AST · строки 43–52

```
45 Если (!IsObjectValid())
47   Возвращает FLinearColor()
50 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
51 Возвращает HostDisplayData->Color
```

<a id="sym-805828"></a>

## UDisplayClusterConfiguratorHostNode::GetHostName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 54 · function

```
FText UDisplayClusterConfiguratorHostNode::GetHostName() const
```

AST · строки 54–63

```
56 Если (!IsObjectValid())
58   Возвращает FText::GetEmpty()
61 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
62 Возвращает HostDisplayData->HostName
```

<a id="sym-805829"></a>

## UDisplayClusterConfiguratorHostNode::GetHostOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 65 · function

```
FVector2D UDisplayClusterConfiguratorHostNode::GetHostOrigin(bool bInGlobalCoordinates) const
```

AST · строки 65–76

```
67 Если (!IsObjectValid())
69   Возвращает FVector2D::ZeroVector
72 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
73 Объявляет — float Scale = bInGlobalCoordinates ? GetViewScale() : 1.0f;
75 Возвращает HostDisplayData->Origin * Scale
```

<a id="sym-805830"></a>

## UDisplayClusterConfiguratorHostNode::SetHostOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 78 · function

```
void UDisplayClusterConfiguratorHostNode::SetHostOrigin(const FVector2D & NewOrigin,bool bInGlobalCoordinates)
```

AST · строки 78–94

```
80 Если (!IsObjectValid())
82   Завершает вызов без значения
85 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
87 Объявляет — float Scale = bInGlobalCoordinates ? GetViewScale() : 1.0f;
89 Вызывает HostDisplayData->Modify()
90 Записывает в HostDisplayData->Origin значение NewOrigin / Scale
91 Вызывает HostDisplayData->MarkPackageDirty()
93 Вызывает UpdateChildNodes()
```

<a id="sym-805831"></a>

## UDisplayClusterConfiguratorHostNode::CanUserMoveNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 96 · function

```
bool UDisplayClusterConfiguratorHostNode::CanUserMoveNode() const
```

AST · строки 96–105

```
98 Если (!IsObjectValid())
100   Возвращает false
103 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
104 Возвращает HostDisplayData->bAllowManualPlacement
```

<a id="sym-805832"></a>

## UDisplayClusterConfiguratorHostNode::CanUserResizeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 107 · function

```
bool UDisplayClusterConfiguratorHostNode::CanUserResizeNode() const
```

AST · строки 107–116

```
109 Если (!IsObjectValid())
111   Возвращает false
114 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
115 Возвращает HostDisplayData->bAllowManualSizing
```

<a id="sym-805833"></a>

## UDisplayClusterConfiguratorHostNode::TransformPointToLocal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 118 · function

```
FVector2D UDisplayClusterConfiguratorHostNode::TransformPointToLocal(FVector2D GlobalPosition) const
```

AST · строки 118–124

```
122 Объявляет — const float ViewScale = GetViewScale();
123 Возвращает GlobalPosition / ViewScale
```

<a id="sym-805834"></a>

## UDisplayClusterConfiguratorHostNode::TransformPointToGlobal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 126 · function

```
FVector2D UDisplayClusterConfiguratorHostNode::TransformPointToGlobal(FVector2D LocalPosition) const
```

AST · строки 126–132

```
130 Объявляет — const float ViewScale = GetViewScale();
131 Возвращает LocalPosition * ViewScale
```

<a id="sym-805835"></a>

## UDisplayClusterConfiguratorHostNode::GetNodeBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 134 · function

```
FBox2D UDisplayClusterConfiguratorHostNode::GetNodeBounds(bool bAsParent) const
```

AST · строки 134–148

```
137 Объявляет — FBox2D Bounds = Super::GetNodeBounds();
141 Если (!bAsParent)
143   Обновляет Bounds.Min операцией -= с FVector2D(VisualMargin.Left, VisualMargin.Top)
144   Обновляет Bounds.Max операцией += с FVector2D(VisualMargin.Right, VisualMargin.Bottom)
147 Возвращает Bounds
```

<a id="sym-805836"></a>

## UDisplayClusterConfiguratorHostNode::GetNodeAlignmentAnchors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 150 · function

```
FNodeAlignmentAnchors UDisplayClusterConfiguratorHostNode::GetNodeAlignmentAnchors(bool bAsParent) const
```

AST · строки 150–163

```
152 Объявляет — FNodeAlignmentAnchors Anchors = Super::GetNodeAlignmentAnchors();
154 Если (!bAsParent)
156   Обновляет Anchors.Top операцией -= с FVector2D(0, VisualMargin.Top)
157   Обновляет Anchors.Bottom операцией += с FVector2D(0, VisualMargin.Bottom)
158   Обновляет Anchors.Left операцией -= с FVector2D(VisualMargin.Left, 0)
159   Обновляет Anchors.Right операцией += с FVector2D(VisualMargin.Right, 0)
162 Возвращает Anchors
```

<a id="sym-805837"></a>

## UDisplayClusterConfiguratorHostNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 164 · function

```
bool UDisplayClusterConfiguratorHostNode::IsNodeVisible() const
```

AST · строки 164–190

```
166 Если (!IsObjectValid())
168   Возвращает false
171 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
173 Если (HostDisplayData->bIsVisible)
175   Возвращает true
179 Объявляет — bool bIsChildVisible = false;
180 Перебор — for (UDisplayClusterConfiguratorBaseNode* Child : Children)
182   Если (Child->IsNodeVisible())
184     Записывает в bIsChildVisible значение true
185     Выходит из ближайшего цикла или switch — break;
189 Возвращает bIsChildVisible
```

<a id="sym-805838"></a>

## UDisplayClusterConfiguratorHostNode::IsNodeUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 192 · function

```
bool UDisplayClusterConfiguratorHostNode::IsNodeUnlocked() const
```

AST · строки 192–201

```
194 Если (!IsObjectValid())
196   Возвращает false
199 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
200 Возвращает HostDisplayData->bIsUnlocked
```

<a id="sym-805839"></a>

## UDisplayClusterConfiguratorHostNode::DeleteObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 203 · function

```
void UDisplayClusterConfiguratorHostNode::DeleteObject()
```

AST · строки 203–212

```
205 Объявляет — FString HostStr = GetNodeName();
207 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
208 Если (UDisplayClusterConfigurationCluster* Cluster = Cast<UDisplayClusterConfigurationCluster>(HostDisplayData->GetOuter()))
210   Вызывает UE::DisplayClusterConfiguratorClusterUtils::RemoveHost(Cluster, HostStr)
```

<a id="sym-805840"></a>

## UDisplayClusterConfiguratorHostNode::WriteNodeStateToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 214 · function

```
void UDisplayClusterConfiguratorHostNode::WriteNodeStateToObject()
```

AST · строки 214–222

```
216 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
217 Объявляет — const FVector2D LocalPosition = TransformPointToLocal(GetNodePosition());
218 Объявляет — const FVector2D LocalSize = TransformSizeToLocal(GetNodeSize());
220 Записывает в HostDisplayData->Position значение LocalPosition
221 Записывает в HostDisplayData->HostResolution значение LocalSize
```

<a id="sym-805841"></a>

## UDisplayClusterConfiguratorHostNode::ReadNodeStateFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 224 · function

```
void UDisplayClusterConfiguratorHostNode::ReadNodeStateFromObject()
```

AST · строки 224–234

```
226 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
227 Объявляет — const FVector2D GlobalPosition = TransformPointToGlobal(HostDisplayData->Position);
228 Объявляет — const FVector2D GlobalSize = TransformSizeToGlobal(HostDisplayData->HostResolution);
230 Записывает в NodePosX значение GlobalPosition.X
231 Записывает в NodePosY значение GlobalPosition.Y
232 Записывает в NodeWidth значение GlobalSize.X
233 Записывает в NodeHeight значение GlobalSize.Y
```

<a id="sym-805842"></a>

## UDisplayClusterConfiguratorHostNode::OnPostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.cpp, строка 236 · function

```
void UDisplayClusterConfiguratorHostNode::OnPostEditChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 236–293

```
240 Если (!ToolkitPtr.IsValid())
242   Завершает вызов без значения
246 Если (!IsObjectValid())
248   Завершает вызов без значения
251 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
253 Объявляет — const FName& PropertyName = PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName();
255 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationHostDisplayData, Position))
257   Вызывает Modify()
260   Объявляет — const FVector2D GlobalPosition = TransformPointToGlobal(HostDisplayData->Position);
261   Записывает в NodePosX значение GlobalPosition.X
262   Записывает в NodePosY значение GlobalPosition.Y
264   Вызывает UpdateChildNodes()
266 Иначе
266   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationHostDisplayData, HostResolution))
268     Вызывает Modify()
271     Объявляет — const FVector2D GlobalSize = TransformSizeToGlobal(HostDisplayData->HostResolution);
272     Записывает в NodeWidth значение GlobalSize.X
273     Записывает в NodeHeight значение GlobalSize.Y
275   Иначе
275     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationHostDisplayData, bAllowManualPlacement))
278       Если (HostDisplayData->bAllowManualPlacement)
281         Вызывает UpdateObject()
284     Иначе
284       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationHostDisplayData, bAllowManualSizing))
287         Если (HostDisplayData->bAllowManualSizing)
290           Вызывает UpdateObject()
```

<a id="sym-805843"></a>

## UDisplayClusterConfiguratorHostNode::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 19 · prototype

```
void UDisplayClusterConfiguratorHostNode::Initialize(const FString & InNodeName,int32 InNodeZIndex,UObject * InObject,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0806.md#sym-805824)

<a id="sym-805844"></a>

## UDisplayClusterConfiguratorHostNode::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 20 · prototype

```
void UDisplayClusterConfiguratorHostNode::Cleanup()
```

[Разбор связанной реализации](symbols-0806.md#sym-805825)

<a id="sym-805845"></a>

## UDisplayClusterConfiguratorHostNode::CreateVisualWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 23 · prototype

```
TSharedPtr<SGraphNode> UDisplayClusterConfiguratorHostNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0806.md#sym-805826)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-805846"></a>

## UDisplayClusterConfiguratorHostNode::CanUserDeleteNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 24 · function

```
bool UDisplayClusterConfiguratorHostNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-805847"></a>

## UDisplayClusterConfiguratorHostNode::GetHostColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 27 · prototype

```
FLinearColor UDisplayClusterConfiguratorHostNode::GetHostColor() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805827)

<a id="sym-805848"></a>

## UDisplayClusterConfiguratorHostNode::GetHostName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 28 · prototype

```
FText UDisplayClusterConfiguratorHostNode::GetHostName() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805828)

<a id="sym-805849"></a>

## UDisplayClusterConfiguratorHostNode::GetHostOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 29 · prototype

```
FVector2D UDisplayClusterConfiguratorHostNode::GetHostOrigin(bool bInGlobalCoordinates=false) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805829)

<a id="sym-805850"></a>

## UDisplayClusterConfiguratorHostNode::SetHostOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 30 · prototype

```
void UDisplayClusterConfiguratorHostNode::SetHostOrigin(const FVector2D & NewOrigin,bool bInGlobalCoordinates=false)
```

[Разбор связанной реализации](symbols-0806.md#sym-805830)

<a id="sym-805851"></a>

## UDisplayClusterConfiguratorHostNode::CanUserMoveNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 31 · prototype

```
bool UDisplayClusterConfiguratorHostNode::CanUserMoveNode() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805831)

<a id="sym-805852"></a>

## UDisplayClusterConfiguratorHostNode::CanUserResizeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 32 · prototype

```
bool UDisplayClusterConfiguratorHostNode::CanUserResizeNode() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805832)

<a id="sym-805853"></a>

## UDisplayClusterConfiguratorHostNode::TransformPointToLocal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 35 · prototype

```
FVector2D UDisplayClusterConfiguratorHostNode::TransformPointToLocal(FVector2D GlobalPosition) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805833)

Комментарий исходника

```
~ Begin UDisplayClusterConfiguratorBaseNode Interface
```

<a id="sym-805854"></a>

## UDisplayClusterConfiguratorHostNode::TransformPointToGlobal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 36 · prototype

```
FVector2D UDisplayClusterConfiguratorHostNode::TransformPointToGlobal(FVector2D LocalPosition) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805834)

<a id="sym-805855"></a>

## UDisplayClusterConfiguratorHostNode::GetTranslationOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 37 · function

```
FVector2D UDisplayClusterConfiguratorHostNode::GetTranslationOffset() const
```

Возвращает результат GetHostOrigin с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает GetHostOrigin(true)
```

<a id="sym-805856"></a>

## UDisplayClusterConfiguratorHostNode::GetNodeBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 39 · prototype

```
FBox2D UDisplayClusterConfiguratorHostNode::GetNodeBounds(bool bAsParent=false) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805835)

<a id="sym-805857"></a>

## UDisplayClusterConfiguratorHostNode::GetNodeAlignmentAnchors

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 40 · prototype

```
FNodeAlignmentAnchors UDisplayClusterConfiguratorHostNode::GetNodeAlignmentAnchors(bool bAsParent=false) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805836)

<a id="sym-805858"></a>

## UDisplayClusterConfiguratorHostNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 41 · prototype

```
bool UDisplayClusterConfiguratorHostNode::IsNodeVisible() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805837)

<a id="sym-805859"></a>

## UDisplayClusterConfiguratorHostNode::IsNodeUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 42 · prototype

```
bool UDisplayClusterConfiguratorHostNode::IsNodeUnlocked() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805838)

<a id="sym-805860"></a>

## UDisplayClusterConfiguratorHostNode::IsNodeAutoPositioned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 43 · function

```
bool UDisplayClusterConfiguratorHostNode::IsNodeAutoPositioned() const
```

AST · строки 43–43

```
43 Возвращает !CanUserMoveNode()
```

<a id="sym-805861"></a>

## UDisplayClusterConfiguratorHostNode::IsNodeAutosized

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 44 · function

```
bool UDisplayClusterConfiguratorHostNode::IsNodeAutosized() const
```

AST · строки 44–44

```
44 Возвращает !CanUserResizeNode()
```

<a id="sym-805862"></a>

## UDisplayClusterConfiguratorHostNode::CanNodeOverlapSiblings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 45 · function

```
bool UDisplayClusterConfiguratorHostNode::CanNodeOverlapSiblings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-805863"></a>

## UDisplayClusterConfiguratorHostNode::CanNodeEncroachChildBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 46 · function

```
bool UDisplayClusterConfiguratorHostNode::CanNodeEncroachChildBounds() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-805864"></a>

## UDisplayClusterConfiguratorHostNode::DeleteObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 48 · prototype

```
void UDisplayClusterConfiguratorHostNode::DeleteObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805839)

<a id="sym-805865"></a>

## UDisplayClusterConfiguratorHostNode::WriteNodeStateToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 51 · prototype

```
void UDisplayClusterConfiguratorHostNode::WriteNodeStateToObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805840)

<a id="sym-805866"></a>

## UDisplayClusterConfiguratorHostNode::ReadNodeStateFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 52 · prototype

```
void UDisplayClusterConfiguratorHostNode::ReadNodeStateFromObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805841)

<a id="sym-805867"></a>

## UDisplayClusterConfiguratorHostNode::OnPostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorHostNode.h, строка 56 · prototype

```
void UDisplayClusterConfiguratorHostNode::OnPostEditChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0806.md#sym-805842)

<a id="sym-805868"></a>

## UDisplayClusterConfiguratorViewportNode::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 21 · function

```
void UDisplayClusterConfiguratorViewportNode::Initialize(const FString & InNodeName,int32 InNodeZIndex,UObject * InObject,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 21–29

```
23 Вызывает UDisplayClusterConfiguratorBaseNode::Initialize(InNodeName, InNodeZIndex, InObject, InToolkit)
25 Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
26 Вызывает CfgViewport->OnPostEditChangeChainProperty.Add(UDisplayClusterConfigurationViewport::FOnPostEditChangeChainProperty::FDelegate::CreateUObject(this, &UDisplayClusterConfiguratorViewportNode::OnPostEditChangeChainProperty))
28 Записывает в ViewportVM значение MakeShareable(new FDisplayClusterConfiguratorViewportViewModel(CfgViewport))
```

<a id="sym-805869"></a>

## UDisplayClusterConfiguratorViewportNode::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 31 · function

```
void UDisplayClusterConfiguratorViewportNode::Cleanup()
```

AST · строки 31–38

```
33 Если (ObjectToEdit.IsValid())
35   Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
36   Вызывает CfgViewport->OnPostEditChangeChainProperty.RemoveAll(this)
```

<a id="sym-805870"></a>

## UDisplayClusterConfiguratorViewportNode::CreateVisualWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 40 · function

```
TSharedPtr<SGraphNode> UDisplayClusterConfiguratorViewportNode::CreateVisualWidget()
```

AST · строки 40–43

```
42 Возвращает SNew(SDisplayClusterConfiguratorViewportNode, this, ToolkitPtr.Pin().ToSharedRef())
```

<a id="sym-805871"></a>

## UDisplayClusterConfiguratorViewportNode::ResizeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 45 · function

```
void UDisplayClusterConfiguratorViewportNode::ResizeNode(const FVector2f & NewSize)
```

AST · строки 45–71

```
52 Объявляет — const FDisplayClusterConfigurationViewport_RemapData& CfgRemap = GetCfgViewportRemap();
53 Объявляет — const FMatrix2x2 RotMat = GetSizeRotationMatrix(CfgRemap.Angle);
55 Объявляет — FVector2f CorrectedNewSize = NewSize;
56 Если (IsRotationAngleDegenerate(CfgRemap.Angle) || RotMat.Determinant() == 0.0f)
59   Записывает в CorrectedNewSize значение FVector2f(NewSize.GetMin())
61 Иначе
63   Объявляет — const FMatrix2x2 InvRotMat = RotMat.Inverse();
64   Объявляет — const FVector2f UnrotatedSize = InvRotMat.TransformVector(NewSize);
65   Объявляет — const FVector2f ClampedSize = UnrotatedSize.ClampAxes(UDisplayClusterConfigurationViewport::ViewportMinimumSize, UDisplayClusterConfigurationViewport::ViewportMaximumSize);
67   Записывает в CorrectedNewSize значение RotMat.TransformVector(ClampedSize)
70 Вызывает UDisplayClusterConfiguratorBaseNode::ResizeNode(CorrectedNewSize)
```

<a id="sym-805872"></a>

## UDisplayClusterConfiguratorViewportNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 73 · function

```
bool UDisplayClusterConfiguratorViewportNode::IsNodeVisible() const
```

AST · строки 73–82

```
75 Если (!IsObjectValid())
77   Возвращает false
80 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
81 Возвращает Viewport->bIsVisible
```

<a id="sym-805873"></a>

## UDisplayClusterConfiguratorViewportNode::IsNodeUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 84 · function

```
bool UDisplayClusterConfiguratorViewportNode::IsNodeUnlocked() const
```

AST · строки 84–93

```
86 Если (!IsObjectValid())
88   Возвращает false
91 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
92 Возвращает Viewport->bIsUnlocked
```

<a id="sym-805874"></a>

## UDisplayClusterConfiguratorViewportNode::DeleteObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 95 · function

```
void UDisplayClusterConfiguratorViewportNode::DeleteObject()
```

AST · строки 95–104

```
97 Если (!IsObjectValid())
99   Завершает вызов без значения
102 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
103 Вызывает UE::DisplayClusterConfiguratorClusterUtils::RemoveViewportFromClusterNode(Viewport)
```

<a id="sym-805875"></a>

## UDisplayClusterConfiguratorViewportNode::WriteNodeStateToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 106 · function

```
void UDisplayClusterConfiguratorViewportNode::WriteNodeStateToObject()
```

AST · строки 106–137

```
108 Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
109 Объявляет — const FVector2D LocalPosition = GetNodeLocalPosition();
110 Объявляет — const FVector2D LocalSize = TransformSizeToLocal(GetNodeSize());
114 Объявляет — const FDisplayClusterConfigurationViewport_RemapData& CfgRemap = GetCfgViewportRemap();
115 Объявляет — const FMatrix2x2 RotMat = GetSizeRotationMatrix(CfgRemap.Angle);
117 Объявляет — FVector2D UnrotatedSize;
118 Если (IsRotationAngleDegenerate(CfgRemap.Angle) || RotMat.Determinant() == 0.0f)
124   Объявляет — constexpr float TwoOverRootTwo = 2.0f * UE_INV_SQRT_2;
126   Записывает в UnrotatedSize.Y значение TwoOverRootTwo * LocalSize.X / (1 + ViewportAspectRatio)
127   Записывает в UnrotatedSize.X значение UnrotatedSize.Y * ViewportAspectRatio
129 Иначе
131   Объявляет — const FMatrix2x2 InvRotMat = RotMat.Inverse();
132   Записывает в UnrotatedSize значение InvRotMat.TransformVector(LocalSize)
135 Объявляет — FDisplayClusterConfigurationRectangle NewRegion(LocalPosition.X, LocalPosition.Y, UnrotatedSize.X, UnrotatedSize.Y);
136 Вызывает ViewportVM->SetRegion(NewRegion)
```

<a id="sym-805876"></a>

## UDisplayClusterConfiguratorViewportNode::ReadNodeStateFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 139 · function

```
void UDisplayClusterConfiguratorViewportNode::ReadNodeStateFromObject()
```

AST · строки 139–155

```
141 Объявляет — const FDisplayClusterConfigurationRectangle& CfgRegion = GetCfgViewportRegion();
142 Объявляет — const FDisplayClusterConfigurationViewport_RemapData& CfgRemap = GetCfgViewportRemap();
144 Объявляет — const FVector2D GlobalPosition = TransformPointToGlobal(FVector2D(CfgRegion.X, CfgRegion.Y));
145 Объявляет — const FVector2D GlobalSize = TransformSizeToGlobal(FVector2D(CfgRegion.W, CfgRegion.H));
147 Объявляет — const FMatrix2x2 RotMat = GetSizeRotationMatrix(CfgRemap.Angle);
148 Объявляет — const FVector2D RotatedSize = RotMat.TransformVector(GlobalSize);
150 Записывает в NodePosX значение GlobalPosition.X
151 Записывает в NodePosY значение GlobalPosition.Y
152 Записывает в NodeWidth значение FMath::RoundToInt(RotatedSize.X)
153 Записывает в NodeHeight значение FMath::RoundToInt(RotatedSize.Y)
154 Записывает в ViewportAspectRatio значение (float)CfgRegion.W / (float)CfgRegion.H
```

<a id="sym-805877"></a>

## UDisplayClusterConfiguratorViewportNode::GetCfgViewportRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 157 · function

```
const FDisplayClusterConfigurationRectangle & UDisplayClusterConfiguratorViewportNode::GetCfgViewportRegion() const
```

Границы Ctags · строки 157–161

```
159 Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
160 Возвращает CfgViewport->Region
```

<a id="sym-805878"></a>

## UDisplayClusterConfiguratorViewportNode::GetCfgViewportRemap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 164 · function

```
const FDisplayClusterConfigurationViewport_RemapData & UDisplayClusterConfiguratorViewportNode::GetCfgViewportRemap() const
```

Границы Ctags · строки 164–168

```
166 Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
167 Возвращает CfgViewport->ViewportRemap.BaseRemap
```

<a id="sym-805879"></a>

## UDisplayClusterConfiguratorViewportNode::IsFixedAspectRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 170 · function

```
bool UDisplayClusterConfiguratorViewportNode::IsFixedAspectRatio() const
```

AST · строки 170–179

```
172 Если (!IsObjectValid())
174   Возвращает false
177 Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
178 Возвращает CfgViewport->bFixedAspectRatio
```

<a id="sym-805880"></a>

## UDisplayClusterConfiguratorViewportNode::RotateViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 181 · function

```
void UDisplayClusterConfiguratorViewportNode::RotateViewport(float InRotation)
```

AST · строки 181–191

```
183 Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
185 Объявляет — FDisplayClusterConfigurationViewport_RemapData NewRemap(CfgViewport->ViewportRemap.BaseRemap);
186 Записывает в NewRemap.Angle значение FRotator::ClampAxis(CfgViewport->ViewportRemap.BaseRemap.Angle + InRotation)
188 Вызывает ViewportVM->SetRemap(NewRemap)
190 Вызывает ReadNodeStateFromObject()
```

<a id="sym-805881"></a>

## UDisplayClusterConfiguratorViewportNode::FlipViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 193 · function

```
void UDisplayClusterConfiguratorViewportNode::FlipViewport(bool bFlipHorizontal,bool bFlipVertical)
```

AST · строки 193–209

```
195 Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
197 Объявляет — FDisplayClusterConfigurationViewport_RemapData NewRemap(CfgViewport->ViewportRemap.BaseRemap);
198 Если (bFlipHorizontal)
200   Записывает в NewRemap.bFlipH значение !CfgViewport->ViewportRemap.BaseRemap.bFlipH
203 Если (bFlipVertical)
205   Записывает в NewRemap.bFlipV значение !CfgViewport->ViewportRemap.BaseRemap.bFlipV
208 Вызывает ViewportVM->SetRemap(NewRemap)
```

<a id="sym-805882"></a>

## UDisplayClusterConfiguratorViewportNode::ResetTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 211 · function

```
void UDisplayClusterConfiguratorViewportNode::ResetTransform()
```

AST · строки 211–222

```
213 Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
215 Объявляет — FDisplayClusterConfigurationViewport_RemapData NewRemap(CfgViewport->ViewportRemap.BaseRemap);
217 Записывает в NewRemap.Angle значение 0.0f
218 Записывает в NewRemap.bFlipH значение false
219 Записывает в NewRemap.bFlipV значение false
221 Вызывает ViewportVM->SetRemap(NewRemap)
```

<a id="sym-805883"></a>

## UDisplayClusterConfiguratorViewportNode::GetPreviewTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 224 · function

```
UTexture * UDisplayClusterConfiguratorViewportNode::GetPreviewTexture() const
```

AST · строки 224–242

```
226 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
227 Вызывает check(Toolkit.IsValid())
229 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(Toolkit->GetPreviewActor()))
231   Если (IDisplayClusterViewportManager* ViewportManager = RootActor->GetViewportManager())
233     Объявляет — const FString ViewportId = GetNodeName();
234     Если (IDisplayClusterViewport* Viewport = ViewportManager->FindViewport(ViewportId))
236       Возвращает Viewport->GetViewportPreview().GetPreviewTextureRenderTarget2D()
241 Возвращает nullptr
```

<a id="sym-805884"></a>

## UDisplayClusterConfiguratorViewportNode::OnPostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 244 · function

```
void UDisplayClusterConfiguratorViewportNode::OnPostEditChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 244–297

```
248 Если (!ToolkitPtr.IsValid())
250   Завершает вызов без значения
254 Если (!IsObjectValid())
256   Завершает вызов без значения
260 Если ((PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive) == 0)
262   Завершает вызов без значения
265 Объявляет — const UDisplayClusterConfigurationViewport* CfgViewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
267 Объявляет — const FName& PropertyName = PropertyChangedEvent.GetPropertyName();
269 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, X) || PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, Y))
272   Вызывает Modify()
275   Объявляет — const FVector2D GlobalPosition = TransformPointToGlobal(FVector2D(CfgViewport->Region.X, CfgViewport->Region.Y));
276   Записывает в NodePosX значение GlobalPosition.X
277   Записывает в NodePosY значение GlobalPosition.Y
279 Иначе
279   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, W) || PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, H) || PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_RemapData, Angle))
283     Вызывает Modify()
286     Объявляет — const FDisplayClusterConfigurationViewport_RemapData& CfgRemap = GetCfgViewportRemap();
288     Объявляет — const FVector2D GlobalSize = TransformSizeToGlobal(FVector2D(CfgViewport->Region.W, CfgViewport->Region.H));
290     Объявляет — const FMatrix2x2 RotMat = GetSizeRotationMatrix(CfgRemap.Angle);
291     Объявляет — const FVector2D RotatedSize = RotMat.TransformVector(GlobalSize);
293     Записывает в NodeWidth значение FMath::RoundToInt(RotatedSize.X)
294     Записывает в NodeHeight значение FMath::RoundToInt(RotatedSize.Y)
295     Записывает в ViewportAspectRatio значение (float)CfgViewport->Region.W / (float)CfgViewport->Region.H
```

<a id="sym-805885"></a>

## UDisplayClusterConfiguratorViewportNode::GetSizeRotationMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 299 · function

```
FMatrix2x2 UDisplayClusterConfiguratorViewportNode::GetSizeRotationMatrix(float AngleInDegrees) const
```

AST · строки 299–307

```
301 Объявляет — float SinAngle, CosAngle;
302 Вызывает FMath::SinCos(&SinAngle, &CosAngle, FMath::DegreesToRadians(AngleInDegrees))
304 Возвращает FMatrix2x2( FMath::Abs(CosAngle), FMath::Abs(SinAngle), FMath::Abs(SinAngle), FMath::Abs(CosAngle))
```

<a id="sym-805886"></a>

## UDisplayClusterConfiguratorViewportNode::IsRotationAngleDegenerate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.cpp, строка 309 · function

```
bool UDisplayClusterConfiguratorViewportNode::IsRotationAngleDegenerate(float AngleInDegrees) const
```

AST · строки 309–318

```
311 Объявляет — float ClampedAngle = FMath::Fmod(AngleInDegrees, 90.0f);
312 Если (ClampedAngle < 0.f)
314   Обновляет ClampedAngle операцией += с 90
317 Возвращает FMath::Abs(ClampedAngle - 45.0f) < KINDA_SMALL_NUMBER
```

<a id="sym-805887"></a>

## UDisplayClusterConfiguratorViewportNode::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 25 · prototype

```
void UDisplayClusterConfiguratorViewportNode::Initialize(const FString & InNodeName,int32 InNodeZIndex,UObject * InObject,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0806.md#sym-805868)

<a id="sym-805888"></a>

## UDisplayClusterConfiguratorViewportNode::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 26 · prototype

```
void UDisplayClusterConfiguratorViewportNode::Cleanup()
```

[Разбор связанной реализации](symbols-0806.md#sym-805869)

<a id="sym-805889"></a>

## UDisplayClusterConfiguratorViewportNode::CreateVisualWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 29 · prototype

```
TSharedPtr<SGraphNode> UDisplayClusterConfiguratorViewportNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0806.md#sym-805870)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-805890"></a>

## UDisplayClusterConfiguratorViewportNode::ResizeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 30 · prototype

```
void UDisplayClusterConfiguratorViewportNode::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-0806.md#sym-805871)

<a id="sym-805891"></a>

## UDisplayClusterConfiguratorViewportNode::CanDuplicateNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 31 · function

```
bool UDisplayClusterConfiguratorViewportNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-805892"></a>

## UDisplayClusterConfiguratorViewportNode::CanUserDeleteNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 32 · function

```
bool UDisplayClusterConfiguratorViewportNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-805893"></a>

## UDisplayClusterConfiguratorViewportNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 36 · prototype

```
bool UDisplayClusterConfiguratorViewportNode::IsNodeVisible() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805872)

Комментарий исходника

```
~ Begin UDisplayClusterConfiguratorBaseNode Interface
```

<a id="sym-805894"></a>

## UDisplayClusterConfiguratorViewportNode::IsNodeUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 37 · prototype

```
bool UDisplayClusterConfiguratorViewportNode::IsNodeUnlocked() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805873)

<a id="sym-805895"></a>

## UDisplayClusterConfiguratorViewportNode::CanNodeOverlapSiblings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 38 · function

```
bool UDisplayClusterConfiguratorViewportNode::CanNodeOverlapSiblings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-805896"></a>

## UDisplayClusterConfiguratorViewportNode::CanNodeHaveNegativePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 39 · function

```
bool UDisplayClusterConfiguratorViewportNode::CanNodeHaveNegativePosition() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-805897"></a>

## UDisplayClusterConfiguratorViewportNode::DeleteObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 41 · prototype

```
void UDisplayClusterConfiguratorViewportNode::DeleteObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805874)

<a id="sym-805898"></a>

## UDisplayClusterConfiguratorViewportNode::CanAlignWithParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 44 · function

```
bool UDisplayClusterConfiguratorViewportNode::CanAlignWithParent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-805899"></a>

## UDisplayClusterConfiguratorViewportNode::WriteNodeStateToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 45 · prototype

```
void UDisplayClusterConfiguratorViewportNode::WriteNodeStateToObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805875)

<a id="sym-805900"></a>

## UDisplayClusterConfiguratorViewportNode::ReadNodeStateFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 46 · prototype

```
void UDisplayClusterConfiguratorViewportNode::ReadNodeStateFromObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805876)

<a id="sym-805901"></a>

## UDisplayClusterConfiguratorViewportNode::GetCfgViewportRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 51 · prototype

```
const FDisplayClusterConfigurationRectangle & UDisplayClusterConfiguratorViewportNode::GetCfgViewportRegion() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805877)

Комментарий исходника

```
Gets the underlying viewport configuration's region
```

<a id="sym-805902"></a>

## UDisplayClusterConfiguratorViewportNode::GetCfgViewportRemap

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 54 · prototype

```
const FDisplayClusterConfigurationViewport_RemapData & UDisplayClusterConfiguratorViewportNode::GetCfgViewportRemap() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805878)

Комментарий исходника

```
Gets the underlying viewport configuration's base remapping configuration
```

<a id="sym-805903"></a>

## UDisplayClusterConfiguratorViewportNode::IsFixedAspectRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 57 · prototype

```
bool UDisplayClusterConfiguratorViewportNode::IsFixedAspectRatio() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805879)

Комментарий исходника

```
Gets whether the aspect ratio of the viewport's region is fixed
```

<a id="sym-805904"></a>

## UDisplayClusterConfiguratorViewportNode::RotateViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 60 · prototype

```
void UDisplayClusterConfiguratorViewportNode::RotateViewport(float InRotation)
```

[Разбор связанной реализации](symbols-0806.md#sym-805880)

Комментарий исходника

```
Rotates the viewport by the specified angle in degrees
```

<a id="sym-805905"></a>

## UDisplayClusterConfiguratorViewportNode::FlipViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 63 · prototype

```
void UDisplayClusterConfiguratorViewportNode::FlipViewport(bool bFlipHorizontal,bool bFlipVertical)
```

[Разбор связанной реализации](symbols-0806.md#sym-805881)

Комментарий исходника

```
Flips the viewport along the specified axis
```

<a id="sym-805906"></a>

## UDisplayClusterConfiguratorViewportNode::ResetTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 66 · prototype

```
void UDisplayClusterConfiguratorViewportNode::ResetTransform()
```

[Разбор связанной реализации](symbols-0806.md#sym-805882)

Комментарий исходника

```
Resets the viewport's transform
```

<a id="sym-805907"></a>

## UDisplayClusterConfiguratorViewportNode::GetPreviewTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 69 · prototype

```
UTexture * UDisplayClusterConfiguratorViewportNode::GetPreviewTexture() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805883)

Комментарий исходника

```
Gets the preview texture that has been created for the viewport from the display cluster root actor
```

<a id="sym-805908"></a>

## UDisplayClusterConfiguratorViewportNode::OnPostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 73 · prototype

```
void UDisplayClusterConfiguratorViewportNode::OnPostEditChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0806.md#sym-805884)

Комментарий исходника

```
Raised when a property within the viewport configuration object is changed
```

<a id="sym-805909"></a>

## UDisplayClusterConfiguratorViewportNode::GetSizeRotationMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 76 · prototype

```
FMatrix2x2 UDisplayClusterConfiguratorViewportNode::GetSizeRotationMatrix(float AngleInDegrees) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805885)

Комментарий исходника

```
Gets the "rotation" matrix to use on the viewport's size vector to compute the size of the bounding box encapsulating the rotated viewport
```

<a id="sym-805910"></a>

## UDisplayClusterConfiguratorViewportNode::IsRotationAngleDegenerate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorViewportNode.h, строка 79 · prototype

```
bool UDisplayClusterConfiguratorViewportNode::IsRotationAngleDegenerate(float AngleInDegrees) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805886)

Комментарий исходника

```
Determines if the specified angle will create a degenerate size rotation matrix that has a determinant of 0, which happens at angles of 45 degree intervals
```

<a id="sym-805911"></a>

## UDisplayClusterConfiguratorWindowNode::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 15 · function

```
void UDisplayClusterConfiguratorWindowNode::Initialize(const FString & InNodeName,int32 InNodeZIndex,UObject * InObject,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 15–23

```
17 Вызывает UDisplayClusterConfiguratorBaseNode::Initialize(InNodeName, InNodeZIndex, InObject, InToolkit)
19 Объявляет — UDisplayClusterConfigurationClusterNode* CfgNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
20 Вызывает CfgNode->OnPostEditChangeChainProperty.Add(UDisplayClusterConfigurationViewport::FOnPostEditChangeChainProperty::FDelegate::CreateUObject(this, &UDisplayClusterConfiguratorWindowNode::OnPostEditChangeChainProperty))
22 Записывает в ClusterNodeVM значение MakeShareable(new FDisplayClusterConfiguratorClusterNodeViewModel(CfgNode))
```

<a id="sym-805912"></a>

## UDisplayClusterConfiguratorWindowNode::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 25 · function

```
void UDisplayClusterConfiguratorWindowNode::Cleanup()
```

AST · строки 25–32

```
27 Если (ObjectToEdit.IsValid())
29   Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
30   Вызывает ClusterNode->OnPostEditChangeChainProperty.RemoveAll(this)
```

<a id="sym-805913"></a>

## UDisplayClusterConfiguratorWindowNode::CreateVisualWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 34 · function

```
TSharedPtr<SGraphNode> UDisplayClusterConfiguratorWindowNode::CreateVisualWidget()
```

AST · строки 34–37

```
36 Возвращает SNew(SDisplayClusterConfiguratorWindowNode, this, ToolkitPtr.Pin().ToSharedRef())
36 Операция — ;
```

<a id="sym-805914"></a>

## UDisplayClusterConfiguratorWindowNode::GetCfgWindowRect

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 39 · function

```
const FDisplayClusterConfigurationRectangle & UDisplayClusterConfiguratorWindowNode::GetCfgWindowRect() const
```

Границы Ctags · строки 39–43

```
41 Объявляет — UDisplayClusterConfigurationClusterNode* CfgClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
42 Возвращает CfgClusterNode->WindowRect
```

<a id="sym-805915"></a>

## UDisplayClusterConfiguratorWindowNode::GetCfgHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 45 · function

```
FString UDisplayClusterConfiguratorWindowNode::GetCfgHost() const
```

AST · строки 45–54

```
47 Если (!IsObjectValid())
49   Возвращает TEXT("")
52 Объявляет — UDisplayClusterConfigurationClusterNode* CfgClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
53 Возвращает CfgClusterNode->Host
```

<a id="sym-805916"></a>

## UDisplayClusterConfiguratorWindowNode::GetPreviewImagePath

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 56 · function

```
const FString & UDisplayClusterConfiguratorWindowNode::GetPreviewImagePath() const
```

Границы Ctags · строки 56–60

```
58 Объявляет — UDisplayClusterConfigurationClusterNode* CfgClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
59 Возвращает CfgClusterNode->PreviewImage.ImagePath
```

<a id="sym-805917"></a>

## UDisplayClusterConfiguratorWindowNode::IsFixedAspectRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 62 · function

```
bool UDisplayClusterConfiguratorWindowNode::IsFixedAspectRatio() const
```

AST · строки 62–71

```
64 Если (!IsObjectValid())
66   Возвращает false
69 Объявляет — UDisplayClusterConfigurationClusterNode* CfgClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
70 Возвращает CfgClusterNode->bFixedAspectRatio
```

<a id="sym-805918"></a>

## UDisplayClusterConfiguratorWindowNode::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 73 · function

```
bool UDisplayClusterConfiguratorWindowNode::IsPrimary() const
```

AST · строки 73–82

```
75 Если (!IsObjectValid())
77   Возвращает false
80 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
81 Возвращает UE::DisplayClusterConfiguratorClusterUtils::IsClusterNodePrimary(ClusterNode)
```

<a id="sym-805919"></a>

## UDisplayClusterConfiguratorWindowNode::RegisterOnPreviewImageChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 84 · function

```
FDelegateHandle UDisplayClusterConfiguratorWindowNode::RegisterOnPreviewImageChanged(const FOnPreviewImageChangedDelegate & Delegate)
```

Возвращает результат PreviewImageChanged.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает PreviewImageChanged.Add(Delegate)
```

<a id="sym-805920"></a>

## UDisplayClusterConfiguratorWindowNode::UnregisterOnPreviewImageChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 89 · function

```
void UDisplayClusterConfiguratorWindowNode::UnregisterOnPreviewImageChanged(FDelegateHandle DelegateHandle)
```

Передаёт управление PreviewImageChanged.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает PreviewImageChanged.Remove(DelegateHandle)
```

<a id="sym-805921"></a>

## UDisplayClusterConfiguratorWindowNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 94 · function

```
bool UDisplayClusterConfiguratorWindowNode::IsNodeVisible() const
```

AST · строки 94–120

```
96 Если (!IsObjectValid())
98   Возвращает false
101 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
103 Если (ClusterNode->bIsVisible)
105   Возвращает true
109 Объявляет — bool bIsChildVisible = false;
110 Перебор — for (UDisplayClusterConfiguratorBaseNode* Child : Children)
112   Если (Child->IsNodeVisible())
114     Записывает в bIsChildVisible значение true
115     Выходит из ближайшего цикла или switch — break;
119 Возвращает bIsChildVisible
```

<a id="sym-805922"></a>

## UDisplayClusterConfiguratorWindowNode::IsNodeUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 122 · function

```
bool UDisplayClusterConfiguratorWindowNode::IsNodeUnlocked() const
```

AST · строки 122–131

```
124 Если (!IsObjectValid())
126   Возвращает false
129 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
130 Возвращает ClusterNode->bIsUnlocked
```

<a id="sym-805923"></a>

## UDisplayClusterConfiguratorWindowNode::CanNodeExceedParentBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 133 · function

```
bool UDisplayClusterConfiguratorWindowNode::CanNodeExceedParentBounds() const
```

AST · строки 133–140

```
135 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
136 Вызывает check(Toolkit.IsValid())
138 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
139 Возвращает !OutputMapping->GetOutputMappingSettings().bKeepClusterNodesInHosts
```

<a id="sym-805924"></a>

## UDisplayClusterConfiguratorWindowNode::DeleteObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 142 · function

```
void UDisplayClusterConfiguratorWindowNode::DeleteObject()
```

AST · строки 142–151

```
144 Если (!IsObjectValid())
146   Завершает вызов без значения
149 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
150 Вызывает UE::DisplayClusterConfiguratorClusterUtils::RemoveClusterNodeFromCluster(ClusterNode)
```

<a id="sym-805925"></a>

## UDisplayClusterConfiguratorWindowNode::WriteNodeStateToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 153 · function

```
void UDisplayClusterConfiguratorWindowNode::WriteNodeStateToObject()
```

AST · строки 153–161

```
155 Объявляет — UDisplayClusterConfigurationClusterNode* CfgClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
156 Объявляет — const FVector2D LocalPosition = GetNodeLocalPosition();
157 Объявляет — const FVector2D LocalSize = TransformSizeToLocal(GetNodeSize());
159 Объявляет — FDisplayClusterConfigurationRectangle NewWindowRect(LocalPosition.X, LocalPosition.Y, LocalSize.X, LocalSize.Y);
160 Вызывает ClusterNodeVM->SetWindowRect(NewWindowRect)
```

<a id="sym-805926"></a>

## UDisplayClusterConfiguratorWindowNode::ReadNodeStateFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 163 · function

```
void UDisplayClusterConfiguratorWindowNode::ReadNodeStateFromObject()
```

AST · строки 163–173

```
165 Объявляет — const FDisplayClusterConfigurationRectangle& WindowRect = GetCfgWindowRect();
166 Объявляет — const FVector2D GlobalPosition = TransformPointToGlobal(FVector2D(WindowRect.X, WindowRect.Y));
167 Объявляет — const FVector2D GlobalSize = TransformSizeToGlobal(FVector2D(WindowRect.W, WindowRect.H));
169 Записывает в NodePosX значение GlobalPosition.X
170 Записывает в NodePosY значение GlobalPosition.Y
171 Записывает в NodeWidth значение GlobalSize.X
172 Записывает в NodeHeight значение GlobalSize.Y
```

<a id="sym-805927"></a>

## UDisplayClusterConfiguratorWindowNode::OnPostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.cpp, строка 175 · function

```
void UDisplayClusterConfiguratorWindowNode::OnPostEditChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 175–230

```
179 Если (!ToolkitPtr.IsValid())
181   Завершает вызов без значения
185 Если (!IsObjectValid())
187   Завершает вызов без значения
190 Объявляет — UDisplayClusterConfigurationClusterNode* CfgClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
192 Объявляет — const FName& PropertyName = PropertyChangedEvent.GetPropertyName();
194 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, X) || PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, Y))
197   Вызывает Modify()
200   Объявляет — const FVector2D GlobalPosition = TransformPointToGlobal(FVector2D(CfgClusterNode->WindowRect.X, CfgClusterNode->WindowRect.Y));
202   Записывает в NodePosX значение GlobalPosition.X
203   Записывает в NodePosY значение GlobalPosition.Y
205   Вызывает UpdateChildNodes()
207 Иначе
207   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, W) || PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, H))
210     Вызывает Modify()
213     Объявляет — const FVector2D GlobalSize = TransformSizeToGlobal(FVector2D(CfgClusterNode->WindowRect.W, CfgClusterNode->WindowRect.H));
214     Записывает в NodeWidth значение GlobalSize.X
215     Записывает в NodeHeight значение GlobalSize.Y
217   Иначе
217     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, Host))
221       Если (ToolkitPtr.IsValid())
223         Вызывает ToolkitPtr.Pin()->ClusterChanged()
226     Иначе
226       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationExternalImage, ImagePath))
228         Вызывает PreviewImageChanged.Broadcast()
```

<a id="sym-805928"></a>

## UDisplayClusterConfiguratorWindowNode::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 20 · prototype

```
UDisplayClusterConfiguratorWindowNode::DECLARE_MULTICAST_DELEGATE(FOnPreviewImageChanged)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreviewImageChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-805929"></a>

## UDisplayClusterConfiguratorWindowNode::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 24 · prototype

```
void UDisplayClusterConfiguratorWindowNode::Initialize(const FString & InNodeName,int32 InNodeZIndex,UObject * InObject,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0806.md#sym-805911)

<a id="sym-805930"></a>

## UDisplayClusterConfiguratorWindowNode::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 25 · prototype

```
void UDisplayClusterConfiguratorWindowNode::Cleanup()
```

[Разбор связанной реализации](symbols-0806.md#sym-805912)

<a id="sym-805931"></a>

## UDisplayClusterConfiguratorWindowNode::CreateVisualWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 28 · prototype

```
TSharedPtr<SGraphNode> UDisplayClusterConfiguratorWindowNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0806.md#sym-805913)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-805932"></a>

## UDisplayClusterConfiguratorWindowNode::CanDuplicateNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 29 · function

```
bool UDisplayClusterConfiguratorWindowNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-805933"></a>

## UDisplayClusterConfiguratorWindowNode::CanUserDeleteNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 30 · function

```
bool UDisplayClusterConfiguratorWindowNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-805934"></a>

## UDisplayClusterConfiguratorWindowNode::GetCfgWindowRect

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 33 · prototype

```
const FDisplayClusterConfigurationRectangle & UDisplayClusterConfiguratorWindowNode::GetCfgWindowRect() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805914)

<a id="sym-805935"></a>

## UDisplayClusterConfiguratorWindowNode::GetCfgHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 34 · prototype

```
FString UDisplayClusterConfiguratorWindowNode::GetCfgHost() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805915)

<a id="sym-805936"></a>

## UDisplayClusterConfiguratorWindowNode::GetPreviewImagePath

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 35 · prototype

```
const FString & UDisplayClusterConfiguratorWindowNode::GetPreviewImagePath() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805916)

<a id="sym-805937"></a>

## UDisplayClusterConfiguratorWindowNode::IsFixedAspectRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 36 · prototype

```
bool UDisplayClusterConfiguratorWindowNode::IsFixedAspectRatio() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805917)

<a id="sym-805938"></a>

## UDisplayClusterConfiguratorWindowNode::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 37 · prototype

```
bool UDisplayClusterConfiguratorWindowNode::IsPrimary() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805918)

<a id="sym-805939"></a>

## UDisplayClusterConfiguratorWindowNode::RegisterOnPreviewImageChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 39 · prototype

```
FDelegateHandle UDisplayClusterConfiguratorWindowNode::RegisterOnPreviewImageChanged(const FOnPreviewImageChangedDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0806.md#sym-805919)

<a id="sym-805940"></a>

## UDisplayClusterConfiguratorWindowNode::UnregisterOnPreviewImageChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 40 · prototype

```
void UDisplayClusterConfiguratorWindowNode::UnregisterOnPreviewImageChanged(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0806.md#sym-805920)

<a id="sym-805941"></a>

## UDisplayClusterConfiguratorWindowNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 43 · prototype

```
bool UDisplayClusterConfiguratorWindowNode::IsNodeVisible() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805921)

Комментарий исходника

```
~ Begin UDisplayClusterConfiguratorBaseNode Interface
```

<a id="sym-805942"></a>

## UDisplayClusterConfiguratorWindowNode::IsNodeUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 44 · prototype

```
bool UDisplayClusterConfiguratorWindowNode::IsNodeUnlocked() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805922)

<a id="sym-805943"></a>

## UDisplayClusterConfiguratorWindowNode::CanNodeOverlapSiblings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 45 · function

```
bool UDisplayClusterConfiguratorWindowNode::CanNodeOverlapSiblings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-805944"></a>

## UDisplayClusterConfiguratorWindowNode::CanNodeExceedParentBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 46 · prototype

```
bool UDisplayClusterConfiguratorWindowNode::CanNodeExceedParentBounds() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805923)

<a id="sym-805945"></a>

## UDisplayClusterConfiguratorWindowNode::DeleteObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 48 · prototype

```
void UDisplayClusterConfiguratorWindowNode::DeleteObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805924)

<a id="sym-805946"></a>

## UDisplayClusterConfiguratorWindowNode::CanAlignWithParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 51 · function

```
bool UDisplayClusterConfiguratorWindowNode::CanAlignWithParent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-805947"></a>

## UDisplayClusterConfiguratorWindowNode::WriteNodeStateToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 52 · prototype

```
void UDisplayClusterConfiguratorWindowNode::WriteNodeStateToObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805925)

<a id="sym-805948"></a>

## UDisplayClusterConfiguratorWindowNode::ReadNodeStateFromObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 53 · prototype

```
void UDisplayClusterConfiguratorWindowNode::ReadNodeStateFromObject()
```

[Разбор связанной реализации](symbols-0806.md#sym-805926)

<a id="sym-805949"></a>

## UDisplayClusterConfiguratorWindowNode::OnPostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/EdNodes/DisplayClusterConfiguratorWindowNode.h, строка 57 · prototype

```
void UDisplayClusterConfiguratorWindowNode::OnPostEditChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0806.md#sym-805927)

<a id="sym-805950"></a>

## SAlignmentRuler::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 19 · function

```
void SAlignmentRuler::Construct(const FArguments & InArgs)
```

AST · строки 19–46

```
21 Записывает в Orientation значение InArgs._Orientation
22 Записывает в Length значение InArgs._Length
23 Записывает в Thickness значение InArgs._Thickness
25 Операция — ChildSlot [ SNew(SBorder) .Padding(FMargin(0.5f)) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(InArgs._ColorAndOpacity) [ SAssignNew(BoxWidget, SBox) ] ]
36 Если (Orientation.Get(EOrientation::Orient_Horizontal) == EOrientation::Orient_Horizontal)
38   Вызывает BoxWidget->SetWidthOverride(Length)
39   Вызывает BoxWidget->SetHeightOverride(Thickness)
41 Иначе
43   Вызывает BoxWidget->SetWidthOverride(Thickness)
44   Вызывает BoxWidget->SetHeightOverride(Length)
```

<a id="sym-805951"></a>

## SAlignmentRuler::SetOrientation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 48 · function

```
void SAlignmentRuler::SetOrientation(TAttribute<EOrientation> InOrientation)
```

AST · строки 48–61

```
50 Записывает в Orientation значение InOrientation
51 Если (Orientation.Get(EOrientation::Orient_Horizontal) == EOrientation::Orient_Horizontal)
53   Вызывает BoxWidget->SetWidthOverride(Length)
54   Вызывает BoxWidget->SetHeightOverride(Thickness)
56 Иначе
58   Вызывает BoxWidget->SetWidthOverride(Thickness)
59   Вызывает BoxWidget->SetHeightOverride(Length)
```

<a id="sym-805952"></a>

## SAlignmentRuler::GetOrientation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 63 · function

```
EOrientation SAlignmentRuler::GetOrientation() const
```

Возвращает результат Orientation.Get с аргументами EOrientation::Orient_Horizontal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Orientation.Get(EOrientation::Orient_Horizontal)
```

<a id="sym-805953"></a>

## SAlignmentRuler::SetLength

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 68 · function

```
void SAlignmentRuler::SetLength(TAttribute<FOptionalSize> InLength)
```

AST · строки 68–79

```
70 Записывает в Length значение InLength
71 Если (Orientation.Get(EOrientation::Orient_Horizontal) == EOrientation::Orient_Horizontal)
73   Вызывает BoxWidget->SetWidthOverride(Length)
75 Иначе
77   Вызывает BoxWidget->SetHeightOverride(Length)
```

<a id="sym-805954"></a>

## SAlignmentRuler::SetThickness

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 81 · function

```
void SAlignmentRuler::SetThickness(TAttribute<FOptionalSize> InThickness)
```

AST · строки 81–92

```
83 Записывает в Thickness значение InThickness
84 Если (Orientation.Get(EOrientation::Orient_Horizontal) == EOrientation::Orient_Horizontal)
86   Вызывает BoxWidget->SetHeightOverride(Thickness)
88 Иначе
90   Вызывает BoxWidget->SetWidthOverride(Thickness)
```

<a id="sym-805955"></a>

## SDisplayClusterConfiguratorBaseNode::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 96 · function

```
void SDisplayClusterConfiguratorBaseNode::Construct(const FArguments & InArgs,UDisplayClusterConfiguratorBaseNode * InBaseNode,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 96–106

```
98 Вызывает SGraphNode::Construct()
100 Записывает в ToolkitPtr значение InToolkit
102 Записывает в GraphNode значение InBaseNode
103 Вызывает check(GraphNode)
105 Вызывает SetCursor(TAttribute<TOptional<EMouseCursor::Type>>(this, &SDisplayClusterConfiguratorBaseNode::GetCursor))
```

<a id="sym-805956"></a>

## SDisplayClusterConfiguratorBaseNode::OnCursorQuery

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 108 · function

```
FCursorReply SDisplayClusterConfiguratorBaseNode::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат SWidget::OnCursorQuery с аргументами MyGeometry, CursorEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает SWidget::OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-805957"></a>

## SDisplayClusterConfiguratorBaseNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 113 · function

```
void SDisplayClusterConfiguratorBaseNode::UpdateGraphNode()
```

AST · строки 113–153

```
115 Вызывает InputPins.Empty()
116 Вызывает OutputPins.Empty()
118 Вызывает RightNodeBox.Reset()
119 Вызывает LeftNodeBox.Reset()
121 Записывает в XAlignmentRuler значение SNew(SAlignmentRuler) .Orientation(EOrientation::Orient_Vertical) .Thickness(2) .ColorAndOpacity(FLinearColor::Yellow)
126 Записывает в YAlignmentRuler значение SNew(SAlignmentRuler) .Orientation(EOrientation::Orient_Horizontal) .Thickness(2) .ColorAndOpacity(FLinearColor::Yellow)
131 Вызывает SetVisibility(MakeAttributeSP(this, &SDisplayClusterConfiguratorBaseNode::GetNodeVisibility))
132 Вызывает SetEnabled(MakeAttributeSP(this, &SDisplayClusterConfiguratorBaseNode::IsNodeEnabled))
134 Операция — GetOrAddSlot(ENodeZone::BottomRight) .SlotSize2f(FVector2f(ResizeHandleSize)) .SlotOffset2f(TAttribute<FVector2f>(this, &SDisplayClusterConfiguratorBaseNode::GetReizeHandleOffset)) .VAlign(VAlign_Top) .HAlign(HAlign_Left) .AllowScaling(false) [ SNew(SDisplayClusterConfiguratorLayeringBox) .LayerOffset(DisplayClusterConfiguratorGraphLayers::OrnamentLayerIndex) .Visibility(this, &SDisplayClusterConfiguratorBaseNode::GetResizeHandleVisibility) [ SNew(SDisplayClusterConfiguratorResizer, ToolkitPtr.Pin().ToSharedRef(), SharedThis(this)) .MinimumSize(this, &SDisplayClusterConfiguratorBaseNode::GetNodeMinimumSize) .MaximumSize(this, &SDisplayClusterConfiguratorBaseNode::GetNodeMaximumSize) .IsFixedAspectRatio(this, &SDisplayClusterConfiguratorBaseNode::IsAspectRatioFixed) ] ]
```

<a id="sym-805958"></a>

## SDisplayClusterConfiguratorBaseNode::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 155 · function

```
FVector2D SDisplayClusterConfiguratorBaseNode::ComputeDesiredSize(float) const
```

Возвращает результат GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает GetSize()
```

<a id="sym-805959"></a>

## SDisplayClusterConfiguratorBaseNode::MoveTo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 160 · function

```
void SDisplayClusterConfiguratorBaseNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 160–308

```
162 Если (!IsGraphNodeValid())
164   Завершает вызов без значения
167 Если (!IsNodeUnlocked())
169   Вызывает NodeFilter.Add(SharedThis(this))
170   Завершает вызов без значения
173 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
174 Вызывает check(Toolkit.IsValid())
176 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
178 Объявляет — FVector2f CurrentPosition = FVector2f(GraphNode->NodePosX, GraphNode->NodePosY);
179 Объявляет — const FVector2f Offset = NewPosition - CurrentPosition;
181 Объявляет — UDisplayClusterConfiguratorBaseNode* EdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorBaseNode>();
182 Объявляет — UDisplayClusterConfiguratorBaseNode* ParentEdNode = EdNode->GetParent();
184 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetOwnerPanel()->SelectionManager.GetSelectedNodes();
186 Объявляет — TSet<UDisplayClusterConfiguratorBaseNode*> SelectedBaseNodes;
187 Перебор — for (UObject* SelectedObject : SelectedNodes)
189   Если (UDisplayClusterConfiguratorBaseNode* BaseNode = Cast<UDisplayClusterConfiguratorBaseNode>(SelectedObject))
191     Вызывает SelectedBaseNodes.Add(BaseNode)
196 Объявляет — const bool bIsParentSelected = SelectedBaseNodes.Contains(EdNode->GetParent());
197 Если (bIsParentSelected)
199   Завершает вызов без значения
206 Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
208   Вызывает SGraphNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
212   Если (ParentEdNode && ParentEdNode->IsNodeAutoPositioned())
214     Вызывает ParentEdNode->Modify(bMarkDirty)
217   Вызывает EdNode->UpdateObject()
219   Завершает вызов без значения
222 Объявляет — const bool bIsNodeFiltered = NodeFilter.Contains(SharedThis(this));
223 Если (!bIsNodeFiltered && !EdNode->IsUserInteractingWithNode())
225   Вызывает BeginUserInteraction()
232 Если (!EdNode->IsUserDirectlyInteractingWithNode())
234   Завершает вызов без значения
237 Объявляет — FVector2D BestOffset = FVector2D(Offset);
238 Если (!bIsNodeFiltered)
240   Объявляет — const bool bIsOverlappingAllowed = OutputMapping->GetOutputMappingSettings().bAllowClusterItemOverlap;
244   Перебор — for (UDisplayClusterConfiguratorBaseNode* BaseNode : SelectedBaseNodes)
246     Если (!BaseNode->CanNodeExceedParentBounds() || !BaseNode->CanNodeHaveNegativePosition())
248       Записывает в BestOffset значение BaseNode->FindBoundedOffsetFromParent(BestOffset)
251     Если (!BaseNode->CanNodeOverlapSiblings() && !bIsOverlappingAllowed)
253       Записывает в BestOffset значение BaseNode->FindNonOverlappingOffsetFromParent(BestOffset, SelectedBaseNodes)
258 Объявляет — FVector2f AlignmentOffset = FVector2f::ZeroVector;
259 Если (CanSnapAlign() && CanNodeBeSnapAligned() && !bIsNodeFiltered)
261   Объявляет — const FNodeAlignmentSettings& AlignmentSettings = OutputMapping->GetNodeAlignmentSettings();
263   Объявляет — FNodeAlignmentParams Params;
264   Записывает в Params.bCanSnapSameEdges значение AlignmentSettings.bSnapSameEdges
265   Записывает в Params.bCanSnapAdjacentEdges значение AlignmentSettings.bSnapAdjacentEdges
266   Записывает в Params.SnapProximity значение AlignmentSettings.SnapProximity
267   Записывает в Params.SnapAdjacentEdgesPadding значение AlignmentSettings.AdjacentEdgesSnapPadding
269   Объявляет — FNodeAlignmentPair Alignments = EdNode->GetTranslationAlignments(BestOffset, Params, SelectedBaseNodes);
270   Записывает в AlignmentOffset значение UE::Slate::CastToVector2f(Alignments.GetOffset())
272   Вызывает UpdateAlignmentTarget(XAlignmentTarget, Alignments.XAlignment, Alignments.XAlignment.TargetNode == ParentEdNode)
273   Вызывает UpdateAlignmentTarget(YAlignmentTarget, Alignments.YAlignment, Alignments.YAlignment.TargetNode == ParentEdNode)
275 Иначе
277   Вызывает XAlignmentTarget.TargetNode.Reset()
278   Вызывает YAlignmentTarget.TargetNode.Reset()
281 Вызывает SGraphNode::MoveTo(CurrentPosition + UE::Slate::CastToVector2f(BestOffset) + AlignmentOffset, NodeFilter, bMarkDirty)
286 Если (!bIsNodeFiltered)
288   Перебор — for (UDisplayClusterConfiguratorBaseNode* BaseNode : SelectedBaseNodes)
290     Если (BaseNode != EdNode)
292       Вызывает BaseNode->Modify(bMarkDirty)
293       Обновляет BaseNode->NodePosX операцией += с BestOffset.X + AlignmentOffset.X
294       Обновляет BaseNode->NodePosY операцией += с BestOffset.Y + AlignmentOffset.Y
296       Вызывает BaseNode->UpdateObject()
297       Вызывает BaseNode->UpdateChildNodes()
303 Если (!bIsNodeFiltered)
305   Вызывает EdNode->UpdateObject()
306   Вызывает EdNode->UpdateChildNodes()
```

<a id="sym-805960"></a>

## SDisplayClusterConfiguratorBaseNode::EndUserInteraction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 310 · function

```
void SDisplayClusterConfiguratorBaseNode::EndUserInteraction() const
```

AST · строки 310–327

```
312 Вызывает SGraphNode::EndUserInteraction()
316 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetOwnerPanel()->SelectionManager.GetSelectedNodes();
317 Перебор — for (UObject* SelectedNode : SelectedNodes)
319   Если (UDisplayClusterConfiguratorBaseNode* BaseNode = Cast<UDisplayClusterConfiguratorBaseNode>(SelectedNode))
321     Вызывает BaseNode->ClearUserInteractingWithNode()
325 Записывает в XAlignmentTarget.TargetNode значение nullptr
326 Записывает в YAlignmentTarget.TargetNode значение nullptr
```

<a id="sym-805961"></a>

## SDisplayClusterConfiguratorBaseNode::GetShadowBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 329 · function

```
const FSlateBrush * SDisplayClusterConfiguratorBaseNode::GetShadowBrush(bool bSelected) const
```

Возвращает результат FAppStyle::GetNoBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-805962"></a>

## SDisplayClusterConfiguratorBaseNode::CanBeSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 334 · function

```
bool SDisplayClusterConfiguratorBaseNode::CanBeSelected(const FVector2f & MousePositionInNode) const
```

AST · строки 334–337

```
336 Возвращает IsNodeEnabled() && IsNodeUnlocked()
```

<a id="sym-805963"></a>

## SDisplayClusterConfiguratorBaseNode::ShouldAllowCulling

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 339 · function

```
bool SDisplayClusterConfiguratorBaseNode::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 339–342

```
341 Возвращает false
```

<a id="sym-805964"></a>

## SDisplayClusterConfiguratorBaseNode::GetSortDepth

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 344 · function

```
int32 SDisplayClusterConfiguratorBaseNode::GetSortDepth() const
```

Возвращает результат GetNodeLogicalLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает GetNodeLogicalLayer()
```

<a id="sym-805965"></a>

## SDisplayClusterConfiguratorBaseNode::GetOverlayWidgets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 349 · function

```
TArray<FOverlayWidgetInfo> SDisplayClusterConfiguratorBaseNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 349–361

```
351 Объявляет — TArray<FOverlayWidgetInfo> Widgets = SGraphNode::GetOverlayWidgets(bSelected, WidgetSize);
353 Объявляет — const bool bIsSnapMovingNode = FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton) && FSlateApplication::Get().GetModifierKeys().IsShiftDown();
354 Если (bIsSnapMovingNode)
356   Вызывает AddAlignmentRulerToOverlay(Widgets, XAlignmentRuler, XAlignmentTarget, WidgetSize)
357   Вызывает AddAlignmentRulerToOverlay(Widgets, YAlignmentRuler, YAlignmentTarget, WidgetSize)
360 Возвращает Widgets
```

<a id="sym-805966"></a>

## SDisplayClusterConfiguratorBaseNode::BeginUserInteraction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 363 · function

```
void SDisplayClusterConfiguratorBaseNode::BeginUserInteraction() const
```

AST · строки 363–405

```
366 Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
368   Завершает вызов без значения
371 Если (!IsGraphNodeValid())
373   Завершает вызов без значения
376 Объявляет — UDisplayClusterConfiguratorBaseNode* EdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorBaseNode>();
378 Объявляет — bool bIsInteractingDirectly = false;
379 Объявляет — const FVector2D CursorPos = GetOwnerPanel()->PanelCoordToGraphCoord(GetOwnerPanel()->GetTickSpaceGeometry().AbsoluteToLocal(FSlateApplication::Get().GetCursorPos()));
381 Если (EdNode->GetNodeBounds().IsInside(CursorPos))
383   Записывает в bIsInteractingDirectly значение true
386   Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetOwnerPanel()->SelectionManager.GetSelectedNodes();
387   Объявляет — const int32 EdNodeLayer = EdNode->GetNodeLayer(SelectedNodes);
389   Перебор — for (UObject* SelectedNode : SelectedNodes)
391     Если (UDisplayClusterConfiguratorBaseNode* BaseNode = Cast<UDisplayClusterConfiguratorBaseNode>(SelectedNode))
393       Если (BaseNode->GetNodeBounds().IsInside(CursorPos))
395         Если (BaseNode->GetNodeLayer(SelectedNodes) > EdNodeLayer)
397           Записывает в bIsInteractingDirectly значение false
404 Вызывает EdNode->MarkUserInteractingWithNode(bIsInteractingDirectly)
```

<a id="sym-805967"></a>

## SDisplayClusterConfiguratorBaseNode::SetNodeSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 407 · function

```
void SDisplayClusterConfiguratorBaseNode::SetNodeSize(const FVector2D InLocalSize,bool bFixedAspectRatio)
```

AST · строки 407–471

```
409 Если (!IsGraphNodeValid())
411   Завершает вызов без значения
414 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
415 Вызывает check(Toolkit.IsValid())
417 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
418 Объявляет — const bool bIsOverlappingAllowed = OutputMapping->GetOutputMappingSettings().bAllowClusterItemOverlap;
420 Объявляет — UDisplayClusterConfiguratorBaseNode* EdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorBaseNode>();
421 Объявляет — UDisplayClusterConfiguratorBaseNode* ParentEdNode = EdNode->GetParent();
423 Объявляет — const FVector2D CurrentSize = EdNode->GetNodeSize();
425 Объявляет — FVector2D BestSize = InLocalSize;
426 Если (!EdNode->CanNodeExceedParentBounds())
428   Записывает в BestSize значение EdNode->FindBoundedSizeFromParent(BestSize, bFixedAspectRatio)
431 Если (!EdNode->CanNodeEncroachChildBounds())
433   Записывает в BestSize значение EdNode->FindBoundedSizeFromChildren(BestSize, bFixedAspectRatio)
436 Если (!EdNode->CanNodeOverlapSiblings() && !bIsOverlappingAllowed)
438   Записывает в BestSize значение EdNode->FindNonOverlappingSizeFromParent(BestSize, bFixedAspectRatio)
441 Объявляет — FVector2D AlignmentOffset = FVector2D::ZeroVector;
442 Если (CanSnapAlign() && CanNodeBeSnapAligned())
444   Объявляет — const FNodeAlignmentSettings& AlignmentSettings = OutputMapping->GetNodeAlignmentSettings();
446   Объявляет — FNodeAlignmentParams Params;
447   Записывает в Params.bCanSnapSameEdges значение AlignmentSettings.bSnapSameEdges
448   Записывает в Params.bCanSnapAdjacentEdges значение AlignmentSettings.bSnapAdjacentEdges
449   Записывает в Params.SnapProximity значение AlignmentSettings.SnapProximity
450   Записывает в Params.SnapAdjacentEdgesPadding значение AlignmentSettings.AdjacentEdgesSnapPadding
452   Объявляет — FNodeAlignmentPair Alignments = EdNode->GetResizeAlignments(BestSize - CurrentSize, Params);
453   Записывает в AlignmentOffset значение Alignments.GetOffset()
455   Вызывает UpdateAlignmentTarget(XAlignmentTarget, Alignments.XAlignment, Alignments.XAlignment.TargetNode == ParentEdNode)
456   Вызывает UpdateAlignmentTarget(YAlignmentTarget, Alignments.YAlignment, Alignments.YAlignment.TargetNode == ParentEdNode)
459   Записывает в AlignmentOffset.X значение FMath::Max(AlignmentOffset.X, -BestSize.X)
460   Записывает в AlignmentOffset.Y значение FMath::Max(AlignmentOffset.Y, -BestSize.Y)
463 Вызывает GraphNode->ResizeNode(UE::Slate::FDeprecateVector2DParameter(BestSize + AlignmentOffset))
467 Если (ParentEdNode && ParentEdNode->IsNodeAutoPositioned())
469   Вызывает ParentEdNode->Modify()
```

<a id="sym-805968"></a>

## SDisplayClusterConfiguratorBaseNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 473 · function

```
bool SDisplayClusterConfiguratorBaseNode::IsNodeVisible() const
```

AST · строки 473–482

```
475 Если (!IsGraphNodeValid())
477   Возвращает false
480 Объявляет — UDisplayClusterConfiguratorBaseNode* EdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorBaseNode>();
481 Возвращает EdNode->IsNodeVisible()
```

<a id="sym-805969"></a>

## SDisplayClusterConfiguratorBaseNode::IsNodeEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 484 · function

```
bool SDisplayClusterConfiguratorBaseNode::IsNodeEnabled() const
```

AST · строки 484–493

```
486 Если (!IsGraphNodeValid())
488   Возвращает false
491 Объявляет — UDisplayClusterConfiguratorBaseNode* EdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorBaseNode>();
492 Возвращает EdNode->IsNodeEnabled()
```

<a id="sym-805970"></a>

## SDisplayClusterConfiguratorBaseNode::IsNodeUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 495 · function

```
bool SDisplayClusterConfiguratorBaseNode::IsNodeUnlocked() const
```

AST · строки 495–504

```
497 Если (!IsGraphNodeValid())
499   Возвращает false
502 Объявляет — UDisplayClusterConfiguratorBaseNode* EdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorBaseNode>();
503 Возвращает EdNode->IsNodeUnlocked()
```

<a id="sym-805971"></a>

## SDisplayClusterConfiguratorBaseNode::GetSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 506 · function

```
FVector2D SDisplayClusterConfiguratorBaseNode::GetSize() const
```

Возвращает результат FVector2D с аргументами GraphNode->NodeWidth, GraphNode->NodeHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает FVector2D(GraphNode->NodeWidth, GraphNode->NodeHeight)
```

<a id="sym-805972"></a>

## SDisplayClusterConfiguratorBaseNode::GetNodeVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 511 · function

```
EVisibility SDisplayClusterConfiguratorBaseNode::GetNodeVisibility() const
```

AST · строки 511–519

```
513 Если (IsNodeVisible())
515   Возвращает EVisibility::Visible
518 Возвращает EVisibility::Hidden
```

<a id="sym-805973"></a>

## SDisplayClusterConfiguratorBaseNode::GetSelectionVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 521 · function

```
EVisibility SDisplayClusterConfiguratorBaseNode::GetSelectionVisibility() const
```

AST · строки 521–529

```
523 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
525   Возвращает EVisibility::Visible
528 Возвращает EVisibility::Hidden
```

<a id="sym-805974"></a>

## SDisplayClusterConfiguratorBaseNode::GetCursor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 531 · function

```
TOptional<EMouseCursor::Type> SDisplayClusterConfiguratorBaseNode::GetCursor() const
```

AST · строки 531–539

```
533 Если (IsNodeEnabled())
535   Возвращает EMouseCursor::CardinalCross
538 Возвращает EMouseCursor::Default
```

<a id="sym-805975"></a>

## SDisplayClusterConfiguratorBaseNode::GetNodeLogicalLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 541 · function

```
int32 SDisplayClusterConfiguratorBaseNode::GetNodeLogicalLayer() const
```

AST · строки 541–550

```
543 Если (!IsGraphNodeValid())
545   Возвращает 0
548 Объявляет — UDisplayClusterConfiguratorBaseNode* EdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorBaseNode>();
549 Возвращает EdNode->GetNodeLayer(ObjectPtrDecay(GetOwnerPanel()->SelectionManager.SelectedNodes))
```

<a id="sym-805976"></a>

## SDisplayClusterConfiguratorBaseNode::GetNodeVisualLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 552 · function

```
int32 SDisplayClusterConfiguratorBaseNode::GetNodeVisualLayer() const
```

AST · строки 552–561

```
554 Если (!IsGraphNodeValid())
556   Возвращает 0
559 Объявляет — UDisplayClusterConfiguratorBaseNode* EdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorBaseNode>();
560 Возвращает EdNode->GetNodeLayer(ObjectPtrDecay(GetOwnerPanel()->SelectionManager.SelectedNodes))
```

<a id="sym-805977"></a>

## SDisplayClusterConfiguratorBaseNode::GetReizeHandleOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 563 · function

```
FVector2f SDisplayClusterConfiguratorBaseNode::GetReizeHandleOffset() const
```

AST · строки 563–568

```
565 Объявляет — const FVector2f NodeSize = UE::Slate::CastToVector2f(ComputeDesiredSize(FSlateApplication::Get().GetApplicationScale()));
566 Объявляет — const float GraphZoom = GetOwnerPanel()->GetZoomAmount();
567 Возвращает FVector2f(NodeSize.X, NodeSize.Y) * GraphZoom
```

<a id="sym-805978"></a>

## SDisplayClusterConfiguratorBaseNode::GetResizeHandleVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 570 · function

```
EVisibility SDisplayClusterConfiguratorBaseNode::GetResizeHandleVisibility() const
```

AST · строки 570–578

```
572 Если (!CanNodeBeResized())
574   Возвращает EVisibility::Collapsed
577 Возвращает GetSelectionVisibility()
```

<a id="sym-805979"></a>

## SDisplayClusterConfiguratorBaseNode::CanSnapAlign

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 580 · function

```
bool SDisplayClusterConfiguratorBaseNode::CanSnapAlign() const
```

AST · строки 580–583

```
582 Возвращает FSlateApplication::Get().GetModifierKeys().IsShiftDown()
```

<a id="sym-805980"></a>

## SDisplayClusterConfiguratorBaseNode::UpdateAlignmentTarget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 585 · function

```
void SDisplayClusterConfiguratorBaseNode::UpdateAlignmentTarget(FAlignmentRulerTarget & OutTarget,const FNodeAlignment & Alignment,bool bIsTargetingParent)
```

AST · строки 585–610

```
587 Если (Alignment.IsValid())
589   Записывает в OutTarget.TargetNode значение Alignment.TargetNode
590   Записывает в OutTarget.bIsAdjacent значение Alignment.bIsAdjacent
591   Записывает в OutTarget.bIsTargetingParent значение bIsTargetingParent
593   Если (Alignment.AlignedAnchor == EAlignmentAnchor::Center)
595     Записывает в OutTarget.Position значение 0.5f
597   Иначе
597     Если (Alignment.AlignedAnchor == EAlignmentAnchor::Bottom || Alignment.AlignedAnchor == EAlignmentAnchor::Right)
599       Записывает в OutTarget.Position значение 1.f
601     Иначе
603       Записывает в OutTarget.Position значение 0.f
606 Иначе
608   Вызывает OutTarget.TargetNode.Reset()
```

<a id="sym-805981"></a>

## SDisplayClusterConfiguratorBaseNode::AddAlignmentRulerToOverlay

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 612 · function

```
void SDisplayClusterConfiguratorBaseNode::AddAlignmentRulerToOverlay(TArray<FOverlayWidgetInfo> & OverlayWidgets,TSharedPtr<SAlignmentRuler> RulerWidget,const FAlignmentRulerTarget & Target,const FVector2f & WidgetSize) const
```

AST · строки 612–668

```
614 Если (!Target.TargetNode.IsValid())
616   Завершает вызов без значения
619 Объявляет — const int32 XAxis = 0;
620 Объявляет — const int32 YAxis = 1;
624 Объявляет — const int32 Axis = RulerWidget->GetOrientation() == EOrientation::Orient_Horizontal ? YAxis : XAxis;
625 Объявляет — const int32 CrossAxis = 1 - Axis;
627 Объявляет — float RulerLength = 0;
628 Объявляет — FVector2f RulerOffset = FVector2f::ZeroVector;
630 Если (Target.bIsAdjacent)
632   Записывает в RulerLength значение WidgetSize[CrossAxis]
633   Записывает в RulerOffset[Axis] значение WidgetSize[Axis] * Target.Position
635 Иначе
637   Объявляет — const FVector2f ThisNodePosition = GetPosition2f();
638   Объявляет — const FVector2f TargetNodePosition = UE::Slate::CastToVector2f(Target.TargetNode->GetNodePosition());
639   Объявляет — const FVector2f TargetNodeSize = UE::Slate::CastToVector2f(Target.TargetNode->GetNodeSize());
641   Если (Target.bIsTargetingParent)
643     Записывает в RulerLength значение TargetNodeSize[CrossAxis]
644     Записывает в RulerOffset значение TargetNodePosition - ThisNodePosition
645     Обновляет RulerOffset[Axis] операцией += с TargetNodeSize[Axis] * Target.Position
647   Иначе
647     Если (TargetNodePosition[CrossAxis] < ThisNodePosition[CrossAxis])
649       Записывает в RulerLength значение ThisNodePosition[CrossAxis] + WidgetSize[CrossAxis] - TargetNodePosition[CrossAxis]
650       Записывает в RulerOffset[Axis] значение WidgetSize[Axis] * Target.Position
651       Записывает в RulerOffset[CrossAxis] значение -(RulerLength - WidgetSize[CrossAxis])
653     Иначе
655       Записывает в RulerLength значение TargetNodePosition[CrossAxis] + TargetNodeSize[CrossAxis] - ThisNodePosition[CrossAxis]
656       Записывает в RulerOffset[Axis] значение WidgetSize[Axis] * Target.Position
657       Записывает в RulerOffset[CrossAxis] значение 0
661 Вызывает RulerWidget->SetLength(RulerLength)
663 Объявляет — FOverlayWidgetInfo AlignmentRulerInfo;
664 Записывает в AlignmentRulerInfo.OverlayOffset значение RulerOffset
665 Записывает в AlignmentRulerInfo.Widget значение RulerWidget
667 Вызывает OverlayWidgets.Add(AlignmentRulerInfo)
```

<a id="sym-805982"></a>

## SDisplayClusterConfiguratorBaseNode::IsGraphNodeValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.cpp, строка 670 · function

```
bool SDisplayClusterConfiguratorBaseNode::IsGraphNodeValid() const
```

AST · строки 670–673

```
672 Возвращает IsValid(GraphNode) && !GraphNode->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed)
```

<a id="sym-805983"></a>

## SAlignmentRuler::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 22 · function

```
SAlignmentRuler::SLATE_BEGIN_ARGS(SAlignmentRuler)
```

AST · строки 22–27

```
23 Инициализирует — : _ColorAndOpacity(FLinearColor::White) , _Orientation(EOrientation::Orient_Horizontal) , _Length(100) , _Thickness(1)
27 Пустое тело функции.
```

<a id="sym-805984"></a>

## SAlignmentRuler::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 28 · prototype

```
SAlignmentRuler::SLATE_ARGUMENT(FSlateColor,ColorAndOpacity)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-805985"></a>

## SAlignmentRuler::SetOrientation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 36 · prototype

```
void SAlignmentRuler::SetOrientation(TAttribute<EOrientation> InOrientation)
```

[Разбор связанной реализации](symbols-0806.md#sym-805951)

<a id="sym-805986"></a>

## SAlignmentRuler::GetOrientation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 37 · prototype

```
EOrientation SAlignmentRuler::GetOrientation() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805952)

<a id="sym-805987"></a>

## SAlignmentRuler::SetLength

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 39 · prototype

```
void SAlignmentRuler::SetLength(TAttribute<FOptionalSize> InLength)
```

[Разбор связанной реализации](symbols-0806.md#sym-805953)

<a id="sym-805988"></a>

## SAlignmentRuler::SetThickness

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 40 · prototype

```
void SAlignmentRuler::SetThickness(TAttribute<FOptionalSize> InThickness)
```

[Разбор связанной реализации](symbols-0806.md#sym-805954)

<a id="sym-805989"></a>

## SDisplayClusterConfiguratorBaseNode::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 62 · function

```
SDisplayClusterConfiguratorBaseNode::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorBaseNode)
```

AST · строки 62–63

```
63 Пустое тело функции.
```

<a id="sym-805990"></a>

## SDisplayClusterConfiguratorBaseNode::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 64 · prototype

```
SDisplayClusterConfiguratorBaseNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-805991"></a>

## SDisplayClusterConfiguratorBaseNode::OnCursorQuery

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 69 · prototype

```
FCursorReply SDisplayClusterConfiguratorBaseNode::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805956)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-805992"></a>

## SDisplayClusterConfiguratorBaseNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 73 · prototype

```
void SDisplayClusterConfiguratorBaseNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0806.md#sym-805957)

Комментарий исходника

```
~ Begin SGraphNode interface
```

<a id="sym-805993"></a>

## SDisplayClusterConfiguratorBaseNode::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 74 · prototype

```
FVector2D SDisplayClusterConfiguratorBaseNode::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805958)

<a id="sym-805994"></a>

## SDisplayClusterConfiguratorBaseNode::MoveTo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 75 · prototype

```
void SDisplayClusterConfiguratorBaseNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0806.md#sym-805959)

<a id="sym-805995"></a>

## SDisplayClusterConfiguratorBaseNode::EndUserInteraction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 76 · prototype

```
void SDisplayClusterConfiguratorBaseNode::EndUserInteraction() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805960)

<a id="sym-805996"></a>

## SDisplayClusterConfiguratorBaseNode::GetShadowBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 77 · prototype

```
const FSlateBrush * SDisplayClusterConfiguratorBaseNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805961)

<a id="sym-805997"></a>

## SDisplayClusterConfiguratorBaseNode::CanBeSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 78 · prototype

```
bool SDisplayClusterConfiguratorBaseNode::CanBeSelected(const FVector2f & MousePositionInNode) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805962)

<a id="sym-805998"></a>

## SDisplayClusterConfiguratorBaseNode::ShouldAllowCulling

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 79 · prototype

```
bool SDisplayClusterConfiguratorBaseNode::ShouldAllowCulling() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805963)

<a id="sym-805999"></a>

## SDisplayClusterConfiguratorBaseNode::GetSortDepth

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 80 · prototype

```
int32 SDisplayClusterConfiguratorBaseNode::GetSortDepth() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805964)

<a id="sym-806000"></a>

## SDisplayClusterConfiguratorBaseNode::GetOverlayWidgets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 81 · prototype

```
TArray<FOverlayWidgetInfo> SDisplayClusterConfiguratorBaseNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805965)

