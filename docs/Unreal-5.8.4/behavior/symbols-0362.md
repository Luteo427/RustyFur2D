# Записи 361001–362000

[По модулям](README.md) · [Предыдущий том](symbols-0361.md) · [Следующий том](symbols-0363.md)

<a id="sym-361001"></a>

## FCascadeEmitterCanvasClient::DrawModuleDump

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1641 · function

```
void FCascadeEmitterCanvasClient::DrawModuleDump(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 1641–1683

```
1643 Ветка препроцессора — #if defined(_CASCADE_ENABLE_MODULE_DUMP_)
1644   Объявляет — int32 ViewX = InViewport->GetSizeXY().X;
1645   Объявляет — int32 ViewY = InViewport->GetSizeXY().Y;
1646   Объявляет — bool bHitTesting = RI->IsHitTesting();
1647   Объявляет — int32 XPos = ViewX - EmitterWidth - 1;
1648   Объявляет — FColor HeadColor = EmitterUnselectedColor;
1650   Объявляет — FIntPoint SaveOrigin2D = RI->Origin2D;
1651   Вызывает RI->SetOrigin2D(0, SaveOrigin2D.Y)
1653   Вызывает Canvas->DrawTile(XPos - 2, 0, XPos + 2, ViewY - Origin2D.Y, 0.f, 0.f, 1.f, 1.f, FLinearColor::Black)
1654   Вызывает Canvas->DrawTile(XPos, 0, EmitterWidth, EmitterHeadHeight, 0.f, 0.f, 1.f, 1.f, HeadColor)
1655   Вызывает Canvas->DrawTile(XPos, 0, 5, EmitterHeadHeight, 0.f, 0.f, 1.f, 1.f, FLinearColor::Black)
1657   Объявляет — FString ModuleDumpTitle = NSLOCTEXT("UnrealEd", "ModuleDump", "Module Dump").ToString();
1659   Вызывает Canvas->DrawShadowedString(XPos + 10, 5, *ModuleDumpTitle, GEngine->GetSmallFont(), FLinearColor::White)
1662   Вызывает Canvas->DrawTile(XPos, EmitterHeadHeight, EmitterWidth, ViewY - EmitterHeadHeight - Origin2D.Y, 0.f, 0.f, 1.f, 1.f, FColor(160, 160, 160))
1663   Если (bHitTesting)
1664     Вызывает Canvas->SetHitProxy(NULL)
1667   Объявляет — int32 YPos = EmitterHeadHeight;
1669   Объявляет — FVector2D TempOrigin = Origin2D;
1670   Записывает в Origin2D.X значение 0
1671   Цикл — for(int32 i = 0; i < CascadePtr.Pin()->ModuleDumpList.Num(); i++)
1673     Объявляет — UParticleModule* Module = CascadePtr.Pin()->ModuleDumpList(i);
1674     Вызывает check(Module)
1675     Вызывает DrawModule(XPos, YPos, NULL, Module, InViewport, Canvas)
1677     Обновляет YPos операцией += с ModuleHeight
1680   Записывает в Origin2D.X значение TempOrigin.X
1681   Вызывает RI->SetOrigin2D(SaveOrigin2D)
```

<a id="sym-361002"></a>

## FCascadeEmitterCanvasClient::FindDesiredModulePosition

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1685 · function

```
void FCascadeEmitterCanvasClient::FindDesiredModulePosition(const FIntPoint & Pos,class UParticleEmitter * & OutEmitter,int32 & OutIndex)
```

AST · строки 1685–1722

```
1688 Объявляет — float PositionCheck = Pos.X - Origin2D.X;
1689 Объявляет — float CurrentWidth = 0;
1690 Объявляет — int32 EmitterIndex = -1;
1691 Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
1693 Объявляет — const float ScaledEmitterCollapsedWidth = EmitterCollapsedWidth * GetDPIScale();
1694 Объявляет — const float ScaledEmitterWidth = EmitterWidth * GetDPIScale();
1696 Цикл — for (int32 CheckIndex = 0; CheckIndex < ParticleSystem->Emitters.Num(); CheckIndex++)
1698   Объявляет — UParticleEmitter* CheckEmitter = ParticleSystem->Emitters[CheckIndex];
1699   Если (CheckEmitter)
1701     Объявляет — float CheckWidth = CheckEmitter->bCollapsed ? ScaledEmitterCollapsedWidth : ScaledEmitterWidth;
1702     Если ((PositionCheck > CurrentWidth) && (PositionCheck <= CurrentWidth + CheckWidth))
1704       Записывает в EmitterIndex значение CheckIndex
1705       Выходит из ближайшего цикла или switch — break;
1707     Обновляет CurrentWidth операцией += с CheckWidth
1712 Если (EmitterIndex < 0 || EmitterIndex > ParticleSystem->Emitters.Num()-1)
1714   Записывает в OutEmitter значение NULL
1715   Записывает в OutIndex значение INDEX_NONE
1716   Завершает вызов без значения
1719 Записывает в OutEmitter значение ParticleSystem->Emitters[EmitterIndex]
1720 Объявляет — UParticleLODLevel* LODLevel = OutEmitter->LODLevels[0];
1721 Записывает в OutIndex значение FMath::Clamp<int32>(((Pos.Y - Origin2D.Y) - (EmitterHeadHeight*GetDPIScale()) - ModulesOffset * (ModuleHeight*GetDPIScale())) / (ModuleHeight*GetDPIScale()), 0, LODLevel->Modules.Num())
```

<a id="sym-361003"></a>

## FCascadeEmitterCanvasClient::FindModuleTopLeft

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1724 · function

```
FIntPoint FCascadeEmitterCanvasClient::FindModuleTopLeft(class UParticleEmitter * Emitter,class UParticleModule * Module,FViewport * InViewport)
```

AST · строки 1724–1791

```
1726 Объявляет — int32 i;
1727 Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
1729 Объявляет — int32 EmitterIndex = -1;
1730 Цикл — for(i = 0; i < ParticleSystem->Emitters.Num(); i++)
1732   Если (ParticleSystem->Emitters[i] == Emitter)
1734     Записывает в EmitterIndex значение i
1738 Объявляет — int32 ModuleIndex = 0;
1740 Если (EmitterIndex != -1)
1742   Если (Module && Module->IsA(UParticleModuleTypeDataBase::StaticClass()))
1744     Возвращает FIntPoint(EmitterIndex*EmitterWidth, EmitterHeadHeight)
1746   Иначе
1748     Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
1749     Если (LODLevel)
1751       Цикл — for(i = 0; i < LODLevel->Modules.Num(); i++)
1753         Если (LODLevel->Modules[i] == Module)
1755           Записывает в ModuleIndex значение i
1761   Объявляет — int32 Width = 0;
1762   Цикл — for (int32 InnerIndex = 0; InnerIndex < EmitterIndex; InnerIndex++)
1764     Объявляет — UParticleEmitter* InnerEmitter = ParticleSystem->Emitters[InnerIndex];
1765     Если (InnerEmitter)
1767       Обновляет Width операцией += с InnerEmitter->bCollapsed ? EmitterCollapsedWidth : EmitterWidth
1770   Возвращает FIntPoint(Width, EmitterHeadHeight + ModuleIndex*ModuleHeight)
1773 Объявляет — TArray<UParticleModule*>& ModuleDumpList = CascadePtr.Pin()->GetDraggedModuleList();
1775 Вызывает check(ModuleDumpList.Num())
1776 Цикл — for (i = 0; i < ModuleDumpList.Num(); i++)
1778   Если (ModuleDumpList[i] == Module)
1780     Объявляет — int32 OffsetHeight = 0;
1781     Если (!Module->IsA(UParticleModuleTypeDataBase::StaticClass()))
1784       Записывает в OffsetHeight значение ModuleHeight
1786     Возвращает FIntPoint(InViewport->GetSizeXY().X - EmitterWidth - Origin2D.X, EmitterHeadHeight - OffsetHeight + i * EmitterHeadHeight - Origin2D.Y)
1790 Возвращает FIntPoint(0.f, 0.f)
```

<a id="sym-361004"></a>

## FCascadeEmitterCanvasClient::RemoveFromDraggedList

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1793 · function

```
void FCascadeEmitterCanvasClient::RemoveFromDraggedList(UParticleModule * Module)
```

AST · строки 1793–1804

```
1795 Объявляет — TArray<UParticleModule*>& ModuleDumpList = CascadePtr.Pin()->GetDraggedModuleList();
1796 Цикл — for (int32 i = 0; i < ModuleDumpList.Num(); i++)
1798   Если (ModuleDumpList[i] == Module)
1800     Вызывает ModuleDumpList.RemoveAt(i)
1801     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-361005"></a>

## FCascadeEmitterCanvasClient::GetIconTexture

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1806 · function

```
FTexture * FCascadeEmitterCanvasClient::GetIconTexture(ECascadeIcons eIcon)
```

AST · строки 1806–1819

```
1808 Если ((eIcon >= 0) && (eIcon < Icon_COUNT))
1810   Объявляет — UTexture2D* IconTexture = IconTex[eIcon];
1811   Если (IconTexture)
1813     Возвращает IconTexture->GetResource()
1817 Вызывает check(!TEXT("Cascade: Invalid Icon Request!"))
1818 Возвращает NULL
```

<a id="sym-361006"></a>

## FCascadeEmitterCanvasClient::OpenModuleMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1821 · function

```
void FCascadeEmitterCanvasClient::OpenModuleMenu()
```

AST · строки 1821–1832

```
1823 Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1825 Вызывает FSlateApplication::Get().PushMenu( CascadeViewportPtr.Pin().ToSharedRef(), FWidgetPath(), BuildMenuWidgetModule(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-361007"></a>

## FCascadeEmitterCanvasClient::OpenEmitterMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1834 · function

```
void FCascadeEmitterCanvasClient::OpenEmitterMenu()
```

AST · строки 1834–1845

```
1836 Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1838 Вызывает FSlateApplication::Get().PushMenu( CascadeViewportPtr.Pin().ToSharedRef(), FWidgetPath(), BuildMenuWidgetEmitter(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-361008"></a>

## FCascadeEmitterCanvasClient::OpenBackgroundMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1847 · function

```
void FCascadeEmitterCanvasClient::OpenBackgroundMenu()
```

AST · строки 1847–1858

```
1849 Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1851 Вызывает FSlateApplication::Get().PushMenu( CascadeViewportPtr.Pin().ToSharedRef(), FWidgetPath(), BuildMenuWidgetBackround(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-361009"></a>

## FCascadeEmitterCanvasClient::BuildMenuWidgetModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1860 · function

```
TSharedRef<SWidget> FCascadeEmitterCanvasClient::BuildMenuWidgetModule()
```

AST · строки 1860–1959

```
1862 Объявляет — UParticleModule* SelectedModule = CascadePtr.Pin()->GetSelectedModule();
1863 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1864 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CascadePtr.Pin()->GetToolkitCommands());
1865 Если (SelectedModule)
1867   Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().DeleteModule)
1868   Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().RefreshModule)
1870   Если (SelectedModule != NULL)
1872     Если (SelectedModule->IsA(UParticleModuleRequired::StaticClass()))
1874       Вызывает MenuBuilder.BeginSection("CascadeSyncUseMaterial")
1876       Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().SyncMaterial)
1877       Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().UseMaterial)
1879       Вызывает MenuBuilder.EndSection()
1882     Объявляет — int32 CurrLODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevelIndex();
1883     Если (CurrLODLevel > 0)
1885       Объявляет — bool bAddDuplicateOptions = true;
1886       Если (CascadePtr.Pin()->GetIsModuleShared(SelectedModule) == true)
1888         Записывает в bAddDuplicateOptions значение false
1891       Если (bAddDuplicateOptions == true)
1893         Вызывает MenuBuilder.BeginSection("CascadeDupe")
1895         Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().DupeFromHigher)
1896         Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().ShareFromHigher)
1897         Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().DupeFromHighest)
1899         Вызывает MenuBuilder.EndSection()
1901       Иначе
1907     Если (SelectedModule->SupportsRandomSeed())
1909       Вызывает MenuBuilder.BeginSection("CascadeRandomSeed")
1911       Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().SetRandomSeed)
1913       Вызывает MenuBuilder.EndSection()
1915     Иначе
1917       Если (CurrLODLevel == 0)
1920         Объявляет — FString ClassName = SelectedModule->GetClass()->GetName();
1921         Вызывает UE_LOGF(LogCascade, Log, "Non-seeded module %ls", *ClassName)
1923         Объявляет — FString SeededClassName = ClassName + TEXT("_Seeded");
1924         Если (UClass::TryFindTypeSlow<UClass>(SeededClassName) != nullptr)
1926           Вызывает MenuBuilder.BeginSection("CascadeConvertToSeeded")
1928           Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().ConvertToSeeded)
1930           Вызывает MenuBuilder.EndSection()
1935     Объявляет — int32 CustomEntryCount = SelectedModule->GetNumberOfCustomMenuOptions();
1936     Если (CustomEntryCount > 0)
1938       Вызывает MenuBuilder.BeginSection("CascadeCustomMenuOptions")
1940       Цикл — for (int32 EntryIdx = 0; EntryIdx < CustomEntryCount; EntryIdx++)
1942         Объявляет — FString DisplayString;
1943         Если (SelectedModule->GetCustomMenuEntryDisplayString(EntryIdx, DisplayString) == true)
1945           Вызывает MenuBuilder.AddMenuEntry( FText::FromString( DisplayString ), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(CascadePtr.Pin().ToSharedRef(), &FCascade::OnCustomModuleOption, EntryIdx)))
1953       Вызывает MenuBuilder.EndSection()
1958 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-361010"></a>

## FCascadeEmitterCanvasClient::BuildMenuWidgetEmitter

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1961 · function

```
TSharedRef<SWidget> FCascadeEmitterCanvasClient::BuildMenuWidgetEmitter()
```

AST · строки 1961–2121

```
1963 Объявляет — UParticleEmitter* SelectedEmitter = CascadePtr.Pin()->GetSelectedEmitter();
1964 Объявляет — UCascadeOptions* EditorOptions = CascadePtr.Pin()->GetEditorOptions();
1965 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1966 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CascadePtr.Pin()->GetToolkitCommands());
1967 Если (SelectedEmitter)
1969   Вызывает InitializeModuleEntries()
1973   Если (EditorOptions->bUseSubMenus == false)
1975     Вызывает MenuBuilder.BeginSection("CascadeEmitterOptionsNoSubMenus")
1977     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().RenameEmitter)
1978     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().DuplicateEmitter)
1979     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().DuplicateShareEmitter)
1980     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().DeleteEmitter)
1981     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().ExportEmitter)
1982     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().ExportAllEmitters)
1984     Вызывает MenuBuilder.EndSection()
1986   Иначе
1988     Операция — struct Local { static void BuildEmitterMenu(FMenuBuilder& Menu) { const FCascadeCommands& Actions = FCascadeCommands::Get(); Menu.BeginSection("CascadeEmitter", NSLOCTEXT("Cascade", "EmitterHeader", "Emitter")); { Menu.AddMenuEntry(FCascadeCommands::Get().RenameEmitter); Menu.AddMenuEntry(FCascadeCommands::Get().DuplicateEmitter); Menu.AddMenuEntry(FCascadeCommands::Get().DuplicateShareEmitter); Menu.AddMenuEntry(FCascadeCommands::Get().DeleteEmitter); Menu.AddMenuEntry(FCascadeCommands::Get().ExportEmitter); Menu.AddMenuEntry(FCascadeCommands::Get().ExportAllEmitters); } Menu.EndSection(); } }
2006     Вызывает MenuBuilder.BeginSection("CascadeEmitterOptionsNoHeader")
2008     Вызывает MenuBuilder.AddSubMenu(NSLOCTEXT("Cascade", "EmitterSubMenu", "Emitter"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&Local::BuildEmitterMenu))
2010     Вызывает MenuBuilder.EndSection()
2016   Если (EditorOptions->bUseSubMenus == false)
2018     Вызывает MenuBuilder.BeginSection("CascadeParticleSystemNoSubMenus")
2020     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().SelectParticleSystem)
2021     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().NewEmitterBefore)
2022     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().NewEmitterAfter)
2023     Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().RemoveDuplicateModules)
2025     Вызывает MenuBuilder.EndSection()
2027   Иначе
2029     Операция — struct Local { static void BuildParticleSystemMenu(FMenuBuilder& Menu) { const FCascadeCommands& Actions = FCascadeCommands::Get(); Menu.BeginSection("CascadeParticleSystem", NSLOCTEXT("Cascade", "ParticleSystemHeader", "Particle System")); { Menu.AddMenuEntry(FCascadeCommands::Get().SelectParticleSystem); Menu.AddMenuEntry(FCascadeCommands::Get().NewEmitterBefore); Menu.AddMenuEntry(FCascadeCommands::Get().NewEmitterAfter); Menu.AddMenuEntry(FCascadeCommands::Get().RemoveDuplicateModules); } Menu.EndSection(); } }
2045     Вызывает MenuBuilder.BeginSection("CascadeParticleSystemNoHeader")
2047     Вызывает MenuBuilder.AddSubMenu(NSLOCTEXT("Cascade", "ParticleSystemSubMenu", "Particle System"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&Local::BuildParticleSystemMenu))
2049     Вызывает MenuBuilder.EndSection()
2055   Если (TypeDataModuleEntries.Num())
2057     Вызывает MenuBuilder.BeginSection("CascadeModuleDatTypes")
2059     Если (EditorOptions->bUseSubMenus == false)
2062       Цикл — for (int32 i = 0; i < TypeDataModuleEntries.Num(); i++)
2064         Вызывает MenuBuilder.AddMenuEntry( FText::FromString( TypeDataModuleEntries[i] ), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(CascadePtr.Pin().ToSharedRef(), &FCascade::OnNewModule, TypeDataModuleIndices[i])))
2071     Иначе
2073       Вызывает MenuBuilder.AddSubMenu(NSLOCTEXT("Cascade", "NewDataTypeSubMenu", "TypeData"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &FCascadeEmitterCanvasClient::BuildNewModuleDataTypeMenu))
2076     Вызывает MenuBuilder.EndSection()
2082   Если (ModuleEntries.Num())
2084     Если (EditorOptions->bUseSubMenus == false)
2087       Цикл — for (int32 i = 0; i < ModuleEntries.Num(); i++)
2089         Вызывает MenuBuilder.AddMenuEntry( FText::FromString( ModuleEntries[i] ), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(CascadePtr.Pin().ToSharedRef(), &FCascade::OnNewModule, ModuleIndices[i])))
2096     Иначе
2098       Объявляет — UCascadeConfiguration* EditorConfig = CascadePtr.Pin()->GetEditorConfiguration();
2099       Объявляет — TArray<UClass*> ParticleModuleBaseClasses = CascadePtr.Pin()->GetParticleModuleBaseClasses();
2100       Объявляет — TArray<UClass*> ParticleModuleClasses = CascadePtr.Pin()->GetParticleModuleClasses();
2101       Объявляет — bool bFoundTypeData = false;
2102       Объявляет — FString ModuleName;
2105       Цикл — for (int32 i = 0; i < ParticleModuleBaseClasses.Num(); i++)
2107         Записывает в ModuleName значение ParticleModuleBaseClasses[i]->GetName()
2108         Если (IsModuleSuitableForModuleMenu(ModuleName) && IsBaseModuleTypeDataPairSuitableForModuleMenu(ModuleName) && HasValidChildModules(i))
2112           Вызывает MenuBuilder.AddSubMenu( FText::FromString( ParticleModuleBaseClasses[i]->GetDescription() ), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &FCascadeEmitterCanvasClient::BuildNewModuleSubMenu, i))
2120 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-361011"></a>

## FCascadeEmitterCanvasClient::BuildMenuWidgetEmitter::Local::BuildEmitterMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1990 · function

```
void FCascadeEmitterCanvasClient::BuildMenuWidgetEmitter::Local::BuildEmitterMenu(FMenuBuilder & Menu)
```

AST · строки 1990–2004

```
1992 Объявляет — const FCascadeCommands& Actions = FCascadeCommands::Get();
1994 Вызывает Menu.BeginSection("CascadeEmitter", NSLOCTEXT("Cascade", "EmitterHeader", "Emitter"))
1996 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().RenameEmitter)
1997 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().DuplicateEmitter)
1998 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().DuplicateShareEmitter)
1999 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().DeleteEmitter)
2000 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().ExportEmitter)
2001 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().ExportAllEmitters)
2003 Вызывает Menu.EndSection()
```

<a id="sym-361012"></a>

## FCascadeEmitterCanvasClient::BuildMenuWidgetEmitter::Local::BuildParticleSystemMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2031 · function

```
void FCascadeEmitterCanvasClient::BuildMenuWidgetEmitter::Local::BuildParticleSystemMenu(FMenuBuilder & Menu)
```

AST · строки 2031–2043

```
2033 Объявляет — const FCascadeCommands& Actions = FCascadeCommands::Get();
2035 Вызывает Menu.BeginSection("CascadeParticleSystem", NSLOCTEXT("Cascade", "ParticleSystemHeader", "Particle System"))
2037 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().SelectParticleSystem)
2038 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().NewEmitterBefore)
2039 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().NewEmitterAfter)
2040 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().RemoveDuplicateModules)
2042 Вызывает Menu.EndSection()
```

<a id="sym-361013"></a>

## FCascadeEmitterCanvasClient::BuildMenuWidgetBackround

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2123 · function

```
TSharedRef<SWidget> FCascadeEmitterCanvasClient::BuildMenuWidgetBackround()
```

AST · строки 2123–2138

```
2125 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
2126 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CascadePtr.Pin()->GetToolkitCommands());
2128 Объявляет — FFormatNamedArguments Args;
2129 Вызывает Args.Add( TEXT("ClassName"), FText::FromString( UParticleSpriteEmitter::StaticClass()->GetDescription() ) )
2131 Вызывает MenuBuilder.AddMenuEntry( FText::Format( NSLOCTEXT("Cascade", "NewSoundEmitter", "New {ClassName}"), Args ), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(CascadePtr.Pin().ToSharedRef(), &FCascade::OnNewEmitter)))
2137 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-361014"></a>

## FCascadeEmitterCanvasClient::BuildNewModuleDataTypeMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2140 · function

```
void FCascadeEmitterCanvasClient::BuildNewModuleDataTypeMenu(FMenuBuilder & Menu)
```

AST · строки 2140–2155

```
2142 Вызывает Menu.BeginSection("CascadeTypeData", NSLOCTEXT("Cascade", "NewDataTypeHeader", "TypeData"))
2145 Цикл — for (int32 i = 0; i < TypeDataModuleEntries.Num(); i++)
2147   Вызывает Menu.AddMenuEntry( FText::FromString( TypeDataModuleEntries[i] ), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(CascadePtr.Pin().ToSharedRef(), &FCascade::OnNewModule, TypeDataModuleIndices[i])))
2154 Вызывает Menu.EndSection()
```

<a id="sym-361015"></a>

## FCascadeEmitterCanvasClient::HasValidChildModules

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2157 · function

```
bool FCascadeEmitterCanvasClient::HasValidChildModules(int32 i) const
```

AST · строки 2157–2177

```
2159 Объявляет — TArray<UClass*> ParticleModuleBaseClasses = CascadePtr.Pin()->GetParticleModuleBaseClasses();
2160 Объявляет — TArray<UClass*> ParticleModuleClasses = CascadePtr.Pin()->GetParticleModuleClasses();
2161 Объявляет — FString ModuleName;
2164 Цикл — for (int32 j = 0; j < ParticleModuleClasses.Num(); j++)
2166   Если (ParticleModuleClasses[j]->IsChildOf(ParticleModuleBaseClasses[i]))
2168     Записывает в ModuleName значение ParticleModuleClasses[j]->GetName()
2169     Если (IsModuleSuitableForModuleMenu(ModuleName) && IsModuleTypeDataPairSuitableForModuleMenu(ModuleName))
2172       Возвращает true
2176 Возвращает false
```

<a id="sym-361016"></a>

## FCascadeEmitterCanvasClient::BuildNewModuleSubMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2179 · function

```
void FCascadeEmitterCanvasClient::BuildNewModuleSubMenu(FMenuBuilder & Menu,int32 i)
```

AST · строки 2179–2202

```
2181 Объявляет — TArray<UClass*> ParticleModuleBaseClasses = CascadePtr.Pin()->GetParticleModuleBaseClasses();
2182 Объявляет — TArray<UClass*> ParticleModuleClasses = CascadePtr.Pin()->GetParticleModuleClasses();
2183 Объявляет — FString ModuleName;
2186 Цикл — for (int32 j = 0; j < ParticleModuleClasses.Num(); j++)
2188   Если (ParticleModuleClasses[j]->IsChildOf(ParticleModuleBaseClasses[i]))
2190     Записывает в ModuleName значение ParticleModuleClasses[j]->GetName()
2191     Если (IsModuleSuitableForModuleMenu(ModuleName) && IsModuleTypeDataPairSuitableForModuleMenu(ModuleName))
2194       Вызывает Menu.AddMenuEntry( FText::FromString( ParticleModuleClasses[j]->GetDescription() ), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(CascadePtr.Pin().ToSharedRef(), &FCascade::OnNewModule, j)))
```

<a id="sym-361017"></a>

## FCascadeEmitterCanvasClient::InitializeModuleEntries

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2204 · function

```
void FCascadeEmitterCanvasClient::InitializeModuleEntries()
```

AST · строки 2204–2253

```
2206 Объявляет — int32 i;
2207 Объявляет — bool bFoundTypeData = false;
2208 Объявляет — UParticleModule* DefModule;
2210 Если (!bInitializedModuleEntries)
2212   Объявляет — TArray<UClass*> ParticleModuleClasses = CascadePtr.Pin()->GetParticleModuleClasses();
2214   Вызывает TypeDataModuleEntries.Empty()
2215   Вызывает TypeDataModuleIndices.Empty()
2216   Вызывает ModuleEntries.Empty()
2217   Вызывает ModuleIndices.Empty()
2220   Цикл — for(i = 0; i < ParticleModuleClasses.Num(); i++)
2222     Записывает в DefModule значение ParticleModuleClasses[i]->GetDefaultObject<UParticleModule>()
2223     Объявляет — FString ClassName = ParticleModuleClasses[i]->GetName();
2224     Если (ParticleModuleClasses[i]->IsChildOf(UParticleModuleTypeDataBase::StaticClass()))
2226       Если (IsModuleSuitableForModuleMenu(ClassName))
2228         Записывает в bFoundTypeData значение true
2229         Объявляет — FString NewModuleString = FText::Format(NSLOCTEXT("UnrealEd", "New_F", "New {0}"), FText::FromString(ParticleModuleClasses[i]->GetDescription())).ToString();
2230         Вызывает TypeDataModuleEntries.Add(NewModuleString)
2231         Вызывает TypeDataModuleIndices.Add(i)
2237   Цикл — for(i = 0; i < ParticleModuleClasses.Num(); i++)
2239     Записывает в DefModule значение ParticleModuleClasses[i]->GetDefaultObject<UParticleModule>()
2240     Объявляет — FString ClassName = ParticleModuleClasses[i]->GetName();
2241     Если (ParticleModuleClasses[i]->IsChildOf(UParticleModuleTypeDataBase::StaticClass()) == false)
2243       Если (IsModuleSuitableForModuleMenu(ClassName))
2245         Объявляет — FString NewModuleString = FText::Format(NSLOCTEXT("UnrealEd", "New_F", "New {0}"), FText::FromString(ParticleModuleClasses[i]->GetDescription())).ToString();
2246         Вызывает ModuleEntries.Add(NewModuleString)
2247         Вызывает ModuleIndices.Add(i)
2251   Записывает в bInitializedModuleEntries значение true
```

<a id="sym-361018"></a>

## FCascadeEmitterCanvasClient::IsModuleSuitableForModuleMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2255 · function

```
bool FCascadeEmitterCanvasClient::IsModuleSuitableForModuleMenu(FString & InModuleName) const
```

AST · строки 2255–2260

```
2257 Объявляет — int32 RejectIndex;
2258 Объявляет — UCascadeConfiguration* EditorConfig = CascadePtr.Pin()->GetEditorConfiguration();
2259 Возвращает (EditorConfig->ModuleMenu_ModuleRejections.Find(InModuleName, RejectIndex) == false)
```

<a id="sym-361019"></a>

## FCascadeEmitterCanvasClient::IsBaseModuleTypeDataPairSuitableForModuleMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2262 · function

```
bool FCascadeEmitterCanvasClient::IsBaseModuleTypeDataPairSuitableForModuleMenu(FString & InModuleName) const
```

AST · строки 2262–2297

```
2264 Объявляет — int32 RejectIndex;
2265 Объявляет — UCascadeConfiguration* EditorConfig = CascadePtr.Pin()->GetEditorConfiguration();
2266 Объявляет — UParticleEmitter* SelectedEmitter = CascadePtr.Pin()->GetSelectedEmitter();
2268 Объявляет — FString TDName(TEXT("None"));
2269 Если (SelectedEmitter)
2271   Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel();
2272   Если (LODLevel && LODLevel->TypeDataModule)
2274     Записывает в TDName значение LODLevel->TypeDataModule->GetClass()->GetName()
2278 Объявляет — FModuleMenuMapper* Mapper = NULL;
2279 Цикл — for (int32 MapIndex = 0; MapIndex < EditorConfig->ModuleMenu_TypeDataToBaseModuleRejections.Num(); MapIndex++)
2281   Если (EditorConfig->ModuleMenu_TypeDataToBaseModuleRejections[MapIndex].ObjName == TDName)
2283     Записывает в Mapper значение &(EditorConfig->ModuleMenu_TypeDataToBaseModuleRejections[MapIndex])
2284     Выходит из ближайшего цикла или switch — break;
2288 Если (Mapper)
2290   Если (Mapper->InvalidObjNames.Find(InModuleName, RejectIndex) == true)
2292     Возвращает false
2296 Возвращает true
```

<a id="sym-361020"></a>

## FCascadeEmitterCanvasClient::IsModuleTypeDataPairSuitableForModuleMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2299 · function

```
bool FCascadeEmitterCanvasClient::IsModuleTypeDataPairSuitableForModuleMenu(FString & InModuleName) const
```

AST · строки 2299–2334

```
2301 Объявляет — int32 RejectIndex;
2302 Объявляет — UCascadeConfiguration* EditorConfig = CascadePtr.Pin()->GetEditorConfiguration();
2303 Объявляет — UParticleEmitter* SelectedEmitter = CascadePtr.Pin()->GetSelectedEmitter();
2305 Объявляет — FString TDName(TEXT("None"));
2306 Если (SelectedEmitter)
2308   Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel();
2309   Если (LODLevel && LODLevel->TypeDataModule)
2311     Записывает в TDName значение LODLevel->TypeDataModule->GetClass()->GetName()
2315 Объявляет — FModuleMenuMapper* Mapper = NULL;
2316 Цикл — for (int32 MapIndex = 0; MapIndex < EditorConfig->ModuleMenu_TypeDataToSpecificModuleRejections.Num(); MapIndex++)
2318   Если (EditorConfig->ModuleMenu_TypeDataToSpecificModuleRejections[MapIndex].ObjName == TDName)
2320     Записывает в Mapper значение &(EditorConfig->ModuleMenu_TypeDataToSpecificModuleRejections[MapIndex])
2321     Выходит из ближайшего цикла или switch — break;
2325 Если (Mapper)
2327   Если (Mapper->InvalidObjNames.Find(InModuleName, RejectIndex) == true)
2329     Возвращает false
2333 Возвращает true
```

<a id="sym-361021"></a>

## FCascadeEmitterCanvasClient::UpdateViewportClientWindowDPIScale

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 2336 · function

```
float FCascadeEmitterCanvasClient::UpdateViewportClientWindowDPIScale() const
```

AST · строки 2336–2349

```
2338 Объявляет — float DPIScale = 1.f;
2339 Если (CascadeViewportPtr.IsValid())
2341   Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(CascadeViewportPtr.Pin().ToSharedRef());
2342   Если (WidgetWindow.IsValid())
2344     Записывает в DPIScale значение WidgetWindow->GetNativeWindow()->GetDPIScaleFactor()
2348 Возвращает DPIScale
```

<a id="sym-361022"></a>

## FCascadeEmitterCanvasClient::FCascadeEmitterCanvasClient

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 35 · prototype

```
FCascadeEmitterCanvasClient::FCascadeEmitterCanvasClient(TSharedPtr<FCascade> InCascade,TWeakPtr<SCascadeEmitterCanvas> InCascadeViewport)
```

[Разбор связанной реализации](symbols-0361.md#sym-360974)

Комментарий исходника

```
Constructor
```

<a id="sym-361023"></a>

## FCascadeEmitterCanvasClient::~FCascadeEmitterCanvasClient

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 36 · prototype

```
FCascadeEmitterCanvasClient::~FCascadeEmitterCanvasClient()
```

[Разбор связанной реализации](symbols-0361.md#sym-360975)

<a id="sym-361024"></a>

## FCascadeEmitterCanvasClient::Draw

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 39 · prototype

```
void FCascadeEmitterCanvasClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360976)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-361025"></a>

## FCascadeEmitterCanvasClient::InputKey

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 40 · prototype

```
bool FCascadeEmitterCanvasClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0361.md#sym-360977)

<a id="sym-361026"></a>

## FCascadeEmitterCanvasClient::CapturedMouseMove

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 41 · prototype

```
void FCascadeEmitterCanvasClient::CapturedMouseMove(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-0361.md#sym-360979)

<a id="sym-361027"></a>

## FCascadeEmitterCanvasClient::GetViewportVerticalScrollBarRatio

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 44 · prototype

```
float FCascadeEmitterCanvasClient::GetViewportVerticalScrollBarRatio() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360980)

Комментарий исходника

```
Returns the ratio of the size of the particle emitters to the size of the viewport
```

<a id="sym-361028"></a>

## FCascadeEmitterCanvasClient::GetViewportHorizontalScrollBarRatio

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 45 · prototype

```
float FCascadeEmitterCanvasClient::GetViewportHorizontalScrollBarRatio() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360981)

<a id="sym-361029"></a>

## FCascadeEmitterCanvasClient::GetDraggedModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 48 · prototype

```
UParticleModule * FCascadeEmitterCanvasClient::GetDraggedModule()
```

[Разбор связанной реализации](symbols-0361.md#sym-360982)

Комментарий исходника

```
Accessors
```

<a id="sym-361030"></a>

## FCascadeEmitterCanvasClient::GetDraggedModules

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 49 · prototype

```
TArray<UParticleModule * > & FCascadeEmitterCanvasClient::GetDraggedModules()
```

[Разбор связанной реализации](symbols-0361.md#sym-360983)

<a id="sym-361031"></a>

## FCascadeEmitterCanvasClient::UpdateScrollBars

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 88 · prototype

```
void FCascadeEmitterCanvasClient::UpdateScrollBars()
```

[Разбор связанной реализации](symbols-0361.md#sym-360984)

Комментарий исходника

```
Updates the states of the scrollbars
```

<a id="sym-361032"></a>

## FCascadeEmitterCanvasClient::ChangeViewportScrollBarPosition

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 91 · prototype

```
void FCascadeEmitterCanvasClient::ChangeViewportScrollBarPosition(EScrollDirection Direction)
```

[Разбор связанной реализации](symbols-0361.md#sym-360985)

Комментарий исходника

```
Changes the position of the vertical scrollbar (on a mouse scrollwheel event)
```

<a id="sym-361033"></a>

## FCascadeEmitterCanvasClient::GetViewportScrollBarPositions

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 94 · prototype

```
FVector2D FCascadeEmitterCanvasClient::GetViewportScrollBarPositions() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360986)

Комментарий исходника

```
Returns the positions of the scrollbars relative to the Particle Particles
```

<a id="sym-361034"></a>

## FCascadeEmitterCanvasClient::DrawEmitter

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 97 · prototype

```
void FCascadeEmitterCanvasClient::DrawEmitter(int32 Index,int32 XPos,UParticleEmitter * Emitter,FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360987)

Комментарий исходника

```
Custom draw methods for various emitter/module elements
```

<a id="sym-361035"></a>

## FCascadeEmitterCanvasClient::DrawHeaderBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 98 · prototype

```
void FCascadeEmitterCanvasClient::DrawHeaderBlock(int32 Index,int32 XPos,UParticleEmitter * Emitter,FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360988)

<a id="sym-361036"></a>

## FCascadeEmitterCanvasClient::DrawCollapsedHeaderBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 99 · prototype

```
void FCascadeEmitterCanvasClient::DrawCollapsedHeaderBlock(int32 Index,int32 XPos,UParticleEmitter * Emitter,FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360990)

<a id="sym-361037"></a>

## FCascadeEmitterCanvasClient::DrawTypeDataBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 100 · prototype

```
void FCascadeEmitterCanvasClient::DrawTypeDataBlock(int32 XPos,UParticleEmitter * Emitter,FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360991)

<a id="sym-361038"></a>

## FCascadeEmitterCanvasClient::DrawRequiredBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 101 · prototype

```
void FCascadeEmitterCanvasClient::DrawRequiredBlock(int32 XPos,UParticleEmitter * Emitter,FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360992)

<a id="sym-361039"></a>

## FCascadeEmitterCanvasClient::DrawSpawnBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 102 · prototype

```
void FCascadeEmitterCanvasClient::DrawSpawnBlock(int32 XPos,UParticleEmitter * Emitter,FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360993)

<a id="sym-361040"></a>

## FCascadeEmitterCanvasClient::DrawModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 103 · prototype

```
void FCascadeEmitterCanvasClient::DrawModule(int32 XPos,int32 YPos,UParticleEmitter * Emitter,UParticleModule * Module,FViewport * Viewport,FCanvas * Canvas,bool bDrawEnableButton=true)
```

[Разбор связанной реализации](symbols-0361.md#sym-360994)

<a id="sym-361041"></a>

## FCascadeEmitterCanvasClient::DrawModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 104 · prototype

```
void FCascadeEmitterCanvasClient::DrawModule(FCanvas * Canvas,UParticleModule * Module,FColor ModuleBkgColor,UParticleEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0361.md#sym-360995)

<a id="sym-361042"></a>

## FCascadeEmitterCanvasClient::DrawDraggedModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 105 · prototype

```
void FCascadeEmitterCanvasClient::DrawDraggedModule(UParticleModule * Module,FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360996)

<a id="sym-361043"></a>

## FCascadeEmitterCanvasClient::DrawCurveButton

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 106 · prototype

```
void FCascadeEmitterCanvasClient::DrawCurveButton(UParticleEmitter * Emitter,UParticleModule * Module,bool bHitTesting,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360997)

<a id="sym-361044"></a>

## FCascadeEmitterCanvasClient::DrawColorButton

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 107 · prototype

```
void FCascadeEmitterCanvasClient::DrawColorButton(int32 XPos,UParticleEmitter * Emitter,UParticleModule * Module,bool bHitTesting,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360998)

<a id="sym-361045"></a>

## FCascadeEmitterCanvasClient::Draw3DDrawButton

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 108 · prototype

```
void FCascadeEmitterCanvasClient::Draw3DDrawButton(UParticleEmitter * Emitter,UParticleModule * Module,bool bHitTesting,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-360999)

<a id="sym-361046"></a>

## FCascadeEmitterCanvasClient::DrawEnableButton

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 109 · prototype

```
void FCascadeEmitterCanvasClient::DrawEnableButton(UParticleEmitter * Emitter,UParticleModule * Module,bool bHitTesting,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0361.md#sym-361000)

<a id="sym-361047"></a>

## FCascadeEmitterCanvasClient::DrawModuleDump

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 110 · prototype

```
void FCascadeEmitterCanvasClient::DrawModuleDump(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0362.md#sym-361001)

<a id="sym-361048"></a>

## FCascadeEmitterCanvasClient::FindDesiredModulePosition

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 113 · prototype

```
void FCascadeEmitterCanvasClient::FindDesiredModulePosition(const FIntPoint & Pos,class UParticleEmitter * & OutEmitter,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-0362.md#sym-361002)

Комментарий исходника

```
Helper methods
```

<a id="sym-361049"></a>

## FCascadeEmitterCanvasClient::FindModuleTopLeft

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 114 · prototype

```
FIntPoint FCascadeEmitterCanvasClient::FindModuleTopLeft(class UParticleEmitter * Emitter,class UParticleModule * Module,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0362.md#sym-361003)

<a id="sym-361050"></a>

## FCascadeEmitterCanvasClient::RemoveFromDraggedList

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 117 · prototype

```
void FCascadeEmitterCanvasClient::RemoveFromDraggedList(UParticleModule * Module)
```

[Разбор связанной реализации](symbols-0362.md#sym-361004)

Комментарий исходника

```
Removes the specified module from the dragged module list
```

<a id="sym-361051"></a>

## FCascadeEmitterCanvasClient::GetIconTexture

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 120 · prototype

```
FTexture * FCascadeEmitterCanvasClient::GetIconTexture(ECascadeIcons eIcon)
```

[Разбор связанной реализации](symbols-0362.md#sym-361005)

Комментарий исходника

```
Returns an icon texture
```

<a id="sym-361052"></a>

## FCascadeEmitterCanvasClient::OpenModuleMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 123 · prototype

```
void FCascadeEmitterCanvasClient::OpenModuleMenu()
```

[Разбор связанной реализации](symbols-0362.md#sym-361006)

Комментарий исходника

```
Methods for building the various context menus
```

<a id="sym-361053"></a>

## FCascadeEmitterCanvasClient::OpenEmitterMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 124 · prototype

```
void FCascadeEmitterCanvasClient::OpenEmitterMenu()
```

[Разбор связанной реализации](symbols-0362.md#sym-361007)

<a id="sym-361054"></a>

## FCascadeEmitterCanvasClient::OpenBackgroundMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 125 · prototype

```
void FCascadeEmitterCanvasClient::OpenBackgroundMenu()
```

[Разбор связанной реализации](symbols-0362.md#sym-361008)

<a id="sym-361055"></a>

## FCascadeEmitterCanvasClient::BuildMenuWidgetModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 126 · prototype

```
TSharedRef<SWidget> FCascadeEmitterCanvasClient::BuildMenuWidgetModule()
```

[Разбор связанной реализации](symbols-0362.md#sym-361009)

<a id="sym-361056"></a>

## FCascadeEmitterCanvasClient::BuildMenuWidgetEmitter

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 127 · prototype

```
TSharedRef<SWidget> FCascadeEmitterCanvasClient::BuildMenuWidgetEmitter()
```

[Разбор связанной реализации](symbols-0362.md#sym-361010)

<a id="sym-361057"></a>

## FCascadeEmitterCanvasClient::BuildMenuWidgetBackround

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 128 · prototype

```
TSharedRef<SWidget> FCascadeEmitterCanvasClient::BuildMenuWidgetBackround()
```

[Разбор связанной реализации](symbols-0362.md#sym-361013)

<a id="sym-361058"></a>

## FCascadeEmitterCanvasClient::BuildNewModuleDataTypeMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 129 · prototype

```
void FCascadeEmitterCanvasClient::BuildNewModuleDataTypeMenu(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-0362.md#sym-361014)

<a id="sym-361059"></a>

## FCascadeEmitterCanvasClient::BuildNewModuleSubMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 130 · prototype

```
void FCascadeEmitterCanvasClient::BuildNewModuleSubMenu(FMenuBuilder & Menu,int32 i)
```

[Разбор связанной реализации](symbols-0362.md#sym-361016)

<a id="sym-361060"></a>

## FCascadeEmitterCanvasClient::HasValidChildModules

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 133 · prototype

```
bool FCascadeEmitterCanvasClient::HasValidChildModules(int32 i) const
```

[Разбор связанной реализации](symbols-0362.md#sym-361015)

Комментарий исходника

```
Checks to see if the base module [i] has any valid children
```

<a id="sym-361061"></a>

## FCascadeEmitterCanvasClient::InitializeModuleEntries

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 136 · prototype

```
void FCascadeEmitterCanvasClient::InitializeModuleEntries()
```

[Разбор связанной реализации](symbols-0362.md#sym-361017)

Комментарий исходника

```
Initializes the data used in building the module type context menu options
```

<a id="sym-361062"></a>

## FCascadeEmitterCanvasClient::IsModuleSuitableForModuleMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 139 · prototype

```
bool FCascadeEmitterCanvasClient::IsModuleSuitableForModuleMenu(FString & InModuleName) const
```

[Разбор связанной реализации](symbols-0362.md#sym-361018)

Комментарий исходника

```
Is the module of the given name suitable for the right-click module menu?
```

<a id="sym-361063"></a>

## FCascadeEmitterCanvasClient::IsBaseModuleTypeDataPairSuitableForModuleMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 142 · prototype

```
bool FCascadeEmitterCanvasClient::IsBaseModuleTypeDataPairSuitableForModuleMenu(FString & InModuleName) const
```

[Разбор связанной реализации](symbols-0362.md#sym-361019)

Комментарий исходника

```
Is the base module of the given name suitable for the right-click module menu given the currently selected emitter TypeData?
```

<a id="sym-361064"></a>

## FCascadeEmitterCanvasClient::IsModuleTypeDataPairSuitableForModuleMenu

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 145 · prototype

```
bool FCascadeEmitterCanvasClient::IsModuleTypeDataPairSuitableForModuleMenu(FString & InModuleName) const
```

[Разбор связанной реализации](symbols-0362.md#sym-361020)

Комментарий исходника

```
Is the base module of the given name suitable for the right-click module menu given the currently selected emitter TypeData?
```

<a id="sym-361065"></a>

## FCascadeEmitterCanvasClient::UpdateViewportClientWindowDPIScale

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.h, строка 148 · prototype

```
float FCascadeEmitterCanvasClient::UpdateViewportClientWindowDPIScale() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361021)

Комментарий исходника

```
FViewport interface
```

<a id="sym-361066"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 5 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEdEmitterProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361067"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 6 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEdModuleProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361068"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 7 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEdEmitterEnableProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361069"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 8 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEdDrawModeButtonProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361070"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 9 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEdSoloButtonProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361071"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 10 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEdGraphButton,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361072"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 11 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEdColorButtonProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361073"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 12 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEd3DDrawModeButtonProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361074"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 13 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEdEnableButtonProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361075"></a>

## IMPLEMENT_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.cpp, строка 14 · prototype

```
IMPLEMENT_HIT_PROXY(HCascadeEd3DDrawModeOptionsButtonProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-361076"></a>

## HCascadeEdEmitterProxy::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 14 · prototype

```
HCascadeEdEmitterProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361077"></a>

## HCascadeEdEmitterProxy::HCascadeEdEmitterProxy

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 18 · function

```
HCascadeEdEmitterProxy::HCascadeEdEmitterProxy(class UParticleEmitter * InEmitter)
```

AST · строки 18–21

```
18 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter)
21 Пустое тело функции.
```

<a id="sym-361078"></a>

## HCascadeEdModuleProxy::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 26 · prototype

```
HCascadeEdModuleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361079"></a>

## HCascadeEdModuleProxy::HCascadeEdModuleProxy

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 31 · function

```
HCascadeEdModuleProxy::HCascadeEdModuleProxy(class UParticleEmitter * InEmitter,class UParticleModule * InModule)
```

AST · строки 31–35

```
31 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter), Module(InModule)
35 Пустое тело функции.
```

<a id="sym-361080"></a>

## HCascadeEdEmitterEnableProxy::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 40 · prototype

```
HCascadeEdEmitterEnableProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361081"></a>

## HCascadeEdEmitterEnableProxy::HCascadeEdEmitterEnableProxy

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 44 · function

```
HCascadeEdEmitterEnableProxy::HCascadeEdEmitterEnableProxy(class UParticleEmitter * InEmitter)
```

AST · строки 44–47

```
44 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter)
47 Пустое тело функции.
```

<a id="sym-361082"></a>

## HCascadeEdDrawModeButtonProxy::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 52 · prototype

```
HCascadeEdDrawModeButtonProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361083"></a>

## HCascadeEdDrawModeButtonProxy::HCascadeEdDrawModeButtonProxy

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 57 · function

```
HCascadeEdDrawModeButtonProxy::HCascadeEdDrawModeButtonProxy(class UParticleEmitter * InEmitter,int32 InDrawMode)
```

AST · строки 57–61

```
57 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter), DrawMode(InDrawMode)
61 Пустое тело функции.
```

<a id="sym-361084"></a>

## HCascadeEdSoloButtonProxy::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 66 · prototype

```
HCascadeEdSoloButtonProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361085"></a>

## HCascadeEdSoloButtonProxy::HCascadeEdSoloButtonProxy

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 70 · function

```
HCascadeEdSoloButtonProxy::HCascadeEdSoloButtonProxy(class UParticleEmitter * InEmitter)
```

AST · строки 70–73

```
70 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter)
73 Пустое тело функции.
```

<a id="sym-361086"></a>

## HCascadeEdGraphButton::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 78 · prototype

```
HCascadeEdGraphButton::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361087"></a>

## HCascadeEdGraphButton::HCascadeEdGraphButton

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 83 · function

```
HCascadeEdGraphButton::HCascadeEdGraphButton(class UParticleEmitter * InEmitter,class UParticleModule * InModule)
```

AST · строки 83–87

```
83 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter), Module(InModule)
87 Пустое тело функции.
```

<a id="sym-361088"></a>

## HCascadeEdColorButtonProxy::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 92 · prototype

```
HCascadeEdColorButtonProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361089"></a>

## HCascadeEdColorButtonProxy::HCascadeEdColorButtonProxy

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 97 · function

```
HCascadeEdColorButtonProxy::HCascadeEdColorButtonProxy(class UParticleEmitter * InEmitter,class UParticleModule * InModule)
```

AST · строки 97–101

```
97 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter), Module(InModule)
101 Пустое тело функции.
```

<a id="sym-361090"></a>

## HCascadeEd3DDrawModeButtonProxy::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 106 · prototype

```
HCascadeEd3DDrawModeButtonProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361091"></a>

## HCascadeEd3DDrawModeButtonProxy::HCascadeEd3DDrawModeButtonProxy

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 111 · function

```
HCascadeEd3DDrawModeButtonProxy::HCascadeEd3DDrawModeButtonProxy(class UParticleEmitter * InEmitter,class UParticleModule * InModule)
```

AST · строки 111–115

```
111 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter), Module(InModule)
115 Пустое тело функции.
```

<a id="sym-361092"></a>

## HCascadeEdEnableButtonProxy::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 120 · prototype

```
HCascadeEdEnableButtonProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361093"></a>

## HCascadeEdEnableButtonProxy::HCascadeEdEnableButtonProxy

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 125 · function

```
HCascadeEdEnableButtonProxy::HCascadeEdEnableButtonProxy(class UParticleEmitter * InEmitter,class UParticleModule * InModule)
```

AST · строки 125–129

```
125 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter), Module(InModule)
129 Пустое тело функции.
```

<a id="sym-361094"></a>

## HCascadeEd3DDrawModeOptionsButtonProxy::DECLARE_HIT_PROXY

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 134 · prototype

```
HCascadeEd3DDrawModeOptionsButtonProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-361095"></a>

## HCascadeEd3DDrawModeOptionsButtonProxy::HCascadeEd3DDrawModeOptionsButtonProxy

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterHitProxies.h, строка 139 · function

```
HCascadeEd3DDrawModeOptionsButtonProxy::HCascadeEd3DDrawModeOptionsButtonProxy(class UParticleEmitter * InEmitter,class UParticleModule * InModule)
```

AST · строки 139–143

```
139 Инициализирует — : HHitProxy(HPP_UI), Emitter(InEmitter), Module(InModule)
143 Пустое тело функции.
```

<a id="sym-361096"></a>

## FCascadeModule::FCascadeModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 27 · function

```
FCascadeModule::FCascadeModule()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-361097"></a>

## FCascadeModule::StartupModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 32 · function

```
void FCascadeModule::StartupModule()
```

AST · строки 32–38

```
34 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
35 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
37 Вызывает UParticleSystemComponent::OnSystemPreActivationChange.AddStatic(&FCascade::OnComponentActivationChange)
```

<a id="sym-361098"></a>

## FCascadeModule::ShutdownModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 41 · function

```
void FCascadeModule::ShutdownModule()
```

AST · строки 41–45

```
43 Вызывает MenuExtensibilityManager.Reset()
44 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-361099"></a>

## FCascadeModule::CreateCascade

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 47 · function

```
TSharedRef<ICascade> FCascadeModule::CreateCascade(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UParticleSystem * ParticleSystem)
```

AST · строки 47–53

```
49 Объявляет — TSharedRef<FCascade> NewCascade(new FCascade());
50 Вызывает NewCascade->InitCascade(Mode, InitToolkitHost, ParticleSystem)
51 Вызывает CascadeToolkits.Add(&*NewCascade)
52 Возвращает NewCascade
```

<a id="sym-361100"></a>

## FCascadeModule::CascadeClosed

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 55 · function

```
void FCascadeModule::CascadeClosed(FCascade * CascadeInstance)
```

Передаёт управление CascadeToolkits.Remove с аргументами CascadeInstance. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает CascadeToolkits.Remove(CascadeInstance)
```

<a id="sym-361101"></a>

## FCascadeModule::RefreshCascade

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 60 · function

```
void FCascadeModule::RefreshCascade(UParticleSystem * ParticleSystem)
```

AST · строки 60–69

```
62 Цикл — for (int32 Idx = 0; Idx < CascadeToolkits.Num(); ++Idx)
64   Если (CascadeToolkits[Idx]->GetParticleSystem() == ParticleSystem)
66     Вызывает CascadeToolkits[Idx]->ForceUpdate()
```

<a id="sym-361102"></a>

## FCascadeModule::ConvertModulesToSeeded

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 71 · function

```
void FCascadeModule::ConvertModulesToSeeded(UParticleSystem * ParticleSystem)
```

AST · строки 71–78

```
74 Объявляет — FParticleResetContext ResetCtx;
75 Вызывает ResetCtx.AddTemplate(ParticleSystem)
77 Вызывает FCascade::ConvertAllModulesToSeeded( ParticleSystem )
```

<a id="sym-361103"></a>

## FCascadeModule::GetMenuExtensibilityManager

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 81 · function

```
TSharedPtr<FExtensibilityManager> FCascadeModule::GetMenuExtensibilityManager()
```

AST · строки 81–81

```
81 Возвращает MenuExtensibilityManager
```

<a id="sym-361104"></a>

## FCascadeModule::GetToolBarExtensibilityManager

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 82 · function

```
TSharedPtr<FExtensibilityManager> FCascadeModule::GetToolBarExtensibilityManager()
```

AST · строки 82–82

```
82 Возвращает ToolBarExtensibilityManager
```

<a id="sym-361105"></a>

## IMPLEMENT_MODULE

Plugins/FX/Cascade/Source/Cascade/Private/CascadeModule.cpp, строка 92 · prototype

```
IMPLEMENT_MODULE(FCascadeModule,Cascade)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-361106"></a>

## FCascadeEdPreviewViewportClient::FCascadeEdPreviewViewportClient

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 33 · function

```
FCascadeEdPreviewViewportClient::FCascadeEdPreviewViewportClient(TWeakPtr<FCascade> InCascade,const TSharedRef<SCascadePreviewViewport> & InCascadeViewport)
```

AST · строки 33–184

```
34 Инициализирует — : FEditorViewportClient(nullptr, nullptr, StaticCastSharedRef<SEditorViewport>(InCascadeViewport)) , CascadePtr(InCascade) , CascadePreviewScene(FPreviewScene::ConstructionValues() .SetLightRotation(FRotator(-45.f, 180.f, 0.f)) .SetSkyBrightness(0.25f) .SetLightBrightness(1.f)) , VectorFieldHitproxyInfo(0) , LightRotSpeed(0.22f)
43 Записывает в PreviewScene значение &CascadePreviewScene
44 Вызывает check(CascadePtr.IsValid() && EditorViewportWidget.IsValid())
46 Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
47 Объявляет — UCascadeParticleSystemComponent* ParticleSystemComponent = CascadePtr.Pin()->GetParticleSystemComponent();
48 Объявляет — UVectorFieldComponent* LocalVectorFieldPreviewComponent = CascadePtr.Pin()->GetLocalVectorFieldComponent();
49 Объявляет — UCascadeOptions* EditorOptions = CascadePtr.Pin()->GetEditorOptions();
51 Вызывает check(EditorOptions)
54 Записывает в ParticleSystemComponent->CascadePreviewViewportPtr значение this
55 Записывает в ParticleSystemComponent->CastShadow значение true
56 Вызывает CascadePreviewScene.AddComponent(ParticleSystemComponent, FTransform::Identity)
57 Вызывает ParticleSystemComponent->SetFlags(RF_Transactional)
60 Записывает в LocalVectorFieldPreviewComponent->bPreviewVectorField значение true
61 Вызывает LocalVectorFieldPreviewComponent->SetVisibility(false)
62 Вызывает CascadePreviewScene.AddComponent(LocalVectorFieldPreviewComponent,FTransform::Identity)
66 Записывает в EngineShowFlags значение FEngineShowFlags(ESFIM_Game)
67 Записывает в EngineShowFlags.Game значение 0
68 Вызывает EngineShowFlags.SetSnap(0)
70 Вызывает SetViewMode(VMI_Lit)
72 Вызывает EngineShowFlags.DisableAdvancedFeatures()
73 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
74 Записывает в EngineShowFlags.SeparateTranslucency значение true
76 Вызывает OverrideNearClipPlane(1.0f)
78 Вызывает SetViewLocation( FVector(-200.f, 0.f, 0.f) )
79 Вызывает SetViewRotation( FRotator::ZeroRotator )
81 Записывает в PreviewAngle значение FRotator::ZeroRotator
82 Записывает в PreviewDistance значение 0.f
83 Записывает в bCaptureScreenShot значение false
85 Записывает в BackgroundColor значение FColor::Black
87 Записывает в WidgetAxis значение EAxisList::None
88 Записывает в WidgetMM значение WMM_Translate
89 Записывает в bManipulatingVectorField значение false
91 Записывает в DrawFlags значение ParticleCounts | ParticleSystemCompleted
93 Записывает в bUsingOrbitCamera значение true
95 Записывает в WireSphereRadius значение 150.0f
97 Объявляет — FColor GridColorAxis(0, 0, 80);
98 Объявляет — FColor GridColorMajor(0, 0, 72);
99 Объявляет — FColor GridColorMinor(0, 0, 64);
101 Записывает в GridColorAxis значение CascadePtr.Pin()->GetEditorOptions()->GridColor_Hi
102 Записывает в GridColorMajor значение CascadePtr.Pin()->GetEditorOptions()->GridColor_Low
103 Записывает в GridColorMinor значение CascadePtr.Pin()->GetEditorOptions()->GridColor_Low
105 Записывает в DrawHelper.bDrawGrid значение CascadePtr.Pin()->GetEditorOptions()->bShowGrid
106 Записывает в DrawHelper.GridColorAxis значение GridColorAxis
107 Записывает в DrawHelper.GridColorMajor значение GridColorMajor
108 Записывает в DrawHelper.GridColorMinor значение GridColorMinor
109 Записывает в DrawHelper.bDrawKillZ значение false
110 Записывает в DrawHelper.bDrawWorldBox значение false
111 Записывает в DrawHelper.bDrawPivot значение false
112 Записывает в DrawHelper.PerspectiveGridSize значение CascadePtr.Pin()->GetEditorOptions()->GridPerspectiveSize
113 Записывает в DrawHelper.DepthPriorityGroup значение SDPG_World
115 Если (DrawHelper.bDrawGrid)
117   Вызывает EngineShowFlags.SetGrid(true)
120 Если (EditorOptions->FloorMesh == TEXT(""))
122   Если (ParticleSystem != NULL)
124     Записывает в EditorOptions->FloorMesh значение ParticleSystem->FloorMesh
125     Записывает в EditorOptions->FloorScale значение ParticleSystem->FloorScale
126     Записывает в EditorOptions->FloorScale3D значение ParticleSystem->FloorScale3D
128   Иначе
130     Записывает в EditorOptions->FloorMesh значение FString::Printf(TEXT("/Engine/EditorMeshes/AnimTreeEd_PreviewFloor.AnimTreeEd_PreviewFloor"))
131     Записывает в EditorOptions->FloorScale значение 1.0f
132     Записывает в EditorOptions->FloorScale3D значение FVector(1.0f, 1.0f, 1.0f)
134   Записывает в EditorOptions->bShowFloor значение false
137 Объявляет — UStaticMesh* Mesh = NULL;
138 Записывает в FloorComponent значение NULL
139 Если (ParticleSystem)
141   Записывает в Mesh значение (UStaticMesh*)StaticLoadObject(UStaticMesh::StaticClass(),NULL, *(ParticleSystem->FloorMesh),NULL,LOAD_None,NULL)
144 Если ((Mesh == NULL) && (EditorOptions->FloorMesh != TEXT("")))
146   Записывает в Mesh значение (UStaticMesh*)StaticLoadObject(UStaticMesh::StaticClass(),NULL, *(EditorOptions->FloorMesh),NULL,LOAD_None,NULL)
149 Если (Mesh == NULL)
152   Записывает в EditorOptions->FloorMesh значение FString::Printf(TEXT("/Engine/EditorMeshes/AnimTreeEd_PreviewFloor.AnimTreeEd_PreviewFloor"))
153   Записывает в Mesh значение (UStaticMesh*)StaticLoadObject(UStaticMesh::StaticClass(),NULL, *(EditorOptions->FloorMesh),NULL,LOAD_None,NULL)
157 Если (Mesh)
159   Записывает в FloorComponent значение NewObject<UStaticMeshComponent>(GetTransientPackage(), TEXT("FloorComponent"))
160   Вызывает check(FloorComponent)
161   Вызывает FloorComponent->SetStaticMesh(Mesh)
162   Записывает в FloorComponent->DepthPriorityGroup значение SDPG_World
165   Вызывает FloorComponent->SetVisibility(EditorOptions->bShowFloor)
166   Если (ParticleSystem)
168     Вызывает FloorComponent->SetRelativeLocation_Direct(ParticleSystem->FloorPosition)
169     Вызывает FloorComponent->SetRelativeRotation_Direct(ParticleSystem->FloorRotation)
170     Вызывает FloorComponent->SetRelativeScale3D(ParticleSystem->FloorScale3D)
172   Иначе
174     Вызывает FloorComponent->SetRelativeLocation_Direct(EditorOptions->FloorPosition)
175     Вызывает FloorComponent->SetRelativeRotation_Direct(EditorOptions->FloorRotation)
176     Вызывает FloorComponent->SetRelativeScale3D(EditorOptions->FloorScale3D)
179   Объявляет — FPhysScene* PhysScene = new FPhysScene();
180   Вызывает CascadePreviewScene.GetWorld()->SetPhysicsScene(PhysScene)
182   Вызывает CascadePreviewScene.AddComponent(FloorComponent,FTransform::Identity)
```

<a id="sym-361107"></a>

## FCascadeEdPreviewViewportClient::AddReferencedObjects

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 186 · function

```
void FCascadeEdPreviewViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 186–191

```
188 Вызывает FEditorViewportClient::AddReferencedObjects(Collector)
190 Вызывает CascadePreviewScene.AddReferencedObjects(Collector)
```

<a id="sym-361108"></a>

## FCascadeEdPreviewViewportClient::CanCycleWidgetMode

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 193 · function

```
bool FCascadeEdPreviewViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–197

```
196 Возвращает false
```

<a id="sym-361109"></a>

## FCascadeEdPreviewViewportClient::~FCascadeEdPreviewViewportClient

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 199 · function

```
FCascadeEdPreviewViewportClient::~FCascadeEdPreviewViewportClient()
```

AST · строки 199–201

```
200 Пустое тело функции.
```

<a id="sym-361110"></a>

## FCascadeEdPreviewViewportClient::Draw

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 203 · function

```
void FCascadeEdPreviewViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 203–539

```
205 Если (!CascadePtr.IsValid())
207   Завершает вызов без значения
210 Вызывает Canvas->Clear( GetPreviewBackgroundColor())
213 Вызывает CascadePreviewScene.ClearLineBatcher()
215 Объявляет — ULineBatchComponent* LineBatcher = CascadePreviewScene.GetLineBatcher();
216 Вызывает CascadePreviewScene.RemoveComponent(LineBatcher)
218 Объявляет — const FVector XAxis(1,0,0);
219 Объявляет — const FVector YAxis(0,1,0);
220 Объявляет — const FVector ZAxis(0,0,1);
222 Если (GetDrawElement(OriginAxis))
224   Объявляет — FMatrix ArrowMatrix = FMatrix(XAxis, YAxis, ZAxis, FVector::ZeroVector);
225   Вызывает LineBatcher->DrawDirectionalArrow(ArrowMatrix, FColorList::Red, 10.f, 1.0f, SDPG_World)
227   Записывает в ArrowMatrix значение FMatrix(YAxis, ZAxis, XAxis, FVector::ZeroVector)
228   Вызывает LineBatcher->DrawDirectionalArrow(ArrowMatrix, FColorList::Green, 10.f, 1.0f, SDPG_World)
230   Записывает в ArrowMatrix значение FMatrix(ZAxis, XAxis, YAxis, FVector::ZeroVector)
231   Вызывает LineBatcher->DrawDirectionalArrow(ArrowMatrix, FColorList::Blue, 10.f, 1.0f, SDPG_World)
234 Если (GetDrawElement(WireSphere))
236   Объявляет — FVector Base(0.f);
237   Объявляет — FColor WireColor = FColor::Red;
238   Объявляет — const int32 NumRings = 16;
239   Объявляет — const float RotatorMultiplier = 360.f / NumRings;
240   Объявляет — const int32 NumSides = 32;
241   Цикл — for (int32 i = 0; i < NumRings; i++)
243     Объявляет — FVector RotXAxis;
244     Объявляет — FVector RotYAxis;
245     Объявляет — FVector RotZAxis;
247     Объявляет — FRotationMatrix RotMatrix(FRotator(i * RotatorMultiplier, 0, 0));
248     Записывает в RotXAxis значение RotMatrix.TransformPosition(XAxis)
249     Записывает в RotYAxis значение RotMatrix.TransformPosition(YAxis)
250     Записывает в RotZAxis значение RotMatrix.TransformPosition(ZAxis)
251     Вызывает LineBatcher->DrawCircle(Base, RotXAxis, RotYAxis, WireColor, WireSphereRadius, NumSides, SDPG_World)
252     Вызывает LineBatcher->DrawCircle(Base, RotXAxis, RotZAxis, WireColor, WireSphereRadius, NumSides, SDPG_World)
253     Вызывает LineBatcher->DrawCircle(Base, RotYAxis, RotZAxis, WireColor, WireSphereRadius, NumSides, SDPG_World)
255     Записывает в RotMatrix значение FRotationMatrix(FRotator(0, i * RotatorMultiplier, 0))
256     Записывает в RotXAxis значение RotMatrix.TransformPosition(XAxis)
257     Записывает в RotYAxis значение RotMatrix.TransformPosition(YAxis)
258     Записывает в RotZAxis значение RotMatrix.TransformPosition(ZAxis)
259     Вызывает LineBatcher->DrawCircle(Base, RotXAxis, RotYAxis, WireColor, WireSphereRadius, NumSides, SDPG_World)
260     Вызывает LineBatcher->DrawCircle(Base, RotXAxis, RotZAxis, WireColor, WireSphereRadius, NumSides, SDPG_World)
261     Вызывает LineBatcher->DrawCircle(Base, RotYAxis, RotZAxis, WireColor, WireSphereRadius, NumSides, SDPG_World)
265 Объявляет — FEngineShowFlags SavedEngineShowFlags = EngineShowFlags;
267 Если (GetDrawElement(Bounds))
269   Вызывает EngineShowFlags.SetBounds(true)
270   Записывает в EngineShowFlags.Game значение 1
273 Вызывает EngineShowFlags.SetVectorFields(GetDrawElement(VectorFields))
275 Вызывает CascadePreviewScene.AddComponent(LineBatcher,FTransform::Identity)
277 Объявляет — FVector2D ScaledViewportSize = FVector2D(InViewport->GetSizeXY()) / Canvas->GetDPIScale();
278 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
280 Записывает в EngineShowFlags значение SavedEngineShowFlags
281 Объявляет — FCanvasTextItem TextItem( FVector2D::ZeroVector, FText::GetEmpty(), GEngine->GetTinyFont(), FLinearColor::White );
282 Если (GetDrawElement(ParticleCounts) || GetDrawElement(ParticleTimes) || GetDrawElement(ParticleEvents) || GetDrawElement(ParticleMemory) || GetDrawElement(ParticleSystemCompleted))
285   Объявляет — FString strOutput;
286   Объявляет — const int32 XPosition = ScaledViewportSize.X - 5;
287   Объявляет — int32 YPosition = ScaledViewportSize.Y - (GetDrawElement(ParticleMemory) ? 15 : 5);
289   Объявляет — UParticleSystemComponent* PartComp = CascadePtr.Pin()->GetParticleSystemComponent();
291   Объявляет — int32 iWidth, iHeight;
293   Если (PartComp->EmitterInstances.Num())
295     Цикл — for (int32 i = 0; i < PartComp->EmitterInstances.Num(); i++)
297       Объявляет — FParticleEmitterInstance* Instance = PartComp->EmitterInstances[i];
298       Если (!Instance || !Instance->SpriteTemplate)
300         Переходит к следующей итерации — continue;
302       Объявляет — UParticleLODLevel* LODLevel = Instance->SpriteTemplate->GetCurrentLODLevel(Instance);
303       Если (!LODLevel)
305         Переходит к следующей итерации — continue;
308       Если (GetDrawElement(EmitterTickTimes))
310         Объявляет — FString StatLine = Instance->SpriteTemplate->EmitterName.ToString() + " tick: " + FString::Printf(TEXT("%.3f ms"), Instance->LastTickDurationMs);
311         Вызывает Canvas->DrawShadowedString(0, i*16+25, *StatLine, GEngine->GetTinyFont(), FLinearColor::Gray)
314       Записывает в strOutput значение TEXT("")
315       Если (Instance->SpriteTemplate->EmitterRenderMode != ERM_None)
317         Объявляет — UParticleLODLevel* HighLODLevel = Instance->SpriteTemplate->GetLODLevel(0);
318         Если (GetDrawElement(ParticleCounts))
320           Обновляет strOutput операцией += с FString::Printf(TEXT("%4d/%4d"), Instance->ActiveParticles, HighLODLevel->PeakActiveParticles)
323         Если (GetDrawElement(ParticleTimes))
325           Если (GetDrawElement(ParticleCounts))
327             Обновляет strOutput операцией += с TEXT("/")
329           Обновляет strOutput операцией += с FString::Printf(TEXT("%8.4f/%8.4f"), Instance->EmitterTime, Instance->SecondsSinceCreation)
332         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
333           Если (GetDrawElement(ParticleEvents))
335             Если (GetDrawElement(ParticleCounts) || GetDrawElement(ParticleTimes))
337               Обновляет strOutput операцией += с TEXT("/")
339             Обновляет strOutput операцией += с FString::Printf(TEXT("Evts: %4d/%4d"), Instance->EventCount, Instance->MaxEventCount)
342         Вызывает UCanvas::ClippedStrLen(GEngine->GetTinyFont(), 1.0f, 1.0f, iWidth, iHeight, *strOutput)
343         Вызывает TextItem.SetColor( Instance->SpriteTemplate->EmitterEditorColor )
344         Записывает в TextItem.Text значение FText::FromString( strOutput )
345         Вызывает Canvas->DrawItem( TextItem, XPosition - iWidth, YPosition - iHeight )
346         Обновляет YPosition операцией -= с iHeight - 2
350     Если (GetDrawElement(ParticleMemory))
352       Записывает в YPosition значение ScaledViewportSize.Y - 5
353       Объявляет — FString MemoryOutput = FString::Printf(TEXT("Template: %.0f KByte / Instance: %.0f KByte"), (float)ParticleSystemRootSize / 1024.0f + (float)ParticleModuleMemSize / 1024.0f, (float)PSysCompRootSize / 1024.0f + (float)PSysCompResourceSize / 1024.0f);
356       Вызывает UCanvas::ClippedStrLen(GEngine->GetTinyFont(), 1.0f, 1.0f, iWidth, iHeight, *MemoryOutput)
357       Вызывает TextItem.SetColor( FLinearColor::White )
358       Записывает в TextItem.Text значение FText::FromString( MemoryOutput )
359       Вызывает Canvas->DrawItem( TextItem, XPosition - iWidth, YPosition - iHeight )
362   Иначе
364     Цикл — for (int32 i = 0; i < PartComp->Template->Emitters.Num(); i++)
366       Записывает в strOutput значение TEXT("")
367       Объявляет — UParticleEmitter* Emitter = PartComp->Template->Emitters[i];
368       Объявляет — UParticleLODLevel* LODLevel = Emitter->GetLODLevel(0);
369       Если (LODLevel && LODLevel->bEnabled && (Emitter->EmitterRenderMode != ERM_None))
371         Если (GetDrawElement(ParticleCounts))
373           Обновляет strOutput операцией += с FString::Printf(TEXT("%4d/%4d"), 0, LODLevel->PeakActiveParticles)
376         Если (GetDrawElement(ParticleTimes))
378           Если (GetDrawElement(ParticleCounts))
380             Обновляет strOutput операцией += с TEXT("/")
382           Обновляет strOutput операцией += с FString::Printf(TEXT("%8.4f/%8.4f"), 0.f, 0.f)
384         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
385           Если (GetDrawElement(ParticleEvents))
387             Если (GetDrawElement(ParticleCounts) || GetDrawElement(ParticleTimes))
389               Обновляет strOutput операцией += с TEXT("/")
391             Обновляет strOutput операцией += с FString::Printf(TEXT("Evts: %4d/%4d"), 0, 0)
394         Вызывает UCanvas::ClippedStrLen(GEngine->GetTinyFont(), 1.0f, 1.0f, iWidth, iHeight, *strOutput)
395         Вызывает TextItem.SetColor( Emitter->EmitterEditorColor )
396         Записывает в TextItem.Text значение FText::FromString( strOutput )
397         Вызывает Canvas->DrawItem( TextItem, XPosition - iWidth, YPosition - iHeight )
398         Обновляет YPosition операцией -= с iHeight - 2
402     Если (GetDrawElement(ParticleMemory))
404       Записывает в YPosition значение ScaledViewportSize.Y - 5
405       Объявляет — FString MemoryOutput = FString::Printf(TEXT("Template: %.0f KByte / Instance: %.0f KByte"), (float)ParticleSystemRootSize / 1024.0f + (float)ParticleModuleMemSize / 1024.0f, (float)PSysCompRootSize / 1024.0f + (float)PSysCompResourceSize / 1024.0f);
408       Вызывает UCanvas::ClippedStrLen(GEngine->GetTinyFont(), 1.0f, 1.0f, iWidth, iHeight, *MemoryOutput)
409       Вызывает TextItem.SetColor( FLinearColor::White )
410       Записывает в TextItem.Text значение FText::FromString( MemoryOutput )
411       Вызывает Canvas->DrawItem( TextItem, XPosition - iWidth, YPosition - iHeight )
415   Если (GetDrawElement(ParticleSystemCompleted))
417     Если (PartComp->HasCompleted())
419       Вызывает TextItem.SetColor(FLinearColor::White)
420       Записывает в TextItem.Text значение LOCTEXT("SystemCompleted", "Completed")
421       Записывает в TextItem.bCentreX значение true
422       Записывает в TextItem.bCentreY значение true
423       Вызывает Canvas->DrawItem(TextItem, ScaledViewportSize.X * 0.5f, ScaledViewportSize.Y - 10)
424       Записывает в TextItem.bCentreX значение false
425       Записывает в TextItem.bCentreY значение false
430 Объявляет — float MiscMessageY = ScaledViewportSize.Y - 75.0f;
431 Объявляет — float MisMessageYSep = 15;
433 Если (CascadePtr.Pin()->GetParticleSystem()->bUseFixedRelativeBoundingBox == false)
435   Объявляет — UParticleSystemComponent* PartComp = CascadePtr.Pin()->GetParticleSystemComponent();
436   Если (PartComp->EmitterInstances.Num())
439     Цикл — for (int32 i = 0; i < PartComp->EmitterInstances.Num(); i++)
441       Объявляет — FParticleEmitterInstance* Instance = PartComp->EmitterInstances[i];
442       Если (!Instance || !Instance->SpriteTemplate)
444         Переходит к следующей итерации — continue;
447       Объявляет — UParticleLODLevel* LODLevel = Instance->SpriteTemplate->GetCurrentLODLevel(Instance);
448       Если (!LODLevel || !LODLevel->TypeDataModule)
450         Переходит к следующей итерации — continue;
453       Объявляет — const bool bIsAGPUEmitter = LODLevel->TypeDataModule->IsA(UParticleModuleTypeDataGpu::StaticClass());
454       Если (bIsAGPUEmitter)
456         Объявляет — const int32 XPosition = 5;
457         Объявляет — const int32 YPosition = MiscMessageY;
458         Обновляет MiscMessageY операцией -= с MisMessageYSep
459         Объявляет — FString strOutput = NSLOCTEXT("Cascade", "NoFixedBounds_Warning", "WARNING: This particle system has no fixed bounding box and contains a GPU emitter.").ToString();
460         Вызывает TextItem.SetColor( FLinearColor::White )
461         Записывает в TextItem.Text значение FText::FromString( strOutput )
462         Вызывает Canvas->DrawItem( TextItem, XPosition, YPosition )
463         Выходит из ближайшего цикла или switch — break;
469 Объявляет — int32 DetailMode = CascadePtr.Pin()->GetDetailMode();
471 Если (DetailMode != DM_Epic)
473   Объявляет — FString DetailModeOutput = FString::Printf(TEXT("DETAIL MODE: %s"), (DetailMode == DM_High) ? TEXT("HIGH") : (DetailMode == DM_Medium) ? TEXT("MEDIUM") : TEXT("LOW"));
474   Вызывает TextItem.SetColor( FLinearColor::Red )
475   Записывает в TextItem.Text значение FText::FromString( DetailModeOutput )
476   Вызывает Canvas->DrawItem(TextItem, 5.0f, MiscMessageY)
477   Обновляет MiscMessageY операцией -= с MisMessageYSep
480 Если (GEngine->bEnableEditorPSysRealtimeLOD)
482   Вызывает TextItem.SetColor( FLinearColor(0.25f, 0.25f, 1.0f) )
483   Записывает в TextItem.Text значение LOCTEXT("LODPREVIEWMODEENABLED","LOD PREVIEW MODE ENABLED")
484   Вызывает Canvas->DrawItem(TextItem, 5.0f, MiscMessageY)
485   Обновляет MiscMessageY операцией -= с MisMessageYSep
488 Объявляет — EParticleSignificanceLevel ReqSignificance = CascadePtr.Pin()->GetRequiredSignificance();
489 Если (ReqSignificance != EParticleSignificanceLevel::Low)
491   Объявляет — FString ReqSigOutput = FString::Printf(TEXT("REQUIRED SIGNIFICANCE: %s"), (ReqSignificance == EParticleSignificanceLevel::Medium) ? TEXT("MEDIUM") : ((ReqSignificance == EParticleSignificanceLevel::High) ? TEXT("HIGH") : TEXT("CRITICAL")));
492   Вызывает TextItem.SetColor(FLinearColor::Red)
493   Записывает в TextItem.Text значение FText::FromString(ReqSigOutput)
494   Вызывает Canvas->DrawItem(TextItem, 5.0f, MiscMessageY)
495   Обновляет MiscMessageY операцией -= с MisMessageYSep
498 Если (UParticleSystem* PSys = CascadePtr.Pin()->GetParticleSystem())
500   Если (!PSys->CanTickInAnyThread())
503     Вызывает TextItem.SetColor(FLinearColor::Red)
504     Записывает в TextItem.Text значение FText::FromString(TEXT("NO ASYNC TICK"))
505     Вызывает Canvas->DrawItem(TextItem, 5.0f, MiscMessageY)
506     Обновляет MiscMessageY операцией -= с MisMessageYSep
511 Если (bCaptureScreenShot)
513   Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
514   Объявляет — int32 SrcWidth = InViewport->GetSizeXY().X;
515   Объявляет — int32 SrcHeight = InViewport->GetSizeXY().Y;
517   Объявляет — TArray<FColor> OrigBitmap;
518   Если (InViewport->ReadPixels(OrigBitmap))
520     Вызывает check(OrigBitmap.Num() == SrcWidth * SrcHeight)
523     Объявляет — TArray<FColor> ScaledBitmap;
524     Объявляет — int32 ScaledWidth = 512;
525     Объявляет — int32 ScaledHeight = 512;
526     Вызывает FImageUtils::CropAndScaleImage(SrcWidth, SrcHeight, ScaledWidth, ScaledHeight, OrigBitmap, ScaledBitmap)
529     Объявляет — FCreateTexture2DParameters Params;
530     Записывает в Params.bDeferCompression значение true
531     Записывает в ParticleSystem->ThumbnailImage значение FImageUtils::CreateTexture2D(ScaledWidth, ScaledHeight, ScaledBitmap, ParticleSystem, TEXT("ThumbnailTexture"), RF_NoFlags, Params)
533     Записывает в ParticleSystem->ThumbnailImageOutOfDate значение false
534     Вызывает ParticleSystem->MarkPackageDirty()
537   Записывает в bCaptureScreenShot значение false
```

<a id="sym-361111"></a>

## FCascadeEdPreviewViewportClient::Draw

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 541 · function

```
void FCascadeEdPreviewViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 541–593

```
543 Вызывает DrawHelper.Draw(View, PDI)
546 Объявляет — UParticleModuleVectorFieldLocal* VectorFieldModule = Cast<UParticleModuleVectorFieldLocal>(CascadePtr.Pin()->GetSelectedModule());
547 Если (VectorFieldModule)
549   Объявляет — const FVector WidgetOrigin = VectorFieldModule->RelativeTranslation;
550   Объявляет — const FRotator WidgetRotation = (WidgetMM == WMM_Translate) ? FRotator::ZeroRotator : VectorFieldModule->RelativeRotation;
551   Объявляет — const FTransform WidgetTransform( WidgetRotation, WidgetOrigin, FVector(1.0f,1.0f,1.0f));
555   Вызывает FUnrealEdUtils::DrawWidget(View, PDI, WidgetTransform.ToMatrixWithScale(), VectorFieldHitproxyInfo, 0, WidgetAxis, WidgetMM)
558 Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
559 Объявляет — UCascadeParticleSystemComponent* ParticleSystemComponent = CascadePtr.Pin()->GetParticleSystemComponent();
561 Цикл — for (int32 i = 0; i < ParticleSystem->Emitters.Num(); i++)
563   Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[i];
564   Если (Emitter == NULL)
566     Переходит к следующей итерации — continue;
571   Если (i < ParticleSystemComponent->EmitterInstances.Num())
573     Объявляет — FParticleEmitterInstance* EmitterInst = ParticleSystemComponent->EmitterInstances[i];
574     Если (EmitterInst && EmitterInst->SpriteTemplate)
576       Вызывает check(EmitterInst->SpriteTemplate == Emitter)
578       Объявляет — UParticleLODLevel* LODLevel = Emitter->GetCurrentLODLevel(EmitterInst);
579       Цикл — for(int32 j=0; j< LODLevel->Modules.Num(); j++)
581         Объявляет — UParticleModule* Module = LODLevel->Modules[j];
582         Если (Module && Module->bSupported3DDrawMode && Module->b3DDrawMode)
584           Вызывает Module->Render3DPreview({ *EmitterInst, View, PDI })
592 Вызывает DrawPreviewLightVisualization(View, PDI)
```

<a id="sym-361112"></a>

## FCascadeEdPreviewViewportClient::InputKey

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 595 · function

```
bool FCascadeEdPreviewViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 595–654

```
598 Вызывает UpdateAndApplyCursorVisibility()
600 Объявляет — bool bHandled = false;
601 Объявляет — const int32 HitX = InEventArgs.Viewport->GetMouseX();
602 Объявляет — const int32 HitY = InEventArgs.Viewport->GetMouseY();
604 Если (InEventArgs.Key == EKeys::LeftMouseButton)
606   Если (InEventArgs.Event == IE_Pressed)
608     Вызывает InEventArgs.Viewport->InvalidateHitProxy()
609     Объявляет — HHitProxy* HitResult = InEventArgs.Viewport->GetHitProxy(HitX,HitY);
610     Если (HitResult && HitResult->IsA(HWidgetUtilProxy::StaticGetType()))
612       Объявляет — HWidgetUtilProxy* WidgetProxy = (HWidgetUtilProxy*)HitResult;
613       Если (WidgetProxy->Info1 == VectorFieldHitproxyInfo)
615         Записывает в bManipulatingVectorField значение true
617       Записывает в WidgetAxis значение WidgetProxy->Axis
620       Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( InEventArgs.Viewport, GetScene(), EngineShowFlags ));
621       Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
622       Вызывает WidgetProxy->CalcVectors(View, FViewportClick(View, this, InEventArgs.Key, InEventArgs.Event, HitX, HitY), LocalManipulateDir, WorldManipulateDir, DragX, DragY)
623       Записывает в bHandled значение true
626   Иначе
626     Если (InEventArgs.Event == IE_Released)
628       Если (bManipulatingVectorField)
630         Записывает в WidgetAxis значение EAxisList::None
631         Записывает в bManipulatingVectorField значение false
633         Записывает в bHandled значение true
637 Иначе
637   Если (InEventArgs.Key == EKeys::SpaceBar && InEventArgs.Event == IE_Pressed)
639     Если (CascadePtr.Pin()->GetSelectedModule() && CascadePtr.Pin()->GetSelectedModule()->IsA(UParticleModuleVectorFieldLocal::StaticClass()))
641       Записывает в bHandled значение true
643       Записывает в WidgetMM значение (EWidgetMovementMode)((WidgetMM+1) % WMM_MAX)
647 Если ( !bHandled )
649   Записывает в bHandled значение FEditorViewportClient::InputKey(InEventArgs)
653 Возвращает bHandled
```

<a id="sym-361113"></a>

## FCascadeEdPreviewViewportClient::InputAxis

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 662 · function

```
bool FCascadeEdPreviewViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

AST · строки 662–709

```
664 Объявляет — bool bHandled = false;
666 Объявляет — const float Delta = Args.AmountDepressed;
668 Если (bManipulatingVectorField)
670   Объявляет — UParticleModuleVectorFieldLocal* VectorFieldModule = Cast<UParticleModuleVectorFieldLocal>(CascadePtr.Pin()->GetSelectedModule());
671   Если (VectorFieldModule)
673     Объявляет — const float MoveX = ((Args.Key == EKeys::MouseX) ? Delta : 0.0f) * DragX;
674     Объявляет — const float MoveY = ((Args.Key == EKeys::MouseY) ? Delta : 0.0f) * DragY;
675     Объявляет — const float MoveAmount = MoveX + MoveY;
677     Вызывает VectorFieldModule->PreEditChange(nullptr)
678     Если (WidgetMM == WMM_Translate)
680       Обновляет VectorFieldModule->RelativeTranslation операцией += с (LocalManipulateDir * MoveAmount * CVarCascadeDragSpeed.GetValueOnGameThread())
682     Иначе
682       Если (WidgetMM == WMM_Rotate)
684         Объявляет — const FQuat CurrentRotation = VectorFieldModule->RelativeRotation.Quaternion();
685         Объявляет — const FQuat DeltaRotation(LocalManipulateDir, -MoveAmount * CVarCascadeRotateSpeed.GetValueOnGameThread());
686         Объявляет — const FQuat NewRotation = CurrentRotation * DeltaRotation;
687         Записывает в VectorFieldModule->RelativeRotation значение FRotator(NewRotation)
689       Иначе
689         Если (WidgetMM == WMM_Scale)
691           Обновляет VectorFieldModule->RelativeScale3D операцией += с (LocalManipulateDir * MoveAmount * CVarCascadeScaleSpeed.GetValueOnGameThread())
693     Вызывает VectorFieldModule->PostEditChange()
696   Записывает в bHandled значение true
698 Иначе
700   Записывает в bHandled значение FEditorViewportClient::InputAxis(Args)
703 Если (!IsRealtime() && !FMath::IsNearlyZero(Delta))
705   Вызывает Args.Viewport->Invalidate()
708 Возвращает bHandled
```

<a id="sym-361114"></a>

## FCascadeEdPreviewViewportClient::SetPreviewCamera

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 711 · function

```
void FCascadeEdPreviewViewportClient::SetPreviewCamera(const FRotator & NewPreviewAngle,float NewPreviewDistance)
```

AST · строки 711–720

```
713 Записывает в PreviewAngle значение NewPreviewAngle
714 Записывает в PreviewDistance значение NewPreviewDistance
716 Вызывает SetViewLocation( PreviewAngle.Vector() * -PreviewDistance )
717 Вызывает SetViewRotation( PreviewAngle )
719 Вызывает Viewport->Invalidate()
```

<a id="sym-361115"></a>

## FCascadeEdPreviewViewportClient::UpdateMemoryInformation

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 722 · function

```
void FCascadeEdPreviewViewportClient::UpdateMemoryInformation()
```

AST · строки 722–766

```
724 Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
725 Объявляет — UCascadeParticleSystemComponent* ParticleSystemComponent = CascadePtr.Pin()->GetParticleSystemComponent();
726 Если (ParticleSystem != NULL)
728   Объявляет — FArchiveCountMem MemCount(ParticleSystem);
729   Записывает в ParticleSystemRootSize значение MemCount.GetMax()
731   Записывает в ParticleModuleMemSize значение 0
732   Объявляет — TMap<UParticleModule*,bool> ModuleList;
733   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < ParticleSystem->Emitters.Num(); EmitterIdx++)
735     Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[EmitterIdx];
736     Если (Emitter != NULL)
738       Цикл — for (int32 LODIdx = 0; LODIdx < Emitter->LODLevels.Num(); LODIdx++)
740         Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[LODIdx];
741         Если (LODLevel != NULL)
743           Вызывает ModuleList.Add(LODLevel->RequiredModule, true)
744           Вызывает ModuleList.Add(LODLevel->SpawnModule, true)
745           Цикл — for (int32 ModuleIdx = 0; ModuleIdx < LODLevel->Modules.Num(); ModuleIdx++)
747             Вызывает ModuleList.Add(LODLevel->Modules[ModuleIdx], true)
753   Цикл — for (TMap<UParticleModule*,bool>::TIterator ModuleIt(ModuleList); ModuleIt; ++ModuleIt)
755     Объявляет — UParticleModule* Module = ModuleIt.Key();
756     Объявляет — FArchiveCountMem ModuleCount(Module);
757     Обновляет ParticleModuleMemSize операцией += с ModuleCount.GetMax()
760 Если (ParticleSystemComponent != NULL)
762   Объявляет — FArchiveCountMem ComponentMemCount(ParticleSystemComponent);
763   Записывает в PSysCompRootSize значение ComponentMemCount.GetMax()
764   Записывает в PSysCompResourceSize значение ParticleSystemComponent->GetResourceSizeBytes(EResourceSizeMode::Exclusive)
```

<a id="sym-361116"></a>

## FCascadeEdPreviewViewportClient::CreateThumbnail

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 768 · function

```
void FCascadeEdPreviewViewportClient::CreateThumbnail()
```

AST · строки 768–777

```
770 Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
772 Записывает в ParticleSystem->ThumbnailAngle значение PreviewAngle
773 Записывает в ParticleSystem->ThumbnailDistance значение PreviewDistance
774 Записывает в ParticleSystem->PreviewComponent значение NULL
776 Записывает в bCaptureScreenShot значение true
```

<a id="sym-361117"></a>

## FCascadeEdPreviewViewportClient::GetScene

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 779 · function

```
FSceneInterface * FCascadeEdPreviewViewportClient::GetScene() const
```

Возвращает результат CascadePreviewScene.GetScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает CascadePreviewScene.GetScene()
```

<a id="sym-361118"></a>

## FCascadeEdPreviewViewportClient::GetBackgroundColor

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 784 · function

```
FLinearColor FCascadeEdPreviewViewportClient::GetBackgroundColor() const
```

Возвращает результат GetPreviewBackgroundColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает GetPreviewBackgroundColor()
```

<a id="sym-361119"></a>

## FCascadeEdPreviewViewportClient::ShouldOrbitCamera

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 789 · function

```
bool FCascadeEdPreviewViewportClient::ShouldOrbitCamera() const
```

AST · строки 789–798

```
791 Если (GetDefault<ULevelEditorViewportSettings>()->bUseUE3OrbitControls)
794   Возвращает true
797 Возвращает FEditorViewportClient::ShouldOrbitCamera()
```

<a id="sym-361120"></a>

## FCascadeEdPreviewViewportClient::GetPreviewScene

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 800 · function

```
FPreviewScene & FCascadeEdPreviewViewportClient::GetPreviewScene()
```

Границы Ctags · строки 800–803

```
802 Возвращает CascadePreviewScene
```

<a id="sym-361121"></a>

## FCascadeEdPreviewViewportClient::GetDrawElement

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 805 · function

```
bool FCascadeEdPreviewViewportClient::GetDrawElement(EDrawElements Element) const
```

AST · строки 805–808

```
807 Возвращает (DrawFlags & Element) != 0
```

<a id="sym-361122"></a>

## FCascadeEdPreviewViewportClient::ToggleDrawElement

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 810 · function

```
void FCascadeEdPreviewViewportClient::ToggleDrawElement(EDrawElements Element)
```

AST · строки 810–813

```
812 Записывает в DrawFlags значение DrawFlags ^ Element
```

<a id="sym-361123"></a>

## FCascadeEdPreviewViewportClient::GetPreviewBackgroundColor

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 815 · function

```
FColor FCascadeEdPreviewViewportClient::GetPreviewBackgroundColor() const
```

AST · строки 815–823

```
817 Если (CascadePtr.IsValid() && CascadePtr.Pin()->GetParticleSystem())
819   Возвращает CascadePtr.Pin()->GetParticleSystem()->BackgroundColor
822 Возвращает BackgroundColor
```

<a id="sym-361124"></a>

## FCascadeEdPreviewViewportClient::GetFloorComponent

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 825 · function

```
UStaticMeshComponent * FCascadeEdPreviewViewportClient::GetFloorComponent()
```

AST · строки 825–828

```
827 Возвращает FloorComponent
```

<a id="sym-361125"></a>

## FCascadeEdPreviewViewportClient::GetDrawHelper

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 830 · function

```
FEditorCommonDrawHelper & FCascadeEdPreviewViewportClient::GetDrawHelper()
```

Границы Ctags · строки 830–833

```
832 Возвращает DrawHelper
```

<a id="sym-361126"></a>

## FCascadeEdPreviewViewportClient::GetWireSphereRadius

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.cpp, строка 835 · function

```
float & FCascadeEdPreviewViewportClient::GetWireSphereRadius()
```

Границы Ctags · строки 835–838

```
837 Возвращает WireSphereRadius
```

<a id="sym-361127"></a>

## FCascadeEdPreviewViewportClient::FCascadeEdPreviewViewportClient

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 36 · prototype

```
FCascadeEdPreviewViewportClient::FCascadeEdPreviewViewportClient(TWeakPtr<FCascade> InCascade,const TSharedRef<SCascadePreviewViewport> & InCascadeViewport)
```

[Разбор связанной реализации](symbols-0362.md#sym-361106)

Комментарий исходника

```
Constructor
```

<a id="sym-361128"></a>

## FCascadeEdPreviewViewportClient::Draw

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 40 · prototype

```
void FCascadeEdPreviewViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0362.md#sym-361110)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-361129"></a>

## FCascadeEdPreviewViewportClient::Draw

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 41 · prototype

```
void FCascadeEdPreviewViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0362.md#sym-361111)

<a id="sym-361130"></a>

## FCascadeEdPreviewViewportClient::InputKey

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 42 · prototype

```
bool FCascadeEdPreviewViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0362.md#sym-361112)

<a id="sym-361131"></a>

## FCascadeEdPreviewViewportClient::InputAxis

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 43 · prototype

```
bool FCascadeEdPreviewViewportClient::InputAxis(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0362.md#sym-361113)

<a id="sym-361132"></a>

## FCascadeEdPreviewViewportClient::GetScene

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 44 · prototype

```
FSceneInterface * FCascadeEdPreviewViewportClient::GetScene() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361117)

<a id="sym-361133"></a>

## FCascadeEdPreviewViewportClient::GetBackgroundColor

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 45 · prototype

```
FLinearColor FCascadeEdPreviewViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361118)

<a id="sym-361134"></a>

## FCascadeEdPreviewViewportClient::ShouldOrbitCamera

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 46 · prototype

```
bool FCascadeEdPreviewViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361119)

<a id="sym-361135"></a>

## FCascadeEdPreviewViewportClient::AddReferencedObjects

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 47 · prototype

```
void FCascadeEdPreviewViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0362.md#sym-361107)

<a id="sym-361136"></a>

## FCascadeEdPreviewViewportClient::CanCycleWidgetMode

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 48 · prototype

```
bool FCascadeEdPreviewViewportClient::CanCycleWidgetMode() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361108)

<a id="sym-361137"></a>

## FCascadeEdPreviewViewportClient::SetPreviewCamera

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 51 · prototype

```
void FCascadeEdPreviewViewportClient::SetPreviewCamera(const FRotator & NewPreviewAngle,float NewPreviewDistance)
```

[Разбор связанной реализации](symbols-0362.md#sym-361114)

Комментарий исходника

```
Sets the position and orientation of the preview camera
```

<a id="sym-361138"></a>

## FCascadeEdPreviewViewportClient::UpdateMemoryInformation

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 54 · prototype

```
void FCascadeEdPreviewViewportClient::UpdateMemoryInformation()
```

[Разбор связанной реализации](symbols-0362.md#sym-361115)

Комментарий исходника

```
Update the memory information of the particle system
```

<a id="sym-361139"></a>

## FCascadeEdPreviewViewportClient::CreateThumbnail

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 57 · prototype

```
void FCascadeEdPreviewViewportClient::CreateThumbnail()
```

[Разбор связанной реализации](symbols-0362.md#sym-361116)

Комментарий исходника

```
Generates a new thumbnail image for the content browser
```

<a id="sym-361140"></a>

## FCascadeEdPreviewViewportClient::GetPreviewScene

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 76 · prototype

```
FPreviewScene & FCascadeEdPreviewViewportClient::GetPreviewScene()
```

[Разбор связанной реализации](symbols-0362.md#sym-361120)

Комментарий исходника

```
Accessors
```

<a id="sym-361141"></a>

## FCascadeEdPreviewViewportClient::GetDrawElement

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 77 · prototype

```
bool FCascadeEdPreviewViewportClient::GetDrawElement(EDrawElements Element) const
```

[Разбор связанной реализации](symbols-0362.md#sym-361121)

<a id="sym-361142"></a>

## FCascadeEdPreviewViewportClient::ToggleDrawElement

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 78 · prototype

```
void FCascadeEdPreviewViewportClient::ToggleDrawElement(EDrawElements Element)
```

[Разбор связанной реализации](symbols-0362.md#sym-361122)

<a id="sym-361143"></a>

## FCascadeEdPreviewViewportClient::GetPreviewBackgroundColor

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 79 · prototype

```
FColor FCascadeEdPreviewViewportClient::GetPreviewBackgroundColor() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361123)

<a id="sym-361144"></a>

## FCascadeEdPreviewViewportClient::GetFloorComponent

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 80 · prototype

```
UStaticMeshComponent * FCascadeEdPreviewViewportClient::GetFloorComponent()
```

[Разбор связанной реализации](symbols-0362.md#sym-361124)

<a id="sym-361145"></a>

## FCascadeEdPreviewViewportClient::GetDrawHelper

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 81 · prototype

```
FEditorCommonDrawHelper & FCascadeEdPreviewViewportClient::GetDrawHelper()
```

[Разбор связанной реализации](symbols-0362.md#sym-361125)

<a id="sym-361146"></a>

## FCascadeEdPreviewViewportClient::GetWireSphereRadius

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 82 · prototype

```
float & FCascadeEdPreviewViewportClient::GetWireSphereRadius()
```

[Разбор связанной реализации](symbols-0362.md#sym-361126)

<a id="sym-361147"></a>

## FCascadeEdPreviewViewportClient::GetCascade

Plugins/FX/Cascade/Source/Cascade/Private/CascadePreviewViewportClient.h, строка 84 · function

```
FCascade * FCascadeEdPreviewViewportClient::GetCascade()
```

AST · строки 84–84

```
84 Возвращает CascadePtr.IsValid() ? CascadePtr.Pin().Get() : nullptr
```

<a id="sym-361148"></a>

## SCascadeEmitterCanvas::Construct

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 20 · function

```
void SCascadeEmitterCanvas::Construct(const FArguments & InArgs)
```

AST · строки 20–69

```
22 Записывает в CascadePtr значение InArgs._Cascade
24 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(ViewportWidget, SViewport) .EnableGammaCorrection(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .ShowEffectWhenDisabled(false) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ViewportVerticalScrollBar, SScrollBar) .Visibility(this, &SCascadeEmitterCanvas::GetViewportVerticalScrollBarVisibility) .OnUserScrolled(this, &SCascadeEmitterCanvas::OnViewportVerticalScrollBarScrolled) ] ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ViewportHorizontalScrollBar, SScrollBar) .Orientation( Orient_Horizontal ) .Visibility(this, &SCascadeEmitterCanvas::GetViewportHorizontalScrollBarVisibility) .OnUserScrolled(this, &SCascadeEmitterCanvas::OnViewportHorizontalScrollBarScrolled) ] ]
62 Записывает в ViewportClient значение MakeShareable(new FCascadeEmitterCanvasClient(CascadePtr.Pin(), SharedThis(this)))
64 Записывает в ViewportClient->bSetListenerPosition значение false
66 Вызывает ViewportClient->VisibilityDelegate.BindSP(this, &SCascadeEmitterCanvas::IsVisible)
68 Записывает в Viewport значение FSceneViewport::Create(ViewportClient, ViewportWidget)
```

<a id="sym-361149"></a>

## SCascadeEmitterCanvas::RefreshViewport

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 71 · function

```
void SCascadeEmitterCanvas::RefreshViewport()
```

AST · строки 71–75

```
73 Вызывает Viewport->Invalidate()
74 Вызывает Viewport->InvalidateDisplay()
```

<a id="sym-361150"></a>

## SCascadeEmitterCanvas::IsVisible

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 77 · function

```
bool SCascadeEmitterCanvas::IsVisible() const
```

AST · строки 77–80

```
79 Возвращает ViewportWidget.IsValid() && (!ParentTab.IsValid() || ParentTab.Pin()->IsForeground())
```

<a id="sym-361151"></a>

## SCascadeEmitterCanvas::GetViewport

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 82 · function

```
TSharedPtr<FSceneViewport> SCascadeEmitterCanvas::GetViewport() const
```

AST · строки 82–85

```
84 Возвращает Viewport
```

<a id="sym-361152"></a>

## SCascadeEmitterCanvas::GetViewportClient

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 87 · function

```
TSharedPtr<FCascadeEmitterCanvasClient> SCascadeEmitterCanvas::GetViewportClient() const
```

AST · строки 87–90

```
89 Возвращает ViewportClient
```

<a id="sym-361153"></a>

## SCascadeEmitterCanvas::GetViewportWidget

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 92 · function

```
TSharedPtr<SViewport> SCascadeEmitterCanvas::GetViewportWidget() const
```

AST · строки 92–95

```
94 Возвращает ViewportWidget
```

<a id="sym-361154"></a>

## SCascadeEmitterCanvas::GetVerticalScrollBar

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 97 · function

```
TSharedPtr<SScrollBar> SCascadeEmitterCanvas::GetVerticalScrollBar() const
```

AST · строки 97–100

```
99 Возвращает ViewportVerticalScrollBar
```

<a id="sym-361155"></a>

## SCascadeEmitterCanvas::GetHorizontalScrollBar

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 102 · function

```
TSharedPtr<SScrollBar> SCascadeEmitterCanvas::GetHorizontalScrollBar() const
```

AST · строки 102–105

```
104 Возвращает ViewportHorizontalScrollBar
```

<a id="sym-361156"></a>

## SCascadeEmitterCanvas::GetViewportVerticalScrollBarVisibility

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 107 · function

```
EVisibility SCascadeEmitterCanvas::GetViewportVerticalScrollBarVisibility() const
```

AST · строки 107–110

```
109 Возвращает (ViewportClient->GetViewportVerticalScrollBarRatio() < 1.0f)? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-361157"></a>

## SCascadeEmitterCanvas::GetViewportHorizontalScrollBarVisibility

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 112 · function

```
EVisibility SCascadeEmitterCanvas::GetViewportHorizontalScrollBarVisibility() const
```

AST · строки 112–115

```
114 Возвращает (ViewportClient->GetViewportHorizontalScrollBarRatio() < 1.0f)? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-361158"></a>

## SCascadeEmitterCanvas::OnViewportVerticalScrollBarScrolled

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 117 · function

```
void SCascadeEmitterCanvas::OnViewportVerticalScrollBarScrolled(float InScrollOffsetFraction)
```

AST · строки 117–124

```
119 Объявляет — float Ratio = ViewportClient->GetViewportVerticalScrollBarRatio();
120 Объявляет — float MaxOffset = (Ratio < 1.0f)? 1.0f - Ratio: 0.0f;
121 Записывает в InScrollOffsetFraction значение FMath::Clamp(InScrollOffsetFraction, 0.0f, MaxOffset)
122 Вызывает ViewportVerticalScrollBar->SetState(InScrollOffsetFraction, Ratio)
123 Вызывает RefreshViewport()
```

<a id="sym-361159"></a>

## SCascadeEmitterCanvas::OnViewportHorizontalScrollBarScrolled

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.cpp, строка 126 · function

```
void SCascadeEmitterCanvas::OnViewportHorizontalScrollBarScrolled(float InScrollOffsetFraction)
```

AST · строки 126–133

```
128 Объявляет — float Ratio = ViewportClient->GetViewportHorizontalScrollBarRatio();
129 Объявляет — float MaxOffset = (Ratio < 1.0f)? 1.0f - Ratio: 0.0f;
130 Записывает в InScrollOffsetFraction значение FMath::Clamp(InScrollOffsetFraction, 0.0f, MaxOffset)
131 Вызывает ViewportHorizontalScrollBar->SetState(InScrollOffsetFraction, Ratio)
132 Вызывает RefreshViewport()
```

<a id="sym-361160"></a>

## SCascadeEmitterCanvas::SLATE_BEGIN_ARGS

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 24 · function

```
SCascadeEmitterCanvas::SLATE_BEGIN_ARGS(SCascadeEmitterCanvas)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-361161"></a>

## SCascadeEmitterCanvas::SLATE_ARGUMENT

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 27 · prototype

```
SCascadeEmitterCanvas::SLATE_ARGUMENT(TWeakPtr<FCascade>,Cascade)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-361162"></a>

## SCascadeEmitterCanvas::RefreshViewport

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 34 · prototype

```
void SCascadeEmitterCanvas::RefreshViewport()
```

[Разбор связанной реализации](symbols-0362.md#sym-361149)

Комментарий исходника

```
Refreshes the viewport
```

<a id="sym-361163"></a>

## SCascadeEmitterCanvas::IsVisible

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 37 · prototype

```
bool SCascadeEmitterCanvas::IsVisible() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361150)

Комментарий исходника

```
Returns true if the viewport is visible
```

<a id="sym-361164"></a>

## SCascadeEmitterCanvas::GetViewport

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 40 · prototype

```
TSharedPtr<FSceneViewport> SCascadeEmitterCanvas::GetViewport() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361151)

Комментарий исходника

```
Accessors
```

<a id="sym-361165"></a>

## SCascadeEmitterCanvas::GetViewportClient

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 41 · prototype

```
TSharedPtr<FCascadeEmitterCanvasClient> SCascadeEmitterCanvas::GetViewportClient() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361152)

<a id="sym-361166"></a>

## SCascadeEmitterCanvas::GetViewportWidget

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 42 · prototype

```
TSharedPtr<SViewport> SCascadeEmitterCanvas::GetViewportWidget() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361153)

<a id="sym-361167"></a>

## SCascadeEmitterCanvas::GetVerticalScrollBar

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 43 · prototype

```
TSharedPtr<SScrollBar> SCascadeEmitterCanvas::GetVerticalScrollBar() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361154)

<a id="sym-361168"></a>

## SCascadeEmitterCanvas::GetHorizontalScrollBar

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 44 · prototype

```
TSharedPtr<SScrollBar> SCascadeEmitterCanvas::GetHorizontalScrollBar() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361155)

<a id="sym-361169"></a>

## SCascadeEmitterCanvas::GetViewportVerticalScrollBarVisibility

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 52 · prototype

```
EVisibility SCascadeEmitterCanvas::GetViewportVerticalScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361156)

Комментарий исходника

```
Returns the visibility of the viewport scrollbars
```

<a id="sym-361170"></a>

## SCascadeEmitterCanvas::GetViewportHorizontalScrollBarVisibility

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 53 · prototype

```
EVisibility SCascadeEmitterCanvas::GetViewportHorizontalScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361157)

<a id="sym-361171"></a>

## SCascadeEmitterCanvas::OnViewportVerticalScrollBarScrolled

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 56 · prototype

```
void SCascadeEmitterCanvas::OnViewportVerticalScrollBarScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-0362.md#sym-361158)

Комментарий исходника

```
Called when the viewport scrollbars are scrolled
```

<a id="sym-361172"></a>

## SCascadeEmitterCanvas::OnViewportHorizontalScrollBarScrolled

Plugins/FX/Cascade/Source/Cascade/Private/SCascadeEmitterCanvas.h, строка 57 · prototype

```
void SCascadeEmitterCanvas::OnViewportHorizontalScrollBarScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-0362.md#sym-361159)

<a id="sym-361173"></a>

## SCascadePreviewViewportToolBar::Construct

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.cpp, строка 31 · function

```
void SCascadePreviewViewportToolBar::Construct(const FArguments & InArgs)
```

AST · строки 31–68

```
33 Записывает в CascadePtr значение InArgs._CascadePtr
35 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 2.0f) [ SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Label(NSLOCTEXT("Cascade", "ViewMenuTitle_Default", "View")) .OnGetMenuContent(this, &SCascadePreviewViewportToolBar::GenerateViewMenu) .AddMetaData<FTagMetaData>(TEXT("CascadeViewButton.View")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 2.0f) [ SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Label(NSLOCTEXT("Cascade", "TimeMenuTitle_Default", "Time")) .OnGetMenuContent(this, &SCascadePreviewViewportToolBar::GenerateTimeMenu) .AddMetaData<FTagMetaData>(TEXT("CascadeViewButton.Time")) ] ] ]
67 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-361174"></a>

## SCascadePreviewViewportToolBar::GenerateViewMenu

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.cpp, строка 70 · function

```
TSharedRef<SWidget> SCascadePreviewViewportToolBar::GenerateViewMenu() const
```

AST · строки 70–171

```
72 Объявляет — const FCascadeCommands& Actions = FCascadeCommands::Get();
74 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
75 Объявляет — FMenuBuilder ViewMenuBuilder(bInShouldCloseWindowAfterMenuSelection, CascadePtr.Pin()->GetToolkitCommands());
77 Операция — struct Local { static void BuildViewOptionsMenu(FMenuBuilder& Menu) { Menu.BeginSection("CascadeViewOverlays", NSLOCTEXT("Cascade", "ViewOptionsHeader", "View Overlays")); { Menu.AddMenuEntry(FCascadeCommands::Get().View_ParticleCounts); Menu.AddMenuEntry(FCascadeCommands::Get().View_ParticleEventCounts); Menu.AddMenuEntry(FCascadeCommands::Get().View_ParticleTimes); Menu.AddMenuEntry(FCascadeCommands::Get().View_ParticleMemory); Menu.AddMenuEntry(FCascadeCommands::Get().View_SystemCompleted); Menu.AddMenuEntry(FCascadeCommands::Get().View_EmitterTickTimes); } Menu.EndSection(); } static void BuildViewModesMenu(FMenuBuilder& Menu) { Menu.BeginSection("CascadeViewMode", NSLOCTEXT("Cascade", "ViewModeHeader", "View Mode")); { Menu.AddMenuEntry(FCascadeCommands::Get().ViewMode_Wireframe); Menu.AddMenuEntry(FCascadeCommands::Get().ViewMode_Unlit); Menu.AddMenuEntry(FCascadeCommands::Get().ViewMode_Lit); Menu.AddMenuEntry(FCascadeCommands::Get().ViewMode_ShaderComplexity); } Menu.EndSection(); } static void BuildDetailModesMenu(FMenuBuilder& Menu) { Menu.BeginSection("CascadeDetailMode", NSLOCTEXT("Cascade", "DetailModeHeader", "Detail Mode")); { Menu.AddMenuEntry(FCascadeCommands::Get().DetailMode_Low); Menu.AddMenuEntry(FCascadeCommands::Get().DetailMode_Medium); Menu.AddMenuEntry(FCascadeCommands::Get().DetailMode_High); Menu.AddMenuEntry(FCascadeCommands::Get().DetailMode_Epic); } Menu.EndSection(); } static void BuildSignificanceMenu(FMenuBuilder& Menu) { Menu.BeginSection("CascadeSignificance", NSLOCTEXT("Cascade", "SignificanceHeader", "Required Significance")); { Menu.AddMenuEntry(FCascadeCommands::Get().Significance_Critical); Menu.AddMenuEntry(FCascadeCommands::Get().Significance_High); Menu.AddMenuEntry(FCascadeCommands::Get().Significance_Medium); Menu.AddMenuEntry(FCascadeCommands::Get().Significance_Low); } Menu.EndSection(); } }
130 Вызывает ViewMenuBuilder.AddSubMenu(NSLOCTEXT("Cascade", "ViewOptionsSubMenu", "View Overlays"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&Local::BuildViewOptionsMenu))
134 Вызывает ViewMenuBuilder.AddSubMenu(NSLOCTEXT("Cascade", "ViewModesSubMenu", "View Modes"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&Local::BuildViewModesMenu))
138 Вызывает ViewMenuBuilder.AddSubMenu(NSLOCTEXT("Cascade", "DetailModesSubMenu", "Detail Modes"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&Local::BuildDetailModesMenu))
142 Вызывает ViewMenuBuilder.AddSubMenu(NSLOCTEXT("Cascade", "SignificanceSubMenu", "Significance"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&Local::BuildSignificanceMenu))
146 Вызывает ViewMenuBuilder.BeginSection("CascadeMiscPreview")
149 Если (!CascadePtr.Pin()->GetPreviewViewport()->GetViewportClient()->bUsingOrbitCamera )
151   Вызывает ViewMenuBuilder.AddMenuEntry(Actions.ToggleOrbitMode)
154 Вызывает ViewMenuBuilder.AddMenuEntry(Actions.ToggleLocalVectorFields)
155 Вызывает ViewMenuBuilder.AddMenuEntry(Actions.ToggleGrid)
156 Вызывает ViewMenuBuilder.AddMenuEntry(Actions.ToggleWireframeSphere)
157 Вызывает ViewMenuBuilder.AddMenuEntry(Actions.TogglePostProcess)
158 Вызывает ViewMenuBuilder.AddMenuEntry(Actions.ToggleMotion)
159 Вызывает ViewMenuBuilder.AddMenuEntry(Actions.SetMotionRadius)
161 Вызывает ViewMenuBuilder.EndSection()
163 Вызывает ViewMenuBuilder.BeginSection("CascadeMiscPreview2")
165 Вызывает ViewMenuBuilder.AddMenuEntry(Actions.ToggleGeometry)
166 Вызывает ViewMenuBuilder.AddMenuEntry(Actions.ToggleGeometry_Properties)
168 Вызывает ViewMenuBuilder.EndSection()
170 Возвращает ViewMenuBuilder.MakeWidget()
```

<a id="sym-361175"></a>

## SCascadePreviewViewportToolBar::GenerateViewMenu::Local::BuildViewOptionsMenu

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.cpp, строка 79 · function

```
void SCascadePreviewViewportToolBar::GenerateViewMenu::Local::BuildViewOptionsMenu(FMenuBuilder & Menu)
```

AST · строки 79–91

```
81 Вызывает Menu.BeginSection("CascadeViewOverlays", NSLOCTEXT("Cascade", "ViewOptionsHeader", "View Overlays"))
83 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().View_ParticleCounts)
84 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().View_ParticleEventCounts)
85 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().View_ParticleTimes)
86 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().View_ParticleMemory)
87 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().View_SystemCompleted)
88 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().View_EmitterTickTimes)
90 Вызывает Menu.EndSection()
```

<a id="sym-361176"></a>

## SCascadePreviewViewportToolBar::GenerateViewMenu::Local::BuildViewModesMenu

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.cpp, строка 93 · function

```
void SCascadePreviewViewportToolBar::GenerateViewMenu::Local::BuildViewModesMenu(FMenuBuilder & Menu)
```

AST · строки 93–103

```
95 Вызывает Menu.BeginSection("CascadeViewMode", NSLOCTEXT("Cascade", "ViewModeHeader", "View Mode"))
97 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().ViewMode_Wireframe)
98 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().ViewMode_Unlit)
99 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().ViewMode_Lit)
100 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().ViewMode_ShaderComplexity)
102 Вызывает Menu.EndSection()
```

<a id="sym-361177"></a>

## SCascadePreviewViewportToolBar::GenerateViewMenu::Local::BuildDetailModesMenu

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.cpp, строка 105 · function

```
void SCascadePreviewViewportToolBar::GenerateViewMenu::Local::BuildDetailModesMenu(FMenuBuilder & Menu)
```

AST · строки 105–115

```
107 Вызывает Menu.BeginSection("CascadeDetailMode", NSLOCTEXT("Cascade", "DetailModeHeader", "Detail Mode"))
109 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().DetailMode_Low)
110 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().DetailMode_Medium)
111 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().DetailMode_High)
112 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().DetailMode_Epic)
114 Вызывает Menu.EndSection()
```

<a id="sym-361178"></a>

## SCascadePreviewViewportToolBar::GenerateViewMenu::Local::BuildSignificanceMenu

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.cpp, строка 117 · function

```
void SCascadePreviewViewportToolBar::GenerateViewMenu::Local::BuildSignificanceMenu(FMenuBuilder & Menu)
```

AST · строки 117–127

```
119 Вызывает Menu.BeginSection("CascadeSignificance", NSLOCTEXT("Cascade", "SignificanceHeader", "Required Significance"))
121 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().Significance_Critical)
122 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().Significance_High)
123 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().Significance_Medium)
124 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().Significance_Low)
126 Вызывает Menu.EndSection()
```

<a id="sym-361179"></a>

## SCascadePreviewViewportToolBar::GenerateTimeMenu

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.cpp, строка 173 · function

```
TSharedRef<SWidget> SCascadePreviewViewportToolBar::GenerateTimeMenu() const
```

AST · строки 173–214

```
175 Объявляет — const FCascadeCommands& Actions = FCascadeCommands::Get();
177 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
178 Объявляет — FMenuBuilder TimeMenuBuilder(bInShouldCloseWindowAfterMenuSelection, CascadePtr.Pin()->GetToolkitCommands());
180 Операция — struct Local { static void BuildAnimSpeedOptionsMenu(FMenuBuilder& Menu) { Menu.BeginSection("CascadeAnimSpeed", NSLOCTEXT("Cascade", "AnimSpeedHeader", "AnimSpeed")); { Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_100); Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_50); Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_25); Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_10); Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_1); } Menu.EndSection(); } }
196 Вызывает TimeMenuBuilder.BeginSection("CascadeTimeMenu")
198 Вызывает TimeMenuBuilder.AddMenuEntry(FCascadeCommands::Get().CascadePlay)
200 Вызывает TimeMenuBuilder.EndSection()
202 Вызывает TimeMenuBuilder.BeginSection("CascadeTimeMenu2")
204 Вызывает TimeMenuBuilder.AddMenuEntry(FCascadeCommands::Get().ToggleRealtime)
205 Вызывает TimeMenuBuilder.AddMenuEntry(FCascadeCommands::Get().ToggleLoopSystem)
207 Вызывает TimeMenuBuilder.EndSection()
209 Вызывает TimeMenuBuilder.AddSubMenu(NSLOCTEXT("Cascade", "AnimSpeedSubMenu", "AnimSpeed"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&Local::BuildAnimSpeedOptionsMenu))
213 Возвращает TimeMenuBuilder.MakeWidget()
```

<a id="sym-361180"></a>

## SCascadePreviewViewportToolBar::GenerateTimeMenu::Local::BuildAnimSpeedOptionsMenu

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.cpp, строка 182 · function

```
void SCascadePreviewViewportToolBar::GenerateTimeMenu::Local::BuildAnimSpeedOptionsMenu(FMenuBuilder & Menu)
```

AST · строки 182–193

```
184 Вызывает Menu.BeginSection("CascadeAnimSpeed", NSLOCTEXT("Cascade", "AnimSpeedHeader", "AnimSpeed"))
186 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_100)
187 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_50)
188 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_25)
189 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_10)
190 Вызывает Menu.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_1)
192 Вызывает Menu.EndSection()
```

<a id="sym-361181"></a>

## SCascadePreviewViewportToolBar::SLATE_BEGIN_ARGS

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.h, строка 20 · function

```
SCascadePreviewViewportToolBar::SLATE_BEGIN_ARGS(SCascadePreviewViewportToolBar)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-361182"></a>

## SCascadePreviewViewportToolBar::SLATE_ARGUMENT

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.h, строка 21 · prototype

```
SCascadePreviewViewportToolBar::SLATE_ARGUMENT(TWeakPtr<FCascade>,CascadePtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-361183"></a>

## SCascadePreviewViewportToolBar::GenerateViewMenu

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.h, строка 28 · prototype

```
TSharedRef<SWidget> SCascadePreviewViewportToolBar::GenerateViewMenu() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361174)

Комментарий исходника

```
Generates the toolbar view menu content
```

<a id="sym-361184"></a>

## SCascadePreviewViewportToolBar::GenerateTimeMenu

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewToolbar.h, строка 31 · prototype

```
TSharedRef<SWidget> SCascadePreviewViewportToolBar::GenerateTimeMenu() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361179)

Комментарий исходника

```
Generates the toolbar time menu content
```

<a id="sym-361185"></a>

## SCascadePreviewViewport::Tick

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 33 · function

```
void SCascadePreviewViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 33–38

```
35 Вызывает SEditorViewport::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
37 Записывает в JustTicked значение true
```

<a id="sym-361186"></a>

## SCascadePreviewViewport::~SCascadePreviewViewport

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 41 · function

```
SCascadePreviewViewport::~SCascadePreviewViewport()
```

AST · строки 41–45

```
43 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
44 Вызывает Editor->OnPreviewShaderPlatformChanged().Remove(PreviewFeatureLevelChangedHandle)
```

<a id="sym-361187"></a>

## SCascadePreviewViewport::Construct

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 47 · function

```
void SCascadePreviewViewport::Construct(const FArguments & InArgs)
```

AST · строки 47–76

```
49 Записывает в CascadePtr значение InArgs._Cascade
51 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() )
54 Если (ViewportClient.IsValid())
56   Объявляет — UWorld* World = ViewportClient->GetPreviewScene().GetWorld();
57   Если (World != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
59     Вызывает World->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
64 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
65 Записывает в PreviewFeatureLevelChangedHandle значение Editor->OnPreviewShaderPlatformChanged().AddLambda([this](EShaderPlatform NewShaderPlatform) { if(ViewportClient.IsValid()) { UWorld* World = ViewportClient->GetPreviewScene().GetWorld(); if (World != nullptr) { World->ShaderPlatformChanged(NewShaderPlatform); } } })
```

<a id="sym-361188"></a>

## SCascadePreviewViewport::Construct::__anon297292bd0102

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 66 · function

```
SCascadePreviewViewport::Construct::__anon297292bd0102(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 66–75

```
65 Захват лямбды — [this]
67 Если (ViewportClient.IsValid())
69   Объявляет — UWorld* World = ViewportClient->GetPreviewScene().GetWorld();
70   Если (World != nullptr)
72     Вызывает World->ShaderPlatformChanged(NewShaderPlatform)
```

<a id="sym-361189"></a>

## SCascadePreviewViewport::RefreshViewport

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 78 · function

```
void SCascadePreviewViewport::RefreshViewport()
```

Передаёт управление SceneViewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает SceneViewport->Invalidate()
```

<a id="sym-361190"></a>

## SCascadePreviewViewport::IsVisible

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 83 · function

```
bool SCascadePreviewViewport::IsVisible() const
```

AST · строки 83–86

```
85 Возвращает ViewportWidget.IsValid() && (!ParentTab.IsValid() || ParentTab.Pin()->IsForeground()) && SEditorViewport::IsVisible()
```

<a id="sym-361191"></a>

## SCascadePreviewViewport::GetViewport

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 88 · function

```
TSharedPtr<FSceneViewport> SCascadePreviewViewport::GetViewport() const
```

AST · строки 88–91

```
90 Возвращает SceneViewport
```

<a id="sym-361192"></a>

## SCascadePreviewViewport::GetViewportClient

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 93 · function

```
TSharedPtr<FCascadeEdPreviewViewportClient> SCascadePreviewViewport::GetViewportClient() const
```

AST · строки 93–96

```
95 Возвращает ViewportClient
```

<a id="sym-361193"></a>

## SCascadePreviewViewport::GetViewportWidget

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 98 · function

```
TSharedPtr<SViewport> SCascadePreviewViewport::GetViewportWidget() const
```

AST · строки 98–101

```
100 Возвращает ViewportWidget
```

<a id="sym-361194"></a>

## SCascadePreviewViewport::MakeEditorViewportClient

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 103 · function

```
TSharedRef<FEditorViewportClient> SCascadePreviewViewport::MakeEditorViewportClient()
```

AST · строки 103–113

```
105 Записывает в ViewportClient значение MakeShareable(new FCascadeEdPreviewViewportClient(CascadePtr, SharedThis(this)))
107 Записывает в ViewportClient->bSetListenerPosition значение false
109 Вызывает ViewportClient->SetRealtime(true)
110 Вызывает ViewportClient->VisibilityDelegate.BindSP(this, &SCascadePreviewViewport::IsVisible)
112 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-361195"></a>

## SCascadePreviewViewport::PopulateViewportOverlays

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 115 · function

```
void SCascadePreviewViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 115–135

```
117 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
119 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) [ SNew(SCascadePreviewViewportToolBar) .CascadePtr(CascadePtr) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) ]
128 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) .Padding(5.0f) [ BuildShaderPlatformWidget() ]
```

<a id="sym-361196"></a>

## SCascadePreviewViewport::OnFocusViewportToSelection

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.cpp, строка 137 · function

```
void SCascadePreviewViewport::OnFocusViewportToSelection()
```

AST · строки 137–145

```
139 Объявляет — UParticleSystemComponent* Component = CascadePtr.Pin()->GetParticleSystemComponent();
141 Если ( Component )
143   Вызывает ViewportClient->FocusViewportOnBox( Component->Bounds.GetBox() )
```

<a id="sym-361197"></a>

## SCascadePreviewViewport::SLATE_BEGIN_ARGS

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 27 · function

```
SCascadePreviewViewport::SLATE_BEGIN_ARGS(SCascadePreviewViewport)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-361198"></a>

## SCascadePreviewViewport::SLATE_ARGUMENT

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 30 · prototype

```
SCascadePreviewViewport::SLATE_ARGUMENT(TWeakPtr<FCascade>,Cascade)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-361199"></a>

## SCascadePreviewViewport::Construct

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 37 · prototype

```
void SCascadePreviewViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0362.md#sym-361187)

Комментарий исходника

```
SCompoundWidget interface
```

<a id="sym-361200"></a>

## SCascadePreviewViewport::RefreshViewport

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 40 · prototype

```
void SCascadePreviewViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-0362.md#sym-361189)

Комментарий исходника

```
Refreshes the viewport
```

<a id="sym-361201"></a>

## SCascadePreviewViewport::IsVisible

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 43 · prototype

```
bool SCascadePreviewViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361190)

Комментарий исходника

```
Returns true if the viewport is visible
```

<a id="sym-361202"></a>

## SCascadePreviewViewport::GetViewport

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 46 · prototype

```
TSharedPtr<FSceneViewport> SCascadePreviewViewport::GetViewport() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361191)

Комментарий исходника

```
Accessors
```

<a id="sym-361203"></a>

## SCascadePreviewViewport::GetViewportClient

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 47 · prototype

```
TSharedPtr<FCascadeEdPreviewViewportClient> SCascadePreviewViewport::GetViewportClient() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361192)

<a id="sym-361204"></a>

## SCascadePreviewViewport::GetViewportWidget

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 48 · prototype

```
TSharedPtr<SViewport> SCascadePreviewViewport::GetViewportWidget() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361193)

<a id="sym-361205"></a>

## SCascadePreviewViewport::Tick

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 50 · prototype

```
void SCascadePreviewViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0362.md#sym-361185)

<a id="sym-361206"></a>

## SCascadePreviewViewport::HasJustTicked

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 52 · function

```
bool SCascadePreviewViewport::HasJustTicked()
```

AST · строки 52–52

```
52 Возвращает JustTicked
```

<a id="sym-361207"></a>

## SCascadePreviewViewport::ClearTickFlag

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 53 · function

```
void SCascadePreviewViewport::ClearTickFlag()
```

Выполняет присваивание JustTicked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в JustTicked значение false
```

<a id="sym-361208"></a>

## SCascadePreviewViewport::MakeEditorViewportClient

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 55 · prototype

```
TSharedRef<FEditorViewportClient> SCascadePreviewViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0362.md#sym-361194)

<a id="sym-361209"></a>

## SCascadePreviewViewport::PopulateViewportOverlays

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 56 · prototype

```
void SCascadePreviewViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0362.md#sym-361195)

<a id="sym-361210"></a>

## SCascadePreviewViewport::OnFocusViewportToSelection

Plugins/FX/Cascade/Source/Cascade/Private/SCascadePreviewViewport.h, строка 57 · prototype

```
void SCascadePreviewViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0362.md#sym-361196)

<a id="sym-361211"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogParticleEditorPromotionTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-361212"></a>

## ParticleEditorPromotionTestUtils::TestSettings

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 39 · function

```
FParticleEditorPromotionSettings ParticleEditorPromotionTestUtils::TestSettings()
```

AST · строки 39–45

```
41 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
42 Вызывает check(AutomationTestSettings)
44 Возвращает AutomationTestSettings->ParticleEditorPromotionTest
```

<a id="sym-361213"></a>

## ParticleEditorPromotionTestUtils::CreateAsset

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 54 · function

```
UObject * ParticleEditorPromotionTestUtils::CreateAsset(UFactory * CreateFactory,UClass * AssetClass,const FString & AssetName)
```

AST · строки 54–78

```
56 Объявляет — FString PackageName = FString::Printf(TEXT("%s/%s"), *FEditorPromotionTestUtilities::GetGamePath(), *AssetName);
57 Объявляет — UPackage* AssetPackage = CreatePackage( *PackageName);
58 Объявляет — EObjectFlags Flags = RF_Public | RF_Standalone;
60 Объявляет — UObject* CreatedAsset = CreateFactory->FactoryCreateNew(AssetClass, AssetPackage, FName(*AssetName), Flags, NULL, GWarn);
62 Если (CreatedAsset)
65   Вызывает FAssetRegistryModule::AssetCreated(CreatedAsset)
68   Вызывает AssetPackage->MarkPackageDirty()
70   Вызывает UE_LOGF(LogParticleEditorPromotionTests, Display, "Created asset %ls (%ls)", *AssetName, *AssetClass->GetName())
72 Иначе
74   Вызывает UE_LOGF(LogParticleEditorPromotionTests, Error, "Unable to create asset of type %ls", *AssetClass->GetName())
77 Возвращает CreatedAsset
```

<a id="sym-361214"></a>

## ParticleEditorPromotionTestUtils::SendSaveCascadeCommand

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 84 · function

```
void ParticleEditorPromotionTestUtils::SendSaveCascadeCommand()
```

AST · строки 84–93

```
86 Объявляет — const FString Context = TEXT("AssetEditor");
87 Объявляет — const FString Command = TEXT("SaveAsset");
89 Объявляет — FInputChord CurrentSaveChord = FEditorPromotionTestUtilities::GetOrSetUICommand(Context, Command);
91 Объявляет — const FName FocusWidgetType(TEXT("SCascadeEmitterCanvas"));
92 Вызывает FEditorPromotionTestUtilities::SendCommandToCurrentEditor(CurrentSaveChord, FocusWidgetType)
```

<a id="sym-361215"></a>

## ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::FParticleEditorPromotionTest

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 123 · function

```
ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::FParticleEditorPromotionTest(FAutomationTestExecutionInfo * InExecutionInfo)
```

AST · строки 123–133

```
123 Инициализирует — : CurrentStage(0)
126 Вызывает FMemory::Memzero(this, sizeof(FParticleEditorPromotionTest))
128 Записывает в TestExecutionInfo значение InExecutionInfo
131 Вызывает TestStages.Add(&ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::ContentBrowser_CreateAParticleSystem_Part1)
132 Вызывает TestStages.Add(&ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::ContentBrowser_CreateAParticleSystem_Part2)
```

<a id="sym-361216"></a>

## ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::Update

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 137 · function

```
bool ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::Update()
```

AST с фрагментами · строки 137–145

```
139 Объявляет — bool bStageComplete = (this->*TestStages[CurrentStage])();
140 Если (bStageComplete)
142   Операция — CurrentStage++
144 Возвращает CurrentStage >= TestStages.Num()
```

<a id="sym-361217"></a>

## ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::ContentBrowser_CreateAParticleSystem_Part1

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 153 · function

```
bool ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::ContentBrowser_CreateAParticleSystem_Part1()
```

AST с фрагментами · строки 153–173

```
158 Объявляет — UParticleSystemFactoryNew* PSFactory = NewObject<UParticleSystemFactoryNew>();
159 Объявляет — const FString& PSName(TEXT("PROMO_ParticleSystem"));
160 Записывает в CreatedPS значение Cast<UParticleSystem>(ParticleEditorPromotionTestUtils::CreateAsset(PSFactory, UParticleSystem::StaticClass(), PSName))
161 Если (CreatedPS)
164   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CreatedPS)
165   Вызывает UE_LOGF(LogParticleEditorPromotionTests, Display, "Opened the cascade editor")
167 Иначе
169   Вызывает UE_LOGF(LogParticleEditorPromotionTests, Error, "Failed to create a new ParticleSystem")
172 Возвращает true
```

<a id="sym-361218"></a>

## ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::ContentBrowser_CreateAParticleSystem_Part2

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 179 · function

```
bool ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest::ContentBrowser_CreateAParticleSystem_Part2()
```

AST · строки 179–220

```
182 Если (CreatedPS)
184   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(CreatedPS, true);
186   Объявляет — bool bModifiedSize = false;
187   Объявляет — UParticleLODLevel* DefaultLOD = CreatedPS->Emitters[0]->LODLevels[0];
188   Цикл — for (int32 i = 0; i < DefaultLOD->Modules.Num(); ++i)
190     Объявляет — UParticleModuleSize* SizeModule = Cast<UParticleModuleSize>(DefaultLOD->Modules[i]);
191     Если (SizeModule)
193       Объявляет — UDistributionVectorUniform* Distribution = Cast<UDistributionVectorUniform>(SizeModule->StartSize.Distribution);
194       Вызывает FEditorPromotionTestUtilities::SetPropertyByName(Distribution, TEXT("Max"), TEXT("(X=100,Y=100,Z=100)"))
195       Вызывает FEditorPromotionTestUtilities::SetPropertyByName(Distribution, TEXT("Min"), TEXT("(X=100,Y=100,Z=100)"))
196       Записывает в bModifiedSize значение true
200   Если (bModifiedSize)
202     Вызывает UE_LOGF(LogParticleEditorPromotionTests, Display, "Modified ParticleSystem StartSize (Min and Max)")
204     Вызывает ParticleEditorPromotionTestUtils::SendSaveCascadeCommand()
207     Вызывает UE_LOGF(LogParticleEditorPromotionTests, Display, "Saved the particle system")
209   Иначе
211     Вызывает UE_LOGF(LogParticleEditorPromotionTests, Error, "Failed to modify ParticleSystem StartSize")
215   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllAssetEditors()
216   Вызывает UE_LOGF(LogParticleEditorPromotionTests, Display, "Closed the cascade editor")
219 Возвращает true
```

<a id="sym-361219"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 228 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FRunParticleEditorPromotionTestCommand,TSharedPtr<ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest>,ParticleEditorPromotionTest)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Latent command to run the main build promotion test
```

<a id="sym-361220"></a>

## FRunParticleEditorPromotionTestCommand::Update

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 229 · function

```
bool FRunParticleEditorPromotionTestCommand::Update()
```

Возвращает результат ParticleEditorPromotionTest->Update без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает ParticleEditorPromotionTest->Update()
```

<a id="sym-361221"></a>

## FParticleEditorPromotionTest::RunTest

Plugins/FX/Cascade/Source/Cascade/Private/Tests/ParticleSystemTests.cpp, строка 240 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParticleEditorPromotionTest,"System.Promotion.Editor.Particle Editor",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FParticleEditorPromotionTest::RunTest(const FString & Parameters)
```

AST · строки 240–245

```
242 Объявляет — TSharedPtr<ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest> ParticleEditorPromotionTest = MakeShareable(new ParticleEditorPromotionTestHelper::FParticleEditorPromotionTest(&ExecutionInfo));
243 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FRunParticleEditorPromotionTestCommand(ParticleEditorPromotionTest))
244 Возвращает true
```

<a id="sym-361222"></a>

## ICascadeModule::CreateCascade

Plugins/FX/Cascade/Source/Cascade/Public/CascadeModule.h, строка 29 · prototype

```
TSharedRef<ICascade> ICascadeModule::CreateCascade(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UParticleSystem * ParticleSystem)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-361223"></a>

## ICascadeModule::CascadeClosed

Plugins/FX/Cascade/Source/Cascade/Public/CascadeModule.h, строка 32 · prototype

```
void ICascadeModule::CascadeClosed(FCascade * CascadeInstance)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-361224"></a>

## ICascadeModule::RefreshCascade

Plugins/FX/Cascade/Source/Cascade/Public/CascadeModule.h, строка 35 · prototype

```
void ICascadeModule::RefreshCascade(UParticleSystem * ParticleSystem)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-361225"></a>

## ICascadeModule::ConvertModulesToSeeded

Plugins/FX/Cascade/Source/Cascade/Public/CascadeModule.h, строка 38 · prototype

```
void ICascadeModule::ConvertModulesToSeeded(UParticleSystem * ParticleSystem)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-361226"></a>

## IMPLEMENT_MODULE

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/CascadeToNiagaraConverterModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(ICascadeToNiagaraConverterModule,CascadeToNiagaraConverter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-361227"></a>

## DEFINE_LOG_CATEGORY

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/CascadeToNiagaraConverterModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogFXConverter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-361228"></a>

## ICascadeToNiagaraConverterModule::StartupModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/CascadeToNiagaraConverterModule.cpp, строка 21 · function

```
void ICascadeToNiagaraConverterModule::StartupModule()
```

AST · строки 21–29

```
23 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
24 Вызывает ContentBrowserModule.GetAllAssetViewContextMenuExtenders().Add(FContentBrowserMenuExtender_SelectedAssets::CreateStatic(&ICascadeToNiagaraConverterModule::OnExtendContentBrowserAssetSelectionMenu))
25 Объявляет — FNiagaraMessageManager* MessageManager = FNiagaraMessageManager::Get();
26 Вызывает MessageManager->RegisterMessageTopic(FNiagaraConverterMessageTopics::VerboseConversionEventTopicName)
27 Вызывает MessageManager->RegisterMessageTopic(FNiagaraConverterMessageTopics::ConversionEventTopicName)
28 Вызывает MessageManager->RegisterAdditionalMessageLogTopic(FNiagaraConverterMessageTopics::ConversionEventTopicName)
```

<a id="sym-361229"></a>

## ICascadeToNiagaraConverterModule::ShutdownModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/CascadeToNiagaraConverterModule.cpp, строка 31 · function

```
void ICascadeToNiagaraConverterModule::ShutdownModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-361230"></a>

## ICascadeToNiagaraConverterModule::OnExtendContentBrowserAssetSelectionMenu

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/CascadeToNiagaraConverterModule.cpp, строка 35 · function

```
TSharedRef<FExtender> ICascadeToNiagaraConverterModule::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 35–47

```
37 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
39 Вызывает Extender->AddMenuExtension( "GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateStatic(&AddMenuExtenderConvertEntry, SelectedAssets) )
46 Возвращает Extender
```

<a id="sym-361231"></a>

## ICascadeToNiagaraConverterModule::AddMenuExtenderConvertEntry

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/CascadeToNiagaraConverterModule.cpp, строка 49 · function

```
void ICascadeToNiagaraConverterModule::AddMenuExtenderConvertEntry(FMenuBuilder & MenuBuilder,TArray<FAssetData> SelectedAssets)
```

AST · строки 49–72

```
51 Если (SelectedAssets.Num() > 0)
54   Объявляет — TArray<UParticleSystem*> CascadeSystems;
55   Перебор — for (const FAssetData& SelectedAsset : SelectedAssets)
57     Если (!SelectedAsset.IsInstanceOf(UParticleSystem::StaticClass()))
59       Завершает вызов без значения
61     Вызывает CascadeSystems.Add(static_cast<UParticleSystem*>(SelectedAsset.GetAsset()))
64   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConvertToNiagaraSystem", "Convert To Niagara System"), LOCTEXT("ConvertToNiagaraSystem_Tooltip", "Duplicate and convert the selected Cascade Systems to equivalent Niagara Systems."), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&ExecuteConvertCascadeSystemToNiagaraSystem, CascadeSystems)) )
```

<a id="sym-361232"></a>

## ICascadeToNiagaraConverterModule::ExecuteConvertCascadeSystemToNiagaraSystem

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/CascadeToNiagaraConverterModule.cpp, строка 74 · function

```
void ICascadeToNiagaraConverterModule::ExecuteConvertCascadeSystemToNiagaraSystem(TArray<UParticleSystem * > CascadeSystems)
```

AST · строки 74–113

```
76 Объявляет — UConvertCascadeToNiagaraResults* Results = NewObject<UConvertCascadeToNiagaraResults>();
78 Объявляет — bool bCancelled = false;
79 Объявляет — bool bSuccess = true;
80 Объявляет — double StartTime = FPlatformTime::Seconds();
81 Перебор — for (UParticleSystem* CascadeSystem : CascadeSystems)
83   Вызывает Results->Init()
84   Объявляет — FPythonCommandEx PythonCommand = FPythonCommandEx();
85   Записывает в PythonCommand.ExecutionMode значение EPythonCommandExecutionMode::ExecuteFile
87   Записывает в PythonCommand.Command значение "../../Plugins/FX/CascadeToNiagaraConverter/Content/Python/ConvertCascadeToNiagara.py "
88   Вызывает PythonCommand.Command.Append(*CascadeSystem->GetPathName())
89   Вызывает PythonCommand.Command.Append(" ")
90   Вызывает PythonCommand.Command.Append(*Results->GetPathName())
91   Вызывает IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommand)
93   Если (Results->bCancelledByUser)
95     Записывает в bCancelled значение true
96     Выходит из ближайшего цикла или switch — break;
98   Если (Results->bCancelledByPythonError)
102     Записывает в bSuccess значение false
103     Выходит из ближайшего цикла или switch — break;
107 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
108 Вызывает Attributes.Emplace(TEXT("DurationSeconds"), FPlatformTime::Seconds() - StartTime)
109 Вызывает Attributes.Emplace(TEXT("Cancelled"), bCancelled)
110 Вызывает Attributes.Emplace(TEXT("Error"), bSuccess == false)
111 Вызывает Attributes.Emplace(TEXT("AssetCount"), CascadeSystems.Num())
112 Вызывает NiagaraAnalytics::RecordEvent("Cascade.Conversion", Attributes)
```

<a id="sym-361233"></a>

## UFXConverterUtilitiesLibrary::GetNiagaraScriptInputTypeName

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 103 · function

```
FName UFXConverterUtilitiesLibrary::GetNiagaraScriptInputTypeName(ENiagaraScriptInputType InputType)
```

AST · строки 103–129

```
105 Выбор ветви — switch (InputType)
106   Ветка ENiagaraScriptInputType::Int
107     Возвращает FNiagaraTypeDefinition::GetIntDef().GetFName()
108   Ветка ENiagaraScriptInputType::Float
109     Возвращает FNiagaraTypeDefinition::GetFloatDef().GetFName()
110   Ветка ENiagaraScriptInputType::Vec2
111     Возвращает FNiagaraTypeDefinition::GetVec2Def().GetFName()
112   Ветка ENiagaraScriptInputType::Vec3
113     Возвращает FNiagaraTypeDefinition::GetVec3Def().GetFName()
114   Ветка ENiagaraScriptInputType::Vec4
115     Возвращает FNiagaraTypeDefinition::GetVec4Def().GetFName()
116   Ветка ENiagaraScriptInputType::LinearColor
117     Возвращает FNiagaraTypeDefinition::GetColorDef().GetFName()
118   Ветка ENiagaraScriptInputType::Matrix
119     Возвращает FNiagaraTypeDefinition::GetMatrix4Def().GetFName()
120   Ветка ENiagaraScriptInputType::Quaternion
121     Возвращает FNiagaraTypeDefinition::GetQuatDef().GetFName()
122   Ветка ENiagaraScriptInputType::Bool
123     Возвращает FNiagaraTypeDefinition::GetBoolDef().GetFName()
124   Ветка ENiagaraScriptInputType::Position
125     Возвращает FNiagaraTypeDefinition::GetPositionDef().GetFName()
126 Операция — ;
127 Вызывает ensureMsgf(false, TEXT("Tried to get FName for unknown ENiagaraScriptInputType!"))
128 Возвращает FName()
```

<a id="sym-361234"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveBaseProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 131 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveBaseProps(UParticleModuleLocationPrimitiveBase * ParticleModule,bool & bOutPositiveX,bool & bOutPositiveY,bool & bOutPositiveZ,bool & bOutNegativeX,bool & bOutNegativeY,bool & bOutNegativeZ,bool & bOutSurfaceOnly,bool & bOutVelocity,UDistribution * & OutVelocityScale,UDistribution * & OutStartLocation)
```

AST · строки 131–154

```
144 Записывает в bOutPositiveX значение ParticleModule->Positive_X
145 Записывает в bOutPositiveY значение ParticleModule->Positive_Y
146 Записывает в bOutPositiveZ значение ParticleModule->Positive_Z
147 Записывает в bOutNegativeX значение ParticleModule->Negative_X
148 Записывает в bOutNegativeY значение ParticleModule->Negative_Y
149 Записывает в bOutNegativeZ значение ParticleModule->Negative_Z
150 Записывает в bOutSurfaceOnly значение ParticleModule->SurfaceOnly
151 Записывает в bOutVelocity значение ParticleModule->Velocity
152 Записывает в OutVelocityScale значение ParticleModule->VelocityScale.Distribution
153 Записывает в OutStartLocation значение ParticleModule->StartLocation.Distribution
```

<a id="sym-361235"></a>

## UFXConverterUtilitiesLibrary::GetCascadeSystemEmitters

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 156 · function

```
TArray<UParticleEmitter * > UFXConverterUtilitiesLibrary::GetCascadeSystemEmitters(const UParticleSystem * System)
```

AST · строки 156–159

```
158 Возвращает System->Emitters
```

<a id="sym-361236"></a>

## UFXConverterUtilitiesLibrary::GetWarmupTime

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 161 · function

```
float UFXConverterUtilitiesLibrary::GetWarmupTime(const UParticleSystem * System)
```

AST · строки 161–164

```
163 Возвращает System->WarmupTime
```

<a id="sym-361237"></a>

## UFXConverterUtilitiesLibrary::GetCascadeEmitterLodLevel

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 166 · function

```
UParticleLODLevel * UFXConverterUtilitiesLibrary::GetCascadeEmitterLodLevel(UParticleEmitter * Emitter,const int32 Idx)
```

Возвращает результат Emitter->GetLODLevel с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает Emitter->GetLODLevel(Idx)
```

<a id="sym-361238"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelIsEnabled

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 171 · function

```
bool UFXConverterUtilitiesLibrary::GetLodLevelIsEnabled(UParticleLODLevel * LodLevel)
```

AST · строки 171–174

```
173 Возвращает LodLevel->bEnabled
```

<a id="sym-361239"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelModules

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 176 · function

```
TArray<UParticleModule * > UFXConverterUtilitiesLibrary::GetLodLevelModules(UParticleLODLevel * LodLevel)
```

AST · строки 176–179

```
178 Возвращает LodLevel->Modules
```

<a id="sym-361240"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelSpawnModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 181 · function

```
UParticleModuleSpawn * UFXConverterUtilitiesLibrary::GetLodLevelSpawnModule(UParticleLODLevel * LodLevel)
```

AST · строки 181–184

```
183 Возвращает LodLevel->SpawnModule
```

<a id="sym-361241"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelRequiredModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 186 · function

```
UParticleModuleRequired * UFXConverterUtilitiesLibrary::GetLodLevelRequiredModule(UParticleLODLevel * LodLevel)
```

AST · строки 186–189

```
188 Возвращает LodLevel->RequiredModule
```

<a id="sym-361242"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelTypeDataModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 191 · function

```
UParticleModuleTypeDataBase * UFXConverterUtilitiesLibrary::GetLodLevelTypeDataModule(UParticleLODLevel * LodLevel)
```

AST · строки 191–194

```
193 Возвращает LodLevel->TypeDataModule
```

<a id="sym-361243"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleIsEnabled

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 196 · function

```
bool UFXConverterUtilitiesLibrary::GetParticleModuleIsEnabled(UParticleModule * Module)
```

AST · строки 196–199

```
198 Возвращает Module->bEnabled
```

<a id="sym-361244"></a>

## UFXConverterUtilitiesLibrary::GetCascadeEmitterName

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 201 · function

```
FName UFXConverterUtilitiesLibrary::GetCascadeEmitterName(UParticleEmitter * Emitter)
```

Возвращает результат Emitter->GetEmitterName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает Emitter->GetEmitterName()
```

<a id="sym-361245"></a>

## UFXConverterUtilitiesLibrary::GetCascadeEmitterRenderMode

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 206 · function

```
int32 UFXConverterUtilitiesLibrary::GetCascadeEmitterRenderMode(UParticleEmitter * Emitter)
```

AST · строки 206–209

```
208 Возвращает Emitter->EmitterRenderMode
```

<a id="sym-361246"></a>

## UFXConverterUtilitiesLibrary::CreateAssetData

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 211 · function

```
FAssetData UFXConverterUtilitiesLibrary::CreateAssetData(FString InPath)
```

AST · строки 211–227

```
213 Объявляет — FAssetData Out;
214 Объявляет — FSoftObjectPath Path;
215 Вызывает Path.SetPath(InPath)
216 Объявляет — UObject* Obj = Path.TryLoad();
217 Если (Obj)
219   Записывает в Out значение FAssetData(Obj)
221 Иначе
223   Вызывает UE_LOGF(LogScript, Error, "Failed to make path %ls" , *InPath)
226 Возвращает Out
```

<a id="sym-361247"></a>

## UFXConverterUtilitiesLibrary::CreateScriptContext

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 229 · function

```
UNiagaraScriptConversionContext * UFXConverterUtilitiesLibrary::CreateScriptContext(const FCreateScriptContextArgs & Args)
```

AST · строки 229–242

```
231 Объявляет — UNiagaraScriptConversionContext* ScriptContext = NewObject<UNiagaraScriptConversionContext>();
232 Если (Args.bScriptVersionSet || Args.ScriptVersion.MajorVersion != 0 || Args.ScriptVersion.MinorVersion != 0)
234   Вызывает ScriptContext->Init(Args.ScriptAsset, Args.ScriptVersion)
236 Иначе
238   Вызывает ScriptContext->Init(Args.ScriptAsset)
241 Возвращает ScriptContext
```

<a id="sym-361248"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputLinkedEnum

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 244 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputLinkedEnum(const FString & ParameterNameString,const FString & UserDefinedEnumAssetPath)
```

AST · строки 244–260

```
246 Объявляет — UUserDefinedEnum* UserDefinedEnum = LoadObject<UUserDefinedEnum>(nullptr, *UserDefinedEnumAssetPath);
247 Если (UserDefinedEnum == nullptr)
249   Возвращает nullptr
252 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateEnumLinkedValueInput(GetTransientPackage(), FName(), false, false, UserDefinedEnum, FName(ParameterNameString));
253 Если (NewInput != nullptr)
255   Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
256   Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Enum, NewInput->GetTypeDef())
257   Возвращает Input
259 Возвращает nullptr
```

<a id="sym-361249"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputLinkedParameter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 262 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputLinkedParameter(FString ParameterNameString,ENiagaraScriptInputType InputType)
```

AST · строки 262–272

```
264 Вызывает ensureMsgf(InputType != ENiagaraScriptInputType::Enum, TEXT("Use CreateEnumLinkedValueInput for Enum linked parameters"))
266 Объявляет — const FName InputTypeName = GetNiagaraScriptInputTypeName(InputType);
267 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateLinkedValueInput(GetTransientPackage(), FName(), InputTypeName, false, false, FName(ParameterNameString));
268 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = UNiagaraClipboardEditorScriptingUtilities::GetRegisteredTypeDefinitionByName(InputTypeName);
269 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
270 Вызывает Input->Init(NewInput, InputType, TargetTypeDef)
271 Возвращает Input
```

<a id="sym-361250"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputLinkedParameterEx

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 274 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputLinkedParameterEx(FString ParameterNameString,UNiagaraScriptConversionContextInput * InBaseInput)
```

AST · строки 274–282

```
276 Объявляет — const FName InputTypeName = InBaseInput->TypeDefinition.GetFName();
277 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateLinkedValueInput(GetTransientPackage(), FName(), InputTypeName, false, false, FName(ParameterNameString));
279 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
280 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Enum, InBaseInput->TypeDefinition)
281 Возвращает Input
```

<a id="sym-361251"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputFloat

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 284 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputFloat(float Value)
```

AST · строки 284–291

```
286 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateFloatLocalValueInput(GetTransientPackage(), FName(), false, false, Value);
287 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = FNiagaraTypeDefinition::GetFloatDef();
288 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
289 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Float, TargetTypeDef)
290 Возвращает Input
```

<a id="sym-361252"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputLinearColor

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 293 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputLinearColor(FLinearColor Value)
```

AST · строки 293–300

```
295 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateColorLocalValueInput(GetTransientPackage(), FName(), false, false, Value);
296 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = FNiagaraTypeDefinition::GetColorDef();
297 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
298 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::LinearColor, TargetTypeDef)
299 Возвращает Input
```

<a id="sym-361253"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputMatrix

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 302 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputMatrix(FMatrix44f Value)
```

AST · строки 302–309

```
304 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateMatrixLocalValueInput(GetTransientPackage(), FName(), false, false, Value);
305 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = FNiagaraTypeDefinition::GetMatrix4Def();
306 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
307 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Matrix, TargetTypeDef)
308 Возвращает Input
```

<a id="sym-361254"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputQuat

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 311 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputQuat(FQuat4f Value)
```

AST · строки 311–318

```
313 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateQuatLocalValueInput(GetTransientPackage(), FName(), false, false, Value);
314 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = FNiagaraTypeDefinition::GetQuatDef();
315 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
316 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Quaternion, TargetTypeDef)
317 Возвращает Input
```

<a id="sym-361255"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputVec2

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 320 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputVec2(FVector2D Value)
```

AST · строки 320–327

```
322 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateVec2LocalValueInput(GetTransientPackage(), FName(), false, false, Value);
323 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = FNiagaraTypeDefinition::GetVec2Def();
324 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
325 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Vec2, TargetTypeDef)
326 Возвращает Input
```

<a id="sym-361256"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputVec4

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 329 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputVec4(FVector4f Value)
```

AST · строки 329–336

```
331 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateVec4LocalValueInput(GetTransientPackage(), FName(), false, false, Value);
332 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = FNiagaraTypeDefinition::GetVec4Def();
333 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
334 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Vec4, TargetTypeDef)
335 Возвращает Input
```

<a id="sym-361257"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputVector

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 338 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputVector(FVector Value)
```

AST · строки 338–345

```
340 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateVec3LocalValueInput(GetTransientPackage(), FName(), false, false, Value);
341 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = FNiagaraTypeDefinition::GetVec3Def();
342 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
343 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Vec3, TargetTypeDef)
344 Возвращает Input
```

<a id="sym-361258"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputStruct

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 347 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputStruct(UUserDefinedStruct * Value)
```

AST · строки 347–357

```
349 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateStructLocalValueInput(GetTransientPackage(), FName(), false, false, Value);
350 Если (NewInput != nullptr)
352   Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
353   Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Struct, NewInput->GetTypeDef())
354   Возвращает Input
356 Возвращает nullptr
```

<a id="sym-361259"></a>

## CreateEnumLocalValueInput

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 359 · function

```
UNiagaraClipboardFunctionInput * CreateEnumLocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditCoditionValue,UEnum * InEnumType,int32 InEnumValue)
```

AST · строки 359–373

```
361 Объявляет — FNiagaraTypeDefinition InputType = FNiagaraTypeDefinition(InEnumType);
362 Объявляет — TArray<uint8> EnumValue;
363 Вызывает EnumValue.AddUninitialized(sizeof(int32))
364 Вызывает FMemory::Memcpy(EnumValue.GetData(), &InEnumValue, sizeof(int32))
366 Возвращает const_cast<UNiagaraClipboardFunctionInput*>(UNiagaraClipboardFunctionInput::CreateLocalValue( InOuter != nullptr ? InOuter : GetTransientPackage(), InInputName, InputType, bInHasEditCondition ? TOptional<bool>(bInEditCoditionValue) : TOptional<bool>(), EnumValue) )
```

<a id="sym-361260"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputEnum

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 375 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputEnum(const FString & UserDefinedEnumAssetPath,const FString & UserDefinedEnumValueNameString)
```

AST · строки 375–407

```
377 Объявляет — UUserDefinedEnum* UserDefinedEnum = LoadObject<UUserDefinedEnum>(nullptr, *UserDefinedEnumAssetPath, nullptr);
378 Если (UserDefinedEnum == nullptr)
380   Возвращает nullptr
382 Объявляет — const int64 UserDefinedEnumValue = UserDefinedEnum->GetValueByNameString(UserDefinedEnumValueNameString, EGetByNameFlags::CheckAuthoredName);
383 Если (UserDefinedEnumValue == INDEX_NONE)
385   Возвращает nullptr
387 Иначе
387   Если (UserDefinedEnumValue > INT32_MAX)
389     Вызывает ensureMsgf(false, TEXT("Guarding against int64 enums, Niagara may not interact properly with this."))
390     Возвращает nullptr
393 Объявляет — const int32 Int32UserDefinedEnumValue = UserDefinedEnumValue;
394 Объявляет — UEnum* Enum = UserDefinedEnum;
395 Если (UserDefinedEnumAssetPath == TEXT("/Niagara/Enums/ENiagaraCoordinateSpace.ENiagaraCoordinateSpace"))
397   Записывает в Enum значение StaticEnum<ENiagaraCoordinateSpace>()
399 Объявляет — UNiagaraClipboardFunctionInput* NewInput = CreateEnumLocalValueInput(GetTransientPackage(), FName(), false, false, Enum, Int32UserDefinedEnumValue);
400 Если (NewInput != nullptr)
402   Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
403   Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Enum, NewInput->GetTypeDef())
404   Возвращает Input
406 Возвращает nullptr
```

<a id="sym-361261"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputInt

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 409 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputInt(int32 Value)
```

AST · строки 409–416

```
411 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateIntLocalValueInput(GetTransientPackage(), FName(), false, false, Value);
412 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = FNiagaraTypeDefinition::GetIntDef();
413 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
414 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Int, TargetTypeDef)
415 Возвращает Input
```

<a id="sym-361262"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputDynamic

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 418 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputDynamic(UNiagaraScriptConversionContext * DynamicInputScriptContext,ENiagaraScriptInputType InputType)
```

AST · строки 418–444

```
420 Объявляет — const FName InputTypeName = GetNiagaraScriptInputTypeName(InputType);
421 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateDynamicValueInput( GetTransientPackage() , FName() , InputTypeName , false , false , FString() , DynamicInputScriptContext->GetScript());
431 Если (NewInput)
433   Записывает в NewInput->Dynamic->Inputs значение DynamicInputScriptContext->GetClipboardFunctionInputs()
434   Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = UNiagaraClipboardEditorScriptingUtilities::GetRegisteredTypeDefinitionByName(InputTypeName);
435   Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
436   Вызывает Input->Init(NewInput, InputType, TargetTypeDef)
437   Записывает в Input->StackMessages значение DynamicInputScriptContext->GetStackMessages()
438   Возвращает Input
440 Иначе
442   Возвращает nullptr
```

<a id="sym-361263"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 446 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputDI(UNiagaraDataInterface * Value)
```

AST · строки 446–462

```
448 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateDataValueInput( GetTransientPackage() , FName() , false , false , Value);
455 Если (NewInput != nullptr)
457   Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
458   Вызывает Input->Init(NewInput, ENiagaraScriptInputType::DataInterface, NewInput->GetTypeDef())
459   Возвращает Input
461 Возвращает nullptr
```

<a id="sym-361264"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputBool

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 464 · function

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputBool(bool Value)
```

AST · строки 464–471

```
466 Объявляет — UNiagaraClipboardFunctionInput* NewInput = UNiagaraClipboardEditorScriptingUtilities::CreateBoolLocalValueInput(GetTransientPackage(), FName(), false, false, Value);
467 Объявляет — const FNiagaraTypeDefinition& TargetTypeDef = FNiagaraTypeDefinition::GetBoolDef();
468 Объявляет — UNiagaraScriptConversionContextInput* Input = NewObject<UNiagaraScriptConversionContextInput>();
469 Вызывает Input->Init(NewInput, ENiagaraScriptInputType::Bool, TargetTypeDef)
470 Возвращает Input
```

<a id="sym-361265"></a>

## UFXConverterUtilitiesLibrary::CreateRibbonRendererProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 473 · function

```
UNiagaraRibbonRendererProperties * UFXConverterUtilitiesLibrary::CreateRibbonRendererProperties()
```

AST · строки 473–476

```
475 Возвращает NewObject<UNiagaraRibbonRendererProperties>()
```

<a id="sym-361266"></a>

## UFXConverterUtilitiesLibrary::CreateMeshRendererProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 478 · function

```
UNiagaraMeshRendererProperties * UFXConverterUtilitiesLibrary::CreateMeshRendererProperties()
```

AST · строки 478–481

```
480 Возвращает NewObject<UNiagaraMeshRendererProperties>()
```

<a id="sym-361267"></a>

## UFXConverterUtilitiesLibrary::CreateLightRendererProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 483 · function

```
UNiagaraLightRendererProperties * UFXConverterUtilitiesLibrary::CreateLightRendererProperties()
```

AST · строки 483–486

```
485 Возвращает NewObject<UNiagaraLightRendererProperties>()
```

<a id="sym-361268"></a>

## UFXConverterUtilitiesLibrary::CreateComponentRendererProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 488 · function

```
UNiagaraComponentRendererProperties * UFXConverterUtilitiesLibrary::CreateComponentRendererProperties()
```

AST · строки 488–491

```
490 Возвращает NewObject<UNiagaraComponentRendererProperties>()
```

<a id="sym-361269"></a>

## UFXConverterUtilitiesLibrary::CreateSkeletalMeshDataInterface

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 493 · function

```
UNiagaraDataInterfaceSkeletalMesh * UFXConverterUtilitiesLibrary::CreateSkeletalMeshDataInterface()
```

AST · строки 493–496

```
495 Возвращает NewObject<UNiagaraDataInterfaceSkeletalMesh>()
```

<a id="sym-361270"></a>

## UFXConverterUtilitiesLibrary::CreateFloatCurveDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 498 · function

```
UNiagaraDataInterfaceCurve * UFXConverterUtilitiesLibrary::CreateFloatCurveDI(TArray<FRichCurveKeyBP> Keys)
```

AST · строки 498–504

```
500 Объявляет — UNiagaraDataInterfaceCurve* DI_Curve = NewObject<UNiagaraDataInterfaceCurve>();
501 Объявляет — const TArray<FRichCurveKey> BaseKeys = FRichCurveKeyBP::KeysToBase(Keys);
502 Вызывает DI_Curve->Curve.SetKeys(BaseKeys)
503 Возвращает DI_Curve
```

<a id="sym-361271"></a>

## UFXConverterUtilitiesLibrary::CreateVec2CurveDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 506 · function

```
UNiagaraDataInterfaceVector2DCurve * UFXConverterUtilitiesLibrary::CreateVec2CurveDI(TArray<FRichCurveKeyBP> X_Keys,TArray<FRichCurveKeyBP> Y_Keys)
```

AST · строки 506–514

```
508 Объявляет — UNiagaraDataInterfaceVector2DCurve* DI_Curve = NewObject<UNiagaraDataInterfaceVector2DCurve>();
509 Объявляет — const TArray<FRichCurveKey> X_BaseKeys = FRichCurveKeyBP::KeysToBase(X_Keys);
510 Объявляет — const TArray<FRichCurveKey> Y_BaseKeys = FRichCurveKeyBP::KeysToBase(Y_Keys);
511 Вызывает DI_Curve->XCurve.SetKeys(X_BaseKeys)
512 Вызывает DI_Curve->YCurve.SetKeys(Y_BaseKeys)
513 Возвращает DI_Curve
```

<a id="sym-361272"></a>

## UFXConverterUtilitiesLibrary::CreateVec3CurveDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 516 · function

```
UNiagaraDataInterfaceVectorCurve * UFXConverterUtilitiesLibrary::CreateVec3CurveDI(TArray<FRichCurveKeyBP> X_Keys,TArray<FRichCurveKeyBP> Y_Keys,TArray<FRichCurveKeyBP> Z_Keys)
```

AST · строки 516–530

```
522 Объявляет — UNiagaraDataInterfaceVectorCurve* DI_Curve = NewObject<UNiagaraDataInterfaceVectorCurve>();
523 Объявляет — const TArray<FRichCurveKey> X_BaseKeys = FRichCurveKeyBP::KeysToBase(X_Keys);
524 Объявляет — const TArray<FRichCurveKey> Y_BaseKeys = FRichCurveKeyBP::KeysToBase(Y_Keys);
525 Объявляет — const TArray<FRichCurveKey> Z_BaseKeys = FRichCurveKeyBP::KeysToBase(Z_Keys);
526 Вызывает DI_Curve->XCurve.SetKeys(X_BaseKeys)
527 Вызывает DI_Curve->YCurve.SetKeys(Y_BaseKeys)
528 Вызывает DI_Curve->ZCurve.SetKeys(Z_BaseKeys)
529 Возвращает DI_Curve
```

<a id="sym-361273"></a>

## UFXConverterUtilitiesLibrary::CreateVec4CurveDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 532 · function

```
UNiagaraDataInterfaceVector4Curve * UFXConverterUtilitiesLibrary::CreateVec4CurveDI(TArray<FRichCurveKeyBP> X_Keys,TArray<FRichCurveKeyBP> Y_Keys,TArray<FRichCurveKeyBP> Z_Keys,TArray<FRichCurveKeyBP> W_Keys)
```

AST · строки 532–549

```
539 Объявляет — UNiagaraDataInterfaceVector4Curve* DI_Curve = NewObject<UNiagaraDataInterfaceVector4Curve>();
540 Объявляет — const TArray<FRichCurveKey> X_BaseKeys = FRichCurveKeyBP::KeysToBase(X_Keys);
541 Объявляет — const TArray<FRichCurveKey> Y_BaseKeys = FRichCurveKeyBP::KeysToBase(Y_Keys);
542 Объявляет — const TArray<FRichCurveKey> Z_BaseKeys = FRichCurveKeyBP::KeysToBase(Z_Keys);
543 Объявляет — const TArray<FRichCurveKey> W_BaseKeys = FRichCurveKeyBP::KeysToBase(W_Keys);
544 Вызывает DI_Curve->XCurve.SetKeys(X_BaseKeys)
545 Вызывает DI_Curve->YCurve.SetKeys(Y_BaseKeys)
546 Вызывает DI_Curve->ZCurve.SetKeys(Z_BaseKeys)
547 Вызывает DI_Curve->WCurve.SetKeys(W_BaseKeys)
548 Возвращает DI_Curve
```

<a id="sym-361274"></a>

## UFXConverterUtilitiesLibrary::CreateSystemConversionContext

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 551 · function

```
UNiagaraSystemConversionContext * UFXConverterUtilitiesLibrary::CreateSystemConversionContext(UNiagaraSystem * InSystem)
```

AST · строки 551–563

```
553 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = MakeShared<FNiagaraSystemViewModel>();
554 Объявляет — FNiagaraSystemViewModelOptions SystemViewModelOptions = FNiagaraSystemViewModelOptions();
555 Записывает в SystemViewModelOptions.bCanAutoCompile значение false
556 Записывает в SystemViewModelOptions.bCanSimulate значение false
557 Записывает в SystemViewModelOptions.EditMode значение ENiagaraSystemViewModelEditMode::SystemAsset
558 Записывает в SystemViewModelOptions.MessageLogGuid значение InSystem->GetAssetGuid()
559 Вызывает SystemViewModel->Initialize(*InSystem, SystemViewModelOptions)
560 Объявляет — UNiagaraSystemConversionContext* SystemConversionContext = NewObject<UNiagaraSystemConversionContext>();
561 Вызывает SystemConversionContext->Init(InSystem, SystemViewModel)
562 Возвращает SystemConversionContext
```

<a id="sym-361275"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataGpuProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 565 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataGpuProps(UParticleModuleTypeDataGpu * ParticleModule)
```

AST · строки 565–569

```
568 Завершает вызов без значения
```

<a id="sym-361276"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataBeam2Props

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 571 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataBeam2Props(UParticleModuleTypeDataBeam2 * ParticleModule)
```

AST · строки 571–575

```
574 Завершает вызов без значения
```

<a id="sym-361277"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataMeshProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 577 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataMeshProps(UParticleModuleTypeDataMesh * ParticleModule,UStaticMesh * & OutMesh,float & OutLODSizeScale,bool & bOutUseStaticMeshLODs,bool & bOutCastShadows,bool & bOutDoCollisions,TEnumAsByte<EMeshScreenAlignment> & OutMeshAlignment,bool & bOutOverrideMaterial,bool & bOutOverrideDefaultMotionBlurSettings,bool & bOutEnableMotionBlur,UDistribution * & OutRollPitchYawRange,TEnumAsByte<EParticleAxisLock> & OutAxisLockOption,bool & bOutCameraFacing,TEnumAsByte<EMeshCameraFacingUpAxis> & OutCameraFacingUpAxisOption_DEPRECATED,TEnumAsByte<EMeshCameraFacingOptions> & OutCameraFacingOption,bool & bOutApplyParticleRotationAsSpin,bool & bOutFacingCameraDirectionRatherThanPosition,bool & bOutCollisionsConsiderParticleSize)
```

AST · строки 577–614

```
597 Записывает в OutMesh значение ParticleModule->Mesh
598 Записывает в OutLODSizeScale значение ParticleModule->LODSizeScale
599 Записывает в bOutUseStaticMeshLODs значение ParticleModule->bUseStaticMeshLODs
600 Записывает в bOutCastShadows значение ParticleModule->CastShadows
601 Записывает в bOutDoCollisions значение ParticleModule->DoCollisions
602 Записывает в OutMeshAlignment значение ParticleModule->MeshAlignment
603 Записывает в bOutOverrideMaterial значение ParticleModule->bOverrideMaterial
604 Записывает в bOutOverrideDefaultMotionBlurSettings значение ParticleModule->bOverrideDefaultMotionBlurSettings
605 Записывает в bOutEnableMotionBlur значение ParticleModule->bEnableMotionBlur
606 Записывает в OutRollPitchYawRange значение ParticleModule->RollPitchYawRange.Distribution
607 Записывает в OutAxisLockOption значение ParticleModule->AxisLockOption
608 Записывает в bOutCameraFacing значение ParticleModule->bCameraFacing
609 Записывает в OutCameraFacingUpAxisOption_DEPRECATED значение ParticleModule->CameraFacingUpAxisOption_DEPRECATED
610 Записывает в OutCameraFacingOption значение ParticleModule->CameraFacingOption
611 Записывает в bOutApplyParticleRotationAsSpin значение ParticleModule->bApplyParticleRotationAsSpin
612 Записывает в bOutFacingCameraDirectionRatherThanPosition значение ParticleModule->bFaceCameraDirectionRatherThanPosition
613 Записывает в bOutCollisionsConsiderParticleSize значение ParticleModule->bCollisionsConsiderPartilceSize
```

<a id="sym-361278"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataRibbonClass

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 616 · function

```
UClass * UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataRibbonClass()
```

Возвращает результат UParticleModuleTypeDataRibbon::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–619

```
618 Возвращает UParticleModuleTypeDataRibbon::StaticClass()
```

<a id="sym-361279"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataRibbonProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 621 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataRibbonProps(UParticleModuleTypeDataRibbon * ParticleModule,int32 & OutMaxTessellationBetweenParticles,int32 & OutSheetsPerTrail,int32 & OutMaxTrailCount,int32 & OutMaxParticleInTrailCount,bool & bOutDeadTrailsOnDeactivate,bool & bOutClipSourceSegment,bool & bOutEnablePreviousTangentRecalculation,bool & bOutTangentRecalculationEveryFrame,bool & bOutSpawnInitialParticle,TEnumAsByte<ETrailsRenderAxisOption> & OutRenderAxis,float & OutTangentSpawningScalar,bool & bOutRenderGeometry,bool & bOutRenderSpawnPoints,bool & bOutRenderTangents,bool & bOutRenderTessellation,float & OutTilingDistance,float & OutDistanceTessellationStepSize,bool & bOutEnableTangentDiffInterpScale,float & OutTangentTessellationScalar)
```

AST · строки 621–662

```
643 Записывает в OutMaxTessellationBetweenParticles значение ParticleModule->MaxTessellationBetweenParticles
644 Записывает в OutSheetsPerTrail значение ParticleModule->SheetsPerTrail
645 Записывает в OutMaxTrailCount значение ParticleModule->MaxTrailCount
646 Записывает в OutMaxParticleInTrailCount значение ParticleModule->MaxParticleInTrailCount
647 Записывает в bOutDeadTrailsOnDeactivate значение ParticleModule->bDeadTrailsOnDeactivate
648 Записывает в bOutClipSourceSegment значение ParticleModule->bClipSourceSegement
649 Записывает в bOutEnablePreviousTangentRecalculation значение ParticleModule->bEnablePreviousTangentRecalculation
650 Записывает в bOutTangentRecalculationEveryFrame значение ParticleModule->bTangentRecalculationEveryFrame
651 Записывает в bOutSpawnInitialParticle значение ParticleModule->bSpawnInitialParticle
652 Записывает в OutRenderAxis значение ParticleModule->RenderAxis
653 Записывает в OutTangentSpawningScalar значение ParticleModule->TangentSpawningScalar
654 Записывает в bOutRenderGeometry значение ParticleModule->bRenderGeometry
655 Записывает в bOutRenderSpawnPoints значение ParticleModule->bRenderSpawnPoints
656 Записывает в bOutRenderTangents значение ParticleModule->bRenderTangents
657 Записывает в bOutRenderTessellation значение ParticleModule->bRenderTessellation
658 Записывает в OutTilingDistance значение ParticleModule->TilingDistance
659 Записывает в OutDistanceTessellationStepSize значение ParticleModule->DistanceTessellationStepSize
660 Записывает в bOutEnableTangentDiffInterpScale значение ParticleModule->bEnableTangentDiffInterpScale
661 Записывает в OutTangentTessellationScalar значение ParticleModule->TangentTessellationScalar
```

<a id="sym-361280"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSpawnProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 664 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSpawnProps(UParticleModuleSpawn * ParticleModuleSpawn,UDistribution * & OutRate,UDistribution * & OutRateScale,TEnumAsByte<EParticleBurstMethod> & OutBurstMethod,TArray<FParticleBurstBlueprint> & OutBurstList,UDistribution * & OutBurstScale,bool & bOutApplyGlobalSpawnRateScale,bool & bOutProcessSpawnRate,bool & bOutProcessSpawnBurst)
```

AST · строки 664–683

```
675 Записывает в OutRate значение ParticleModuleSpawn->Rate.Distribution
676 Записывает в OutRateScale значение ParticleModuleSpawn->RateScale.Distribution
677 Записывает в OutBurstMethod значение ParticleModuleSpawn->ParticleBurstMethod
678 Записывает в OutBurstList значение TArray<FParticleBurstBlueprint>(ParticleModuleSpawn->BurstList)
679 Записывает в OutBurstScale значение ParticleModuleSpawn->BurstScale.Distribution
680 Записывает в bOutApplyGlobalSpawnRateScale значение ParticleModuleSpawn->bApplyGlobalSpawnRateScale
681 Записывает в bOutProcessSpawnRate значение ParticleModuleSpawn->bProcessSpawnRate
682 Записывает в bOutProcessSpawnBurst значение ParticleModuleSpawn->bProcessBurstList
```

<a id="sym-361281"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSpawnPerUnitProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 685 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSpawnPerUnitProps(UParticleModuleSpawnPerUnit * ParticleModule,float & OutUnitScalar,float & OutMovementTolerance,UDistribution * & OutSpawnPerUnit,float & OutMaxFrameDistance,bool & bOutIgnoreSpawnRateWhenMoving,bool & bOutIgnoreMovementAlongX,bool & bOutIgnoreMovementAlongY,bool & bOutIgnoreMovementAlongZ,bool & bOutProcessSpawnRate,bool & bOutProcessBurstList)
```

AST · строки 685–708

```
698 Записывает в OutUnitScalar значение ParticleModule->UnitScalar
699 Записывает в OutMovementTolerance значение ParticleModule->MovementTolerance
700 Записывает в OutSpawnPerUnit значение ParticleModule->SpawnPerUnit.Distribution
701 Записывает в OutMaxFrameDistance значение ParticleModule->MaxFrameDistance
702 Записывает в bOutIgnoreSpawnRateWhenMoving значение ParticleModule->bIgnoreSpawnRateWhenMoving
703 Записывает в bOutIgnoreMovementAlongX значение ParticleModule->bIgnoreMovementAlongX
704 Записывает в bOutIgnoreMovementAlongY значение ParticleModule->bIgnoreMovementAlongY
705 Записывает в bOutIgnoreMovementAlongZ значение ParticleModule->bIgnoreMovementAlongZ
706 Записывает в bOutProcessSpawnRate значение ParticleModule->bProcessSpawnRate
707 Записывает в bOutProcessBurstList значение ParticleModule->bProcessBurstList
```

<a id="sym-361282"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerRendererProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 710 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerRendererProps(UParticleModuleRequired * ParticleModuleRequired,UMaterialInterface * & OutMaterialInterface,TEnumAsByte<EParticleScreenAlignment> & OutScreenAlignment,int32 & OutSubImages_Horizontal,int32 & OutSubImages_Vertical,TEnumAsByte<EParticleSortMode> & OutSortMode,TEnumAsByte<EParticleSubUVInterpMethod> & OutInterpolationMethod,uint8 & bOutRemoveHMDRoll,float & OutMinFacingCameraBlendDistance,float & OutMaxFacingCameraBlendDistance,UTexture2D * & OutCutoutTexture,TEnumAsByte<ESubUVBoundingVertexCount> & OutBoundingMode,TEnumAsByte<EOpacitySourceMode> & OutOpacitySourceMode,TEnumAsByte<EEmitterNormalsMode> & OutEmitterNormalsMode,float & OutAlphaThreshold)
```

AST · строки 710–740

```
727 Записывает в OutMaterialInterface значение ParticleModuleRequired->Material
728 Записывает в OutScreenAlignment значение ParticleModuleRequired->ScreenAlignment
729 Записывает в OutSubImages_Horizontal значение ParticleModuleRequired->SubImages_Horizontal
730 Записывает в OutSubImages_Vertical значение ParticleModuleRequired->SubImages_Vertical
731 Записывает в OutSortMode значение ParticleModuleRequired->SortMode
732 Записывает в OutInterpolationMethod значение ParticleModuleRequired->InterpolationMethod
733 Записывает в bOutRemoveHMDRoll значение ParticleModuleRequired->bRemoveHMDRoll
734 Записывает в OutMinFacingCameraBlendDistance значение ParticleModuleRequired->MinFacingCameraBlendDistance
735 Записывает в OutMaxFacingCameraBlendDistance значение ParticleModuleRequired->MaxFacingCameraBlendDistance
736 Записывает в OutCutoutTexture значение ParticleModuleRequired->CutoutTexture
737 Записывает в OutBoundingMode значение ParticleModuleRequired->BoundingMode
738 Записывает в OutOpacitySourceMode значение ParticleModuleRequired->OpacitySourceMode
739 Записывает в OutAlphaThreshold значение ParticleModuleRequired->AlphaThreshold
```

<a id="sym-361283"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerModuleProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 742 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerModuleProps(UParticleModuleRequired * ParticleModuleRequired,bool & bOutOrbitModuleAffectsVelocityAlignment,float & OutRandomImageTime,int32 & OutRandomImageChanges,bool & bOutOverrideSystemMacroUV,FVector & OutMacroUVPosition,float & OutMacroUVRadius)
```

AST · строки 742–758

```
752 Записывает в bOutOrbitModuleAffectsVelocityAlignment значение ParticleModuleRequired->bOrbitModuleAffectsVelocityAlignment
753 Записывает в OutRandomImageTime значение ParticleModuleRequired->RandomImageTime
754 Записывает в OutRandomImageChanges значение ParticleModuleRequired->RandomImageChanges
755 Записывает в bOutOverrideSystemMacroUV значение ParticleModuleRequired->bOverrideSystemMacroUV
756 Записывает в OutMacroUVPosition значение ParticleModuleRequired->MacroUVPosition
757 Записывает в OutMacroUVRadius значение ParticleModuleRequired->MacroUVRadius
```

<a id="sym-361284"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerEmitterProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 760 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerEmitterProps(UParticleModuleRequired * ParticleModuleRequired,FVector & OutEmitterOrigin,FRotator & OutEmitterRotation,bool & bOutUseLocalSpace,bool & bOutKillOnDeactivate,bool & bOutKillOnCompleted,bool & bOutUseLegacyEmitterTime,bool & bOutEmitterDurationUseRange,float & OutEmitterDuration,float & OutEmitterDurationLow,bool & bOUtEmitterDelayUseRange,bool & bOutDelayFirstLoopOnly,float & OutEmitterDelay,float & OutEmitterDelayLow,bool & bOutDurationRecalcEachLoop,int32 & OutEmitterLoops)
```

AST · строки 760–793

```
778 Записывает в OutEmitterOrigin значение ParticleModuleRequired->EmitterOrigin
779 Записывает в OutEmitterRotation значение ParticleModuleRequired->EmitterRotation
780 Записывает в bOutUseLocalSpace значение ParticleModuleRequired->bUseLocalSpace
781 Записывает в bOutKillOnDeactivate значение ParticleModuleRequired->bKillOnDeactivate
782 Записывает в bOutKillOnCompleted значение ParticleModuleRequired->bKillOnCompleted
783 Записывает в bOutUseLegacyEmitterTime значение ParticleModuleRequired->bUseLegacyEmitterTime
784 Записывает в bOutEmitterDurationUseRange значение ParticleModuleRequired->bEmitterDurationUseRange
785 Записывает в OutEmitterDuration значение ParticleModuleRequired->EmitterDuration
786 Записывает в OutEmitterDurationLow значение ParticleModuleRequired->EmitterDurationLow
787 Записывает в bOUtEmitterDelayUseRange значение ParticleModuleRequired->bEmitterDelayUseRange
788 Записывает в bOutDelayFirstLoopOnly значение ParticleModuleRequired->bDelayFirstLoopOnly
789 Записывает в OutEmitterDelay значение ParticleModuleRequired->EmitterDelay
790 Записывает в OutEmitterDelayLow значение ParticleModuleRequired->EmitterDelayLow
791 Записывает в bOutDurationRecalcEachLoop значение ParticleModuleRequired->bDurationRecalcEachLoop
792 Записывает в OutEmitterLoops значение ParticleModuleRequired->EmitterLoops
```

<a id="sym-361285"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleColorProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 795 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleColorProps(UParticleModuleColor * ParticleModule,UDistribution * & OutStartColor,UDistribution * & OutStartAlpha,bool & bOutClampAlpha)
```

AST · строки 795–800

```
797 Записывает в OutStartColor значение ParticleModule->StartColor.Distribution
798 Записывает в OutStartAlpha значение ParticleModule->StartAlpha.Distribution
799 Записывает в bOutClampAlpha значение ParticleModule->bClampAlpha
```

<a id="sym-361286"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleColorOverLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 802 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleColorOverLifeProps(UParticleModuleColorOverLife * ParticleModule,UDistribution * & OutColorOverLife,UDistribution * & OutAlphaOverLife,bool & bOutClampAlpha)
```

AST · строки 802–807

```
804 Записывает в OutColorOverLife значение ParticleModule->ColorOverLife.Distribution
805 Записывает в OutAlphaOverLife значение ParticleModule->AlphaOverLife.Distribution
806 Записывает в bOutClampAlpha значение ParticleModule->bClampAlpha
```

<a id="sym-361287"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLifetimeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 809 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLifetimeProps(UParticleModuleLifetime * ParticleModule,UDistribution * & OutLifetime)
```

Выполняет присваивание OutLifetime из ParticleModule->Lifetime.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 809–812

```
811 Записывает в OutLifetime значение ParticleModule->Lifetime.Distribution
```

<a id="sym-361288"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSizeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 814 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSizeProps(UParticleModuleSize * ParticleModule,UDistribution * & OutStartSize)
```

Выполняет присваивание OutStartSize из ParticleModule->StartSize.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 814–817

```
816 Записывает в OutStartSize значение ParticleModule->StartSize.Distribution
```

<a id="sym-361289"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVelocityProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 819 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVelocityProps(UParticleModuleVelocity * ParticleModule,UDistribution * & OutStartVelocity,UDistribution * & OutStartVelocityRadial,bool & bOutInWorldSpace,bool & bOutApplyOwnerScale)
```

AST · строки 819–825

```
821 Записывает в OutStartVelocity значение ParticleModule->StartVelocity.Distribution
822 Записывает в OutStartVelocityRadial значение ParticleModule->StartVelocityRadial.Distribution
823 Записывает в bOutInWorldSpace значение ParticleModule->bInWorldSpace
824 Записывает в bOutApplyOwnerScale значение ParticleModule->bApplyOwnerScale
```

<a id="sym-361290"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVelocityConeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 827 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVelocityConeProps(UParticleModuleVelocityCone * ParticleModule,UDistribution * & OutAngleDistribution,UDistribution * & OutVelocityDistribution,FVector & OutDirection,bool & bOutWorldSpace,bool & bOutApplyOwnerScale)
```

AST · строки 827–834

```
829 Записывает в OutAngleDistribution значение ParticleModule->Angle.Distribution
830 Записывает в OutVelocityDistribution значение ParticleModule->Velocity.Distribution
831 Записывает в OutDirection значение ParticleModule->Direction
832 Записывает в bOutWorldSpace значение ParticleModule->bInWorldSpace
833 Записывает в bOutApplyOwnerScale значение ParticleModule->bApplyOwnerScale
```

<a id="sym-361291"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVelocityOverLifetimeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 836 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVelocityOverLifetimeProps(UParticleModuleVelocityOverLifetime * ParticleModule,UDistribution * & OutVelOverLife,bool & bOutAbsolute,bool & bOutInWorldSpace,bool & bOutApplyOwnerScale)
```

AST · строки 836–847

```
843 Записывает в OutVelOverLife значение ParticleModule->VelOverLife.Distribution
844 Записывает в bOutAbsolute значение ParticleModule->Absolute
845 Записывает в bOutInWorldSpace значение ParticleModule->bInWorldSpace
846 Записывает в bOutApplyOwnerScale значение ParticleModule->bApplyOwnerScale
```

<a id="sym-361292"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleConstantAccelerationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 849 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleConstantAccelerationProps(UParticleModuleAccelerationConstant * ParticleModule,FVector & OutConstAcceleration)
```

Выполняет присваивание OutConstAcceleration из ParticleModule->Acceleration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 849–852

```
851 Записывает в OutConstAcceleration значение ParticleModule->Acceleration
```

<a id="sym-361293"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveSphereProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 854 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveSphereProps(UParticleModuleLocationPrimitiveSphere * ParticleModule,UDistribution * & OutStartRadius,bool & bOutPositiveX,bool & bOutPositiveY,bool & bOutPositiveZ,bool & bOutNegativeX,bool & bOutNegativeY,bool & bOutNegativeZ,bool & bOutSurfaceOnly,bool & bOutVelocity,UDistribution * & OutVelocityScale,UDistribution * & OutStartLocation)
```

AST · строки 854–874

```
868 Записывает в OutStartRadius значение ParticleModule->StartRadius.Distribution
869 Вызывает UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveBaseProps( ParticleModule, bOutPositiveX, bOutPositiveY, bOutPositiveZ , bOutNegativeX, bOutNegativeY, bOutNegativeZ, bOutSurfaceOnly , bOutVelocity, OutVelocityScale, OutStartLocation )
```

<a id="sym-361294"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveCylinderProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 876 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveCylinderProps(UParticleModuleLocationPrimitiveCylinder * ParticleModule,bool & bOutRadialVelocity,UDistribution * & OutStartRadius,UDistribution * & OutStartHeight,TEnumAsByte<CylinderHeightAxis> & OutHeightAxis,bool & bOutPositiveX,bool & bOutPositiveY,bool & bOutPositiveZ,bool & bOutNegativeX,bool & bOutNegativeY,bool & bOutNegativeZ,bool & bOutSurfaceOnly,bool & bOutVelocity,UDistribution * & OutVelocityScale,UDistribution * & OutStartLocation)
```

AST · строки 876–902

```
893 Записывает в bOutRadialVelocity значение ParticleModule->RadialVelocity
894 Записывает в OutStartRadius значение ParticleModule->StartRadius.Distribution
895 Записывает в OutStartHeight значение ParticleModule->StartHeight.Distribution
896 Записывает в OutHeightAxis значение ParticleModule->HeightAxis
897 Вызывает UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveBaseProps( ParticleModule, bOutPositiveX, bOutPositiveY, bOutPositiveZ , bOutNegativeX, bOutNegativeY, bOutNegativeZ, bOutSurfaceOnly , bOutVelocity, OutVelocityScale, OutStartLocation )
```

<a id="sym-361295"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVelocityInheritParentProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 904 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVelocityInheritParentProps(UParticleModuleVelocityInheritParent * ParticleModule,UDistribution * & OutScale,bool & bOutInWorldSpace,bool & bOutApplyOwnerScale)
```

AST · строки 904–913

```
910 Записывает в OutScale значение ParticleModule->Scale.Distribution
911 Записывает в bOutInWorldSpace значение ParticleModule->bInWorldSpace
912 Записывает в bOutApplyOwnerScale значение ParticleModule->bApplyOwnerScale
```

<a id="sym-361296"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleOrientationAxisLockProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 915 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleOrientationAxisLockProps(UParticleModuleOrientationAxisLock * ParticleModule,TEnumAsByte<EParticleAxisLock> & OutLockAxisFlags)
```

Выполняет присваивание OutLockAxisFlags из ParticleModule->LockAxisFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 915–918

```
917 Записывает в OutLockAxisFlags значение ParticleModule->LockAxisFlags
```

<a id="sym-361297"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 920 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationProps(UParticleModuleMeshRotation * ParticleModule,UDistribution * & OutStartRotation,bool & bOutInheritParentRotation)
```

AST · строки 920–924

```
922 Записывает в OutStartRotation значение ParticleModule->StartRotation.Distribution
923 Записывает в bOutInheritParentRotation значение ParticleModule->bInheritParent
```

<a id="sym-361298"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleCollisionProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 926 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleCollisionProps(UParticleModuleCollision * ParticleModule,UDistribution * & OutDampingFactor,UDistribution * & OutDampingFactorRotation,UDistribution * & OutMaxCollisions,TEnumAsByte<EParticleCollisionComplete> & OutCollisionCompleteOption,TArray<TEnumAsByte<EObjectTypeQuery>> & OutCollisionTypes,bool & bOutApplyPhysics,bool & bOutIgnoreTriggerVolumes,UDistribution * & OutParticleMass,float & OutDirScalar,bool & bOutPawnsDoNotDecrementCount,bool & bOutOnlyVerticalNormalsDecrementCount,float & OutVerticalFudgeFactor,UDistribution * & OutDelayAmount,bool & bOutDropDetail,bool & bOutCollideOnlyIfVisible,bool & bOutIgnoreSourceActor,float & OutMaxCollisionDistance)
```

AST · строки 926–963

```
946 Записывает в OutDampingFactor значение ParticleModule->DampingFactor.Distribution
947 Записывает в OutDampingFactorRotation значение ParticleModule->DampingFactorRotation.Distribution
948 Записывает в OutMaxCollisions значение ParticleModule->MaxCollisions.Distribution
949 Записывает в OutCollisionCompleteOption значение ParticleModule->CollisionCompletionOption
950 Записывает в OutCollisionTypes значение ParticleModule->CollisionTypes
951 Записывает в bOutApplyPhysics значение ParticleModule->bApplyPhysics
952 Записывает в bOutIgnoreTriggerVolumes значение ParticleModule->bIgnoreTriggerVolumes
953 Записывает в OutParticleMass значение ParticleModule->ParticleMass.Distribution
954 Записывает в OutDirScalar значение ParticleModule->DirScalar
955 Записывает в bOutPawnsDoNotDecrementCount значение ParticleModule->bPawnsDoNotDecrementCount
956 Записывает в bOutOnlyVerticalNormalsDecrementCount значение ParticleModule->bOnlyVerticalNormalsDecrementCount
957 Записывает в OutVerticalFudgeFactor значение ParticleModule->VerticalFudgeFactor
958 Записывает в OutDelayAmount значение ParticleModule->DelayAmount.Distribution
959 Записывает в bOutDropDetail значение false
960 Записывает в bOutCollideOnlyIfVisible значение ParticleModule->bCollideOnlyIfVisible
961 Записывает в bOutIgnoreSourceActor значение ParticleModule->bIgnoreSourceActor
962 Записывает в OutMaxCollisionDistance значение ParticleModule->MaxCollisionDistance
```

<a id="sym-361299"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSizeScaleProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 965 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSizeScaleProps(UParticleModuleSizeScale * ParticleModule,UDistribution * & OutSizeScale)
```

Выполняет присваивание OutSizeScale из ParticleModule->SizeScale.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 965–968

```
967 Записывает в OutSizeScale значение ParticleModule->SizeScale.Distribution
```

<a id="sym-361300"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSizeScaleBySpeedProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 970 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSizeScaleBySpeedProps(UParticleModuleSizeScaleBySpeed * ParticleModule,FVector2D & OutSpeedScale,FVector2D & OutMaxScale)
```

AST · строки 970–974

```
972 Записывает в OutSpeedScale значение ParticleModule->SpeedScale
973 Записывает в OutMaxScale значение ParticleModule->MaxScale
```

<a id="sym-361301"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVectorFieldLocalProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 976 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVectorFieldLocalProps(UParticleModuleVectorFieldLocal * ParticleModule,UVectorField * OutVectorField,FVector & OutRelativeTranslation,FRotator & OutRelativeRotation,FVector & OutRelativeScale3D,float & OutIntensity,float & OutTightness,bool & bOutIgnoreComponentTransform,bool & bOutTileX,bool & bOutTileY,bool & bOutTileZ,bool & bOutUseFixDT)
```

AST · строки 976–1001

```
990 Записывает в OutVectorField значение ParticleModule->VectorField
991 Записывает в OutRelativeTranslation значение ParticleModule->RelativeTranslation
992 Записывает в OutRelativeRotation значение ParticleModule->RelativeRotation
993 Записывает в OutRelativeScale3D значение ParticleModule->RelativeScale3D
994 Записывает в OutIntensity значение ParticleModule->Intensity
995 Записывает в OutTightness значение ParticleModule->Tightness
996 Записывает в bOutIgnoreComponentTransform значение ParticleModule->bIgnoreComponentTransform
997 Записывает в bOutTileX значение ParticleModule->bTileX
998 Записывает в bOutTileY значение ParticleModule->bTileY
999 Записывает в bOutTileZ значение ParticleModule->bTileZ
1000 Записывает в bOutUseFixDT значение ParticleModule->bUseFixDT
```

<a id="sym-361302"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVectorFieldRotationRateProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1003 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVectorFieldRotationRateProps(UParticleModuleVectorFieldRotationRate * ParticleModule,FVector & OutRotationRate)
```

Выполняет присваивание OutRotationRate из ParticleModule->RotationRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1003–1006

```
1005 Записывает в OutRotationRate значение ParticleModule->RotationRate
```

<a id="sym-361303"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleOrbitProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1008 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleOrbitProps(UParticleModuleOrbit * ParticleModule,TEnumAsByte<enum EOrbitChainMode> & OutChainMode,UDistribution * & OutOffsetAmount,FOrbitOptionsBP & OutOffsetOptions,UDistribution * & OutRotationAmount,FOrbitOptionsBP & OutRotationOptions,UDistribution * & OutRotationRateAmount,FOrbitOptionsBP & OutRotationRateOptions)
```

AST · строки 1008–1025

```
1018 Записывает в OutChainMode значение ParticleModule->ChainMode
1019 Записывает в OutOffsetAmount значение ParticleModule->OffsetAmount.Distribution
1020 Записывает в OutOffsetOptions значение ParticleModule->OffsetOptions
1021 Записывает в OutRotationAmount значение ParticleModule->RotationAmount.Distribution
1022 Записывает в OutRotationOptions значение ParticleModule->RotationOptions
1023 Записывает в OutRotationRateAmount значение ParticleModule->RotationRateAmount.Distribution
1024 Записывает в OutRotationRateOptions значение ParticleModule->RotationRateOptions
```

<a id="sym-361304"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSizeMultiplyLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1027 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSizeMultiplyLifeProps(UParticleModuleSizeMultiplyLife * ParticleModule,UDistribution * & OutLifeMultiplier,bool & OutMultiplyX,bool & OutMultiplyY,bool & OutMultiplyZ)
```

AST · строки 1027–1038

```
1034 Записывает в OutLifeMultiplier значение ParticleModule->LifeMultiplier.Distribution
1035 Записывает в OutMultiplyX значение ParticleModule->MultiplyX
1036 Записывает в OutMultiplyY значение ParticleModule->MultiplyY
1037 Записывает в OutMultiplyZ значение ParticleModule->MultiplyZ
```

<a id="sym-361305"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleColorScaleOverLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1040 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleColorScaleOverLifeProps(UParticleModuleColorScaleOverLife * ParticleModule,UDistribution * & OutColorScaleOverLife,UDistribution * & OutAlphaScaleOverLife,bool & bOutEmitterTime)
```

AST · строки 1040–1049

```
1046 Записывает в OutColorScaleOverLife значение ParticleModule->ColorScaleOverLife.Distribution
1047 Записывает в OutAlphaScaleOverLife значение ParticleModule->AlphaScaleOverLife.Distribution
1048 Записывает в bOutEmitterTime значение ParticleModule->bEmitterTime
```

<a id="sym-361306"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRotationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1051 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRotationProps(UParticleModuleRotation * ParticleModule,UDistribution * & OutStartRotation)
```

Выполняет присваивание OutStartRotation из ParticleModule->StartRotation.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1051–1054

```
1053 Записывает в OutStartRotation значение ParticleModule->StartRotation.Distribution
```

<a id="sym-361307"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRotationRateProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1056 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRotationRateProps(UParticleModuleRotationRate * ParticleModule,UDistribution * & OutStartRotationRate)
```

Выполняет присваивание OutStartRotationRate из ParticleModule->StartRotationRate.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1056–1059

```
1058 Записывает в OutStartRotationRate значение ParticleModule->StartRotationRate.Distribution
```

<a id="sym-361308"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRotationRateMultiplyLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1061 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRotationRateMultiplyLifeProps(UParticleModuleRotationRateMultiplyLife * ParticleModule,UDistribution * & OutLifeMultiplier)
```

Выполняет присваивание OutLifeMultiplier из ParticleModule->LifeMultiplier.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1061–1064

```
1063 Записывает в OutLifeMultiplier значение ParticleModule->LifeMultiplier.Distribution
```

<a id="sym-361309"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1066 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateProps(UParticleModuleMeshRotationRate * ParticleModule,UDistribution * & OutStartRotationRate)
```

Выполняет присваивание OutStartRotationRate из ParticleModule->StartRotationRate.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1066–1069

```
1068 Записывает в OutStartRotationRate значение ParticleModule->StartRotationRate.Distribution
```

<a id="sym-361310"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRotationOverLifetimeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1071 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRotationOverLifetimeProps(UParticleModuleRotationOverLifetime * ParticleModule,UDistribution * & OutRotationOverLife,bool & bOutScale)
```

AST · строки 1071–1075

```
1073 Записывает в OutRotationOverLife значение ParticleModule->RotationOverLife.Distribution
1074 Записывает в bOutScale значение ParticleModule->Scale
```

<a id="sym-361311"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateMultiplyLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1077 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateMultiplyLifeProps(UParticleModuleMeshRotationRateMultiplyLife * ParticleModule,UDistribution * & OutLifeMultiplier)
```

Выполняет присваивание OutLifeMultiplier из ParticleModule->LifeMultiplier.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1077–1080

```
1079 Записывает в OutLifeMultiplier значение ParticleModule->LifeMultiplier.Distribution
```

<a id="sym-361312"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateOverLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1082 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateOverLifeProps(UParticleModuleMeshRotationRateOverLife * ParticleModule,UDistribution * & OutRotRate,bool & bOutScaleRotRate)
```

AST · строки 1082–1086

```
1084 Записывает в OutRotRate значение ParticleModule->RotRate.Distribution
1085 Записывает в bOutScaleRotRate значение ParticleModule->bScaleRotRate
```

<a id="sym-361313"></a>

## UFXConverterUtilitiesLibrary::GetParticleModulePivotOffsetProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1088 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModulePivotOffsetProps(UParticleModulePivotOffset * ParticleModule,FVector2D & OutPivotOffset)
```

Выполняет присваивание OutPivotOffset из ParticleModule->PivotOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1088–1091

```
1090 Записывает в OutPivotOffset значение ParticleModule->PivotOffset
```

<a id="sym-361314"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSubUVProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1093 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSubUVProps(UParticleModuleSubUV * ParticleModule,USubUVAnimation * & OutAnimation,UDistribution * & OutSubImageIndex,bool & bOutUseRealTime)
```

AST · строки 1093–1102

```
1099 Записывает в OutAnimation значение ParticleModule->Animation
1100 Записывает в OutSubImageIndex значение ParticleModule->SubImageIndex.Distribution
1101 Записывает в bOutUseRealTime значение ParticleModule->bUseRealTime
```

<a id="sym-361315"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleCameraOffsetProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1104 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleCameraOffsetProps(UParticleModuleCameraOffset * ParticleModule,UDistribution * & OutCameraOffset,bool & bOutSpawnTimeOnly,TEnumAsByte<EParticleCameraOffsetUpdateMethod> & OutUpdateMethod)
```

AST · строки 1104–1113

```
1110 Записывает в OutCameraOffset значение ParticleModule->CameraOffset.Distribution
1111 Записывает в bOutSpawnTimeOnly значение ParticleModule->bSpawnTimeOnly
1112 Записывает в OutUpdateMethod значение ParticleModule->UpdateMethod
```

<a id="sym-361316"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSubUVMovieProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1115 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSubUVMovieProps(UParticleModuleSubUVMovie * ParticleModule,bool & bOutUseEmitterTime,UDistribution * & OutFrameRate,int32 & OutStartingFrame)
```

AST · строки 1115–1124

```
1121 Записывает в bOutUseEmitterTime значение ParticleModule->bUseEmitterTime
1122 Записывает в OutFrameRate значение ParticleModule->FrameRate.Distribution
1123 Записывает в OutStartingFrame значение ParticleModule->StartingFrame
```

<a id="sym-361317"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleParameterDynamicProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1126 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleParameterDynamicProps(UParticleModuleParameterDynamic * ParticleModule,TArray<FEmitterDynamicParameterBP> & OutDynamicParams,bool & bOutUsesVelocity)
```

AST · строки 1126–1134

```
1128 Вызывает OutDynamicParams.Reserve(ParticleModule->DynamicParams.Num())
1129 Перебор — for (const FEmitterDynamicParameter& DynamicParam : ParticleModule->DynamicParams)
1131   Вызывает OutDynamicParams.Add(DynamicParam)
1133 Записывает в bOutUsesVelocity значение ParticleModule->bUsesVelocity
```

<a id="sym-361318"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationDragProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1136 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationDragProps(UParticleModuleAccelerationDrag * ParticleModule,UDistribution * & OutDragCoefficientRaw)
```

Выполняет присваивание OutDragCoefficientRaw из ParticleModule->DragCoefficientRaw.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1136–1139

```
1138 Записывает в OutDragCoefficientRaw значение ParticleModule->DragCoefficientRaw.Distribution
```

<a id="sym-361319"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationDragScaleOverLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1141 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationDragScaleOverLifeProps(UParticleModuleAccelerationDragScaleOverLife * ParticleModule,UDistribution * & OutDragScaleRaw)
```

Выполняет присваивание OutDragScaleRaw из ParticleModule->DragScaleRaw.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1141–1144

```
1143 Записывает в OutDragScaleRaw значение ParticleModule->DragScaleRaw.Distribution
```

<a id="sym-361320"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1146 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationProps(UParticleModuleAcceleration * ParticleModule,UDistribution * & OutAcceleration,bool & bOutApplyOwnerScale)
```

AST · строки 1146–1150

```
1148 Записывает в OutAcceleration значение ParticleModule->Acceleration.Distribution
1149 Записывает в bOutApplyOwnerScale значение ParticleModule->bApplyOwnerScale
```

<a id="sym-361321"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationOverLifetimeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1152 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationOverLifetimeProps(UParticleModuleAccelerationOverLifetime * ParticleModule,UDistribution * & OutAccelOverLife)
```

Выполняет присваивание OutAccelOverLife из ParticleModule->AccelOverLife.Distribution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1152–1155

```
1154 Записывает в OutAccelOverLife значение ParticleModule->AccelOverLife.Distribution
```

<a id="sym-361322"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTrailSourceProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1157 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTrailSourceProps(UParticleModuleTrailSource * ParticleModule,TEnumAsByte<ETrail2SourceMethod> & OutSourceMethod,FName & OutSourceName,UDistribution * & OutSourceStrength,bool & bOutLockSourceStrength,int32 & OutSourceOffsetCount,TArray<FVector> & OutSourceOffsetDefaults,TEnumAsByte<EParticleSourceSelectionMethod> & OutSelectionMethod,bool & bOutInheritRotation)
```

AST · строки 1157–1176

```
1168 Записывает в OutSourceMethod значение ParticleModule->SourceMethod
1169 Записывает в OutSourceName значение ParticleModule->SourceName
1170 Записывает в OutSourceStrength значение ParticleModule->SourceStrength.Distribution
1171 Записывает в bOutLockSourceStrength значение ParticleModule->bLockSourceStength
1172 Записывает в OutSourceOffsetCount значение ParticleModule->SourceOffsetCount
1173 Записывает в OutSourceOffsetDefaults значение ParticleModule->SourceOffsetDefaults
1174 Записывает в OutSelectionMethod значение ParticleModule->SelectionMethod
1175 Записывает в bOutInheritRotation значение ParticleModule->bInheritRotation
```

<a id="sym-361323"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAttractorParticleProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1178 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAttractorParticleProps(UParticleModuleAttractorParticle * ParticleModule,FName & OutEmitterName,UDistribution * & OutRange,bool & bOutStrengthByDistance,UDistribution * & OutStrength,bool & bOutAffectBaseVelocity,TEnumAsByte<EAttractorParticleSelectionMethod> & OutSelectionMethod,bool & bOutRenewSource,bool & bOutInheritSourceVelocity)
```

AST · строки 1178–1197

```
1189 Записывает в OutEmitterName значение ParticleModule->EmitterName
1190 Записывает в OutRange значение ParticleModule->Range.Distribution
1191 Записывает в bOutStrengthByDistance значение ParticleModule->bStrengthByDistance
1192 Записывает в OutStrength значение ParticleModule->Strength.Distribution
1193 Записывает в bOutAffectBaseVelocity значение ParticleModule->bAffectBaseVelocity
1194 Записывает в OutSelectionMethod значение ParticleModule->SelectionMethod
1195 Записывает в bOutRenewSource значение ParticleModule->bRenewSource
1196 Записывает в bOutInheritSourceVelocity значение ParticleModule->bInheritSourceVel
```

<a id="sym-361324"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAttractorPointProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1199 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAttractorPointProps(UParticleModuleAttractorPoint * ParticleModule,UDistribution * & OutPosition,UDistribution * & OutRange,UDistribution * & OutStrength,bool & boutStrengthByDistance,bool & bOutAffectsBaseVelocity,bool & bOutOverrideVelocity,bool & bOutUseWorldSpacePosition,bool & bOutPositiveX,bool & bOutPositiveY,bool & bOutPositiveZ,bool & bOutNegativeX,bool & bOutNegativeY,bool & bOutNegativeZ)
```

AST · строки 1199–1228

```
1215 Записывает в OutPosition значение ParticleModule->Position.Distribution
1216 Записывает в OutRange значение ParticleModule->Range.Distribution
1217 Записывает в OutStrength значение ParticleModule->Strength.Distribution
1218 Записывает в boutStrengthByDistance значение ParticleModule->StrengthByDistance
1219 Записывает в bOutAffectsBaseVelocity значение ParticleModule->bAffectBaseVelocity
1220 Записывает в bOutOverrideVelocity значение ParticleModule->bOverrideVelocity
1221 Записывает в bOutUseWorldSpacePosition значение ParticleModule->bUseWorldSpacePosition
1222 Записывает в bOutPositiveX значение ParticleModule->Positive_X
1223 Записывает в bOutPositiveY значение ParticleModule->Positive_Y
1224 Записывает в bOutPositiveZ значение ParticleModule->Positive_Z
1225 Записывает в bOutNegativeX значение ParticleModule->Negative_X
1226 Записывает в bOutNegativeY значение ParticleModule->Negative_Y
1227 Записывает в bOutNegativeZ значение ParticleModule->Negative_Z
```

<a id="sym-361325"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAttractorLineProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1230 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAttractorLineProps(UParticleModuleAttractorLine * ParticleModule,FVector & OutStartPoint,FVector & OutEndPoint,UDistribution * & OutRange,UDistribution * & OutStrength)
```

AST · строки 1230–1241

```
1237 Записывает в OutStartPoint значение ParticleModule->EndPoint0
1238 Записывает в OutEndPoint значение ParticleModule->EndPoint1
1239 Записывает в OutRange значение ParticleModule->Range.Distribution
1240 Записывает в OutStrength значение ParticleModule->Strength.Distribution
```

<a id="sym-361326"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationDirectProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1243 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationDirectProps(UParticleModuleLocationDirect * ParticleModule,UDistribution * & OutLocation,UDistribution * & OutLocationOffset,UDistribution * & OutScaleFactor)
```

AST · строки 1243–1252

```
1249 Записывает в OutLocation значение ParticleModule->Location.Distribution
1250 Записывает в OutLocationOffset значение ParticleModule->LocationOffset.Distribution
1251 Записывает в OutScaleFactor значение ParticleModule->ScaleFactor.Distribution
```

<a id="sym-361327"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1254 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationProps(UParticleModuleLocation * ParticleModule,UDistribution * & OutStartLocation,float & OutDistributeOverNPoints,float & OutDistributeThreshold)
```

AST · строки 1254–1263

```
1260 Записывает в OutStartLocation значение ParticleModule->StartLocation.Distribution
1261 Записывает в OutDistributeOverNPoints значение ParticleModule->DistributeOverNPoints
1262 Записывает в OutDistributeThreshold значение ParticleModule->DistributeThreshold
```

<a id="sym-361328"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationBoneSocketProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1265 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationBoneSocketProps(UParticleModuleLocationBoneSocket * ParticleModule,TEnumAsByte<ELocationBoneSocketSource> & OutSourceType,FVector & OutUniversalOffset,TArray<FLocationBoneSocketInfoBP> & OutSourceLocations,TEnumAsByte<ELocationBoneSocketSelectionMethod> & OutSelectionMethod,bool & bOutUpdatePositionEachFrame,bool & bOutOrientMeshEmitters,bool & bOutInheritBoneVelocity,float & OutInheritVelocityScale,FName & OutSkelMeshActorParamName,int32 & OutNumPreSelectedIndices,USkeletalMesh * & OutEditorSkelMesh)
```

AST · строки 1265–1293

```
1279 Записывает в OutSourceType значение ParticleModule->SourceType
1280 Записывает в OutUniversalOffset значение ParticleModule->UniversalOffset
1281 Перебор — for (const FLocationBoneSocketInfo& SourceLocation : ParticleModule->SourceLocations)
1283   Вызывает OutSourceLocations.Emplace(FLocationBoneSocketInfoBP(SourceLocation))
1285 Записывает в OutSelectionMethod значение ParticleModule->SelectionMethod
1286 Записывает в bOutUpdatePositionEachFrame значение ParticleModule->bUpdatePositionEachFrame
1287 Записывает в bOutOrientMeshEmitters значение ParticleModule->bOrientMeshEmitters
1288 Записывает в bOutInheritBoneVelocity значение ParticleModule->bInheritBoneVelocity
1289 Записывает в OutInheritVelocityScale значение ParticleModule->InheritVelocityScale
1290 Записывает в OutSkelMeshActorParamName значение ParticleModule->SkelMeshActorParamName
1291 Записывает в OutNumPreSelectedIndices значение ParticleModule->NumPreSelectedIndices
1292 Записывает в OutEditorSkelMesh значение ParticleModule->EditorSkelMesh
```

<a id="sym-361329"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationWorldOffsetProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1295 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationWorldOffsetProps(UParticleModuleLocationWorldOffset * ParticleModule,UDistribution * & OutStartLocation,float & OutDistributeOverNPoints,float & OutDistributeThreshold)
```

Передаёт управление GetParticleModuleLocationProps с аргументами ParticleModule , OutStartLocation , OutDistributeOverNPoints , OutDistributeThreshold. Сам вызов записан как отдельная инструкция.

AST · строки 1295–1306

```
1302 Вызывает GetParticleModuleLocationProps(ParticleModule , OutStartLocation , OutDistributeOverNPoints , OutDistributeThreshold)
```

<a id="sym-361330"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationSkelVertSurfaceProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1308 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationSkelVertSurfaceProps(UParticleModuleLocationSkelVertSurface * ParticleModule,TEnumAsByte<enum ELocationSkelVertSurfaceSource> & OutSourceType,FVector & OutUniversalOffset,bool & bOutUpdatePositionEachFrame,bool & bOutOrientMeshEmitters,bool & bOutInheritBoneVelocity,float & OutInheritVelocityScale,FName & OutSkelMeshActorParamName,USkeletalMesh * & OutEditorSkelMesh,TArray<FName> & OutValidAssociatedBones,bool & bOutEnforceNormalCheck,FVector & OutNormalToCompare,float & OutNormalCheckToleranceDegrees,float & OutNormalCheckTolerance,TArray<int32> & OutValidMaterialIndices,bool & bOutInheritVertexColor,bool & bOutInheritUV,int32 & OutInheritUVChannel)
```

AST · строки 1308–1345

```
1328 Записывает в OutSourceType значение ParticleModule->SourceType
1329 Записывает в OutUniversalOffset значение ParticleModule->UniversalOffset
1330 Записывает в bOutUpdatePositionEachFrame значение ParticleModule->bUpdatePositionEachFrame
1331 Записывает в bOutOrientMeshEmitters значение ParticleModule->bOrientMeshEmitters
1332 Записывает в bOutInheritBoneVelocity значение ParticleModule->bInheritBoneVelocity
1333 Записывает в OutInheritVelocityScale значение ParticleModule->InheritVelocityScale
1334 Записывает в OutSkelMeshActorParamName значение ParticleModule->SkelMeshActorParamName
1335 Записывает в OutEditorSkelMesh значение ParticleModule->EditorSkelMesh
1336 Записывает в OutValidAssociatedBones значение ParticleModule->ValidAssociatedBones
1337 Записывает в bOutEnforceNormalCheck значение ParticleModule->bEnforceNormalCheck
1338 Записывает в OutNormalToCompare значение ParticleModule->NormalToCompare
1339 Записывает в OutNormalCheckToleranceDegrees значение ParticleModule->NormalCheckToleranceDegrees
1340 Записывает в OutNormalCheckTolerance значение ParticleModule->NormalCheckTolerance
1341 Записывает в OutValidMaterialIndices значение ParticleModule->ValidMaterialIndices
1342 Записывает в bOutInheritVertexColor значение ParticleModule->bInheritVertexColor
1343 Записывает в bOutInheritUV значение ParticleModule->bInheritUV
1344 Записывает в OutInheritUVChannel значение (int32)ParticleModule->InheritUVChannel
```

<a id="sym-361331"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleKillBoxProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1347 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleKillBoxProps(UParticleModuleKillBox * ParticleModule,UDistribution * & OutLowerLeftCorner,UDistribution * & OutUpperRightCorner,bool & bOutWorldSpaceCoords,bool & bOutKillInside,bool & bOutAxisAlignedAndFixedSize)
```

AST · строки 1347–1360

```
1355 Записывает в OutLowerLeftCorner значение ParticleModule->LowerLeftCorner.Distribution
1356 Записывает в OutUpperRightCorner значение ParticleModule->UpperRightCorner.Distribution
1357 Записывает в bOutWorldSpaceCoords значение ParticleModule->bAbsolute
1358 Записывает в bOutKillInside значение ParticleModule->bKillInside
1359 Записывает в bOutAxisAlignedAndFixedSize значение ParticleModule->bAxisAlignedAndFixedSize
```

<a id="sym-361332"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLightProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1362 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLightProps(UParticleModuleLight * ParticleModule,bool & bOutUseInverseSquaredFalloff,bool & bOutAffectsTranslucency,bool & bOutPreviewLightRadius,float & OutSpawnFraction,UDistribution * & OutColorScaleOverLife,UDistribution * & OutBrightnessOverLife,UDistribution * & OutRadiusScale,UDistribution * & OutLightExponent,FLightingChannels & OutLightingChannels,float & OutVolumetricScatteringIntensity,bool & bOutHighQualityLights,bool & bOutShadowCastingLights)
```

AST · строки 1362–1389

```
1377 Записывает в bOutUseInverseSquaredFalloff значение ParticleModule->bUseInverseSquaredFalloff
1378 Записывает в bOutAffectsTranslucency значение ParticleModule->bAffectsTranslucency
1379 Записывает в bOutPreviewLightRadius значение ParticleModule->bPreviewLightRadius
1380 Записывает в OutSpawnFraction значение ParticleModule->SpawnFraction
1381 Записывает в OutColorScaleOverLife значение ParticleModule->ColorScaleOverLife.Distribution
1382 Записывает в OutBrightnessOverLife значение ParticleModule->BrightnessOverLife.Distribution
1383 Записывает в OutRadiusScale значение ParticleModule->RadiusScale.Distribution
1384 Записывает в OutLightExponent значение ParticleModule->LightExponent.Distribution
1385 Записывает в OutLightingChannels значение ParticleModule->LightingChannels
1386 Записывает в OutVolumetricScatteringIntensity значение ParticleModule->VolumetricScatteringIntensity
1387 Записывает в bOutHighQualityLights значение ParticleModule->bHighQualityLights
1388 Записывает в bOutShadowCastingLights значение ParticleModule->bShadowCastingLights
```

<a id="sym-361333"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshMaterialProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1391 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshMaterialProps(UParticleModuleMeshMaterial * ParticleModule,TArray<UMaterialInterface * > & OutMeshMaterials)
```

Выполняет присваивание OutMeshMaterials из ParticleModule->MeshMaterials. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1391–1394

```
1393 Записывает в OutMeshMaterials значение ParticleModule->MeshMaterials
```

<a id="sym-361334"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleBeamSourceProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1396 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleBeamSourceProps(UParticleModuleBeamSource * ParticleModule,UDistribution * & OutSource,bool & bOutSourceAbsolute)
```

AST · строки 1396–1400

```
1398 Записывает в OutSource значение ParticleModule->Source.Distribution
1399 Записывает в bOutSourceAbsolute значение ParticleModule->bSourceAbsolute
```

<a id="sym-361335"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleBeamTargetProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1402 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleBeamTargetProps(UParticleModuleBeamTarget * ParticleModule,UDistribution * & OutTarget,bool & bOutTargetAbsolute)
```

AST · строки 1402–1406

```
1404 Записывает в OutTarget значение ParticleModule->Target.Distribution
1405 Записывает в bOutTargetAbsolute значение ParticleModule->bTargetAbsolute
```

<a id="sym-361336"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleBeamNoiseProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1408 · function

```
void UFXConverterUtilitiesLibrary::GetParticleModuleBeamNoiseProps(UParticleModuleBeamNoise * ParticleModule)
```

AST · строки 1408–1410

```
1409 Пустое тело функции.
```

<a id="sym-361337"></a>

## UFXConverterUtilitiesLibrary::SetMeshRendererMaterialOverridesFromCascade

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1412 · function

```
void UFXConverterUtilitiesLibrary::SetMeshRendererMaterialOverridesFromCascade(UNiagaraMeshRendererProperties * MeshRendererProps,TArray<UMaterialInterface * > MeshMaterials)
```

AST · строки 1412–1419

```
1414 Перебор — for (UMaterialInterface* MeshMaterial : MeshMaterials)
1416   Объявляет — FNiagaraMeshMaterialOverride& MeshMaterialOverride = MeshRendererProps->OverrideMaterials.Add_GetRef(FNiagaraMeshMaterialOverride());
1417   Записывает в MeshMaterialOverride.ExplicitMat значение MeshMaterial
```

<a id="sym-361338"></a>

## UFXConverterUtilitiesLibrary::GetDistributionMinMaxValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1421 · function

```
void UFXConverterUtilitiesLibrary::GetDistributionMinMaxValues(UDistribution * Distribution,bool & bOutSuccess,FVector & OutMinValue,FVector & OutMaxValue)
```

AST · строки 1421–1595

```
1427 Записывает в bOutSuccess значение false
1428 Записывает в OutMinValue значение FVector::ZeroVector
1429 Записывает в OutMaxValue значение FVector::ZeroVector
1431 Если (Distribution == nullptr)
1433   Завершает вызов без значения
1436 Если (Distribution->IsA<UDistributionFloatConstant>())
1438   Объявляет — float DistributionValue = 0.0f;
1439   Вызывает GetFloatDistributionConstValues(static_cast<UDistributionFloatConstant*>(Distribution), DistributionValue)
1440   Записывает в bOutSuccess значение true
1441   Записывает в OutMinValue значение FVector(DistributionValue, 0.0, 0.0)
1442   Записывает в OutMaxValue значение FVector(DistributionValue, 0.0, 0.0)
1443   Завершает вызов без значения
1446 Иначе
1446   Если (Distribution->IsA<UDistributionVectorConstant>())
1448     Объявляет — FVector DistributionValue = FVector(0.0f);
1449     Вызывает GetVectorDistributionConstValues(static_cast<UDistributionVectorConstant*>(Distribution), DistributionValue)
1450     Записывает в bOutSuccess значение true
1451     Записывает в OutMinValue значение DistributionValue
1452     Записывает в OutMaxValue значение DistributionValue
1453     Завершает вызов без значения
1456   Иначе
1456     Если (Distribution->IsA<UDistributionFloatConstantCurve>())
1458       Объявляет — UDistributionFloatConstantCurve* FloatCurveDistribution = static_cast<UDistributionFloatConstantCurve*>(Distribution);
1459       Если (FloatCurveDistribution->ConstantCurve.Points.Num() == 0)
1461         Записывает в bOutSuccess значение false
1462         Завершает вызов без значения
1465       Объявляет — float MinValue = FloatCurveDistribution->ConstantCurve.Points[0].OutVal;
1466       Объявляет — float MaxValue = FloatCurveDistribution->ConstantCurve.Points[0].OutVal;
1468       Если (FloatCurveDistribution->ConstantCurve.Points.Num() > 1)
1470         Цикл — for (int i = 1; i < FloatCurveDistribution->ConstantCurve.Points.Num(); ++i)
1472           Объявляет — const float& OutVal = FloatCurveDistribution->ConstantCurve.Points[i].OutVal;
1473           Записывает в MinValue значение OutVal < MinValue ? OutVal : MinValue
1474           Записывает в MaxValue значение OutVal > MaxValue ? OutVal : MaxValue
1478       Записывает в bOutSuccess значение true
1479       Записывает в OutMinValue значение FVector(MinValue, 0.0, 0.0)
1480       Записывает в OutMaxValue значение FVector(MaxValue, 0.0, 0.0)
1481       Завершает вызов без значения
1484     Иначе
1484       Если (Distribution->IsA<UDistributionVectorConstantCurve>())
1486         Объявляет — UDistributionVectorConstantCurve* VectorCurveDistribution = static_cast<UDistributionVectorConstantCurve*>(Distribution);
1487         Если (VectorCurveDistribution->ConstantCurve.Points.Num() == 0)
1489           Записывает в bOutSuccess значение false
1490           Завершает вызов без значения
1493         Записывает в OutMinValue значение VectorCurveDistribution->ConstantCurve.Points[0].OutVal
1494         Записывает в OutMaxValue значение VectorCurveDistribution->ConstantCurve.Points[0].OutVal
1496         Если (VectorCurveDistribution->ConstantCurve.Points.Num() > 1)
1498           Цикл — for (int i = 1; i < VectorCurveDistribution->ConstantCurve.Points.Num(); ++i)
1500             Объявляет — const FVector& OutVal = VectorCurveDistribution->ConstantCurve.Points[i].OutVal;
1501             Записывает в OutMinValue значение OutVal.ComponentMin(OutMinValue)
1502             Записывает в OutMaxValue значение OutVal.ComponentMax(OutMaxValue)
1506         Записывает в bOutSuccess значение true
1507         Завершает вызов без значения
1510       Иначе
1510         Если (Distribution->IsA<UDistributionFloatUniform>())
1512           Объявляет — float DistributionValueMin = 0.0f;
1513           Объявляет — float DistributionValueMax = 0.0f;
1514           Вызывает GetFloatDistributionUniformValues(static_cast<UDistributionFloatUniform*>(Distribution), DistributionValueMin, DistributionValueMax)
1515           Записывает в bOutSuccess значение true
1516           Записывает в OutMinValue значение FVector(DistributionValueMin, 0.0, 0.0)
1517           Записывает в OutMaxValue значение FVector(DistributionValueMax, 0.0, 0.0)
1518           Завершает вызов без значения
1521         Иначе
1521           Если (Distribution->IsA<UDistributionVectorUniform>())
1523             Вызывает GetVectorDistributionUniformValues(static_cast<UDistributionVectorUniform*>(Distribution), OutMinValue, OutMaxValue)
1524             Записывает в bOutSuccess значение true
1525             Завершает вызов без значения
1528           Иначе
1528             Если (Distribution->IsA<UDistributionFloatUniformCurve>())
1530               Объявляет — UDistributionFloatUniformCurve* FloatCurveDistribution = static_cast<UDistributionFloatUniformCurve*>(Distribution);
1531               Если (FloatCurveDistribution->ConstantCurve.Points.Num() == 0)
1533                 Записывает в bOutSuccess значение false
1534                 Завершает вызов без значения
1537               Объявляет — float MinValue = FloatCurveDistribution->ConstantCurve.Points[0].OutVal.X;
1538               Объявляет — float MaxValue = FloatCurveDistribution->ConstantCurve.Points[0].OutVal.Y;
1540               Если (FloatCurveDistribution->ConstantCurve.Points.Num() > 1)
1542                 Цикл — for (int i = 1; i < FloatCurveDistribution->ConstantCurve.Points.Num(); ++i)
1544                   Объявляет — const FVector2D& OutVal = FloatCurveDistribution->ConstantCurve.Points[i].OutVal;
1545                   Записывает в MinValue значение OutVal.X < MinValue ? OutVal.X : MinValue
1546                   Записывает в MaxValue значение OutVal.Y > MaxValue ? OutVal.Y : MaxValue
1550               Записывает в bOutSuccess значение true
1551               Записывает в OutMinValue значение FVector(MinValue, 0.0, 0.0)
1552               Записывает в OutMaxValue значение FVector(MaxValue, 0.0, 0.0)
1553               Завершает вызов без значения
1556             Иначе
1556               Если (Distribution->IsA<UDistributionVectorUniformCurve>())
1558                 Объявляет — UDistributionVectorUniformCurve* VectorCurveDistribution = static_cast<UDistributionVectorUniformCurve*>(Distribution);
1559                 Если (VectorCurveDistribution->ConstantCurve.Points.Num() == 0)
1561                   Записывает в bOutSuccess значение false
1562                   Завершает вызов без значения
1565                 Записывает в OutMinValue значение VectorCurveDistribution->ConstantCurve.Points[0].OutVal.v1
1566                 Записывает в OutMaxValue значение VectorCurveDistribution->ConstantCurve.Points[0].OutVal.v2
1568                 Если (VectorCurveDistribution->ConstantCurve.Points.Num() > 1)
1570                   Цикл — for (int i = 1; i < VectorCurveDistribution->ConstantCurve.Points.Num(); ++i)
1572                     Объявляет — const FTwoVectors& OutVal = VectorCurveDistribution->ConstantCurve.Points[i].OutVal;
1573                     Записывает в OutMinValue значение OutVal.v1.ComponentMin(OutMinValue)
1574                     Записывает в OutMaxValue значение OutVal.v2.ComponentMax(OutMaxValue)
1578                 Записывает в bOutSuccess значение true
1579                 Завершает вызов без значения
1582               Иначе
1582                 Если (Distribution->IsA<UDistributionFloatParameterBase>())
1584                   Записывает в bOutSuccess значение false
1585                   Завершает вызов без значения
1588                 Иначе
1588                   Если (Distribution->IsA<UDistributionVectorParameterBase>())
1590                     Записывает в bOutSuccess значение false
1591                     Завершает вызов без значения
1594 Записывает в bOutSuccess значение false
```

<a id="sym-361339"></a>

## UFXConverterUtilitiesLibrary::GetDistributionLockedAxes

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1597 · function

```
TArray<TEnumAsByte<EDistributionVectorLockFlags>> UFXConverterUtilitiesLibrary::GetDistributionLockedAxes(UDistribution * Distribution)
```

AST · строки 1597–1624

```
1599 Объявляет — TArray<TEnumAsByte<EDistributionVectorLockFlags>> OutLockAxesFlags;
1600 Если (UDistributionVectorConstant* DistributionVectorConstant = Cast<UDistributionVectorConstant>(Distribution))
1602   Вызывает OutLockAxesFlags.Add(DistributionVectorConstant->LockedAxes)
1604 Иначе
1604   Если (UDistributionVectorUniform* DistributionVectorUniform = Cast<UDistributionVectorUniform>(Distribution))
1606     Вызывает OutLockAxesFlags.Add(DistributionVectorUniform->LockedAxes)
1608   Иначе
1608     Если (UDistributionVectorConstantCurve* DistributionVectorConstantCurve = Cast<UDistributionVectorConstantCurve>(Distribution))
1610       Вызывает OutLockAxesFlags.Add(DistributionVectorConstantCurve->LockedAxes)
1612     Иначе
1612       Если (UDistributionVectorUniformCurve* DistributionVectorUniformCurve = Cast<UDistributionVectorUniformCurve>(Distribution))
1614         Перебор — for (TEnumAsByte<EDistributionVectorLockFlags>& LockedAxis : DistributionVectorUniformCurve->LockedAxes)
1616           Вызывает OutLockAxesFlags.Add(LockedAxis)
1619       Иначе
1621         Вызывает OutLockAxesFlags.Add(EDistributionVectorLockFlags::EDVLF_None)
1623 Возвращает OutLockAxesFlags
```

<a id="sym-361340"></a>

## UFXConverterUtilitiesLibrary::GetDistributionType

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1626 · function

```
void UFXConverterUtilitiesLibrary::GetDistributionType(UDistribution * Distribution,EDistributionType & OutDistributionType,EDistributionValueType & OutCascadeDistributionValueType)
```

AST · строки 1626–1697

```
1631 Записывает в OutDistributionType значение EDistributionType::NONE
1632 Записывает в OutCascadeDistributionValueType значение EDistributionValueType::NONE
1633 Если (Distribution == nullptr)
1635   Завершает вызов без значения
1637 Иначе
1637   Если (Distribution->IsA<UDistributionFloatConstant>())
1639     Записывает в OutDistributionType значение EDistributionType::Const
1640     Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Float
1641     Завершает вызов без значения
1643   Иначе
1643     Если (Distribution->IsA<UDistributionVectorConstant>())
1645       Записывает в OutDistributionType значение EDistributionType::Const
1646       Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Vector
1647       Завершает вызов без значения
1649     Иначе
1649       Если (Distribution->IsA<UDistributionFloatConstantCurve>())
1651         Записывает в OutDistributionType значение EDistributionType::ConstCurve
1652         Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Float
1653         Завершает вызов без значения
1655       Иначе
1655         Если (Distribution->IsA<UDistributionVectorConstantCurve>())
1657           Записывает в OutDistributionType значение EDistributionType::ConstCurve
1658           Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Vector
1659           Завершает вызов без значения
1661         Иначе
1661           Если (Distribution->IsA<UDistributionFloatUniform>())
1663             Записывает в OutDistributionType значение EDistributionType::Uniform
1664             Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Float
1665             Завершает вызов без значения
1667           Иначе
1667             Если (Distribution->IsA<UDistributionVectorUniform>())
1669               Записывает в OutDistributionType значение EDistributionType::Uniform
1670               Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Vector
1671               Завершает вызов без значения
1673             Иначе
1673               Если (Distribution->IsA<UDistributionFloatUniformCurve>())
1675                 Записывает в OutDistributionType значение EDistributionType::UniformCurve
1676                 Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Float
1677                 Завершает вызов без значения
1679               Иначе
1679                 Если (Distribution->IsA<UDistributionVectorUniformCurve>())
1681                   Записывает в OutDistributionType значение EDistributionType::UniformCurve
1682                   Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Vector
1683                   Завершает вызов без значения
1685                 Иначе
1685                   Если (Distribution->IsA<UDistributionFloatParameterBase>())
1687                     Записывает в OutDistributionType значение EDistributionType::Parameter
1688                     Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Float
1689                     Завершает вызов без значения
1691                   Иначе
1691                     Если (Distribution->IsA<UDistributionVectorParameterBase>())
1693                       Записывает в OutDistributionType значение EDistributionType::Parameter
1694                       Записывает в OutCascadeDistributionValueType значение EDistributionValueType::Vector
1695                       Завершает вызов без значения
```

<a id="sym-361341"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionConstValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1699 · function

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionConstValues(UDistributionFloatConstant * Distribution,float & OutConstFloat)
```

AST · строки 1699–1702

```
1701 Записывает в OutConstFloat значение Distribution ? Distribution->GetValue() : 0.0f
```

<a id="sym-361342"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionConstValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1704 · function

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionConstValues(UDistributionVectorConstant * Distribution,FVector & OutConstVector)
```

AST · строки 1704–1707

```
1706 Записывает в OutConstVector значение Distribution ? Distribution->GetValue() : FVector::ZeroVector
```

<a id="sym-361343"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionUniformValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1709 · function

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionUniformValues(UDistributionFloatUniform * Distribution,float & OutMin,float & OutMax)
```

AST · строки 1709–1713

```
1711 Записывает в OutMin значение Distribution ? Distribution->Min : 0.0f
1712 Записывает в OutMax значение Distribution ? Distribution->Max : 0.0f
```

<a id="sym-361344"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionUniformValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1715 · function

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionUniformValues(UDistributionVectorUniform * Distribution,FVector & OutMin,FVector & OutMax)
```

AST · строки 1715–1719

```
1717 Записывает в OutMin значение Distribution ? Distribution->Min : FVector::ZeroVector
1718 Записывает в OutMax значение Distribution ? Distribution->Max : FVector::ZeroVector
```

<a id="sym-361345"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionConstCurveValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1721 · function

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionConstCurveValues(UDistributionFloatConstantCurve * Distribution,FInterpCurveFloat & OutInterpCurveFloat)
```

AST · строки 1721–1727

```
1723 Если (Distribution)
1725   Записывает в OutInterpCurveFloat значение Distribution->ConstantCurve
```

<a id="sym-361346"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionConstCurveValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1729 · function

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionConstCurveValues(UDistributionVectorConstantCurve * Distribution,FInterpCurveVector & OutInterpCurveVector)
```

AST · строки 1729–1735

```
1731 Если (Distribution)
1733   Записывает в OutInterpCurveVector значение Distribution->ConstantCurve
```

<a id="sym-361347"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionUniformCurveValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1737 · function

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionUniformCurveValues(UDistributionFloatUniformCurve * Distribution,FInterpCurveVector2D & OutInterpCurveVector2D)
```

AST · строки 1737–1743

```
1739 Если (Distribution)
1741   Записывает в OutInterpCurveVector2D значение Distribution->ConstantCurve
```

<a id="sym-361348"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionUniformCurveValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1745 · function

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionUniformCurveValues(UDistributionVectorUniformCurve * Distribution,FInterpCurveTwoVectors & OutInterpCurveTwoVectors)
```

AST · строки 1745–1751

```
1747 Если (Distribution)
1749   Записывает в OutInterpCurveTwoVectors значение Distribution->ConstantCurve
```

<a id="sym-361349"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionParameterValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1753 · function

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionParameterValues(UDistributionFloatParameterBase * Distribution,FName & OutParameterName,float & OutMinInput,float & OutMaxInput,float & OutMinOutput,float & OutMaxOutput)
```

AST · строки 1753–1771

```
1755 Если (Distribution)
1757   Записывает в OutParameterName значение Distribution->ParameterName
1758   Записывает в OutMinInput значение Distribution->MinInput
1759   Записывает в OutMaxInput значение Distribution->MaxInput
1760   Записывает в OutMinOutput значение Distribution->MinOutput
1761   Записывает в OutMaxOutput значение Distribution->MaxOutput
1763 Иначе
1765   Записывает в OutParameterName значение NAME_None
1766   Записывает в OutMinInput значение 0.0f
1767   Записывает в OutMaxInput значение 0.0f
1768   Записывает в OutMinOutput значение 0.0f
1769   Записывает в OutMaxOutput значение 0.0f
```

<a id="sym-361350"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionParameterValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1773 · function

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionParameterValues(UDistributionVectorParameterBase * Distribution,FName & OutParameterName,FVector & OutMinInput,FVector & OutMaxInput,FVector & OutMinOutput,FVector & OutMaxOutput)
```

AST · строки 1773–1791

```
1775 Если (Distribution)
1777   Записывает в OutParameterName значение Distribution->ParameterName
1778   Записывает в OutMinInput значение Distribution->MinInput
1779   Записывает в OutMaxInput значение Distribution->MaxInput
1780   Записывает в OutMinOutput значение Distribution->MinOutput
1781   Записывает в OutMaxOutput значение Distribution->MaxOutput
1783 Иначе
1785   Записывает в OutParameterName значение NAME_None
1786   Записывает в OutMinInput значение FVector::ZeroVector
1787   Записывает в OutMaxInput значение FVector::ZeroVector
1788   Записывает в OutMinOutput значение FVector::ZeroVector
1789   Записывает в OutMaxOutput значение FVector::ZeroVector
```

<a id="sym-361351"></a>

## UFXConverterUtilitiesLibrary::KeysFromInterpCurveFloat

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1793 · function

```
TArray<FRichCurveKeyBP> UFXConverterUtilitiesLibrary::KeysFromInterpCurveFloat(FInterpCurveFloat Curve)
```

AST · строки 1793–1801

```
1795 Объявляет — TArray<FRichCurveKeyBP> Keys;
1796 Перебор — for (const FInterpCurvePoint<float>& Point : Curve.Points)
1798   Вызывает Keys.Emplace(FRichCurveKey(Point))
1800 Возвращает Keys
```

<a id="sym-361352"></a>

## UFXConverterUtilitiesLibrary::KeysFromInterpCurveVector

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1803 · function

```
TArray<FRichCurveKeyBP> UFXConverterUtilitiesLibrary::KeysFromInterpCurveVector(FInterpCurveVector Curve,int32 ComponentIdx)
```

AST · строки 1803–1811

```
1805 Объявляет — TArray<FRichCurveKeyBP> Keys;
1806 Перебор — for (const FInterpCurvePoint<FVector>& Point : Curve.Points)
1808   Вызывает Keys.Emplace(FRichCurveKey(Point, ComponentIdx))
1810 Возвращает Keys
```

<a id="sym-361353"></a>

## UFXConverterUtilitiesLibrary::KeysFromInterpCurveVector2D

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1813 · function

```
TArray<FRichCurveKeyBP> UFXConverterUtilitiesLibrary::KeysFromInterpCurveVector2D(FInterpCurveVector2D Curve,int32 ComponentIdx)
```

AST · строки 1813–1821

```
1815 Объявляет — TArray<FRichCurveKeyBP> Keys;
1816 Перебор — for (const FInterpCurvePoint<FVector2D>& Point : Curve.Points)
1818   Вызывает Keys.Emplace(FRichCurveKey(Point, ComponentIdx))
1820 Возвращает Keys
```

<a id="sym-361354"></a>

## UFXConverterUtilitiesLibrary::KeysFromInterpCurveTwoVectors

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1823 · function

```
TArray<FRichCurveKeyBP> UFXConverterUtilitiesLibrary::KeysFromInterpCurveTwoVectors(FInterpCurveTwoVectors Curve,int32 ComponentIdx)
```

AST · строки 1823–1831

```
1825 Объявляет — TArray<FRichCurveKeyBP> Keys;
1826 Перебор — for (const FInterpCurvePoint<FTwoVectors>& Point : Curve.Points)
1828   Вызывает Keys.Emplace(FRichCurveKey(Point, ComponentIdx))
1830 Возвращает Keys
```

<a id="sym-361355"></a>

## UNiagaraSystemConversionContext::Cleanup

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1833 · function

```
void UNiagaraSystemConversionContext::Cleanup()
```

AST · строки 1833–1842

```
1835 Цикл — for (auto EmitterConversionContextIt(EmitterNameToConversionContextMap.CreateIterator()); EmitterConversionContextIt; ++EmitterConversionContextIt)
1837   Вызывает EmitterConversionContextIt.Value()->Cleanup()
1840 Записывает в System значение nullptr
1841 Вызывает SystemViewModel.Reset()
```

<a id="sym-361356"></a>

## UNiagaraSystemConversionContext::AddEmptyEmitter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1847 · function

```
UNiagaraEmitterConversionContext * UNiagaraSystemConversionContext::AddEmptyEmitter(FString NewEmitterNameString)
```

AST · строки 1847–1850

```
1849 Возвращает AddTemplateEmitter(NewEmitterNameString, TEXT("/Niagara/DefaultAssets/Templates/CascadeConversion/CompletelyEmpty"))
```

<a id="sym-361357"></a>

## UNiagaraSystemConversionContext::AddTemplateEmitter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1852 · function

```
UNiagaraEmitterConversionContext * UNiagaraSystemConversionContext::AddTemplateEmitter(FString NewEmitterNameString,FString Template)
```

AST · строки 1852–1865

```
1854 Объявляет — FName NewEmitterName = FNiagaraEditorUtilities::GetUniqueObjectName(System, UNiagaraEmitter::StaticClass(), NewEmitterNameString);
1855 Объявляет — UNiagaraEmitter* NewEmitter = CastChecked<UNiagaraEmitter>(StaticLoadObject(UNiagaraEmitter::StaticClass(), nullptr, *Template));
1857 Объявляет — const TSharedPtr<FNiagaraEmitterHandleViewModel>& NewEmitterHandleViewModel = SystemViewModel->AddEmitter(*NewEmitter, NewEmitter->GetExposedVersion().VersionGuid);
1858 Вызывает NewEmitterHandleViewModel->SetName(NewEmitterName)
1859 Записывает в NewEmitterName значение NewEmitterHandleViewModel->GetName()
1861 Объявляет — UNiagaraEmitterConversionContext* EmitterConversionContext = NewObject<UNiagaraEmitterConversionContext>();
1862 Вызывает EmitterConversionContext->Init(NewEmitterHandleViewModel->GetEmitterHandle()->GetInstance(), NewEmitterHandleViewModel)
1863 Вызывает EmitterNameToConversionContextMap.Add(NewEmitterName, EmitterConversionContext)
1864 Возвращает EmitterConversionContext
```

<a id="sym-361358"></a>

## UNiagaraSystemConversionContext::SetWarmupTime

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1867 · function

```
void UNiagaraSystemConversionContext::SetWarmupTime(float InWarmupTime)
```

Передаёт управление this->System->SetWarmupTime с аргументами InWarmupTime. Сам вызов записан как отдельная инструкция.

AST · строки 1867–1870

```
1869 Вызывает this->System->SetWarmupTime(InWarmupTime)
```

<a id="sym-361359"></a>

## UNiagaraSystemConversionContext::SetWarmupTickDelta

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1872 · function

```
void UNiagaraSystemConversionContext::SetWarmupTickDelta(float InWarmupTickDelta)
```

Передаёт управление this->System->SetWarmupTickDelta с аргументами InWarmupTickDelta. Сам вызов записан как отдельная инструкция.

AST · строки 1872–1875

```
1874 Вызывает this->System->SetWarmupTickDelta(InWarmupTickDelta)
```

<a id="sym-361360"></a>

## UNiagaraSystemConversionContext::Finalize

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1877 · function

```
void UNiagaraSystemConversionContext::Finalize()
```

AST · строки 1877–1892

```
1880 Цикл — for (auto EmitterConversionContextIt(EmitterNameToConversionContextMap.CreateIterator()); EmitterConversionContextIt; ++EmitterConversionContextIt)
1882   Вызывает EmitterConversionContextIt.Value()->InternalFinalizeEvents(this)
1884 Вызывает SystemViewModel->GetSystemStackViewModel()->GetRootEntry()->RefreshChildren()
1886 Цикл — for (auto EmitterConversionContextIt(EmitterNameToConversionContextMap.CreateIterator()); EmitterConversionContextIt; ++EmitterConversionContextIt)
1888   Вызывает EmitterConversionContextIt.Value()->InternalFinalizeStackEntryAddActions()
1891 Вызывает System->RequestCompile(false)
```

<a id="sym-361361"></a>

## UNiagaraSystemConversionContext::FindEmitterConversionContextByName

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1894 · function

```
UNiagaraEmitterConversionContext * UNiagaraSystemConversionContext::FindEmitterConversionContextByName(const FName & EmitterName)
```

AST · строки 1894–1898

```
1896 Объявляет — TObjectPtr<UNiagaraEmitterConversionContext>* FoundContext = EmitterNameToConversionContextMap.Find(EmitterName);
1897 Возвращает FoundContext ? FoundContext->Get() : nullptr
```

<a id="sym-361362"></a>

## UNiagaraEmitterConversionContext::Cleanup

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1900 · function

```
void UNiagaraEmitterConversionContext::Cleanup()
```

AST · строки 1900–1906

```
1902 Записывает в Emitter значение FVersionedNiagaraEmitter()
1903 Вызывает EmitterHandleViewModel.Reset()
1904 Вызывает StackEntryAddActions.Empty()
1905 Вызывает RendererNameToStagedRendererPropertiesMap.Empty()
```

<a id="sym-361363"></a>

## UNiagaraEmitterConversionContext::FindOrAddModuleScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1911 · function

```
UNiagaraScriptConversionContext * UNiagaraEmitterConversionContext::FindOrAddModuleScript(FString ScriptNameString,FCreateScriptContextArgs CreateScriptContextArgs,EScriptExecutionCategory ModuleScriptExecutionCategory)
```

AST · строки 1911–1914

```
1913 Возвращает PrivateFindOrAddModuleScript(ScriptNameString, CreateScriptContextArgs, FStackEntryID(ModuleScriptExecutionCategory))
```

<a id="sym-361364"></a>

## UNiagaraEmitterConversionContext::FindOrAddModuleEventScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1916 · function

```
UNiagaraScriptConversionContext * UNiagaraEmitterConversionContext::FindOrAddModuleEventScript(FString ScriptNameString,FCreateScriptContextArgs CreateScriptContextArgs,FNiagaraEventHandlerAddAction EventHandlerAddAction)
```

AST · строки 1916–1919

```
1918 Возвращает PrivateFindOrAddModuleScript(ScriptNameString, CreateScriptContextArgs, FStackEntryID(EventHandlerAddAction))
```

<a id="sym-361365"></a>

## UNiagaraEmitterConversionContext::PrivateFindOrAddModuleScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1921 · function

```
UNiagaraScriptConversionContext * UNiagaraEmitterConversionContext::PrivateFindOrAddModuleScript(const FString & ScriptNameString,const FCreateScriptContextArgs & CreateScriptContextArgs,const FStackEntryID & StackEntryID)
```

AST · строки 1921–1933

```
1923 Объявляет — const FName ScriptName = FName(ScriptNameString);
1924 Объявляет — FStackEntryAddAction* StackEntryAddAction = StackEntryAddActions.FindByPredicate([&ScriptName](const FStackEntryAddAction& AddAction) {return AddAction.Mode == EStackEntryAddActionMode::Module && AddAction.ModuleName == ScriptName; });
1925 Если (StackEntryAddAction != nullptr)
1927   Возвращает StackEntryAddAction->ScriptConversionContext
1930 Объявляет — UNiagaraScriptConversionContext* ScriptContext = UFXConverterUtilitiesLibrary::CreateScriptContext(CreateScriptContextArgs);
1931 Вызывает StackEntryAddActions.Emplace(ScriptContext, StackEntryID, ScriptName)
1932 Возвращает ScriptContext
```

<a id="sym-361366"></a>

## UNiagaraEmitterConversionContext::PrivateFindOrAddModuleScript::__anond19a2cad0102

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1924 · function

```
UNiagaraEmitterConversionContext::PrivateFindOrAddModuleScript::__anond19a2cad0102(const FStackEntryAddAction& AddAction)
```

Лямбда AST · строки 1924–1924

```
1924 Захват лямбды — [&ScriptName]
1924 Возвращает AddAction.Mode == EStackEntryAddActionMode::Module && AddAction.ModuleName == ScriptName
```

<a id="sym-361367"></a>

## UNiagaraEmitterConversionContext::RemoveModuleScriptsForAssets

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1935 · function

```
void UNiagaraEmitterConversionContext::RemoveModuleScriptsForAssets(TArray<FAssetData> ScriptsToRemove)
```

AST · строки 1935–1954

```
1937 Объявляет — TArray<FString> ScriptPathsToRemove;
1938 Перебор — for (const FAssetData& AssetData : ScriptsToRemove)
1940   Вызывает ScriptPathsToRemove.Add(AssetData.PackagePath.ToString())
1943 Цикл — for (int i = StackEntryAddActions.Num(); i > 0; --i)
1945   Если (StackEntryAddActions[i].Mode == EStackEntryAddActionMode::Module)
1947     Объявляет — const FString& ScriptPathNameString = StackEntryAddActions[i].ScriptConversionContext->GetScript()->GetPathName();
1948     Если (ScriptPathsToRemove.Contains(ScriptPathNameString))
1950       Вызывает StackEntryAddActions.RemoveAt(i)
```

<a id="sym-361368"></a>

## UNiagaraEmitterConversionContext::FindModuleScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1956 · function

```
UNiagaraScriptConversionContext * UNiagaraEmitterConversionContext::FindModuleScript(FString ScriptNameString)
```

AST · строки 1956–1965

```
1958 Объявляет — const FName ScriptName = FName(ScriptNameString);
1959 Объявляет — FStackEntryAddAction* StackEntryAddAction = StackEntryAddActions.FindByPredicate([&ScriptName](const FStackEntryAddAction& AddAction) {return AddAction.Mode == EStackEntryAddActionMode::Module && AddAction.ModuleName == ScriptName; });
1960 Если (StackEntryAddAction != nullptr)
1962   Возвращает StackEntryAddAction->ScriptConversionContext
1964 Возвращает nullptr
```

<a id="sym-361369"></a>

## UNiagaraEmitterConversionContext::FindModuleScript::__anond19a2cad0202

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1959 · function

```
UNiagaraEmitterConversionContext::FindModuleScript::__anond19a2cad0202(const FStackEntryAddAction& AddAction)
```

Лямбда AST · строки 1959–1959

```
1959 Захват лямбды — [&ScriptName]
1959 Возвращает AddAction.Mode == EStackEntryAddActionMode::Module && AddAction.ModuleName == ScriptName
```

<a id="sym-361370"></a>

## UNiagaraEmitterConversionContext::AddModuleScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1967 · function

```
void UNiagaraEmitterConversionContext::AddModuleScript(FString ScriptNameString,UNiagaraScriptConversionContext * ScriptConversionContext,EScriptExecutionCategory ModuleScriptExecutionCategory)
```

AST · строки 1967–1970

```
1969 Вызывает StackEntryAddActions.Emplace(ScriptConversionContext, FStackEntryID(ModuleScriptExecutionCategory), FName(ScriptNameString))
```

<a id="sym-361371"></a>

## UNiagaraEmitterConversionContext::AddModuleEventScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1972 · function

```
void UNiagaraEmitterConversionContext::AddModuleEventScript(FString ScriptNameString,UNiagaraScriptConversionContext * ScriptConversionContext,FNiagaraEventHandlerAddAction EventHandlerAddAction)
```

AST · строки 1972–1975

```
1974 Вызывает StackEntryAddActions.Emplace(ScriptConversionContext, FStackEntryID(EventHandlerAddAction), FName(ScriptNameString))
```

<a id="sym-361372"></a>

## UNiagaraEmitterConversionContext::SetParameterDirectly

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1977 · function

```
void UNiagaraEmitterConversionContext::SetParameterDirectly(FString ParameterNameString,UNiagaraScriptConversionContextInput * ParameterInput,EScriptExecutionCategory SetParameterExecutionCategory)
```

AST · строки 1977–1987

```
1979 Объявляет — const FName ParameterName = FName(ParameterNameString);
1980 Объявляет — const FNiagaraVariable TargetVariable = FNiagaraVariable(ParameterInput->TypeDefinition, ParameterName);
1981 Объявляет — const TArray<FNiagaraVariable> InVariables = {TargetVariable};
1982 Объявляет — const TArray<FString> InVariableDefaults = {FString()};
1983 Объявляет — UNiagaraClipboardFunction* Assignment = UNiagaraClipboardFunction::CreateAssignmentFunction(this, "SetParameter", InVariables, InVariableDefaults);
1984 Записывает в ParameterInput->ClipboardFunctionInput->InputName значение ParameterName
1985 Вызывает Assignment->Inputs.Add(ParameterInput->ClipboardFunctionInput)
1986 Вызывает StackEntryAddActions.Emplace(Assignment, FStackEntryID(SetParameterExecutionCategory))
```

<a id="sym-361373"></a>

## UNiagaraEmitterConversionContext::AddRenderer

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1989 · function

```
void UNiagaraEmitterConversionContext::AddRenderer(FString RendererNameString,UNiagaraRendererProperties * NewRendererProperties)
```

Передаёт управление RendererNameToStagedRendererPropertiesMap.Add с аргументами RendererNameString, NewRendererProperties. Сам вызов записан как отдельная инструкция.

AST · строки 1989–1992

```
1991 Вызывает RendererNameToStagedRendererPropertiesMap.Add(RendererNameString, NewRendererProperties)
```

<a id="sym-361374"></a>

## UNiagaraEmitterConversionContext::FindRenderer

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 1994 · function

```
UNiagaraRendererProperties * UNiagaraEmitterConversionContext::FindRenderer(FString RendererNameString)
```

AST · строки 1994–1998

```
1996 Объявляет — TObjectPtr<UNiagaraRendererProperties>* PropsPtr = RendererNameToStagedRendererPropertiesMap.Find(RendererNameString);
1997 Возвращает PropsPtr ? PropsPtr->Get() : nullptr
```

<a id="sym-361375"></a>

## UNiagaraEmitterConversionContext::GetAllRenderers

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2000 · function

```
TArray<UNiagaraRendererProperties * > UNiagaraEmitterConversionContext::GetAllRenderers()
```

AST · строки 2000–2005

```
2002 Объявляет — TArray<TObjectPtr<UNiagaraRendererProperties>> OutRendererProperties;
2003 Вызывает RendererNameToStagedRendererPropertiesMap.GenerateValueArray(OutRendererProperties)
2004 Возвращает OutRendererProperties
```

<a id="sym-361376"></a>

## UNiagaraEmitterConversionContext::Log

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2007 · function

```
void UNiagaraEmitterConversionContext::Log(FString Message,ENiagaraMessageSeverity Severity,bool bIsVerbose)
```

AST · строки 2007–2010

```
2009 Вызывает EmitterMessages.Add(FGenericConverterMessage(Message, Severity, bIsVerbose))
```

<a id="sym-361377"></a>

## UNiagaraEmitterConversionContext::Finalize

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2012 · function

```
void UNiagaraEmitterConversionContext::Finalize()
```

AST · строки 2012–2017

```
2015 Вызывает InternalFinalizeEvents(nullptr)
2016 Вызывает InternalFinalizeStackEntryAddActions()
```

<a id="sym-361378"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeEvents

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2019 · function

```
void UNiagaraEmitterConversionContext::InternalFinalizeEvents(UNiagaraSystemConversionContext * OwningSystemConversionContext)
```

AST · строки 2019–2053

```
2021 Объявляет — const TSharedRef<FNiagaraEmitterViewModel>& EmitterViewModel = EmitterHandleViewModel->GetEmitterViewModel();
2022 Объявляет — bool bFinalizingFromSystemConversionContext = OwningSystemConversionContext != nullptr;
2025 Перебор — for (FNiagaraEventHandlerAddAction& EventHandlerAddAction : EventHandlerAddActions)
2028   Если (EventHandlerAddAction.Mode == ENiagaraEventHandlerAddMode::AddEventAndEventGenerator && bFinalizingFromSystemConversionContext)
2030     Объявляет — const FName& SourceEmitterName = EventHandlerAddAction.AddEventGeneratorOptions.SourceEmitterName;
2031     Если (UNiagaraEmitterConversionContext* SourceEmitterConversionContext = OwningSystemConversionContext->FindEmitterConversionContextByName(SourceEmitterName))
2034       Записывает в SourceEmitterConversionContext->Emitter.GetEmitterData()->bRequiresPersistentIDs значение true
2037       Вызывает SourceEmitterConversionContext->FindOrAddModuleScript("EventGenerator", EventHandlerAddAction.AddEventGeneratorOptions.EventGeneratorScriptAssetData, EScriptExecutionCategory::ParticleUpdate)
2038       Записывает в EventHandlerAddAction.SourceEmitterID значение SourceEmitterConversionContext->GetEmitterHandleId()
2040     Иначе
2042       Вызывает Log("Converter failed to find Emitter named: \"" + SourceEmitterName.ToString() + "\" to add event generator to.", ENiagaraMessageSeverity::Error, false)
2047   Объявляет — FNiagaraEventScriptProperties EventScriptProps = EventHandlerAddAction.GetEventScriptProperties();
2048   Вызывает EmitterViewModel->AddEventHandler(EventScriptProps, true)
2051   Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry()->RefreshChildren()
```

<a id="sym-361379"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2055 · function

```
void UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions()
```

AST · строки 2055–2273

```
2058 Объявляет — TSharedRef<FNiagaraSystemViewModel> OwningSystemViewModel = EmitterHandleViewModel->GetOwningSystemViewModel();
2059 Объявляет — TArray<UNiagaraStackItemGroup*> StackItemGroups;
2060 Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry()->GetUnfilteredChildrenOfType<UNiagaraStackItemGroup>(StackItemGroups)
2061 Вызывает EmitterHandleViewModel->SetIsEnabled(bEnabled)
2064 Объявляет — auto GetStackItemGroupForStackEntryID = [&StackItemGroups, this](const FStackEntryID& StackEntryID)->UNiagaraStackItemGroup* const* { const EScriptExecutionCategory& ExecutionCategory = StackEntryID.ScriptExecutionCategory; if (ExecutionCategory == EScriptExecutionCategory::EmitterSpawn || ExecutionCategory == EScriptExecutionCategory::EmitterUpdate || ExecutionCategory == EScriptExecutionCategory::ParticleSpawn || ExecutionCategory == EScriptExecutionCategory::ParticleUpdate) { FName ExecutionCategoryName; FName ExecutionSubcategoryName; switch (ExecutionCategory) { case EScriptExecutionCategory::EmitterSpawn: ExecutionCategoryName = UNiagaraStackEntry::FExecutionCategoryNames::Emitter; ExecutionSubcategoryName = UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn; break; case EScriptExecutionCategory::EmitterUpdate: ExecutionCategoryName = UNiagaraStackEntry::FExecutionCategoryNames::Emitter; ExecutionSubcategoryName = UNiagaraStackEntry::FExecutionSubcategoryNames::Update; break; case EScriptExecutionCategory::ParticleSpawn: ExecutionCategoryName = UNiagaraStackEntry::FExecutionCategoryNames::Particle; ExecutionSubcategoryName = UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn; break; case EScriptExecutionCategory::ParticleUpdate: ExecutionCategoryName = UNiagaraStackEntry::FExecutionCategoryNames::Particle; ExecutionSubcategoryName = UNiagaraStackEntry::FExecutionSubcategoryNames::Update; break; default: ensureMsgf(false, TEXT("Encountered unexpected EScriptExecutionCategory!")); }; auto FilterStackEntryForItemGroup = [ExecutionCategoryName, ExecutionSubcategoryName](UNiagaraStackItemGroup* ItemGroup)-> bool { return ItemGroup->GetExecutionCategoryName() == ExecutionCategoryName && ItemGroup->GetExecutionSubcategoryName() == ExecutionSubcategoryName; }; return StackItemGroups.FindByPredicate(FilterStackEntryForItemGroup); } else if (ExecutionCategory == EScriptExecutionCategory::ParticleEvent) { auto GetEventSourceEmitterId = [](const FName EventName, FVersionedNiagaraEmitter InEmitter)->const FGuid { const FNiagaraEventScriptProperties* FoundEventProps = InEmitter.GetEmitterData()->GetEventHandlers().FindByPredicate( [EventName](const FNiagaraEventScriptProperties& EventProps) {return EventProps.SourceEventName == EventName; } ); if (FoundEventProps != nullptr) { return FoundEventProps->SourceEmitterID; } return FGuid(); }; FVersionedNiagaraEmitter EmitterInstance = EmitterHandleViewModel->GetEmitterHandle()->GetInstance(); const FGuid EventSourceEmitterId = GetEventSourceEmitterId(StackEntryID.EventName, EmitterInstance); auto FilterStackEntryForEventSourceEmitterId = [EventSourceEmitterId](UNiagaraStackItemGroup* ItemGroup)->bool { const UNiagaraStackEventScriptItemGroup* EventItemGroup = Cast<const UNiagaraStackEventScriptItemGroup>(ItemGroup); if (EventItemGroup != nullptr) { return EventItemGroup->GetEventSourceEmitterId() == EventSourceEmitterId; } return false; }; return StackItemGroups.FindByPredicate(FilterStackEntryForEventSourceEmitterId); } ensureMsgf(false, TEXT("Encountered unknown EScriptExecutionCategory when choosing script to add module to emitter!")); return nullptr; };
2135 Объявляет — TArray<FStackEntryAddAction> StackSetParameterActions = StackEntryAddActions.FilterByPredicate([](const FStackEntryAddAction& AddAction) {return AddAction.Mode == EStackEntryAddActionMode::SetParameter; });
2136 Объявляет — TArray<FStackEntryAddAction> StackAddModuleActions = StackEntryAddActions.FilterByPredicate([](const FStackEntryAddAction& AddAction) {return AddAction.Mode == EStackEntryAddActionMode::Module; });
2138 Объявляет — auto ApplySetParameterAction = [&StackItemGroups, &GetStackItemGroupForStackEntryID](const FStackEntryAddAction& SetParameterAction) { if (SetParameterAction.ClipboardFunction == nullptr) { ensureMsgf(false, TEXT("FStackEntryAddAction with Mode SetParameter did not have valid ClipboardFunction ptr!")); return; } UNiagaraStackItemGroup* const* TargetStackItemGroupPtr = GetStackItemGroupForStackEntryID(SetParameterAction.StackEntryID); if (TargetStackItemGroupPtr == nullptr) { ensureMsgf(false, TEXT("Failed to get StackItemGroup for StackEntryAddAction!")); return; } UNiagaraClipboardContent* ClipboardContent = UNiagaraClipboardContent::Create(); ClipboardContent->Functions.Add(SetParameterAction.ClipboardFunction); FText PasteWarning = FText(); UNiagaraStackItemGroup* TargetStackItemGroup = *TargetStackItemGroupPtr; TargetStackItemGroup->Paste(ClipboardContent, PasteWarning); if (PasteWarning.IsEmpty() == false) { UE_LOGF(LogFXConverter, Error, "%ls", *PasteWarning.ToString()); return; } };
2166 Объявляет — auto ApplyAddModuleAction = [&OwningSystemViewModel, &StackItemGroups, &GetStackItemGroupForStackEntryID, this](FStackEntryAddAction& AddModuleAction) { UNiagaraScriptConversionContext* ScriptConversionContext = AddModuleAction.ScriptConversionContext; if (ScriptConversionContext == nullptr) { ensureMsgf(false, TEXT("FStackEntryAddAction with Mode Module did not have valid ScriptConversionContext ptr!")); return; } UNiagaraStackItemGroup* const* TargetStackItemGroupPtr = GetStackItemGroupForStackEntryID(AddModuleAction.StackEntryID); if (TargetStackItemGroupPtr == nullptr) { ensureMsgf(false, TEXT("Failed to get StackItemGroup for StackEntryAddAction!")); return; } UNiagaraClipboardContent* ClipboardContent = UNiagaraClipboardContent::Create(); ClipboardContent->bFixupPasteIndexForScriptDependenciesInStack = true; UNiagaraScript* NiagaraScript = ScriptConversionContext->GetScript(); const FGuid& ScriptVersionGuid = ScriptConversionContext->GetScriptVersionGuid(); UNiagaraClipboardFunction* ClipboardFunction = UNiagaraClipboardFunction::CreateScriptFunction(ClipboardContent, "Function", NiagaraScript, ScriptVersionGuid); ClipboardFunction->Inputs = ScriptConversionContext->GetClipboardFunctionInputs(); ClipboardContent->Functions.Add(ClipboardFunction); ClipboardFunction->OnPastedFunctionCallNodeDelegate.BindDynamic(this, &UNiagaraEmitterConversionContext::SetPastedFunctionCallNode); // Commit the clipboard content to the target stack entry FText PasteWarning = FText(); UNiagaraStackItemGroup* TargetStackItemGroup = *TargetStackItemGroupPtr; TargetStackItemGroup->Paste(ClipboardContent, PasteWarning); ClipboardFunction->OnPastedFunctionCallNodeDelegate.Unbind(); if (PasteWarning.IsEmpty() == false) { UE_LOGF(LogFXConverter, Error, "%ls", *PasteWarning.ToString()); return; } if (PastedFunctionCallNode != nullptr) { // Set the module enabled state if (ScriptConversionContext->GetModuleEnabled() == false) { FNiagaraStackGraphUtilities::SetModuleIsEnabled(*PastedFunctionCallNode, false); } // Push the per module messages for (const FGenericConverterMessage& Message : ScriptConversionContext->GetStackMessages()) { UNiagaraMessageDataText* NewMessageDataText = NewObject<UNiagaraMessageDataText>(PastedFunctionCallNode); const FName TopicName = Message.bIsVerbose ? FNiagaraConverterMessageTopics::VerboseConversionEventTopicName : FNiagaraConverterMessageTopics::ConversionEventTopicName; NewMessageDataText->Init(FText::FromString(Message.Message), Message.MessageSeverity, TopicName); OwningSystemViewModel->AddStackMessage(NewMessageDataText, PastedFunctionCallNode); } PastedFunctionCallNode = nullptr; } else { ensureAlwaysMsgf(false, TEXT("Did not receive a function call from the niagara clipboard module paste event!")); } };
2229 Перебор — for (const FStackEntryAddAction& SetParameterAction : StackSetParameterActions)
2231   Вызывает ApplySetParameterAction(SetParameterAction)
2235 Перебор — for (FStackEntryAddAction& AddModuleAction : StackAddModuleActions)
2237   Вызывает ApplyAddModuleAction(AddModuleAction)
2241 Объявляет — UNiagaraStackItemGroup* const* RendererStackItemGroupPtr = StackItemGroups.FindByPredicate([](const UNiagaraStackItemGroup* EmitterItemGroup) { return EmitterItemGroup->GetExecutionCategoryName() == UNiagaraStackEntry::FExecutionCategoryNames::Render && EmitterItemGroup->GetExecutionSubcategoryName() == UNiagaraStackEntry::FExecutionSubcategoryNames::Render; });
2245 Если (ensureMsgf(RendererStackItemGroupPtr != nullptr, TEXT("Failed to find renderer stack items group for Emitter!")))
2248   Цикл — for (auto It = RendererNameToStagedRendererPropertiesMap.CreateIterator(); It; ++It)
2250     Объявляет — UNiagaraRendererProperties* NewRendererProperties = It.Value();
2252     Объявляет — UNiagaraClipboardContent* ClipboardContent = UNiagaraClipboardContent::Create();
2253     Вызывает ClipboardContent->Renderers.Add(UNiagaraClipboardRenderer::CreateRenderer(ClipboardContent, NewRendererProperties))
2255     Объявляет — FText PasteWarning = FText();
2256     Объявляет — UNiagaraStackItemGroup* RendererStackItemGroup = *RendererStackItemGroupPtr;
2257     Вызывает RendererStackItemGroup->Paste(ClipboardContent, PasteWarning)
2258     Если (PasteWarning.IsEmpty() == false)
2260       Вызывает UE_LOGF(LogFXConverter, Warning, "%ls", *PasteWarning.ToString())
2266 Перебор — for (FGenericConverterMessage& Message : EmitterMessages)
2268   Объявляет — UNiagaraMessageDataText* NewMessageDataText = NewObject<UNiagaraMessageDataText>(Emitter.Emitter);
2269   Объявляет — const FName TopicName = Message.bIsVerbose ? FNiagaraConverterMessageTopics::VerboseConversionEventTopicName : FNiagaraConverterMessageTopics::ConversionEventTopicName;
2270   Вызывает NewMessageDataText->Init(FText::FromString(Message.Message), Message.MessageSeverity, TopicName)
2271   Вызывает EmitterHandleViewModel->AddMessage(NewMessageDataText)
```

<a id="sym-361380"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2064 · function

```
UNiagaraStackItemGroup * const * UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302(const FStackEntryID& StackEntryID)
```

Лямбда AST · строки 2064–2132

```
2064 Захват лямбды — [&StackItemGroups, this]
2065 Объявляет — const EScriptExecutionCategory& ExecutionCategory = StackEntryID.ScriptExecutionCategory;
2067 Если (ExecutionCategory == EScriptExecutionCategory::EmitterSpawn || ExecutionCategory == EScriptExecutionCategory::EmitterUpdate || ExecutionCategory == EScriptExecutionCategory::ParticleSpawn || ExecutionCategory == EScriptExecutionCategory::ParticleUpdate)
2072   Объявляет — FName ExecutionCategoryName;
2073   Объявляет — FName ExecutionSubcategoryName;
2075   Выбор ветви — switch (ExecutionCategory)
2076     Ветка EScriptExecutionCategory::EmitterSpawn
2077       Записывает в ExecutionCategoryName значение UNiagaraStackEntry::FExecutionCategoryNames::Emitter
2078       Записывает в ExecutionSubcategoryName значение UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn
2079       Выходит из ближайшего цикла или switch — break;
2080     Ветка EScriptExecutionCategory::EmitterUpdate
2081       Записывает в ExecutionCategoryName значение UNiagaraStackEntry::FExecutionCategoryNames::Emitter
2082       Записывает в ExecutionSubcategoryName значение UNiagaraStackEntry::FExecutionSubcategoryNames::Update
2083       Выходит из ближайшего цикла или switch — break;
2084     Ветка EScriptExecutionCategory::ParticleSpawn
2085       Записывает в ExecutionCategoryName значение UNiagaraStackEntry::FExecutionCategoryNames::Particle
2086       Записывает в ExecutionSubcategoryName значение UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn
2087       Выходит из ближайшего цикла или switch — break;
2088     Ветка EScriptExecutionCategory::ParticleUpdate
2089       Записывает в ExecutionCategoryName значение UNiagaraStackEntry::FExecutionCategoryNames::Particle
2090       Записывает в ExecutionSubcategoryName значение UNiagaraStackEntry::FExecutionSubcategoryNames::Update
2091       Выходит из ближайшего цикла или switch — break;
2092     Ветка default
2093       Вызывает ensureMsgf(false, TEXT("Encountered unexpected EScriptExecutionCategory!"))
2094   Операция — ;
2096   Объявляет — auto FilterStackEntryForItemGroup = [ExecutionCategoryName, ExecutionSubcategoryName](UNiagaraStackItemGroup* ItemGroup)-> bool { return ItemGroup->GetExecutionCategoryName() == ExecutionCategoryName && ItemGroup->GetExecutionSubcategoryName() == ExecutionSubcategoryName; };
2100   Возвращает StackItemGroups.FindByPredicate(FilterStackEntryForItemGroup)
2102 Иначе
2102   Если (ExecutionCategory == EScriptExecutionCategory::ParticleEvent)
2104     Объявляет — auto GetEventSourceEmitterId = [](const FName EventName, FVersionedNiagaraEmitter InEmitter)->const FGuid { const FNiagaraEventScriptProperties* FoundEventProps = InEmitter.GetEmitterData()->GetEventHandlers().FindByPredicate( [EventName](const FNiagaraEventScriptProperties& EventProps) {return EventProps.SourceEventName == EventName; } ); if (FoundEventProps != nullptr) { return FoundEventProps->SourceEmitterID; } return FGuid(); };
2115     Объявляет — FVersionedNiagaraEmitter EmitterInstance = EmitterHandleViewModel->GetEmitterHandle()->GetInstance();
2116     Объявляет — const FGuid EventSourceEmitterId = GetEventSourceEmitterId(StackEntryID.EventName, EmitterInstance);
2118     Объявляет — auto FilterStackEntryForEventSourceEmitterId = [EventSourceEmitterId](UNiagaraStackItemGroup* ItemGroup)->bool { const UNiagaraStackEventScriptItemGroup* EventItemGroup = Cast<const UNiagaraStackEventScriptItemGroup>(ItemGroup); if (EventItemGroup != nullptr) { return EventItemGroup->GetEventSourceEmitterId() == EventSourceEmitterId; } return false; };
2127     Возвращает StackItemGroups.FindByPredicate(FilterStackEntryForEventSourceEmitterId)
2130 Вызывает ensureMsgf(false, TEXT("Encountered unknown EScriptExecutionCategory when choosing script to add module to emitter!"))
2131 Возвращает nullptr
```

<a id="sym-361381"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302::__anond19a2cad0402

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2096 · function

```
bool UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302::__anond19a2cad0402(UNiagaraStackItemGroup* ItemGroup)
```

Лямбда AST · строки 2096–2098

```
2096 Захват лямбды — [ExecutionCategoryName, ExecutionSubcategoryName]
2097 Возвращает ItemGroup->GetExecutionCategoryName() == ExecutionCategoryName && ItemGroup->GetExecutionSubcategoryName() == ExecutionSubcategoryName
```

<a id="sym-361382"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302::__anond19a2cad0502

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2104 · function

```
const FGuid UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302::__anond19a2cad0502(const FName EventName, FVersionedNiagaraEmitter InEmitter)
```

Лямбда AST · строки 2104–2113

```
2104 Захват лямбды — []
2105 Объявляет — const FNiagaraEventScriptProperties* FoundEventProps = InEmitter.GetEmitterData()->GetEventHandlers().FindByPredicate( [EventName](const FNiagaraEventScriptProperties& EventProps) {return EventProps.SourceEventName == EventName; } );
2108 Если (FoundEventProps != nullptr)
2110   Возвращает FoundEventProps->SourceEmitterID
2112 Возвращает FGuid()
```

<a id="sym-361383"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302::__anond19a2cad0502::__anond19a2cad0602

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2106 · function

```
UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302::__anond19a2cad0502::__anond19a2cad0602(const FNiagaraEventScriptProperties& EventProps)
```

Лямбда AST · строки 2106–2106

```
2106 Захват лямбды — [EventName]
2106 Возвращает EventProps.SourceEventName == EventName
```

<a id="sym-361384"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302::__anond19a2cad0702

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2118 · function

```
bool UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0302::__anond19a2cad0702(UNiagaraStackItemGroup* ItemGroup)
```

Лямбда AST · строки 2118–2125

```
2118 Захват лямбды — [EventSourceEmitterId]
2119 Объявляет — const UNiagaraStackEventScriptItemGroup* EventItemGroup = Cast<const UNiagaraStackEventScriptItemGroup>(ItemGroup);
2120 Если (EventItemGroup != nullptr)
2122   Возвращает EventItemGroup->GetEventSourceEmitterId() == EventSourceEmitterId
2124 Возвращает false
```

<a id="sym-361385"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0802

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2135 · function

```
UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0802(const FStackEntryAddAction& AddAction)
```

Лямбда AST · строки 2135–2135

```
2135 Захват лямбды — []
2135 Возвращает AddAction.Mode == EStackEntryAddActionMode::SetParameter
```

<a id="sym-361386"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0902

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2136 · function

```
UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0902(const FStackEntryAddAction& AddAction)
```

Лямбда AST · строки 2136–2136

```
2136 Захват лямбды — []
2136 Возвращает AddAction.Mode == EStackEntryAddActionMode::Module
```

<a id="sym-361387"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0a02

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2138 · function

```
UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0a02(const FStackEntryAddAction& SetParameterAction)
```

Лямбда AST · строки 2138–2164

```
2138 Захват лямбды — [&StackItemGroups, &GetStackItemGroupForStackEntryID]
2139 Если (SetParameterAction.ClipboardFunction == nullptr)
2141   Вызывает ensureMsgf(false, TEXT("FStackEntryAddAction with Mode SetParameter did not have valid ClipboardFunction ptr!"))
2142   Завершает вызов без значения
2145 Объявляет — UNiagaraStackItemGroup* const* TargetStackItemGroupPtr = GetStackItemGroupForStackEntryID(SetParameterAction.StackEntryID);
2146 Если (TargetStackItemGroupPtr == nullptr)
2148   Вызывает ensureMsgf(false, TEXT("Failed to get StackItemGroup for StackEntryAddAction!"))
2149   Завершает вызов без значения
2152 Объявляет — UNiagaraClipboardContent* ClipboardContent = UNiagaraClipboardContent::Create();
2153 Вызывает ClipboardContent->Functions.Add(SetParameterAction.ClipboardFunction)
2155 Объявляет — FText PasteWarning = FText();
2156 Объявляет — UNiagaraStackItemGroup* TargetStackItemGroup = *TargetStackItemGroupPtr;
2157 Вызывает TargetStackItemGroup->Paste(ClipboardContent, PasteWarning)
2159 Если (PasteWarning.IsEmpty() == false)
2161   Вызывает UE_LOGF(LogFXConverter, Error, "%ls", *PasteWarning.ToString())
2162   Завершает вызов без значения
```

<a id="sym-361388"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0b02

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2166 · function

```
UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0b02(FStackEntryAddAction& AddModuleAction)
```

Лямбда AST · строки 2166–2226

```
2166 Захват лямбды — [&OwningSystemViewModel, &StackItemGroups, &GetStackItemGroupForStackEntryID, this]
2167 Объявляет — UNiagaraScriptConversionContext* ScriptConversionContext = AddModuleAction.ScriptConversionContext;
2168 Если (ScriptConversionContext == nullptr)
2170   Вызывает ensureMsgf(false, TEXT("FStackEntryAddAction with Mode Module did not have valid ScriptConversionContext ptr!"))
2171   Завершает вызов без значения
2173 Объявляет — UNiagaraStackItemGroup* const* TargetStackItemGroupPtr = GetStackItemGroupForStackEntryID(AddModuleAction.StackEntryID);
2175 Если (TargetStackItemGroupPtr == nullptr)
2177   Вызывает ensureMsgf(false, TEXT("Failed to get StackItemGroup for StackEntryAddAction!"))
2178   Завершает вызов без значения
2181 Объявляет — UNiagaraClipboardContent* ClipboardContent = UNiagaraClipboardContent::Create();
2182 Записывает в ClipboardContent->bFixupPasteIndexForScriptDependenciesInStack значение true
2183 Объявляет — UNiagaraScript* NiagaraScript = ScriptConversionContext->GetScript();
2184 Объявляет — const FGuid& ScriptVersionGuid = ScriptConversionContext->GetScriptVersionGuid();
2186 Объявляет — UNiagaraClipboardFunction* ClipboardFunction = UNiagaraClipboardFunction::CreateScriptFunction(ClipboardContent, "Function", NiagaraScript, ScriptVersionGuid);
2187 Записывает в ClipboardFunction->Inputs значение ScriptConversionContext->GetClipboardFunctionInputs()
2188 Вызывает ClipboardContent->Functions.Add(ClipboardFunction)
2190 Вызывает ClipboardFunction->OnPastedFunctionCallNodeDelegate.BindDynamic(this, &UNiagaraEmitterConversionContext::SetPastedFunctionCallNode)
2193 Объявляет — FText PasteWarning = FText();
2194 Объявляет — UNiagaraStackItemGroup* TargetStackItemGroup = *TargetStackItemGroupPtr;
2195 Вызывает TargetStackItemGroup->Paste(ClipboardContent, PasteWarning)
2196 Вызывает ClipboardFunction->OnPastedFunctionCallNodeDelegate.Unbind()
2198 Если (PasteWarning.IsEmpty() == false)
2200   Вызывает UE_LOGF(LogFXConverter, Error, "%ls", *PasteWarning.ToString())
2201   Завершает вызов без значения
2204 Если (PastedFunctionCallNode != nullptr)
2207   Если (ScriptConversionContext->GetModuleEnabled() == false)
2209     Вызывает FNiagaraStackGraphUtilities::SetModuleIsEnabled(*PastedFunctionCallNode, false)
2213   Перебор — for (const FGenericConverterMessage& Message : ScriptConversionContext->GetStackMessages())
2215     Объявляет — UNiagaraMessageDataText* NewMessageDataText = NewObject<UNiagaraMessageDataText>(PastedFunctionCallNode);
2216     Объявляет — const FName TopicName = Message.bIsVerbose ? FNiagaraConverterMessageTopics::VerboseConversionEventTopicName : FNiagaraConverterMessageTopics::ConversionEventTopicName;
2217     Вызывает NewMessageDataText->Init(FText::FromString(Message.Message), Message.MessageSeverity, TopicName)
2218     Вызывает OwningSystemViewModel->AddStackMessage(NewMessageDataText, PastedFunctionCallNode)
2220   Записывает в PastedFunctionCallNode значение nullptr
2222 Иначе
2224   Вызывает ensureAlwaysMsgf(false, TEXT("Did not receive a function call from the niagara clipboard module paste event!"))
```

<a id="sym-361389"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0c02

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2241 · function

```
UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions::__anond19a2cad0c02(const UNiagaraStackItemGroup* EmitterItemGroup)
```

Лямбда AST · строки 2241–2243

```
2241 Захват лямбды — []
2242 Возвращает EmitterItemGroup->GetExecutionCategoryName() == UNiagaraStackEntry::FExecutionCategoryNames::Render && EmitterItemGroup->GetExecutionSubcategoryName() == UNiagaraStackEntry::FExecutionSubcategoryNames::Render
```

<a id="sym-361390"></a>

## UNiagaraEmitterConversionContext::GetEmitterHandleId

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2275 · function

```
FGuid UNiagaraEmitterConversionContext::GetEmitterHandleId() const
```

Возвращает результат EmitterHandleViewModel->GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2275–2278

```
2277 Возвращает EmitterHandleViewModel->GetId()
```

<a id="sym-361391"></a>

## UNiagaraEmitterConversionContext::SetDetailBitMask

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2280 · function

```
void UNiagaraEmitterConversionContext::SetDetailBitMask(int32 BitMask)
```

AST · строки 2280–2313

```
2282 Объявляет — FVersionedNiagaraEmitterData* VersionedEmitterData = Emitter.GetEmitterData();
2283 Если ( !VersionedEmitterData )
2285   Завершает вызов без значения
2288 Если (BitMask == PDM_DefaultValue)
2290   Завершает вызов без значения
2293 Объявляет — const UNiagaraSettings* NiagaraSettings = GetDefault<UNiagaraSettings>();
2294 Объявляет — const static UEnum* CascadeDetailModeEnum = StaticEnum<EParticleDetailMode>();
2296 Цикл — for (int32 i=0; i < int32(EParticleDetailMode::PDM_MAX); ++i)
2298   Если ((BitMask & (1 << i)) != 0)
2300     Переходит к следующей итерации — continue;
2303   Объявляет — const FText CascadeDetailText = CascadeDetailModeEnum->GetDisplayNameTextByValue(i);
2304   Объявляет — const int32 NiagaraBitIndex = NiagaraSettings->QualityLevels.IndexOfByPredicate([&CascadeDetailText](const FText& Value) { return Value.EqualTo(CascadeDetailText); });
2305   Если (NiagaraBitIndex == INDEX_NONE)
2307     Вызывает UE_LOGF(LogFXConverter, Error, "Failed to find Niagara quality level for \"%ls\", this will be ignored!", *CascadeDetailText.ToString())
2308     Переходит к следующей итерации — continue;
2311   Обновляет VersionedEmitterData->Platforms.QualityLevelMask операцией &= с ~(1 << i)
```

<a id="sym-361392"></a>

## UNiagaraEmitterConversionContext::SetDetailBitMask::__anond19a2cad0d02

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2304 · function

```
UNiagaraEmitterConversionContext::SetDetailBitMask::__anond19a2cad0d02(const FText& Value)
```

Лямбда AST · строки 2304–2304

```
2304 Захват лямбды — [&CascadeDetailText]
2304 Возвращает Value.EqualTo(CascadeDetailText)
```

<a id="sym-361393"></a>

## UNiagaraEmitterConversionContext::AddEventHandler

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2315 · function

```
void UNiagaraEmitterConversionContext::AddEventHandler(FNiagaraEventHandlerAddAction EventHandlerAddAction)
```

Передаёт управление EventHandlerAddActions.Add с аргументами EventHandlerAddAction. Сам вызов записан как отдельная инструкция.

AST · строки 2315–2318

```
2317 Вызывает EventHandlerAddActions.Add(EventHandlerAddAction)
```

<a id="sym-361394"></a>

## UNiagaraEmitterConversionContext::SetRendererBinding

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2320 · function

```
void UNiagaraEmitterConversionContext::SetRendererBinding(UNiagaraRendererProperties * InRendererProperties,FName BindingName,FName VariableToBindName,ENiagaraRendererSourceDataMode SourceDataMode)
```

AST · строки 2320–2370

```
2322 Если (UNiagaraComponentRendererProperties* ComponentRendererProperties = Cast<UNiagaraComponentRendererProperties>(InRendererProperties))
2324   Перебор — for (FNiagaraComponentPropertyBinding& ComponentPropertyBinding : ComponentRendererProperties->PropertyBindings)
2326     Если (ComponentPropertyBinding.PropertyName == BindingName)
2328       Вызывает ComponentPropertyBinding.AttributeBinding.SetValue(VariableToBindName, Emitter.ToBase(), SourceDataMode)
2329       Завершает вызов без значения
2332   Вызывает UE_LOGF(LogFXConverter, Error, "Tried to set component renderer binding \"%ls\" but it was not supported for component!", *BindingName.ToString())
2333   Завершает вызов без значения
2336 Объявляет — FProperty* ObjectProp = InRendererProperties->GetClass()->FindPropertyByName(BindingName);
2337 Если (!ObjectProp)
2339   Вызывает UE_LOGF(LogFXConverter, Error, "Tried to set renderer binding \"%ls\" but the property could not be found!", *BindingName.ToString())
2340   Завершает вызов без значения
2343 Объявляет — FStructProperty* ObjectStructProp = CastField<FStructProperty>(ObjectProp);
2344 Если (!ObjectStructProp)
2346   Вызывает UE_LOGF(LogFXConverter, Error, "Tried to set renderer binding \"%ls\" but the property could be cast to a struct property!", *BindingName.ToString())
2347   Завершает вызов без значения
2350 Если (!ObjectStructProp->Struct)
2352   Вызывает UE_LOGF(LogFXConverter, Error, "Tried to set renderer binding \"%ls\" but the struct property did not have a valid UStruct!", *BindingName.ToString())
2353   Завершает вызов без значения
2356 Если (!ObjectStructProp->Struct->IsChildOf(FNiagaraVariableAttributeBinding::StaticStruct()))
2358   Вызывает UE_LOGF(LogFXConverter, Error, "Tried to set renderer binding \"%ls\" but the ustruct of the property was not a child of FNiagaraVariableAttributeBinding static struct!", *BindingName.ToString())
2359   Завершает вызов без значения
2362 Объявляет — FNiagaraVariableAttributeBinding* AttributeBinding = ObjectStructProp->ContainerPtrToValuePtr<FNiagaraVariableAttributeBinding>(InRendererProperties);
2363 Если (!AttributeBinding)
2365   Вызывает UE_LOGF(LogFXConverter, Error, "Tried to set renderer binding \"%ls\" but failed to get the container to value ptr of the FPropertyStruct!", *BindingName.ToString())
2366   Завершает вызов без значения
2369 Вызывает AttributeBinding->SetValue(VariableToBindName, Emitter.ToBase(), SourceDataMode)
```

<a id="sym-361395"></a>

## UNiagaraScriptConversionContext::Init

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2376 · function

```
void UNiagaraScriptConversionContext::Init(const FAssetData & InNiagaraScriptAssetData,TOptional<FNiagaraScriptVersion> InNiagaraScriptVersion)
```

AST · строки 2376–2442

```
2378 Записывает в Script значение static_cast<UNiagaraScript*>(InNiagaraScriptAssetData.GetAsset())
2379 Если (Script == nullptr)
2381   Вызывает Log("Failed to create script! AssetData path was invalid!: " + InNiagaraScriptAssetData.PackagePath.ToString(), ENiagaraMessageSeverity::Error)
2382   Завершает вызов без значения
2385 Если (InNiagaraScriptVersion.IsSet())
2387   Объявляет — bool bFoundVersion = false;
2388   Объявляет — const int32 InMajorVersion = InNiagaraScriptVersion->MajorVersion;
2389   Объявляет — const int32 InMinorVersion = InNiagaraScriptVersion->MinorVersion;
2390   Перебор — for (const FNiagaraAssetVersion& Version : Script->GetAllAvailableVersions())
2392     Если (Version.MajorVersion == InMajorVersion && Version.MinorVersion == InMinorVersion)
2394       Записывает в ScriptVersionGuid значение Version.VersionGuid
2395       Записывает в bFoundVersion значение true
2396       Выходит из ближайшего цикла или switch — break;
2400   Если (bFoundVersion == false)
2402     Вызывает Log(FString::Printf(TEXT("Failed to get script version! Supplied major version (%d) and minor version (%d) did not map to an available version!"), InMajorVersion, InMinorVersion), ENiagaraMessageSeverity::Error)
2403     Завершает вызов без значения
2408 Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
2410 Объявляет — UNiagaraGraph* ScriptSourceGraph = nullptr;
2411 Если (ScriptVersionGuid.IsValid())
2413   Записывает в ScriptSourceGraph значение static_cast<UNiagaraScriptSource*>(Script->GetSource(ScriptVersionGuid))->NodeGraph
2415 Иначе
2417   Записывает в ScriptSourceGraph значение static_cast<UNiagaraScriptSource*>(Script->GetLatestSource())->NodeGraph
2420 Объявляет — const TMap<FNiagaraVariable, FInputPinsAndOutputPins> VarToPinsMap = ScriptSourceGraph->CollectVarsToInOutPinsMap();
2421 Цикл — for (auto It = VarToPinsMap.CreateConstIterator(); It; ++It)
2423   Если (It->Value.OutputPins.Num() > 0)
2425     Объявляет — const FNiagaraVariable& Var = It->Key;
2426     Объявляет — FName NamespacelessName;
2428     Объявляет — TArray<FName> NameSpaces = FNiagaraEditorUtilities::DecomposeVariableNamespace(Var.GetName(), NamespacelessName);
2430     Если (NameSpaces.Contains("Module"))
2432       Вызывает InputNameToTypeDefMap.Add(NamespacelessName.ToString(), Var.GetType())
2437 Объявляет — const TArray<FNiagaraVariable> StaticSwitchVars = ScriptSourceGraph->FindStaticSwitchInputs();
2438 Перебор — for (const FNiagaraVariable& Var : StaticSwitchVars)
2440   Вызывает InputNameToTypeDefMap.Add(FNiagaraEditorUtilities::GetNamespacelessVariableNameString(Var.GetName()), Var.GetType())
```

<a id="sym-361396"></a>

## UNiagaraScriptConversionContext::SetParameter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2444 · function

```
bool UNiagaraScriptConversionContext::SetParameter(FString ParameterName,UNiagaraScriptConversionContextInput * ParameterInput,bool bInHasEditCondition,bool bInEditConditionValue)
```

AST · строки 2444–2473

```
2446 Если (ParameterInput == nullptr)
2448   Возвращает false
2450 Иначе
2450   Если (ParameterInput->ClipboardFunctionInput == nullptr)
2452     Возвращает false
2455 Объявляет — const FNiagaraTypeDefinition* InputTypeDef = InputNameToTypeDefMap.Find(ParameterName);
2456 Если (InputTypeDef == nullptr)
2458   Вызывает Log("Failed to set parameter " + ParameterName + ": Could not find input with this name!", ENiagaraMessageSeverity::Error)
2459   Возвращает false
2461 Иначе
2461   Если (ParameterInput->TypeDefinition != *InputTypeDef)
2463     Вызывает Log("Failed to set parameter " + ParameterName + ": Input types did not match! /n Tried to set: " + ParameterInput->TypeDefinition.GetName() + " | Input type was: " + InputTypeDef->GetName(), ENiagaraMessageSeverity::Error)
2464     Возвращает false
2467 Записывает в ParameterInput->ClipboardFunctionInput->bHasEditCondition значение bInHasEditCondition
2468 Записывает в ParameterInput->ClipboardFunctionInput->bEditConditionValue значение bInEditConditionValue
2469 Записывает в ParameterInput->ClipboardFunctionInput->InputName значение FName(*ParameterName)
2470 Вызывает FunctionInputs.Add(ParameterInput->ClipboardFunctionInput)
2471 Вызывает StackMessages.Append(ParameterInput->StackMessages)
2472 Возвращает true
```

<a id="sym-361397"></a>

## UNiagaraScriptConversionContext::Log

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2475 · function

```
void UNiagaraScriptConversionContext::Log(FString Message,ENiagaraMessageSeverity Severity,bool bIsVerbose)
```

AST · строки 2475–2478

```
2477 Вызывает StackMessages.Add(FGenericConverterMessage(Message, Severity, bIsVerbose))
```

<a id="sym-361398"></a>

## UNiagaraScriptConversionContextInput::Init

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2483 · function

```
void UNiagaraScriptConversionContextInput::Init(UNiagaraClipboardFunctionInput * InClipboardFunctionInput,const ENiagaraScriptInputType InInputType,const FNiagaraTypeDefinition & InTypeDefinition)
```

AST · строки 2483–2491

```
2488 Записывает в ClipboardFunctionInput значение InClipboardFunctionInput
2489 Записывает в InputType значение InInputType
2490 Записывает в TypeDefinition значение InTypeDefinition
```

<a id="sym-361399"></a>

## FRichCurveKeyBP::KeysToBase

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2496 · function

```
TArray<FRichCurveKey> FRichCurveKeyBP::KeysToBase(const TArray<FRichCurveKeyBP> & InKeyBPs)
```

AST · строки 2496–2505

```
2498 Объявляет — TArray<FRichCurveKey> Keys;
2499 Вызывает Keys.AddUninitialized(InKeyBPs.Num())
2500 Цикл — for (int i = 0; i < InKeyBPs.Num(); ++i)
2502   Записывает в Keys[i] значение InKeyBPs[i]
2504 Возвращает Keys
```

<a id="sym-361400"></a>

## FNiagaraEventHandlerAddAction::GetEventScriptProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Private/NiagaraStackGraphUtilitiesAdapterLibrary.cpp, строка 2507 · function

```
FNiagaraEventScriptProperties FNiagaraEventHandlerAddAction::GetEventScriptProperties() const
```

AST · строки 2507–2518

```
2509 Объявляет — FNiagaraEventScriptProperties EventScriptProperties;
2510 Записывает в EventScriptProperties.ExecutionMode значение ExecutionMode
2511 Записывает в EventScriptProperties.SpawnNumber значение SpawnNumber
2512 Записывает в EventScriptProperties.MaxEventsPerFrame значение MaxEventsPerFrame
2513 Записывает в EventScriptProperties.SourceEmitterID значение SourceEmitterID
2514 Записывает в EventScriptProperties.SourceEventName значение SourceEventName
2515 Записывает в EventScriptProperties.bRandomSpawnNumber значение bRandomSpawnNumber
2516 Записывает в EventScriptProperties.MinSpawnNumber значение MinSpawnNumber
2517 Возвращает EventScriptProperties
```

<a id="sym-361401"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/CascadeToNiagaraConverterModule.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFXConverter,Log,Verbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-361402"></a>

## ICascadeToNiagaraConverterModule::StartupModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/CascadeToNiagaraConverterModule.h, строка 26 · prototype

```
void ICascadeToNiagaraConverterModule::StartupModule()
```

[Разбор связанной реализации](symbols-0362.md#sym-361228)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-361403"></a>

## ICascadeToNiagaraConverterModule::ShutdownModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/CascadeToNiagaraConverterModule.h, строка 27 · prototype

```
void ICascadeToNiagaraConverterModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0362.md#sym-361229)

<a id="sym-361404"></a>

## ICascadeToNiagaraConverterModule::OnExtendContentBrowserAssetSelectionMenu

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/CascadeToNiagaraConverterModule.h, строка 30 · prototype

```
TSharedRef<FExtender> ICascadeToNiagaraConverterModule::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0362.md#sym-361230)

<a id="sym-361405"></a>

## ICascadeToNiagaraConverterModule::AddMenuExtenderConvertEntry

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/CascadeToNiagaraConverterModule.h, строка 31 · prototype

```
void ICascadeToNiagaraConverterModule::AddMenuExtenderConvertEntry(FMenuBuilder & MenuBuilder,TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-0362.md#sym-361231)

<a id="sym-361406"></a>

## ICascadeToNiagaraConverterModule::ExecuteConvertCascadeSystemToNiagaraSystem

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/CascadeToNiagaraConverterModule.h, строка 32 · prototype

```
void ICascadeToNiagaraConverterModule::ExecuteConvertCascadeSystemToNiagaraSystem(TArray<UParticleSystem * > CascadeSystems)
```

[Разбор связанной реализации](symbols-0362.md#sym-361232)

<a id="sym-361407"></a>

## FEmitterDynamicParameterBP::GENERATED_USTRUCT_BODY

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 234 · prototype

```
FEmitterDynamicParameterBP::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-361408"></a>

## FEmitterDynamicParameterBP::FEmitterDynamicParameterBP

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 261 · function

```
FEmitterDynamicParameterBP::FEmitterDynamicParameterBP()
```

AST · строки 261–267

```
262 Инициализирует — : bUseEmitterTime(false) , bSpawnTimeOnly(false) , ValueMethod(0) , bScaleVelocityByParamValue(false)
266 Пустое тело функции.
```

<a id="sym-361409"></a>

## FEmitterDynamicParameterBP::FEmitterDynamicParameterBP

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 268 · function

```
FEmitterDynamicParameterBP::FEmitterDynamicParameterBP(FName InParamName,uint32 InUseEmitterTime,TEnumAsByte<EEmitterDynamicParameterValue> InValueMethod,UDistributionFloatConstant * InDistribution)
```

AST · строки 268–276

```
269 Инициализирует — : ParamName(InParamName) , bUseEmitterTime((bool)InUseEmitterTime) , bSpawnTimeOnly(false) , ValueMethod(InValueMethod) , bScaleVelocityByParamValue(false)
275 Записывает в ParamValue.Distribution значение InDistribution
```

<a id="sym-361410"></a>

## FEmitterDynamicParameterBP::FEmitterDynamicParameterBP

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 278 · function

```
FEmitterDynamicParameterBP::FEmitterDynamicParameterBP(const FEmitterDynamicParameter & DynamicParameter)
```

AST · строки 278–286

```
279 Инициализирует — : ParamName(DynamicParameter.ParamName) , bUseEmitterTime(DynamicParameter.bUseEmitterTime) , bSpawnTimeOnly(DynamicParameter.bSpawnTimeOnly) , ValueMethod(DynamicParameter.ValueMethod) , bScaleVelocityByParamValue(DynamicParameter.bScaleVelocityByParamValue)
285 Записывает в ParamValue.Distribution значение DynamicParameter.ParamValue.Distribution
```

<a id="sym-361411"></a>

## FOrbitOptionsBP::GENERATED_USTRUCT_BODY

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 293 · prototype

```
FOrbitOptionsBP::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-361412"></a>

## FOrbitOptionsBP::FOrbitOptionsBP

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 313 · function

```
FOrbitOptionsBP::FOrbitOptionsBP()
```

AST · строки 313–318

```
314 Инициализирует — : bProcessDuringSpawn(true) , bProcessDuringUpdate(false) , bUseEmitterTime(false)
317 Пустое тело функции.
```

<a id="sym-361413"></a>

## FOrbitOptionsBP::FOrbitOptionsBP

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 320 · function

```
FOrbitOptionsBP::FOrbitOptionsBP(const FOrbitOptions & OrbitOptions)
```

AST · строки 320–325

```
321 Инициализирует — : bProcessDuringSpawn(OrbitOptions.bProcessDuringSpawn) , bProcessDuringUpdate(OrbitOptions.bProcessDuringUpdate) , bUseEmitterTime(OrbitOptions.bUseEmitterTime)
324 Пустое тело функции.
```

<a id="sym-361414"></a>

## FParticleBurstBlueprint::FParticleBurstBlueprint

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 334 · function

```
GENERATED_USTRUCT_BODY () FParticleBurstBlueprint::FParticleBurstBlueprint()
```

AST · строки 334–339

```
336 Записывает в Count значение 0
337 Записывает в CountLow значение 0
338 Записывает в Time значение 0.0f
```

<a id="sym-361415"></a>

## FParticleBurstBlueprint::FParticleBurstBlueprint

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 341 · function

```
FParticleBurstBlueprint::FParticleBurstBlueprint(const FParticleBurst & InParticleBurst)
```

AST · строки 341–345

```
342 Инициализирует — : Count(InParticleBurst.Count) , CountLow(InParticleBurst.CountLow) , Time(InParticleBurst.Time)
345 Пустое тело функции.
```

<a id="sym-361416"></a>

## FRichCurveKeyBP::FRichCurveKeyBP

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 365 · function

```
FRichCurveKeyBP::FRichCurveKeyBP()
```

AST · строки 365–367

```
366 Инициализирует — :FRichCurveKey()
367 Пустое тело функции.
```

<a id="sym-361417"></a>

## FRichCurveKeyBP::FRichCurveKeyBP

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 369 · function

```
FRichCurveKeyBP::FRichCurveKeyBP(const FRichCurveKey & Other)
```

AST · строки 369–371

```
370 Инициализирует — :FRichCurveKey(Other)
371 Пустое тело функции.
```

<a id="sym-361418"></a>

## FRichCurveKeyBP::KeysToBase

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 373 · prototype

```
TArray<FRichCurveKey> FRichCurveKeyBP::KeysToBase(const TArray<FRichCurveKeyBP> & InKeyBPs)
```

[Разбор связанной реализации](symbols-0362.md#sym-361399)

<a id="sym-361419"></a>

## FLocationBoneSocketInfoBP::FLocationBoneSocketInfoBP

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 381 · function

```
FLocationBoneSocketInfoBP::FLocationBoneSocketInfoBP()
```

AST · строки 381–383

```
382 Инициализирует — :FLocationBoneSocketInfo()
383 Пустое тело функции.
```

<a id="sym-361420"></a>

## FLocationBoneSocketInfoBP::FLocationBoneSocketInfoBP

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 385 · function

```
FLocationBoneSocketInfoBP::FLocationBoneSocketInfoBP(const FLocationBoneSocketInfo & Other)
```

AST · строки 385–387

```
386 Инициализирует — :FLocationBoneSocketInfo(Other)
387 Пустое тело функции.
```

<a id="sym-361421"></a>

## FNiagaraAddEventGeneratorOptions::FNiagaraAddEventGeneratorOptions

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 395 · prototype

```
FNiagaraAddEventGeneratorOptions::FNiagaraAddEventGeneratorOptions()
```

Явное объявление · строки 395–395

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-361422"></a>

## FNiagaraEventHandlerAddAction::FNiagaraEventHandlerAddAction

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 411 · function

```
FNiagaraEventHandlerAddAction::FNiagaraEventHandlerAddAction()
```

AST · строки 411–421

```
412 Инициализирует — : Mode(ENiagaraEventHandlerAddMode::AddEvent) , AddEventGeneratorOptions() , ExecutionMode(EScriptExecutionMode::EveryParticle) , SpawnNumber(0) , MaxEventsPerFrame(0) , SourceEmitterID() , SourceEventName() , bRandomSpawnNumber(false) , MinSpawnNumber(0)
421 Пустое тело функции.
```

<a id="sym-361423"></a>

## FNiagaraEventHandlerAddAction::GetEventScriptProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 459 · prototype

```
FNiagaraEventScriptProperties FNiagaraEventHandlerAddAction::GetEventScriptProperties() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361400)

<a id="sym-361424"></a>

## FStackEntryID::FStackEntryID

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 467 · function

```
FStackEntryID::FStackEntryID()
```

AST · строки 467–470

```
468 Инициализирует — : ScriptExecutionCategory(EScriptExecutionCategory::EmitterSpawn) , EventName()
470 Пустое тело функции.
```

<a id="sym-361425"></a>

## FStackEntryID::FStackEntryID

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 472 · function

```
FStackEntryID::FStackEntryID(EScriptExecutionCategory TargetExecutionCategory)
```

AST · строки 472–475

```
473 Инициализирует — : ScriptExecutionCategory(TargetExecutionCategory) , EventName()
475 Пустое тело функции.
```

<a id="sym-361426"></a>

## FStackEntryID::FStackEntryID

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 477 · function

```
FStackEntryID::FStackEntryID(const FNiagaraEventHandlerAddAction & TargetEventHandlerStackEntry)
```

AST · строки 477–480

```
478 Инициализирует — : ScriptExecutionCategory(EScriptExecutionCategory::ParticleEvent) , EventName(TargetEventHandlerStackEntry.SourceEventName)
480 Пустое тело функции.
```

<a id="sym-361427"></a>

## FStackEntryAddAction::FStackEntryAddAction

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 496 · prototype

```
FStackEntryAddAction::FStackEntryAddAction()
```

Явное объявление · строки 496–496

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-361428"></a>

## FStackEntryAddAction::FStackEntryAddAction

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 498 · function

```
FStackEntryAddAction::FStackEntryAddAction(UNiagaraScriptConversionContext * InScriptConversionContext,const FStackEntryID & InStackEntryID,const FName & InModuleName)
```

AST · строки 498–503

```
499 Инициализирует — : Mode(EStackEntryAddActionMode::Module) , ScriptConversionContext(InScriptConversionContext) , StackEntryID(InStackEntryID) , ModuleName(InModuleName)
503 Пустое тело функции.
```

<a id="sym-361429"></a>

## FStackEntryAddAction::FStackEntryAddAction

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 505 · function

```
FStackEntryAddAction::FStackEntryAddAction(UNiagaraClipboardFunction * InParameterSetClipboardFunction,const FStackEntryID & InStackEntryID)
```

AST · строки 505–509

```
506 Инициализирует — : Mode(EStackEntryAddActionMode::SetParameter) , ClipboardFunction(InParameterSetClipboardFunction) , StackEntryID(InStackEntryID)
509 Пустое тело функции.
```

<a id="sym-361430"></a>

## FNiagaraScriptVersion::FNiagaraScriptVersion

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 538 · prototype

```
FNiagaraScriptVersion::FNiagaraScriptVersion()
```

Явное объявление · строки 538–538

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-361431"></a>

## FNiagaraScriptVersion::FNiagaraScriptVersion

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 540 · function

```
FNiagaraScriptVersion::FNiagaraScriptVersion(const int32 InMajorVersion,const int32 InMinorVersion)
```

AST · строки 540–543

```
541 Инициализирует — : MajorVersion(InMajorVersion) , MinorVersion(InMinorVersion)
543 Пустое тело функции.
```

<a id="sym-361432"></a>

## FCreateScriptContextArgs::FCreateScriptContextArgs

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 558 · prototype

```
FCreateScriptContextArgs::FCreateScriptContextArgs()
```

Явное объявление · строки 558–558

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-361433"></a>

## FCreateScriptContextArgs::FCreateScriptContextArgs

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 560 · function

```
FCreateScriptContextArgs::FCreateScriptContextArgs(FAssetData InScriptAsset)
```

AST · строки 560–563

```
561 Инициализирует — : ScriptAsset(InScriptAsset) , ScriptVersion()
563 Пустое тело функции.
```

<a id="sym-361434"></a>

## FCreateScriptContextArgs::FCreateScriptContextArgs

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 565 · function

```
FCreateScriptContextArgs::FCreateScriptContextArgs(FAssetData InScriptAsset,FNiagaraScriptVersion InScriptVersion)
```

AST · строки 565–569

```
566 Инициализирует — : ScriptAsset(InScriptAsset) , bScriptVersionSet(true) , ScriptVersion(InScriptVersion)
569 Пустое тело функции.
```

<a id="sym-361435"></a>

## FGenericConverterMessage::FGenericConverterMessage

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 590 · function

```
FGenericConverterMessage::FGenericConverterMessage()
```

AST · строки 590–590

```
590 Пустое тело функции.
```

<a id="sym-361436"></a>

## FGenericConverterMessage::FGenericConverterMessage

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 592 · function

```
FGenericConverterMessage::FGenericConverterMessage(FString InMessage,ENiagaraMessageSeverity InMessageSeverity,bool bInIsVerbose)
```

AST · строки 592–596

```
593 Инициализирует — : Message(InMessage) , MessageSeverity(InMessageSeverity) , bIsVerbose(bInIsVerbose)
596 Пустое тело функции.
```

<a id="sym-361437"></a>

## UNiagaraSystemConversionContext::UNiagaraSystemConversionContext

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 615 · function

```
UNiagaraSystemConversionContext::UNiagaraSystemConversionContext()
```

AST · строки 615–615

```
615 Пустое тело функции.
```

<a id="sym-361438"></a>

## UNiagaraSystemConversionContext::Init

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 622 · function

```
void UNiagaraSystemConversionContext::Init(UNiagaraSystem * InSystem,const TSharedPtr<FNiagaraSystemViewModel> & InSystemViewModel)
```

AST · строки 622–626

```
624 Записывает в System значение InSystem
625 Записывает в SystemViewModel значение InSystemViewModel
```

<a id="sym-361439"></a>

## UNiagaraSystemConversionContext::Cleanup

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 629 · prototype

```
void UNiagaraSystemConversionContext::Cleanup()
```

[Разбор связанной реализации](symbols-0362.md#sym-361355)

<a id="sym-361440"></a>

## UNiagaraSystemConversionContext::AddEmptyEmitter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 633 · prototype

```
UNiagaraEmitterConversionContext * UNiagaraSystemConversionContext::AddEmptyEmitter(FString NewEmitterNameString)
```

[Разбор связанной реализации](symbols-0362.md#sym-361356)

Комментарий исходника

```
Add an empty emitter to the system and return an emitter conversion context.
```

<a id="sym-361441"></a>

## UNiagaraSystemConversionContext::AddTemplateEmitter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 637 · prototype

```
UNiagaraEmitterConversionContext * UNiagaraSystemConversionContext::AddTemplateEmitter(FString NewEmitterNameString,FString Template)
```

[Разбор связанной реализации](symbols-0362.md#sym-361357)

Комментарий исходника

```
Add an emitter based on the specified template to the system and return an emitter conversion context.
```

<a id="sym-361442"></a>

## UNiagaraSystemConversionContext::SetWarmupTime

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 640 · prototype

```
void UNiagaraSystemConversionContext::SetWarmupTime(float InWarmupTime)
```

[Разбор связанной реализации](symbols-0362.md#sym-361358)

<a id="sym-361443"></a>

## UNiagaraSystemConversionContext::SetWarmupTickDelta

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 643 · prototype

```
void UNiagaraSystemConversionContext::SetWarmupTickDelta(float InWarmupTickDelta)
```

[Разбор связанной реализации](symbols-0362.md#sym-361359)

<a id="sym-361444"></a>

## UNiagaraSystemConversionContext::Finalize

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 652 · prototype

```
void UNiagaraSystemConversionContext::Finalize()
```

[Разбор связанной реализации](symbols-0362.md#sym-361360)

Комментарий исходника

```
Apply all pending UNiagaraScriptConversionContexts and UNiagaraRendererProperties to the owned
UNiagaraEmitterContexts by creating clipboard inputs and pasting them onto the emitter conversion context's
Emitter.
Afterwards compile the system so the changes take effect.
```

<a id="sym-361445"></a>

## UNiagaraSystemConversionContext::FindEmitterConversionContextByName

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 654 · prototype

```
UNiagaraEmitterConversionContext * UNiagaraSystemConversionContext::FindEmitterConversionContextByName(const FName & EmitterName)
```

[Разбор связанной реализации](symbols-0362.md#sym-361361)

<a id="sym-361446"></a>

## UNiagaraEmitterConversionContext::DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 675 · prototype

```
UNiagaraEmitterConversionContext::DECLARE_DYNAMIC_DELEGATE_OneParam(FOnPasteScript,int32,ScriptIdx)
```

Явное объявление · строки 675–675

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPasteScript,int32,ScriptIdx). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-361447"></a>

## UNiagaraEmitterConversionContext::UNiagaraEmitterConversionContext

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 678 · function

```
UNiagaraEmitterConversionContext::UNiagaraEmitterConversionContext()
```

AST · строки 678–681

```
679 Инициализирует — : bEnabled(false) , PastedFunctionCallNode(nullptr)
681 Пустое тело функции.
```

<a id="sym-361448"></a>

## UNiagaraEmitterConversionContext::Cleanup

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 684 · prototype

```
void UNiagaraEmitterConversionContext::Cleanup()
```

[Разбор связанной реализации](symbols-0362.md#sym-361362)

<a id="sym-361449"></a>

## UNiagaraEmitterConversionContext::FindOrAddModuleScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 691 · prototype

```
UNiagaraScriptConversionContext * UNiagaraEmitterConversionContext::FindOrAddModuleScript(FString ScriptNameString,FCreateScriptContextArgs CreateScriptContextArgs,EScriptExecutionCategory ModuleScriptExecutionCategory)
```

[Разбор связанной реализации](symbols-0362.md#sym-361363)

Комментарий исходника

```
Find or add a script conversion context to this emitter conversion context. If a script conversion context
is not found by name string then a new one is created and initialized from the NiagaraScriptAssetData.
```

<a id="sym-361450"></a>

## UNiagaraEmitterConversionContext::FindOrAddModuleEventScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 702 · prototype

```
UNiagaraScriptConversionContext * UNiagaraEmitterConversionContext::FindOrAddModuleEventScript(FString ScriptNameString,FCreateScriptContextArgs CreateScriptContextArgs,FNiagaraEventHandlerAddAction EventScriptProps)
```

[Разбор связанной реализации](symbols-0362.md#sym-361364)

Комментарий исходника

```
Find a module script conversion context or add a module script conversion context  to this emitter conversion context for an event category. If a script conversion context
is not found by name string then a new one is created and initialized from the NiagaraScriptAssetData.
```

<a id="sym-361451"></a>

## UNiagaraEmitterConversionContext::FindModuleScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 710 · prototype

```
UNiagaraScriptConversionContext * UNiagaraEmitterConversionContext::FindModuleScript(FString ScriptNameString)
```

[Разбор связанной реализации](symbols-0362.md#sym-361368)

<a id="sym-361452"></a>

## UNiagaraEmitterConversionContext::AddModuleScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 713 · prototype

```
void UNiagaraEmitterConversionContext::AddModuleScript(FString ScriptNameString,UNiagaraScriptConversionContext * ScriptConversionContext,EScriptExecutionCategory ModuleScriptExecutionCategory)
```

[Разбор связанной реализации](symbols-0362.md#sym-361370)

<a id="sym-361453"></a>

## UNiagaraEmitterConversionContext::AddModuleEventScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 720 · prototype

```
void UNiagaraEmitterConversionContext::AddModuleEventScript(FString ScriptNameString,UNiagaraScriptConversionContext * ScriptConversionContext,FNiagaraEventHandlerAddAction EventScriptProps)
```

[Разбор связанной реализации](symbols-0362.md#sym-361371)

<a id="sym-361454"></a>

## UNiagaraEmitterConversionContext::SetParameterDirectly

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 730 · prototype

```
void UNiagaraEmitterConversionContext::SetParameterDirectly(FString ParameterNameString,UNiagaraScriptConversionContextInput * ParameterInput,EScriptExecutionCategory SetParameterExecutionCategory)
```

[Разбор связанной реализации](symbols-0362.md#sym-361372)

Комментарий исходника

```
Add a set parameter module to the emitter handled by this emitter conversion context.
```

<a id="sym-361455"></a>

## UNiagaraEmitterConversionContext::AddRenderer

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 738 · prototype

```
void UNiagaraEmitterConversionContext::AddRenderer(FString RendererNameString,UNiagaraRendererProperties * NewRendererProperties)
```

[Разбор связанной реализации](symbols-0362.md#sym-361373)

Комментарий исходника

```
Add a renderer to this emitter conversion context through renderer properties.
```

<a id="sym-361456"></a>

## UNiagaraEmitterConversionContext::FindRenderer

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 742 · prototype

```
UNiagaraRendererProperties * UNiagaraEmitterConversionContext::FindRenderer(FString RendererNameString)
```

[Разбор связанной реализации](symbols-0362.md#sym-361374)

Комментарий исходника

```
Find an added renderer properties by name string.
```

<a id="sym-361457"></a>

## UNiagaraEmitterConversionContext::GetAllRenderers

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 745 · prototype

```
TArray<UNiagaraRendererProperties * > UNiagaraEmitterConversionContext::GetAllRenderers()
```

[Разбор связанной реализации](symbols-0362.md#sym-361375)

<a id="sym-361458"></a>

## UNiagaraEmitterConversionContext::Log

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 754 · prototype

```
void UNiagaraEmitterConversionContext::Log(FString Message,ENiagaraMessageSeverity Severity,bool bIsVerbose=false)
```

[Разбор связанной реализации](symbols-0362.md#sym-361376)

Комментарий исходника

```
Log a message to the niagara message log for the emitter.
@param Message		The message string to display.
@param Severity		The severity of the message.
@param bIsVerbose	Whether the message is verbose and should be displayed conditionally.
```

<a id="sym-361459"></a>

## UNiagaraEmitterConversionContext::Finalize

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 762 · prototype

```
void UNiagaraEmitterConversionContext::Finalize()
```

[Разбор связанной реализации](symbols-0362.md#sym-361377)

Комментарий исходника

```
Apply all pending UNiagaraScriptConversionContexts and UNiagaraRendererProperties to this
UNiagaraEmitterContext by creating clipboard inputs and pasting them onto the emitter conversion context's
Emitter.
```

<a id="sym-361460"></a>

## UNiagaraEmitterConversionContext::GetEmitter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 765 · function

```
UNiagaraEmitter * UNiagaraEmitterConversionContext::GetEmitter()
```

AST · строки 765–765

```
765 Возвращает Emitter.Emitter
```

<a id="sym-361461"></a>

## UNiagaraEmitterConversionContext::SetSimTarget

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 768 · function

```
void UNiagaraEmitterConversionContext::SetSimTarget(ENiagaraSimTarget InTarget)
```

AST · строки 768–768

```
768 Если (GetEmitter() && GetEmitter()->GetLatestEmitterData())
768   Записывает в GetEmitter()->GetLatestEmitterData()->SimTarget значение InTarget
```

<a id="sym-361462"></a>

## UNiagaraEmitterConversionContext::SetLocalSpace

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 771 · function

```
void UNiagaraEmitterConversionContext::SetLocalSpace(bool bLocalSpace)
```

AST · строки 771–771

```
771 Если (GetEmitter() && GetEmitter()->GetLatestEmitterData())
771   Записывает в GetEmitter()->GetLatestEmitterData()->bLocalSpace значение bLocalSpace
```

<a id="sym-361463"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeEvents

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 773 · prototype

```
void UNiagaraEmitterConversionContext::InternalFinalizeEvents(UNiagaraSystemConversionContext * OwningSystemConversionContext)
```

[Разбор связанной реализации](symbols-0362.md#sym-361378)

<a id="sym-361464"></a>

## UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 775 · prototype

```
void UNiagaraEmitterConversionContext::InternalFinalizeStackEntryAddActions()
```

[Разбор связанной реализации](symbols-0362.md#sym-361379)

<a id="sym-361465"></a>

## UNiagaraEmitterConversionContext::Init

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 782 · function

```
void UNiagaraEmitterConversionContext::Init(FVersionedNiagaraEmitter InEmitter,const TSharedPtr<FNiagaraEmitterHandleViewModel> & InEmitterHandleViewModel)
```

AST · строки 782–787

```
784 Записывает в Emitter значение InEmitter
785 Записывает в EmitterHandleViewModel значение InEmitterHandleViewModel
786 Записывает в bEnabled значение true
```

<a id="sym-361466"></a>

## UNiagaraEmitterConversionContext::GetEmitterHandleId

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 789 · prototype

```
FGuid UNiagaraEmitterConversionContext::GetEmitterHandleId() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361390)

<a id="sym-361467"></a>

## UNiagaraEmitterConversionContext::SetEnabled

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 792 · function

```
void UNiagaraEmitterConversionContext::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 792–792

```
792 Записывает в bEnabled значение bInEnabled
```

<a id="sym-361468"></a>

## UNiagaraEmitterConversionContext::GetEnabled

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 795 · function

```
bool UNiagaraEmitterConversionContext::GetEnabled() const
```

AST · строки 795–795

```
795 Возвращает bEnabled
```

<a id="sym-361469"></a>

## UNiagaraEmitterConversionContext::SetDetailBitMask

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 798 · prototype

```
void UNiagaraEmitterConversionContext::SetDetailBitMask(int32 BitMask)
```

[Разбор связанной реализации](symbols-0362.md#sym-361391)

<a id="sym-361470"></a>

## UNiagaraEmitterConversionContext::AddEventHandler

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 801 · prototype

```
void UNiagaraEmitterConversionContext::AddEventHandler(FNiagaraEventHandlerAddAction EventScriptPropertiesBP)
```

[Разбор связанной реализации](symbols-0362.md#sym-361393)

<a id="sym-361471"></a>

## UNiagaraEmitterConversionContext::SetRendererBinding

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 804 · prototype

```
void UNiagaraEmitterConversionContext::SetRendererBinding(UNiagaraRendererProperties * InRendererProperties,FName BindingName,FName VariableToBindName,ENiagaraRendererSourceDataMode SourceDataMode)
```

[Разбор связанной реализации](symbols-0362.md#sym-361394)

<a id="sym-361472"></a>

## UNiagaraEmitterConversionContext::RemoveModuleScriptsForAssets

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 807 · prototype

```
void UNiagaraEmitterConversionContext::RemoveModuleScriptsForAssets(TArray<FAssetData> ScriptsToRemove)
```

[Разбор связанной реализации](symbols-0362.md#sym-361367)

<a id="sym-361473"></a>

## UNiagaraEmitterConversionContext::SetPastedFunctionCallNode

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 831 · function

```
void UNiagaraEmitterConversionContext::SetPastedFunctionCallNode(UNiagaraNodeFunctionCall * InFunctionCallNode)
```

Выполняет присваивание PastedFunctionCallNode из InFunctionCallNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 831–831

```
831 Записывает в PastedFunctionCallNode значение InFunctionCallNode
```

<a id="sym-361474"></a>

## UNiagaraEmitterConversionContext::PrivateFindOrAddModuleScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 833 · prototype

```
UNiagaraScriptConversionContext * UNiagaraEmitterConversionContext::PrivateFindOrAddModuleScript(const FString & ScriptNameString,const FCreateScriptContextArgs & CreateScriptContextArgs,const FStackEntryID & StackEntryID)
```

[Разбор связанной реализации](symbols-0362.md#sym-361365)

<a id="sym-361475"></a>

## UNiagaraScriptConversionContext::UNiagaraScriptConversionContext

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 847 · function

```
UNiagaraScriptConversionContext::UNiagaraScriptConversionContext()
```

AST · строки 847–855

```
848 Инициализирует — : TargetExecutionCategory(EScriptExecutionCategory::NONE) , FunctionInputs() , Script(nullptr) , ScriptVersionGuid() , StackMessages() , InputNameToTypeDefMap() , bModuleEnabled(true)
855 Пустое тело функции.
```

<a id="sym-361476"></a>

## UNiagaraScriptConversionContext::Init

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 858 · prototype

```
void UNiagaraScriptConversionContext::Init(const FAssetData & InNiagaraScriptAssetData,TOptional<FNiagaraScriptVersion> InNiagaraScriptVersion=TOptional<FNiagaraScriptVersion> ())
```

[Разбор связанной реализации](symbols-0362.md#sym-361395)

Комментарий исходника

```
Init the Niagara Script Conversion Context with the assetdata to a UNiagaraScript.
```

<a id="sym-361477"></a>

## UNiagaraScriptConversionContext::SetParameter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 867 · prototype

```
bool UNiagaraScriptConversionContext::SetParameter(FString ParameterName,UNiagaraScriptConversionContextInput * ParameterInput,bool bInHasEditCondition=false,bool bInEditConditionValue=false)
```

[Разбор связанной реализации](symbols-0362.md#sym-361396)

Комментарий исходника

```
Set a parameter on the Script this Script Conversion Context holds. 
@param ParameterName		The target parameter name.
@param ParameterInput	Value to set on the parameter.
@return Whether setting the parameter was successful.
```

<a id="sym-361478"></a>

## UNiagaraScriptConversionContext::Log

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 876 · prototype

```
void UNiagaraScriptConversionContext::Log(FString Message,ENiagaraMessageSeverity Severity,bool bIsVerbose=false)
```

[Разбор связанной реализации](symbols-0362.md#sym-361397)

Комментарий исходника

```
Log a message to the stack and the niagara message log for the module associated with this script.
@param Message		The message string to display.
@param Severity		The severity of the message.
@param bIsVerbose	Whether the message is verbose and should be displayed conditionally.
```

<a id="sym-361479"></a>

## UNiagaraScriptConversionContext::SetModuleEnabled

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 879 · function

```
void UNiagaraScriptConversionContext::SetModuleEnabled(bool bInModuleEnabled)
```

Выполняет присваивание bModuleEnabled из bInModuleEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 879–879

```
879 Записывает в bModuleEnabled значение bInModuleEnabled
```

<a id="sym-361480"></a>

## UNiagaraScriptConversionContext::GetModuleEnabled

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 882 · function

```
bool UNiagaraScriptConversionContext::GetModuleEnabled() const
```

AST · строки 882–882

```
882 Возвращает bModuleEnabled
```

<a id="sym-361481"></a>

## UNiagaraScriptConversionContext::GetClipboardFunctionInputs

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 884 · function

```
const TArray<const UNiagaraClipboardFunctionInput * > & UNiagaraScriptConversionContext::GetClipboardFunctionInputs()
```

Границы Ctags · строки 884–884

```
884 Возвращает FunctionInputs
```

<a id="sym-361482"></a>

## UNiagaraScriptConversionContext::GetScript

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 886 · function

```
UNiagaraScript * UNiagaraScriptConversionContext::GetScript()
```

AST · строки 886–886

```
886 Возвращает Script
```

<a id="sym-361483"></a>

## UNiagaraScriptConversionContext::GetScriptVersionGuid

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 888 · function

```
const FGuid & UNiagaraScriptConversionContext::GetScriptVersionGuid()
```

Границы Ctags · строки 888–888

```
888 Возвращает ScriptVersionGuid
```

<a id="sym-361484"></a>

## UNiagaraScriptConversionContext::GetStackMessages

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 890 · function

```
const TArray<FGenericConverterMessage> & UNiagaraScriptConversionContext::GetStackMessages() const
```

Границы Ctags · строки 890–890

```
890 Возвращает StackMessages
```

<a id="sym-361485"></a>

## UNiagaraScriptConversionContextInput::UNiagaraScriptConversionContextInput

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 919 · function

```
UNiagaraScriptConversionContextInput::UNiagaraScriptConversionContextInput()
```

AST · строки 919–921

```
920 Инициализирует — : InputType(ENiagaraScriptInputType::NONE)
921 Пустое тело функции.
```

<a id="sym-361486"></a>

## UNiagaraScriptConversionContextInput::Init

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 924 · prototype

```
void UNiagaraScriptConversionContextInput::Init(UNiagaraClipboardFunctionInput * InClipboardFunctionInput,const ENiagaraScriptInputType InInputType,const FNiagaraTypeDefinition & InTypeDefinition)
```

[Разбор связанной реализации](symbols-0362.md#sym-361398)

<a id="sym-361487"></a>

## UFXConverterUtilitiesLibrary::GetLongPackagePath

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 952 · function

```
FString UFXConverterUtilitiesLibrary::GetLongPackagePath(const FString & InLongPackageName)
```

Возвращает результат FPackageName::GetLongPackagePath с аргументами InLongPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–952

```
952 Возвращает FPackageName::GetLongPackagePath(InLongPackageName)
```

<a id="sym-361488"></a>

## UFXConverterUtilitiesLibrary::GetCascadeSystemEmitters

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 957 · prototype

```
TArray<UParticleEmitter * > UFXConverterUtilitiesLibrary::GetCascadeSystemEmitters(const UParticleSystem * System)
```

[Разбор связанной реализации](symbols-0362.md#sym-361235)

Комментарий исходника

```
Cascade Emitter and ParticleLodLevel Getters
```

<a id="sym-361489"></a>

## UFXConverterUtilitiesLibrary::GetWarmupTime

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 960 · prototype

```
float UFXConverterUtilitiesLibrary::GetWarmupTime(const UParticleSystem * System)
```

[Разбор связанной реализации](symbols-0362.md#sym-361236)

<a id="sym-361490"></a>

## UFXConverterUtilitiesLibrary::GetCascadeEmitterLodLevel

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 963 · prototype

```
UParticleLODLevel * UFXConverterUtilitiesLibrary::GetCascadeEmitterLodLevel(UParticleEmitter * Emitter,const int32 Idx)
```

[Разбор связанной реализации](symbols-0362.md#sym-361237)

<a id="sym-361491"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelIsEnabled

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 966 · prototype

```
bool UFXConverterUtilitiesLibrary::GetLodLevelIsEnabled(UParticleLODLevel * LodLevel)
```

[Разбор связанной реализации](symbols-0362.md#sym-361238)

<a id="sym-361492"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelModules

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 969 · prototype

```
TArray<UParticleModule * > UFXConverterUtilitiesLibrary::GetLodLevelModules(UParticleLODLevel * LodLevel)
```

[Разбор связанной реализации](symbols-0362.md#sym-361239)

<a id="sym-361493"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelSpawnModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 972 · prototype

```
UParticleModuleSpawn * UFXConverterUtilitiesLibrary::GetLodLevelSpawnModule(UParticleLODLevel * LodLevel)
```

[Разбор связанной реализации](symbols-0362.md#sym-361240)

<a id="sym-361494"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelRequiredModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 975 · prototype

```
UParticleModuleRequired * UFXConverterUtilitiesLibrary::GetLodLevelRequiredModule(UParticleLODLevel * LodLevel)
```

[Разбор связанной реализации](symbols-0362.md#sym-361241)

<a id="sym-361495"></a>

## UFXConverterUtilitiesLibrary::GetLodLevelTypeDataModule

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 978 · prototype

```
UParticleModuleTypeDataBase * UFXConverterUtilitiesLibrary::GetLodLevelTypeDataModule(UParticleLODLevel * LodLevel)
```

[Разбор связанной реализации](symbols-0362.md#sym-361242)

<a id="sym-361496"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleIsEnabled

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 981 · prototype

```
bool UFXConverterUtilitiesLibrary::GetParticleModuleIsEnabled(UParticleModule * Module)
```

[Разбор связанной реализации](symbols-0362.md#sym-361243)

<a id="sym-361497"></a>

## UFXConverterUtilitiesLibrary::GetCascadeEmitterName

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 984 · prototype

```
FName UFXConverterUtilitiesLibrary::GetCascadeEmitterName(UParticleEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0362.md#sym-361244)

<a id="sym-361498"></a>

## UFXConverterUtilitiesLibrary::GetCascadeEmitterRenderMode

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 987 · prototype

```
int32 UFXConverterUtilitiesLibrary::GetCascadeEmitterRenderMode(UParticleEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0362.md#sym-361245)

<a id="sym-361499"></a>

## UFXConverterUtilitiesLibrary::CreateScriptContext

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 992 · prototype

```
UNiagaraScriptConversionContext * UFXConverterUtilitiesLibrary::CreateScriptContext(const FCreateScriptContextArgs & Args)
```

[Разбор связанной реализации](symbols-0362.md#sym-361247)

Комментарий исходника

```
Niagara Script and Script Input Helpers
```

<a id="sym-361500"></a>

## UFXConverterUtilitiesLibrary::CreateAssetData

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 996 · prototype

```
FAssetData UFXConverterUtilitiesLibrary::CreateAssetData(FString InPath)
```

[Разбор связанной реализации](symbols-0362.md#sym-361246)

<a id="sym-361501"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputLinkedEnum

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 999 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputLinkedEnum(const FString & ParameterNameString,const FString & UserDefinedEnumAssetPath)
```

[Разбор связанной реализации](symbols-0362.md#sym-361248)

<a id="sym-361502"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputLinkedParameter

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1002 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputLinkedParameter(FString ParameterNameString,ENiagaraScriptInputType InputType)
```

[Разбор связанной реализации](symbols-0362.md#sym-361249)

<a id="sym-361503"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputLinkedParameterEx

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1005 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputLinkedParameterEx(FString ParameterNameString,UNiagaraScriptConversionContextInput * InBaseInput)
```

[Разбор связанной реализации](symbols-0362.md#sym-361250)

<a id="sym-361504"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputFloat

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1008 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputFloat(float Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361251)

<a id="sym-361505"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputLinearColor

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1011 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputLinearColor(FLinearColor Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361252)

<a id="sym-361506"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputMatrix

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1014 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputMatrix(FMatrix44f Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361253)

<a id="sym-361507"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputQuat

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1017 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputQuat(FQuat4f Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361254)

<a id="sym-361508"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputVec2

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1020 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputVec2(FVector2D Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361255)

<a id="sym-361509"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputVec4

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1023 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputVec4(FVector4f Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361256)

<a id="sym-361510"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputVector

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1026 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputVector(FVector Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361257)

<a id="sym-361511"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputStruct

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1029 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputStruct(UUserDefinedStruct * Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361258)

<a id="sym-361512"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputEnum

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1032 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputEnum(const FString & UserDefinedEnumAssetPath,const FString & UserDefinedEnumValueNameString)
```

[Разбор связанной реализации](symbols-0362.md#sym-361260)

<a id="sym-361513"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputInt

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1035 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputInt(int32 Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361261)

<a id="sym-361514"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputDynamic

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1038 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputDynamic(UNiagaraScriptConversionContext * Value,ENiagaraScriptInputType InputType)
```

[Разбор связанной реализации](symbols-0362.md#sym-361262)

<a id="sym-361515"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1041 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputDI(UNiagaraDataInterface * Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361263)

<a id="sym-361516"></a>

## UFXConverterUtilitiesLibrary::CreateScriptInputBool

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1044 · prototype

```
UNiagaraScriptConversionContextInput * UFXConverterUtilitiesLibrary::CreateScriptInputBool(bool Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361264)

<a id="sym-361517"></a>

## UFXConverterUtilitiesLibrary::CreateRibbonRendererProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1047 · prototype

```
UNiagaraRibbonRendererProperties * UFXConverterUtilitiesLibrary::CreateRibbonRendererProperties()
```

[Разбор связанной реализации](symbols-0362.md#sym-361265)

<a id="sym-361518"></a>

## UFXConverterUtilitiesLibrary::CreateMeshRendererProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1050 · prototype

```
UNiagaraMeshRendererProperties * UFXConverterUtilitiesLibrary::CreateMeshRendererProperties()
```

[Разбор связанной реализации](symbols-0362.md#sym-361266)

<a id="sym-361519"></a>

## UFXConverterUtilitiesLibrary::CreateLightRendererProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1053 · prototype

```
UNiagaraLightRendererProperties * UFXConverterUtilitiesLibrary::CreateLightRendererProperties()
```

[Разбор связанной реализации](symbols-0362.md#sym-361267)

<a id="sym-361520"></a>

## UFXConverterUtilitiesLibrary::CreateComponentRendererProperties

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1056 · prototype

```
UNiagaraComponentRendererProperties * UFXConverterUtilitiesLibrary::CreateComponentRendererProperties()
```

[Разбор связанной реализации](symbols-0362.md#sym-361268)

<a id="sym-361521"></a>

## UFXConverterUtilitiesLibrary::CreateSkeletalMeshDataInterface

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1061 · prototype

```
UNiagaraDataInterfaceSkeletalMesh * UFXConverterUtilitiesLibrary::CreateSkeletalMeshDataInterface()
```

[Разбор связанной реализации](symbols-0362.md#sym-361269)

Комментарий исходника

```
Niagara DI Helpers
```

<a id="sym-361522"></a>

## UFXConverterUtilitiesLibrary::CreateFloatCurveDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1064 · prototype

```
UNiagaraDataInterfaceCurve * UFXConverterUtilitiesLibrary::CreateFloatCurveDI(TArray<FRichCurveKeyBP> Keys)
```

[Разбор связанной реализации](symbols-0362.md#sym-361270)

<a id="sym-361523"></a>

## UFXConverterUtilitiesLibrary::CreateVec2CurveDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1067 · prototype

```
UNiagaraDataInterfaceVector2DCurve * UFXConverterUtilitiesLibrary::CreateVec2CurveDI(TArray<FRichCurveKeyBP> X_Keys,TArray<FRichCurveKeyBP> Y_Keys)
```

[Разбор связанной реализации](symbols-0362.md#sym-361271)

<a id="sym-361524"></a>

## UFXConverterUtilitiesLibrary::CreateVec3CurveDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1070 · prototype

```
UNiagaraDataInterfaceVectorCurve * UFXConverterUtilitiesLibrary::CreateVec3CurveDI(TArray<FRichCurveKeyBP> X_Keys,TArray<FRichCurveKeyBP> Y_Keys,TArray<FRichCurveKeyBP> Z_Keys)
```

[Разбор связанной реализации](symbols-0362.md#sym-361272)

<a id="sym-361525"></a>

## UFXConverterUtilitiesLibrary::CreateVec4CurveDI

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1077 · prototype

```
UNiagaraDataInterfaceVector4Curve * UFXConverterUtilitiesLibrary::CreateVec4CurveDI(TArray<FRichCurveKeyBP> X_Keys,TArray<FRichCurveKeyBP> Y_Keys,TArray<FRichCurveKeyBP> Z_Keys,TArray<FRichCurveKeyBP> W_Keys)
```

[Разбор связанной реализации](symbols-0362.md#sym-361273)

<a id="sym-361526"></a>

## UFXConverterUtilitiesLibrary::CreateSystemConversionContext

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1087 · prototype

```
UNiagaraSystemConversionContext * UFXConverterUtilitiesLibrary::CreateSystemConversionContext(UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0362.md#sym-361274)

Комментарий исходника

```
Niagara System and Emitter Helpers
```

<a id="sym-361527"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataGpuProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1090 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataGpuProps(UParticleModuleTypeDataGpu * ParticleModule)
```

[Разбор связанной реализации](symbols-0362.md#sym-361275)

<a id="sym-361528"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataBeam2Props

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1093 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataBeam2Props(UParticleModuleTypeDataBeam2 * ParticleModule)
```

[Разбор связанной реализации](symbols-0362.md#sym-361276)

<a id="sym-361529"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataMeshProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1096 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataMeshProps(UParticleModuleTypeDataMesh * ParticleModule,UStaticMesh * & OutMesh,float & OutLODSizeScale,bool & bOutUseStaticMeshLODs,bool & bOutCastShadows,bool & bOutDoCollisions,TEnumAsByte<EMeshScreenAlignment> & OutMeshAlignment,bool & bOutOverrideMaterial,bool & bOutOverrideDefaultMotionBlurSettings,bool & bOutEnableMotionBlur,UDistribution * & OutRollPitchYawRange,TEnumAsByte<EParticleAxisLock> & OutAxisLockOption,bool & bOutCameraFacing,TEnumAsByte<EMeshCameraFacingUpAxis> & OutCameraFacingUpAxisOption_DEPRECATED,TEnumAsByte<EMeshCameraFacingOptions> & OutCameraFacingOption,bool & bOutApplyParticleRotationAsSpin,bool & bOutFacingCameraDirectionRatherThanPosition,bool & bOutCollisionsConsiderParticleSize)
```

[Разбор связанной реализации](symbols-0362.md#sym-361277)

<a id="sym-361530"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataRibbonClass

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1118 · prototype

```
UClass * UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataRibbonClass()
```

[Разбор связанной реализации](symbols-0362.md#sym-361278)

<a id="sym-361531"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataRibbonProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1121 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTypeDataRibbonProps(UParticleModuleTypeDataRibbon * ParticleModule,int32 & OutMaxTessellationBetweenParticles,int32 & OutSheetsPerTrail,int32 & OutMaxTrailCount,int32 & OutMaxParticleInTrailCount,bool & bOutDeadTrailsOnDeactivate,bool & bOutClipSourceSegment,bool & bOutEnablePreviousTangentRecalculation,bool & bOutTangentRecalculationEveryFrame,bool & bOutSpawnInitialParticle,TEnumAsByte<ETrailsRenderAxisOption> & OutRenderAxis,float & OutTangentSpawningScalar,bool & bOutRenderGeometry,bool & bOutRenderSpawnPoints,bool & bOutRenderTangents,bool & bOutRenderTessellation,float & OutTilingDistance,float & OutDistanceTessellationStepSize,bool & bOutEnableTangentDiffInterpScale,float & OutTangentTessellationScalar)
```

[Разбор связанной реализации](symbols-0362.md#sym-361279)

<a id="sym-361532"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSpawnProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1145 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSpawnProps(UParticleModuleSpawn * ParticleModuleSpawn,UDistribution * & OutRate,UDistribution * & OutRateScale,TEnumAsByte<EParticleBurstMethod> & OutBurstMethod,TArray<FParticleBurstBlueprint> & OutBurstList,UDistribution * & OutBurstScale,bool & bOutApplyGlobalSpawnRateScale,bool & bOutProcessSpawnRate,bool & bOutProcessSpawnBurst)
```

[Разбор связанной реализации](symbols-0362.md#sym-361280)

<a id="sym-361533"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSpawnPerUnitProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1158 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSpawnPerUnitProps(UParticleModuleSpawnPerUnit * ParticleModule,float & OutUnitScalar,float & OutMovementTolerance,UDistribution * & OutSpawnPerUnit,float & OutMaxFrameDistance,bool & bOutIgnoreSpawnRateWhenMoving,bool & bOutIgnoreMovementAlongX,bool & bOutIgnoreMovementAlongY,bool & bOutIgnoreMovementAlongZ,bool & bOutProcessSpawnRate,bool & bOutProcessBurstList)
```

[Разбор связанной реализации](symbols-0362.md#sym-361281)

<a id="sym-361534"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerRendererProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1173 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerRendererProps(UParticleModuleRequired * ParticleModuleRequired,UMaterialInterface * & OutMaterialInterface,TEnumAsByte<EParticleScreenAlignment> & OutScreenAlignment,int32 & OutSubImages_Horizontal,int32 & OutSubImages_Vertical,TEnumAsByte<EParticleSortMode> & OutSortMode,TEnumAsByte<EParticleSubUVInterpMethod> & OutInterpolationMethod,uint8 & bOutRemoveHMDRoll,float & OutMinFacingCameraBlendDistance,float & OutMaxFacingCameraBlendDistance,UTexture2D * & OutCutoutTexture,TEnumAsByte<ESubUVBoundingVertexCount> & OutBoundingMode,TEnumAsByte<EOpacitySourceMode> & OutOpacitySourceMode,TEnumAsByte<EEmitterNormalsMode> & OutEmitterNormalsMode,float & OutAlphaThreshold)
```

[Разбор связанной реализации](symbols-0362.md#sym-361282)

<a id="sym-361535"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerModuleProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1192 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerModuleProps(UParticleModuleRequired * ParticleModuleRequired,bool & bOutOrbitModuleAffectsVelocityAlignment,float & OutRandomImageTime,int32 & OutRandomImageChanges,bool & bOutOverrideSystemMacroUV,FVector & OutMacroUVPosition,float & OutMacroUVRadius)
```

[Разбор связанной реализации](symbols-0362.md#sym-361283)

<a id="sym-361536"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerEmitterProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1203 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRequiredPerEmitterProps(UParticleModuleRequired * ParticleModuleRequired,FVector & OutEmitterOrigin,FRotator & OutEmitterRotation,bool & bOutUseLocalSpace,bool & bOutKillOnDeactivate,bool & bOutKillOnCompleted,bool & bOutUseLegacyEmitterTime,bool & bOutEmitterDurationUseRange,float & OutEmitterDuration,float & OutEmitterDurationLow,bool & bOUtEmitterDelayUseRange,bool & bOutDelayFirstLoopOnly,float & OutEmitterDelay,float & OutEmitterDelayLow,bool & bOutDurationRecalcEachLoop,int32 & OutEmitterLoops)
```

[Разбор связанной реализации](symbols-0362.md#sym-361284)

<a id="sym-361537"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleColorProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1223 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleColorProps(UParticleModuleColor * ParticleModule,UDistribution * & OutStartColor,UDistribution * & OutStartAlpha,bool & bOutClampAlpha)
```

[Разбор связанной реализации](symbols-0362.md#sym-361285)

<a id="sym-361538"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleColorOverLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1226 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleColorOverLifeProps(UParticleModuleColorOverLife * ParticleModule,UDistribution * & OutColorOverLife,UDistribution * & OutAlphaOverLife,bool & bOutClampAlpha)
```

[Разбор связанной реализации](symbols-0362.md#sym-361286)

<a id="sym-361539"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLifetimeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1229 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLifetimeProps(UParticleModuleLifetime * ParticleModule,UDistribution * & OutLifetime)
```

[Разбор связанной реализации](symbols-0362.md#sym-361287)

<a id="sym-361540"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSizeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1232 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSizeProps(UParticleModuleSize * ParticleModule,UDistribution * & OutStartSize)
```

[Разбор связанной реализации](symbols-0362.md#sym-361288)

<a id="sym-361541"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVelocityProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1235 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVelocityProps(UParticleModuleVelocity * ParticleModule,UDistribution * & OutStartVelocity,UDistribution * & OutStartVelocityRadial,bool & bOutInWorldSpace,bool & bOutApplyOwnerScale)
```

[Разбор связанной реализации](symbols-0362.md#sym-361289)

<a id="sym-361542"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVelocityConeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1238 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVelocityConeProps(UParticleModuleVelocityCone * ParticleModule,UDistribution * & OutAngleDistribution,UDistribution * & OutVelocityDistribution,FVector & OutDirection,bool & bOutWorldSpace,bool & bOutApplyOwnerScale)
```

[Разбор связанной реализации](symbols-0362.md#sym-361290)

<a id="sym-361543"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVelocityOverLifetimeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1241 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVelocityOverLifetimeProps(UParticleModuleVelocityOverLifetime * ParticleModule,UDistribution * & OutVelOverLife,bool & bOutAbsolute,bool & bOutInWorldSpace,bool & bOutApplyOwnerScale)
```

[Разбор связанной реализации](symbols-0362.md#sym-361291)

<a id="sym-361544"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleConstantAccelerationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1250 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleConstantAccelerationProps(UParticleModuleAccelerationConstant * ParticleModule,FVector & OutConstAcceleration)
```

[Разбор связанной реализации](symbols-0362.md#sym-361292)

<a id="sym-361545"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveSphereProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1253 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveSphereProps(UParticleModuleLocationPrimitiveSphere * ParticleModule,UDistribution * & OutStartRadius,bool & bOutPositiveX,bool & bOutPositiveY,bool & bOutPositiveZ,bool & bOutNegativeX,bool & bOutNegativeY,bool & bOutNegativeZ,bool & bOutSurfaceOnly,bool & bOutVelocity,UDistribution * & OutVelocityScale,UDistribution * & OutStartLocation)
```

[Разбор связанной реализации](symbols-0362.md#sym-361293)

<a id="sym-361546"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveCylinderProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1269 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveCylinderProps(UParticleModuleLocationPrimitiveCylinder * ParticleModule,bool & bOutRadialVelocity,UDistribution * & OutStartRadius,UDistribution * & OutStartHeight,TEnumAsByte<CylinderHeightAxis> & OutHeightAxis,bool & bOutPositiveX,bool & bOutPositiveY,bool & bOutPositiveZ,bool & bOutNegativeX,bool & bOutNegativeY,bool & bOutNegativeZ,bool & bOutSurfaceOnly,bool & bOutVelocity,UDistribution * & OutVelocityScale,UDistribution * & OutStartLocation)
```

[Разбор связанной реализации](symbols-0362.md#sym-361294)

<a id="sym-361547"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleOrientationAxisLockProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1288 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleOrientationAxisLockProps(UParticleModuleOrientationAxisLock * ParticleModule,TEnumAsByte<EParticleAxisLock> & OutLockAxisFlags)
```

[Разбор связанной реализации](symbols-0362.md#sym-361296)

<a id="sym-361548"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVelocityInheritParentProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1291 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVelocityInheritParentProps(UParticleModuleVelocityInheritParent * ParticleModule,UDistribution * & OutScale,bool & bOutInWorldSpace,bool & bOutApplyOwnerScale)
```

[Разбор связанной реализации](symbols-0362.md#sym-361295)

<a id="sym-361549"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1299 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationProps(UParticleModuleMeshRotation * ParticleModule,UDistribution * & OutStartRotation,bool & bOutInheritParentRotation)
```

[Разбор связанной реализации](symbols-0362.md#sym-361297)

<a id="sym-361550"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleCollisionProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1302 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleCollisionProps(UParticleModuleCollision * ParticleModule,UDistribution * & OutDampingFactor,UDistribution * & OutDampingFactorRotation,UDistribution * & OutMaxCollisions,TEnumAsByte<EParticleCollisionComplete> & OutCollisionCompleteOption,TArray<TEnumAsByte<EObjectTypeQuery>> & OutCollisionTypes,bool & bOutApplyPhysics,bool & bOutIgnoreTriggerVolumes,UDistribution * & OutParticleMass,float & OutDirScalar,bool & bOutPawnsDoNotDecrementCount,bool & bOutOnlyVerticalNormalsDecrementCount,float & OutVerticalFudgeFactor,UDistribution * & OutDelayAmount,bool & bOutDropDetail,bool & bOutCollideOnlyIfVisible,bool & bOutIgnoreSourceActor,float & OutMaxCollisionDistance)
```

[Разбор связанной реализации](symbols-0362.md#sym-361298)

<a id="sym-361551"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSizeScaleProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1324 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSizeScaleProps(UParticleModuleSizeScale * ParticleModule,UDistribution * & OutSizeScale)
```

[Разбор связанной реализации](symbols-0362.md#sym-361299)

<a id="sym-361552"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSizeScaleBySpeedProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1327 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSizeScaleBySpeedProps(UParticleModuleSizeScaleBySpeed * ParticleModule,FVector2D & OutSpeedScale,FVector2D & OutMaxScale)
```

[Разбор связанной реализации](symbols-0362.md#sym-361300)

<a id="sym-361553"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVectorFieldLocalProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1330 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVectorFieldLocalProps(UParticleModuleVectorFieldLocal * ParticleModule,UVectorField * OutVectorField,FVector & OutRelativeTranslation,FRotator & OutRelativeRotation,FVector & OutRelativeScale3D,float & OutIntensity,float & OutTightness,bool & bOutIgnoreComponentTransform,bool & bOutTileX,bool & bOutTileY,bool & bOutTileZ,bool & bOutUseFixDT)
```

[Разбор связанной реализации](symbols-0362.md#sym-361301)

<a id="sym-361554"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleVectorFieldRotationRateProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1346 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleVectorFieldRotationRateProps(UParticleModuleVectorFieldRotationRate * ParticleModule,FVector & OutRotationRate)
```

[Разбор связанной реализации](symbols-0362.md#sym-361302)

<a id="sym-361555"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleOrbitProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1349 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleOrbitProps(UParticleModuleOrbit * ParticleModule,TEnumAsByte<EOrbitChainMode> & OutChainMode,UDistribution * & OutOffsetAmount,FOrbitOptionsBP & OutOffsetOptions,UDistribution * & OutRotationAmount,FOrbitOptionsBP & OutRotationOptions,UDistribution * & OutRotationRateAmount,FOrbitOptionsBP & OutRotationRateOptions)
```

[Разбор связанной реализации](symbols-0362.md#sym-361303)

<a id="sym-361556"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSizeMultiplyLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1361 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSizeMultiplyLifeProps(UParticleModuleSizeMultiplyLife * ParticleModule,UDistribution * & OutLifeMultiplier,bool & OutMultiplyX,bool & OutMultiplyY,bool & OutMultiplyZ)
```

[Разбор связанной реализации](symbols-0362.md#sym-361304)

<a id="sym-361557"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleColorScaleOverLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1370 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleColorScaleOverLifeProps(UParticleModuleColorScaleOverLife * ParticleModule,UDistribution * & OutColorScaleOverLife,UDistribution * & OutAlphaScaleOverLife,bool & bOutEmitterTime)
```

[Разбор связанной реализации](symbols-0362.md#sym-361305)

<a id="sym-361558"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRotationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1378 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRotationProps(UParticleModuleRotation * ParticleModule,UDistribution * & OutStartRotation)
```

[Разбор связанной реализации](symbols-0362.md#sym-361306)

<a id="sym-361559"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRotationRateProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1381 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRotationRateProps(UParticleModuleRotationRate * ParticleModule,UDistribution * & OutStartRotationRate)
```

[Разбор связанной реализации](symbols-0362.md#sym-361307)

<a id="sym-361560"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRotationRateMultiplyLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1384 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRotationRateMultiplyLifeProps(UParticleModuleRotationRateMultiplyLife * ParticleModule,UDistribution * & OutLifeMultiplier)
```

[Разбор связанной реализации](symbols-0362.md#sym-361308)

<a id="sym-361561"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1387 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateProps(UParticleModuleMeshRotationRate * ParticleModule,UDistribution * & OutStartRotationRate)
```

[Разбор связанной реализации](symbols-0362.md#sym-361309)

<a id="sym-361562"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleRotationOverLifetimeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1390 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleRotationOverLifetimeProps(UParticleModuleRotationOverLifetime * ParticleModule,UDistribution * & OutRotationOverLife,bool & bOutScale)
```

[Разбор связанной реализации](symbols-0362.md#sym-361310)

<a id="sym-361563"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateMultiplyLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1393 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateMultiplyLifeProps(UParticleModuleMeshRotationRateMultiplyLife * ParticleModule,UDistribution * & OutLifeMultiplier)
```

[Разбор связанной реализации](symbols-0362.md#sym-361311)

<a id="sym-361564"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateOverLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1396 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshRotationRateOverLifeProps(UParticleModuleMeshRotationRateOverLife * ParticleModule,UDistribution * & OutRotRate,bool & bOutScaleRotRate)
```

[Разбор связанной реализации](symbols-0362.md#sym-361312)

<a id="sym-361565"></a>

## UFXConverterUtilitiesLibrary::GetParticleModulePivotOffsetProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1399 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModulePivotOffsetProps(UParticleModulePivotOffset * ParticleModule,FVector2D & OutPivotOffset)
```

[Разбор связанной реализации](symbols-0362.md#sym-361313)

<a id="sym-361566"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSubUVProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1402 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSubUVProps(UParticleModuleSubUV * ParticleModule,USubUVAnimation * & OutAnimation,UDistribution * & OutSubImageIndex,bool & bOutUseRealTime)
```

[Разбор связанной реализации](symbols-0362.md#sym-361314)

<a id="sym-361567"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleCameraOffsetProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1410 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleCameraOffsetProps(UParticleModuleCameraOffset * ParticleModule,UDistribution * & OutCameraOffset,bool & bOutSpawnTimeOnly,TEnumAsByte<EParticleCameraOffsetUpdateMethod> & OutUpdateMethod)
```

[Разбор связанной реализации](symbols-0362.md#sym-361315)

<a id="sym-361568"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleSubUVMovieProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1418 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleSubUVMovieProps(UParticleModuleSubUVMovie * ParticleModule,bool & bOutUseEmitterTime,UDistribution * & OutFrameRate,int32 & OutStartingFrame)
```

[Разбор связанной реализации](symbols-0362.md#sym-361316)

<a id="sym-361569"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleParameterDynamicProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1426 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleParameterDynamicProps(UParticleModuleParameterDynamic * ParticleModule,TArray<FEmitterDynamicParameterBP> & OutDynamicParams,bool & bOutUsesVelocity)
```

[Разбор связанной реализации](symbols-0362.md#sym-361317)

<a id="sym-361570"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationDragProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1429 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationDragProps(UParticleModuleAccelerationDrag * ParticleModule,UDistribution * & OutDragCoefficientRaw)
```

[Разбор связанной реализации](symbols-0362.md#sym-361318)

<a id="sym-361571"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationDragScaleOverLifeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1432 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationDragScaleOverLifeProps(UParticleModuleAccelerationDragScaleOverLife * ParticleModule,UDistribution * & OutDragScaleRaw)
```

[Разбор связанной реализации](symbols-0362.md#sym-361319)

<a id="sym-361572"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1435 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationProps(UParticleModuleAcceleration * ParticleModule,UDistribution * & OutAcceleration,bool & bOutApplyOwnerScale)
```

[Разбор связанной реализации](symbols-0362.md#sym-361320)

<a id="sym-361573"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationOverLifetimeProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1438 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAccelerationOverLifetimeProps(UParticleModuleAccelerationOverLifetime * ParticleModule,UDistribution * & OutAccelOverLife)
```

[Разбор связанной реализации](symbols-0362.md#sym-361321)

<a id="sym-361574"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleTrailSourceProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1441 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleTrailSourceProps(UParticleModuleTrailSource * ParticleModule,TEnumAsByte<ETrail2SourceMethod> & OutSourceMethod,FName & OutSourceName,UDistribution * & OutSourceStrength,bool & bOutLockSourceStrength,int32 & OutSourceOffsetCount,TArray<FVector> & OutSourceOffsetDefaults,TEnumAsByte<EParticleSourceSelectionMethod> & OutSelectionMethod,bool & bOutInheritRotation)
```

[Разбор связанной реализации](symbols-0362.md#sym-361322)

<a id="sym-361575"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAttractorParticleProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1454 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAttractorParticleProps(UParticleModuleAttractorParticle * ParticleModule,FName & OutEmitterName,UDistribution * & OutRange,bool & bOutStrengthByDistance,UDistribution * & OutStrength,bool & bOutAffectBaseVelocity,TEnumAsByte<EAttractorParticleSelectionMethod> & OutSelectionMethod,bool & bOutRenewSource,bool & bOutInheritSourceVelocity)
```

[Разбор связанной реализации](symbols-0362.md#sym-361323)

<a id="sym-361576"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAttractorPointProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1466 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAttractorPointProps(UParticleModuleAttractorPoint * ParticleModule,UDistribution * & OutPosition,UDistribution * & OutRange,UDistribution * & OutStrength,bool & boutStrengthByDistance,bool & bOutAffectsBaseVelocity,bool & bOutOverrideVelocity,bool & bOutUseWorldSpacePosition,bool & bOutPositiveX,bool & bOutPositiveY,bool & bOutPositiveZ,bool & bOutNegativeX,bool & bOutNegativeY,bool & bOutNegativeZ)
```

[Разбор связанной реализации](symbols-0362.md#sym-361324)

<a id="sym-361577"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleAttractorLineProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1484 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleAttractorLineProps(UParticleModuleAttractorLine * ParticleModule,FVector & OutStartPoint,FVector & OutEndPoint,UDistribution * & OutRange,UDistribution * & OutStrength)
```

[Разбор связанной реализации](symbols-0362.md#sym-361325)

<a id="sym-361578"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationDirectProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1493 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationDirectProps(UParticleModuleLocationDirect * ParticleModule,UDistribution * & OutLocation,UDistribution * & OutLocationOffset,UDistribution * & OutScaleFactor)
```

[Разбор связанной реализации](symbols-0362.md#sym-361326)

<a id="sym-361579"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1501 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationProps(UParticleModuleLocation * ParticleModule,UDistribution * & OutStartLocation,float & OutDistributeOverNPoints,float & OutDistributeThreshold)
```

[Разбор связанной реализации](symbols-0362.md#sym-361327)

<a id="sym-361580"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationBoneSocketProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1509 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationBoneSocketProps(UParticleModuleLocationBoneSocket * ParticleModule,TEnumAsByte<ELocationBoneSocketSource> & OutSourceType,FVector & OutUniversalOffset,TArray<FLocationBoneSocketInfoBP> & OutSourceLocations,TEnumAsByte<ELocationBoneSocketSelectionMethod> & OutSelectionMethod,bool & bOutUpdatePositionEachFrame,bool & bOutOrientMeshEmitters,bool & bOutInheritBoneVelocity,float & OutInheritVelocityScale,FName & OutSkelMeshActorParamName,int32 & OutNumPreSelectedIndices,USkeletalMesh * & OutEditorSkelMesh)
```

[Разбор связанной реализации](symbols-0362.md#sym-361328)

<a id="sym-361581"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationWorldOffsetProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1525 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationWorldOffsetProps(UParticleModuleLocationWorldOffset * ParticleModule,UDistribution * & OutStartLocation,float & OutDistributeOverNPoints,float & OutDistributeThreshold)
```

[Разбор связанной реализации](symbols-0362.md#sym-361329)

<a id="sym-361582"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationSkelVertSurfaceProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1533 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationSkelVertSurfaceProps(UParticleModuleLocationSkelVertSurface * ParticleModule,TEnumAsByte<ELocationSkelVertSurfaceSource> & OutSourceType,FVector & OutUniversalOffset,bool & bOutUpdatePositionEachFrame,bool & bOutOrientMeshEmitters,bool & bOutInheritBoneVelocity,float & OutInheritVelocityScale,FName & OutSkelMeshActorParamName,USkeletalMesh * & OutEditorSkelMesh,TArray<FName> & OutValidAssociatedBones,bool & bOutEnforceNormalCheck,FVector & OutNormalToCompare,float & OutNormalCheckToleranceDegrees,float & OutNormalCheckTolerance,TArray<int32> & OutValidMaterialIndices,bool & bOutInheritVertexColor,bool & bOutInheritUV,int32 & OutInheritUVChannel)
```

[Разбор связанной реализации](symbols-0362.md#sym-361330)

<a id="sym-361583"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleKillBoxProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1555 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleKillBoxProps(UParticleModuleKillBox * ParticleModule,UDistribution * & OutLowerLeftCorner,UDistribution * & OutUpperRightCorner,bool & bOutWorldSpaceCoords,bool & bOutKillInside,bool & bOutAxisAlignedAndFixedSize)
```

[Разбор связанной реализации](symbols-0362.md#sym-361331)

<a id="sym-361584"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLightProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1565 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLightProps(UParticleModuleLight * ParticleModule,bool & bOutUseInverseSquaredFalloff,bool & bOutAffectsTranslucency,bool & bOutPreviewLightRadius,float & OutSpawnFraction,UDistribution * & OutColorScaleOverLife,UDistribution * & OutBrightnessOverLife,UDistribution * & OutRadiusScale,UDistribution * & OutLightExponent,FLightingChannels & OutLightingChannels,float & OutVolumetricScatteringIntensity,bool & bOutHighQualityLights,bool & bOutShadowCastingLights)
```

[Разбор связанной реализации](symbols-0362.md#sym-361332)

<a id="sym-361585"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleMeshMaterialProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1582 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleMeshMaterialProps(UParticleModuleMeshMaterial * ParticleModule,TArray<UMaterialInterface * > & OutMeshMaterials)
```

[Разбор связанной реализации](symbols-0362.md#sym-361333)

<a id="sym-361586"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleBeamSourceProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1585 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleBeamSourceProps(UParticleModuleBeamSource * ParticleModule,UDistribution * & OutSource,bool & bOutSourceAbsolute)
```

[Разбор связанной реализации](symbols-0362.md#sym-361334)

<a id="sym-361587"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleBeamTargetProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1587 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleBeamTargetProps(UParticleModuleBeamTarget * ParticleModule,UDistribution * & OutTarget,bool & bOutTargetAbsolute)
```

[Разбор связанной реализации](symbols-0362.md#sym-361335)

<a id="sym-361588"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleBeamNoiseProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1589 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleBeamNoiseProps(UParticleModuleBeamNoise * ParticleModule)
```

[Разбор связанной реализации](symbols-0362.md#sym-361336)

<a id="sym-361589"></a>

## UFXConverterUtilitiesLibrary::SetMeshRendererMaterialOverridesFromCascade

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1592 · prototype

```
void UFXConverterUtilitiesLibrary::SetMeshRendererMaterialOverridesFromCascade(UNiagaraMeshRendererProperties * MeshRendererProps,TArray<UMaterialInterface * > MeshMaterials)
```

[Разбор связанной реализации](symbols-0362.md#sym-361337)

<a id="sym-361590"></a>

## UFXConverterUtilitiesLibrary::GetDistributionMinMaxValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1596 · prototype

```
void UFXConverterUtilitiesLibrary::GetDistributionMinMaxValues(UDistribution * Distribution,bool & bOutSuccess,FVector & OutMinValue,FVector & OutMaxValue)
```

[Разбор связанной реализации](symbols-0362.md#sym-361338)

Комментарий исходника

```
Cascade Distribution Getters
```

<a id="sym-361591"></a>

## UFXConverterUtilitiesLibrary::GetDistributionLockedAxes

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1604 · prototype

```
TArray<TEnumAsByte<EDistributionVectorLockFlags>> UFXConverterUtilitiesLibrary::GetDistributionLockedAxes(UDistribution * Distribution)
```

[Разбор связанной реализации](symbols-0362.md#sym-361339)

<a id="sym-361592"></a>

## UFXConverterUtilitiesLibrary::GetDistributionType

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1607 · prototype

```
void UFXConverterUtilitiesLibrary::GetDistributionType(UDistribution * Distribution,EDistributionType & OutDistributionType,EDistributionValueType & OutCascadeDistributionValueType)
```

[Разбор связанной реализации](symbols-0362.md#sym-361340)

<a id="sym-361593"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionConstValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1614 · prototype

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionConstValues(UDistributionFloatConstant * Distribution,float & OutConstFloat)
```

[Разбор связанной реализации](symbols-0362.md#sym-361341)

<a id="sym-361594"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionConstValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1617 · prototype

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionConstValues(UDistributionVectorConstant * Distribution,FVector & OutConstVector)
```

[Разбор связанной реализации](symbols-0362.md#sym-361342)

<a id="sym-361595"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionUniformValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1620 · prototype

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionUniformValues(UDistributionFloatUniform * Distribution,float & OutMin,float & OutMax)
```

[Разбор связанной реализации](symbols-0362.md#sym-361343)

<a id="sym-361596"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionUniformValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1623 · prototype

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionUniformValues(UDistributionVectorUniform * Distribution,FVector & OutMin,FVector & OutMax)
```

[Разбор связанной реализации](symbols-0362.md#sym-361344)

<a id="sym-361597"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionConstCurveValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1626 · prototype

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionConstCurveValues(UDistributionFloatConstantCurve * Distribution,FInterpCurveFloat & OutInterpCurveFloat)
```

[Разбор связанной реализации](symbols-0362.md#sym-361345)

<a id="sym-361598"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionConstCurveValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1629 · prototype

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionConstCurveValues(UDistributionVectorConstantCurve * Distribution,FInterpCurveVector & OutInterpCurveVector)
```

[Разбор связанной реализации](symbols-0362.md#sym-361346)

<a id="sym-361599"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionUniformCurveValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1632 · prototype

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionUniformCurveValues(UDistributionFloatUniformCurve * Distribution,FInterpCurveVector2D & OutInterpCurveVector2D)
```

[Разбор связанной реализации](symbols-0362.md#sym-361347)

<a id="sym-361600"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionUniformCurveValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1635 · prototype

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionUniformCurveValues(UDistributionVectorUniformCurve * Distribution,FInterpCurveTwoVectors & OutInterpCurveTwoVectors)
```

[Разбор связанной реализации](symbols-0362.md#sym-361348)

<a id="sym-361601"></a>

## UFXConverterUtilitiesLibrary::GetFloatDistributionParameterValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1638 · prototype

```
void UFXConverterUtilitiesLibrary::GetFloatDistributionParameterValues(UDistributionFloatParameterBase * Distribution,FName & OutParameterName,float & OutMinInput,float & OutMaxInput,float & OutMinOutput,float & OutMaxOutput)
```

[Разбор связанной реализации](symbols-0362.md#sym-361349)

<a id="sym-361602"></a>

## UFXConverterUtilitiesLibrary::GetVectorDistributionParameterValues

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1641 · prototype

```
void UFXConverterUtilitiesLibrary::GetVectorDistributionParameterValues(UDistributionVectorParameterBase * Distribution,FName & OutParameterName,FVector & OutMinInput,FVector & OutMaxInput,FVector & OutMinOutput,FVector & OutMaxOutput)
```

[Разбор связанной реализации](symbols-0362.md#sym-361350)

<a id="sym-361603"></a>

## UFXConverterUtilitiesLibrary::KeysFromInterpCurveFloat

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1646 · prototype

```
TArray<FRichCurveKeyBP> UFXConverterUtilitiesLibrary::KeysFromInterpCurveFloat(FInterpCurveFloat Curve)
```

[Разбор связанной реализации](symbols-0362.md#sym-361351)

Комментарий исходника

```
Cascade curve helpers
```

<a id="sym-361604"></a>

## UFXConverterUtilitiesLibrary::KeysFromInterpCurveVector

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1649 · prototype

```
TArray<FRichCurveKeyBP> UFXConverterUtilitiesLibrary::KeysFromInterpCurveVector(FInterpCurveVector Curve,int32 ComponentIdx)
```

[Разбор связанной реализации](symbols-0362.md#sym-361352)

<a id="sym-361605"></a>

## UFXConverterUtilitiesLibrary::KeysFromInterpCurveVector2D

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1652 · prototype

```
TArray<FRichCurveKeyBP> UFXConverterUtilitiesLibrary::KeysFromInterpCurveVector2D(FInterpCurveVector2D Curve,int32 ComponentIdx)
```

[Разбор связанной реализации](symbols-0362.md#sym-361353)

<a id="sym-361606"></a>

## UFXConverterUtilitiesLibrary::KeysFromInterpCurveTwoVectors

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1655 · prototype

```
TArray<FRichCurveKeyBP> UFXConverterUtilitiesLibrary::KeysFromInterpCurveTwoVectors(FInterpCurveTwoVectors Curve,int32 ComponentIdx)
```

[Разбор связанной реализации](symbols-0362.md#sym-361354)

<a id="sym-361607"></a>

## UFXConverterUtilitiesLibrary::GetNiagaraScriptInputTypeName

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1659 · prototype

```
FName UFXConverterUtilitiesLibrary::GetNiagaraScriptInputTypeName(ENiagaraScriptInputType InputType)
```

[Разбор связанной реализации](symbols-0362.md#sym-361233)

Комментарий исходника

```
Code only utilities
```

<a id="sym-361608"></a>

## UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveBaseProps

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1663 · prototype

```
void UFXConverterUtilitiesLibrary::GetParticleModuleLocationPrimitiveBaseProps(UParticleModuleLocationPrimitiveBase * ParticleModule,bool & bOutPositiveX,bool & bOutPositiveY,bool & bOutPositiveZ,bool & bOutNegativeX,bool & bOutNegativeY,bool & bOutNegativeZ,bool & bOutSurfaceOnly,bool & bOutVelocity,UDistribution * & OutVelocityScale,UDistribution * & OutStartLocation)
```

[Разбор связанной реализации](symbols-0362.md#sym-361234)

Комментарий исходника

```
Internal cascade module getters
```

<a id="sym-361609"></a>

## UConvertCascadeToNiagaraResults::Init

Plugins/FX/CascadeToNiagaraConverter/Source/CascadeToNiagaraConverter/Public/NiagaraStackGraphUtilitiesAdapterLibrary.h, строка 1688 · function

```
void UConvertCascadeToNiagaraResults::Init()
```

AST · строки 1688–1688

```
1688 Записывает в bCancelledByUser значение false
1688 Записывает в bCancelledByPythonError значение true
```

<a id="sym-361610"></a>

## FExampleCustomDataInterfaceModule::StartupModule

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/ExampleCustomDataInterface.cpp, строка 11 · function

```
void FExampleCustomDataInterfaceModule::StartupModule()
```

AST · строки 11–16

```
14 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("ExampleCustomDataInterface"))->GetBaseDir(), TEXT("Shaders"));
15 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/ExampleCustomDataInterface"), PluginShaderDir)
```

<a id="sym-361611"></a>

## FExampleCustomDataInterfaceModule::ShutdownModule

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/ExampleCustomDataInterface.cpp, строка 18 · function

```
void FExampleCustomDataInterfaceModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-361612"></a>

## FNDIMousePositionProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 31 · function

```
int32 FNDIMousePositionProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNDIMousePositionInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает sizeof(FNDIMousePositionInstanceData)
```

<a id="sym-361613"></a>

## FNDIMousePositionProxy::ProvidePerInstanceDataForRenderThread

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 33 · function

```
void FNDIMousePositionProxy::ProvidePerInstanceDataForRenderThread(void * InDataForRenderThread,void * InDataFromGameThread,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 33–41

```
36 Объявляет — FNDIMousePositionInstanceData* DataForRenderThread = new (InDataForRenderThread) FNDIMousePositionInstanceData();
39 Объявляет — const FNDIMousePositionInstanceData* DataFromGameThread = static_cast<FNDIMousePositionInstanceData*>(InDataFromGameThread);
40 Записывает в *DataForRenderThread значение *DataFromGameThread
```

<a id="sym-361614"></a>

## FNDIMousePositionProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 43 · function

```
void FNDIMousePositionProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & InstanceID)
```

AST · строки 43–51

```
45 Объявляет — FNDIMousePositionInstanceData* InstanceDataFromGT = static_cast<FNDIMousePositionInstanceData*>(PerInstanceData);
46 Объявляет — FNDIMousePositionInstanceData& InstanceData = SystemInstancesToInstanceData_RT.FindOrAdd(InstanceID);
47 Записывает в InstanceData значение *InstanceDataFromGT
50 Вызывает InstanceDataFromGT->~FNDIMousePositionInstanceData()
```

<a id="sym-361615"></a>

## UNiagaraDataInterfaceMousePosition::InitPerInstanceData

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 58 · function

```
bool UNiagaraDataInterfaceMousePosition::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 58–63

```
60 Объявляет — FNDIMousePositionInstanceData* InstanceData = new (PerInstanceData) FNDIMousePositionInstanceData;
61 Записывает в InstanceData->MousePos значение FVector2f::ZeroVector
62 Возвращает true
```

<a id="sym-361616"></a>

## UNiagaraDataInterfaceMousePosition::DestroyPerInstanceData

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 66 · function

```
void UNiagaraDataInterfaceMousePosition::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 66–78

```
68 Объявляет — FNDIMousePositionInstanceData* InstanceData = static_cast<FNDIMousePositionInstanceData*>(PerInstanceData);
69 Вызывает InstanceData->~FNDIMousePositionInstanceData()
71 Вызывает ENQUEUE_RENDER_COMMAND(RemoveProxy) ( [RT_Proxy=GetProxyAs<FNDIMousePositionProxy>(), InstanceID=SystemInstance->GetId()](FRHICommandListImmediate& CmdList) { RT_Proxy->SystemInstancesToInstanceData_RT.Remove(InstanceID); } )
```

<a id="sym-361617"></a>

## UNiagaraDataInterfaceMousePosition::DestroyPerInstanceData::__anon3260437c0102

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 74 · function

```
UNiagaraDataInterfaceMousePosition::DestroyPerInstanceData::__anon3260437c0102(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [RT_Proxy=GetProxyAs<FNDIMousePositionProxy>(), InstanceID=SystemInstance->GetId()]
75 Вызывает RT_Proxy->SystemInstancesToInstanceData_RT.Remove(InstanceID)
```

<a id="sym-361618"></a>

## UNiagaraDataInterfaceMousePosition::PerInstanceDataSize

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 80 · function

```
int32 UNiagaraDataInterfaceMousePosition::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIMousePositionInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает sizeof(FNDIMousePositionInstanceData)
```

<a id="sym-361619"></a>

## UNiagaraDataInterfaceMousePosition::PerInstanceTick

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 87 · function

```
bool UNiagaraDataInterfaceMousePosition::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 87–119

```
89 Вызывает check(SystemInstance)
90 Объявляет — FNDIMousePositionInstanceData* InstanceData = static_cast<FNDIMousePositionInstanceData*>(PerInstanceData);
91 Если (!InstanceData)
93   Возвращает true
96 Записывает в InstanceData->MousePos значение FVector2f::ZeroVector
99 Объявляет — UWorld* World = SystemInstance->GetWorld();
100 Если (World && World->GetNumPlayerControllers() > 0)
102   Объявляет — APlayerController* Controller = World->GetFirstPlayerController();
103   Вызывает Controller->GetMousePosition(InstanceData->MousePos.X, InstanceData->MousePos.Y)
104   Вызывает Controller->GetViewportSize(InstanceData->ScreenSize.X, InstanceData->ScreenSize.Y)
105   Возвращает false
108 Ветка препроцессора — #if WITH_EDITORONLY_DATA
110   Если (GCurrentLevelEditingViewportClient)
112     Записывает в InstanceData->MousePos.X значение GCurrentLevelEditingViewportClient->Viewport->GetMouseX()
113     Записывает в InstanceData->MousePos.Y значение GCurrentLevelEditingViewportClient->Viewport->GetMouseY()
114     Записывает в InstanceData->ScreenSize значение GCurrentLevelEditingViewportClient->Viewport->GetSizeXY()
118 Возвращает false
```

<a id="sym-361620"></a>

## UNiagaraDataInterfaceMousePosition::ProvidePerInstanceDataForRenderThread

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 121 · function

```
void UNiagaraDataInterfaceMousePosition::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

Передаёт управление FNDIMousePositionProxy::ProvidePerInstanceDataForRenderThread с аргументами DataForRenderThread, PerInstanceData, SystemInstance. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает FNDIMousePositionProxy::ProvidePerInstanceDataForRenderThread(DataForRenderThread, PerInstanceData, SystemInstance)
```

<a id="sym-361621"></a>

## UNiagaraDataInterfaceMousePosition::UNiagaraDataInterfaceMousePosition

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 126 · function

```
UNiagaraDataInterfaceMousePosition::UNiagaraDataInterfaceMousePosition(FObjectInitializer const & ObjectInitializer)
```

AST · строки 126–130

```
127 Инициализирует — : Super(ObjectInitializer)
129 Вызывает Proxy.Reset(new FNDIMousePositionProxy())
```

<a id="sym-361622"></a>

## UNiagaraDataInterfaceMousePosition::PostInitProperties

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 133 · function

```
void UNiagaraDataInterfaceMousePosition::PostInitProperties()
```

AST · строки 133–142

```
135 Вызывает Super::PostInitProperties()
137 Если (HasAnyFlags(RF_ClassDefaultObject))
139   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
140   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-361623"></a>

## UNiagaraDataInterfaceMousePosition::GetFunctionsInternal

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 146 · function

```
void UNiagaraDataInterfaceMousePosition::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 146–157

```
148 Объявляет — FNiagaraFunctionSignature Sig;
149 Записывает в Sig.Name значение GetMousePositionName
150 Записывает в Sig.Description значение LOCTEXT("GetMousePositionNameFunctionDescription", "Returns the mouse position in screen space.")
151 Записывает в Sig.bMemberFunction значение true
152 Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("MousePosition interface")))
153 Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Normalized")))
154 Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("PosX")), LOCTEXT("MousePosXDescription", "Returns the x coordinates in pixels or 0-1 range if normalized"))
155 Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("PosY")), LOCTEXT("MousePosYDescription", "Returns the y coordinates in pixels or 0-1 range if normalized"))
156 Вызывает OutFunctions.Add(Sig)
```

<a id="sym-361624"></a>

## UNiagaraDataInterfaceMousePosition::GetVMExternalFunction

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 161 · function

```
void UNiagaraDataInterfaceMousePosition::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 161–171

```
163 Если (BindingInfo.Name == GetMousePositionName)
165   Записывает в OutFunc значение FVMExternalFunction::CreateLambda([this](FVectorVMExternalFunctionContext& Context) { this->GetMousePositionVM(Context); })
167 Иначе
169   Вызывает UE_LOGF(LogTemp, Display, "Could not find data interface external function in %ls. Received Name: %ls", *GetPathNameSafe(this), *BindingInfo.Name.ToString())
```

<a id="sym-361625"></a>

## UNiagaraDataInterfaceMousePosition::GetVMExternalFunction::__anon3260437c0202

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 165 · function

```
UNiagaraDataInterfaceMousePosition::GetVMExternalFunction::__anon3260437c0202(FVectorVMExternalFunctionContext& Context)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [this]
165 Вызывает this->GetMousePositionVM(Context)
```

<a id="sym-361626"></a>

## UNiagaraDataInterfaceMousePosition::GetMousePositionVM

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 174 · function

```
void UNiagaraDataInterfaceMousePosition::GetMousePositionVM(FVectorVMExternalFunctionContext & Context)
```

AST · строки 174–198

```
176 Объявляет — VectorVM::FUserPtrHandler<FNDIMousePositionInstanceData> InstData(Context);
177 Объявляет — FNDIInputParam<bool> InNormalized(Context);
178 Объявляет — FNDIOutputParam<float> OutPosX(Context);
179 Объявляет — FNDIOutputParam<float> OutPosY(Context);
181 Объявляет — FVector2f MousePos = InstData.Get()->MousePos;
182 Объявляет — FIntPoint ScreenSize = InstData.Get()->ScreenSize;
185 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
187   Если (InNormalized.GetAndAdvance())
189     Вызывает OutPosX.SetAndAdvance(MousePos.X / ScreenSize.X)
190     Вызывает OutPosY.SetAndAdvance(MousePos.Y / ScreenSize.Y)
192   Иначе
194     Вызывает OutPosX.SetAndAdvance(MousePos.X)
195     Вызывает OutPosY.SetAndAdvance(MousePos.Y)
```

<a id="sym-361627"></a>

## UNiagaraDataInterfaceMousePosition::AppendCompileHash

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 203 · function

```
bool UNiagaraDataInterfaceMousePosition::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 203–213

```
205 Если (!Super::AppendCompileHash(InVisitor))
207   Возвращает false
210 Вызывает InVisitor->UpdateShaderFile(MouseDITemplateShaderFile)
211 Вызывает InVisitor->UpdateShaderParameters<FShaderParameters>()
212 Возвращает true
```

<a id="sym-361628"></a>

## UNiagaraDataInterfaceMousePosition::GetFunctionHLSL

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 218 · function

```
bool UNiagaraDataInterfaceMousePosition::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

Результат определяет оператор == для левого операнда FunctionInfo.DefinitionName и правого операнда GetMousePositionName.

AST · строки 218–221

```
220 Возвращает FunctionInfo.DefinitionName == GetMousePositionName
```

<a id="sym-361629"></a>

## UNiagaraDataInterfaceMousePosition::GetParameterDefinitionHLSL

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 224 · function

```
void UNiagaraDataInterfaceMousePosition::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 224–231

```
226 Объявляет — const TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
230 Вызывает AppendTemplateHLSL(OutHLSL, MouseDITemplateShaderFile, TemplateArgs)
```

<a id="sym-361630"></a>

## UNiagaraDataInterfaceMousePosition::BuildShaderParameters

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 236 · function

```
void UNiagaraDataInterfaceMousePosition::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 236–239

```
238 Вызывает ShaderParametersBuilder.AddNestedStruct<FShaderParameters>()
```

<a id="sym-361631"></a>

## UNiagaraDataInterfaceMousePosition::SetShaderParameters

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.cpp, строка 242 · function

```
void UNiagaraDataInterfaceMousePosition::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 242–252

```
244 Объявляет — FNDIMousePositionProxy& DataInterfaceProxy = Context.GetProxy<FNDIMousePositionProxy>();
245 Объявляет — FNDIMousePositionInstanceData& InstanceData = DataInterfaceProxy.SystemInstancesToInstanceData_RT.FindChecked(Context.GetSystemInstanceID());
247 Объявляет — FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<FShaderParameters>();
248 Записывает в ShaderParameters->MousePosition.X значение InstanceData.MousePos.X
249 Записывает в ShaderParameters->MousePosition.Y значение InstanceData.MousePos.Y
250 Записывает в ShaderParameters->MousePosition.Z значение InstanceData.ScreenSize.X
251 Записывает в ShaderParameters->MousePosition.W значение InstanceData.ScreenSize.Y
```

<a id="sym-361632"></a>

## UNiagaraDataInterfaceMousePosition::PostInitProperties

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 23 · prototype

```
void UNiagaraDataInterfaceMousePosition::PostInitProperties()
```

[Разбор связанной реализации](symbols-0362.md#sym-361622)

Комментарий исходника

```
UObject Interface
```

<a id="sym-361633"></a>

## UNiagaraDataInterfaceMousePosition::GetVMExternalFunction

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 27 · prototype

```
void UNiagaraDataInterfaceMousePosition::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0362.md#sym-361624)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-361634"></a>

## UNiagaraDataInterfaceMousePosition::CanExecuteOnTarget

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 28 · function

```
bool UNiagaraDataInterfaceMousePosition::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-361635"></a>

## UNiagaraDataInterfaceMousePosition::AppendCompileHash

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 30 · prototype

```
bool UNiagaraDataInterfaceMousePosition::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0362.md#sym-361627)

<a id="sym-361636"></a>

## UNiagaraDataInterfaceMousePosition::GetFunctionHLSL

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 31 · prototype

```
bool UNiagaraDataInterfaceMousePosition::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0362.md#sym-361628)

<a id="sym-361637"></a>

## UNiagaraDataInterfaceMousePosition::GetParameterDefinitionHLSL

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 32 · prototype

```
void UNiagaraDataInterfaceMousePosition::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0362.md#sym-361629)

<a id="sym-361638"></a>

## UNiagaraDataInterfaceMousePosition::BuildShaderParameters

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 34 · prototype

```
void UNiagaraDataInterfaceMousePosition::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0362.md#sym-361630)

<a id="sym-361639"></a>

## UNiagaraDataInterfaceMousePosition::SetShaderParameters

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 35 · prototype

```
void UNiagaraDataInterfaceMousePosition::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0362.md#sym-361631)

<a id="sym-361640"></a>

## UNiagaraDataInterfaceMousePosition::InitPerInstanceData

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 37 · prototype

```
bool UNiagaraDataInterfaceMousePosition::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0362.md#sym-361615)

<a id="sym-361641"></a>

## UNiagaraDataInterfaceMousePosition::DestroyPerInstanceData

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 38 · prototype

```
void UNiagaraDataInterfaceMousePosition::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0362.md#sym-361616)

<a id="sym-361642"></a>

## UNiagaraDataInterfaceMousePosition::PerInstanceDataSize

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 39 · prototype

```
int32 UNiagaraDataInterfaceMousePosition::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0362.md#sym-361618)

<a id="sym-361643"></a>

## UNiagaraDataInterfaceMousePosition::HasPreSimulateTick

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 40 · function

```
bool UNiagaraDataInterfaceMousePosition::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-361644"></a>

## UNiagaraDataInterfaceMousePosition::PerInstanceTick

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 41 · prototype

```
bool UNiagaraDataInterfaceMousePosition::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0362.md#sym-361619)

<a id="sym-361645"></a>

## UNiagaraDataInterfaceMousePosition::ProvidePerInstanceDataForRenderThread

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 42 · prototype

```
void UNiagaraDataInterfaceMousePosition::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0362.md#sym-361620)

<a id="sym-361646"></a>

## UNiagaraDataInterfaceMousePosition::GetMousePositionVM

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 45 · prototype

```
void UNiagaraDataInterfaceMousePosition::GetMousePositionVM(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0362.md#sym-361626)

<a id="sym-361647"></a>

## UNiagaraDataInterfaceMousePosition::GetFunctionsInternal

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Private/NiagaraDataInterfaceMousePosition.h, строка 49 · prototype

```
void UNiagaraDataInterfaceMousePosition::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0362.md#sym-361623)

<a id="sym-361648"></a>

## FExampleCustomDataInterfaceModule::StartupModule

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Public/ExampleCustomDataInterface.h, строка 13 · prototype

```
void FExampleCustomDataInterfaceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0362.md#sym-361610)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-361649"></a>

## FExampleCustomDataInterfaceModule::ShutdownModule

Plugins/FX/ExampleCustomDataInterface/Source/ExampleCustomDataInterface/Public/ExampleCustomDataInterface.h, строка 14 · prototype

```
void FExampleCustomDataInterfaceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0362.md#sym-361611)

<a id="sym-361650"></a>

## NiagaraDataChannelRead_Float

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 17 · function

```
void NiagaraDataChannelRead_Float(Buffer<float> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,out float OutValue)
```

AST · строки 17–28

```
19 Если (RegisterIdx != -1)
21   Записывает в OutValue значение InBuffer[RegisterIdx * Stride + ParticleIdx]
22   Операция — ++RegisterIdx
24 Иначе
26   Записывает в OutValue значение 0.0
```

<a id="sym-361651"></a>

## NiagaraDataChannelRead_Float

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 30 · function

```
void NiagaraDataChannelRead_Float(Buffer<float> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,out float2 OutValue)
```

AST · строки 30–34

```
32 Вызывает NiagaraDataChannelRead_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.x)
33 Вызывает NiagaraDataChannelRead_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.y)
```

<a id="sym-361652"></a>

## NiagaraDataChannelRead_Float

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 36 · function

```
void NiagaraDataChannelRead_Float(Buffer<float> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,out float3 OutValue)
```

AST · строки 36–41

```
38 Вызывает NiagaraDataChannelRead_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.x)
39 Вызывает NiagaraDataChannelRead_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.y)
40 Вызывает NiagaraDataChannelRead_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.z)
```

<a id="sym-361653"></a>

## NiagaraDataChannelRead_Float

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 43 · function

```
void NiagaraDataChannelRead_Float(Buffer<float> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,out float4 OutValue)
```

AST · строки 43–49

```
45 Вызывает NiagaraDataChannelRead_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.x)
46 Вызывает NiagaraDataChannelRead_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.y)
47 Вызывает NiagaraDataChannelRead_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.z)
48 Вызывает NiagaraDataChannelRead_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.w)
```

<a id="sym-361654"></a>

## NiagaraDataChannelRead_Int32

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 51 · function

```
void NiagaraDataChannelRead_Int32(Buffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,out int OutValue)
```

AST · строки 51–62

```
53 Если (RegisterIdx != -1)
55   Записывает в OutValue значение InBuffer[RegisterIdx * Stride + ParticleIdx]
56   Операция — ++RegisterIdx
58 Иначе
60   Записывает в OutValue значение 0
```

<a id="sym-361655"></a>

## NiagaraDataChannelRead_Int32

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 64 · function

```
void NiagaraDataChannelRead_Int32(Buffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,out int2 OutValue)
```

AST · строки 64–68

```
66 Вызывает NiagaraDataChannelRead_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.x)
67 Вызывает NiagaraDataChannelRead_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.y)
```

<a id="sym-361656"></a>

## NiagaraDataChannelRead_Int32

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 70 · function

```
void NiagaraDataChannelRead_Int32(Buffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,out int3 OutValue)
```

AST · строки 70–75

```
72 Вызывает NiagaraDataChannelRead_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.x)
73 Вызывает NiagaraDataChannelRead_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.y)
74 Вызывает NiagaraDataChannelRead_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.z)
```

<a id="sym-361657"></a>

## NiagaraDataChannelRead_Int32

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 77 · function

```
void NiagaraDataChannelRead_Int32(Buffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,out int4 OutValue)
```

AST · строки 77–83

```
79 Вызывает NiagaraDataChannelRead_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.x)
80 Вызывает NiagaraDataChannelRead_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.y)
81 Вызывает NiagaraDataChannelRead_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.z)
82 Вызывает NiagaraDataChannelRead_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, OutValue.w)
```

<a id="sym-361658"></a>

## NiagaraDataChannelRead_Bool

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 85 · function

```
void NiagaraDataChannelRead_Bool(Buffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,out bool OutValue)
```

AST · строки 85–97

```
87 Если (RegisterIdx != -1)
89   Объявляет — int IntVal = InBuffer[RegisterIdx * Stride + ParticleIdx];
90   Записывает в OutValue значение IntVal == 0 ? false : true
91   Операция — ++RegisterIdx
93 Иначе
95   Записывает в OutValue значение false
```

<a id="sym-361659"></a>

## NiagaraDataChannelWrite_Float

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 138 · function

```
void NiagaraDataChannelWrite_Float(RWBuffer<float> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,float InValue)
```

AST · строки 138–145

```
140 Если (RegisterIdx != -1)
142   Записывает в InBuffer[RegisterIdx * Stride + ParticleIdx] значение InValue
143   Операция — ++RegisterIdx
```

<a id="sym-361660"></a>

## NiagaraDataChannelWrite_Float

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 147 · function

```
void NiagaraDataChannelWrite_Float(RWBuffer<float> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,float2 InValue)
```

AST · строки 147–151

```
149 Вызывает NiagaraDataChannelWrite_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.x)
150 Вызывает NiagaraDataChannelWrite_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.y)
```

<a id="sym-361661"></a>

## NiagaraDataChannelWrite_Float

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 153 · function

```
void NiagaraDataChannelWrite_Float(RWBuffer<float> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,float3 InValue)
```

AST · строки 153–158

```
155 Вызывает NiagaraDataChannelWrite_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.x)
156 Вызывает NiagaraDataChannelWrite_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.y)
157 Вызывает NiagaraDataChannelWrite_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.z)
```

<a id="sym-361662"></a>

## NiagaraDataChannelWrite_Float

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 160 · function

```
void NiagaraDataChannelWrite_Float(RWBuffer<float> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,float4 InValue)
```

AST · строки 160–166

```
162 Вызывает NiagaraDataChannelWrite_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.x)
163 Вызывает NiagaraDataChannelWrite_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.y)
164 Вызывает NiagaraDataChannelWrite_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.z)
165 Вызывает NiagaraDataChannelWrite_Float(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.w)
```

<a id="sym-361663"></a>

## NiagaraDataChannelWrite_Int32

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 168 · function

```
void NiagaraDataChannelWrite_Int32(RWBuffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,int InValue)
```

AST · строки 168–175

```
170 Если (RegisterIdx != -1)
172   Записывает в InBuffer[RegisterIdx * Stride + ParticleIdx] значение InValue
173   Операция — ++RegisterIdx
```

<a id="sym-361664"></a>

## NiagaraDataChannelWrite_Int32

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 177 · function

```
void NiagaraDataChannelWrite_Int32(RWBuffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,int2 InValue)
```

AST · строки 177–181

```
179 Вызывает NiagaraDataChannelWrite_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.x)
180 Вызывает NiagaraDataChannelWrite_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.y)
```

<a id="sym-361665"></a>

## NiagaraDataChannelWrite_Int32

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 183 · function

```
void NiagaraDataChannelWrite_Int32(RWBuffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,int3 InValue)
```

AST · строки 183–188

```
185 Вызывает NiagaraDataChannelWrite_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.x)
186 Вызывает NiagaraDataChannelWrite_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.y)
187 Вызывает NiagaraDataChannelWrite_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.z)
```

<a id="sym-361666"></a>

## NiagaraDataChannelWrite_Int32

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 190 · function

```
void NiagaraDataChannelWrite_Int32(RWBuffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,int4 InValue)
```

AST · строки 190–196

```
192 Вызывает NiagaraDataChannelWrite_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.x)
193 Вызывает NiagaraDataChannelWrite_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.y)
194 Вызывает NiagaraDataChannelWrite_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.z)
195 Вызывает NiagaraDataChannelWrite_Int32(InBuffer, Stride, RegisterIdx, ParticleIdx, InValue.w)
```

<a id="sym-361667"></a>

## NiagaraDataChannelWrite_Bool

Plugins/FX/Niagara/Shaders/Private/DataChannel/NiagaraDataInterfaceDataChannelCommon.ush, строка 198 · function

```
void NiagaraDataChannelWrite_Bool(RWBuffer<int> InBuffer,uint Stride,in out uint RegisterIdx,uint ParticleIdx,bool InValue)
```

AST · строки 198–205

```
200 Если (RegisterIdx != -1)
202   Записывает в InBuffer[RegisterIdx * Stride + ParticleIdx] значение InValue ? 0xFFFFFFFF : 0
203   Операция — ++RegisterIdx
```

<a id="sym-361668"></a>

## UvMapping_NormalizedAabbTriangleIntersection

Plugins/FX/Niagara/Shaders/Private/Experimental/NiagaraUvMappingUtils.ush, строка 21 · function

```
bool UvMapping_NormalizedAabbTriangleIntersection(float2 A,float2 B,float2 C)
```

AST · строки 21–48

```
23 Объявляет — float2 TriAabbMin = float2(min3(A.x, B.x, C.x), min3(A.y, B.y, C.y));
24 Объявляет — float2 TriAabbMax = float2(max3(A.x, B.x, C.x), max3(A.y, B.y, C.y));
26 Если (any(TriAabbMin > 1.0f) || any(TriAabbMax < 0.0f))
28   Возвращает false
31 Операция — #define AXIS_COUNT 3
32 Объявляет — float2 TriangleEdges[AXIS_COUNT] = { C - B, A - C, B - A };
34 Цикл — for (int i = 0; i < AXIS_COUNT; ++i)
36   Объявляет — float2 Axis = TriangleEdges[i].yx * (float2(-1.0f, 0.0f));
37   Объявляет — float AabbSegmentMin = min(0.0f, min3(Axis.x, Axis.y, Axis.x + Axis.y));
38   Объявляет — float AabbSegmentMax = max(0.0f, max3(Axis.x, Axis.y, Axis.x + Axis.y));
39   Объявляет — float TriangleSegmentMin = min3(dot(A, Axis), dot(B, Axis), dot(C, Axis));
40   Объявляет — float TriangleSegmentMax = max3(dot(A, Axis), dot(B, Axis), dot(C, Axis));
41   Если (AabbSegmentMin > TriangleSegmentMax || AabbSegmentMax < TriangleSegmentMin)
43     Возвращает false
47 Возвращает true
```

<a id="sym-361669"></a>

## UvMapping_QuadTreeTriangleOverlap

Plugins/FX/Niagara/Shaders/Private/Experimental/NiagaraUvMappingUtils.ush, строка 51 · function

```
bool UvMapping_QuadTreeTriangleOverlap(UvMappingParameters MappingParam,float2 Uv,float Tolerance,int TriangleIndex,out float3 OutBaryCoord)
```

AST · строки 51–79

```
58 Если (MappingParam.NumUVs > 0)
60   Объявляет — uint IndexBufferOffset = TriangleIndex * 3;
61   Объявляет — uint VertexIndex0 = MappingParam.IndexBuffer[IndexBufferOffset ];
62   Объявляет — uint VertexIndex1 = MappingParam.IndexBuffer[IndexBufferOffset+1];
63   Объявляет — uint VertexIndex2 = MappingParam.IndexBuffer[IndexBufferOffset+2];
65   Объявляет — uint Stride = MappingParam.NumUVs;
66   Объявляет — float2 UV0 = MappingParam.UVBuffer[VertexIndex0 * Stride + MappingParam.UvMappingSet];
67   Объявляет — float2 UV1 = MappingParam.UVBuffer[VertexIndex1 * Stride + MappingParam.UvMappingSet];
68   Объявляет — float2 UV2 = MappingParam.UVBuffer[VertexIndex2 * Stride + MappingParam.UvMappingSet];
70   Записывает в OutBaryCoord значение GetBaryCentric2D(Uv, UV0, UV1, UV2)
72   Если (all(OutBaryCoord > -Tolerance) && all(OutBaryCoord < (1.0f + Tolerance)))
74     Возвращает true
78 Возвращает false
```

<a id="sym-361670"></a>

## UvMapping_QuadTreeNodeContains

Plugins/FX/Niagara/Shaders/Private/Experimental/NiagaraUvMappingUtils.ush, строка 81 · function

```
bool UvMapping_QuadTreeNodeContains(UvMappingParameters MappingParam,int NodeBufferOffset,float2 Uv,float Tolerance,out int OutTriangleIndex,out float3 OutBaryCoord)
```

AST · строки 81–108

```
89 Записывает в OutTriangleIndex значение -1
91 Если (NodeBufferOffset == -1)
93   Возвращает false
96 Объявляет — const int TriangleCount = MappingParam.UvMappingBuffer[NodeBufferOffset + UvMapping_ElementCountOffset];
97 Цикл — for (int TriangleIt = 0; TriangleIt < TriangleCount; ++TriangleIt)
99   Объявляет — int TriangleIndex = MappingParam.UvMappingBuffer[NodeBufferOffset + UvMapping_TriangleIndexOffset + TriangleIt];
100   Если (UvMapping_QuadTreeTriangleOverlap(MappingParam, Uv, Tolerance, TriangleIndex, OutBaryCoord))
102     Записывает в OutTriangleIndex значение TriangleIndex
103     Возвращает true
107 Возвращает false
```

<a id="sym-361671"></a>

## UvMapping_GetTriangleCoordAtUV

Plugins/FX/Niagara/Shaders/Private/Experimental/NiagaraUvMappingUtils.ush, строка 110 · function

```
void UvMapping_GetTriangleCoordAtUV(UvMappingParameters MappingParam,bool Enabled,float2 InUv,float InTolerance,out int OutTriangle,out float3 OutBaryCoord,out bool OutIsValid)
```

AST · строки 110–151

```
119 Записывает в OutTriangle значение -1
120 Записывает в OutBaryCoord значение float3(0.0f, 0.0f, 0.0f)
121 Записывает в OutIsValid значение false
123 Если (!Enabled || MappingParam.UvMappingBufferLength < UvMapping_MinValidUvMappingBufferSize)
125   Завершает вызов без значения
128 Объявляет — int NodeBufferOffset = 0;
130 Объявляет — float2 MidPoint = float2(0.5f, 0.5f);
131 Объявляет — float2 Extent = float2(0.5f, 0.5f);
133 Цикл с условием — while (NodeBufferOffset != -1)
135   Если (UvMapping_QuadTreeNodeContains(MappingParam, NodeBufferOffset, InUv, InTolerance, OutTriangle, OutBaryCoord))
137     Записывает в OutIsValid значение true
138     Завершает вызов без значения
141   Обновляет Extent операцией *= с 0.5f
143   Объявляет — const bool LessX = InUv.x < MidPoint.x;
144   Объявляет — const bool LessY = InUv.y < MidPoint.y;
146   Обновляет MidPoint операцией += с Extent * float2(LessX ? -1.0f : 1.0f, LessY ? -1.0f : 1.0f)
147   Объявляет — int ChildIndex = LessX ? (LessY ? 2 : 0) : (LessY ? 3 : 1);
149   Записывает в NodeBufferOffset значение MappingParam.UvMappingBuffer[NodeBufferOffset + ChildIndex]
```

<a id="sym-361672"></a>

## UvMapping_QuadTreeTriangleAabbOverlap

Plugins/FX/Niagara/Shaders/Private/Experimental/NiagaraUvMappingUtils.ush, строка 154 · function

```
bool UvMapping_QuadTreeTriangleAabbOverlap(UvMappingParameters MappingParam,float2 UvRef,float2 UvExtentScale,float2 UvExtentBias,int TriangleIndex,out float3 OutBaryCoord)
```

AST · строки 154–188

```
162 Если (MappingParam.NumUVs > 0)
164   Объявляет — uint IndexBufferOffset = TriangleIndex * 3;
165   Объявляет — uint VertexIndex0 = MappingParam.IndexBuffer[IndexBufferOffset ];
166   Объявляет — uint VertexIndex1 = MappingParam.IndexBuffer[IndexBufferOffset+1];
167   Объявляет — uint VertexIndex2 = MappingParam.IndexBuffer[IndexBufferOffset+2];
169   Объявляет — uint Stride = MappingParam.NumUVs;
170   Объявляет — float2 UV0 = MappingParam.UVBuffer[VertexIndex0 * Stride + MappingParam.UvMappingSet];
171   Объявляет — float2 UV1 = MappingParam.UVBuffer[VertexIndex1 * Stride + MappingParam.UvMappingSet];
172   Объявляет — float2 UV2 = MappingParam.UVBuffer[VertexIndex2 * Stride + MappingParam.UvMappingSet];
175   Объявляет — const bool Intersection = UvMapping_NormalizedAabbTriangleIntersection( UV0 * UvExtentScale + UvExtentBias, UV1 * UvExtentScale + UvExtentBias, UV2 * UvExtentScale + UvExtentBias);
180   Если (Intersection)
182     Записывает в OutBaryCoord значение GetClosestBaryCentric2D(UvRef, UV0, UV1, UV2)
183     Возвращает true
187 Возвращает false
```

<a id="sym-361673"></a>

## UvMapping_QuadTreeNodeContainsAabb

Plugins/FX/Niagara/Shaders/Private/Experimental/NiagaraUvMappingUtils.ush, строка 190 · function

```
bool UvMapping_QuadTreeNodeContainsAabb(UvMappingParameters MappingParam,int NodeBufferOffset,float2 UvMin,float2 UvMax,out int OutTriangleIndex,out float3 OutBaryCoord)
```

AST · строки 190–228

```
198 Записывает в OutTriangleIndex значение -1
200 Если (NodeBufferOffset == -1)
202   Возвращает false
205 Объявляет — const int TriangleCount = MappingParam.UvMappingBuffer[NodeBufferOffset + UvMapping_ElementCountOffset];
206 Если (TriangleCount == 0)
208   Возвращает false
211 Объявляет — const float2 UvRef = 0.5f * (UvMin + UvMax);
212 Объявляет — const float2 UvExtentScale = 1.0f / (UvMax - UvMin);
213 Объявляет — const float2 UvExtentBias = 1.0f - UvMax * UvExtentScale;
215 Цикл — for (int TriangleIt = 0; TriangleIt < TriangleCount; ++TriangleIt)
217   Объявляет — float3 BaryCoord;
218   Объявляет — int TriangleIndex = MappingParam.UvMappingBuffer[NodeBufferOffset + UvMapping_TriangleIndexOffset + TriangleIt];
219   Если (UvMapping_QuadTreeTriangleAabbOverlap(MappingParam, UvRef, UvExtentScale, UvExtentBias, TriangleIndex, BaryCoord))
221     Записывает в OutTriangleIndex значение TriangleIndex
222     Записывает в OutBaryCoord значение BaryCoord
223     Возвращает true
227 Возвращает false
```

<a id="sym-361674"></a>

## UvMapping_GetTriangleCoordInAabb

Plugins/FX/Niagara/Shaders/Private/Experimental/NiagaraUvMappingUtils.ush, строка 230 · function

```
void UvMapping_GetTriangleCoordInAabb(UvMappingParameters MappingParam,bool Enabled,float2 InUvMin,float2 InUvMax,out int OutTriangle,out float3 OutBaryCoord,out bool OutIsValid)
```

AST · строки 230–272

```
239 Записывает в OutTriangle значение -1
240 Записывает в OutBaryCoord значение float3(0.0f, 0.0f, 0.0f)
241 Записывает в OutIsValid значение false
243 Если (!Enabled || MappingParam.UvMappingBufferLength < UvMapping_MinValidUvMappingBufferSize)
245   Завершает вызов без значения
248 Объявляет — int NodeBufferOffset = 0;
250 Объявляет — const float2 UvRegionCenter = 0.5f * (InUvMin + InUvMax);
251 Объявляет — float2 MidPoint = float2(0.5f, 0.5f);
252 Объявляет — float2 Extent = float2(0.5f, 0.5f);
254 Цикл с условием — while (NodeBufferOffset != -1)
256   Если (UvMapping_QuadTreeNodeContainsAabb(MappingParam, NodeBufferOffset, InUvMin, InUvMax, OutTriangle, OutBaryCoord))
258     Записывает в OutIsValid значение true
259     Завершает вызов без значения
262   Обновляет Extent операцией *= с 0.5f
264   Объявляет — const bool LessX = UvRegionCenter.x < MidPoint.x;
265   Объявляет — const bool LessY = UvRegionCenter.y < MidPoint.y;
267   Обновляет MidPoint операцией += с Extent * float2(LessX ? -1.0f : 1.0f, LessY ? -1.0f : 1.0f)
268   Объявляет — int ChildIndex = LessX ? (LessY ? 2 : 0) : (LessY ? 3 : 1);
270   Записывает в NodeBufferOffset значение MappingParam.UvMappingBuffer[NodeBufferOffset + ChildIndex]
```

<a id="sym-361675"></a>

## IsHit

Plugins/FX/Niagara/Shaders/Private/NiagaraAsyncGpuTraceCommon.ush, строка 25 · function

```
bool IsHit(FNiagaraAsyncGpuTraceResult Result)
```

Результат определяет оператор > для левого операнда Result.HitT и правого операнда 0.

AST · строки 25–28

```
27 Возвращает Result.HitT > 0
```

<a id="sym-361676"></a>

## GetBaryCentric2D

Plugins/FX/Niagara/Shaders/Private/NiagaraBaryCentricUtils.ush, строка 6 · function

```
float3 GetBaryCentric2D(float2 P,float2 A,float2 B,float2 C)
```

AST · строки 6–12

```
8 Объявляет — const float s = ((B.y-C.y)*(P.x-C.x) + (C.x-B.x)*(P.y-C.y)) / ((B.y-C.y)*(A.x-C.x) + (C.x-B.x)*(A.y-C.y));
9 Объявляет — const float t = ((C.y-A.y)*(P.x-C.x) + (A.x-C.x)*(P.y-C.y)) / ((B.y-C.y)*(A.x-C.x) + (C.x-B.x)*(A.y-C.y));
11 Возвращает float3(s, t, 1.0f - s - t)
```

<a id="sym-361677"></a>

## GetClosestBaryCentric2D

Plugins/FX/Niagara/Shaders/Private/NiagaraBaryCentricUtils.ush, строка 14 · function

```
float3 GetClosestBaryCentric2D(float2 P,float2 A,float2 B,float2 C)
```

AST · строки 14–93

```
16 Объявляет — float3 Coord = GetBaryCentric2D(P, A, B, C);
19 Если (any(Coord != saturate(Coord)))
21   Если (Coord.x >= 0.0f && Coord.y < 0.0f)
24     Объявляет — float2 AP = P - A;
25     Объявляет — float2 AB = B - A;
27     Если (Coord.z < 0.0f && dot(AP, AB) > 0.0f)
30       Записывает в Coord.y значение saturate(dot(AP, AB) / dot(AB, AB))
31       Записывает в Coord.z значение 0.0f
32       Записывает в Coord.x значение 1.0f - Coord.y
34     Иначе
36       Объявляет — float2 AC = C - A;
39       Записывает в Coord.y значение 0.0f
40       Записывает в Coord.z значение saturate(dot(AP, AC) / dot(AC, AC))
41       Записывает в Coord.x значение 1.0f - Coord.z
44   Иначе
44     Если (Coord.y >= 0.0f && Coord.z < 0.0f)
47       Объявляет — float2 BP = P - B;
48       Объявляет — float2 BC = C - B;
50       Если (Coord.x < 0.0f && dot(BP, BC) > 0.0f)
53         Записывает в Coord.x значение 0.0f
54         Записывает в Coord.z значение saturate(dot(BP, BC) / dot(BC, BC))
55         Записывает в Coord.y значение 1.0f - Coord.z
57       Иначе
59         Объявляет — float2 BA = A - B;
62         Записывает в Coord.x значение saturate(dot(BP, BA) / dot(BA, BA))
63         Записывает в Coord.y значение 1.0f - Coord.x
64         Записывает в Coord.z значение 0.0f
67     Иначе
67       Если (Coord.z >= 0.0f && Coord.x < 0.0f)
70         Объявляет — float2 CP = P - C;
71         Объявляет — float2 CA = A - C;
73         Если (Coord.y < 0.0f && dot(CP, CA) > 0.0f)
76           Записывает в Coord.x значение saturate(dot(CP, CA)/ dot(CA, CA))
77           Записывает в Coord.y значение 0.0f
78           Записывает в Coord.z значение 1.0f - Coord.x
80         Иначе
82           Объявляет — float2 CB = B - C;
85           Записывает в Coord.x значение 0.0f
86           Записывает в Coord.y значение saturate(dot(CP, CB)/dot(CB, CB))
87           Записывает в Coord.z значение 1.0f - Coord.y
92 Возвращает Coord
```

<a id="sym-361678"></a>

## NiagaraQuatTo3x3

Plugins/FX/Niagara/Shaders/Private/NiagaraCommon.ush, строка 5 · function

```
float3x3 NiagaraQuatTo3x3(float4 Q)
```

AST · строки 5–19

```
7 Объявляет — float x2 = Q.x + Q.x;
7 Объявляет — float y2 = Q.y + Q.y;
7 Объявляет — float z2 = Q.z + Q.z;
8 Объявляет — float xx = Q.x * x2;
8 Объявляет — float xy = Q.x * y2;
8 Объявляет — float xz = Q.x * z2;
9 Объявляет — float yy = Q.y * y2;
9 Объявляет — float yz = Q.y * z2;
9 Объявляет — float zz = Q.z * z2;
10 Объявляет — float wx = Q.w * x2;
10 Объявляет — float wy = Q.w * y2;
10 Объявляет — float wz = Q.w * z2;
12 Объявляет — float3x3 Mat = { 1.0f - (yy + zz), xy + wz, xz - wy, xy - wz, 1.0f - (xx + zz), yz + wx, xz + wy, yz - wx, 1.0f - (xx + yy), };
18 Возвращает Mat
```

<a id="sym-361679"></a>

## NiagaraComposeTransformMatrix

Plugins/FX/Niagara/Shaders/Private/NiagaraCommon.ush, строка 21 · function

```
float4x4 NiagaraComposeTransformMatrix(float3 S,float3x3 R,float3 T)
```

AST · строки 21–35

```
23 Объявляет — float3x3 ScaleMat = float3x3( S.x, 0.0f, 0.0f, 0.0f, S.y, 0.0f, 0.0f, 0.0f, S.z);
28 Объявляет — float3x3 ScaleRot = mul(ScaleMat, R);
30 Возвращает float4x4( ScaleRot[0], 0.0f, ScaleRot[1], 0.0f, ScaleRot[2], 0.0f, T, 1.0f)
```

<a id="sym-361680"></a>

## NiagaraComposeTransformMatrix

Plugins/FX/Niagara/Shaders/Private/NiagaraCommon.ush, строка 37 · function

```
FLWCMatrix NiagaraComposeTransformMatrix(float3 S,float3x3 R,FLWCVector3 T)
```

AST · строки 37–40

```
39 Возвращает MakeLWCMatrix(LWCGetTile(T), NiagaraComposeTransformMatrix(S, R, T.Offset))
```

<a id="sym-361681"></a>

## NiagaraComposeInvTransformMatrix

Plugins/FX/Niagara/Shaders/Private/NiagaraCommon.ush, строка 42 · function

```
float4x4 NiagaraComposeInvTransformMatrix(float3 S,float3x3 R,float3 T)
```

AST · строки 42–65

```
44 Объявляет — float3x3 InvScaleMat = float3x3( 1.0f / S.x, 0.0f, 0.0f, 0.0f, 1.0f / S.y, 0.0f, 0.0f, 0.0f, 1.0f / S.z);
49 Объявляет — float3x3 InvRotScale = mul(transpose(R), InvScaleMat);
51 Объявляет — float4x4 InvRotScale44 = float4x4( InvRotScale[0], 0.0f, InvRotScale[1], 0.0f, InvRotScale[2], 0.0f, 0.0f, 0.0f, 0.0f, 1.0f );
58 Объявляет — float4x4 InvTransMat = float4x4( 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, -T, 1.0f);
64 Возвращает mul(InvTransMat, InvRotScale44)
```

<a id="sym-361682"></a>

## NiagaraComposeInvTransformMatrix

Plugins/FX/Niagara/Shaders/Private/NiagaraCommon.ush, строка 67 · function

```
FLWCInverseMatrix NiagaraComposeInvTransformMatrix(float3 S,float3x3 R,FLWCVector3 T)
```

AST · строки 67–70

```
69 Возвращает MakeLWCInverseMatrix(LWCGetTile(T), NiagaraComposeInvTransformMatrix(S, R, T.Offset))
```

<a id="sym-361683"></a>

## NiagaraFindRotationBetweenNormals

Plugins/FX/Niagara/Shaders/Private/NiagaraCommon.ush, строка 72 · function

```
float3x3 NiagaraFindRotationBetweenNormals(float3 A,float3 B)
```

AST · строки 72–94

```
74 Объявляет — float W = dot(A, B);
76 Объявляет — float4 Quat;
78 Если (W >= 1e-6f)
80   Записывает в Quat значение float4(A.y * B.z - A.z * B.y, A.z * B.x - A.x * B.z, A.x * B.y - A.y * B.x, W)
85 Иначе
87   Записывает в W значение 0.f
88   Записывает в Quat значение abs(A.x) > abs(A.y) ? float4(-A.z, 0.f, A.x, W) : float4(0.f, -A.z, A.y, W)
93 Возвращает NiagaraQuatTo3x3(Quat)
```

<a id="sym-361684"></a>

## NiagaraQuatMul

Plugins/FX/Niagara/Shaders/Private/NiagaraCommon.ush, строка 96 · function

```
float4 NiagaraQuatMul(float4 Quat1,float4 Quat2)
```

AST · строки 96–102

```
98 Возвращает float4( Quat2.xyz * Quat1.w + Quat1.xyz * Quat2.w + cross(Quat1.xyz, Quat2.xyz), Quat1.w * Quat2.w - dot(Quat1.xyz, Quat2.xyz) )
```

<a id="sym-361685"></a>

## NiagaraQuatRotateVector

Plugins/FX/Niagara/Shaders/Private/NiagaraCommon.ush, строка 104 · function

```
float3 NiagaraQuatRotateVector(float4 Quat,float3 Vector)
```

AST · строки 104–108

```
106 Объявляет — float4 Rc = Quat * float4(-1, -1, -1, 1);
107 Возвращает NiagaraQuatMul(Quat, NiagaraQuatMul(float4(Vector, 0), Rc)).xyz
```

<a id="sym-361686"></a>

## InterlockedAdd

Plugins/FX/Niagara/Shaders/Private/NiagaraComputeFreeIDs.usf, строка 47 · prototype

```
InterlockedAdd(RWFreeIDListSizes[FreeIDListIndex],NumGroupFreeIDs,GroupWriteStart)
```

Комментарий исходника

```
Add to the global write offset. The previous offset is where we start writing in the output buffer.
We can reduce the number of atomic adds by processing multiple sub-groups in the shader, such that each lane
computes the offsets and counts of a sub-group. However, this doesn't seem to be the bottleneck right now,
so it's not worth the effort.
```

<a id="sym-361687"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraComputeFreeIDs.usf, строка 86 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361688"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraComputeFreeIDs.usf, строка 103 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361689"></a>

## InterlockedAdd

Plugins/FX/Niagara/Shaders/Private/NiagaraComputeFreeIDs.usf, строка 112 · prototype

```
InterlockedAdd(RWFreeIDListSizes[FreeIDListIndex],NumGroupFreeIDs,GroupWriteStart)
```

Комментарий исходника

```
Add to the global write offset. The previous offset is where we start writing in the output buffer.
```

<a id="sym-361690"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraComputeFreeIDs.usf, строка 114 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361691"></a>

## NDIAsyncGpuTrace_IssueAsyncRayTrace

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceAsyncGpuTrace.ush, строка 7 · function

```
void NDIAsyncGpuTrace_IssueAsyncRayTrace(uint MaxRayTraceCount,RWStructuredBuffer<FNiagaraAsyncGpuTrace> RWRayRequests,uint RayRequestOffset,RWBuffer<uint> RWRayTraceCounts,uint RayTraceCountsOffset,float3 In_LWCTile,int In_QueryID,float3 In_TraceStart,float3 In_TraceEnd,int In_CollisionGroup,out bool Out_IsQueryValid)
```

AST · строки 7–43

```
20 Записывает в Out_IsQueryValid значение false
22 Если (In_QueryID >= 0 && uint(In_QueryID) < MaxRayTraceCount)
24   Объявляет — FLWCVector3 LwcStartPos = MakeLWCVector3(In_LWCTile, In_TraceStart);
25   Объявляет — FLWCVector3 LwcEndPos = MakeLWCVector3(In_LWCTile, In_TraceEnd);
27   Объявляет — float3 Trace = LWCToFloat(LWCSubtract(LwcEndPos, LwcStartPos));
28   Объявляет — float TraceLength = length(Trace);
31   Объявляет — uint RayIndex = RayRequestOffset + In_QueryID;
32   Записывает в RWRayRequests[RayIndex].Origin значение LWCToFloat(LwcStartPos)
33   Записывает в RWRayRequests[RayIndex].Direction значение normalize(Trace)
34   Записывает в RWRayRequests[RayIndex].TFar значение TraceLength
35   Записывает в RWRayRequests[RayIndex].CollisionGroup значение In_CollisionGroup
36   Записывает в Out_IsQueryValid значение true
39   Вызывает InterlockedMax(RWRayTraceCounts[RayTraceCountsOffset + 0], In_QueryID + 1)
40   Записывает в RWRayTraceCounts[RayTraceCountsOffset + 1] значение 1
41   Записывает в RWRayTraceCounts[RayTraceCountsOffset + 2] значение 1
```

<a id="sym-361692"></a>

## NDIAsyncGpuTrace_ReserveRayTraceIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceAsyncGpuTrace.ush, строка 45 · function

```
void NDIAsyncGpuTrace_ReserveRayTraceIndex(uint MaxRayTraceCount,RWBuffer<uint> RWRayTraceCounts,uint RayTraceCountsOffset,int In_TraceCount,out int Out_StartQueryID,out bool Out_IndicesValid)
```

AST · строки 45–67

```
47 Записывает в Out_StartQueryID значение -1
48 Записывает в Out_IndicesValid значение false
50 Если ((In_TraceCount + RWRayTraceCounts[RayTraceCountsOffset + 0]) <= MaxRayTraceCount)
52   Объявляет — uint RequestIndex = 0;
53   Вызывает InterlockedAdd(RWRayTraceCounts[RayTraceCountsOffset + 0], In_TraceCount, RequestIndex)
54   Записывает в RWRayTraceCounts[RayTraceCountsOffset + 1] значение 1
55   Записывает в RWRayTraceCounts[RayTraceCountsOffset + 2] значение 1
57   Если ((In_TraceCount + RequestIndex) <= MaxRayTraceCount)
59     Записывает в Out_StartQueryID значение int(RequestIndex)
60     Записывает в Out_IndicesValid значение true
62   Иначе
64     Вызывает InterlockedMax(RWRayTraceCounts[RayTraceCountsOffset + 0], MaxRayTraceCount)
```

<a id="sym-361693"></a>

## NDIAsyncGpuTrace_CreateAsyncRayTrace

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceAsyncGpuTrace.ush, строка 69 · function

```
void NDIAsyncGpuTrace_CreateAsyncRayTrace(uint MaxRayTraceCount,RWStructuredBuffer<FNiagaraAsyncGpuTrace> RWRayRequests,uint RayRequestsOffset,RWBuffer<uint> RWRayTraceCounts,uint RayTraceCountsOffset,float3 In_LWCTile,float3 In_TraceStart,float3 In_TraceEnd,int In_CollisionGroup,out int Out_QueryID,out bool Out_IsQueryValid)
```

AST · строки 69–93

```
72 Записывает в Out_IsQueryValid значение false
73 Записывает в Out_QueryID значение -1
75 Вызывает NDIAsyncGpuTrace_ReserveRayTraceIndex(MaxRayTraceCount, RWRayTraceCounts, RayTraceCountsOffset, 1, Out_QueryID, Out_IsQueryValid)
77 Если (Out_IsQueryValid)
79   Объявляет — FLWCVector3 LwcStartPos = MakeLWCVector3(In_LWCTile, In_TraceStart);
80   Объявляет — FLWCVector3 LwcEndPos = MakeLWCVector3(In_LWCTile, In_TraceEnd);
82   Объявляет — float3 Trace = LWCToFloat(LWCSubtract(LwcEndPos, LwcStartPos));
83   Объявляет — float TraceLength = length(Trace);
85   Объявляет — uint RayIndex = Out_QueryID + RayRequestsOffset;
86   Записывает в RWRayRequests[RayIndex].Origin значение LWCToFloat(LwcStartPos)
87   Записывает в RWRayRequests[RayIndex].Direction значение normalize(Trace)
88   Записывает в RWRayRequests[RayIndex].TFar значение TraceLength
91   Записывает в RWRayRequests[RayIndex].CollisionGroup значение In_CollisionGroup
```

<a id="sym-361694"></a>

## NDIAsyncGpuTrace_ReadAsyncRayTrace

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceAsyncGpuTrace.ush, строка 95 · function

```
void NDIAsyncGpuTrace_ReadAsyncRayTrace(uint MaxRayTraceCount,StructuredBuffer<FNiagaraAsyncGpuTraceResult> IntersectionResults,uint IntersectionRestultsOffest,float3 In_LWCTile,int In_PreviousFrameQueryID,out bool Out_CollisionValid,out float Out_CollisionDistance,out float3 Out_CollisionPosWorld,out float3 Out_CollisionNormal)
```

AST · строки 95–114

```
97 Записывает в Out_CollisionValid значение false
98 Записывает в Out_CollisionDistance значение 0.0f
99 Записывает в Out_CollisionPosWorld значение float3(0.0f, 0.0f, 0.0f)
100 Записывает в Out_CollisionNormal значение float3(0.0f, 0.0f, 0.0f)
102 Если (In_PreviousFrameQueryID >= 0 && uint(In_PreviousFrameQueryID) < MaxRayTraceCount)
104   Объявляет — FNiagaraAsyncGpuTraceResult HitResult = IntersectionResults[In_PreviousFrameQueryID + IntersectionRestultsOffest];
106   Записывает в Out_CollisionValid значение IsHit(HitResult)
107   Если (Out_CollisionValid)
109     Записывает в Out_CollisionDistance значение HitResult.HitT
110     Записывает в Out_CollisionPosWorld значение LWCToFloat(MakeLWCVector3(-In_LWCTile, HitResult.WorldPosition))
111     Записывает в Out_CollisionNormal значение HitResult.WorldNormal
```

<a id="sym-361695"></a>

## SampleInterleavedFloatBuffer

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceAudioCommon.ush, строка 5 · function

```
float SampleInterleavedFloatBuffer(Buffer<float> InBuffer,int ChannelCount,int ChannelResolution,float NormalizedPosition,int ChannelIndex)
```

AST · строки 5–18

```
7 Объявляет — float FrameIndex = saturate(NormalizedPosition) * (ChannelResolution - 1);
8 Объявляет — int LowerIndex = max(0, floor(FrameIndex));
9 Объявляет — int UpperIndex = min(LowerIndex + 1, ChannelResolution - 1);
10 Записывает в ChannelIndex значение clamp(ChannelIndex, 0, ChannelCount)
12 Объявляет — float Fraction = FrameIndex - LowerIndex;
14 Объявляет — float LowerValue = InBuffer.Load(LowerIndex * ChannelCount + ChannelIndex);
15 Объявляет — float UpperValue = InBuffer.Load(UpperIndex * ChannelCount + ChannelIndex);
17 Возвращает lerp(LowerValue, UpperValue, Fraction)
```

<a id="sym-361696"></a>

## SamplePlanarFloatBuffer

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceAudioCommon.ush, строка 20 · function

```
float SamplePlanarFloatBuffer(Buffer<float> InBuffer,int ChannelCount,int ChannelResolution,float NormalizedPosition,int ChannelIndex)
```

AST · строки 20–33

```
22 Объявляет — float FrameIndex = saturate(NormalizedPosition) * (ChannelResolution - 1);
23 Объявляет — int LowerIndex = max(0, floor(FrameIndex));
24 Объявляет — int UpperIndex = min(LowerIndex + 1, ChannelResolution - 1);
25 Записывает в ChannelIndex значение clamp(ChannelIndex, 0, ChannelCount)
27 Объявляет — float Fraction = FrameIndex - LowerIndex;
29 Объявляет — float LowerValue = InBuffer.Load(ChannelIndex * ChannelCount + LowerIndex);
30 Объявляет — float UpperValue = InBuffer.Load(ChannelIndex * ChannelCount + UpperIndex);
32 Возвращает lerp(LowerValue, UpperValue, Fraction)
```

<a id="sym-361697"></a>

## NDICollisionQuery_GetCustomSceneDepth

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQuery.ush, строка 16 · function

```
float NDICollisionQuery_GetCustomSceneDepth(float2 ScreenUV)
```

AST · строки 16–23

```
18 Ветка препроцессора — #if (FEATURE_LEVEL <= FEATURE_LEVEL_ES3_1)
19   Возвращает ConvertFromDeviceZ(Texture2DSampleLevel(MobileSceneTextures.CustomDepthTexture, MobileSceneTextures.CustomDepthTextureSampler, ScreenUV, 0).r)
20   Ветка препроцессора — #else
21     Возвращает ConvertFromDeviceZ(Texture2DSampleLevel(SceneTexturesStruct.CustomDepthTexture, SceneTexturesStruct_CustomDepthTextureSampler, ScreenUV, 0).r)
```

<a id="sym-361698"></a>

## NDICollisionQuery_GetScenePartialDepth

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQuery.ush, строка 25 · function

```
float NDICollisionQuery_GetScenePartialDepth(float2 ScreenUV)
```

AST · строки 25–32

```
27 Ветка препроцессора — #if (FEATURE_LEVEL <= FEATURE_LEVEL_ES3_1)
28   Возвращает ConvertFromDeviceZ(Texture2DSampleLevel(MobileSceneTextures.ScenePartialDepthTexture, MobileSceneTextures.ScenePartialDepthTextureSampler, ScreenUV, 0).r)
29   Ветка препроцессора — #else
30     Возвращает ConvertFromDeviceZ(Texture2DSampleLevel(SceneTexturesStruct.ScenePartialDepthTexture, SceneTexturesStruct_ScenePartialDepthTextureSampler, ScreenUV, 0).r)
```

<a id="sym-361699"></a>

## NDICollisionQuery_QuerySceneDepthGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQuery.ush, строка 34 · function

```
void NDICollisionQuery_QuerySceneDepthGPU(in float3 In_SamplePos,in float3 In_LWCTile,out float Out_SceneDepth,out float3 Out_CameraPosWorld,out bool Out_IsInsideView,out float3 Out_WorldPos,out float3 Out_WorldNormal)
```

AST · строки 34–95

```
36 Записывает в Out_SceneDepth значение -1
37 Записывает в Out_WorldPos значение float3(0.0, 0.0, 0.0)
38 Записывает в Out_WorldNormal значение float3(0.0, 0.0, 1.0)
39 Записывает в Out_IsInsideView значение true
40 Объявляет — FLWCVector3 CameraPos = PrimaryView.TileOffset.WorldCameraOrigin;
41 Вызывает LWCSetTile(CameraPos, LWCGetTile(CameraPos) - In_LWCTile)
42 Записывает в Out_CameraPosWorld значение LWCToFloat(CameraPos)
44 Объявляет — FLWCVector3 LwcSamplePos = MakeLWCVector3(In_LWCTile, In_SamplePos);
45 Объявляет — float4 SamplePosition = float4(LWCToFloat(LWCAdd(LwcSamplePos, PrimaryView.TileOffset.PreViewTranslation)), 1);
46 Объявляет — float4 ClipPosition = mul(SamplePosition, View.TranslatedWorldToClip);
47 Объявляет — float2 ScreenPosition = ClipPosition.xy / ClipPosition.w;
50 Если (all(abs(ScreenPosition.xy) <= float2(1, 1)))
53   Объявляет — float2 ScreenUV = ScreenPosition * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz;
54   Объявляет — float SceneDepth = CalcSceneDepth(ScreenUV);
55   Объявляет — FLWCVector3 WorldPosition = WorldPositionFromSceneDepth(ScreenPosition.xy, SceneDepth);
57   Ветка препроцессора — #if NDICOLLISIONQUERY_USE_GBUFFER_NORMAL
58     Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
59       Объявляет — uint2 ScreenPos = uint2(ScreenUV * View.BufferSizeAndInvSize.xy);
60       Объявляет — float3 WorldNormal = SubstratePublic_GetWorldNormal(ScreenPos);
61       Ветка препроцессора — #else
62         Объявляет — FGBufferData GBuffer = GetGBufferData(ScreenUV, false);
63         Объявляет — float3 WorldNormal = GBuffer.WorldNormal;
65     Ветка препроцессора — #else
66       Объявляет — float CollisionDepthBounds = 500.0f;
67       Объявляет — float SceneDepth0 = CalcSceneDepth(ScreenUV + float2(View.BufferSizeAndInvSize.z, 0.0));
68       Объявляет — float SceneDepth1 = CalcSceneDepth(ScreenUV + float2(0.0, View.BufferSizeAndInvSize.w));
73       Если (max(abs(SceneDepth - SceneDepth0), abs(SceneDepth - SceneDepth1)) > CollisionDepthBounds)
75         Завершает вызов без значения
78       Объявляет — FLWCVector3 WorldPosition0 = WorldPositionFromSceneDepth(ScreenPosition.xy + float2(2 * View.ViewSizeAndInvSize.z, 0.0), SceneDepth0);
79       Объявляет — FLWCVector3 WorldPosition1 = WorldPositionFromSceneDepth(ScreenPosition.xy - float2(0.0, 2 * View.ViewSizeAndInvSize.w), SceneDepth1);
80       Объявляет — float3 WorldNormal = normalize(cross(LWCSubtract(WorldPosition0, WorldPosition).Offset, LWCSubtract(WorldPosition1, WorldPosition).Offset));
84   Вызывает LWCSetTile(WorldPosition, LWCGetTile(WorldPosition) - In_LWCTile)
87   Записывает в Out_SceneDepth значение SceneDepth
88   Записывает в Out_WorldPos значение LWCToFloat(WorldPosition)
89   Записывает в Out_WorldNormal значение WorldNormal
91 Иначе
93   Записывает в Out_IsInsideView значение false
```

<a id="sym-361700"></a>

## NDICollisionQuery_QueryScenePartialDepthGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQuery.ush, строка 97 · function

```
void NDICollisionQuery_QueryScenePartialDepthGPU(in float3 In_SamplePos,in float3 In_LWCTile,out float Out_SceneDepth,out float3 Out_CameraPosWorld,out bool Out_IsInsideView,out float3 Out_WorldPos,out float3 Out_WorldNormal)
```

AST · строки 97–153

```
99 Записывает в Out_SceneDepth значение -1
100 Записывает в Out_WorldPos значение float3(0.0, 0.0, 0.0)
101 Записывает в Out_WorldNormal значение float3(0.0, 0.0, 1.0)
102 Записывает в Out_IsInsideView значение true
103 Объявляет — FLWCVector3 CameraPos = PrimaryView.TileOffset.WorldCameraOrigin;
104 Вызывает LWCSetTile(CameraPos, LWCGetTile(CameraPos) - In_LWCTile)
105 Записывает в Out_CameraPosWorld значение LWCToFloat(CameraPos)
107 Объявляет — FLWCVector3 LwcSamplePos = MakeLWCVector3(In_LWCTile, In_SamplePos);
108 Объявляет — float4 SamplePosition = float4(LWCToFloat(LWCAdd(LwcSamplePos, PrimaryView.TileOffset.PreViewTranslation)), 1);
109 Объявляет — float4 ClipPosition = mul(SamplePosition, View.TranslatedWorldToClip);
110 Объявляет — float2 ScreenPosition = ClipPosition.xy / ClipPosition.w;
113 Если (all(abs(ScreenPosition.xy) <= float2(1, 1)))
116   Объявляет — float2 ScreenUV = ScreenPosition * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz;
118   Объявляет — float SceneDepth = NDICollisionQuery_GetScenePartialDepth(ScreenUV);
120   Объявляет — FLWCVector3 WorldPosition = WorldPositionFromSceneDepth(ScreenPosition.xy, SceneDepth);
125   Объявляет — float CollisionDepthBounds = 500.0f;
126   Объявляет — float SceneDepth0 = NDICollisionQuery_GetScenePartialDepth(ScreenUV + float2(View.BufferSizeAndInvSize.z, 0.0));
127   Объявляет — float SceneDepth1 = NDICollisionQuery_GetScenePartialDepth(ScreenUV + float2(0.0, View.BufferSizeAndInvSize.w));
132   Если (max(abs(SceneDepth - SceneDepth0), abs(SceneDepth - SceneDepth1)) > CollisionDepthBounds)
134     Завершает вызов без значения
137   Объявляет — FLWCVector3 WorldPosition0 = WorldPositionFromSceneDepth(ScreenPosition.xy + float2(2 * View.ViewSizeAndInvSize.z, 0.0), SceneDepth0);
138   Объявляет — FLWCVector3 WorldPosition1 = WorldPositionFromSceneDepth(ScreenPosition.xy - float2(0.0, 2 * View.ViewSizeAndInvSize.w), SceneDepth1);
139   Объявляет — float3 WorldNormal = normalize(cross(LWCSubtract(WorldPosition0, WorldPosition).Offset, LWCSubtract(WorldPosition1, WorldPosition).Offset));
142   Вызывает LWCSetTile(WorldPosition, LWCGetTile(WorldPosition) - In_LWCTile)
145   Записывает в Out_SceneDepth значение SceneDepth
146   Записывает в Out_WorldPos значение LWCToFloat(WorldPosition)
147   Записывает в Out_WorldNormal значение WorldNormal
149 Иначе
151   Записывает в Out_IsInsideView значение false
```

<a id="sym-361701"></a>

## NDICollisionQuery_QueryCustomDepthGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQuery.ush, строка 155 · function

```
void NDICollisionQuery_QueryCustomDepthGPU(in float3 In_SamplePos,in float3 In_LWCTile,out float Out_SceneDepth,out float3 Out_CameraPosWorld,out bool Out_IsInsideView,out float3 Out_WorldPos,out float3 Out_WorldNormal)
```

AST · строки 155–206

```
157 Записывает в Out_SceneDepth значение -1
158 Записывает в Out_WorldPos значение float3(0.0, 0.0, 0.0)
159 Записывает в Out_WorldNormal значение float3(0.0, 0.0, 1.0)
160 Записывает в Out_IsInsideView значение true
161 Объявляет — FLWCVector3 CameraPos = PrimaryView.TileOffset.WorldCameraOrigin;
162 Вызывает LWCSetTile(CameraPos, LWCGetTile(CameraPos) - In_LWCTile)
163 Записывает в Out_CameraPosWorld значение LWCToFloat(CameraPos)
165 Объявляет — FLWCVector3 LwcSamplePos = MakeLWCVector3(In_LWCTile, In_SamplePos);
166 Объявляет — float4 SamplePosition = float4(LWCToFloat(LWCAdd(LwcSamplePos, PrimaryView.TileOffset.PreViewTranslation)), 1);
167 Объявляет — float4 ClipPosition = mul(SamplePosition, View.TranslatedWorldToClip);
168 Объявляет — float2 ScreenPosition = ClipPosition.xy / ClipPosition.w;
171 Если (all(abs(ScreenPosition.xy) <= float2(1, 1)))
174   Объявляет — float2 ScreenUV = ScreenPosition * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz;
175   Объявляет — float SceneDepth = NDICollisionQuery_GetCustomSceneDepth(ScreenUV);
176   Объявляет — FLWCVector3 WorldPosition = WorldPositionFromSceneDepth(ScreenPosition.xy, SceneDepth);
178   Объявляет — float CollisionDepthBounds = 500.0f;
179   Объявляет — float SceneDepth0 = NDICollisionQuery_GetCustomSceneDepth(ScreenUV + float2(View.BufferSizeAndInvSize.z, 0.0));
180   Объявляет — float SceneDepth1 = NDICollisionQuery_GetCustomSceneDepth(ScreenUV + float2(0.0, View.BufferSizeAndInvSize.w));
185   Если (max(abs(SceneDepth - SceneDepth0), abs(SceneDepth - SceneDepth1)) > CollisionDepthBounds)
187     Завершает вызов без значения
190   Объявляет — FLWCVector3 WorldPosition0 = WorldPositionFromSceneDepth(ScreenPosition.xy + float2(2 * View.ViewSizeAndInvSize.z, 0.0), SceneDepth0);
191   Объявляет — FLWCVector3 WorldPosition1 = WorldPositionFromSceneDepth(ScreenPosition.xy - float2(0.0, 2 * View.ViewSizeAndInvSize.w), SceneDepth1);
192   Объявляет — float3 WorldNormal = normalize(cross(LWCSubtract(WorldPosition0, WorldPosition).Offset, LWCSubtract(WorldPosition1, WorldPosition).Offset));
195   Вызывает LWCSetTile(WorldPosition, LWCGetTile(WorldPosition) - In_LWCTile)
198   Записывает в Out_SceneDepth значение SceneDepth
199   Записывает в Out_WorldPos значение LWCToFloat(WorldPosition)
200   Записывает в Out_WorldNormal значение WorldNormal
202 Иначе
204   Записывает в Out_IsInsideView значение false
```

<a id="sym-361702"></a>

## NDICollisionQuery_QueryMeshDistanceFieldGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQuery.ush, строка 208 · function

```
void NDICollisionQuery_QueryMeshDistanceFieldGPU(in float3 In_SamplePos,in float3 In_LWCTile,out float Out_DistanceToNearestSurface,out float3 Out_FieldGradient,out bool Out_IsDistanceFieldValid)
```

AST · строки 208–222

```
210 Ветка препроцессора — #if PLATFORM_SUPPORTS_DISTANCE_FIELDS
211   Объявляет — FLWCVector3 LwcSamplePos = MakeLWCVector3(In_LWCTile, In_SamplePos);
212   Объявляет — float3 SamplePosition = LWCToFloat(LWCAdd(LwcSamplePos, PrimaryView.TileOffset.PreViewTranslation));
214   Записывает в Out_DistanceToNearestSurface значение GetDistanceToNearestSurfaceGlobal(SamplePosition)
215   Записывает в Out_FieldGradient значение GetDistanceFieldGradientGlobal(SamplePosition)
216   Записывает в Out_IsDistanceFieldValid значение (MaxGlobalDFAOConeDistance > 0) && !(Out_DistanceToNearestSurface > 0 && all(Out_FieldGradient == float3(0,0,0.001f)))
217   Ветка препроцессора — #else
218     Записывает в Out_DistanceToNearestSurface значение 0
219     Записывает в Out_FieldGradient значение (float3)0
220     Записывает в Out_IsDistanceFieldValid значение false
```

<a id="sym-361703"></a>

## NDICollisionQuery_QuerySceneDepthGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQueryTemplate.ush, строка 5 · prototype

```
NDICollisionQuery_QuerySceneDepthGPU(In_SamplePos,GetEngineOwnerLWCTile (),Out_SceneDepth,Out_CameraPosWorld,Out_IsInsideView,Out_WorldPos,Out_WorldNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-361704"></a>

## NDICollisionQuery_QueryScenePartialDepthGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQueryTemplate.ush, строка 10 · prototype

```
NDICollisionQuery_QueryScenePartialDepthGPU(In_SamplePos,GetEngineOwnerLWCTile (),Out_SceneDepth,Out_CameraPosWorld,Out_IsInsideView,Out_WorldPos,Out_WorldNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-361705"></a>

## NDICollisionQuery_QueryCustomDepthGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQueryTemplate.ush, строка 15 · prototype

```
NDICollisionQuery_QueryCustomDepthGPU(In_SamplePos,GetEngineOwnerLWCTile (),Out_SceneDepth,Out_CameraPosWorld,Out_IsInsideView,Out_WorldPos,Out_WorldNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-361706"></a>

## NDICollisionQuery_QueryMeshDistanceFieldGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceCollisionQueryTemplate.ush, строка 20 · prototype

```
NDICollisionQuery_QueryMeshDistanceFieldGPU(In_SamplePos,GetEngineOwnerLWCTile (),Out_DistanceToNearestSurface,Out_FieldGradient,Out_IsDistanceFieldValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-361707"></a>

## NDIDebugDraw_DrawBox

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 13 · function

```
void NDIDebugDraw_DrawBox(bool bDraw,float3 Location,float4 Rotation,float3 Extents,float4 Color)
```

AST · строки 13–56

```
15 Если ( bDraw && (NDIDebugDrawLineMaxInstances > 0) )
17   Объявляет — int NumLines = 12;
19   Объявляет — uint InstanceIndex = 0;
20   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], NumLines, InstanceIndex)
21   Если ( InstanceIndex + NumLines <= NDIDebugDrawLineMaxInstances )
23     Объявляет — float3x3 RotMatrix = NiagaraQuatTo3x3(Rotation);
24     Объявляет — float3 Points[] = { Location + mul(float3( Extents.x, Extents.y, Extents.z), RotMatrix), Location + mul(float3(-Extents.x, Extents.y, Extents.z), RotMatrix), Location + mul(float3(-Extents.x, -Extents.y, Extents.z), RotMatrix), Location + mul(float3( Extents.x, -Extents.y, Extents.z), RotMatrix), Location + mul(float3( Extents.x, Extents.y, -Extents.z), RotMatrix), Location + mul(float3(-Extents.x, Extents.y, -Extents.z), RotMatrix), Location + mul(float3(-Extents.x, -Extents.y, -Extents.z), RotMatrix), Location + mul(float3( Extents.x, -Extents.y, -Extents.z), RotMatrix), };
35     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 0, Points[0], Points[1], Color)
36     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 1, Points[1], Points[2], Color)
37     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 2, Points[2], Points[3], Color)
38     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 3, Points[3], Points[0], Color)
40     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 4, Points[4], Points[5], Color)
41     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 5, Points[5], Points[6], Color)
42     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 6, Points[6], Points[7], Color)
43     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 7, Points[7], Points[4], Color)
45     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 8, Points[0], Points[4], Color)
46     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 9, Points[1], Points[5], Color)
47     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex +10, Points[2], Points[6], Color)
48     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex +11, Points[3], Points[7], Color)
50   Иначе
53     Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -NumLines)
```

<a id="sym-361708"></a>

## NDIDebugDraw_Circle

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 58 · function

```
void NDIDebugDraw_Circle(bool bDraw,float3 Location,float3 XAxis,float3 YAxis,float Scale,int Segments,float4 Color)
```

AST · строки 58–89

```
60 Если ( bDraw && (NDIDebugDrawLineMaxInstances > 0) )
62   Записывает в Segments значение clamp(Segments, 4, 16)
64   Объявляет — uint InstanceIndex = 0;
65   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], Segments, InstanceIndex)
66   Если ( InstanceIndex + Segments <= NDIDebugDrawLineMaxInstances )
68     Объявляет — float3 X = XAxis * Scale;
69     Объявляет — float3 Y = YAxis * Scale;
71     Объявляет — float d = 2.0f * PI / float(Segments);
72     Объявляет — float u = 0.0f;
74     Объявляет — float3 LastPoint = Location + (X * cos(u)) + (Y * sin(u));
75     Цикл — for ( int i=0; i < Segments; ++i )
77       Обновляет u операцией += с d
78       Объявляет — float3 CurrPoint = Location + (X * cos(u)) + (Y * sin(u));
79       Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + i, LastPoint, CurrPoint, Color)
80       Записывает в LastPoint значение CurrPoint
83   Иначе
86     Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -Segments)
```

<a id="sym-361709"></a>

## NDIDebugDraw_DrawRectangle

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 91 · function

```
void NDIDebugDraw_DrawRectangle(bool bDraw,float3 Location,float3 XAxis,float3 YAxis,float2 Extents,int SegmentsX,int SegmentsY,float4 Color,bool bUnbounded)
```

AST · строки 91–137

```
93 Если ( bDraw && (NDIDebugDrawLineMaxInstances > 0) )
95   Объявляет — int LowerBound = bUnbounded ? 1 : 0;
96   Объявляет — int UpperBoundX = bUnbounded ? max(SegmentsX - 1, 1) : SegmentsX;
97   Объявляет — int UpperBoundY = bUnbounded ? max(SegmentsY - 1, 1) : SegmentsY;
99   Объявляет — int TotalSegments = (UpperBoundX - LowerBound + 1) + (UpperBoundY - LowerBound + 1);
101   Объявляет — uint InstanceIndex = 0;
102   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], TotalSegments, InstanceIndex)
103   Если (InstanceIndex + TotalSegments <= NDIDebugDrawLineMaxInstances)
105     Объявляет — float3 XAxisNorm = normalize(XAxis);
106     Объявляет — float3 YAxisNorm = normalize(YAxis);
108     Объявляет — float3 StartPosition = Location - ((XAxisNorm * Extents.x) + (YAxisNorm * Extents.y));
109     Объявляет — float2 Step = (Extents * 2) / float2(SegmentsX, SegmentsY);
110     Объявляет — float3 StepX = XAxisNorm * Step.x;
111     Объявляет — float3 StepY = YAxisNorm * Step.y;
114     Цикл — for (int X = LowerBound; X <= UpperBoundX; X++)
116       Объявляет — float3 LineStart = StartPosition + (StepX * X);
117       Объявляет — float3 LineEnd = LineStart + (StepY * SegmentsY);
119       Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, LineStart, LineEnd, Color)
123     Цикл — for (int Y = LowerBound; Y <= UpperBoundY; Y++)
125       Объявляет — float3 LineStart = StartPosition + (StepY * Y);
126       Объявляет — float3 LineEnd = LineStart + (StepX * SegmentsX);
128       Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, LineStart, LineEnd, Color)
131   Иначе
134     Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -TotalSegments)
```

<a id="sym-361710"></a>

## NDIDebugDraw_CoordinateSystem

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 139 · function

```
void NDIDebugDraw_CoordinateSystem(bool bDraw,float3 Location,float4 Rotation,float Scale)
```

AST · строки 139–160

```
141 Если ( bDraw && (NDIDebugDrawLineMaxInstances > 0) )
143   Объявляет — int NumLines = 3;
145   Объявляет — uint InstanceIndex = 0;
146   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], NumLines, InstanceIndex)
147   Если ( InstanceIndex + NumLines <= NDIDebugDrawLineMaxInstances )
149     Объявляет — float3x3 RotMatrix = NiagaraQuatTo3x3(Rotation);
150     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 0, Location, Location + (RotMatrix[0] * Scale), 0xff0000ff)
151     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 1, Location, Location + (RotMatrix[1] * Scale), 0x00ff00ff)
152     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex + 2, Location, Location + (RotMatrix[2] * Scale), 0x0000ffff)
154   Иначе
157     Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -NumLines)
```

<a id="sym-361711"></a>

## NDIDebugDraw_Grid2D

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 162 · function

```
void NDIDebugDraw_Grid2D(bool bDraw,float3 Center,float4 Rotation,float2 Extents,int2 NumCells,float4 Color)
```

AST · строки 162–196

```
164 Если ( bDraw && (NDIDebugDrawLineMaxInstances > 0) && (NumCells.x > 0) && (NumCells.y > 0) )
166   Объявляет — int NumLines = (NumCells.x + 1) * (NumCells.y + 1) * 2;
168   Объявляет — uint InstanceIndex = 0;
169   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], NumLines, InstanceIndex)
170   Если ( InstanceIndex + NumLines <= NDIDebugDrawLineMaxInstances )
172     Объявляет — float3x3 RotMatrix = NiagaraQuatTo3x3(Rotation);
173     Объявляет — float3 Corner = Center - mul(float3(Extents, 0), RotMatrix);
174     Объявляет — float3 XLength = mul(float3(Extents.x * 2.0f, 0.0f, 0.0f), RotMatrix);
175     Объявляет — float3 YLength = mul(float3(0.0f, Extents.y * 2.0f, 0.0f), RotMatrix);
176     Объявляет — float3 XDelta = XLength / float(NumCells.x);
177     Объявляет — float3 YDelta = YLength / float(NumCells.y);
179     Цикл — for (int X=0; X <= NumCells.x; ++X)
181       Объявляет — float3 XOffset = XDelta * float(X);
182       Цикл — for (int Y=0; Y <= NumCells.y; ++Y)
184         Объявляет — float3 YOffset = YDelta * float(Y);
185         Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Corner + XOffset, Corner + XOffset + YLength, Color)
186         Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Corner + YOffset, Corner + YOffset + XLength, Color)
190   Иначе
193     Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -NumLines)
```

<a id="sym-361712"></a>

## NDIDebugDraw_Grid3D

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 198 · function

```
void NDIDebugDraw_Grid3D(bool bDraw,float3 Center,float4 Rotation,float3 Extents,int3 NumCells,float4 Color)
```

AST · строки 198–243

```
200 Если ( bDraw && (NDIDebugDrawLineMaxInstances > 0) && (NumCells.x > 0) && (NumCells.y > 0) && (NumCells.z > 0) )
202   Объявляет — int NumLines = (NumCells.x + 1) * (NumCells.y + 1) * (NumCells.z + 1) * 4;
204   Объявляет — uint InstanceIndex = 0;
205   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], NumLines, InstanceIndex)
206   Если ( InstanceIndex + NumLines <= NDIDebugDrawLineMaxInstances )
208     Объявляет — float3x3 RotMatrix = NiagaraQuatTo3x3(Rotation);
210     Объявляет — float3 Corner = Center - mul(Extents, RotMatrix);
211     Объявляет — float3 XLength = mul(float3(Extents.x * 2.0f, 0.0f, 0.0f), RotMatrix);
212     Объявляет — float3 YLength = mul(float3(0.0f, Extents.y * 2.0f, 0.0f), RotMatrix);
213     Объявляет — float3 ZLength = mul(float3(0.0f, 0.0f, Extents.z * 2.0f), RotMatrix);
214     Объявляет — float3 XDelta = XLength / float(NumCells.x);
215     Объявляет — float3 YDelta = YLength / float(NumCells.y);
216     Объявляет — float3 ZDelta = ZLength / float(NumCells.z);
218     Цикл — for (int X = 0; X <= NumCells.x; ++X)
220       Объявляет — float3 XOffset = XDelta * float(X);
221       Цикл — for (int Y = 0; Y <= NumCells.y; ++Y)
223         Объявляет — float3 YOffset = YDelta * float(Y);
224         Цикл — for (int Z = 0; Z <= NumCells.z; ++Z)
226           Объявляет — float3 ZOffset = ZDelta * float(Z);
228           Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Corner + ZOffset + XOffset, Corner + ZOffset + XOffset + YLength, Color)
229           Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Corner + ZOffset + YOffset, Corner + ZOffset + YOffset + XLength, Color)
231           Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Corner + XOffset + YOffset, Corner + XOffset + YOffset + ZLength, Color)
232           Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Corner + XOffset + ZOffset, Corner + XOffset + ZOffset + YLength, Color)
237   Иначе
240     Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -NumLines)
```

<a id="sym-361713"></a>

## NDIDebugDraw_Line

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 245 · function

```
void NDIDebugDraw_Line(bool bDraw,float3 LineStart,float3 LineEnd,float4 Color)
```

AST · строки 245–261

```
247 Если ( bDraw && (NDIDebugDrawLineMaxInstances > 0) )
249   Объявляет — uint InstanceIndex = 0;
250   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], 1, InstanceIndex)
251   Если ( InstanceIndex < NDIDebugDrawLineMaxInstances )
253     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex, LineStart, LineEnd, Color)
255   Иначе
258     Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -1)
```

<a id="sym-361714"></a>

## NDIDebugDraw_Sphere

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 263 · function

```
void NDIDebugDraw_Sphere(bool bDraw,float3 Location,float Radius,int Segments,float4 Color)
```

AST · строки 263–315

```
265 Если ( bDraw && (NDIDebugDrawLineMaxInstances > 0) )
267   Записывает в Segments значение clamp(Segments, 4, 16)
268   Объявляет — int NumLines = Segments * Segments * 2;
270   Объявляет — uint InstanceIndex = 0;
271   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], NumLines, InstanceIndex)
272   Если ( InstanceIndex + NumLines <= NDIDebugDrawLineMaxInstances )
274     Объявляет — const float uinc = 2.0f * PI / float(Segments);
276     Объявляет — float ux = 0.0f;
277     Объявляет — float SinX0 = sin(ux);
278     Объявляет — float CosX0 = cos(ux);
279     Цикл — for (int x=0; x < Segments; ++x)
281       Обновляет ux операцией += с uinc
282       Объявляет — float SinX1 = sin(ux);
283       Объявляет — float CosX1 = cos(ux);
285       Объявляет — float uy = 0.0f;
286       Объявляет — float SinY0 = sin(uy);
287       Объявляет — float CosY0 = cos(uy);
288       Цикл — for (int y=0; y < Segments; ++y)
290         Обновляет uy операцией += с uinc
291         Объявляет — float SinY1 = sin(uy);
292         Объявляет — float CosY1 = cos(uy);
294         Объявляет — float3 Point0 = Location + float3(CosX0 * CosY0, SinY0, SinX0 * CosY0) * Radius;
295         Объявляет — float3 Point1 = Location + float3(CosX1 * CosY0, SinY0, SinX1 * CosY0) * Radius;
296         Объявляет — float3 Point2 = Location + float3(CosX0 * CosY1, SinY1, SinX0 * CosY1) * Radius;
297         Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Point0, Point1, Color)
298         Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Point0, Point2, Color)
300         Записывает в SinY0 значение SinY1
301         Записывает в CosY0 значение CosY1
304       Записывает в SinX0 значение SinX1
305       Записывает в CosX0 значение CosX1
309   Иначе
312     Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -NumLines)
```

<a id="sym-361715"></a>

## NDIDebugDraw_Cylinder

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 318 · function

```
void NDIDebugDraw_Cylinder(bool bDraw,float3 Location,float3 Axis,float Height,float Radius,int NumHeightSegments,int NumRadiusSegments,float4 Color)
```

AST · строки 318–379

```
320 Если ( bDraw && (NDIDebugDrawLineMaxInstances > 0) )
322   Записывает в NumHeightSegments значение clamp(NumHeightSegments, 1, 16)
323   Записывает в NumRadiusSegments значение clamp(NumRadiusSegments, 3, 16)
325   Объявляет — int NumLines = NumRadiusSegments + (NumRadiusSegments * NumHeightSegments + 1);
327   Объявляет — uint InstanceIndex = 0;
328   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], NumLines, InstanceIndex)
329   Если ( InstanceIndex + NumLines <= NDIDebugDrawLineMaxInstances )
331     Объявляет — float3 AxisNorm = normalize(Axis);
333     Объявляет — const float3x3 AxisRotation = NiagaraFindRotationBetweenNormals(float3(0,0,1), AxisNorm);
335     Объявляет — float3 TangentX = mul(AxisRotation, float3(1, 0, 0));
336     Объявляет — float3 TangentY = mul(AxisRotation, float3(0, 1, 0));
338     Объявляет — float3 TangentXScaled = TangentX * Radius;
339     Объявляет — float3 TangentYScaled = TangentY * Radius;
341     Объявляет — float3 HalfHeightOffset = AxisNorm * Height * 0.5f;
342     Объявляет — float3 AxisStep = AxisNorm * Height / NumHeightSegments;
344     Объявляет — float CurrentRotation = 0.0f;
345     Объявляет — float3 LastPoint = Location + (TangentXScaled * cos(CurrentRotation)) + (TangentYScaled * sin(CurrentRotation));
347     Цикл — for (int Idx = 1; Idx <= NumRadiusSegments; Idx++)
349       Записывает в CurrentRotation значение 2.0f * PI / NumRadiusSegments * Idx
350       Объявляет — float3 CurrentPoint = Location + (TangentXScaled * cos(CurrentRotation)) + (TangentYScaled * sin(CurrentRotation));
352       Объявляет — float3 LastBottom = LastPoint - HalfHeightOffset;
353       Объявляет — float3 LastTop = LastPoint + HalfHeightOffset;
355       Объявляет — float3 CurrentBottom = CurrentPoint - HalfHeightOffset;
356       Объявляет — float3 CurrentTop = CurrentPoint + HalfHeightOffset;
359       Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, CurrentBottom, CurrentTop, Color)
362       Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, LastBottom, CurrentBottom, Color)
365       Цикл — for (int HeightIdx = 1; HeightIdx <= NumHeightSegments; HeightIdx++)
367         Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, LastBottom + AxisStep * HeightIdx, CurrentBottom + AxisStep * HeightIdx, Color)
370       Записывает в LastPoint значение CurrentPoint
373   Иначе
376     Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -NumLines)
```

<a id="sym-361716"></a>

## NDIDebugDraw_Cone

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 381 · function

```
void NDIDebugDraw_Cone(bool bDraw,float3 Location,float3 Axis,float Height,float RadiusTop,float RadiusBottom,int NumHeightSegments,int NumRadiusSegments,float4 Color)
```

AST · строки 381–434

```
383 Если (!bDraw || (NDIDebugDrawLineMaxInstances <= 0))
385   Завершает вызов без значения
388 Записывает в NumHeightSegments значение clamp(NumHeightSegments, 2, 16)
389 Записывает в NumRadiusSegments значение clamp(NumRadiusSegments, 3, 16)
390 Объявляет — const int NumLines = NumRadiusSegments + (NumRadiusSegments * NumHeightSegments);
392 Объявляет — uint InstanceIndex = 0;
393 Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], NumLines, InstanceIndex)
394 Если (InstanceIndex + NumLines > NDIDebugDrawLineMaxInstances)
396   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -NumLines)
397   Завершает вызов без значения
400 Объявляет — const float3 AxisNorm = normalize(Axis);
401 Объявляет — const float4 Rotation = FindQuatBetweenNormals(float3(0, 0, 1), AxisNorm);
403 Объявляет — const float HeightOffset = Height * 0.5f;
404 Объявляет — const float HeightStep = Height / float(NumHeightSegments - 1);
406 Объявляет — const float HeightSegmentStepAlpha = 1.0f / float(NumHeightSegments - 1);
408 Объявляет — float CurrentRotation = 0.0f;
409 Объявляет — float3 LastPointNormal = float3(sin(CurrentRotation), cos(CurrentRotation), 0.0f);
411 Цикл — for (int Idx = 1; Idx <= NumRadiusSegments; Idx++)
413   Записывает в CurrentRotation значение 2.0f * PI / float(NumRadiusSegments) * Idx
415   Объявляет — const float3 CurrentPointNormal = float3(sin(CurrentRotation), cos(CurrentRotation), 0.0f);
416   Объявляет — const float3 CurrentBottom = RotateVectorByQuat(CurrentPointNormal * RadiusBottom + float3(0.0f, 0.0f, -HeightOffset), Rotation);
417   Объявляет — const float3 CurrentTop = RotateVectorByQuat(CurrentPointNormal * RadiusTop + float3(0.0f, 0.0f, Height - HeightOffset), Rotation);
419   Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Location + CurrentBottom, Location + CurrentTop, Color)
421   Цикл — for (int HeightIdx=0; HeightIdx < NumHeightSegments; ++HeightIdx)
423     Объявляет — const float RingRadius = lerp(RadiusBottom, RadiusTop, HeightSegmentStepAlpha * float(HeightIdx));
424     Объявляет — const float3 RingOffset = float3(0.0f, 0.0f, (HeightStep * float(HeightIdx)) - HeightOffset);
426     Объявляет — const float3 LastRingPosition = RotateVectorByQuat(LastPointNormal * RingRadius + RingOffset, Rotation);
427     Объявляет — const float3 CurrentRingPosition = RotateVectorByQuat(CurrentPointNormal * RingRadius + RingOffset, Rotation);
429     Вызывает PackLine(RWNDIDebugDrawLineVertex, InstanceIndex++, Location + LastRingPosition, Location + CurrentRingPosition, Color)
432   Записывает в LastPointNormal значение CurrentPointNormal
```

<a id="sym-361717"></a>

## NDIDebugDraw_Torus

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDraw.ush, строка 436 · function

```
void NDIDebugDraw_Torus(bool bDraw,float3 Location,float3 Axis,float MajorRadius,float MinorRadius,float MajorRadiusSegments,float MinorRadiusSegments,float4 Color)
```

AST · строки 436–501

```
438 Если (!bDraw || (NDIDebugDrawLineMaxInstances <= 0))
440   Завершает вызов без значения
443 Записывает в MinorRadiusSegments значение clamp(MinorRadiusSegments, 3, 32)
444 Записывает в MajorRadiusSegments значение clamp(MajorRadiusSegments, 3, 32)
446 Объявляет — const int NumLines = MajorRadiusSegments * MinorRadiusSegments * 2;
448 Объявляет — uint InstanceIndex = 0;
449 Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], NumLines, InstanceIndex)
450 Если (InstanceIndex + NumLines > NDIDebugDrawLineMaxInstances)
452   Вызывает InterlockedAdd(RWNDIDebugDrawArgs[1], -NumLines)
453   Завершает вызов без значения
456 Объявляет — const float3 AxisNorm = normalize(Axis);
457 Объявляет — const float4 Rotation = FindQuatBetweenNormals(float3(0, 0, 1), AxisNorm);
459 Объявляет — const float3 TangentX = RotateVectorByQuat(float3(1, 0, 0), Rotation);
460 Объявляет — const float3 TangentY = RotateVectorByQuat(float3(0, 1, 0), Rotation);
462 Объявляет — const float MajorRotationDelta = 2.0f * PI / float(MajorRadiusSegments);
463 Объявляет — const float MinorRotationDelta = 2.0f * PI / float(MinorRadiusSegments);
465 Объявляет — float CurrentMajorRotation = 0.0f;
466 Объявляет — float3 PreviousMajorNormal = (TangentX * cos(CurrentMajorRotation)) + (TangentY * sin(CurrentMajorRotation));
468 Цикл — for (int MajorIdx = 0; MajorIdx < MajorRadiusSegments; ++MajorIdx)
470   Обновляет CurrentMajorRotation операцией += с MajorRotationDelta
471   Объявляет — const float3 CurrentMajorNormal = (TangentX * cos(CurrentMajorRotation)) + (TangentY * sin(CurrentMajorRotation));
473   Объявляет — float CurrentMinorRotation = 0.0f;
474   Объявляет — float3 PreviousMinorNormal = (CurrentMajorNormal * cos(CurrentMinorRotation)) + (AxisNorm * sin(CurrentMinorRotation));
476   Цикл — for (int MinorIdx = 0; MinorIdx < MinorRadiusSegments; ++MinorIdx)
478     Обновляет CurrentMinorRotation операцией += с MinorRotationDelta
479     Объявляет — const float3 CurrentMinorNormal = (CurrentMajorNormal * cos(CurrentMinorRotation)) + (AxisNorm * sin(CurrentMinorRotation));
481     Вызывает PackLine( RWNDIDebugDrawLineVertex, InstanceIndex++, Location + CurrentMajorNormal * MajorRadius + PreviousMinorNormal * MinorRadius, Location + CurrentMajorNormal * MajorRadius + CurrentMinorNormal * MinorRadius, Color )
488     Объявляет — const float3 PreviousMajorMinorNormal = (PreviousMajorNormal * cos(CurrentMinorRotation)) + (AxisNorm * sin(CurrentMinorRotation));
489     Вызывает PackLine( RWNDIDebugDrawLineVertex, InstanceIndex++, Location + PreviousMajorNormal * MajorRadius + PreviousMajorMinorNormal * MinorRadius, Location + CurrentMajorNormal * MajorRadius + CurrentMinorNormal * MinorRadius, Color )
496     Записывает в PreviousMinorNormal значение CurrentMinorNormal
499   Записывает в PreviousMajorNormal значение CurrentMajorNormal
```

<a id="sym-361718"></a>

## NDIDebugDraw_Line

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 5 · prototype

```
NDIDebugDraw_Line(bExecute,LineStart,LineEnd,Color)
```

Вхождение вызова · строки 5–5

```
5 В теле другой функции вызывается NDIDebugDraw_Line(bExecute, LineStart, LineEnd, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361719"></a>

## NDIDebugDraw_DrawRectangle

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 10 · prototype

```
NDIDebugDraw_DrawRectangle(bExecute,Location,XAxis,YAxis,Extents,NumXSegments,NumYSegments,Color,bUnbounded)
```

Вхождение вызова · строки 10–10

```
10 В теле другой функции вызывается NDIDebugDraw_DrawRectangle(bExecute, Location, XAxis, YAxis, Extents, NumXSegments, NumYSegments, Color, bUnbounded). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361720"></a>

## NDIDebugDraw_Circle

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 16 · prototype

```
NDIDebugDraw_Circle(bExecute,Location,XAxis,YAxis,Scale,Segments,Color)
```

Вхождение вызова · строки 16–16

```
16 В теле другой функции вызывается NDIDebugDraw_Circle(bExecute, Location, XAxis, YAxis, Scale, Segments, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361721"></a>

## NDIDebugDraw_DrawBox

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 21 · prototype

```
NDIDebugDraw_DrawBox(bExecute,Location,Rotation,Extents,Color)
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается NDIDebugDraw_DrawBox(bExecute, Location, Rotation, Extents, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361722"></a>

## NDIDebugDraw_Sphere

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 26 · prototype

```
NDIDebugDraw_Sphere(bExecute,LineStart,Radius,Segments,Color)
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается NDIDebugDraw_Sphere(bExecute, LineStart, Radius, Segments, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361723"></a>

## NDIDebugDraw_Cylinder

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 31 · prototype

```
NDIDebugDraw_Cylinder(bExecute,Location,Axis,Height,Radius,NumHeightSegments,NumRadiusSegments,Color)
```

Вхождение вызова · строки 31–31

```
31 В теле другой функции вызывается NDIDebugDraw_Cylinder(bExecute, Location, Axis, Height, Radius, NumHeightSegments, NumRadiusSegments, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361724"></a>

## NDIDebugDraw_Cone

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 36 · prototype

```
NDIDebugDraw_Cone(bExecute,Location,Axis,Height,RadiusTop,RadiusBottom,NumHeightSegments,NumRadiusSegments,Color)
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается NDIDebugDraw_Cone(bExecute, Location, Axis, Height, RadiusTop, RadiusBottom, NumHeightSegments, NumRadiusSegments, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361725"></a>

## NDIDebugDraw_Torus

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 41 · prototype

```
NDIDebugDraw_Torus(bExecute,Location,Axis,MajorRadius,MinorRadius,MajorRadiusSegments,MinorRadiusSegments,Color)
```

Вхождение вызова · строки 41–41

```
41 В теле другой функции вызывается NDIDebugDraw_Torus(bExecute, Location, Axis, MajorRadius, MinorRadius, MajorRadiusSegments, MinorRadiusSegments, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361726"></a>

## NDIDebugDraw_CoordinateSystem

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 46 · prototype

```
NDIDebugDraw_CoordinateSystem(bExecute,Location,Rotation,Scale)
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается NDIDebugDraw_CoordinateSystem(bExecute, Location, Rotation, Scale). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361727"></a>

## NDIDebugDraw_Grid2D

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 51 · prototype

```
NDIDebugDraw_Grid2D(bExecute,Center,Rotation,Extents,int2 (NumCellsX,NumCellsY),Color)
```

Вхождение вызова · строки 51–51

```
51 В теле другой функции вызывается NDIDebugDraw_Grid2D(bExecute, Center, Rotation, Extents, int2(NumCellsX, NumCellsY), Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361728"></a>

## NDIDebugDraw_Grid3D

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDebugDrawTemplate.ush, строка 56 · prototype

```
NDIDebugDraw_Grid3D(bExecute,Center,Rotation,Extents,int3 (NumCellsX,NumCellsY,NumCellsZ),Color)
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается NDIDebugDraw_Grid3D(bExecute, Center, Rotation, Extents, int3(NumCellsX, NumCellsY, NumCellsZ), Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361729"></a>

## _GetPositionOffsetUnsafe

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDynamicMeshTemplate.ush, строка 26 · prototype

```
_GetPositionOffsetUnsafe(Vertex)
```

Реализация для этой записи пока не установлена.

<a id="sym-361730"></a>

## _GetTangentBasisOffsetUnsafe

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDynamicMeshTemplate.ush, строка 31 · prototype

```
_GetTangentBasisOffsetUnsafe(Vertex)
```

Реализация для этой записи пока не установлена.

<a id="sym-361731"></a>

## _GetTexCoordOffsetUnsafe

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDynamicMeshTemplate.ush, строка 36 · prototype

```
_GetTexCoordOffsetUnsafe(Vertex,TexCoord)
```

Реализация для этой записи пока не установлена.

<a id="sym-361732"></a>

## _GetColorOffsetUnsafe

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDynamicMeshTemplate.ush, строка 41 · prototype

```
_GetColorOffsetUnsafe(Vertex)
```

Реализация для этой записи пока не установлена.

<a id="sym-361733"></a>

## _SetVertexPositionUnsafe

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDynamicMeshTemplate.ush, строка 88 · function

```
_SetVertexPositionUnsafe(int Vertex,float3 Position)
```

Текст тела в диапазоне Ctags · строки 88–94

```
90 Строка реализации — uint Offset = {ParameterName}_GetPositionOffsetUnsafe(Vertex);
91 Строка реализации — {ParameterName}_VertexBuffer[Offset + 0] = asuint(Position.x);
92 Строка реализации — {ParameterName}_VertexBuffer[Offset + 1] = asuint(Position.y);
93 Строка реализации — {ParameterName}_VertexBuffer[Offset + 2] = asuint(Position.z);
```

<a id="sym-361734"></a>

## _SetVertexTangentBasisUnsafe

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDynamicMeshTemplate.ush, строка 96 · function

```
_SetVertexTangentBasisUnsafe(int Vertex,float3 TangentX,float3 TangentY,float3 TangentZ)
```

Текст тела в диапазоне Ctags · строки 96–102

```
98 Строка реализации — uint Offset = {ParameterName}_GetTangentBasisOffsetUnsafe(Vertex);
99 Строка реализации — uint TangentSign = dot(cross(TangentX, TangentZ), TangentY) < 0 ? 0x80 : 0x7f;
100 Строка реализации — {ParameterName}_VertexBuffer[Offset + 0] = {ParameterName}_PackTangent(TangentX, TangentSign);
101 Строка реализации — {ParameterName}_VertexBuffer[Offset + 1] = {ParameterName}_PackTangent(TangentZ, TangentSign);
```

<a id="sym-361735"></a>

## _SetVertexTexCoordUnsafe

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDynamicMeshTemplate.ush, строка 104 · function

```
_SetVertexTexCoordUnsafe(int Vertex,float2 TexCoord,int TexCoordIndex)
```

Текст тела в диапазоне Ctags · строки 104–109

```
106 Строка реализации — uint Offset = {ParameterName}_GetTexCoordOffsetUnsafe(Vertex, TexCoordIndex);
107 Строка реализации — {ParameterName}_VertexBuffer[Offset + 0] = asuint(TexCoord.x);
108 Строка реализации — {ParameterName}_VertexBuffer[Offset + 1] = asuint(TexCoord.y);
```

<a id="sym-361736"></a>

## _SetVertexColorUnsafe

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceDynamicMeshTemplate.ush, строка 111 · function

```
_SetVertexColorUnsafe(int Vertex,float4 Color)
```

AST с фрагментами · строки 111–115

```
113 Объявляет — uint Offset = {ParameterName}
113 Вызывает _GetColorOffsetUnsafe(Vertex)
114 Объявляет — ParameterName}_VertexBuffer[Offset] = {ParameterName}_PackColor(Color);
```

<a id="sym-361737"></a>

## Load

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceLandscape.ush, строка 297 · prototype

```
_CachedPhysMatTexture. Load(SampleIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-361738"></a>

## InterlockedAdd

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceMemoryBufferTemplate.ush, строка 167 · prototype

```
_Buffer. InterlockedAdd(ElementOffset,Value,PreviousValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-361739"></a>

## InterlockedAnd

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceMemoryBufferTemplate.ush, строка 177 · prototype

```
_Buffer. InterlockedAnd(ElementOffset,Value,PreviousValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-361740"></a>

## InterlockedCompareExchange

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceMemoryBufferTemplate.ush, строка 187 · prototype

```
_Buffer. InterlockedCompareExchange(ElementOffset,Comperand,Value,PreviousValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-361741"></a>

## InterlockedMax

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceMemoryBufferTemplate.ush, строка 197 · prototype

```
_Buffer. InterlockedMax(ElementOffset,Value,PreviousValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-361742"></a>

## InterlockedMin

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceMemoryBufferTemplate.ush, строка 207 · prototype

```
_Buffer. InterlockedMin(ElementOffset,Value,PreviousValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-361743"></a>

## InterlockedOr

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceMemoryBufferTemplate.ush, строка 217 · prototype

```
_Buffer. InterlockedOr(ElementOffset,Value,PreviousValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-361744"></a>

## InterlockedXor

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceMemoryBufferTemplate.ush, строка 227 · prototype

```
_Buffer. InterlockedXor(ElementOffset,Value,PreviousValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-361745"></a>

## ComputeClosestPointMeshDistanceField

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceRigidMeshCollisionQuery.ush, строка 576 · prototype

```
ComputeClosestPointMeshDistanceField(DFIndex,LWCWorldPosition,OutClosestDistance,SampledWorldPosition,OutClosestNormal,MaxEncodedDistance,NormalIsValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-361746"></a>

## ComputeClosestPointMeshDistanceField

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceRigidMeshCollisionQuery.ush, строка 618 · prototype

```
ComputeClosestPointMeshDistanceField(DFIndex,LWCWorldPosition,OutClosestDistance,SampledWorldPosition,OutClosestNormal,MaxEncodedDistance,NormalIsValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-361747"></a>

## InterlockedExchange

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSimpleCounterTemplate.ush, строка 16 · prototype

```
InterlockedExchange(RWInstanceCounts[{ParameterName}_CountOffset],NewValue,PrevValue)
```

Вхождение вызова · строки 16–16

```
16 В теле другой функции вызывается InterlockedExchange(RWInstanceCounts[{ParameterName}_CountOffset], NewValue, PrevValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361748"></a>

## InterlockedExchange

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSimpleCounterTemplate.ush, строка 24 · prototype

```
InterlockedExchange(RWInstanceCounts[{ParameterName}_CountOffset],NewValue,PrevValue)
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается InterlockedExchange(RWInstanceCounts[{ParameterName}_CountOffset], NewValue, PrevValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361749"></a>

## InterlockedAdd

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSimpleCounterTemplate.ush, строка 36 · prototype

```
InterlockedAdd(RWInstanceCounts[{ParameterName}_CountOffset],Amount,PrevValue)
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается InterlockedAdd(RWInstanceCounts[{ParameterName}_CountOffset], Amount, PrevValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361750"></a>

## DISKelMesh_Random

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMesh.ush, строка 36 · function

```
float DISKelMesh_Random(uint S1,uint S2,uint S3)
```

AST · строки 36–39

```
38 Возвращает S3 == 0xffffffff ? NiagaraInternalNoise(S1, S2, S3) : rand(1.0f, S1, S2, S3)
```

<a id="sym-361751"></a>

## DISKelMesh_RandomBarycentricCoord

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMesh.ush, строка 50 · function

```
float3 DISKelMesh_RandomBarycentricCoord(uint Seed1,uint Seed2,uint Seed3)
```

AST · строки 50–57

```
52 Объявляет — float r0 = DISKelMesh_Random(Seed1, Seed2, Seed3);
53 Объявляет — float r1 = DISKelMesh_Random(Seed1, Seed2, Seed3);
54 Объявляет — float sqrt0 = sqrt(r0);
55 Объявляет — float sqrt1 = sqrt(r1);
56 Возвращает float3(1.0f - sqrt0, sqrt0 * (1.0 - r1), r1 * sqrt0)
```

<a id="sym-361752"></a>

## DISkelMesh_UnpackIndices4x8

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMesh.ush, строка 59 · function

```
int4 DISkelMesh_UnpackIndices4x8(uint Packed)
```

Возвращает результат int4 с аргументами Packed & 0xff, Packed >> 8 & 0xff, Packed >> 16 & 0xff, Packed >> 24 & 0xff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает int4(Packed & 0xff, Packed >> 8 & 0xff, Packed >> 16 & 0xff, Packed >> 24 & 0xff)
```

<a id="sym-361753"></a>

## DISkelMesh_UnpackIndices4x16

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMesh.ush, строка 64 · function

```
int4 DISkelMesh_UnpackIndices4x16(uint PackedA,uint PackedB)
```

Возвращает результат int4 с аргументами PackedA & 0xffff, PackedA >> 16 & 0xffff, PackedB & 0xffff, PackedB >> 16 & 0xffff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает int4(PackedA & 0xffff, PackedA >> 16 & 0xffff, PackedB & 0xffff, PackedB >> 16 & 0xffff)
```

<a id="sym-361754"></a>

## DISkelMesh_UnpackWeights4x8

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMesh.ush, строка 69 · function

```
float4 DISkelMesh_UnpackWeights4x8(uint Packed)
```

AST · строки 69–72

```
71 Возвращает float4(Packed & 0xff, Packed >> 8 & 0xff, Packed >> 16 & 0xff, Packed >> 24 & 0xff) / 255.0f
```

<a id="sym-361755"></a>

## DISkelMesh_UnpackWeights4x16

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMesh.ush, строка 74 · function

```
float4 DISkelMesh_UnpackWeights4x16(uint PackedA,uint PackedB)
```

AST · строки 74–77

```
76 Возвращает float4(PackedA & 0xffff, PackedA >> 16 & 0xffff, PackedB & 0xffff, PackedB >> 16 & 0xffff) / 65535.0f
```

<a id="sym-361756"></a>

## DISkelMesh_NormalizedAabbTriangleIntersection

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMesh.ush, строка 91 · function

```
bool DISkelMesh_NormalizedAabbTriangleIntersection(float2 A,float2 B,float2 C)
```

AST · строки 91–118

```
93 Объявляет — float2 TriAabbMin = float2(min3(A.x, B.x, C.x), min3(A.y, B.y, C.y));
94 Объявляет — float2 TriAabbMax = float2(max3(A.x, B.x, C.x), max3(A.y, B.y, C.y));
96 Если (any(TriAabbMin > 1.0f) || any(TriAabbMax < 0.0f))
98   Возвращает false
101 Операция — #define AXIS_COUNT 3
102 Объявляет — float2 TriangleEdges[AXIS_COUNT] = { C - B, A - C, B - A };
104 Цикл — for (int i = 0; i < AXIS_COUNT; ++i)
106   Объявляет — float2 Axis = TriangleEdges[i].yx * (float2(-1.0f, 0.0f));
107   Объявляет — float AabbSegmentMin = min(0.0f, min3(Axis.x, Axis.y, Axis.x + Axis.y));
108   Объявляет — float AabbSegmentMax = max(0.0f, max3(Axis.x, Axis.y, Axis.x + Axis.y));
109   Объявляет — float TriangleSegmentMin = min3(dot(A, Axis), dot(B, Axis), dot(C, Axis));
110   Объявляет — float TriangleSegmentMax = max3(dot(A, Axis), dot(B, Axis), dot(C, Axis));
111   Если (AabbSegmentMin > TriangleSegmentMax || AabbSegmentMax < TriangleSegmentMin)
113     Возвращает false
117 Возвращает true
```

<a id="sym-361757"></a>

## DISKelMesh_QuatSlerp

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMesh.ush, строка 120 · function

```
float4 DISKelMesh_QuatSlerp(float4 Quat1,float4 Quat2,float Slerp)
```

AST · строки 120–143

```
122 Объявляет — const float RawCosom = dot(Quat1, Quat2);
123 Объявляет — const float Cosom = abs(RawCosom);
125 Объявляет — float Scale0, Scale1;
126 Если (Cosom < 0.9999f)
128   Объявляет — const float Omega = acos(Cosom);
129   Объявляет — const float InvSin = 1.f / sin(Omega);
130   Записывает в Scale0 значение sin((1.f - Slerp) * Omega) * InvSin
131   Записывает в Scale1 значение sin(Slerp * Omega) * InvSin
133 Иначе
135   Записывает в Scale0 значение 1.0f - Slerp
136   Записывает в Scale1 значение Slerp
140 Записывает в Scale1 значение RawCosom >= 0.0f ? Scale1 : -Scale1
142 Возвращает (Scale0 * Quat1) + (Scale1 * Quat2)
```

<a id="sym-361758"></a>

## UvMapping_GetTriangleCoordAtUV

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMeshTemplate.ush, строка 725 · prototype

```
UvMapping_GetTriangleCoordAtUV(MappingParam,Enabled,InUv,InTolerance,OutTriangle,OutBaryCoord,OutIsValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-361759"></a>

## UvMapping_GetTriangleCoordInAabb

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceSkeletalMeshTemplate.ush, строка 738 · prototype

```
UvMapping_GetTriangleCoordInAabb(MappingParam,Enabled,InUvMin,InUvMax,OutTriangle,OutBaryCoord,OutIsValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-361760"></a>

## ComputeClosestPointMeshDistanceField_LWCTiled

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceStaticMeshIndirectTemplate.ush, строка 58 · prototype

```
ComputeClosestPointMeshDistanceField_LWCTiled(DFIndex,WorldPosition,OutClosestDistance,OutClosestPosition,OutClosestNormal,OutMaxEncodedDistance,OutNormalIsValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-361761"></a>

## UvMapping_GetTriangleCoordAtUV

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceStaticMeshTemplate.ush, строка 803 · prototype

```
UvMapping_GetTriangleCoordAtUV(MappingParam,Enabled,InUv,InTolerance,OutTriangle,OutBaryCoord,OutIsValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-361762"></a>

## UvMapping_GetTriangleCoordInAabb

Plugins/FX/Niagara/Shaders/Private/NiagaraDataInterfaceStaticMeshTemplate.ush, строка 816 · prototype

```
UvMapping_GetTriangleCoordInAabb(MappingParam,Enabled,InUvMin,InUvMax,OutTriangle,OutBaryCoord,OutIsValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-361763"></a>

## UnpackLine

Plugins/FX/Niagara/Shaders/Private/NiagaraDebugDraw.usf, строка 44 · prototype

```
UnpackLine(GpuLineBuffer,InstanceID,Position0,Position1,Color)
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается UnpackLine(GpuLineBuffer, InstanceID, Position0, Position1, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361764"></a>

## PackLine

Plugins/FX/Niagara/Shaders/Private/NiagaraDebugDraw.ush, строка 10 · function

```
void PackLine(RWBuffer<uint> OutBuffer,uint InstanceIndex,float3 InPosition0,float3 InPosition1,uint InPackedColor)
```

AST · строки 10–23

```
12 Объявляет — uint BufferOffset = InstanceIndex * 7;
14 Записывает в OutBuffer[BufferOffset + 0] значение asuint(InPosition0.x)
15 Записывает в OutBuffer[BufferOffset + 1] значение asuint(InPosition0.y)
16 Записывает в OutBuffer[BufferOffset + 2] значение asuint(InPosition0.z)
18 Записывает в OutBuffer[BufferOffset + 3] значение asuint(InPosition1.x)
19 Записывает в OutBuffer[BufferOffset + 4] значение asuint(InPosition1.y)
20 Записывает в OutBuffer[BufferOffset + 5] значение asuint(InPosition1.z)
22 Записывает в OutBuffer[BufferOffset + 6] значение InPackedColor
```

<a id="sym-361765"></a>

## PackLine

Plugins/FX/Niagara/Shaders/Private/NiagaraDebugDraw.ush, строка 25 · function

```
void PackLine(RWBuffer<uint> OutBuffer,uint InstanceIndex,float3 InPosition0,float3 InPosition1,float4 InColor)
```

AST · строки 25–33

```
27 Объявляет — uint PackedColor = 0;
28 Записывает в PackedColor значение uint(saturate(InColor.x) * 255.0f) << 24
29 Обновляет PackedColor операцией |= с uint(saturate(InColor.y) * 255.0f) << 16
30 Обновляет PackedColor операцией |= с uint(saturate(InColor.z) * 255.0f) << 8
31 Обновляет PackedColor операцией |= с uint(saturate(InColor.w) * 255.0f) << 0
32 Вызывает PackLine(OutBuffer, InstanceIndex, InPosition0, InPosition1, PackedColor)
```

<a id="sym-361766"></a>

## UnpackLine

Plugins/FX/Niagara/Shaders/Private/NiagaraDebugDraw.ush, строка 35 · function

```
void UnpackLine(in Buffer<uint> InBuffer,uint InstanceIndex,out float3 OutPosition0,out float3 OutPosition1,out float4 OutColor)
```

AST · строки 35–52

```
37 Объявляет — uint BufferOffset = InstanceIndex * 7;
39 Записывает в OutPosition0.x значение asfloat(InBuffer[BufferOffset + 0])
40 Записывает в OutPosition0.y значение asfloat(InBuffer[BufferOffset + 1])
41 Записывает в OutPosition0.z значение asfloat(InBuffer[BufferOffset + 2])
43 Записывает в OutPosition1.x значение asfloat(InBuffer[BufferOffset + 3])
44 Записывает в OutPosition1.y значение asfloat(InBuffer[BufferOffset + 4])
45 Записывает в OutPosition1.z значение asfloat(InBuffer[BufferOffset + 5])
47 Объявляет — uint PackedColor = InBuffer[BufferOffset + 6];
48 Записывает в OutColor.x значение float((PackedColor >> 24) & 0xff) / 255.0f
49 Записывает в OutColor.y значение float((PackedColor >> 16) & 0xff) / 255.0f
50 Записывает в OutColor.z значение float((PackedColor >> 8) & 0xff) / 255.0f
51 Записывает в OutColor.w значение float((PackedColor >> 0) & 0xff) / 255.0f
```

<a id="sym-361767"></a>

## GetDistanceToMeshDistanceField

Plugins/FX/Niagara/Shaders/Private/NiagaraDistanceFieldQueries.ush, строка 9 · function

```
float GetDistanceToMeshDistanceField(int DFIndex,const FDFVector3 LWCWorldPosition,const float MaxDistance)
```

AST с фрагментами · строки 9–34

```
11 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(DFIndex);
14 Объявляет — const float3 VolumePosition = DFMultiplyAffineDemote(LWCWorldPosition, DFObjectData.WorldToVolume);
15 Объявляет — const float3 ClampedVolumePosition = clamp(VolumePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
17 Объявляет — const float3 ToBox = (abs(ClampedVolumePosition) - DFObjectData.VolumePositionExtent) * DFObjectData.VolumeToWorldScale;
18 Объявляет — const float DistanceToBoxOutside = length(max(0.0f, ToBox));
19 Объявляет — const float DistanceToBoxInside = min(0.0f, max3(ToBox.x, ToBox.y, ToBox.z));
20 Объявляет — const float DistanceToBox = DistanceToBoxOutside + DistanceToBoxInside;
22 Объявляет — float DistanceToOccluder = MaxDistance;
24 Объявляет — BRANCH if (DistanceToBox < MaxDistance)
27 Объявляет — uint NumMips = LoadDFAssetData(DFObjectData.AssetIndex, 0).NumMips;
28 Объявляет — FDFAssetData DFAssetData = LoadDFAssetData(DFObjectData.AssetIndex, NumMips - 1);
30 Записывает в DistanceToOccluder значение DistanceToMeshSurfaceStandalone(ClampedVolumePosition, DFObjectData) * DFObjectData.VolumeScale
33 Возвращает DistanceToOccluder
```

<a id="sym-361768"></a>

## ComputeClosestPointMeshDistanceField

Plugins/FX/Niagara/Shaders/Private/NiagaraDistanceFieldQueries.ush, строка 36 · function

```
void ComputeClosestPointMeshDistanceField(int DFIndex,const FDFVector3 LWCWorldPosition,const float GridSampledDistance,out float3 OutClosestPosition,out float3 OutClosestNormal,out float MaxEncodedDistance,out bool bNormalIsValid)
```

AST · строки 36–68

```
38 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(DFIndex);
40 Объявляет — const float3 VolumePosition = DFMultiplyAffineDemote(LWCWorldPosition, DFObjectData.WorldToVolume);
41 Объявляет — const float3 ClampedVolumePosition = clamp(VolumePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
43 Объявляет — uint NumMips = LoadDFAssetData(DFObjectData.AssetIndex, 0).NumMips;
44 Объявляет — FDFAssetData DFAssetData = LoadDFAssetData(DFObjectData.AssetIndex, NumMips - 1);
46 Записывает в MaxEncodedDistance значение (DFAssetData.DistanceFieldToVolumeScaleBias.x + DFAssetData.DistanceFieldToVolumeScaleBias.y) * DFObjectData.VolumeScale
48 Объявляет — float3 VolumeGradient = CalculateMeshSDFGradient(ClampedVolumePosition, DFAssetData);
49 Объявляет — float VolumeGradientLength = length(VolumeGradient);
50 Объявляет — float3 VolumeNormal = VolumeGradientLength > 0.0f ? VolumeGradient / VolumeGradientLength : 0;
53 Объявляет — float4x4 WorldToVolume = DFHackToFloat(DFObjectData.WorldToVolume);
54 Объявляет — float3 WorldGradient = mul(VolumeNormal, transpose((float3x3)WorldToVolume));
55 Объявляет — float WorldGradientLength = length(WorldGradient);
58 Записывает в bNormalIsValid значение WorldGradientLength > 0.0f && (MaxEncodedDistance - abs(GridSampledDistance) > 1e-8)
61 Если (bNormalIsValid)
63   Записывает в OutClosestNormal значение WorldGradient / WorldGradientLength
65   Объявляет — const float3 WorldClampedPosition = DFDemote(DFMultiplyAffine(ClampedVolumePosition, DFObjectData.VolumeToWorld));
66   Записывает в OutClosestPosition значение WorldClampedPosition - OutClosestNormal * GridSampledDistance
```

<a id="sym-361769"></a>

## ModuloPrecise

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 33 · function

```
float4 ModuloPrecise(float4 x,float4 y)
```

AST · строки 33–33

```
33 Возвращает x - y * trunc(x/y)
```

<a id="sym-361770"></a>

## ModuloPrecise

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 34 · function

```
float3 ModuloPrecise(float3 x,float3 y)
```

AST · строки 34–34

```
34 Возвращает x - y * trunc(x/y)
```

<a id="sym-361771"></a>

## ModuloPrecise

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 35 · function

```
float2 ModuloPrecise(float2 x,float2 y)
```

AST · строки 35–35

```
35 Возвращает x - y * trunc(x/y)
```

<a id="sym-361772"></a>

## ModuloPrecise

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 36 · function

```
float ModuloPrecise(float x,float y)
```

AST · строки 36–36

```
36 Возвращает x - y * trunc(x/y)
```

<a id="sym-361773"></a>

## ModuloPrecise

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 37 · function

```
int ModuloPrecise(int x,int y)
```

AST · строки 37–37

```
37 Возвращает x - y * (x/y)
```

<a id="sym-361774"></a>

## Modulo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 38 · function

```
int Modulo(int x,int y)
```

AST · строки 38–38

```
38 Возвращает x - y * (x/y)
```

<a id="sym-361775"></a>

## Reciprocal

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 42 · function

```
float4 Reciprocal(float4 x)
```

AST · строки 42–42

```
42 Возвращает 1.0f/x
```

<a id="sym-361776"></a>

## Reciprocal

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 43 · function

```
float3 Reciprocal(float3 x)
```

AST · строки 43–43

```
43 Возвращает 1.0f/x
```

<a id="sym-361777"></a>

## Reciprocal

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 44 · function

```
float2 Reciprocal(float2 x)
```

AST · строки 44–44

```
44 Возвращает 1.0f/x
```

<a id="sym-361778"></a>

## Reciprocal

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 45 · function

```
float Reciprocal(float x)
```

AST · строки 45–45

```
45 Возвращает 1.0f/x
```

<a id="sym-361779"></a>

## NiagaraAll

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 49 · function

```
bool NiagaraAll(bool b)
```

AST · строки 49–49

```
49 Возвращает b
```

<a id="sym-361780"></a>

## NiagaraAny

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 50 · function

```
bool NiagaraAny(bool b)
```

AST · строки 50–50

```
50 Возвращает b
```

<a id="sym-361781"></a>

## NiagaraAll

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 52 · function

```
bool NiagaraAll(bool2 b)
```

Возвращает результат all с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает all(b)
```

<a id="sym-361782"></a>

## NiagaraAll

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 53 · function

```
bool NiagaraAll(bool3 b)
```

Возвращает результат all с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает all(b)
```

<a id="sym-361783"></a>

## NiagaraAll

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 54 · function

```
bool NiagaraAll(bool4 b)
```

Возвращает результат all с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает all(b)
```

<a id="sym-361784"></a>

## NiagaraAny

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 55 · function

```
bool NiagaraAny(bool2 b)
```

Возвращает результат any с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает any(b)
```

<a id="sym-361785"></a>

## NiagaraAny

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 56 · function

```
bool NiagaraAny(bool3 b)
```

Возвращает результат any с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает any(b)
```

<a id="sym-361786"></a>

## NiagaraAny

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 57 · function

```
bool NiagaraAny(bool4 b)
```

Возвращает результат any с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает any(b)
```

<a id="sym-361787"></a>

## NiagaraAll

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 60 · function

```
bool NiagaraAll(bool2 b)
```

AST · строки 60–60

```
60 Возвращает b.x && b.y
```

<a id="sym-361788"></a>

## NiagaraAll

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 61 · function

```
bool NiagaraAll(bool3 b)
```

AST · строки 61–61

```
61 Возвращает b.x && b.y && b.z
```

<a id="sym-361789"></a>

## NiagaraAll

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 62 · function

```
bool NiagaraAll(bool4 b)
```

AST · строки 62–62

```
62 Возвращает b.x && b.y && b.z && b.w
```

<a id="sym-361790"></a>

## NiagaraAny

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 63 · function

```
bool NiagaraAny(bool2 b)
```

AST · строки 63–63

```
63 Возвращает b.x || b.y
```

<a id="sym-361791"></a>

## NiagaraAny

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 64 · function

```
bool NiagaraAny(bool3 b)
```

AST · строки 64–64

```
64 Возвращает b.x || b.y || b.z
```

<a id="sym-361792"></a>

## NiagaraAny

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 65 · function

```
bool NiagaraAny(bool4 b)
```

AST · строки 65–65

```
65 Возвращает b.x || b.y || b.z || b.w
```

<a id="sym-361793"></a>

## Modulo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 114 · function

```
float4 Modulo(float4 x,float4 y)
```

Возвращает результат fmod с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает fmod(x,y)
```

<a id="sym-361794"></a>

## Modulo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 115 · function

```
float3 Modulo(float3 x,float3 y)
```

Возвращает результат fmod с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает fmod(x,y)
```

<a id="sym-361795"></a>

## Modulo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 116 · function

```
float2 Modulo(float2 x,float2 y)
```

Возвращает результат fmod с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает fmod(x,y)
```

<a id="sym-361796"></a>

## Modulo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 117 · function

```
float Modulo(float x,float y)
```

Возвращает результат fmod с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает fmod(x,y)
```

<a id="sym-361797"></a>

## WorldPositionFromSceneDepth

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 120 · function

```
FLWCVector3 WorldPositionFromSceneDepth(float2 ScreenPosition,float SceneDepth)
```

AST · строки 120–126

```
122 Объявляет — FLWCVector4 HomogeneousWorldPosition = LWCMultiply(float4(ScreenPosition * SceneDepth, SceneDepth, 1), DFFastToTileOffset(PrimaryView.ScreenToWorld));
123 Объявляет — FLWCVector3 WorldPosition = MakeLWCVector3(LWCGetTile(HomogeneousWorldPosition).xyz, HomogeneousWorldPosition.Offset.xyz);
124 Объявляет — FLWCScalar Scale = MakeLWCScalar(LWCGetTile(HomogeneousWorldPosition).w, HomogeneousWorldPosition.Offset.w);
125 Возвращает LWCDivide(WorldPosition, LWCToFloat(Scale))
```

<a id="sym-361798"></a>

## NiagaraInternalNoise

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 132 · function

```
float NiagaraInternalNoise(uint u,uint v,uint s)
```

AST · строки 132–137

```
134 Объявляет — uint Seed = (u * 1664525u + v) + s + GRandomSeedOffset;
135 Обновляет GRandomSeedOffset операцией += с Seed
136 Возвращает float(Rand3DPCG32(int3(u,v,Seed)).x) / 4294967296.0f
```

<a id="sym-361799"></a>

## SetupExecIndexForGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 156 · function

```
void SetupExecIndexForGPU()
```

AST · строки 156–160

```
158 Записывает в GGPUExecIndex значение GLinearThreadId
159 Записывает в Engine_ExecutionCount значение GSpawnStartInstance
```

<a id="sym-361800"></a>

## SetupExecIndexAndSpawnInfoForGPU

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 162 · function

```
void SetupExecIndexAndSpawnInfoForGPU()
```

AST с фрагментами · строки 162–192

```
164 Записывает в GGPUExecIndex значение GLinearThreadId - GSpawnStartInstance
166 Объявляет — int SpawnInfoIndex = 0;
167 Объявляет — UNROLL for (int i = 0;
168 Операция — i < NIAGARA_MAX_GPU_SPAWN_INFOS_V4
168 Фрагмент с неоднозначным синтаксисом — ++i)
172 Объявляет — int4 CompareResults = GGPUExecIndex >= EmitterSpawnInfoOffsets[i];
173 Записывает в CompareResults значение CompareResults & int4(1, 1, 1, 1)
174 Обновляет SpawnInfoIndex операцией += с CompareResults.x + CompareResults.y + CompareResults.z + CompareResults.w
177 Записывает в Emitter_SpawnInterval значение EmitterSpawnInfoParams[SpawnInfoIndex].x
178 Записывает в Emitter_InterpSpawnStartDt значение EmitterSpawnInfoParams[SpawnInfoIndex].y
179 Записывает в Emitter_SpawnGroup значение asint(EmitterSpawnInfoParams[SpawnInfoIndex].z)
181 Объявляет — int GroupSpawnStartIndex = asint(EmitterSpawnInfoParams[SpawnInfoIndex].w);
182 Записывает в GGPUExecIndex значение GGPUExecIndex - GroupSpawnStartIndex
183 Если ( SpawnInfoIndex == (NIAGARA_MAX_GPU_SPAWN_INFOS - 1) )
185   Записывает в Engine_ExecutionCount значение int(NumSpawnedInstances) - GroupSpawnStartIndex
187 Иначе
189   Объявляет — int NextGroupSpawnStartIndex = asint(EmitterSpawnInfoParams[SpawnInfoIndex + 1].w);
190   Записывает в Engine_ExecutionCount значение NextGroupSpawnStartIndex - GroupSpawnStartIndex
```

<a id="sym-361801"></a>

## ExecIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 196 · function

```
int ExecIndex()
```

AST · строки 196–199

```
198 Возвращает GGPUExecIndex
```

<a id="sym-361802"></a>

## NiagaraGPU_QuatMul

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 201 · function

```
float4 NiagaraGPU_QuatMul(float4 Q1,float4 Q2)
```

AST · строки 201–209

```
203 Объявляет — float4 QOut;
204 Записывает в QOut.x значение Q1.w*Q2.x + Q1.x*Q2.w + Q1.y*Q2.z - Q1.z*Q2.y
205 Записывает в QOut.y значение Q1.w*Q2.y - Q1.x*Q2.z + Q1.y*Q2.w + Q1.z*Q2.x
206 Записывает в QOut.z значение Q1.w*Q2.z + Q1.x*Q2.y - Q1.y*Q2.x + Q1.z*Q2.w
207 Записывает в QOut.w значение Q1.w*Q2.w - Q1.x*Q2.x - Q1.y*Q2.y - Q1.z*Q2.z
208 Возвращает QOut
```

<a id="sym-361803"></a>

## rand4

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 233 · function

```
float4 rand4(int Seed1,int Seed2,int Seed3,int Seed4)
```

AST · строки 233–253

```
235 Объявляет — int4 v = int4(Seed4, Seed1, Seed2, Seed3) * 1664525 + 1013904223;
237 Обновляет v.x операцией += с v.y*v.w
238 Обновляет v.y операцией += с v.z*v.x
239 Обновляет v.z операцией += с v.x*v.y
240 Обновляет v.w операцией += с v.y*v.z
241 Обновляет v.x операцией += с v.y*v.w
242 Обновляет v.y операцией += с v.z*v.x
243 Обновляет v.z операцией += с v.x*v.y
244 Обновляет v.w операцией += с v.y*v.z
251 Возвращает float4((v >> 8) & 0x00ffffff) / 16777216.0
```

<a id="sym-361804"></a>

## rand3

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 261 · function

```
float3 rand3(int Seed1,int Seed2,int Seed3,int Seed4)
```

AST · строки 261–273

```
263 Объявляет — int3 v = int3(Seed1, Seed2, Seed4 | (Seed3 << 16)) * 1664525 + 1013904223;
265 Обновляет v.x операцией += с v.y*v.z
266 Обновляет v.y операцией += с v.z*v.x
267 Обновляет v.z операцией += с v.x*v.y
268 Обновляет v.x операцией += с v.y*v.z
269 Обновляет v.y операцией += с v.z*v.x
270 Обновляет v.z операцией += с v.x*v.y
272 Возвращает float3((v >> 8) & 0x00ffffff) / 16777216.0
```

<a id="sym-361805"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 279 · function

```
float rand(float x,int Seed1,int Seed2,int Seed3)
```

AST · строки 279–283

```
281 Обновляет RandomCounterDeterministic операцией += с 1
282 Возвращает rand3(Seed1, Seed2, Seed3, RandomCounterDeterministic).x * x
```

<a id="sym-361806"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 286 · function

```
float2 rand(float2 x,int Seed1,int Seed2,int Seed3)
```

AST · строки 286–290

```
288 Обновляет RandomCounterDeterministic операцией += с 1
289 Возвращает rand3(Seed1, Seed2, Seed3, RandomCounterDeterministic).xy * x
```

<a id="sym-361807"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 293 · function

```
float3 rand(float3 x,int Seed1,int Seed2,int Seed3)
```

AST · строки 293–297

```
295 Обновляет RandomCounterDeterministic операцией += с 1
296 Возвращает rand3(Seed1, Seed2, Seed3, RandomCounterDeterministic).xyz * x
```

<a id="sym-361808"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 300 · function

```
float4 rand(float4 x,int Seed1,int Seed2,int Seed3)
```

AST · строки 300–304

```
302 Обновляет RandomCounterDeterministic операцией += с 1
303 Возвращает rand4(Seed1, Seed2, Seed3, RandomCounterDeterministic).xyzw * x
```

<a id="sym-361809"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 307 · function

```
int rand(int x,int Seed1,int Seed2,int Seed3)
```

AST · строки 307–313

```
311 Обновляет RandomCounterDeterministic операцией += с 1
312 Возвращает int(rand3(Seed1, Seed2, Seed3, RandomCounterDeterministic).x * (x+1))
```

<a id="sym-361810"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 330 · function

```
float rand(float x)
```

AST · строки 330–334

```
332 Обновляет RandomCounterNonDeterministic операцией -= с 1
333 Возвращает rand4(GLinearThreadId, EmitterTickCounter, GLinearThreadId, RandomCounterNonDeterministic).x * x
```

<a id="sym-361811"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 336 · function

```
float2 rand(float2 x)
```

AST · строки 336–340

```
338 Обновляет RandomCounterNonDeterministic операцией -= с 1
339 Возвращает rand4(GLinearThreadId, EmitterTickCounter, GLinearThreadId, RandomCounterNonDeterministic).xy * x
```

<a id="sym-361812"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 342 · function

```
float3 rand(float3 x)
```

AST · строки 342–346

```
344 Обновляет RandomCounterNonDeterministic операцией -= с 1
345 Возвращает rand4(GLinearThreadId, EmitterTickCounter, GLinearThreadId, RandomCounterNonDeterministic).xyz * x
```

<a id="sym-361813"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 348 · function

```
float4 rand(float4 x)
```

AST · строки 348–352

```
350 Обновляет RandomCounterNonDeterministic операцией -= с 1
351 Возвращает rand4(GLinearThreadId, EmitterTickCounter, GLinearThreadId, RandomCounterNonDeterministic).xyzw * x
```

<a id="sym-361814"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 355 · function

```
int rand(int x)
```

AST · строки 355–359

```
357 Обновляет RandomCounterNonDeterministic операцией -= с 1
358 Возвращает int(rand4(GLinearThreadId, EmitterTickCounter, GLinearThreadId, RandomCounterNonDeterministic).x * (x+1))
```

<a id="sym-361815"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 363 · prototype

```
float rand(float x)
```

[Разбор связанной реализации](symbols-0362.md#sym-361810)

<a id="sym-361816"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 365 · function

```
float2 rand(float2 x)
```

AST · строки 365–368

```
367 Возвращает float2(rand(x.x), rand(x.y))
```

<a id="sym-361817"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 370 · function

```
float3 rand(float3 x)
```

AST · строки 370–373

```
372 Возвращает float3(rand(x.x), rand(x.y), rand(x.z))
```

<a id="sym-361818"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 375 · function

```
float4 rand(float4 x)
```

AST · строки 375–378

```
377 Возвращает float4(rand(x.x), rand(x.y), rand(x.z), rand(x.w))
```

<a id="sym-361819"></a>

## rand

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 380 · prototype

```
int rand(int x)
```

[Разбор связанной реализации](symbols-0362.md#sym-361814)

<a id="sym-361820"></a>

## hash_single

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 385 · function

```
int hash_single(int a)
```

AST · строки 385–393

```
387 Объявляет — int x = (a ^ 61) ^ (a >> 16);
388 Обновляет x операцией += с x << 3
389 Обновляет x операцией ^= с x >> 4
390 Обновляет x операцией *= с 0x27d4eb2d
391 Обновляет x операцией ^= с x >> 15
392 Возвращает x
```

<a id="sym-361821"></a>

## hash

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 395 · function

```
int hash(int a,int b)
```

AST · строки 395–398

```
397 Возвращает hash_single(a) ^ hash_single(b * 31)
```

<a id="sym-361822"></a>

## hash_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 400 · function

```
float hash_float(int a,int b)
```

AST · строки 400–403

```
402 Возвращает (hash(a, b) & 0x00ffffff) / 16777216.0
```

<a id="sym-361823"></a>

## hash_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 406 · function

```
float hash_float(float a,int b)
```

AST · строки 406–409

```
408 Возвращает (hash(a * 16777216.0, b) & 0x00ffffff) / 16777216.0
```

<a id="sym-361824"></a>

## rand_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 412 · function

```
float rand_float(float x)
```

Возвращает результат rand с аргументами x.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает rand(x.x)
```

<a id="sym-361825"></a>

## rand_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 417 · function

```
float2 rand_float(float2 x)
```

AST · строки 417–420

```
419 Возвращает float2(rand_float(x.x), rand_float(x.y))
```

<a id="sym-361826"></a>

## rand_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 422 · function

```
float3 rand_float(float3 x)
```

AST · строки 422–425

```
424 Возвращает float3(rand_float(x.x), rand_float(x.y), rand_float(x.z))
```

<a id="sym-361827"></a>

## rand_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 427 · function

```
float4 rand_float(float4 x)
```

AST · строки 427–430

```
429 Возвращает float4(rand_float(x.x), rand_float(x.y), rand_float(x.z), rand_float(x.w))
```

<a id="sym-361828"></a>

## rand_int

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 432 · function

```
int rand_int(int x)
```

AST · строки 432–438

```
437 Возвращает (int) rand_float(x.x)
```

<a id="sym-361829"></a>

## rand_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 441 · function

```
float rand_float(float x,int Seed1,int Seed2,int Seed3)
```

Возвращает результат rand с аргументами x.x, Seed1, Seed2, Seed3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает rand(x.x, Seed1, Seed2, Seed3)
```

<a id="sym-361830"></a>

## rand_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 446 · function

```
float2 rand_float(float2 x,int Seed1,int Seed2,int Seed3)
```

Возвращает результат rand с аргументами x, Seed1, Seed2, Seed3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает rand(x, Seed1, Seed2, Seed3)
```

<a id="sym-361831"></a>

## rand_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 451 · function

```
float3 rand_float(float3 x,int Seed1,int Seed2,int Seed3)
```

Возвращает результат rand с аргументами x, Seed1, Seed2, Seed3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает rand(x, Seed1, Seed2, Seed3)
```

<a id="sym-361832"></a>

## rand_float

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 456 · function

```
float4 rand_float(float4 x,int Seed1,int Seed2,int Seed3)
```

Возвращает результат rand с аргументами x, Seed1, Seed2, Seed3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает rand(x, Seed1, Seed2, Seed3)
```

<a id="sym-361833"></a>

## rand_int

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 461 · function

```
int rand_int(int x,int Seed1,int Seed2,int Seed3)
```

Возвращает результат rand с аргументами x.x-1, Seed1, Seed2, Seed3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–466

```
465 Возвращает rand(x.x-1, Seed1, Seed2, Seed3)
```

<a id="sym-361834"></a>

## NiagaraQuatSLerp

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 469 · function

```
float4 NiagaraQuatSLerp(float4 Quat1,float4 Quat2,float Slerp)
```

AST · строки 469–491

```
471 Объявляет — const float RawCosom = dot(Quat1, Quat2);
472 Объявляет — const float Cosom = abs(RawCosom);
474 Объявляет — float Scale0, Scale1;
475 Если (Cosom < 0.9999f)
477   Объявляет — const float Omega = acos(Cosom);
478   Объявляет — const float InvSin = 1.f / sin(Omega);
479   Записывает в Scale0 значение sin((1.f - Slerp) * Omega) * InvSin
480   Записывает в Scale1 значение sin(Slerp * Omega) * InvSin
482 Иначе
484   Записывает в Scale0 значение 1.0f - Slerp
485   Записывает в Scale1 значение Slerp
488 Записывает в Scale1 значение RawCosom >= 0.0f ? Scale1 : -Scale1
490 Возвращает (Scale0 * Quat1) + (Scale1 * Quat2)
```

<a id="sym-361835"></a>

## noise

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 498 · prototype

```
float noise(float x)
```

Реализация для этой записи пока не установлена.

<a id="sym-361836"></a>

## noise

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 499 · prototype

```
float noise(float2 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-361837"></a>

## noise

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 500 · prototype

```
float noise(float3 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-361838"></a>

## Modulo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 504 · prototype

```
float4 Modulo(float4 x,float4 y)
```

[Разбор связанной реализации](symbols-0362.md#sym-361793)

Комментарий исходника

```
Total hack to get around the cross compiler converting fmod() to "X - (Y * trunc(X/Y))";
On gpu just define these as fmod(x,y)
```

<a id="sym-361839"></a>

## Modulo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 505 · prototype

```
float3 Modulo(float3 x,float3 y)
```

[Разбор связанной реализации](symbols-0362.md#sym-361794)

<a id="sym-361840"></a>

## Modulo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 506 · prototype

```
float2 Modulo(float2 x,float2 y)
```

[Разбор связанной реализации](symbols-0362.md#sym-361795)

<a id="sym-361841"></a>

## Modulo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 507 · prototype

```
float Modulo(float x,float y)
```

[Разбор связанной реализации](symbols-0362.md#sym-361796)

<a id="sym-361842"></a>

## ExecIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 510 · prototype

```
int ExecIndex()
```

[Разбор связанной реализации](symbols-0362.md#sym-361801)

Комментарий исходника

```
Returns the index for this particle in the current execution context. On gpu this'll likely be derived from DispatchThreadId
```

<a id="sym-361843"></a>

## AcquireIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 514 · prototype

```
int AcquireIndex(int DataSetID,bool DoAcquire)
```

Комментарий исходника

```
Some functions that we use to map to special VM operations for reading in data.
TODO: replace with proper buffer reading capability and use standard hlsl.
```

<a id="sym-361844"></a>

## AcquireID

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 516 · prototype

```
void AcquireID(int DataSetID,out int IDIndex,out int IDAcquireTag)
```

[Разбор связанной реализации](symbols-0362.md#sym-361865)

<a id="sym-361845"></a>

## UpdateID

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 517 · prototype

```
void UpdateID(int DataSetID,int IDIndex,int InstanceIndex)
```

[Разбор связанной реализации](symbols-0362.md#sym-361866)

<a id="sym-361846"></a>

## InputDataFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 519 · prototype

```
float InputDataFloat(int DataSetIndex,int RegisterIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-361847"></a>

## InputDataInt

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 520 · prototype

```
int InputDataInt(int DataSetIndex,int RegisterIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-361848"></a>

## InputDataBool

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 521 · prototype

```
bool InputDataBool(int DataSetIndex,int RegisterIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-361849"></a>

## InputDataHalf

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 522 · prototype

```
float InputDataHalf(int DataSetIndex,int RegisterIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-361850"></a>

## InputDataNoadvanceFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 524 · prototype

```
float InputDataNoadvanceFloat(int DataSetIndex,int RegisterIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-361851"></a>

## InputDataNoadvanceInt

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 525 · prototype

```
int InputDataNoadvanceInt(int DataSetIndex,int RegisterIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-361852"></a>

## InputDataNoadvanceBool

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 526 · prototype

```
bool InputDataNoadvanceBool(int DataSetIndex,int RegisterIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-361853"></a>

## OutputDataFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 528 · prototype

```
void OutputDataFloat(int DataSetIndex,int RegisterIndex,int InstanceIndex,float Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361872)

<a id="sym-361854"></a>

## OutputDataInt

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 529 · prototype

```
void OutputDataInt(int DataSetIndex,int RegisterIndex,int InstanceIndex,int Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361873)

<a id="sym-361855"></a>

## OutputDataBool

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 530 · prototype

```
void OutputDataBool(int DataSetIndex,int RegisterIndex,int InstanceIndex,bool Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361874)

<a id="sym-361856"></a>

## OutputDataHalf

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 531 · prototype

```
void OutputDataHalf(int DataSetIndex,int RegisterIndex,int InstanceIndex,float Value)
```

[Разбор связанной реализации](symbols-0362.md#sym-361875)

<a id="sym-361857"></a>

## SimulationStage_GetInstanceCount

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 574 · function

```
int SimulationStage_GetInstanceCount()
```

AST · строки 574–574

```
574 Возвращает DispatchThreadIdBounds.x * DispatchThreadIdBounds.y * DispatchThreadIdBounds.z
```

<a id="sym-361858"></a>

## SimulationStage_GetInstanceCount

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 576 · function

```
int SimulationStage_GetInstanceCount()
```

AST · строки 576–576

```
576 Возвращает SimulationStageIterationInfo.x == uint(-1) ? int(SimulationStageIterationInfo.y) : int(RWInstanceCounts[SimulationStageIterationInfo.x])
```

<a id="sym-361859"></a>

## SimulationStage_GetNumIterations

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 578 · function

```
int SimulationStage_GetNumIterations()
```

AST · строки 578–578

```
578 Возвращает int((SimulationStageIterationInfo.z >> 16) & 0xffff)
```

<a id="sym-361860"></a>

## SimulationStage_GetIterationIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 579 · function

```
int SimulationStage_GetIterationIndex()
```

AST · строки 579–579

```
579 Возвращает int((SimulationStageIterationInfo.z >> 0 ) & 0xffff)
```

<a id="sym-361861"></a>

## SimulationStage_GetNumLoops

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 580 · function

```
int SimulationStage_GetNumLoops()
```

AST · строки 580–580

```
580 Возвращает int((SimulationStageIterationInfo.w >> 16) & 0xffff)
```

<a id="sym-361862"></a>

## SimulationStage_GetLoopIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 581 · function

```
int SimulationStage_GetLoopIndex()
```

AST · строки 581–581

```
581 Возвращает int((SimulationStageIterationInfo.w >> 0 ) & 0xffff)
```

<a id="sym-361863"></a>

## SimulationStage_GetNormalizedIterationIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 583 · function

```
float SimulationStage_GetNormalizedIterationIndex()
```

AST · строки 583–583

```
583 Возвращает float(SimulationStage_GetIterationIndex()) / float(max(SimulationStage_GetNumIterations(), 1) - 1)
```

<a id="sym-361864"></a>

## SimulationStage_GetNormalizedLoopIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 584 · function

```
float SimulationStage_GetNormalizedLoopIndex()
```

AST · строки 584–584

```
584 Возвращает float(SimulationStage_GetLoopIndex()) / float(max(SimulationStage_GetNumLoops(), 1) - 1)
```

<a id="sym-361865"></a>

## AcquireID

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 589 · function

```
void AcquireID(int DataSetID,out int IDIndex,out int IDAcquireTag)
```

AST · строки 589–601

```
592 Объявляет — int MustBe0[1];
593 Записывает в MustBe0[DataSetID] значение 0
598 Объявляет — int SpawnIndex = GLinearThreadId - GSpawnStartInstance;
599 Записывает в IDIndex значение FreeIDList[SpawnIndex]
600 Записывает в IDAcquireTag значение EmitterTickCounter
```

<a id="sym-361866"></a>

## UpdateID

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 603 · function

```
void UpdateID(int DataSetID,int IDIndex,int InstanceIndex)
```

AST · строки 603–611

```
606 Объявляет — int MustBe0[1];
607 Записывает в MustBe0[DataSetID] значение 0
610 Записывает в RWIDToIndexTable[IDIndex] значение InstanceIndex
```

<a id="sym-361867"></a>

## AcquireIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 632 · function

```
int AcquireIndex(uniform int DataSetID,bool bDoAcquire)
```

AST · строки 632–745

```
635 Объявляет — int MustBe0[1];
636 Записывает в MustBe0[DataSetID] значение 0
639 Объявляет — int PrevIdx = GSpawnStartInstance + NumSpawnedInstances;
641 Ветка препроцессора — #if USE_WAVE_INTRINSICS
643   Объявляет — uint NumCounters = WaveActiveCountBits(bDoAcquire);
644   Объявляет — uint PrefixCounts = WavePrefixCountBits(bDoAcquire);
645   Если (NumCounters > 0)
647     Если (WaveIsFirstLane())
649       Объявляет — uint RetPrevIdx;
650       Вызывает InterlockedAdd(RWInstanceCounts[WriteInstanceCountOffset], NumCounters, RetPrevIdx)
651       Записывает в PrevIdx значение (int)RetPrevIdx
654     Если (bDoAcquire)
656       Записывает в PrevIdx значение WaveReadLaneFirst(PrevIdx)
657       Обновляет PrevIdx операцией += с PrefixCounts
661   Ветка препроцессора — #elif USE_GROUP_SHARED
663     Записывает в GroupSharedIndex[GGroupThreadId.x] значение bDoAcquire ? 1 : 0
664     Вызывает GroupMemoryBarrierWithGroupSync()
667     Если ((GGroupThreadId.x & 0x3) == 0)
669       Объявляет — const uint Index = GGroupThreadId.x;
671       Объявляет — const uint ActiveCount1 = GroupSharedIndex[Index];
672       Объявляет — const uint ActiveCount2 = ActiveCount1 + GroupSharedIndex[Index + 1];
673       Объявляет — const uint ActiveCount3 = ActiveCount2 + GroupSharedIndex[Index + 2];
674       Объявляет — const uint ActiveCount4 = ActiveCount3 + GroupSharedIndex[Index + 3];
676       Записывает в GroupSharedIndex[Index] значение 0
677       Записывает в GroupSharedIndex[Index + 1] значение ActiveCount1
678       Записывает в GroupSharedIndex[Index + 2] значение ActiveCount2
679       Записывает в GroupSharedIndex[Index + 3] значение ActiveCount3
680       Записывает в GroupSharedIndex4[Index / 4] значение ActiveCount4
682     Вызывает GroupMemoryBarrierWithGroupSync()
685     Если ((GGroupThreadId.x & 0xF) == 0)
687       Объявляет — const uint Index = GGroupThreadId.x / 4;
689       Объявляет — const uint ActiveCount1 = GroupSharedIndex4[Index];
690       Объявляет — const uint ActiveCount2 = ActiveCount1 + GroupSharedIndex4[Index + 1];
691       Объявляет — const uint ActiveCount3 = ActiveCount2 + GroupSharedIndex4[Index + 2];
692       Объявляет — const uint ActiveCount4 = ActiveCount3 + GroupSharedIndex4[Index + 3];
694       Записывает в GroupSharedIndex4[Index] значение 0
695       Записывает в GroupSharedIndex4[Index + 1] значение ActiveCount1
696       Записывает в GroupSharedIndex4[Index + 2] значение ActiveCount2
697       Записывает в GroupSharedIndex4[Index + 3] значение ActiveCount3
698       Записывает в GroupSharedIndex16[Index / 4] значение ActiveCount4
700     Вызывает GroupMemoryBarrierWithGroupSync()
703     Если ((GGroupThreadId.x & 0x3F) == 0)
705       Объявляет — const uint Index = GGroupThreadId.x / 16;
706       Объявляет — uint RetPrevIdx = 0;
708       Объявляет — const uint ActiveCount1 = GroupSharedIndex16[Index];
709       Объявляет — const uint ActiveCount2 = ActiveCount1 + GroupSharedIndex16[Index + 1];
710       Ветка препроцессора — #if THREADGROUP_SIZE == 64
711         Объявляет — const uint ActiveCount3 = ActiveCount2 + GroupSharedIndex16[Index + 2];
712         Объявляет — const uint ActiveCount4 = ActiveCount3 + GroupSharedIndex16[Index + 3];
715       Записывает в GroupSharedIndex16[Index] значение 0
716       Записывает в GroupSharedIndex16[Index + 1] значение ActiveCount1
717       Ветка препроцессора — #if THREADGROUP_SIZE == 64
718         Записывает в GroupSharedIndex16[Index + 2] значение ActiveCount2
719         Записывает в GroupSharedIndex16[Index + 3] значение ActiveCount3
721         Вызывает InterlockedAdd(RWInstanceCounts[WriteInstanceCountOffset], ActiveCount4, RetPrevIdx)
722         Ветка препроцессора — #elif THREADGROUP_SIZE == 32
723           Вызывает InterlockedAdd(RWInstanceCounts[WriteInstanceCountOffset], ActiveCount2, RetPrevIdx)
725       Записывает в GroupSharedIndex64 значение RetPrevIdx
727     Вызывает GroupMemoryBarrierWithGroupSync()
729     Записывает в PrevIdx значение GroupSharedIndex64 + GroupSharedIndex16[GGroupThreadId.x / 16] + GroupSharedIndex4[GGroupThreadId.x / 4] + GroupSharedIndex[GGroupThreadId.x]
731     Ветка препроцессора — #else // !USE_WAVE_INTRINSICS && !USE_GROUP_SHARED
733       Если (bDoAcquire == true)
736         Объявляет — uint RetPrevIdx;
738         Вызывает InterlockedAdd(RWInstanceCounts[WriteInstanceCountOffset], (uint)1U, RetPrevIdx)
739         Записывает в PrevIdx значение (int)RetPrevIdx
744 Возвращает PrevIdx
```

<a id="sym-361868"></a>

## InputDataFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 751 · function

```
float InputDataFloat(int DataSetIndex,int RegisterIdx,int InstanceIdx)
```

AST · строки 751–758

```
753 Ветка препроцессора — #if NIAGARA_PARTICLE_PARTIAL_ENABLED
754   Возвращает RWOutputFloat[RegisterIdx*ComponentBufferSizeWrite + InstanceIdx]
755   Ветка препроцессора — #else
756     Возвращает InputFloat[RegisterIdx*ComponentBufferSizeRead + InstanceIdx]
```

<a id="sym-361869"></a>

## InputDataInt

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 760 · function

```
int InputDataInt(int DataSetIndex,int RegisterIdx,int InstanceIdx)
```

AST · строки 760–767

```
762 Ветка препроцессора — #if NIAGARA_PARTICLE_PARTIAL_ENABLED
763   Возвращает RWOutputInt[RegisterIdx*ComponentBufferSizeWrite + InstanceIdx]
764   Ветка препроцессора — #else
765     Возвращает InputInt[RegisterIdx*ComponentBufferSizeRead + InstanceIdx]
```

<a id="sym-361870"></a>

## InputDataBool

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 769 · function

```
bool InputDataBool(int DataSetIndex,int RegisterIdx,int InstanceIdx)
```

AST · строки 769–776

```
771 Ветка препроцессора — #if NIAGARA_PARTICLE_PARTIAL_ENABLED
772   Возвращает RWOutputInt[RegisterIdx*ComponentBufferSizeWrite + InstanceIdx] == -1
773   Ветка препроцессора — #else
774     Возвращает InputInt[RegisterIdx*ComponentBufferSizeRead + InstanceIdx] == -1
```

<a id="sym-361871"></a>

## InputDataHalf

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 778 · function

```
float InputDataHalf(int DataSetIndex,int RegisterIdx,int InstanceIdx)
```

AST · строки 778–785

```
780 Ветка препроцессора — #if NIAGARA_PARTICLE_PARTIAL_ENABLED
781   Возвращает RWOutputHalf[RegisterIdx*ComponentBufferSizeWrite + InstanceIdx]
782   Ветка препроцессора — #else
783     Возвращает InputHalf[RegisterIdx*ComponentBufferSizeRead + InstanceIdx]
```

<a id="sym-361872"></a>

## OutputDataFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 791 · function

```
void OutputDataFloat(int DataSetIndex,int RegisterIndex,int InstanceIndex,float Value)
```

AST · строки 791–794

```
793 Записывает в RWOutputFloat[RegisterIndex*ComponentBufferSizeWrite + InstanceIndex] значение Value
```

<a id="sym-361873"></a>

## OutputDataInt

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 796 · function

```
void OutputDataInt(int DataSetIndex,int RegisterIndex,int InstanceIndex,int Value)
```

AST · строки 796–799

```
798 Записывает в RWOutputInt[RegisterIndex*ComponentBufferSizeWrite + InstanceIndex] значение Value
```

<a id="sym-361874"></a>

## OutputDataBool

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 801 · function

```
void OutputDataBool(int DataSetIndex,int RegisterIndex,int InstanceIndex,bool Value)
```

AST · строки 801–804

```
803 Записывает в RWOutputInt[RegisterIndex*ComponentBufferSizeWrite + InstanceIndex] значение Value ? -1 : 0
```

<a id="sym-361875"></a>

## OutputDataHalf

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 806 · function

```
void OutputDataHalf(int DataSetIndex,int RegisterIndex,int InstanceIndex,float Value)
```

AST · строки 806–809

```
808 Записывает в RWOutputHalf[RegisterIndex*ComponentBufferSizeWrite + InstanceIndex] значение Value
```

<a id="sym-361876"></a>

## EnterStatScope

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 811 · function

```
void EnterStatScope(int ID)
```

AST · строки 811–811

```
811 Пустое тело функции.
```

<a id="sym-361877"></a>

## ExitStatScope

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 812 · function

```
void ExitStatScope()
```

AST · строки 812–812

```
812 Пустое тело функции.
```

<a id="sym-361878"></a>

## OutputIndex

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 818 · function

```
int OutputIndex(const int DataSetID,const bool bStageKillsParticles,const bool bIsValid)
```

AST · строки 818–833

```
820 Ветка препроцессора — #if GPU_SIMULATION
826   Если (!bStageKillsParticles)
828     Возвращает GLinearThreadId
832 Возвращает AcquireIndex(DataSetID, bIsValid)
```

<a id="sym-361879"></a>

## MakeRandInfo

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 845 · function

```
NiagaraRandInfo MakeRandInfo()
```

AST · строки 845–854

```
847 Обновляет GRandomSeedOffset операцией += с 1664525u
849 Объявляет — NiagaraRandInfo RandInfo;
850 Записывает в RandInfo.Seed1 значение GLinearThreadId
851 Записывает в RandInfo.Seed2 значение GRandomSeedOffset
852 Записывает в RandInfo.Seed3 значение GEmitterTickCounter
853 Возвращает RandInfo
```

<a id="sym-361880"></a>

## NiagaraRandomFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 856 · function

```
float NiagaraRandomFloat(NiagaraRandInfo RandInfo)
```

AST · строки 856–859

```
858 Возвращает uint(RandInfo.Seed3) == 0xffffffff ? NiagaraInternalNoise(uint(RandInfo.Seed1), uint(RandInfo.Seed2), uint(RandInfo.Seed3)) : rand(1.0f, uint(RandInfo.Seed1), uint(RandInfo.Seed2), uint(RandInfo.Seed3))
```

<a id="sym-361881"></a>

## NiagaraRandomInt

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 861 · function

```
int NiagaraRandomInt(NiagaraRandInfo RandInfo,int Range)
```

AST · строки 861–865

```
863 Объявляет — float T = NiagaraRandomFloat(RandInfo);
864 Возвращает int(floor(float(Range) * T))
```

<a id="sym-361882"></a>

## NiagaraRandomBaryCoord

Plugins/FX/Niagara/Shaders/Private/NiagaraEmitterInstanceShader.usf, строка 867 · function

```
float3 NiagaraRandomBaryCoord(NiagaraRandInfo RandInfo)
```

AST · строки 867–873

```
869 Объявляет — float2 r = float2(NiagaraRandomFloat(RandInfo), NiagaraRandomFloat(RandInfo));
870 Объявляет — float sqrt0 = sqrt(r.x);
871 Объявляет — float sqrt1 = sqrt(r.y);
872 Возвращает float3(1.0f - sqrt0, sqrt0 * (1.0 - r.y), r.y * sqrt0)
```

<a id="sym-361883"></a>

## GetFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraGPURayTracingTransforms.usf, строка 55 · function

```
float GetFloat(int RegisterIdx,uint InstanceID)
```

AST · строки 55–59

```
57 Обновляет RegisterIdx операцией &= с (~(1u << 31))
58 Возвращает ParticleDataFloatBuffer[(RegisterIdx * ParticleDataFloatStride + InstanceID)]
```

<a id="sym-361884"></a>

## GetInt

Plugins/FX/Niagara/Shaders/Private/NiagaraGPURayTracingTransforms.usf, строка 61 · function

```
float GetInt(int RegisterIdx,uint InstanceID)
```

AST · строки 61–64

```
63 Возвращает ParticleDataIntBuffer[(RegisterIdx * ParticleDataIntStride + InstanceID)]
```

<a id="sym-361885"></a>

## SafeGetVec3

Plugins/FX/Niagara/Shaders/Private/NiagaraGPURayTracingTransforms.usf, строка 66 · function

```
float3 SafeGetVec3(int RegisterIndex,uint InstanceID,float3 DefaultValue)
```

AST · строки 66–69

```
68 Возвращает RegisterIndex == -1 ? DefaultValue : float3(GetFloat(RegisterIndex, InstanceID), GetFloat(RegisterIndex+1, InstanceID), GetFloat(RegisterIndex+2, InstanceID))
```

<a id="sym-361886"></a>

## SafeGetVec4

Plugins/FX/Niagara/Shaders/Private/NiagaraGPURayTracingTransforms.usf, строка 71 · function

```
float4 SafeGetVec4(int RegisterIndex,uint InstanceID,float4 DefaultValue)
```

AST · строки 71–74

```
73 Возвращает RegisterIndex == -1 ? DefaultValue : float4(GetFloat(RegisterIndex, InstanceID), GetFloat(RegisterIndex+1, InstanceID), GetFloat(RegisterIndex+2, InstanceID), GetFloat(RegisterIndex+3, InstanceID))
```

<a id="sym-361887"></a>

## DECLARE_SCALAR_ARRAY

Plugins/FX/Niagara/Shaders/Private/NiagaraLWCHelper.usf, строка 13 · prototype

```
DECLARE_SCALAR_ARRAY(uint,PositionComponentOffsets,MaxPositions)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-361888"></a>

## NiagaraLocalToWorldPos

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 157 · function

```
FLWCVector3 NiagaraLocalToWorldPos(float3 LocalSpacePos,NiagaraMeshParticleSRTParams Params)
```

Возвращает результат LWCMultiply с аргументами LocalSpacePos, Params.PrimitiveLocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает LWCMultiply(LocalSpacePos, Params.PrimitiveLocalToWorld)
```

<a id="sym-361889"></a>

## NiagaraSimToWorldPos

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 163 · function

```
FLWCVector3 NiagaraSimToWorldPos(FLWCVector3 SimSpacePos,NiagaraMeshParticleSRTParams Params)
```

AST · строки 163–171

```
165 Если (Params.bLocalSpace)
167   Возвращает NiagaraLocalToWorldPos(LWCToFloat(SimSpacePos), Params)
170 Возвращает SimSpacePos
```

<a id="sym-361890"></a>

## NiagaraLocalToWorldVec

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 174 · function

```
float3 NiagaraLocalToWorldVec(float3 LocalSpaceVec,NiagaraMeshParticleSRTParams Params)
```

AST · строки 174–180

```
176 Возвращает Params.PrimitiveInvNonUniformScale.x * Params.PrimitiveLocalToWorld.M[0].xyz * LocalSpaceVec.xxx + Params.PrimitiveInvNonUniformScale.y * Params.PrimitiveLocalToWorld.M[1].xyz * LocalSpaceVec.yyy + Params.PrimitiveInvNonUniformScale.z * Params.PrimitiveLocalToWorld.M[2].xyz * LocalSpaceVec.zzz
```

<a id="sym-361891"></a>

## NiagaraWorldToLocalVec

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 183 · function

```
float3 NiagaraWorldToLocalVec(float3 WorldSpaceVec,NiagaraMeshParticleSRTParams Params)
```

AST · строки 183–193

```
185 Объявляет — float3x3 InvRot = { Params.PrimitiveInvNonUniformScale.x * Params.PrimitiveLocalToWorld.M[0].xyz, Params.PrimitiveInvNonUniformScale.y * Params.PrimitiveLocalToWorld.M[1].xyz, Params.PrimitiveInvNonUniformScale.z * Params.PrimitiveLocalToWorld.M[2].xyz };
191 Записывает в InvRot значение transpose(InvRot)
192 Возвращает mul(WorldSpaceVec, InvRot)
```

<a id="sym-361892"></a>

## NiagaraSimToWorldVec

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 196 · function

```
float3 NiagaraSimToWorldVec(float3 SimSpaceVec,NiagaraMeshParticleSRTParams Params)
```

AST · строки 196–204

```
198 Если (Params.bLocalSpace)
200   Возвращает NiagaraLocalToWorldVec(SimSpaceVec, Params)
203 Возвращает SimSpaceVec
```

<a id="sym-361893"></a>

## NiagaraWorldToSimVec

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 207 · function

```
float3 NiagaraWorldToSimVec(float3 InVector,NiagaraMeshParticleSRTParams Params)
```

AST · строки 207–215

```
209 Если (Params.bLocalSpace)
211   Возвращает NiagaraWorldToLocalVec(InVector, Params)
214 Возвращает InVector
```

<a id="sym-361894"></a>

## NiagaraGetVelocityDirMag

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 218 · function

```
float4 NiagaraGetVelocityDirMag(int VelocityDataOffset,float3 DefaultVelocity,uint ParticleIndex)
```

AST · строки 218–227

```
220 Объявляет — float4 DirMag;
221 Записывает в DirMag.xyz значение NiagaraSafeGetVec3(VelocityDataOffset, ParticleIndex, DefaultVelocity)
222 Записывает в DirMag.w значение length(DirMag.xyz)
224 Записывает в DirMag.xyz значение DirMag.w > 0.0f ? DirMag.xyz / DirMag.w : float3(0.0f, 0.0f, 0.0f)
226 Возвращает DirMag
```

<a id="sym-361895"></a>

## NiagaraGetMeshFacingMatrix

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 230 · function

```
float3x3 NiagaraGetMeshFacingMatrix(FLWCVector3 ParticleSimPosition,NiagaraMeshParticleSRTParams Params)
```

AST · строки 230–325

```
232 Объявляет — float3 WorldX = float3(1, 0, 0);
233 Объявляет — float3 WorldZ = float3(0, 0, 1);
234 Объявляет — float3 FacingDir = float3(0, 0, 0);
237 Выбор ветви — switch (Params.FacingMode)
239   Ветка MESH_FACING_VELOCITY
241     Если (Params.VelocityDirMag.w > 0.0f)
243       Записывает в FacingDir значение Params.VelocityDirMag.xyz
245     Иначе
247       Записывает в FacingDir значение NiagaraWorldToSimVec(WorldZ, Params)
249     Выходит из ближайшего цикла или switch — break;
252   Ветка MESH_FACING_CAMERA_POSITION
254     Объявляет — FLWCVector3 WorldPosition = NiagaraSimToWorldPos(ParticleSimPosition, Params);
255     Объявляет — float3 CameraDir = LWCNormalize(LWCSubtract(Params.CameraOrigin, WorldPosition));
256     Записывает в FacingDir значение NiagaraWorldToSimVec(CameraDir, Params)
257     Выходит из ближайшего цикла или switch — break;
260   Ветка default
262     Записывает в FacingDir значение NiagaraWorldToSimVec(-Params.CameraForwardDir, Params)
263     Выходит из ближайшего цикла или switch — break;
267 Объявляет — float3 XAxis = { 1, 0, 0 };
268 Объявляет — float3 YAxis = { 0, 1, 0 };
269 Объявляет — float3 ZAxis = { 0, 0, 1 };
270 Если (Params.bLockedAxisEnable)
273   Объявляет — const bool bWorldSpaceAxis = (Params.LockedAxisSpace == PARTICLE_SPACE_WORLD) || (Params.LockedAxisSpace == PARTICLE_SPACE_SIMULATION && !Params.bLocalSpace);
275   Объявляет — float3 LockedAxis = Params.LockedAxis;
276   Если (bWorldSpaceAxis && Params.bLocalSpace)
279     Записывает в LockedAxis значение NiagaraWorldToLocalVec(LockedAxis, Params)
281   Иначе
281     Если (!bWorldSpaceAxis && !Params.bLocalSpace)
284       Записывает в LockedAxis значение NiagaraLocalToWorldVec(LockedAxis, Params)
287   Если (abs(dot(FacingDir, LockedAxis)) > 0.99f)
290     Записывает в FacingDir значение abs(LockedAxis.z) > 0.99f ? float3(1, 0, 0) : float3(0, 0, 1)
293   Записывает в ZAxis значение LockedAxis
294   Записывает в YAxis значение normalize(cross(ZAxis, FacingDir))
295   Записывает в XAxis значение cross(YAxis, ZAxis)
297 Иначе
300   Объявляет — float3 RefVector;
301   Если (Params.FacingMode == MESH_FACING_CAMERA_PLANE)
305     Записывает в RefVector значение Params.CameraUpDir
307   Иначе
310     Объявляет — const float3 SimFacingDir = NiagaraSimToWorldVec(FacingDir, Params);
311     Объявляет — float DotWorldZ = dot(SimFacingDir, WorldZ);
312     Записывает в RefVector значение abs(DotWorldZ) > 0.99f ? (-sign(DotWorldZ) * WorldX) : WorldZ
316   Записывает в RefVector значение NiagaraWorldToSimVec(RefVector, Params)
319   Записывает в XAxis значение FacingDir
320   Записывает в YAxis значение normalize(cross(RefVector, FacingDir))
321   Записывает в ZAxis значение cross(XAxis, YAxis)
324 Возвращает float3x3(XAxis, YAxis, ZAxis)
```

<a id="sym-361896"></a>

## NiagaraCalculateCameraOffset

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 328 · function

```
float3 NiagaraCalculateCameraOffset(FLWCVector3 ParticleSimPosition,NiagaraMeshParticleSRTParams Params)
```

AST · строки 328–337

```
330 Объявляет — const FLWCVector3 WorldPosition = NiagaraSimToWorldPos(ParticleSimPosition, Params);
331 Объявляет — const float Offset = NiagaraSafeGetFloat(Params.CameraOffsetDataOffset, Params.ParticleIndex, Params.DefaultCameraOffset);
333 Объявляет — const FLWCVector3 CameraVec = LWCSubtract(Params.CameraOrigin, WorldPosition);
334 Объявляет — const float3 CameraDir = NiagaraWorldToSimVec(LWCNormalize(CameraVec), Params);
336 Возвращает CameraDir * Offset
```

<a id="sym-361897"></a>

## NiagaraCalculateMeshParticleSRT

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 340 · function

```
NiagaraMeshParticleSRT NiagaraCalculateMeshParticleSRT(NiagaraMeshParticleSRTParams Params)
```

AST · строки 340–391

```
342 Объявляет — float3 ParticleSimPosition = NiagaraSafeGetVec3(Params.PositionDataOffset, Params.ParticleIndex, Params.DefaultPosition);
343 Объявляет — float4 ParticleRotation = NiagaraSafeGetVec4(Params.RotationDataOffset, Params.ParticleIndex, Params.DefaultRotation);
344 Объявляет — float3 ParticleScale = NiagaraSafeGetVec3(Params.ScaleDataOffset, Params.ParticleIndex, Params.DefaultScale);
346 Объявляет — FLWCVector3 ParticlePosition;
347 Если (Params.bLocalSpace)
349   Записывает в ParticlePosition значение MakeLWCVector3((float3)0, ParticleSimPosition)
351 Иначе
353   Записывает в ParticlePosition значение MakeLWCVector3(Params.SystemLWCTile, ParticleSimPosition)
356 Объявляет — NiagaraMeshParticleSRT SRT;
360 Записывает в SRT.Scale значение ParticleScale * Params.MeshScale
364 Записывает в SRT.Rotation значение NiagaraQuatTo3x3(NiagaraQuatMul(normalize(ParticleRotation), Params.MeshRotation))
365 Если (Params.FacingMode != MESH_FACING_DEFAULT)
368   Объявляет — float3x3 FacingMat = NiagaraGetMeshFacingMatrix(ParticlePosition, Params);
369   Записывает в SRT.Rotation значение mul(SRT.Rotation, FacingMat)
374 Записывает в SRT.Translation значение ParticlePosition
377 Записывает в SRT.Translation значение LWCAdd(SRT.Translation, NiagaraCalculateCameraOffset(SRT.Translation, Params))
380 Если (Params.bMeshOffsetIsWorldSpace)
382   Записывает в SRT.Translation значение LWCAdd(SRT.Translation, NiagaraWorldToSimVec(Params.MeshOffset, Params))
384 Иначе
387   Записывает в SRT.Translation значение LWCAdd(SRT.Translation, mul(Params.MeshOffset * ParticleScale, SRT.Rotation))
390 Возвращает SRT
```

<a id="sym-361898"></a>

## NiagaraCalculateMeshParticleTransforms

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshParticleUtils.ush, строка 394 · function

```
NiagaraMeshParticleTransforms NiagaraCalculateMeshParticleTransforms(NiagaraMeshParticleTransformsParams Params)
```

AST · строки 394–477

```
396 Объявляет — NiagaraMeshParticleSRTParams SRTParams;
397 Записывает в SRTParams.ParticleIndex значение Params.ParticleIndex
398 Записывает в SRTParams.SystemLWCTile значение Params.SystemLWCTile
399 Записывает в SRTParams.bLocalSpace значение Params.bLocalSpace
400 Записывает в SRTParams.FacingMode значение Params.FacingMode
401 Записывает в SRTParams.MeshScale значение Params.MeshScale
402 Записывает в SRTParams.MeshRotation значение Params.MeshRotation
403 Записывает в SRTParams.MeshOffset значение Params.MeshOffset
404 Записывает в SRTParams.bMeshOffsetIsWorldSpace значение Params.bMeshOffsetIsWorldSpace
405 Записывает в SRTParams.bLockedAxisEnable значение Params.bLockedAxisEnable
406 Записывает в SRTParams.LockedAxis значение Params.LockedAxis
407 Записывает в SRTParams.LockedAxisSpace значение Params.LockedAxisSpace
408 Записывает в SRTParams.ScaleDataOffset значение Params.ScaleDataOffset
409 Записывает в SRTParams.RotationDataOffset значение Params.RotationDataOffset
410 Записывает в SRTParams.PositionDataOffset значение Params.PositionDataOffset
411 Записывает в SRTParams.CameraOffsetDataOffset значение Params.CameraOffsetDataOffset
412 Записывает в SRTParams.DefaultScale значение Params.DefaultScale
413 Записывает в SRTParams.DefaultRotation значение Params.DefaultRotation
414 Записывает в SRTParams.DefaultPosition значение Params.DefaultPosition
415 Записывает в SRTParams.DefaultCameraOffset значение Params.DefaultCameraOffset
416 Записывает в SRTParams.VelocityDirMag значение Params.VelocityDirMag
417 Записывает в SRTParams.CameraOrigin значение Params.CameraOrigin
418 Записывает в SRTParams.CameraForwardDir значение Params.CameraForwardDir
419 Записывает в SRTParams.CameraUpDir значение Params.CameraUpDir
420 Записывает в SRTParams.PrimitiveLocalToWorld значение Params.PrimitiveLocalToWorld
421 Записывает в SRTParams.PrimitiveInvNonUniformScale значение Params.PrimitiveInvNonUniformScale
423 Объявляет — NiagaraMeshParticleSRT ParticleSRT = NiagaraCalculateMeshParticleSRT(SRTParams);
425 Объявляет — NiagaraMeshParticleSRT PrevParticleSRT;
426 Если (Params.bPreciseMotionVectors)
429   Объявляет — NiagaraMeshParticleSRTParams PrevSRTParams = SRTParams;
430   Записывает в PrevSRTParams.ScaleDataOffset значение Params.PrevScaleDataOffset
431   Записывает в PrevSRTParams.RotationDataOffset значение Params.PrevRotationDataOffset
432   Записывает в PrevSRTParams.PositionDataOffset значение Params.PrevPositionDataOffset
433   Записывает в PrevSRTParams.CameraOffsetDataOffset значение Params.PrevCameraOffsetDataOffset
434   Записывает в PrevSRTParams.DefaultScale значение Params.DefaultPrevScale
435   Записывает в PrevSRTParams.DefaultRotation значение Params.DefaultPrevRotation
436   Записывает в PrevSRTParams.DefaultPosition значение Params.DefaultPrevPosition
437   Записывает в PrevSRTParams.DefaultCameraOffset значение Params.DefaultPrevCameraOffset
438   Записывает в PrevSRTParams.VelocityDirMag значение Params.PrevVelocityDirMag
439   Записывает в PrevSRTParams.CameraOrigin значение Params.PrevCameraOrigin
440   Записывает в PrevSRTParams.CameraForwardDir значение Params.PrevCameraForwardDir
441   Записывает в PrevSRTParams.CameraUpDir значение Params.PrevCameraUpDir
442   Записывает в PrevSRTParams.PrimitiveLocalToWorld значение Params.PrimitivePrevLocalToWorld
444   Записывает в PrevParticleSRT значение NiagaraCalculateMeshParticleSRT(PrevSRTParams)
446 Иначе
449   Записывает в PrevParticleSRT значение ParticleSRT
451   Объявляет — const float3 Velocity = Params.VelocityDirMag.xyz * Params.VelocityDirMag.w;
452   Записывает в PrevParticleSRT.Translation значение LWCSubtract(PrevParticleSRT.Translation, Velocity * Params.DeltaSeconds)
455 Объявляет — NiagaraMeshParticleTransforms Output;
456 Записывает в Output.LocalToWorld значение NiagaraComposeTransformMatrix(ParticleSRT.Scale, ParticleSRT.Rotation, ParticleSRT.Translation)
457 Записывает в Output.WorldToLocal значение NiagaraComposeInvTransformMatrix(ParticleSRT.Scale, ParticleSRT.Rotation, ParticleSRT.Translation)
458 Записывает в Output.PrevLocalToWorld значение NiagaraComposeTransformMatrix(PrevParticleSRT.Scale, PrevParticleSRT.Rotation, PrevParticleSRT.Translation)
459 Записывает в Output.LocalToWorldNoScale значение ParticleSRT.Rotation
461 Если (Params.bLocalSpace)
464   Записывает в Output.LocalToWorld значение LWCMultiply(LWCToFloat(Output.LocalToWorld), Params.PrimitiveLocalToWorld)
465   Записывает в Output.WorldToLocal значение LWCMultiply(Params.PrimitiveWorldToLocal, LWCToFloat(Output.WorldToLocal))
466   Записывает в Output.PrevLocalToWorld значение LWCMultiply(LWCToFloat(Output.PrevLocalToWorld), Params.PrimitivePrevLocalToWorld)
468   Объявляет — float3x3 PrimLocalToWorldNoScale = LWCToFloat3x3(Params.PrimitiveLocalToWorld);
469   Обновляет PrimLocalToWorldNoScale[0] операцией *= с Params.PrimitiveInvNonUniformScale.x
470   Обновляет PrimLocalToWorldNoScale[1] операцией *= с Params.PrimitiveInvNonUniformScale.y
471   Обновляет PrimLocalToWorldNoScale[2] операцией *= с Params.PrimitiveInvNonUniformScale.z
473   Записывает в Output.LocalToWorldNoScale значение mul(Output.LocalToWorldNoScale, PrimLocalToWorldNoScale)
476 Возвращает Output
```

<a id="sym-361899"></a>

## FVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 70 · prototype

```
FVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK()
```

[Одноимённые определения макроса](macros.md#macro-2016)

<a id="sym-361900"></a>

## GetPrimitiveData

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 212 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 212–215

```
214 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-361901"></a>

## GetParticleTransform

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 217 · function

```
FDFMatrix GetParticleTransform(FVertexFactoryIntermediates Inters)
```

Возвращает результат DFFromTileOffset с аргументами Inters.ParticleToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает DFFromTileOffset(Inters.ParticleToWorld)
```

<a id="sym-361902"></a>

## GetParticleInvTransform

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 222 · function

```
FDFInverseMatrix GetParticleInvTransform(FVertexFactoryIntermediates Inters)
```

Возвращает результат DFFromTileOffset с аргументами Inters.WorldToParticle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает DFFromTileOffset(Inters.WorldToParticle)
```

<a id="sym-361903"></a>

## GetParticlePrevTransform

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 227 · function

```
FDFMatrix GetParticlePrevTransform(FVertexFactoryIntermediates Inters)
```

Возвращает результат DFFromTileOffset с аргументами Inters.PrevParticleToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает DFFromTileOffset(Inters.PrevParticleToWorld)
```

<a id="sym-361904"></a>

## GetParticleRotationNoScale

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 232 · function

```
float3x3 GetParticleRotationNoScale(FVertexFactoryIntermediates Inters)
```

AST · строки 232–235

```
234 Возвращает Inters.ParticleToWorldNoScale
```

<a id="sym-361905"></a>

## GetUV

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 237 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex)
```

AST · строки 237–247

```
239 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
240   Возвращает 0
241   Ветка препроцессора — #elif NUM_TEX_COORD_INTERPOLATORS
242     Объявляет — float4 UVVector = Interpolants.TexCoords[UVIndex / 2];
243     Возвращает UVIndex % 2 ? UVVector.zw : UVVector.xy
244     Ветка препроцессора — #else
245       Возвращает 0
```

<a id="sym-361906"></a>

## GetMaterialPixelParameters

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 250 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 250–363

```
253 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
255 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
256   Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
257     Объявляет — UNROLL for( int CoordinateIndex = 0;
258     Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
258     Фрагмент с неоднозначным синтаксисом — CoordinateIndex++ )
260     Записывает в Result.TexCoords[CoordinateIndex] значение Interpolants.SubUV0AndTexCoord0.zw
263   Записывает в Result.Particle.SubUVCoords[0] значение Interpolants.SubUV0AndTexCoord0.xy
264   Записывает в Result.Particle.SubUVCoords[1] значение Interpolants.SubUV1AndLerp.xy
265   Записывает в Result.Particle.SubUVLerp значение Interpolants.SubUV1AndLerp.z
266   Ветка препроцессора — #elif NUM_TEX_COORD_INTERPOLATORS
267     Объявляет — UNROLL for (int CoordinateIndex = 0;
268     Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS / 2
268     Фрагмент с неоднозначным синтаксисом — ++CoordinateIndex)
270     Записывает в Result.TexCoords[CoordinateIndex * 2] значение Interpolants.TexCoords[CoordinateIndex].xy
271     Записывает в Result.TexCoords[CoordinateIndex * 2 + 1] значение Interpolants.TexCoords[CoordinateIndex].wz
273     Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS & 1
274       Записывает в Result.TexCoords[NUM_TEX_COORD_INTERPOLATORS - 1] значение Interpolants.TexCoords[NUM_TEX_COORD_INTERPOLATORS / 2].xy
278 Объявляет — half3 TangentToWorld0 = Interpolants.TangentToWorld0.xyz;
279 Объявляет — half4 TangentToWorld2 = Interpolants.TangentToWorld2;
280 Записывает в Result.UnMirrored значение TangentToWorld2.w
282 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
283   Записывает в Result.VertexColor значение Interpolants.VertexColor
284   Ветка препроцессора — #else
285     Записывает в Result.VertexColor значение 0
288 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
289   Записывает в Result.Particle.Color значение Interpolants.ParticleColor
292 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK != 0)
293   Записывает в Result.Particle.DynamicParameterValidMask значение NiagaraMeshVF.MaterialParamValidMask
295 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
296   Записывает в Result.Particle.DynamicParameter значение Interpolants.DynamicParameter
298 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
299   Записывает в Result.Particle.DynamicParameter1 значение Interpolants.DynamicParameter1
301 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
302   Записывает в Result.Particle.DynamicParameter2 значение Interpolants.DynamicParameter2
304 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
305   Записывает в Result.Particle.DynamicParameter3 значение Interpolants.DynamicParameter3
308 Ветка препроцессора — #if USE_PARTICLE_POSITION
309   Записывает в Result.Particle.TranslatedWorldPositionAndSize.xyz значение Interpolants.ParticleTranslatedWorldPosition
310   Записывает в Result.Particle.TranslatedWorldPositionAndSize.w значение 1
311   Записывает в Result.Particle.PrevTranslatedWorldPositionAndSize значение Result.Particle.TranslatedWorldPositionAndSize
314 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
315   Записывает в Result.Particle.Velocity значение Interpolants.ParticleVelocity
318 Ветка препроцессора — #if USE_PARTICLE_TIME
319   Записывает в Result.Particle.RelativeTime значение Interpolants.RelativeTime
322 Ветка препроцессора — #if USE_PARTICLE_RANDOM
323   Записывает в Result.Particle.Random значение Interpolants.ParticleRandom
324   Ветка препроцессора — #else
325     Записывает в Result.Particle.Random значение 0.0f
328 Ветка препроцессора — #if USE_PARTICLE_LOCAL_TO_WORLD
330   Объявляет — FLWCMatrix ParticleToWorld = LWCPromote(transpose(float4x4(Interpolants.ParticleToWorld[0], Interpolants.ParticleToWorld[1], Interpolants.ParticleToWorld[2], float4(0.0f, 0.0f, 0.0f, 1.0f))));
331   Ветка препроцессора — #if NEEDS_PARTICLE_LOCAL_TO_WORLD
332     Записывает в Result.Particle.ParticleToWorld значение DFFromTileOffset(ParticleToWorld)
334   Ветка препроцессора — #if NEEDS_INSTANCE_LOCAL_TO_WORLD_PS
335     Записывает в Result.InstanceLocalToWorld значение DFFromTileOffset(ParticleToWorld)
339 Ветка препроцессора — #if USE_PARTICLE_WORLD_TO_LOCAL
341   Объявляет — FLWCInverseMatrix WorldToParticle = LWCPromoteInverse(transpose(float4x4(Interpolants.WorldToParticle[0], Interpolants.WorldToParticle[1], Interpolants.WorldToParticle[2], float4(0.0f, 0.0f, 0.0f, 1.0f))));
342   Ветка препроцессора — #if NEEDS_PARTICLE_WORLD_TO_LOCAL
343     Записывает в Result.Particle.WorldToParticle значение DFFromTileOffset(WorldToParticle)
345   Ветка препроцессора — #if NEEDS_INSTANCE_WORLD_TO_LOCAL_PS
346     Записывает в Result.InstanceWorldToLocal значение DFFromTileOffset(WorldToParticle)
350 Записывает в Result.Particle.MotionBlurFade значение 1.0f
351 Записывает в Result.TangentToWorld значение AssembleTangentToWorld( TangentToWorld0, TangentToWorld2 )
352 Записывает в Result.TwoSidedSign значение 1
354 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
355   Записывает в Result.WorldVertexNormal_Center значение Interpolants.TangentToWorld2_Center.xyz
358 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
359   Записывает в Result.PrimitiveId значение Interpolants.PrimitiveId
362 Возвращает Result
```

<a id="sym-361907"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 365 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0362.md#sym-361921)

<a id="sym-361908"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 366 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0362.md#sym-361914)

<a id="sym-361909"></a>

## GetMaterialVertexParameters

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 369 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 369–463

```
376 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
377 Записывает в Result.SceneData значение Intermediates.SceneData
379 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
380   Записывает в Result.PrimitiveId значение Intermediates.SceneData.PrimitiveId
383 Записывает в Result.WorldPosition значение WorldPosition
384 Если (bIsPreviousFrame)
386   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
388 Иначе
390   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
392 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
394 Записывает в Result.VertexColor значение Intermediates.VertexColor
395 Записывает в Result.PreSkinnedPosition значение Input.Position.xyz
396 Записывает в Result.PreSkinnedNormal значение Intermediates.TangentToLocal[2]
398 Ветка препроцессора — #if NEEDS_PARTICLE_POSITION
399   Записывает в Result.Particle.TranslatedWorldPositionAndSize.xyz значение Intermediates.ParticleTranslatedWorldPosition
400   Записывает в Result.Particle.TranslatedWorldPositionAndSize.w значение 1
401   Записывает в Result.Particle.PrevTranslatedWorldPositionAndSize.xyz значение LWCToFloat(LWCAdd(LWCGetOrigin(Intermediates.PrevParticleToWorld), ResolvedView.TileOffset.PrevPreViewTranslation))
402   Записывает в Result.Particle.PrevTranslatedWorldPositionAndSize.w значение 1
405 Ветка препроцессора — #if NEEDS_PARTICLE_VELOCITY
406   Записывает в Result.Particle.Velocity значение Intermediates.ParticleVelocity
409 Ветка препроцессора — #if NEEDS_PARTICLE_TIME
410   Записывает в Result.Particle.RelativeTime значение Intermediates.RelativeTime
413 Ветка препроцессора — #if NEEDS_PARTICLE_RANDOM
414   Записывает в Result.Particle.Random значение Intermediates.ParticleRandom
415   Ветка препроцессора — #else
416     Записывает в Result.Particle.Random значение 0.0f
419 Записывает в Result.Particle.Color значение Intermediates.ParticleColor
421 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK != 0)
422   Записывает в Result.Particle.DynamicParameterValidMask значение NiagaraMeshVF.MaterialParamValidMask
424 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
425   Записывает в Result.Particle.DynamicParameter значение Intermediates.DynamicParameter
427 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
428   Записывает в Result.Particle.DynamicParameter1 значение Intermediates.DynamicParameter1
430 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
431   Записывает в Result.Particle.DynamicParameter2 значение Intermediates.DynamicParameter2
433 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
434   Записывает в Result.Particle.DynamicParameter3 значение Intermediates.DynamicParameter3
437 Записывает в Result.InstanceLocalToWorld значение GetParticleTransform(Intermediates)
438 Записывает в Result.InstanceWorldToLocal значение GetParticleInvTransform(Intermediates)
440 Записывает в Result.Particle.ParticleToWorld значение Result.InstanceLocalToWorld
441 Записывает в Result.Particle.WorldToParticle значение Result.InstanceWorldToLocal
444 Записывает в Result.TangentToWorld значение mul(TangentToLocal, GetParticleRotationNoScale(Intermediates))
446 Записывает в Result.PrevFrameLocalToWorld значение GetParticlePrevTransform(Intermediates)
448 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
449   Цикл — for(int CoordinateIndex = 0; CoordinateIndex < NUM_MATERIAL_TEXCOORDS_VERTEX; CoordinateIndex++)
451     Записывает в Result.TexCoords[CoordinateIndex] значение Intermediates.TexCoords[CoordinateIndex]
455 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
457 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
459   Вызывает EvaluateVertexMaterialAttributes(Result)
462 Возвращает Result
```

<a id="sym-361910"></a>

## CalculateTangentToLocal

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 465 · function

```
float3x3 CalculateTangentToLocal(FVertexFactoryInput Input,out float TangentDeterminant)
```

AST · строки 465–491

```
467 Объявляет — float3x3 Result=0;
468 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
469   Объявляет — float3 TangentX = NiagaraMeshVF.VertexFetch_PackedTangentsBuffer[2 * Input.VertexId + 0].xyz;
470   Объявляет — float4 TangentZ = NiagaraMeshVF.VertexFetch_PackedTangentsBuffer[2 * Input.VertexId + 1].xyzw;
471   Ветка препроцессора — #else
472     Объявляет — float3 TangentX = TangentBias(Input.TangentX);
473     Объявляет — float4 TangentZ = TangentBias(Input.TangentZ);
477 Записывает в Result[0] значение TangentX
479 Записывает в Result[2] значение TangentZ.xyz
482 Записывает в Result[1] значение cross(Result[2], Result[0]) * TangentZ.w
486 Записывает в Result[0] значение cross(Result[1], Result[2]) * TangentZ.w
488 Записывает в TangentDeterminant значение TangentZ.w
490 Возвращает Result
```

<a id="sym-361911"></a>

## GetVertexFactoryIntermediates

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 493 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST с фрагментами · строки 493–684

```
495 Объявляет — FVertexFactoryIntermediates Intermediates = (FVertexFactoryIntermediates)0;
497 Ветка препроцессора — #if (VF_USE_PRIMITIVE_SCENE_DATA == 1)
498   Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
501   Записывает в Intermediates.ParticleIndex значение asuint(LoadInstanceCustomDataFloat(Intermediates.SceneData.InstanceData, 0))
502   Ветка препроцессора — #else
503     Записывает в Intermediates.SceneData значение GetSceneDataIntermediates()
505     Объявляет — const uint InstanceId = GetInstanceId(GetInstanceIdFromVF(Input));
506     Объявляет — BRANCH if (NiagaraMeshVF.SortedIndicesOffset == -1)
509     Записывает в Intermediates.ParticleIndex значение InstanceId
511     Операция — else { Intermediates.ParticleIndex = NiagaraMeshVF.SortedIndices[NiagaraMeshVF.SortedIndicesOffset + InstanceId]; }
517 Записывает в Intermediates.ParticleColor значение SafeGetVec4(NiagaraMeshVF.ColorDataOffset, Intermediates.ParticleIndex, NiagaraMeshVF.DefaultColor)
518 Записывает в Intermediates.ParticleVelocity значение NiagaraGetVelocityDirMag(NiagaraMeshVF.VelocityDataOffset, NiagaraMeshVF.DefaultVelocity, Intermediates.ParticleIndex)
520 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
521   Записывает в Intermediates.DynamicParameter значение SafeGetVec4(NiagaraMeshVF.MaterialParamDataOffset, Intermediates.ParticleIndex, NiagaraMeshVF.DefaultDynamicMaterialParameter0)
523 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
524   Записывает в Intermediates.DynamicParameter1 значение SafeGetVec4(NiagaraMeshVF.MaterialParam1DataOffset, Intermediates.ParticleIndex, NiagaraMeshVF.DefaultDynamicMaterialParameter1)
526 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
527   Записывает в Intermediates.DynamicParameter2 значение SafeGetVec4(NiagaraMeshVF.MaterialParam2DataOffset, Intermediates.ParticleIndex, NiagaraMeshVF.DefaultDynamicMaterialParameter2)
529 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
530   Записывает в Intermediates.DynamicParameter3 значение SafeGetVec4(NiagaraMeshVF.MaterialParam3DataOffset, Intermediates.ParticleIndex, NiagaraMeshVF.DefaultDynamicMaterialParameter3)
533 Ветка препроцессора — #if NEEDS_PARTICLE_TIME
534   Записывает в Intermediates.RelativeTime значение SafeGetFloat(NiagaraMeshVF.NormalizedAgeDataOffset, Intermediates.ParticleIndex, NiagaraMeshVF.DefaultNormAge)
537 Ветка препроцессора — #if NEEDS_PARTICLE_RANDOM
538   Записывает в Intermediates.ParticleRandom значение SafeGetFloat(NiagaraMeshVF.MaterialRandomDataOffset, Intermediates.ParticleIndex, NiagaraMeshVF.DefaultMatRandom)
542 Ветка препроцессора — #if (VF_USE_PRIMITIVE_SCENE_DATA == 1)
543   Записывает в Intermediates.ParticleToWorld значение DFToTileOffset(Intermediates.SceneData.InstanceData.LocalToWorld)
544   Записывает в Intermediates.WorldToParticle значение DFToTileOffset(Intermediates.SceneData.InstanceData.WorldToLocal)
545   Записывает в Intermediates.PrevParticleToWorld значение DFToTileOffset(Intermediates.SceneData.InstanceData.PrevLocalToWorld)
547   Объявляет — const float3 InstInvScale = Intermediates.SceneData.InstanceData.InvNonUniformScale;
548   Записывает в Intermediates.ParticleToWorldNoScale значение LWCToFloat3x3(Intermediates.ParticleToWorld)
549   Обновляет Intermediates.ParticleToWorldNoScale[0] операцией *= с InstInvScale.x
550   Обновляет Intermediates.ParticleToWorldNoScale[1] операцией *= с InstInvScale.y
551   Обновляет Intermediates.ParticleToWorldNoScale[2] операцией *= с InstInvScale.z
552   Ветка препроцессора — #else
553     Объявляет — NiagaraMeshParticleTransformsParams Params;
554     Записывает в Params.ParticleIndex значение Intermediates.ParticleIndex
555     Записывает в Params.SystemLWCTile значение NiagaraMeshVF.SystemLWCTile
556     Записывает в Params.bLocalSpace значение NiagaraMeshVF.bLocalSpace
557     Записывает в Params.bPreciseMotionVectors значение NiagaraMeshVF.AccurateMotionVectors != 0
558     Записывает в Params.FacingMode значение NiagaraMeshVF.FacingMode
559     Записывает в Params.DeltaSeconds значение NiagaraMeshVF.DeltaSeconds
560     Записывает в Params.MeshScale значение NiagaraMeshVF.MeshScale
561     Записывает в Params.MeshRotation значение NiagaraMeshVF.MeshRotation
562     Записывает в Params.MeshOffset значение NiagaraMeshVF.MeshOffset
563     Записывает в Params.bMeshOffsetIsWorldSpace значение NiagaraMeshVF.bMeshOffsetIsWorldSpace
564     Записывает в Params.bLockedAxisEnable значение NiagaraMeshVF.bLockedAxisEnable
565     Записывает в Params.LockedAxis значение NiagaraMeshVF.LockedAxis
566     Записывает в Params.LockedAxisSpace значение NiagaraMeshVF.LockedAxisSpace
567     Записывает в Params.ScaleDataOffset значение NiagaraMeshVF.ScaleDataOffset
568     Записывает в Params.RotationDataOffset значение NiagaraMeshVF.RotationDataOffset
569     Записывает в Params.PositionDataOffset значение NiagaraMeshVF.PositionDataOffset
570     Записывает в Params.CameraOffsetDataOffset значение NiagaraMeshVF.CameraOffsetDataOffset
571     Записывает в Params.PrevScaleDataOffset значение NiagaraMeshVF.PrevScaleDataOffset
572     Записывает в Params.PrevRotationDataOffset значение NiagaraMeshVF.PrevRotationDataOffset
573     Записывает в Params.PrevPositionDataOffset значение NiagaraMeshVF.PrevPositionDataOffset
574     Записывает в Params.PrevCameraOffsetDataOffset значение NiagaraMeshVF.PrevCameraOffsetDataOffset
575     Записывает в Params.DefaultScale значение NiagaraMeshVF.DefaultScale
576     Записывает в Params.DefaultRotation значение NiagaraMeshVF.DefaultRotation
577     Записывает в Params.DefaultPosition значение NiagaraMeshVF.DefaultPosition
578     Записывает в Params.DefaultCameraOffset значение NiagaraMeshVF.DefaultCameraOffset
579     Записывает в Params.DefaultPrevScale значение NiagaraMeshVF.DefaultPrevScale
580     Записывает в Params.DefaultPrevRotation значение NiagaraMeshVF.DefaultPrevRotation
581     Записывает в Params.DefaultPrevPosition значение NiagaraMeshVF.DefaultPrevPosition
582     Записывает в Params.DefaultPrevCameraOffset значение NiagaraMeshVF.DefaultPrevCameraOffset
583     Записывает в Params.VelocityDirMag значение Intermediates.ParticleVelocity
584     Записывает в Params.PrevVelocityDirMag значение NiagaraGetVelocityDirMag(NiagaraMeshVF.PrevVelocityDataOffset, NiagaraMeshVF.DefaultPrevVelocity, Intermediates.ParticleIndex)
585     Записывает в Params.CameraOrigin значение ResolvedView.TileOffset.WorldCameraOrigin
586     Записывает в Params.CameraForwardDir значение ResolvedView.ViewForward
587     Записывает в Params.CameraUpDir значение ResolvedView.ViewUp
588     Записывает в Params.PrevCameraOrigin значение ResolvedView.TileOffset.PrevWorldCameraOrigin
589     Записывает в Params.PrevCameraForwardDir значение ResolvedView.PrevViewToTranslatedWorld[2].xyz
590     Записывает в Params.PrevCameraUpDir значение ResolvedView.PrevViewToTranslatedWorld[1].xyz
591     Записывает в Params.PrimitiveLocalToWorld значение DFToTileOffset(Intermediates.SceneData.Primitive.LocalToWorld)
592     Записывает в Params.PrimitiveWorldToLocal значение DFToTileOffset(Intermediates.SceneData.Primitive.WorldToLocal)
593     Записывает в Params.PrimitivePrevLocalToWorld значение DFToTileOffset(Intermediates.SceneData.Primitive.PreviousLocalToWorld)
594     Записывает в Params.PrimitiveInvNonUniformScale значение Intermediates.SceneData.Primitive.InvNonUniformScale
596     Объявляет — NiagaraMeshParticleTransforms Transforms = NiagaraCalculateMeshParticleTransforms(Params);
598     Записывает в Intermediates.ParticleToWorld значение Transforms.LocalToWorld
599     Записывает в Intermediates.WorldToParticle значение Transforms.WorldToLocal
600     Записывает в Intermediates.PrevParticleToWorld значение Transforms.PrevLocalToWorld
601     Записывает в Intermediates.ParticleToWorldNoScale значение Transforms.LocalToWorldNoScale
605 Записывает в Intermediates.ParticleTranslatedWorldPosition значение LWCToFloat(LWCAdd(LWCGetOrigin(Intermediates.ParticleToWorld), ResolvedView.TileOffset.PreViewTranslation))
607 Объявляет — const uint NumFetchTexCoords = NiagaraMeshVF.VertexFetch_Parameters[VF_NumTexcoords_Index];
608 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
609   Ветка препроцессора — #if MANUAL_VERTEX_FETCH
610     Объявляет — UNROLL for (uint CoordinateIndex = 0;
611     Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS_VERTEX
611     Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
614     Объявляет — uint ClampedCoordinateIndex = min(CoordinateIndex, NumFetchTexCoords-1);
615     Записывает в Intermediates.TexCoords[CoordinateIndex] значение NiagaraMeshVF.VertexFetch_TexCoordBuffer[NumFetchTexCoords * Input.VertexId + ClampedCoordinateIndex]
617     Ветка препроцессора — #else
618       Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX == 1
619         Записывает в Intermediates.TexCoords[0] значение Input.TexCoords0
620         Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS_VERTEX >= 2
621           Записывает в Intermediates.TexCoords[0] значение Input.TexCoords01.xy
622           Записывает в Intermediates.TexCoords[1] значение NumFetchTexCoords > 1 ? Input.TexCoords01.zw: Intermediates.TexCoords[0]
624       Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX == 3
625         Записывает в Intermediates.TexCoords[2] значение NumFetchTexCoords > 2 ? Input.TexCoords2: Intermediates.TexCoords[1]
626         Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS_VERTEX >= 4
627           Записывает в Intermediates.TexCoords[2] значение NumFetchTexCoords > 2 ? Input.TexCoords23.xy : Intermediates.TexCoords[1]
628           Записывает в Intermediates.TexCoords[3] значение NumFetchTexCoords > 3 ? Input.TexCoords23.zw : Intermediates.TexCoords[2]
630       Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX == 5
631         Записывает в Intermediates.TexCoords[4] значение NumFetchTexCoords > 4 ? Input.TexCoords4 : Intermediates.TexCoords[3]
632         Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS_VERTEX >= 6
633           Записывает в Intermediates.TexCoords[4] значение NumFetchTexCoords > 4 ? Input.TexCoords45.xy : Intermediates.TexCoords[3]
634           Записывает в Intermediates.TexCoords[5] значение NumFetchTexCoords > 5 ? Input.TexCoords45.zw : Intermediates.TexCoords[4]
636       Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX == 7
637         Записывает в Intermediates.TexCoords[6] значение NumFetchTexCoords > 6 ? Input.TexCoords6 : Intermediates.TexCoords[5]
638         Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS_VERTEX >= 8
639           Записывает в Intermediates.TexCoords[6] значение NumFetchTexCoords > 6 ? Input.TexCoords67.xy : Intermediates.TexCoords[5]
640           Записывает в Intermediates.TexCoords[7] значение NumFetchTexCoords > 7 ? Input.TexCoords67.zw : Intermediates.TexCoords[6]
645 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
647   Объявляет — float SubImageIndex = SafeGetFloat(NiagaraMeshVF.SubImageDataOffset, Intermediates.ParticleIndex, NiagaraMeshVF.DefaultSubImage);
648   Объявляет — float SubImageLerp = frac(SubImageIndex);
649   Объявляет — float SubImageA = SubImageIndex - SubImageLerp;
650   Объявляет — float SubImageB = SubImageA + 1;
651   Объявляет — float SubImageAH = fmod(SubImageA, NiagaraMeshVF.SubImageSize.x);
652   Объявляет — float SubImageBH = fmod(SubImageB, NiagaraMeshVF.SubImageSize.x);
653   Объявляет — float SubImageAV = floor(SubImageA * NiagaraMeshVF.SubImageSize.z);
654   Объявляет — float SubImageBV = floor(SubImageB * NiagaraMeshVF.SubImageSize.z);
655   Записывает в Intermediates.SubUVLerp значение (NiagaraMeshVF.SubImageBlendMode == 1) ? SubImageLerp : 0.0f
657   Ветка препроцессора — #if MANUAL_VERTEX_FETCH
658     Объявляет — const uint NumFetchSubUvTexCoords = NiagaraMeshVF.VertexFetch_Parameters[VF_NumTexcoords_Index];
659     Объявляет — const float2 SubUvTexCoord = NiagaraMeshVF.VertexFetch_TexCoordBuffer[NumFetchSubUvTexCoords * Input.VertexId];
660     Ветка препроцессора — #else
661       Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX == 1
662         Объявляет — const float2 SubUvTexCoord = Input.TexCoords0;
663         Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS_VERTEX >= 2
664           Объявляет — const float2 SubUvTexCoord = Input.TexCoords01.xy;
665           Ветка препроцессора — #else
666             Объявляет — const float2 SubUvTexCoord = float2(0.0f, 0.0f);
670   Записывает в Intermediates.SubUVCoords.xy значение (float2(SubImageAH, SubImageAV) + SubUvTexCoord) * NiagaraMeshVF.SubImageSize.zw
671   Записывает в Intermediates.SubUVCoords.zw значение (float2(SubImageBH, SubImageBV) + SubUvTexCoord) * NiagaraMeshVF.SubImageSize.zw
674 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
675   Записывает в Intermediates.VertexColor значение NiagaraMeshVF.VertexFetch_ColorComponentsBuffer[Input.VertexId & NiagaraMeshVF.VertexFetch_Parameters[VF_ColorIndexMask_Index]]
675   Операция — FMANUALFETCH_COLOR_COMPONENT_SWIZZLE
676   Ветка препроцессора — #else
678     Записывает в Intermediates.VertexColor значение Input.VertexColor
678     Операция — FCOLOR_COMPONENT_SWIZZLE
681 Записывает в Intermediates.TangentToLocal значение CalculateTangentToLocal(Input, Intermediates.TangentDeterminant)
683 Возвращает Intermediates
```

<a id="sym-361912"></a>

## VertexFactoryGetTangentToLocal

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 693 · function

```
float3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 693–696

```
695 Возвращает Intermediates.TangentToLocal
```

<a id="sym-361913"></a>

## VertexFactoryGetWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 699 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 699–704

```
701 Объявляет — FLWCMatrix Transform = Intermediates.ParticleToWorld;
702 Объявляет — float3 WorldPosition = LWCToFloat(LWCAdd(LWCMultiply(Input.Position.xyz, Transform), ResolvedView.TileOffset.PreViewTranslation));
703 Возвращает float4(WorldPosition, Input.Position.w)
```

<a id="sym-361914"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 706 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 706–709

```
708 Возвращает Input.Position.xyz
```

<a id="sym-361915"></a>

## VertexFactoryGetRasterizedWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 711 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 711–714

```
713 Возвращает InWorldPosition
```

<a id="sym-361916"></a>

## VertexFactoryGetWorldNormal

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 716 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 716–719

```
718 Возвращает LWCToFloat3x3(Intermediates.ParticleToWorld)[2].xyz
```

<a id="sym-361917"></a>

## VertexFactoryGetPositionForVertexLighting

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 721 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 721–724

```
723 Возвращает TranslatedWorldPosition
```

<a id="sym-361918"></a>

## CalcTangentToWorld

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 726 · function

```
void CalcTangentToWorld(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,out float3 TangentToWorld0,out float4 TangentToWorld2)
```

AST · строки 726–739

```
728 Объявляет — const float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, Intermediates);
731 Объявляет — const float3x3 TransformNoScale = GetParticleRotationNoScale(Intermediates);
732 Объявляет — const float3x3 TangentToWorld = mul(TangentToLocal, TransformNoScale);
733 Объявляет — const float DetSign = Intermediates.SceneData.InstanceData.DeterminantSign;
737 Записывает в TangentToWorld0 значение TangentToWorld[0]
738 Записывает в TangentToWorld2 значение float4(TangentToWorld[2], TangentBias(Intermediates.TangentDeterminant) * DetSign)
```

<a id="sym-361919"></a>

## VertexFactoryGetInterpolantsVSToPS

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 741 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 741–842

```
743 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
745 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
746   Записывает в Interpolants.SubUV0AndTexCoord0.xy значение Intermediates.SubUVCoords.xy
747   Записывает в Interpolants.SubUV1AndLerp.xy значение Intermediates.SubUVCoords.zw
748   Записывает в Interpolants.SubUV1AndLerp.zw значение Intermediates.SubUVLerp.xx
750   Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
751     Объявляет — float2 CustomizedUVs[ NUM_TEX_COORD_INTERPOLATORS];
752     Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
753     Записывает в Interpolants.SubUV0AndTexCoord0.zw значение CustomizedUVs[0]
754     Ветка препроцессора — #else
755       Записывает в Interpolants.SubUV0AndTexCoord0.zw значение 0
757   Ветка препроцессора — #elif NUM_TEX_COORD_INTERPOLATORS
759     Записывает в Interpolants.TexCoords[( NUM_TEX_COORD_INTERPOLATORS + 1) / 2 - 1] значение 0
761     Объявляет — float2 CustomizedUVs[ NUM_TEX_COORD_INTERPOLATORS];
762     Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
763     Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
765     Объявляет — UNROLL for (int CoordinateIndex = 0;
766     Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS / 2
766     Фрагмент с неоднозначным синтаксисом — ++CoordinateIndex)
768     Записывает в Interpolants.TexCoords[CoordinateIndex].xy значение CustomizedUVs[CoordinateIndex * 2]
769     Записывает в Interpolants.TexCoords[CoordinateIndex].wz значение CustomizedUVs[CoordinateIndex * 2 + 1]
771     Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS & 1
772       Записывает в Interpolants.TexCoords[NUM_TEX_COORD_INTERPOLATORS / 2].xy значение CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS - 1]
777 Записывает в Interpolants.TangentToWorld0.w значение 0
778 Вызывает CalcTangentToWorld(Input, Intermediates, Interpolants.TangentToWorld0.xyz, Interpolants.TangentToWorld2)
779 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
780   Записывает в Interpolants.TangentToWorld2_Center значение Interpolants.TangentToWorld2
783 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
784   Записывает в Interpolants.VertexColor значение Intermediates.VertexColor
787 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
788   Записывает в Interpolants.ParticleColor значение Intermediates.ParticleColor
791 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
792   Записывает в Interpolants.DynamicParameter значение Intermediates.DynamicParameter
794 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
795   Записывает в Interpolants.DynamicParameter1 значение Intermediates.DynamicParameter1
797 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
798   Записывает в Interpolants.DynamicParameter2 значение Intermediates.DynamicParameter2
800 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
801   Записывает в Interpolants.DynamicParameter3 значение Intermediates.DynamicParameter3
805 Ветка препроцессора — #if USE_PARTICLE_POSITION
806   Записывает в Interpolants.ParticleTranslatedWorldPosition значение Intermediates.ParticleTranslatedWorldPosition
809 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
810   Записывает в Interpolants.ParticleVelocity значение Intermediates.ParticleVelocity
813 Ветка препроцессора — #if USE_PARTICLE_TIME
814   Записывает в Interpolants.RelativeTime значение Intermediates.RelativeTime
817 Ветка препроцессора — #if USE_PARTICLE_RANDOM
818   Записывает в Interpolants.ParticleRandom значение Intermediates.ParticleRandom
821 Ветка препроцессора — #if USE_PARTICLE_LOCAL_TO_WORLD
823   Объявляет — float4x4 ParticleToWorldT = transpose(LWCHackToFloat(Intermediates.ParticleToWorld));
824   Записывает в Interpolants.ParticleToWorld[0] значение ParticleToWorldT[0]
825   Записывает в Interpolants.ParticleToWorld[1] значение ParticleToWorldT[1]
826   Записывает в Interpolants.ParticleToWorld[2] значение ParticleToWorldT[2]
829 Ветка препроцессора — #if USE_PARTICLE_WORLD_TO_LOCAL
831   Объявляет — float4x4 WorldToParticleT = transpose(LWCHackToFloat(Intermediates.WorldToParticle));
832   Записывает в Interpolants.WorldToParticle[0] значение WorldToParticleT[0]
833   Записывает в Interpolants.WorldToParticle[1] значение WorldToParticleT[1]
834   Записывает в Interpolants.WorldToParticle[2] значение WorldToParticleT[2]
837 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
838   Записывает в Interpolants.PrimitiveId значение Intermediates.SceneData.PrimitiveId
841 Возвращает Interpolants
```

<a id="sym-361920"></a>

## VertexFactoryGetPreviousWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 845 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 845–850

```
847 Объявляет — FLWCMatrix Transform = Intermediates.PrevParticleToWorld;
848 Объявляет — float3 WorldPosition = LWCToFloat(LWCAdd(LWCMultiply(Input.Position.xyz, Transform), ResolvedView.TileOffset.PrevPreViewTranslation));
849 Возвращает float4(WorldPosition, Input.Position.w)
```

<a id="sym-361921"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 853 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 853–856

```
855 Возвращает Input.Position.xyz
```

<a id="sym-361922"></a>

## VertexFactoryGetPrimitiveId

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 858 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 858–865

```
860 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
861   Возвращает Interpolants.PrimitiveId
862   Ветка препроцессора — #else
863     Возвращает 0
```

<a id="sym-361923"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 867 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

Возвращает результат float4 с аргументами 0,0,0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–870

```
869 Возвращает float4(0,0,0,0)
```

<a id="sym-361924"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 878 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 878–887

```
880 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
881   Возвращает Interpolants.InterpolantsVSToPS.SubUV0AndTexCoord0.zw
882   Ветка препроцессора — #elif NUM_TEX_COORD_INTERPOLATORS
883     Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
884     Ветка препроцессора — #else
885       Возвращает float2(0,0)
```

<a id="sym-361925"></a>

## VertexFactoryAssignInterpolants

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 889 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 889–892

```
891 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-361926"></a>

## VertexFactoryGetRayTracingInterpolants

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 894 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 894–899

```
896 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
897 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
898 Возвращает Interpolants
```

<a id="sym-361927"></a>

## VertexFactoryInterpolate

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 901 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST · строки 901–957

```
903 Объявляет — FVertexFactoryRayTracingInterpolants O;
908 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0.xyz)
909 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
910 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
911   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.VertexColor)
914 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
915   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleColor)
918 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
919   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.SubUV0AndTexCoord0)
920   Ветка препроцессора — #elif NUM_TEX_COORD_INTERPOLATORS
921     Цикл — for (int i = 0; i < ( NUM_TEX_COORD_INTERPOLATORS + 1) / 2; ++i)
923       Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[i])
927 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
928   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter)
930 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
931   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter1)
933 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
934   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter2)
936 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
937   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter3)
940 Ветка препроцессора — #if USE_PARTICLE_LOCAL_TO_WORLD
941   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleToWorld[0])
942   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleToWorld[1])
943   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleToWorld[2])
946 Ветка препроцессора — #if USE_PARTICLE_WORLD_TO_LOCAL
947   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.WorldToParticle[0])
948   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.WorldToParticle[1])
949   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.WorldToParticle[2])
952 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
953   Записывает в O.InterpolantsVSToPS.PrimitiveId значение a.InterpolantsVSToPS.PrimitiveId
956 Возвращает O
```

<a id="sym-361928"></a>

## LoadVertexFactoryInputForHGS

Plugins/FX/Niagara/Shaders/Private/NiagaraMeshVertexFactory.ush, строка 962 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 962–985

```
964 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput) 0;
966 Объявляет — FTriangleBaseAttributes Tri = LoadTriangleBaseAttributes(TriangleIndex);
967 Объявляет — uint VertexId = Tri.Indices[VertexIndex];
970 Записывает в Input.Position значение float4(Tri.LocalPositions[VertexIndex], 1.0f)
972 Ветка препроцессора — #if PASS_NEEDS_VERTEX_ID || MANUAL_VERTEX_FETCH
973   Записывает в Input.VertexId значение VertexId
976 Ветка препроцессора — #if (VF_USE_PRIMITIVE_SCENE_DATA == 1)
977   Объявляет — const uint GPUSceneInstanceId = GetInstanceUserData();
978   Объявляет — const FInstanceSceneData InstanceSceneData = GetInstanceSceneData(GPUSceneInstanceId);
979   Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GPUSceneInstanceId, InstanceSceneData.RelativeId)
980   Ветка препроцессора — #else
981     Операция — #error "HGS requires GPU Scene support"
984 Возвращает Input
```

<a id="sym-361929"></a>

## BitonicSortShared

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 86 · function

```
void BitonicSortShared(uint LocalId)
```

AST · строки 86–132

```
92 Цикл — for (uint k = 2; k <= THREADGROUP_SIZE; k <<= 1)
98   Цикл — for (uint j = k >> 1; j > 0; j >>= 1)
103     Объявляет — uint Partner = LocalId ^ j;
107     Если (Partner > LocalId)
113       Объявляет — bool Ascending = ((LocalId & k) == 0);
119       Если (Ascending == ((uint)SortedCellIds[LocalId] > (uint)SortedCellIds[Partner]))
121         Объявляет — int Temp = SortedCellIds[LocalId];
122         Записывает в SortedCellIds[LocalId] значение SortedCellIds[Partner]
123         Записывает в SortedCellIds[Partner] значение Temp
129     Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-361930"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 148 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361931"></a>

## BitonicSortShared

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 150 · prototype

```
BitonicSortShared(LocalId)
```

Вхождение вызова · строки 150–150

```
150 В теле другой функции вызывается BitonicSortShared(LocalId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361932"></a>

## InterlockedAdd

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 162 · prototype

```
InterlockedAdd(CellCountBuffer[MyCellId],RunCount)
```

Вхождение вызова · строки 162–162

```
162 В теле другой функции вызывается InterlockedAdd(CellCountBuffer[MyCellId], RunCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-361933"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 231 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361934"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 245 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361935"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 254 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361936"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 266 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361937"></a>

## BitonicSortScatterShared

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 352 · function

```
void BitonicSortScatterShared(uint LocalId)
```

AST · строки 352–376

```
354 Цикл — for (uint k = 2; k <= THREADGROUP_SIZE; k <<= 1)
356   Цикл — for (uint j = k >> 1; j > 0; j >>= 1)
358     Объявляет — uint Partner = LocalId ^ j;
359     Если (Partner > LocalId)
361       Объявляет — bool Ascending = ((LocalId & k) == 0);
362       Если (Ascending == ((uint)ScatterSortedCellIds[LocalId] > (uint)ScatterSortedCellIds[Partner]))
364         Объявляет — int TempCell = ScatterSortedCellIds[LocalId];
365         Записывает в ScatterSortedCellIds[LocalId] значение ScatterSortedCellIds[Partner]
366         Записывает в ScatterSortedCellIds[Partner] значение TempCell
368         Объявляет — uint TempSlot = ScatterSortedSlotIndices[LocalId];
369         Записывает в ScatterSortedSlotIndices[LocalId] значение ScatterSortedSlotIndices[Partner]
370         Записывает в ScatterSortedSlotIndices[Partner] значение TempSlot
373     Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-361938"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 397 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361939"></a>

## BitonicSortScatterShared

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 400 · prototype

```
BitonicSortScatterShared(LocalId)
```

Комментарий исходника

```
Sort by cell ID, carrying slot indices as satellite data
```

<a id="sym-361940"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/NiagaraNeighborQuerySort.usf, строка 441 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-361941"></a>

## NiagaraGetFloatDataStride

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 38 · function

```
uint NiagaraGetFloatDataStride()
```

AST · строки 38–38

```
38 Возвращает NiagaraFloatDataStride
```

<a id="sym-361942"></a>

## NiagaraGetIntDataStride

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 45 · function

```
uint NiagaraGetIntDataStride()
```

AST · строки 45–45

```
45 Возвращает NiagaraIntDataStride
```

<a id="sym-361943"></a>

## NiagaraGetIsHalfAndFixupRegister

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 49 · function

```
bool NiagaraGetIsHalfAndFixupRegister(inout int RegisterIdx)
```

AST · строки 49–60

```
54 Объявляет — const uint HalfBit = (1 << 31);
55 Объявляет — const bool bIsHalf = RegisterIdx & HalfBit;
57 Обновляет RegisterIdx операцией &= с ~HalfBit
59 Возвращает bIsHalf
```

<a id="sym-361944"></a>

## NiagaraGetFloat_Internal

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 62 · function

```
float NiagaraGetFloat_Internal(Buffer<float> FloatBuffer,int RegisterIdx,uint ParticleIdx)
```

AST · строки 62–65

```
64 Возвращает FloatBuffer[RegisterIdx * NiagaraGetFloatDataStride() + ParticleIdx]
```

<a id="sym-361945"></a>

## NiagaraGetVec2_Internal

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 67 · function

```
float2 NiagaraGetVec2_Internal(Buffer<float> FloatBuffer,int RegisterIdx,uint ParticleIdx)
```

AST · строки 67–71

```
69 Возвращает float2(NiagaraGetFloat_Internal(FloatBuffer, RegisterIdx + 0, ParticleIdx), NiagaraGetFloat_Internal(FloatBuffer, RegisterIdx + 1, ParticleIdx))
```

<a id="sym-361946"></a>

## NiagaraGetVec3_Internal

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 73 · function

```
float3 NiagaraGetVec3_Internal(Buffer<float> FloatBuffer,int RegisterIdx,uint ParticleIdx)
```

AST · строки 73–78

```
75 Возвращает float3(NiagaraGetFloat_Internal(FloatBuffer, RegisterIdx + 0, ParticleIdx), NiagaraGetFloat_Internal(FloatBuffer, RegisterIdx + 1, ParticleIdx), NiagaraGetFloat_Internal(FloatBuffer, RegisterIdx + 2, ParticleIdx))
```

<a id="sym-361947"></a>

## NiagaraGetVec4_Internal

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 80 · function

```
float4 NiagaraGetVec4_Internal(Buffer<float> FloatBuffer,int RegisterIdx,uint ParticleIdx)
```

AST · строки 80–86

```
82 Возвращает float4(NiagaraGetFloat_Internal(FloatBuffer, RegisterIdx + 0, ParticleIdx), NiagaraGetFloat_Internal(FloatBuffer, RegisterIdx + 1, ParticleIdx), NiagaraGetFloat_Internal(FloatBuffer, RegisterIdx + 2, ParticleIdx), NiagaraGetFloat_Internal(FloatBuffer, RegisterIdx + 3, ParticleIdx))
```

<a id="sym-361948"></a>

## NiagaraGetFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 88 · function

```
float NiagaraGetFloat(int RegisterIdx,uint ParticleIdx)
```

AST с фрагментами · строки 88–99

```
90 Вложенное определение — BRANCH
95 Операция — else { return NiagaraGetFloat_Internal(NiagaraGetFloatBuffer(), RegisterIdx, ParticleIdx); }
```

<a id="sym-361949"></a>

## NiagaraGetVec2

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 101 · function

```
float2 NiagaraGetVec2(int RegisterIdx,uint ParticleIdx)
```

AST с фрагментами · строки 101–112

```
103 Вложенное определение — BRANCH
108 Операция — else { return NiagaraGetVec2_Internal(NiagaraGetFloatBuffer(), RegisterIdx, ParticleIdx); }
```

<a id="sym-361950"></a>

## NiagaraGetVec3

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 114 · function

```
float3 NiagaraGetVec3(int RegisterIdx,uint ParticleIdx)
```

AST с фрагментами · строки 114–125

```
116 Вложенное определение — BRANCH
121 Операция — else { return NiagaraGetVec3_Internal(NiagaraGetFloatBuffer(), RegisterIdx, ParticleIdx); }
```

<a id="sym-361951"></a>

## NiagaraGetVec4

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 127 · function

```
float4 NiagaraGetVec4(int RegisterIdx,uint ParticleIdx)
```

AST с фрагментами · строки 127–138

```
129 Вложенное определение — BRANCH
134 Операция — else { return NiagaraGetVec4_Internal(NiagaraGetFloatBuffer(), RegisterIdx, ParticleIdx); }
```

<a id="sym-361952"></a>

## NiagaraSafeGetFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 140 · function

```
float NiagaraSafeGetFloat(int RegisterIdx,uint ParticleIdx,float Default)
```

AST с фрагментами · строки 140–152

```
143 Объявляет — BRANCH if (RegisterIdx == -1)
146 Возвращает Default
148 Операция — else { return NiagaraGetFloat(RegisterIdx, ParticleIdx); }
```

<a id="sym-361953"></a>

## NiagaraSafeGetVec2

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 154 · function

```
float2 NiagaraSafeGetVec2(int RegisterIdx,uint ParticleIdx,float2 Default)
```

AST с фрагментами · строки 154–166

```
157 Объявляет — BRANCH if (RegisterIdx == -1)
160 Возвращает Default
162 Операция — else { return NiagaraGetVec2(RegisterIdx, ParticleIdx); }
```

<a id="sym-361954"></a>

## NiagaraSafeGetVec3

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 168 · function

```
float3 NiagaraSafeGetVec3(int RegisterIdx,uint ParticleIdx,float3 Default)
```

AST с фрагментами · строки 168–180

```
171 Объявляет — BRANCH if (RegisterIdx == -1)
174 Возвращает Default
176 Операция — else { return NiagaraGetVec3(RegisterIdx, ParticleIdx); }
```

<a id="sym-361955"></a>

## NiagaraSafeGetVec4

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 182 · function

```
float4 NiagaraSafeGetVec4(int RegisterIdx,uint ParticleIdx,float4 Default)
```

AST с фрагментами · строки 182–194

```
185 Объявляет — BRANCH if (RegisterIdx == -1)
188 Возвращает Default
190 Операция — else { return NiagaraGetVec4(RegisterIdx, ParticleIdx); }
```

<a id="sym-361956"></a>

## NiagaraGetInt

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 198 · function

```
int NiagaraGetInt(int RegisterIdx,uint ParticleIdx)
```

AST · строки 198–201

```
200 Возвращает NiagaraGetIntBuffer()[RegisterIdx * NiagaraGetIntDataStride() + ParticleIdx]
```

<a id="sym-361957"></a>

## NiagaraGetInt2

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 203 · function

```
int2 NiagaraGetInt2(int RegisterIdx,uint ParticleIdx)
```

AST · строки 203–207

```
205 Возвращает int2(NiagaraGetInt(RegisterIdx + 0, ParticleIdx), NiagaraGetInt(RegisterIdx + 1, ParticleIdx))
```

<a id="sym-361958"></a>

## NiagaraGetInt3

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 209 · function

```
int3 NiagaraGetInt3(int RegisterIdx,uint ParticleIdx)
```

AST · строки 209–214

```
211 Возвращает int3(NiagaraGetInt(RegisterIdx + 0, ParticleIdx), NiagaraGetInt(RegisterIdx + 1, ParticleIdx), NiagaraGetInt(RegisterIdx + 2, ParticleIdx))
```

<a id="sym-361959"></a>

## NiagaraGetInt4

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 216 · function

```
int4 NiagaraGetInt4(int RegisterIdx,uint ParticleIdx)
```

AST · строки 216–222

```
218 Возвращает int4(NiagaraGetInt(RegisterIdx + 0, ParticleIdx), NiagaraGetInt(RegisterIdx + 1, ParticleIdx), NiagaraGetInt(RegisterIdx + 2, ParticleIdx), NiagaraGetInt(RegisterIdx + 3, ParticleIdx))
```

<a id="sym-361960"></a>

## NiagaraSafeGetInt

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 224 · function

```
int NiagaraSafeGetInt(int RegisterIdx,uint ParticleIdx,int Default)
```

AST с фрагментами · строки 224–235

```
226 Объявляет — BRANCH if (RegisterIdx == -1)
229 Возвращает Default
231 Операция — else { return NiagaraGetInt(RegisterIdx, ParticleIdx); }
```

<a id="sym-361961"></a>

## NiagaraSafeGetInt2

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 237 · function

```
int2 NiagaraSafeGetInt2(int RegisterIdx,uint ParticleIdx,int2 Default)
```

AST с фрагментами · строки 237–248

```
239 Объявляет — BRANCH if (RegisterIdx == -1)
242 Возвращает Default
244 Операция — else { return NiagaraGetInt2(RegisterIdx, ParticleIdx); }
```

<a id="sym-361962"></a>

## NiagaraSafeGetInt3

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 250 · function

```
int3 NiagaraSafeGetInt3(int RegisterIdx,uint ParticleIdx,int3 Default)
```

AST с фрагментами · строки 250–261

```
252 Объявляет — BRANCH if (RegisterIdx == -1)
255 Возвращает Default
257 Операция — else { return NiagaraGetInt3(RegisterIdx, ParticleIdx); }
```

<a id="sym-361963"></a>

## NiagaraSafeGetInt4

Plugins/FX/Niagara/Shaders/Private/NiagaraParticleAccess.ush, строка 263 · function

```
int4 NiagaraSafeGetInt4(int RegisterIdx,uint ParticleIdx,int4 Default)
```

AST с фрагментами · строки 263–274

```
265 Объявляет — BRANCH if (RegisterIdx == -1)
268 Возвращает Default
270 Операция — else { return NiagaraGetInt4(RegisterIdx, ParticleIdx); }
```

<a id="sym-361964"></a>

## NormalizeQuat

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 10 · function

```
float4 NormalizeQuat(in float4 Quat)
```

AST · строки 10–14

```
12 Объявляет — float SquaredNorm = dot(Quat,Quat);
13 Возвращает (SquaredNorm >= SMALL_NUMBER) ? Quat / sqrt(SquaredNorm) : QUATERNION_IDENTITY
```

<a id="sym-361965"></a>

## InverseQuat

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 16 · function

```
float4 InverseQuat(in float4 Quat)
```

Возвращает результат float4 с аргументами -Quat.x,-Quat.y,-Quat.z,Quat.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает float4(-Quat.x,-Quat.y,-Quat.z,Quat.w)
```

<a id="sym-361966"></a>

## MultiplyQuat

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 21 · function

```
float4 MultiplyQuat(in float4 QuatA,in float4 QuatB)
```

AST · строки 21–26

```
23 Возвращает float4( QuatB.xyz * QuatA.w + QuatA.xyz * QuatB.w + cross(QuatA.xyz, QuatB.xyz), QuatA.w * QuatB.w - dot(QuatA.xyz, QuatB.xyz))
```

<a id="sym-361967"></a>

## RotateVectorByQuat

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 28 · function

```
float3 RotateVectorByQuat(in float3 Vector,in float4 Quat)
```

AST · строки 28–32

```
30 Объявляет — float3 T = 2.0 * cross(Quat.xyz,Vector);
31 Возвращает Vector + Quat.w * T + cross(Quat.xyz,T)
```

<a id="sym-361968"></a>

## UnrotateVectorByQuat

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 34 · function

```
float3 UnrotateVectorByQuat(in float3 Vector,in float4 Quat)
```

AST · строки 34–38

```
36 Объявляет — float3 T = 2.0 * cross(Quat.xyz,Vector);
37 Возвращает Vector - Quat.w * T + cross(Quat.xyz,T)
```

<a id="sym-361969"></a>

## SlerpQuat

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 40 · function

```
float4 SlerpQuat(in float4 QuatA,in float4 QuatB,float Slerp)
```

AST · строки 40–78

```
43 Объявляет — const float RawCosom = QuatA.x * QuatB.x + QuatA.y * QuatB.y + QuatA.z * QuatB.z + QuatA.w * QuatB.w;
49 Объявляет — const float Cosom = (RawCosom >= 0.0) ? RawCosom : -RawCosom;
51 Объявляет — float Scale0, Scale1;
53 Если ( Cosom < 0.9999f )
55   Объявляет — const float Omega = acos(Cosom);
56   Объявляет — const float InvSin = 1.f/sin(Omega);
57   Записывает в Scale0 значение sin( (1.f - Slerp) * Omega ) * InvSin
58   Записывает в Scale1 значение sin( Slerp * Omega ) * InvSin
60 Иначе
63   Записывает в Scale0 значение 1.0f - Slerp
64   Записывает в Scale1 значение Slerp
68 Записывает в Scale1 значение (RawCosom >= 0.0) ? Scale1 : -Scale1
70 Объявляет — float4 Result;
72 Записывает в Result.x значение Scale0 * QuatA.x + Scale1 * QuatB.x
73 Записывает в Result.y значение Scale0 * QuatA.y + Scale1 * QuatB.y
74 Записывает в Result.z значение Scale0 * QuatA.z + Scale1 * QuatB.z
75 Записывает в Result.w значение Scale0 * QuatA.w + Scale1 * QuatB.w
77 Возвращает NormalizeQuat(Result)
```

<a id="sym-361970"></a>

## FindQuatBetweenHelper

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 80 · function

```
float4 FindQuatBetweenHelper(in float3 A,in float3 B,in float NormAB)
```

AST · строки 80–87

```
82 Объявляет — float W = NormAB + dot(A,B);
83 Объявляет — float4 Quat = (W>1e-6*NormAB) ? float4(A.y*B.z-A.z*B.y,A.z*B.x-A.x*B.z,A.x*B.y-A.y*B.x,W) : (abs(A.x) > abs(A.y)) ? float4(-A.z,0.0,A.x,0.0) : float4(0.0,-A.z,A.y,0.0);
86 Возвращает NormalizeQuat(Quat)
```

<a id="sym-361971"></a>

## FindQuatBetweenInternal

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 89 · function

```
float4 FindQuatBetweenInternal(in float3 An,in float3 Bn)
```

AST · строки 89–93

```
91 Объявляет — float3 Cn = normalize(An+Bn);
92 Возвращает float4(cross(An,Cn),dot(An,Cn))
```

<a id="sym-361972"></a>

## FindQuatBetweenNormals

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 95 · function

```
float4 FindQuatBetweenNormals(in float3 NormalA,in float3 NormalB)
```

AST · строки 95–99

```
97 Объявляет — float NormAB = 1.0;
98 Возвращает FindQuatBetweenHelper(NormalA,NormalB,NormAB)
```

<a id="sym-361973"></a>

## FindQuatBetweenVectors

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 101 · function

```
float4 FindQuatBetweenVectors(in float3 VectorA,in float3 VectorB)
```

AST · строки 101–105

```
103 Объявляет — float NormAB = sqrt(dot(VectorA,VectorA) * dot(VectorB,VectorB));
104 Возвращает FindQuatBetweenHelper(VectorA,VectorB,NormAB)
```

<a id="sym-361974"></a>

## QuatFromMatrix

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 107 · function

```
float4 QuatFromMatrix(in float3 R[3])
```

AST · строки 107–165

```
109 Объявляет — float4 Q = 0;
110 Объявляет — float s;
111 Объявляет — float tr = R[0][0] + R[1][1] + R[2][2];
113 Если (tr > 0.0f)
115   Объявляет — float InvS = 1.0 / sqrt(tr + 1.f);
116   Записывает в s значение 0.5f * InvS
118   Записывает в Q.w значение 0.5f * (1.f / InvS)
119   Записывает в Q.x значение (R[1][2] - R[2][1]) * s
120   Записывает в Q.y значение (R[2][0] - R[0][2]) * s
121   Записывает в Q.z значение (R[0][1] - R[1][0]) * s
123 Иначе
125   Объявляет — uint i = 0;
127   Если (R[1][1] > R[0][0])
128     Записывает в i значение 1
130   Если (R[2][2] > R[i][i])
131     Записывает в i значение 2
133   Объявляет — const uint j = (i+1)%3;
134   Объявляет — const uint k = (j+1)%3;
136   Записывает в tr значение R[i][i] - R[j][j] - R[k][k]
137   Объявляет — float InvS = 1.0 / sqrt(tr + 1.0);
138   Записывает в s значение 0.5 * InvS
140   Объявляет — const float Qi = 0.5 * (1.0 / InvS);
141   Объявляет — const float Qj = (R[i][j] + R[j][i]) * s;
142   Объявляет — const float Qk = (R[i][k] + R[k][i]) * s;
144   Записывает в Q.w значение (R[j][k] - R[k][j]) * s
145   Если (i == 0)
147     Записывает в Q.x значение Qi
148     Записывает в Q.y значение Qj
149     Записывает в Q.z значение Qk
151   Иначе
151     Если (i == 1)
153       Записывает в Q.y значение Qi
154       Записывает в Q.z значение Qj
155       Записывает в Q.x значение Qk
157     Иначе
157       Если (i == 2)
159         Записывает в Q.z значение Qi
160         Записывает в Q.x значение Qj
161         Записывает в Q.y значение Qk
164 Возвращает NormalizeQuat(Q)
```

<a id="sym-361975"></a>

## RotatorToQuat

Plugins/FX/Niagara/Shaders/Private/NiagaraQuaternionUtils.ush, строка 167 · function

```
float4 RotatorToQuat(float3 Rotator)
```

AST · строки 167–181

```
169 Записывает в Rotator значение frac(Rotator) * 3.1415926535897932f
170 Объявляет — float SP, CP, SY, CY, SR, CR;
171 Вызывает sincos(Rotator.x, SR, CR)
172 Вызывает sincos(Rotator.y, SP, CP)
173 Вызывает sincos(Rotator.z, SY, CY)
175 Возвращает float4( CR*SP*SY - SR*CP*CY, -CR*SP*CY - SR*CP*SY, CR*CP*SY - SR*SP*CY, CR*CP*CY + SR*SP*SY )
```

<a id="sym-361976"></a>

## FindCollisionGroup

Plugins/FX/Niagara/Shaders/Private/NiagaraRayTracingShaders.usf, строка 27 · function

```
bool FindCollisionGroup(int GPUSceneIndexId,out int CollisionGroup)
```

AST · строки 27–37

```
29 Объявляет — uint Index = MurmurMix(GPUSceneIndexId);
30 Если (HashTableFind(GPUSceneIndexId, Index))
32   Записывает в CollisionGroup значение HashToCollisionGroups[Index]
33   Возвращает true
35 Записывает в CollisionGroup значение 0
36 Возвращает false
```

<a id="sym-361977"></a>

## RAY_TRACING_ENTRY_CLOSEST_HIT

Plugins/FX/Niagara/Shaders/Private/NiagaraRayTracingShaders.usf, строка 152 · function

```
RAY_TRACING_ENTRY_CLOSEST_HIT(NiagaraCollisionRayTraceCH,FVFXTracePayload,Payload,FRayTracingIntersectionAttributes,Attributes)
```

Передаёт управление InitVFXTracePayloadFromHitShader с аргументами Attributes, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 152–157

```
156 Вызывает InitVFXTracePayloadFromHitShader(Attributes, Payload)
```

<a id="sym-361978"></a>

## RAY_TRACING_ENTRY_MISS

Plugins/FX/Niagara/Shaders/Private/NiagaraRayTracingShaders.usf, строка 159 · function

```
RAY_TRACING_ENTRY_MISS(NiagaraCollisionRayTraceMiss,FVFXTracePayload,Payload)
```

Передаёт управление Payload.SetMiss без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает Payload.SetMiss()
```

<a id="sym-361979"></a>

## UnpackParticleId

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 32 · function

```
uint UnpackParticleId(uint InterpIdx)
```

AST · строки 32–35

```
34 Возвращает (InterpIdx >> NiagaraRibbonVF.ParticleIdShift) & NiagaraRibbonVF.ParticleIdMask
```

<a id="sym-361980"></a>

## UnpackInterpSlice

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 37 · function

```
uint UnpackInterpSlice(uint InterpIdx)
```

AST · строки 37–40

```
39 Возвращает (InterpIdx >> NiagaraRibbonVF.InterpIdShift) & NiagaraRibbonVF.InterpIdMask
```

<a id="sym-361981"></a>

## UnpackParticleVertexId

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 42 · function

```
uint UnpackParticleVertexId(uint InterpIdx)
```

AST · строки 42–45

```
44 Возвращает InterpIdx & NiagaraRibbonVF.SliceVertexIdMask
```

<a id="sym-361982"></a>

## UnpackParticleVertexPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 47 · function

```
float2 UnpackParticleVertexPosition(uint InterpIdx)
```

AST · строки 47–52

```
49 Объявляет — uint SliceVertexPositionIndex = UnpackParticleVertexId(InterpIdx) * SLICEVERTEXDATA_STRIDE + SLICEVERTEXDATA_POSITION_OFFSET;
51 Возвращает float2(NiagaraRibbonVFLooseParameters.SliceVertexData[SliceVertexPositionIndex], NiagaraRibbonVFLooseParameters.SliceVertexData[SliceVertexPositionIndex + 1])
```

<a id="sym-361983"></a>

## UnpackParticleVertexNormal

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 54 · function

```
float2 UnpackParticleVertexNormal(uint InterpIdx)
```

AST · строки 54–59

```
56 Объявляет — uint SliceVertexNormalIndex = UnpackParticleVertexId(InterpIdx) * SLICEVERTEXDATA_STRIDE + SLICEVERTEXDATA_NORMAL_OFFSET;
58 Возвращает float2(NiagaraRibbonVFLooseParameters.SliceVertexData[SliceVertexNormalIndex], NiagaraRibbonVFLooseParameters.SliceVertexData[SliceVertexNormalIndex + 1])
```

<a id="sym-361984"></a>

## UnpackParticleVertexTextureV

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 61 · function

```
float UnpackParticleVertexTextureV(uint InterpIdx)
```

AST · строки 61–64

```
63 Возвращает NiagaraRibbonVFLooseParameters.SliceVertexData[UnpackParticleVertexId(InterpIdx) * SLICEVERTEXDATA_STRIDE + SLICEVERTEXDATA_TEXTUREV_OFFSET]
```

<a id="sym-361985"></a>

## TransformPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 66 · function

```
FLWCVector3 TransformPosition(FLWCMatrix LocalToWorld,float3 InPosition)
```

AST · строки 66–76

```
68 Если (NiagaraRibbonVF.bLocalSpace)
70   Возвращает LWCMultiply(InPosition, LocalToWorld)
72 Иначе
74   Возвращает MakeLWCVector3(NiagaraRibbonVF.SystemLWCTile, InPosition)
```

<a id="sym-361986"></a>

## TransformVector

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 78 · function

```
float3 TransformVector(FLWCMatrix LocalToWorld,float3 InvScale,float3 InVector)
```

AST · строки 78–88

```
80 Если (NiagaraRibbonVF.bLocalSpace)
82   Возвращает RotateLocalToWorld(InVector, LWCToFloat3x3(LocalToWorld), InvScale)
84 Иначе
86   Возвращает InVector
```

<a id="sym-361987"></a>

## CubicInterp

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 90 · function

```
float3 CubicInterp(float3 P0,float3 T0,float3 P1,float3 T1,float A,float TS)
```

AST · строки 90–95

```
92 Объявляет — const float A2 = A * A;
93 Объявляет — const float A3 = A2 * A;
94 Возвращает (((2*A3)-(3*A2)+1) * P0) + (TS * (A3-(2*A2)+A) * T0) + (TS * (A3-A2) * T1) + (((-2*A3)+(3*A2)) * P1)
```

<a id="sym-361988"></a>

## GetPrimitiveData

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 203 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 203–206

```
205 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-361989"></a>

## UVIndexUseZW

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 256 · function

```
bool UVIndexUseZW(int UVIndex)
```

AST · строки 256–259

```
258 Возвращает (UVIndex % 2) != 0
```

<a id="sym-361990"></a>

## GetUV

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 261 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex)
```

AST · строки 261–265

```
263 Объявляет — float4 UVVector = Interpolants.TexCoords[UVIndex / 2];
264 Возвращает UVIndexUseZW(UVIndex) ? UVVector.zw : UVVector.xy
```

<a id="sym-361991"></a>

## SetUV

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 267 · function

```
void SetUV(inout FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex,float2 InValue)
```

AST с фрагментами · строки 267–278

```
269 Вложенное определение — FLATTEN
274 Операция — else { Interpolants.TexCoords[UVIndex / 2].xy = InValue; }
```

<a id="sym-361992"></a>

## GetInterpCount

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 282 · function

```
uint GetInterpCount()
```

AST с фрагментами · строки 282–293

```
284 Объявляет — BRANCH if (NiagaraRibbonVFLooseParameters.IndirectDrawOutputOffset != -1)
287 Возвращает NiagaraRibbonVFLooseParameters.IndirectDrawOutput[NiagaraRibbonVFLooseParameters.IndirectDrawOutputOffset + INDEX_GEN_NUM_SUB_SEGMENTS_OFFSET]
289 Операция — else { return NiagaraRibbonVF.InterpCount; }
```

<a id="sym-361993"></a>

## GetOneOverInterpCount

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 295 · function

```
float GetOneOverInterpCount()
```

AST с фрагментами · строки 295–306

```
297 Объявляет — BRANCH if (NiagaraRibbonVFLooseParameters.IndirectDrawOutputOffset != -1)
300 Возвращает asfloat(NiagaraRibbonVFLooseParameters.IndirectDrawOutput[NiagaraRibbonVFLooseParameters.IndirectDrawOutputOffset + INDEX_GEN_ONE_OVER_NUM_SUB_SEGMENTS_OFFSET])
302 Операция — else { return NiagaraRibbonVF.OneOverInterpCount; }
```

<a id="sym-361994"></a>

## GetInterpVtxAndRibbonDataData

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 308 · function

```
void GetInterpVtxAndRibbonDataData(FVertexFactoryInput Input,out FInterpVtxData InterpVtxData,out FSegmentData SegmentData)
```

AST · строки 308–340

```
311 Записывает в InterpVtxData.RawParticleId0 значение UnpackParticleId(Input.InterpVtxId)
312 Записывает в InterpVtxData.ParticleId0 значение NiagaraRibbonVFLooseParameters.SortedIndices[InterpVtxData.RawParticleId0]
315 Объявляет — const uint RibbonIndex = NiagaraRibbonVF.ShouldUseMultiRibbon == 1 ? NiagaraRibbonVFLooseParameters.MultiRibbonIndices[InterpVtxData.RawParticleId0] : 0;
316 Объявляет — const uint RibbonBufferIndex = RibbonIndex * 8;
318 Записывает в SegmentData.UV0Scale значение float2(asfloat(NiagaraRibbonVFLooseParameters.PackedPerRibbonDataByIndex[RibbonBufferIndex + 0]), NiagaraRibbonVF.PackedVData.x)
319 Записывает в SegmentData.UV0Offset значение float2(asfloat(NiagaraRibbonVFLooseParameters.PackedPerRibbonDataByIndex[RibbonBufferIndex + 1]), NiagaraRibbonVF.PackedVData.y)
320 Записывает в SegmentData.U0DistributionScaler значение asfloat(NiagaraRibbonVFLooseParameters.PackedPerRibbonDataByIndex[RibbonBufferIndex + 2])
322 Записывает в SegmentData.UV1Scale значение float2(asfloat(NiagaraRibbonVFLooseParameters.PackedPerRibbonDataByIndex[RibbonBufferIndex + 3]), NiagaraRibbonVF.PackedVData.z)
323 Записывает в SegmentData.UV1Offset значение float2(asfloat(NiagaraRibbonVFLooseParameters.PackedPerRibbonDataByIndex[RibbonBufferIndex + 4]), NiagaraRibbonVF.PackedVData.w)
324 Записывает в SegmentData.U1DistributionScaler значение asfloat(NiagaraRibbonVFLooseParameters.PackedPerRibbonDataByIndex[RibbonBufferIndex + 5])
326 Записывает в SegmentData.StartParticleId значение NiagaraRibbonVFLooseParameters.PackedPerRibbonDataByIndex[RibbonBufferIndex + 6]
327 Записывает в SegmentData.LastParticleId значение NiagaraRibbonVFLooseParameters.PackedPerRibbonDataByIndex[RibbonBufferIndex + 7]
330 Записывает в InterpVtxData.RawParticleId1 значение min(InterpVtxData.RawParticleId0 + 1, SegmentData.LastParticleId)
331 Записывает в InterpVtxData.ParticleId1 значение NiagaraRibbonVFLooseParameters.SortedIndices[InterpVtxData.RawParticleId1]
333 Ветка препроцессора — #if USE_PARTICLE_INTERPOLATION
335   Записывает в InterpVtxData.Alpha значение float(UnpackInterpSlice(Input.InterpVtxId)) * GetOneOverInterpCount()
337   Ветка препроцессора — #else
338     Записывает в InterpVtxData.Alpha значение 0
```

<a id="sym-361995"></a>

## GetMaterialPixelParameters

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 343 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 343–409

```
346 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
348 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
349   Объявляет — UNROLL for (int CoordinateIndex = 0;
350   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
350   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
352   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
356 Записывает в Result.VertexColor значение 1
358 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
359   Записывает в Result.Particle.Color значение Interpolants.Color
362 Объявляет — half3 TangentToWorld0 = Interpolants.TangentToWorld0.xyz;
363 Объявляет — half4 TangentToWorld2 = Interpolants.TangentToWorld2;
364 Записывает в Result.TangentToWorld значение AssembleTangentToWorld( TangentToWorld0, TangentToWorld2 )
365 Записывает в Result.UnMirrored значение 1
367 Записывает в Result.TwoSidedSign значение 1
369 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK != 0)
370   Записывает в Result.Particle.DynamicParameterValidMask значение NiagaraRibbonVF.MaterialParamValidMask
372 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
373   Записывает в Result.Particle.DynamicParameter значение Interpolants.DynamicParameter
375 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
376   Записывает в Result.Particle.DynamicParameter1 значение Interpolants.DynamicParameter1
378 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
379   Записывает в Result.Particle.DynamicParameter2 значение Interpolants.DynamicParameter2
381 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
382   Записывает в Result.Particle.DynamicParameter3 значение Interpolants.DynamicParameter3
385 Ветка препроцессора — #if USE_PARTICLE_POSITION
386   Записывает в Result.Particle.TranslatedWorldPositionAndSize значение Interpolants.TranslatedWorldPositionAndSize
387   Записывает в Result.Particle.PrevTranslatedWorldPositionAndSize значение Result.Particle.TranslatedWorldPositionAndSize
390 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
391   Записывает в Result.Particle.Velocity значение Interpolants.ParticleVelocity
394 Ветка препроцессора — #if USE_PARTICLE_TIME
395   Записывает в Result.Particle.RelativeTime значение Interpolants.RelativeTime
398 Ветка препроцессора — #if USE_PARTICLE_SIZE
399   Записывает в Result.Particle.Size значение Interpolants.ParticleSize
402 Ветка препроцессора — #if USE_PARTICLE_RANDOM
403   Записывает в Result.Particle.Random значение Interpolants.ParticleRandom
404   Ветка препроцессора — #else
405     Записывает в Result.Particle.Random значение 0.0f
408 Возвращает Result
```

<a id="sym-361996"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 411 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0363.md#sym-362010)

<a id="sym-361997"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 412 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0363.md#sym-362008)

<a id="sym-361998"></a>

## GetMaterialVertexParameters

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 415 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 415–495

```
422 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
423 Записывает в Result.SceneData значение Intermediates.SceneData
425 Записывает в Result.WorldPosition значение WorldPosition
426 Если (bIsPreviousFrame)
428   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
430 Иначе
432   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
434 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
436 Записывает в Result.VertexColor значение Intermediates.Color
437 Записывает в Result.TangentToWorld значение mul(TangentToLocal, GetLocalToWorld3x3())
438 Записывает в Result.Particle.Color значение Intermediates.Color
439 Записывает в Result.PreSkinnedPosition значение LWCToFloat(Intermediates.Current.Position)
440 Записывает в Result.PreSkinnedNormal значение TangentToLocal[2].xyz
442 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK != 0)
443   Записывает в Result.Particle.DynamicParameterValidMask значение NiagaraRibbonVF.MaterialParamValidMask
445 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
446   Записывает в Result.Particle.DynamicParameter значение Intermediates.DynamicParameter
448 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
449   Записывает в Result.Particle.DynamicParameter1 значение Intermediates.DynamicParameter1
451 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
452   Записывает в Result.Particle.DynamicParameter2 значение Intermediates.DynamicParameter2
454 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
455   Записывает в Result.Particle.DynamicParameter3 значение Intermediates.DynamicParameter3
458 Ветка препроцессора — #if USE_PARTICLE_POSITION
459   Записывает в Result.Particle.TranslatedWorldPositionAndSize значение Intermediates.TranslatedWorldPositionAndSize
460   Записывает в Result.Particle.PrevTranslatedWorldPositionAndSize значение Result.Particle.TranslatedWorldPositionAndSize
463 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
464   Записывает в Result.Particle.Velocity значение Intermediates.ParticleVelocity
467 Ветка препроцессора — #if USE_PARTICLE_TIME
468   Записывает в Result.Particle.RelativeTime значение Intermediates.RelativeTime
471 Ветка препроцессора — #if USE_PARTICLE_SIZE
472   Записывает в Result.Particle.Size значение Intermediates.ParticleSize
475 Ветка препроцессора — #if USE_PARTICLE_RANDOM
476   Записывает в Result.Particle.Random значение Intermediates.ParticleRandom
478 Записывает в Result.PrevFrameLocalToWorld значение GetPrimitiveDataFromUniformBuffer().PreviousLocalToWorld
480 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
481   Записывает в Result.TexCoords[0] значение Intermediates.TexCoord.xy
482   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1
483     Записывает в Result.TexCoords[1] значение Intermediates.TexCoord.zw
487 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
489 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
491   Вызывает EvaluateVertexMaterialAttributes(Result)
494 Возвращает Result
```

<a id="sym-361999"></a>

## SafeNormalize

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 497 · function

```
float3 SafeNormalize(float3 V,float3 Default)
```

AST · строки 497–505

```
499 Объявляет — const float len2 = dot(V, V);
500 Если ( len2 > 0.0f )
502   Возвращает V * rsqrt(len2)
504 Возвращает Default
```

<a id="sym-362000"></a>

## GetDirectionAndMagnitude

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 507 · function

```
float4 GetDirectionAndMagnitude(float3 V)
```

AST · строки 507–517

```
509 Объявляет — const float MagSquared = dot(V, V);
510 Если (MagSquared > 0)
512   Объявляет — const float MagScale = rsqrt(MagSquared);
513   Возвращает float4(MagScale * V, rcp(MagScale))
516 Возвращает float4(0.0f, 0.0f, 0.0f, 0.0f)
```

