# Записи 1104001–1105000

[По модулям](README.md) · [Предыдущий том](symbols-1104.md) · [Следующий том](symbols-1106.md)

<a id="sym-1104001"></a>

## FMeshSectionSettingsLayout::OnSectionCastShadowChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2499 · function

```
void FMeshSectionSettingsLayout::OnSectionCastShadowChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 2499–2519

```
2501 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2503 Объявляет — FText TransactionTest = LOCTEXT("StaticMeshEditorSetShadowCastingSectionFlag", "Staticmesh editor: Set Shadow Casting For section");
2504 Если (NewState == ECheckBoxState::Unchecked)
2506   Записывает в TransactionTest значение LOCTEXT("StaticMeshEditorClearShadowCastingSectionFlag", "Staticmesh editor: Clear Shadow Casting For section")
2508 Объявляет — FScopedTransaction Transaction(TransactionTest);
2510 Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetSectionInfoMapName());
2512 Вызывает StaticMesh.PreEditChange(Property)
2513 Вызывает StaticMesh.Modify()
2515 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2516 Записывает в Info.bCastShadow значение (NewState == ECheckBoxState::Checked) ? true : false
2517 Вызывает StaticMesh.GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2518 Вызывает CallPostEditChange()
```

<a id="sym-1104002"></a>

## FMeshSectionSettingsLayout::SectionCollisionEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2521 · function

```
bool FMeshSectionSettingsLayout::SectionCollisionEnabled() const
```

AST · строки 2521–2526

```
2523 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2525 Возвращает (StaticMesh.LODForCollision == LODIndex)
```

<a id="sym-1104003"></a>

## FMeshSectionSettingsLayout::GetCollisionEnabledToolTip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2528 · function

```
FText FMeshSectionSettingsLayout::GetCollisionEnabledToolTip() const
```

AST · строки 2528–2542

```
2530 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2533 Если (StaticMesh.LODForCollision != LODIndex)
2535   Возвращает LOCTEXT("EnableCollisionToolTipDisabled", "This LOD is not used for collision, see the LODForCollision setting.")
2538 Иначе
2540   Возвращает LOCTEXT("EnableCollisionToolTipEnabled", "Controls whether this section ever has per-poly collision. Disabling this where possible will lower memory usage for this mesh.")
```

<a id="sym-1104004"></a>

## FMeshSectionSettingsLayout::DoesSectionCollide

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2544 · function

```
ECheckBoxState FMeshSectionSettingsLayout::DoesSectionCollide(int32 SectionIndex) const
```

AST · строки 2544–2549

```
2546 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2547 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2548 Возвращает Info.bEnableCollision ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1104005"></a>

## FMeshSectionSettingsLayout::OnSectionCollisionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2551 · function

```
void FMeshSectionSettingsLayout::OnSectionCollisionChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 2551–2571

```
2553 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2555 Объявляет — FText TransactionTest = LOCTEXT("StaticMeshEditorSetCollisionSectionFlag", "Staticmesh editor: Set Collision For section");
2556 Если (NewState == ECheckBoxState::Unchecked)
2558   Записывает в TransactionTest значение LOCTEXT("StaticMeshEditorClearCollisionSectionFlag", "Staticmesh editor: Clear Collision For section")
2560 Объявляет — FScopedTransaction Transaction(TransactionTest);
2562 Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetSectionInfoMapName());
2564 Вызывает StaticMesh.PreEditChange(Property)
2565 Вызывает StaticMesh.Modify()
2567 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2568 Записывает в Info.bEnableCollision значение (NewState == ECheckBoxState::Checked) ? true : false
2569 Вызывает StaticMesh.GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2570 Вызывает CallPostEditChange()
```

<a id="sym-1104006"></a>

## FMeshSectionSettingsLayout::IsSectionHighlighted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2573 · function

```
ECheckBoxState FMeshSectionSettingsLayout::IsSectionHighlighted(int32 SectionIndex) const
```

AST · строки 2573–2582

```
2575 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
2576 Объявляет — UStaticMeshComponent* Component = StaticMeshEditor.GetStaticMeshComponent();
2577 Если (Component)
2579   Записывает в State значение Component->SelectedEditorSection == SectionIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2581 Возвращает State
```

<a id="sym-1104007"></a>

## FMeshSectionSettingsLayout::OnSectionHighlightedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2584 · function

```
void FMeshSectionSettingsLayout::OnSectionHighlightedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 2584–2607

```
2586 Объявляет — UStaticMeshComponent* Component = StaticMeshEditor.GetStaticMeshComponent();
2587 Если (Component)
2589   Если (NewState == ECheckBoxState::Checked)
2591     Записывает в Component->SelectedEditorSection значение SectionIndex
2592     Если (Component->SectionIndexPreview != SectionIndex)
2595       Вызывает Component->SetSectionPreview(INDEX_NONE)
2597     Вызывает Component->SetMaterialPreview(INDEX_NONE)
2598     Записывает в Component->SelectedEditorMaterial значение INDEX_NONE
2600   Иначе
2600     Если (NewState == ECheckBoxState::Unchecked)
2602       Записывает в Component->SelectedEditorSection значение INDEX_NONE
2604   Вызывает Component->MarkRenderStateDirty()
2605   Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104008"></a>

## FMeshSectionSettingsLayout::IsSectionIsolatedEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2609 · function

```
ECheckBoxState FMeshSectionSettingsLayout::IsSectionIsolatedEnabled(int32 SectionIndex) const
```

AST · строки 2609–2618

```
2611 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
2612 Объявляет — const UStaticMeshComponent* Component = StaticMeshEditor.GetStaticMeshComponent();
2613 Если (Component)
2615   Записывает в State значение Component->SectionIndexPreview == SectionIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2617 Возвращает State
```

<a id="sym-1104009"></a>

## FMeshSectionSettingsLayout::OnSectionIsolatedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2620 · function

```
void FMeshSectionSettingsLayout::OnSectionIsolatedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 2620–2642

```
2622 Объявляет — UStaticMeshComponent* Component = StaticMeshEditor.GetStaticMeshComponent();
2623 Если (Component)
2625   Если (NewState == ECheckBoxState::Checked)
2627     Вызывает Component->SetSectionPreview(SectionIndex)
2628     Если (Component->SelectedEditorSection != SectionIndex)
2630       Записывает в Component->SelectedEditorSection значение INDEX_NONE
2632     Вызывает Component->SetMaterialPreview(INDEX_NONE)
2633     Записывает в Component->SelectedEditorMaterial значение INDEX_NONE
2635   Иначе
2635     Если (NewState == ECheckBoxState::Unchecked)
2637       Вызывает Component->SetSectionPreview(INDEX_NONE)
2639   Вызывает Component->MarkRenderStateDirty()
2640   Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104010"></a>

## FMeshSectionSettingsLayout::CallPostEditChange

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2644 · function

```
void FMeshSectionSettingsLayout::CallPostEditChange(FProperty * PropertyChanged)
```

AST · строки 2644–2662

```
2646 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2647 Если ( PropertyChanged )
2649   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(PropertyChanged);
2650   Вызывает StaticMesh.PostEditChangeProperty(PropertyUpdateStruct)
2652 Иначе
2654   Вызывает StaticMesh.Modify()
2655   Вызывает StaticMesh.PostEditChange()
2657 Если (StaticMesh.GetBodySetup())
2659   Вызывает StaticMesh.GetBodySetup()->CreatePhysicsMeshes()
2661 Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104011"></a>

## FMeshSectionSettingsLayout::SetCurrentLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2664 · function

```
void FMeshSectionSettingsLayout::SetCurrentLOD(int32 NewLodIndex)
```

AST · строки 2664–2684

```
2666 Если (StaticMeshEditor.GetStaticMeshComponent() == nullptr || LodCategoriesPtr == nullptr)
2668   Завершает вызов без значения
2670 Объявляет — int32 CurrentDisplayLOD = StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel;
2671 Объявляет — int32 RealCurrentDisplayLOD = CurrentDisplayLOD == 0 ? 0 : CurrentDisplayLOD - 1;
2672 Объявляет — int32 RealNewLOD = NewLodIndex == 0 ? 0 : NewLodIndex - 1;
2674 Если (CurrentDisplayLOD == NewLodIndex || !LodCategoriesPtr->IsValidIndex(RealCurrentDisplayLOD) || !LodCategoriesPtr->IsValidIndex(RealNewLOD))
2676   Завершает вызов без значения
2679 Вызывает StaticMeshEditor.GetStaticMeshComponent()->SetForcedLodModel(NewLodIndex)
2682 Вызывает StaticMeshEditor.GetStaticMeshComponent()->SetSectionPreview(INDEX_NONE)
2683 Записывает в StaticMeshEditor.GetStaticMeshComponent()->SelectedEditorSection значение INDEX_NONE
```

<a id="sym-1104012"></a>

## FMeshSectionSettingsLayout::UpdateLODCategoryVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2686 · function

```
void FMeshSectionSettingsLayout::UpdateLODCategoryVisibility()
```

AST · строки 2686–2715

```
2688 Если (StaticMeshEditor.GetCustomData(CustomDataKey_LODEditMode) > 0)
2691   Завершает вызов без значения
2693 Объявляет — bool bAutoLod = false;
2694 Если (StaticMeshEditor.GetStaticMeshComponent() != nullptr)
2696   Записывает в bAutoLod значение StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel == 0
2698 Объявляет — int32 CurrentDisplayLOD = bAutoLod ? 0 : StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel - 1;
2700 Если (LodCategoriesPtr != nullptr && LodCategoriesPtr->IsValidIndex(CurrentDisplayLOD) && StaticMeshEditor.GetStaticMesh())
2702   Объявляет — int32 StaticMeshLodNumber = StaticMeshEditor.GetStaticMesh()->GetNumLODs();
2703   Цикл — for (int32 LodCategoryIndex = 0; LodCategoryIndex < StaticMeshLodNumber; ++LodCategoryIndex)
2705     Если (!LodCategoriesPtr->IsValidIndex(LodCategoryIndex))
2707       Выходит из ближайшего цикла или switch — break;
2709     Вызывает (*LodCategoriesPtr)[LodCategoryIndex]->SetCategoryVisibility(CurrentDisplayLOD == LodCategoryIndex)
2712   Вызывает StaticMeshEditor.GetStaticMeshComponent()->SetSectionPreview(INDEX_NONE)
2713   Записывает в StaticMeshEditor.GetStaticMeshComponent()->SelectedEditorSection значение INDEX_NONE
```

<a id="sym-1104013"></a>

## FMeshMaterialsLayout::~FMeshMaterialsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2721 · function

```
FMeshMaterialsLayout::~FMeshMaterialsLayout()
```

AST · строки 2721–2723

```
2722 Пустое тело функции.
```

<a id="sym-1104014"></a>

## FMeshMaterialsLayout::GetStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2725 · function

```
UStaticMesh & FMeshMaterialsLayout::GetStaticMesh() const
```

Границы Ctags · строки 2725–2730

```
2727 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
2728 Вызывает check(StaticMesh)
2729 Возвращает *StaticMesh
```

<a id="sym-1104015"></a>

## FMeshMaterialsLayout::AddToCategory

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2732 · function

```
void FMeshMaterialsLayout::AddToCategory(IDetailCategoryBuilder & CategoryBuilder,const TArray<FAssetData> & AssetDataArray)
```

AST · строки 2732–2801

```
2734 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("AddLODLevelCategories_MaterialArrayOperationAdd", "Add Material Slot")) .RowTag("MaterialSlots") .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FMeshMaterialsLayout::OnCopyMaterialList), FCanExecuteAction::CreateSP(this, &FMeshMaterialsLayout::OnCanCopyMaterialList))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FMeshMaterialsLayout::OnPasteMaterialList))) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AddLODLevelCategories_MaterialArrayOperations", "Material Slots")) ] .ValueContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FMeshMaterialsLayout::GetMaterialArrayText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .Text(LOCTEXT("AddLODLevelCategories_MaterialArrayOpAdd", "Add Material Slot")) .ToolTipText(LOCTEXT("AddLODLevelCategories_MaterialArrayOpAdd_Tooltip", "Add Material Slot at the end of the Material slot array. Those Material slots can be used to override a LODs section, (not the base LOD)")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .OnClicked(this, &FMeshMaterialsLayout::AddMaterialSlot) .IsEnabled(true) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
2787 Объявляет — FMaterialListDelegates MaterialListDelegates;
2788 Вызывает MaterialListDelegates.OnGetMaterials.BindSP(this, &FMeshMaterialsLayout::GetMaterials)
2789 Вызывает MaterialListDelegates.OnMaterialChanged.BindSP(this, &FMeshMaterialsLayout::OnMaterialChanged)
2790 Вызывает MaterialListDelegates.OnGenerateCustomMaterialWidgets.BindSP(this, &FMeshMaterialsLayout::OnGenerateWidgetsForMaterial)
2791 Вызывает MaterialListDelegates.OnGenerateCustomNameWidgets.BindSP(this, &FMeshMaterialsLayout::OnGenerateNameWidgetsForMaterial)
2792 Вызывает MaterialListDelegates.OnGenerateExtraBottomWidget.BindSP(this, &FMeshMaterialsLayout::OnGenerateMaterialListExtraBottomWidget)
2793 Вызывает MaterialListDelegates.OnMaterialListDirty.BindSP(this, &FMeshMaterialsLayout::OnMaterialListDirty)
2794 Вызывает MaterialListDelegates.OnResetMaterialToDefaultClicked.BindSP(this, &FMeshMaterialsLayout::OnResetMaterialToDefaultClicked)
2796 Вызывает MaterialListDelegates.OnCopyMaterialItem.BindSP(this, &FMeshMaterialsLayout::OnCopyMaterialItem)
2797 Вызывает MaterialListDelegates.OnCanCopyMaterialItem.BindSP(this, &FMeshMaterialsLayout::OnCanCopyMaterialItem)
2798 Вызывает MaterialListDelegates.OnPasteMaterialItem.BindSP(this, &FMeshMaterialsLayout::OnPasteMaterialItem)
2800 Вызывает CategoryBuilder.AddCustomBuilder(MakeShareable(new FMaterialList(CategoryBuilder.GetParentLayout(), MaterialListDelegates, AssetDataArray, false, true)))
```

<a id="sym-1104016"></a>

## FMeshMaterialsLayout::OnCopyMaterialList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2803 · function

```
void FMeshMaterialsLayout::OnCopyMaterialList()
```

AST · строки 2803–2821

```
2805 Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetStaticMaterialsName());
2806 Вызывает check(Property != nullptr)
2808 Объявляет — auto JsonValue = FJsonObjectConverter::UPropertyToJsonValue(Property, &GetStaticMesh().GetStaticMaterials(), 0, 0);
2810 Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
2811 Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
2813 Объявляет — FString CopyStr;
2814 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
2815 Вызывает FJsonSerializer::Serialize(JsonValue.ToSharedRef(), TEXT(""), Writer)
2817 Если (!CopyStr.IsEmpty())
2819   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1104017"></a>

## FMeshMaterialsLayout::OnCanCopyMaterialList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2823 · function

```
bool FMeshMaterialsLayout::OnCanCopyMaterialList() const
```

AST · строки 2823–2826

```
2825 Возвращает GetStaticMesh().GetStaticMaterials().Num() > 0
```

<a id="sym-1104018"></a>

## FMeshMaterialsLayout::OnPasteMaterialList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2828 · function

```
void FMeshMaterialsLayout::OnPasteMaterialList()
```

AST · строки 2828–2860

```
2830 Объявляет — FString PastedText;
2831 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2833 Объявляет — TSharedPtr<FJsonValue> RootJsonValue;
2834 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2835 Вызывает FJsonSerializer::Deserialize(Reader, RootJsonValue)
2837 Если (RootJsonValue.IsValid())
2839   Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetStaticMaterialsName());
2840   Вызывает check(Property != nullptr)
2842   Вызывает GetStaticMesh().PreEditChange(Property)
2843   Объявляет — FScopedTransaction Transaction(LOCTEXT("StaticMeshToolChangedPasteMaterialList", "Staticmesh editor: Pasted material list"));
2844   Вызывает GetStaticMesh().Modify()
2846   Объявляет — TArray<FStaticMaterial> TempMaterials;
2847   Вызывает FJsonObjectConverter::JsonValueToUProperty(RootJsonValue, Property, &TempMaterials, 0, 0)
2849   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < TempMaterials.Num(); ++MaterialIndex)
2851     Если (GetStaticMesh().GetStaticMaterials().IsValidIndex(MaterialIndex))
2853       Записывает в GetStaticMesh().GetStaticMaterials()[MaterialIndex].MaterialInterface значение TempMaterials[MaterialIndex].MaterialInterface
2854       Записывает в GetStaticMesh().GetStaticMaterials()[MaterialIndex].OverlayMaterialInterface значение TempMaterials[MaterialIndex].OverlayMaterialInterface
2858   Вызывает CallPostEditChange(Property)
```

<a id="sym-1104019"></a>

## FMeshMaterialsLayout::OnCopyMaterialItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2862 · function

```
void FMeshMaterialsLayout::OnCopyMaterialItem(int32 CurrentSlot)
```

AST · строки 2862–2884

```
2864 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
2866 Если (GetStaticMesh().GetStaticMaterials().IsValidIndex(CurrentSlot))
2868   Объявляет — const FStaticMaterial &Material = GetStaticMesh().GetStaticMaterials()[CurrentSlot];
2870   Вызывает FJsonObjectConverter::UStructToJsonObject(FStaticMaterial::StaticStruct(), &Material, RootJsonObject, 0, 0)
2873 Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
2874 Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
2876 Объявляет — FString CopyStr;
2877 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
2878 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
2880 Если (!CopyStr.IsEmpty())
2882   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1104020"></a>

## FMeshMaterialsLayout::OnCanCopyMaterialItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2886 · function

```
bool FMeshMaterialsLayout::OnCanCopyMaterialItem(int32 CurrentSlot) const
```

AST · строки 2886–2889

```
2888 Возвращает GetStaticMesh().GetStaticMaterials().IsValidIndex(CurrentSlot)
```

<a id="sym-1104021"></a>

## FMeshMaterialsLayout::OnPasteMaterialItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2891 · function

```
void FMeshMaterialsLayout::OnPasteMaterialItem(int32 CurrentSlot)
```

AST · строки 2891–2920

```
2893 Объявляет — FString PastedText;
2894 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2896 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
2897 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2898 Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
2900 Если (RootJsonObject.IsValid())
2902   Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetStaticMaterialsName());
2903   Вызывает check(Property != nullptr)
2905   Вызывает GetStaticMesh().PreEditChange(Property)
2907   Объявляет — FScopedTransaction Transaction(LOCTEXT("StaticMeshToolChangedPasteMaterialItem", "Staticmesh editor: Pasted material item"));
2908   Вызывает GetStaticMesh().Modify()
2910   Если (GetStaticMesh().GetStaticMaterials().IsValidIndex(CurrentSlot))
2912     Объявляет — FStaticMaterial TmpStaticMaterial;
2913     Вызывает FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), FStaticMaterial::StaticStruct(), &TmpStaticMaterial, 0, 0)
2914     Записывает в GetStaticMesh().GetStaticMaterials()[CurrentSlot].MaterialInterface значение TmpStaticMaterial.MaterialInterface
2915     Записывает в GetStaticMesh().GetStaticMaterials()[CurrentSlot].OverlayMaterialInterface значение TmpStaticMaterial.OverlayMaterialInterface
2918   Вызывает CallPostEditChange(Property)
```

<a id="sym-1104022"></a>

## FMeshMaterialsLayout::AddMaterialSlot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2922 · function

```
FReply FMeshMaterialsLayout::AddMaterialSlot()
```

AST · строки 2922–2933

```
2924 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2926 Объявляет — FScopedTransaction Transaction(LOCTEXT("FMeshMaterialsLayout_AddMaterialSlot", "Staticmesh editor: Add material slot"));
2927 Вызывает StaticMesh.Modify()
2928 Вызывает StaticMesh.GetStaticMaterials().Add(FStaticMaterial())
2930 Вызывает StaticMesh.PostEditChange()
2932 Возвращает FReply::Handled()
```

<a id="sym-1104023"></a>

## FMeshMaterialsLayout::GetMaterialArrayText

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2935 · function

```
FText FMeshMaterialsLayout::GetMaterialArrayText() const
```

AST · строки 2935–2944

```
2937 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2939 Объявляет — FString MaterialArrayText = TEXT(" Material Slots");
2940 Объявляет — int32 SlotNumber = 0;
2941 Записывает в SlotNumber значение StaticMesh.GetStaticMaterials().Num()
2942 Записывает в MaterialArrayText значение FString::FromInt(SlotNumber) + MaterialArrayText
2943 Возвращает FText::FromString(MaterialArrayText)
```

<a id="sym-1104024"></a>

## FMeshMaterialsLayout::GetMaterials

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2946 · function

```
void FMeshMaterialsLayout::GetMaterials(IMaterialListBuilder & ListBuilder)
```

AST · строки 2946–2958

```
2948 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2949 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < StaticMesh.GetStaticMaterials().Num(); ++MaterialIndex)
2951   Объявляет — UMaterialInterface* Material = StaticMesh.GetMaterial(MaterialIndex);
2952   Если (Material == NULL)
2954     Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
2956   Вызывает ListBuilder.AddMaterial(MaterialIndex, Material, /*bCanBeReplaced=*/ true)
```

<a id="sym-1104025"></a>

## FMeshMaterialsLayout::OnMaterialChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2960 · function

```
void FMeshMaterialsLayout::OnMaterialChanged(UMaterialInterface * NewMaterial,UMaterialInterface * PrevMaterial,int32 MaterialIndex,bool bReplaceAll)
```

AST · строки 2960–2965

```
2962 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2963 Вызывает StaticMesh.SetMaterial(MaterialIndex, NewMaterial)
2964 Вызывает StaticMeshEditor.RefreshTool()
```

<a id="sym-1104026"></a>

## FMeshMaterialsLayout::OnGenerateWidgetsForMaterial

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2967 · function

```
TSharedRef<SWidget> FMeshMaterialsLayout::OnGenerateWidgetsForMaterial(UMaterialInterface * Material,int32 SlotIndex)
```

AST · строки 2967–3004

```
2969 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2970 Объявляет — bool bMaterialIsUsed = false;
2971 Если (MaterialUsedMap.Contains(SlotIndex))
2973   Записывает в bMaterialIsUsed значение MaterialUsedMap.Find(SlotIndex)->Num() > 0
2976 Возвращает SNew(SMaterialSlotWidget, SlotIndex, bMaterialIsUsed) .MaterialName(this, &FMeshMaterialsLayout::GetMaterialNameText, SlotIndex) .OnMaterialNameCommitted(this, &FMeshMaterialsLayout::OnMaterialNameCommitted, SlotIndex) .CanDeleteMaterialSlot(this, &FMeshMaterialsLayout::CanDeleteMaterialSlot, SlotIndex) .OnDeleteMaterialSlot(this, &FMeshMaterialsLayout::OnDeleteMaterialSlot, SlotIndex) .ToolTipText(this, &FMeshMaterialsLayout::GetOriginalImportMaterialNameText, SlotIndex)
2984 Ветка препроцессора — #if 0 // HACK!!! Temporary disabled
2985   Операция — +SVerticalBox::Slot() .AutoHeight() .Padding(0,2,0,0) [ SNew(SCheckBox) .Visibility(this, &FMeshMaterialsLayout::GetOverrideUVDensityVisibililty) .IsChecked(this, &FMeshMaterialsLayout::IsUVDensityOverridden, SlotIndex) .OnCheckStateChanged(this, &FMeshMaterialsLayout::OnOverrideUVDensityChanged, SlotIndex) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("OverrideUVDensity", "Override UV Density")) ] ] + GetUVDensitySlot(SlotIndex, 0) + GetUVDensitySlot(SlotIndex, 1) + GetUVDensitySlot(SlotIndex, 2) + GetUVDensitySlot(SlotIndex, 3)
```

<a id="sym-1104027"></a>

## FMeshMaterialsLayout::OnGenerateNameWidgetsForMaterial

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3006 · function

```
TSharedRef<SWidget> FMeshMaterialsLayout::OnGenerateNameWidgetsForMaterial(UMaterialInterface * Material,int32 SlotIndex)
```

AST · строки 3006–3038

```
3008 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &FMeshMaterialsLayout::IsMaterialHighlighted, SlotIndex) .OnCheckStateChanged(this, &FMeshMaterialsLayout::OnMaterialHighlightedChanged, SlotIndex) .ToolTipText(LOCTEXT("Highlight_CustomMaterialName_ToolTip", "Highlights this material in the viewport")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) .Text(LOCTEXT("Highlight", "Highlight")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 0) [ SNew(SCheckBox) .IsChecked(this, &FMeshMaterialsLayout::IsMaterialIsolatedEnabled, SlotIndex) .OnCheckStateChanged(this, &FMeshMaterialsLayout::OnMaterialIsolatedChanged, SlotIndex) .ToolTipText(LOCTEXT("Isolate_CustomMaterialName_ToolTip", "Isolates this material in the viewport")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) .Text(LOCTEXT("Isolate", "Isolate")) ] ]
```

<a id="sym-1104028"></a>

## FMeshMaterialsLayout::OnGenerateMaterialListExtraBottomWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3040 · function

```
TSharedRef<SWidget> FMeshMaterialsLayout::OnGenerateMaterialListExtraBottomWidget(UMaterialInterface * Material,int32 SlotIndex)
```

AST · строки 3040–3101

```
3042 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3043 Если (!StaticMesh.GetStaticMaterials().IsValidIndex(SlotIndex))
3045   Возвращает SNullWidget::NullWidget
3047 Объявляет — TSharedRef<SVerticalBox> VerticalWidget = SNew(SVerticalBox);
3048 Объявляет — const FStaticMaterial& StaticlMaterial = StaticMesh.GetStaticMaterials()[SlotIndex];
3049 Если (GEnableStaticMeshMaterialSlotOverlayMaterialUI || StaticlMaterial.OverlayMaterialInterface)
3051   Операция — VerticalWidget->AddSlot() .AutoHeight() .Padding(0, 2, 0, 0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("OverlayMaterial", "Overlay Material")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(5, 0, 0, 0) [ SNew(SObjectPropertyEntryBox) .ObjectPath_Lambda([this, SlotIndex]() { UStaticMesh& StaticMesh = GetStaticMesh(); UMaterialInterface* OverlayMaterial = nullptr; if (StaticMesh.GetStaticMaterials().IsValidIndex(SlotIndex)) { OverlayMaterial = StaticMesh.GetStaticMaterials()[SlotIndex].OverlayMaterialInterface; } if (OverlayMaterial) { return OverlayMaterial->GetPathName(); } return FString(); }) .AllowClear(true) .AllowedClass(UMaterialInterface::StaticClass()) .OnObjectChanged_Lambda([this, SlotIndex](const FAssetData& AssetData) { UMaterialInterface* MaterialInterface = AssetData.IsValid() ? Cast<UMaterialInterface>(AssetData.GetAsset()) : nullptr; OnMaterialSlotOverlayMaterialChanged(MaterialInterface, SlotIndex); }) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .DisplayCompactSize(true) ] ]
3100 Возвращает VerticalWidget
```

<a id="sym-1104029"></a>

## FMeshMaterialsLayout::OnGenerateMaterialListExtraBottomWidget::__anon278214ce0302

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3074 · function

```
FMeshMaterialsLayout::OnGenerateMaterialListExtraBottomWidget::__anon278214ce0302()
```

Лямбда AST · строки 3074–3086

```
3073 Захват лямбды — [this, SlotIndex]
3075 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3076 Объявляет — UMaterialInterface* OverlayMaterial = nullptr;
3077 Если (StaticMesh.GetStaticMaterials().IsValidIndex(SlotIndex))
3079   Записывает в OverlayMaterial значение StaticMesh.GetStaticMaterials()[SlotIndex].OverlayMaterialInterface
3081 Если (OverlayMaterial)
3083   Возвращает OverlayMaterial->GetPathName()
3085 Возвращает FString()
```

<a id="sym-1104030"></a>

## FMeshMaterialsLayout::OnGenerateMaterialListExtraBottomWidget::__anon278214ce0402

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3090 · function

```
FMeshMaterialsLayout::OnGenerateMaterialListExtraBottomWidget::__anon278214ce0402(const FAssetData& AssetData)
```

Лямбда AST · строки 3090–3093

```
3089 Захват лямбды — [this, SlotIndex]
3091 Объявляет — UMaterialInterface* MaterialInterface = AssetData.IsValid() ? Cast<UMaterialInterface>(AssetData.GetAsset()) : nullptr;
3092 Вызывает OnMaterialSlotOverlayMaterialChanged(MaterialInterface, SlotIndex)
```

<a id="sym-1104031"></a>

## FMeshMaterialsLayout::OnMaterialSlotOverlayMaterialChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3103 · function

```
void FMeshMaterialsLayout::OnMaterialSlotOverlayMaterialChanged(UMaterialInterface * NewOverlayMaterial,int32 SlotIndex)
```

AST · строки 3103–3132

```
3105 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3106 Если (!StaticMesh.GetStaticMaterials().IsValidIndex(SlotIndex))
3108   Завершает вызов без значения
3110 Объявляет — FStaticMaterial& StaticlMaterial = StaticMesh.GetStaticMaterials()[SlotIndex];
3112 Если (StaticlMaterial.OverlayMaterialInterface == NewOverlayMaterial)
3115   Завершает вызов без значения
3120 Объявляет — FScopedTransaction ScopeTransaction(LOCTEXT("StaticMeshSetMaterialSlotOverlayMaterialTransaction", "Staticmesh editor: Set Overlay Material For Material Slot"));
3122 Объявляет — FProperty* ChangedProperty = NULL;
3123 Записывает в ChangedProperty значение FindFProperty<FProperty>(UStaticMesh::StaticClass(), "StaticMaterials")
3124 Вызывает check(ChangedProperty)
3125 Вызывает StaticMesh.PreEditChange(ChangedProperty)
3127 Записывает в StaticlMaterial.OverlayMaterialInterface значение NewOverlayMaterial
3129 Объявляет — FPropertyChangedEvent PropertyUpdateStruct(ChangedProperty);
3130 Вызывает StaticMesh.PostEditChangeProperty(PropertyUpdateStruct)
```

<a id="sym-1104032"></a>

## FMeshMaterialsLayout::IsMaterialHighlighted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3134 · function

```
ECheckBoxState FMeshMaterialsLayout::IsMaterialHighlighted(int32 SlotIndex) const
```

AST · строки 3134–3143

```
3136 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
3137 Объявляет — UStaticMeshComponent* Component = StaticMeshEditor.GetStaticMeshComponent();
3138 Если (Component)
3140   Записывает в State значение Component->SelectedEditorMaterial == SlotIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
3142 Возвращает State
```

<a id="sym-1104033"></a>

## FMeshMaterialsLayout::OnMaterialHighlightedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3145 · function

```
void FMeshMaterialsLayout::OnMaterialHighlightedChanged(ECheckBoxState NewState,int32 SlotIndex)
```

AST · строки 3145–3168

```
3147 Объявляет — UStaticMeshComponent* Component = StaticMeshEditor.GetStaticMeshComponent();
3148 Если (Component)
3150   Если (NewState == ECheckBoxState::Checked)
3152     Записывает в Component->SelectedEditorMaterial значение SlotIndex
3153     Если (Component->MaterialIndexPreview != SlotIndex)
3155       Вызывает Component->SetMaterialPreview(INDEX_NONE)
3157     Вызывает Component->SetSectionPreview(INDEX_NONE)
3158     Записывает в Component->SelectedEditorSection значение INDEX_NONE
3160   Иначе
3160     Если (NewState == ECheckBoxState::Unchecked)
3162       Записывает в Component->SelectedEditorMaterial значение INDEX_NONE
3164   Вызывает Component->MarkRenderStateDirty()
3165   Вызывает Component->PushSelectionToProxy()
3166   Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104034"></a>

## FMeshMaterialsLayout::IsMaterialIsolatedEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3170 · function

```
ECheckBoxState FMeshMaterialsLayout::IsMaterialIsolatedEnabled(int32 SlotIndex) const
```

AST · строки 3170–3179

```
3172 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
3173 Объявляет — const UStaticMeshComponent* Component = StaticMeshEditor.GetStaticMeshComponent();
3174 Если (Component)
3176   Записывает в State значение Component->MaterialIndexPreview == SlotIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
3178 Возвращает State
```

<a id="sym-1104035"></a>

## FMeshMaterialsLayout::OnMaterialIsolatedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3181 · function

```
void FMeshMaterialsLayout::OnMaterialIsolatedChanged(ECheckBoxState NewState,int32 SlotIndex)
```

AST · строки 3181–3203

```
3183 Объявляет — UStaticMeshComponent* Component = StaticMeshEditor.GetStaticMeshComponent();
3184 Если (Component)
3186   Если (NewState == ECheckBoxState::Checked)
3188     Вызывает Component->SetMaterialPreview(SlotIndex)
3189     Если (Component->SelectedEditorMaterial != SlotIndex)
3191       Записывает в Component->SelectedEditorMaterial значение INDEX_NONE
3193     Вызывает Component->SetSectionPreview(INDEX_NONE)
3194     Записывает в Component->SelectedEditorSection значение INDEX_NONE
3196   Иначе
3196     Если (NewState == ECheckBoxState::Unchecked)
3198       Вызывает Component->SetMaterialPreview(INDEX_NONE)
3200   Вызывает Component->MarkRenderStateDirty()
3201   Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104036"></a>

## FMeshMaterialsLayout::OnResetMaterialToDefaultClicked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3205 · function

```
void FMeshMaterialsLayout::OnResetMaterialToDefaultClicked(UMaterialInterface * Material,int32 MaterialIndex)
```

AST · строки 3205–3211

```
3207 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3208 Вызывает check(StaticMesh.GetStaticMaterials().IsValidIndex(MaterialIndex))
3209 Записывает в StaticMesh.GetStaticMaterials()[MaterialIndex].MaterialInterface значение UMaterial::GetDefaultMaterial(MD_Surface)
3210 Вызывает CallPostEditChange()
```

<a id="sym-1104037"></a>

## FMeshMaterialsLayout::GetOriginalImportMaterialNameText

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3213 · function

```
FText FMeshMaterialsLayout::GetOriginalImportMaterialNameText(int32 MaterialIndex) const
```

AST · строки 3213–3224

```
3215 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3216 Если (StaticMesh.GetStaticMaterials().IsValidIndex(MaterialIndex))
3218   Объявляет — FString OriginalImportMaterialName;
3219   Вызывает StaticMesh.GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName.ToString(OriginalImportMaterialName)
3220   Записывает в OriginalImportMaterialName значение TEXT("Original Imported Material Name: ") + OriginalImportMaterialName
3221   Возвращает FText::FromString(OriginalImportMaterialName)
3223 Возвращает FText::FromName(NAME_None)
```

<a id="sym-1104038"></a>

## FMeshMaterialsLayout::GetMaterialNameText

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3226 · function

```
FText FMeshMaterialsLayout::GetMaterialNameText(int32 MaterialIndex) const
```

AST · строки 3226–3234

```
3228 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3229 Если (StaticMesh.GetStaticMaterials().IsValidIndex(MaterialIndex))
3231   Возвращает FText::FromName(StaticMesh.GetStaticMaterials()[MaterialIndex].MaterialSlotName)
3233 Возвращает FText::FromName(NAME_None)
```

<a id="sym-1104039"></a>

## FMeshMaterialsLayout::OnMaterialNameCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3236 · function

```
void FMeshMaterialsLayout::OnMaterialNameCommitted(const FText & InValue,ETextCommit::Type CommitType,int32 MaterialIndex)
```

AST · строки 3236–3254

```
3238 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3239 Объявляет — FName InValueName = FName(*(InValue.ToString()));
3240 Если (StaticMesh.GetStaticMaterials().IsValidIndex(MaterialIndex) && StaticMesh.GetStaticMaterials()[MaterialIndex].MaterialSlotName != InValueName)
3242   Объявляет — FScopedTransaction ScopeTransaction(LOCTEXT("StaticMeshEditorMaterialSlotNameChanged", "Staticmesh editor: Material slot name change"));
3244   Объявляет — FProperty* ChangedProperty = NULL;
3245   Записывает в ChangedProperty значение FindFProperty<FProperty>(UStaticMesh::StaticClass(), "StaticMaterials")
3246   Вызывает check(ChangedProperty)
3247   Вызывает StaticMesh.PreEditChange(ChangedProperty)
3249   Записывает в StaticMesh.GetStaticMaterials()[MaterialIndex].MaterialSlotName значение InValueName
3251   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(ChangedProperty);
3252   Вызывает StaticMesh.PostEditChangeProperty(PropertyUpdateStruct)
```

<a id="sym-1104040"></a>

## FMeshMaterialsLayout::CanDeleteMaterialSlot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3256 · function

```
bool FMeshMaterialsLayout::CanDeleteMaterialSlot(int32 MaterialIndex) const
```

AST · строки 3256–3260

```
3258 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3259 Возвращает StaticMesh.GetStaticMaterials().IsValidIndex(MaterialIndex)
```

<a id="sym-1104041"></a>

## FMeshMaterialsLayout::OnDeleteMaterialSlot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3262 · function

```
void FMeshMaterialsLayout::OnDeleteMaterialSlot(int32 MaterialIndex)
```

AST · строки 3262–3302

```
3264 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3265 Если (CanDeleteMaterialSlot(MaterialIndex))
3267   Если (!bDeleteWarningConsumed)
3269     Объявляет — EAppReturnType::Type Answer = FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("FMeshMaterialsLayout_DeleteMaterialSlot", "WARNING - Deleting a material slot can break the game play blueprint or the game play code. All indexes after the delete slot will change"));
3270     Если (Answer == EAppReturnType::Cancel)
3272       Завершает вызов без значения
3274     Записывает в bDeleteWarningConsumed значение true
3277   Объявляет — FScopedTransaction Transaction(LOCTEXT("StaticMeshEditorDeletedMaterialSlot", "Staticmesh editor: Deleted material slot"));
3279   Вызывает StaticMesh.Modify()
3280   Вызывает StaticMesh.GetStaticMaterials().RemoveAt(MaterialIndex)
3283   Цикл — for (int32 LodIndex = 0; LodIndex < StaticMesh.GetNumLODs(); ++LodIndex)
3285     Цикл — for (int32 SectionIndex = 0; SectionIndex < StaticMesh.GetNumSections(LodIndex); ++SectionIndex)
3287       Если (StaticMesh.GetSectionInfoMap().IsValidSection(LodIndex, SectionIndex))
3289         Объявляет — FMeshSectionInfo SectionInfo = StaticMesh.GetSectionInfoMap().Get(LodIndex, SectionIndex);
3290         Если (SectionInfo.MaterialIndex > MaterialIndex)
3292           Обновляет SectionInfo.MaterialIndex операцией -= с 1
3293           Вызывает StaticMesh.GetSectionInfoMap().Set(LodIndex, SectionIndex, SectionInfo)
3299   Вызывает StaticMesh.PostEditChange()
```

<a id="sym-1104042"></a>

## FMeshMaterialsLayout::OnGetMaterialSlotUsedByMenuContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3304 · function

```
TSharedRef<SWidget> FMeshMaterialsLayout::OnGetMaterialSlotUsedByMenuContent(int32 MaterialIndex)
```

AST · строки 3304–3322

```
3306 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3307 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
3308 Объявляет — TArray<FSectionLocalizer> *SectionLocalizers;
3309 Если (MaterialUsedMap.Contains(MaterialIndex))
3311   Записывает в SectionLocalizers значение MaterialUsedMap.Find(MaterialIndex)
3312   Объявляет — FUIAction Action;
3313   Объявляет — FText EmptyTooltip;
3315   Перебор — for (const FSectionLocalizer& SectionUsingMaterial : (*SectionLocalizers))
3317     Объявляет — FString ArrayItemName = TEXT("Lod ") + FString::FromInt(SectionUsingMaterial.LODIndex) + TEXT("  Index ") + FString::FromInt(SectionUsingMaterial.SectionIndex);
3318     Вызывает MenuBuilder.AddMenuEntry(FText::FromString(ArrayItemName), EmptyTooltip, FSlateIcon(), Action)
3321 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1104043"></a>

## FMeshMaterialsLayout::GetFirstMaterialSlotUsedBySection

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3324 · function

```
FText FMeshMaterialsLayout::GetFirstMaterialSlotUsedBySection(int32 MaterialIndex) const
```

AST · строки 3324–3337

```
3326 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3327 Если (MaterialUsedMap.Contains(MaterialIndex))
3329   Объявляет — const TArray<FSectionLocalizer> *SectionLocalizers = MaterialUsedMap.Find(MaterialIndex);
3330   Если (SectionLocalizers->Num() > 0)
3332     Объявляет — FString ArrayItemName = FString::FromInt(SectionLocalizers->Num()) + TEXT(" Sections");
3333     Возвращает FText::FromString(ArrayItemName)
3336 Возвращает FText()
```

<a id="sym-1104044"></a>

## FMeshMaterialsLayout::OnMaterialListDirty

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3339 · function

```
bool FMeshMaterialsLayout::OnMaterialListDirty()
```

AST · строки 3339–3398

```
3341 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3342 Объявляет — bool ForceMaterialListRefresh = false;
3343 Объявляет — TMap<int32, TArray<FSectionLocalizer>> TempMaterialUsedMap;
3344 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < StaticMesh.GetStaticMaterials().Num(); ++MaterialIndex)
3346   Объявляет — TArray<FSectionLocalizer> SectionLocalizers;
3347   Цикл — for (int32 LODIndex = 0; LODIndex < StaticMesh.GetNumLODs(); ++LODIndex)
3349     Цикл — for (int32 SectionIndex = 0; SectionIndex < StaticMesh.GetNumSections(LODIndex); ++SectionIndex)
3351       Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
3353       Если (Info.MaterialIndex == MaterialIndex)
3355         Вызывает SectionLocalizers.Add(FSectionLocalizer(LODIndex, SectionIndex))
3359   Вызывает TempMaterialUsedMap.Add(MaterialIndex, SectionLocalizers)
3361 Если (TempMaterialUsedMap.Num() != MaterialUsedMap.Num())
3363   Записывает в ForceMaterialListRefresh значение true
3365 Иначе
3365   Если (!ForceMaterialListRefresh)
3367     Перебор — for (auto KvpOld : MaterialUsedMap)
3369       Если (!TempMaterialUsedMap.Contains(KvpOld.Key))
3371         Записывает в ForceMaterialListRefresh значение true
3372         Выходит из ближайшего цикла или switch — break;
3374       Объявляет — const TArray<FSectionLocalizer> &TempSectionLocalizers = (*(TempMaterialUsedMap.Find(KvpOld.Key)));
3375       Объявляет — const TArray<FSectionLocalizer> &OldSectionLocalizers = KvpOld.Value;
3376       Если (TempSectionLocalizers.Num() != OldSectionLocalizers.Num())
3378         Записывает в ForceMaterialListRefresh значение true
3379         Выходит из ближайшего цикла или switch — break;
3381       Цикл — for (int32 SectionLocalizerIndex = 0; SectionLocalizerIndex < OldSectionLocalizers.Num(); ++SectionLocalizerIndex)
3383         Если (OldSectionLocalizers[SectionLocalizerIndex] != TempSectionLocalizers[SectionLocalizerIndex])
3385           Записывает в ForceMaterialListRefresh значение true
3386           Выходит из ближайшего цикла или switch — break;
3389       Если (ForceMaterialListRefresh)
3391         Выходит из ближайшего цикла или switch — break;
3395 Записывает в MaterialUsedMap значение TempMaterialUsedMap
3397 Возвращает ForceMaterialListRefresh
```

<a id="sym-1104045"></a>

## FMeshMaterialsLayout::IsShadowCastingEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3400 · function

```
ECheckBoxState FMeshMaterialsLayout::IsShadowCastingEnabled(int32 SlotIndex) const
```

AST · строки 3400–3429

```
3402 Объявляет — bool FirstEvalDone = false;
3403 Объявляет — bool ShadowCastingValue = false;
3404 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3405 Цикл — for (int32 LODIndex = 0; LODIndex < StaticMesh.GetNumLODs(); ++LODIndex)
3407   Цикл — for (int32 SectionIndex = 0; SectionIndex < StaticMesh.GetNumSections(LODIndex); ++SectionIndex)
3409     Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
3410     Если (Info.MaterialIndex == SlotIndex)
3412       Если (!FirstEvalDone)
3414         Записывает в ShadowCastingValue значение Info.bCastShadow
3415         Записывает в FirstEvalDone значение true
3417       Иначе
3417         Если (ShadowCastingValue != Info.bCastShadow)
3419           Возвращает ECheckBoxState::Undetermined
3424 Если (FirstEvalDone)
3426   Возвращает ShadowCastingValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
3428 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1104046"></a>

## FMeshMaterialsLayout::OnShadowCastingChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3431 · function

```
void FMeshMaterialsLayout::OnShadowCastingChanged(ECheckBoxState NewState,int32 SlotIndex)
```

AST · строки 3431–3458

```
3433 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3435 Если (NewState == ECheckBoxState::Undetermined)
3436   Завершает вызов без значения
3438 Объявляет — bool CastShadow = (NewState == ECheckBoxState::Checked) ? true : false;
3439 Объявляет — bool SomethingChange = false;
3440 Цикл — for (int32 LODIndex = 0; LODIndex < StaticMesh.GetNumLODs(); ++LODIndex)
3442   Цикл — for (int32 SectionIndex = 0; SectionIndex < StaticMesh.GetNumSections(LODIndex); ++SectionIndex)
3444     Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
3445     Если (Info.MaterialIndex == SlotIndex)
3447       Записывает в Info.bCastShadow значение CastShadow
3448       Вызывает StaticMesh.GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
3449       Записывает в SomethingChange значение true
3454 Если (SomethingChange)
3456   Вызывает CallPostEditChange()
```

<a id="sym-1104047"></a>

## FMeshMaterialsLayout::GetOverrideUVDensityVisibililty

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3460 · function

```
EVisibility FMeshMaterialsLayout::GetOverrideUVDensityVisibililty() const
```

AST · строки 3460–3470

```
3462 Если (StaticMeshEditor.GetViewMode() == VMI_MeshUVDensityAccuracy)
3464   Возвращает EVisibility::SelfHitTestInvisible
3466 Иначе
3468   Возвращает EVisibility::Collapsed
```

<a id="sym-1104048"></a>

## FMeshMaterialsLayout::IsUVDensityOverridden

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3472 · function

```
ECheckBoxState FMeshMaterialsLayout::IsUVDensityOverridden(int32 SlotIndex) const
```

AST · строки 3472–3487

```
3474 Объявляет — const UStaticMesh& StaticMesh = GetStaticMesh();
3475 Если (!StaticMesh.GetStaticMaterials().IsValidIndex(SlotIndex))
3477   Возвращает ECheckBoxState::Undetermined
3479 Иначе
3479   Если (StaticMesh.GetStaticMaterials()[SlotIndex].UVChannelData.bOverrideDensities)
3481     Возвращает ECheckBoxState::Checked
3483   Иначе
3485     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1104049"></a>

## FMeshMaterialsLayout::OnOverrideUVDensityChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3490 · function

```
void FMeshMaterialsLayout::OnOverrideUVDensityChanged(ECheckBoxState NewState,int32 SlotIndex)
```

AST · строки 3490–3498

```
3492 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3493 Если (NewState != ECheckBoxState::Undetermined && StaticMesh.GetStaticMaterials().IsValidIndex(SlotIndex))
3495   Записывает в StaticMesh.GetStaticMaterials()[SlotIndex].UVChannelData.bOverrideDensities значение (NewState == ECheckBoxState::Checked)
3496   Вызывает StaticMesh.UpdateUVChannelData(true)
```

<a id="sym-1104050"></a>

## FMeshMaterialsLayout::GetUVDensityVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3500 · function

```
EVisibility FMeshMaterialsLayout::GetUVDensityVisibility(int32 SlotIndex,int32 UVChannelIndex) const
```

AST · строки 3500–3511

```
3502 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3503 Если (StaticMeshEditor.GetViewMode() == VMI_MeshUVDensityAccuracy && IsUVDensityOverridden(SlotIndex) == ECheckBoxState::Checked && UVChannelIndex < StaticMeshEditor.GetNumUVChannels())
3505   Возвращает EVisibility::SelfHitTestInvisible
3507 Иначе
3509   Возвращает EVisibility::Collapsed
```

<a id="sym-1104051"></a>

## FMeshMaterialsLayout::GetUVDensityValue

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3513 · function

```
TOptional<float> FMeshMaterialsLayout::GetUVDensityValue(int32 SlotIndex,int32 UVChannelIndex) const
```

AST · строки 3513–3522

```
3515 Объявляет — const UStaticMesh& StaticMesh = GetStaticMesh();
3516 Если (StaticMesh.GetStaticMaterials().IsValidIndex(SlotIndex))
3518   Объявляет — float Value = StaticMesh.GetStaticMaterials()[SlotIndex].UVChannelData.LocalUVDensities[UVChannelIndex];
3519   Возвращает FMath::RoundToFloat(Value * 4.f) * .25f
3521 Возвращает TOptional<float>()
```

<a id="sym-1104052"></a>

## FMeshMaterialsLayout::SetUVDensityValue

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3524 · function

```
void FMeshMaterialsLayout::SetUVDensityValue(float InDensity,ETextCommit::Type CommitType,int32 SlotIndex,int32 UVChannelIndex)
```

AST · строки 3524–3532

```
3526 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3527 Если (StaticMesh.GetStaticMaterials().IsValidIndex(SlotIndex))
3529   Записывает в StaticMesh.GetStaticMaterials()[SlotIndex].UVChannelData.LocalUVDensities[UVChannelIndex] значение FMath::Max<float>(0, InDensity)
3530   Вызывает StaticMesh.UpdateUVChannelData(true)
```

<a id="sym-1104053"></a>

## FMeshMaterialsLayout::CallPostEditChange

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3534 · function

```
void FMeshMaterialsLayout::CallPostEditChange(FProperty * PropertyChanged)
```

AST · строки 3534–3552

```
3536 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
3537 Если (PropertyChanged)
3539   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(PropertyChanged);
3540   Вызывает StaticMesh.PostEditChangeProperty(PropertyUpdateStruct)
3542 Иначе
3544   Вызывает StaticMesh.Modify()
3545   Вызывает StaticMesh.PostEditChange()
3547 Если (StaticMesh.GetBodySetup())
3549   Вызывает StaticMesh.GetBodySetup()->CreatePhysicsMeshes()
3551 Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104054"></a>

## FLevelOfDetailSettingsLayout::FLevelOfDetailSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3559 · function

```
FLevelOfDetailSettingsLayout::FLevelOfDetailSettingsLayout(FStaticMeshEditor & InStaticMeshEditor)
```

AST · строки 3559–3590

```
3560 Инициализирует — : StaticMeshEditor( InStaticMeshEditor )
3562 Вызывает LODGroupNames.Reset()
3563 Вызывает UStaticMesh::GetLODGroups(LODGroupNames)
3564 Цикл — for (int32 GroupIndex = 0; GroupIndex < LODGroupNames.Num(); ++GroupIndex)
3566   Вызывает LODGroupOptions.Add(MakeShareable(new FString(LODGroupNames[GroupIndex].GetPlainNameString())))
3569 Цикл — for (int32 i = 0; i < MAX_STATIC_MESH_LODS; ++i)
3571   Записывает в bBuildSettingsExpanded[i] значение false
3572   Записывает в bReductionSettingsExpanded[i] значение false
3573   Записывает в bSectionSettingsExpanded[i] значение (i == 0)
3575   Записывает в LODScreenSizes[i] значение 0.0f
3578 Записывает в LODCount значение StaticMeshEditor.GetStaticMesh()->GetNumLODs()
3580 Вызывает UpdateLODNames()
3582 Записывает в OnAssetPostLODImportDelegateHandle значение GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostLODImport.AddLambda([this](UObject* InObject, int32 InLODIndex) { UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh(); if (InObject == StaticMesh) { StaticMeshEditor.RefreshTool(); } })
```

<a id="sym-1104055"></a>

## FLevelOfDetailSettingsLayout::FLevelOfDetailSettingsLayout::__anon278214ce0502

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3583 · function

```
FLevelOfDetailSettingsLayout::FLevelOfDetailSettingsLayout::__anon278214ce0502(UObject* InObject, int32 InLODIndex)
```

Лямбда AST · строки 3583–3589

```
3582 Захват лямбды — [this]
3584 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
3585 Если (InObject == StaticMesh)
3587   Вызывает StaticMeshEditor.RefreshTool()
```

<a id="sym-1104056"></a>

## IsAutoMeshReductionAvailable

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3593 · function

```
bool IsAutoMeshReductionAvailable()
```

AST · строки 3593–3597

```
3595 Объявляет — bool bAutoMeshReductionAvailable = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface").GetStaticMeshReductionInterface() != NULL;
3596 Возвращает bAutoMeshReductionAvailable
```

<a id="sym-1104057"></a>

## FLevelOfDetailSettingsLayout::AddToDetailsPanel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3599 · function

```
void FLevelOfDetailSettingsLayout::AddToDetailsPanel(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 3599–3820

```
3601 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
3603 Объявляет — IDetailCategoryBuilder& LODSettingsCategory = DetailBuilder.EditCategory( "LodSettings", LOCTEXT("LodSettingsCategory", "LOD Settings") );
3606 Объявляет — int32 LODGroupIndex = LODGroupNames.Find(StaticMesh->GetLODGroup());
3607 Вызывает check(LODGroupIndex == INDEX_NONE || LODGroupIndex < LODGroupOptions.Num())
3609 Объявляет — IDetailPropertyRow& LODGroupRow = LODSettingsCategory.AddProperty(UStaticMesh::GetLODGroupMemberName());
3611 Операция — LODGroupRow.CustomWidget() .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("LODGroup", "LOD Group")) ] .ValueContent() .VAlign(VAlign_Center) [ SAssignNew(LODGroupComboBox, STextComboBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OptionsSource(&LODGroupOptions) .InitiallySelectedItem(LODGroupOptions[(LODGroupIndex == INDEX_NONE) ? 0 : LODGroupIndex]) .OnSelectionChanged(this, &FLevelOfDetailSettingsLayout::OnLODGroupChanged) ]
3628 Операция — LODSettingsCategory.AddCustomRow( LOCTEXT("LODImport", "LOD Import") ) .RowTag("LODImport") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("LODImport", "LOD Import")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(STextComboBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OptionsSource(&LODNames) .InitiallySelectedItem(LODNames[0]) .OnSelectionChanged(this, &FLevelOfDetailSettingsLayout::OnImportLOD) ]
3646 Объявляет — TAttribute<bool> IsMinLODEnabled = TAttribute<bool>::CreateLambda([this]() { return FLevelOfDetailSettingsLayout::GetLODCount() > 1 && !GEngine->UseStaticMeshMinLODPerQualityLevels; });
3649 Объявляет — TAttribute<TArray<FName>> PlatformOverrideNames = TAttribute<TArray<FName>>::CreateSP(this, &FLevelOfDetailSettingsLayout::GetMinLODPlatformOverrideNames);
3651 Объявляет — FPerPlatformPropertyCustomNodeBuilderArgs Args;
3652 Записывает в Args.FilterText значение LOCTEXT("MinLOD", "Minimum LOD")
3653 Записывает в Args.Name значение "MinLod"
3654 Записывает в Args.OnGenerateNameWidget значение FOnGetContent::CreateLambda([]() { return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MinLOD", "Minimum LOD")); } )
3662 Записывает в Args.PlatformOverrideNames значение PlatformOverrideNames
3663 Записывает в Args.OnAddPlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FLevelOfDetailSettingsLayout::AddMinLODPlatformOverride)
3664 Записывает в Args.OnRemovePlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FLevelOfDetailSettingsLayout::RemoveMinLODPlatformOverride)
3665 Записывает в Args.OnGenerateWidgetForPlatformRow значение FOnGenerateWidget::CreateSP(this, &FLevelOfDetailSettingsLayout::GetMinLODWidget)
3666 Записывает в Args.IsEnabled значение IsMinLODEnabled
3668 Вызывает LODSettingsCategory.AddCustomBuilder(MakeShared<FPerPlatformPropertyCustomNodeBuilder>(MoveTemp(Args)))
3671 Объявляет — TAttribute<bool> IsQualityLevelLODEnabled = TAttribute<bool>::CreateLambda([this]() { return FLevelOfDetailSettingsLayout::GetLODCount() > 1 && GEngine->UseStaticMeshMinLODPerQualityLevels; });
3673 Операция — LODSettingsCategory.AddCustomRow(LOCTEXT("QualityLevelMinLOD", "Quality Level Min LOD")) .Visibility(GEngine->UseStaticMeshMinLODPerQualityLevels ? EVisibility::Visible : EVisibility::Collapsed) .RowTag("QualityLevelMinLOD") .IsEnabled(IsQualityLevelLODEnabled) .EditCondition(IsQualityLevelLODEnabled, NULL) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 4.0f) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("QualityLevelMinLOD", "Quality Level Min LOD")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(50.0f, 0.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &FLevelOfDetailSettingsLayout::ResetToDefault) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("QualityLevelMinLodToolTip", "Clear MinLOD conversion data")) .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(TAttribute<bool>::CreateLambda([this]() { return GetMinLOD().PerPlatform.Num() != 0 || GetMinLOD().Default != 0; })) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ] ] .ValueContent() .MinDesiredWidth((float)(StaticMesh->GetQualityLevelMinLOD().PerQuality.Num() + 1)*125.0f) .MaxDesiredWidth((float)((int32)EPerQualityLevels::Num + 1)*125.0f) [ SNew(SPerQualityLevelPropertiesWidget) .OnGenerateWidget(this, &FLevelOfDetailSettingsLayout::GetMinQualityLevelLODWidget) .OnAddEntry(this, &FLevelOfDetailSettingsLayout::AddMinLODQualityLevelOverride) .OnRemoveEntry(this, &FLevelOfDetailSettingsLayout::RemoveMinLODQualityLevelOverride) .EntryNames(this, &FLevelOfDetailSettingsLayout::GetMinQualityLevelLODOverrideNames) ]
3720 Операция — LODSettingsCategory.AddCustomRow(LOCTEXT("NoRefStreamingLODBias", "NoRef Streaming LOD Bias")) .RowTag("NoRefStreamingLODBias") .IsEnabled(TAttribute<bool>::CreateLambda([this]() { return GetLODCount() > 1; })) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("NoRefStreamingLODBias", "NoRef Streaming LOD Bias")) ] .ValueContent() .MinDesiredWidth(float(StaticMesh->GetNoRefStreamingLODBias().PerQuality.Num() + 1) * 125.f) .MaxDesiredWidth(float((int32)EPerQualityLevels::Num + 1) * 125.f) [ SNew(SPerQualityLevelPropertiesWidget) .OnGenerateWidget(this, &FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasWidget) .OnAddEntry(this, &FLevelOfDetailSettingsLayout::AddNoRefStreamingLODBiasOverride) .OnRemoveEntry(this, &FLevelOfDetailSettingsLayout::RemoveNoRefStreamingLODBiasOverride) .EntryNames(this, &FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasOverrideNames) ]
3741 Объявляет — TAttribute<TArray<FName>> PlatformOverrideNames = TAttribute<TArray<FName>>::CreateSP(this, &FLevelOfDetailSettingsLayout::GetNumStreamedLODsPlatformOverrideNames);
3743 Объявляет — FPerPlatformPropertyCustomNodeBuilderArgs Args;
3744 Записывает в Args.FilterText значение LOCTEXT("NumStreamdLODs", "Num Streamed LODs")
3745 Записывает в Args.OnGenerateNameWidget значение FOnGetContent::CreateLambda([]() { return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("NumStreamdLODs", "Num Streamed LODs")); } )
3753 Записывает в Args.PlatformOverrideNames значение PlatformOverrideNames
3754 Записывает в Args.OnAddPlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FLevelOfDetailSettingsLayout::AddNumStreamedLODsPlatformOverride)
3755 Записывает в Args.OnRemovePlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FLevelOfDetailSettingsLayout::RemoveNumStreamedLODsPlatformOverride)
3756 Записывает в Args.OnGenerateWidgetForPlatformRow значение FOnGenerateWidget::CreateSP(this, &FLevelOfDetailSettingsLayout::GetNumStreamedLODsWidget)
3757 Записывает в Args.IsEnabled значение TAttribute<bool>::CreateLambda([this]() { return GetLODCount() > 1; })
3759 Вызывает LODSettingsCategory.AddCustomBuilder(MakeShared<FPerPlatformPropertyCustomNodeBuilder>(MoveTemp(Args)))
3763 Объявляет — const int32 MinAllowedLOD = 1;
3764 Операция — LODSettingsCategory.AddCustomRow( LOCTEXT("NumberOfLODs", "Number of LODs") ) .RowTag("NumberOfLODs") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("NumberOfLODs", "Number of LODs")) ] .ValueContent().VAlign(VAlign_Center) [ SNew(SSpinBox<int32>) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Value(this, &FLevelOfDetailSettingsLayout::GetLODCount) .OnValueChanged(this, &FLevelOfDetailSettingsLayout::OnLODCountChanged) .OnValueCommitted(this, &FLevelOfDetailSettingsLayout::OnLODCountCommitted) .MinValue(MinAllowedLOD) .MaxValue(MAX_STATIC_MESH_LODS) .ToolTipText(this, &FLevelOfDetailSettingsLayout::GetLODCountTooltip) .IsEnabled(IsAutoMeshReductionAvailable()) ]
3786 Операция — LODSettingsCategory.AddCustomRow( LOCTEXT("AutoComputeLOD", "Auto Compute LOD Distances") ) .RowTag("AutoComputeLOD") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("AutoComputeLOD", "Auto Compute LOD Distances")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FLevelOfDetailSettingsLayout::IsAutoLODChecked) .OnCheckStateChanged(this, &FLevelOfDetailSettingsLayout::OnAutoLODChanged) ]
3801 Операция — LODSettingsCategory.AddCustomRow( LOCTEXT("ApplyChanges", "Apply Changes") ) .RowTag("ApplyChanges") .ValueContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &FLevelOfDetailSettingsLayout::OnApply) .IsEnabled(this, &FLevelOfDetailSettingsLayout::IsApplyNeeded) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew( STextBlock ) .Text(LOCTEXT("ApplyChanges", "Apply Changes")) .Font( DetailBuilder.GetDetailFont() ) ] ]
3819 Вызывает AddLODLevelCategories( DetailBuilder )
```

<a id="sym-1104058"></a>

## FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0602

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3646 · function

```
FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0602()
```

Лямбда AST · строки 3646–3646

```
3646 Захват лямбды — [this]
3646 Возвращает FLevelOfDetailSettingsLayout::GetLODCount() > 1 && !GEngine->UseStaticMeshMinLODPerQualityLevels
```

<a id="sym-1104059"></a>

## FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0702

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3655 · function

```
FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0702()
```

Лямбда AST · строки 3655–3659

```
3654 Захват лямбды — []
3656 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MinLOD", "Minimum LOD"))
```

<a id="sym-1104060"></a>

## FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0802

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3671 · function

```
FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0802()
```

Лямбда AST · строки 3671–3671

```
3671 Захват лямбды — [this]
3671 Возвращает FLevelOfDetailSettingsLayout::GetLODCount() > 1 && GEngine->UseStaticMeshMinLODPerQualityLevels
```

<a id="sym-1104061"></a>

## FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0902

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3701 · function

```
FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0902()
```

Лямбда AST · строки 3701–3701

```
3701 Захват лямбды — [this]
3701 Возвращает GetMinLOD().PerPlatform.Num() != 0 || GetMinLOD().Default != 0
```

<a id="sym-1104062"></a>

## FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0a02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3722 · function

```
FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0a02()
```

Лямбда AST · строки 3722–3722

```
3722 Захват лямбды — [this]
3722 Возвращает GetLODCount() > 1
```

<a id="sym-1104063"></a>

## FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0b02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3746 · function

```
FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0b02()
```

Лямбда AST · строки 3746–3750

```
3745 Захват лямбды — []
3747 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("NumStreamdLODs", "Num Streamed LODs"))
```

<a id="sym-1104064"></a>

## FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0c02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3757 · function

```
FLevelOfDetailSettingsLayout::AddToDetailsPanel::__anon278214ce0c02()
```

Лямбда AST · строки 3757–3757

```
3757 Захват лямбды — [this]
3757 Возвращает GetLODCount() > 1
```

<a id="sym-1104065"></a>

## FLevelOfDetailSettingsLayout::CanRemoveLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3822 · function

```
bool FLevelOfDetailSettingsLayout::CanRemoveLOD(int32 LODIndex) const
```

AST · строки 3822–3835

```
3824 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
3826 Если (StaticMesh != nullptr)
3828   Объявляет — const int32 NumLODs = StaticMesh->GetNumLODs();
3831   Возвращает (NumLODs > 1 && LODIndex > 0 && LODIndex < NumLODs)
3834 Возвращает false
```

<a id="sym-1104066"></a>

## FLevelOfDetailSettingsLayout::OnRemoveLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3837 · function

```
FReply FLevelOfDetailSettingsLayout::OnRemoveLOD(int32 LODIndex)
```

AST · строки 3837–3865

```
3839 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
3841 Если (StaticMesh != nullptr)
3843   Объявляет — const int32 NumLODs = StaticMesh->GetNumLODs();
3845   Если (NumLODs > 1 && LODIndex > 0 && LODIndex < NumLODs)
3847     Объявляет — FText RemoveLODText = FText::Format( LOCTEXT("ConfirmRemoveLOD", "Are you sure you want to remove LOD {0} from {1}?"), LODIndex, FText::FromString(StaticMesh->GetName()) );
3849     Если (FMessageDialog::Open(EAppMsgType::YesNo, RemoveLODText) == EAppReturnType::Yes)
3851       Объявляет — FText TransactionDescription = FText::Format( LOCTEXT("OnRemoveLOD", "Staticmesh editor: Remove LOD {0}"), LODIndex);
3852       Объявляет — FScopedTransaction Transaction( TEXT(""), TransactionDescription, StaticMesh );
3854       Вызывает StaticMesh->Modify()
3855       Вызывает StaticMesh->RemoveSourceModel(LODIndex)
3856       Операция — --LODCount
3857       Вызывает StaticMesh->PostEditChange()
3859       Вызывает StaticMeshEditor.RefreshTool()
3864 Возвращает FReply::Handled()
```

<a id="sym-1104067"></a>

## FLevelOfDetailSettingsLayout::AddLODLevelCategories

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 3867 · function

```
void FLevelOfDetailSettingsLayout::AddLODLevelCategories(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 3867–4180

```
3869 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
3871 Если ( StaticMesh )
3873   Объявляет — const int32 StaticMeshLODCount = StaticMesh->GetNumLODs();
3877   Объявляет — FString CategoryName = FString(TEXT("StaticMeshMaterials"));
3879   Объявляет — IDetailCategoryBuilder& MaterialsCategory = DetailBuilder.EditCategory(*CategoryName, LOCTEXT("StaticMeshMaterialsLabel", "Material Slots"), ECategoryPriority::Important);
3880   Вызывает MaterialsCategory.SetSortOrder(0)
3881   Записывает в MaterialsLayoutWidget значение MakeShareable(new FMeshMaterialsLayout(StaticMeshEditor))
3882   Объявляет — TArray<FAssetData> AssetDataArray;
3883   Вызывает AssetDataArray.Add(FAssetData(StaticMesh, false))
3884   Вызывает MaterialsLayoutWidget->AddToCategory(MaterialsCategory, AssetDataArray)
3887   Объявляет — int32 CurrentLodIndex = 0;
3889   Если (StaticMeshEditor.GetStaticMeshComponent() != nullptr)
3891     Записывает в CurrentLodIndex значение StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel
3893   Вызывает LodCategories.Empty(StaticMeshLODCount)
3895   Объявляет — FString LODControllerCategoryName = FString(TEXT("LODCustomMode"));
3896   Объявляет — FText LODControllerString = LOCTEXT("LODCustomModeCategoryName", "LOD Picker");
3898   Объявляет — IDetailCategoryBuilder& LODCustomModeCategory = DetailBuilder.EditCategory( *LODControllerCategoryName, LODControllerString, ECategoryPriority::Important );
3899   Записывает в LodCustomCategory значение &LODCustomModeCategory
3901   Операция — LODCustomModeCategory.AddCustomRow((LOCTEXT("LODCustomModeSelect", "Select LOD"))) .RowTag("SelectLOD") .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LODCustomModeSelectTitle", "LOD")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(this, &FLevelOfDetailSettingsLayout::IsLodComboBoxEnabledForLodPicker) ] .ValueContent() .VAlign(VAlign_Center) [ OnGenerateLodComboBoxForLodPicker() ]
3916   Операция — LODCustomModeCategory.AddCustomRow((LOCTEXT("LODCustomModeFirstRowName", "LODCustomMode"))) .RowTag("LODCustomMode") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FLevelOfDetailSettingsLayout::GetLODCustomModeNameContent, (int32)INDEX_NONE) .ToolTipText(LOCTEXT("LODCustomModeFirstRowTooltip", "Custom Mode shows multiple LOD's properties at the same time for easier editing.")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FLevelOfDetailSettingsLayout::IsLODCustomModeCheck, (int32)INDEX_NONE) .OnCheckStateChanged(this, &FLevelOfDetailSettingsLayout::SetLODCustomModeCheck, (int32)INDEX_NONE) .ToolTipText(LOCTEXT("LODCustomModeFirstRowTooltip", "Custom Mode shows multiple LOD's properties at the same time for easier editing.")) ]
3933   Цикл — for(int32 LODIndex = 0; LODIndex < StaticMeshLODCount; ++LODIndex)
3936     Объявляет — bool IsViewportLOD = (CurrentLodIndex == 0 ? 0 : CurrentLodIndex - 1) == LODIndex;
3937     Записывает в DetailDisplayLODs[LODIndex] значение true
3938     Операция — LODCustomModeCategory.AddCustomRow((LOCTEXT("LODCustomModeRowName", "LODCheckBoxRowName")), true) .RowTag("LODCheckBoxRowName") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FLevelOfDetailSettingsLayout::GetLODCustomModeNameContent, LODIndex) .IsEnabled(this, &FLevelOfDetailSettingsLayout::IsLODCustomModeEnable, LODIndex) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FLevelOfDetailSettingsLayout::IsLODCustomModeCheck, LODIndex) .OnCheckStateChanged(this, &FLevelOfDetailSettingsLayout::SetLODCustomModeCheck, LODIndex) .IsEnabled(this, &FLevelOfDetailSettingsLayout::IsLODCustomModeEnable, LODIndex) ]
3955     Если (IsAutoMeshReductionAvailable())
3957       Записывает в ReductionSettingsWidgets[LODIndex] значение MakeShareable( new FMeshReductionSettingsLayout(AsShared(), LODIndex, StaticMesh->IsMeshDescriptionValid(LODIndex)))
3960     Если (LODIndex < StaticMesh->GetNumSourceModels())
3962       Объявляет — const FStaticMeshSourceModel& SrcModel = StaticMesh->GetSourceModel(LODIndex);
3963       Если (ReductionSettingsWidgets[LODIndex].IsValid())
3965         Вызывает ReductionSettingsWidgets[LODIndex]->UpdateSettings(SrcModel.ReductionSettings)
3968       Если (StaticMesh->IsMeshDescriptionValid(LODIndex))
3970         Записывает в BuildSettingsWidgets[LODIndex] значение MakeShareable( new FMeshBuildSettingsLayout( AsShared(), LODIndex ) )
3971         Вызывает BuildSettingsWidgets[LODIndex]->UpdateSettings(SrcModel.BuildSettings)
3974       Записывает в LODScreenSizes[LODIndex] значение SrcModel.ScreenSize
3976     Иначе
3976       Если (LODIndex > 0)
3978         Если (ReductionSettingsWidgets[LODIndex].IsValid() && ReductionSettingsWidgets[LODIndex-1].IsValid())
3980           Объявляет — FMeshReductionSettings ReductionSettings = ReductionSettingsWidgets[LODIndex-1]->GetSettings();
3982           Обновляет ReductionSettings.PercentTriangles операцией *= с 0.5f
3983           Вызывает ReductionSettingsWidgets[LODIndex]->UpdateSettings(ReductionSettings)
3986         Если (LODScreenSizes[LODIndex].Default >= LODScreenSizes[LODIndex-1].Default)
3988           Объявляет — const float DefaultScreenSizeDifference = 0.01f;
3989           Записывает в LODScreenSizes[LODIndex].Default значение LODScreenSizes[LODIndex-1].Default - DefaultScreenSizeDifference
3993     Объявляет — FString CategoryName = FString(TEXT("LOD"));
3994     Вызывает CategoryName.AppendInt( LODIndex )
3996     Объявляет — FText LODLevelString = FText::FromString(FString(TEXT("LOD ")) + FString::FromInt(LODIndex) );
3997     Объявляет — bool bHasBeenSimplified = !StaticMesh->IsMeshDescriptionValid(LODIndex) || StaticMesh->IsReductionActive(LODIndex);
3998     Объявляет — FText GeneratedString = FText::FromString(bHasBeenSimplified ? TEXT("[generated]") : TEXT(""));
4000     Объявляет — IDetailCategoryBuilder& LODCategory = DetailBuilder.EditCategory( *CategoryName, LODLevelString, ECategoryPriority::Important );
4001     Вызывает LodCategories.Add(&LODCategory)
4003     Вызывает LODCategory.HeaderContent ( SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(GeneratedString) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew( SBox ) .HAlign( HAlign_Right ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding(FMargin(5.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FLevelOfDetailSettingsLayout::GetLODScreenSizeTitle, LODIndex) .Visibility( LODIndex > 0 ? EVisibility::Visible : EVisibility::Collapsed ) ] + SHorizontalBox::Slot() .Padding( FMargin( 5.0f, 0.0f ) ) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text( FText::Format( LOCTEXT("Triangles_MeshSimplification", "Triangles: {0}"), FText::AsNumber( StaticMeshEditor.GetNumTriangles(LODIndex) ) ) ) ] + SHorizontalBox::Slot() .Padding( FMargin( 5.0f, 0.0f ) ) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text( FText::Format( LOCTEXT("Vertices_MeshSimplification", "Vertices: {0}"), FText::AsNumber( StaticMeshEditor.GetNumVertices(LODIndex) ) ) ) ] ] ] )
4053     Записывает в SectionSettingsWidgets[ LODIndex ] значение MakeShareable( new FMeshSectionSettingsLayout( StaticMeshEditor, LODIndex, LodCategories) )
4054     Вызывает SectionSettingsWidgets[ LODIndex ]->AddToCategory( LODCategory )
4056     Объявляет — int32 PlatformNumber = PlatformInfo::GetAllPlatformGroupNames().Num();
4058     Объявляет — TAttribute<TArray<FName>> PlatformOverrideNames = TAttribute<TArray<FName>>::Create(TAttribute<TArray<FName>>::FGetter::CreateSP(this, &FLevelOfDetailSettingsLayout::GetLODScreenSizePlatformOverrideNames, LODIndex));
4060     Объявляет — FPerPlatformPropertyCustomNodeBuilderArgs Args;
4062     Объявляет — FText ScreenSizePropertyText(LOCTEXT("ScreenSizeName", "Screen Size"));
4063     Объявляет — TAttribute<bool> IsScreenSizeEnabled = TAttribute<bool>::CreateSP(this, &FLevelOfDetailSettingsLayout::CanChangeLODScreenSize);
4065     Записывает в Args.Name значение FName("ScreenSize")
4066     Записывает в Args.FilterText значение ScreenSizePropertyText
4067     Записывает в Args.PlatformOverrideNames значение PlatformOverrideNames
4068     Записывает в Args.OnAddPlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FLevelOfDetailSettingsLayout::AddLODScreenSizePlatformOverride, LODIndex)
4069     Записывает в Args.OnRemovePlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FLevelOfDetailSettingsLayout::RemoveLODScreenSizePlatformOverride, LODIndex)
4070     Записывает в Args.OnGenerateWidgetForPlatformRow значение FOnGenerateWidget::CreateSP(this, &FLevelOfDetailSettingsLayout::GetLODScreenSizeWidget, LODIndex)
4071     Записывает в Args.IsEnabled значение IsScreenSizeEnabled
4072     Записывает в Args.OnGenerateNameWidget значение FOnGetContent::CreateLambda([IsScreenSizeEnabled = MoveTemp(IsScreenSizeEnabled), ScreenSizePropertyText = MoveTemp(ScreenSizePropertyText)]() { return SNew(STextBlock) .IsEnabled(IsScreenSizeEnabled) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ScreenSizePropertyText); })
4081     Вызывает LODCategory.AddCustomBuilder(MakeShared<FPerPlatformPropertyCustomNodeBuilder>(MoveTemp(Args)))
4083     Если (LODIndex > 0 && StaticMesh->IsMeshDescriptionValid(LODIndex))
4085       Объявляет — FString FileTypeFilter = TEXT("All files (*.*)|*.*");
4086       Операция — LODCategory.AddCustomRow(( LOCTEXT("SourceImporFilenameRow", "SourceImportFilename"))) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SourceImportFilenameName", "Source Import Filename")) ] .ValueContent() .VAlign(VAlign_Center) .MinDesiredWidth(125.0f) .MaxDesiredWidth(0.0f) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a source import file")) .BrowseDirectory(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)) .BrowseTitle(LOCTEXT("PropertyEditorTitle", "Source import file picker...")) .FilePath(this, &FLevelOfDetailSettingsLayout::GetSourceImportFilename, LODIndex) .FileTypeFilter(FileTypeFilter) .OnPathPicked(this, &FLevelOfDetailSettingsLayout::SetSourceImportFilename, LODIndex) ]
4110     Если (BuildSettingsWidgets[LODIndex].IsValid())
4112       Вызывает LODCategory.AddCustomBuilder( BuildSettingsWidgets[LODIndex].ToSharedRef() )
4115     Если ( ReductionSettingsWidgets[LODIndex].IsValid() )
4117       Вызывает LODCategory.AddCustomBuilder( ReductionSettingsWidgets[LODIndex].ToSharedRef() )
4120     Если (LODIndex != 0)
4122       Операция — LODCategory.AddCustomRow( LOCTEXT("RemoveLOD", "Remove LOD") ) .ValueContent() .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(this, &FLevelOfDetailSettingsLayout::OnRemoveLOD, LODIndex) .IsEnabled(this, &FLevelOfDetailSettingsLayout::CanRemoveLOD, LODIndex) .ToolTipText( LOCTEXT("RemoveLOD_ToolTip", "Removes this LOD from the Static Mesh") ) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text( LOCTEXT("RemoveLOD", "Remove LOD") ) .Font( DetailBuilder.GetDetailFont() ) ] ]
4139     Вызывает LODCategory.SetCategoryVisibility(IsViewportLOD)
4143   Если (StaticMeshLODCount > 1)
4145     Вызывает LODCustomModeCategory.SetCategoryVisibility(true)
4146     Вызывает LODCustomModeCategory.SetShowAdvanced(false)
4152   Цикл — for (int32 DetailLODIndex = 0; DetailLODIndex < StaticMeshLODCount; ++DetailLODIndex)
4154     Объявляет — int32 LodCheckValue = StaticMeshEditor.GetCustomData(CustomDataKey_LODVisibilityState + DetailLODIndex);
4155     Если (LodCheckValue != INDEX_NONE)
4157       Записывает в DetailDisplayLODs[DetailLODIndex] значение LodCheckValue > 0
4162   Объявляет — bool bCustomLodEditMode = StaticMeshEditor.GetCustomData(CustomDataKey_LODEditMode) > 0;
4163   Если (bCustomLodEditMode)
4165     Цикл — for (int32 DetailLODIndex = 0; DetailLODIndex < StaticMeshLODCount; ++DetailLODIndex)
4167       Если (!LodCategories.IsValidIndex(DetailLODIndex))
4169         Выходит из ближайшего цикла или switch — break;
4171       Вызывает LodCategories[DetailLODIndex]->SetCategoryVisibility(DetailDisplayLODs[DetailLODIndex])
4175   Если (LodCustomCategory != nullptr)
4177     Вызывает LodCustomCategory->SetShowAdvanced(bCustomLodEditMode)
```

<a id="sym-1104068"></a>

## FLevelOfDetailSettingsLayout::AddLODLevelCategories::__anon278214ce0d02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4073 · function

```
FLevelOfDetailSettingsLayout::AddLODLevelCategories::__anon278214ce0d02()
```

Лямбда AST · строки 4073–4078

```
4072 Захват лямбды — [IsScreenSizeEnabled = MoveTemp(IsScreenSizeEnabled), ScreenSizePropertyText = MoveTemp(ScreenSizePropertyText)]
4074 Возвращает SNew(STextBlock) .IsEnabled(IsScreenSizeEnabled) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ScreenSizePropertyText)
```

<a id="sym-1104069"></a>

## FLevelOfDetailSettingsLayout::~FLevelOfDetailSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4183 · function

```
FLevelOfDetailSettingsLayout::~FLevelOfDetailSettingsLayout()
```

AST · строки 4183–4186

```
4185 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostLODImport.Remove(OnAssetPostLODImportDelegateHandle)
```

<a id="sym-1104070"></a>

## FLevelOfDetailSettingsLayout::GetSourceImportFilename

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4188 · function

```
FString FLevelOfDetailSettingsLayout::GetSourceImportFilename(int32 LODIndex) const
```

AST · строки 4188–4196

```
4190 Объявляет — UStaticMesh* Mesh = StaticMeshEditor.GetStaticMesh();
4191 Если (!Mesh->IsSourceModelValid(LODIndex) || Mesh->GetSourceModel(LODIndex).SourceImportFilename.IsEmpty())
4193   Возвращает FString(TEXT(""))
4195 Возвращает UAssetImportData::ResolveImportFilename(Mesh->GetSourceModel(LODIndex).SourceImportFilename, nullptr)
```

<a id="sym-1104071"></a>

## FLevelOfDetailSettingsLayout::SetSourceImportFilename

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4198 · function

```
void FLevelOfDetailSettingsLayout::SetSourceImportFilename(const FString & SourceFileName,int32 LODIndex) const
```

AST · строки 4198–4214

```
4200 Объявляет — UStaticMesh* Mesh = StaticMeshEditor.GetStaticMesh();
4201 Если (!Mesh->IsSourceModelValid(LODIndex))
4203   Завершает вызов без значения
4205 Если (SourceFileName.IsEmpty())
4207   Записывает в Mesh->GetSourceModel(LODIndex).SourceImportFilename значение SourceFileName
4209 Иначе
4211   Записывает в Mesh->GetSourceModel(LODIndex).SourceImportFilename значение UAssetImportData::SanitizeImportFilename(SourceFileName, nullptr)
4213 Вызывает Mesh->Modify()
```

<a id="sym-1104072"></a>

## FLevelOfDetailSettingsLayout::GetLODCount

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4216 · function

```
int32 FLevelOfDetailSettingsLayout::GetLODCount() const
```

AST · строки 4216–4219

```
4218 Возвращает LODCount
```

<a id="sym-1104073"></a>

## FLevelOfDetailSettingsLayout::GetLODScreenSize

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4221 · function

```
float FLevelOfDetailSettingsLayout::GetLODScreenSize(FName PlatformGroupName,int32 LODIndex) const
```

AST · строки 4221–4256

```
4223 Вызывает check(LODIndex < MAX_STATIC_MESH_LODS)
4224 Объявляет — UStaticMesh* Mesh = StaticMeshEditor.GetStaticMesh();
4225 Объявляет — const FPerPlatformFloat& LODScreenSize = LODScreenSizes[FMath::Clamp(LODIndex, 0, MAX_STATIC_MESH_LODS - 1)];
4226 Объявляет — float ScreenSize = LODScreenSize.Default;
4227 Если (PlatformGroupName != NAME_None)
4229   Объявляет — const float* PlatformScreenSize = LODScreenSize.PerPlatform.Find(PlatformGroupName);
4230   Если (PlatformScreenSize != nullptr)
4232     Записывает в ScreenSize значение *PlatformScreenSize
4236 Если (Mesh->GetAutoComputeLODScreenSize() && Mesh->GetRenderData())
4238   Записывает в ScreenSize значение Mesh->GetRenderData()->ScreenSize[LODIndex].Default
4239   Объявляет — const float* PlatformScreenSize = Mesh->GetRenderData()->ScreenSize[LODIndex].PerPlatform.Find(PlatformGroupName);
4240   Если (PlatformScreenSize != nullptr)
4242     Записывает в ScreenSize значение *PlatformScreenSize
4246 Иначе
4246   Если (Mesh->IsSourceModelValid(LODIndex))
4248     Записывает в ScreenSize значение Mesh->GetSourceModel(LODIndex).ScreenSize.Default
4249     Объявляет — const float* PlatformScreenSize = Mesh->GetSourceModel(LODIndex).ScreenSize.PerPlatform.Find(PlatformGroupName);
4250     Если (PlatformScreenSize != nullptr)
4252       Записывает в ScreenSize значение *PlatformScreenSize
4255 Возвращает ScreenSize
```

<a id="sym-1104074"></a>

## FLevelOfDetailSettingsLayout::GetLODScreenSizeTitle

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4258 · function

```
FText FLevelOfDetailSettingsLayout::GetLODScreenSizeTitle(int32 LODIndex) const
```

AST · строки 4258–4261

```
4260 Возвращает FText::Format( LOCTEXT("ScreenSize_MeshSimplification", "Screen Size: {0}"), FText::AsNumber(GetLODScreenSize(NAME_None, LODIndex)))
```

<a id="sym-1104075"></a>

## FLevelOfDetailSettingsLayout::CanChangeLODScreenSize

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4263 · function

```
bool FLevelOfDetailSettingsLayout::CanChangeLODScreenSize() const
```

AST · строки 4263–4266

```
4265 Возвращает !IsAutoLODEnabled()
```

<a id="sym-1104076"></a>

## FLevelOfDetailSettingsLayout::GetLODScreenSizeWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4268 · function

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetLODScreenSizeWidget(FName PlatformGroupName,int32 LODIndex) const
```

AST · строки 4268–4280

```
4270 Возвращает SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinDesiredWidth(60.0f) .MinValue(0.0f) .MaxValue(static_cast<float>(WORLD_MAX)) .SliderExponent(2.0f) .Value(this, &FLevelOfDetailSettingsLayout::GetLODScreenSize, PlatformGroupName, LODIndex) .OnValueChanged(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnLODScreenSizeChanged, PlatformGroupName, LODIndex) .OnValueCommitted(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnLODScreenSizeCommitted, PlatformGroupName, LODIndex) .IsEnabled(this, &FLevelOfDetailSettingsLayout::CanChangeLODScreenSize)
```

<a id="sym-1104077"></a>

## FLevelOfDetailSettingsLayout::GetLODScreenSizePlatformOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4282 · function

```
TArray<FName> FLevelOfDetailSettingsLayout::GetLODScreenSizePlatformOverrideNames(int32 LODIndex) const
```

AST · строки 4282–4288

```
4284 Объявляет — TArray<FName> KeyArray;
4285 Вызывает LODScreenSizes[LODIndex].PerPlatform.GenerateKeyArray(KeyArray)
4286 Вызывает KeyArray.Sort(FNameLexicalLess())
4287 Возвращает KeyArray
```

<a id="sym-1104078"></a>

## FLevelOfDetailSettingsLayout::GetScreenSizeWidgetWidth

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4290 · function

```
float FLevelOfDetailSettingsLayout::GetScreenSizeWidgetWidth(int32 LODIndex) const
```

AST · строки 4290–4293

```
4292 Возвращает (float)(LODScreenSizes[LODIndex].PerPlatform.Num() + 1) * 125.f
```

<a id="sym-1104079"></a>

## FLevelOfDetailSettingsLayout::AddLODScreenSizePlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4295 · function

```
bool FLevelOfDetailSettingsLayout::AddLODScreenSizePlatformOverride(FName PlatformGroupName,int32 LODIndex)
```

AST · строки 4295–4311

```
4297 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddLODScreenSizePlatformOverride", "Add LOD Screen Size Platform Override"));
4298 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4299 Если (LODScreenSizes[LODIndex].PerPlatform.Find(PlatformGroupName) == nullptr)
4301   Если (!StaticMesh->GetAutoComputeLODScreenSize() && StaticMesh->IsSourceModelValid(LODIndex))
4303     Вызывает StaticMesh->Modify()
4304     Объявляет — float Value = StaticMesh->GetSourceModel(LODIndex).ScreenSize.Default;
4305     Вызывает StaticMesh->GetSourceModel(LODIndex).ScreenSize.PerPlatform.Add(PlatformGroupName, Value)
4306     Вызывает OnLODScreenSizeChanged(Value, PlatformGroupName, LODIndex)
4307     Возвращает true
4310 Возвращает false
```

<a id="sym-1104080"></a>

## FLevelOfDetailSettingsLayout::RemoveLODScreenSizePlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4313 · function

```
bool FLevelOfDetailSettingsLayout::RemoveLODScreenSizePlatformOverride(FName PlatformGroupName,int32 LODIndex)
```

AST · строки 4313–4327

```
4315 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveLODScreenSizePlatformOverride", "Remove LOD Screen Size Platform Override"));
4316 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4317 Если (!StaticMesh->GetAutoComputeLODScreenSize() && StaticMesh->IsSourceModelValid(LODIndex))
4319   Вызывает StaticMesh->Modify()
4320   Если (StaticMesh->GetSourceModel(LODIndex).ScreenSize.PerPlatform.Remove(PlatformGroupName) != 0)
4322     Вызывает OnLODScreenSizeChanged(StaticMesh->GetSourceModel(LODIndex).ScreenSize.Default, PlatformGroupName, LODIndex)
4323     Возвращает true
4326 Возвращает false
```

<a id="sym-1104081"></a>

## FLevelOfDetailSettingsLayout::OnLODScreenSizeChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4329 · function

```
void FLevelOfDetailSettingsLayout::OnLODScreenSizeChanged(float NewValue,FName PlatformGroupName,int32 LODIndex)
```

AST · строки 4329–4387

```
4331 Вызывает check(LODIndex < MAX_STATIC_MESH_LODS)
4332 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4333 Если (!StaticMesh->GetAutoComputeLODScreenSize())
4336   Цикл — for (int32 i = 0; i < StaticMesh->GetNumSourceModels(); ++i)
4338     Записывает в LODScreenSizes[i] значение StaticMesh->GetSourceModel(i).ScreenSize
4342   Объявляет — const float MinimumDifferenceInScreenSize = KINDA_SMALL_NUMBER;
4344   Если (PlatformGroupName == NAME_None)
4346     Записывает в LODScreenSizes[LODIndex].Default значение NewValue
4349     Цикл — for (int32 i = 1; i < MAX_STATIC_MESH_LODS; ++i)
4351       Объявляет — float MaxValue = FMath::Max(LODScreenSizes[i-1].Default - MinimumDifferenceInScreenSize, 0.0f);
4352       Записывает в LODScreenSizes[i].Default значение FMath::Min(LODScreenSizes[i].Default, MaxValue)
4355   Иначе
4358     Объявляет — float* PlatformScreenSize = LODScreenSizes[LODIndex].PerPlatform.Find(PlatformGroupName);
4359     Если (PlatformScreenSize != nullptr)
4361       Записывает в *PlatformScreenSize значение NewValue
4366   Цикл — for (int32 i = 0; i < MAX_STATIC_MESH_LODS; ++i)
4368     Если (StaticMesh->IsSourceModelValid(i))
4370       Записывает в StaticMesh->GetSourceModel(i).ScreenSize значение LODScreenSizes[i]
4372     Если (StaticMesh->GetRenderData() && StaticMesh->GetRenderData()->LODResources.IsValidIndex(i))
4375       Записывает в StaticMesh->GetRenderData()->ScreenSize[i] значение LODScreenSizes[i]
4381   Объявляет — FStaticMeshComponentRecreateRenderStateContext ReregisterContext(StaticMesh,false);
4382   Вызывает StaticMesh->Modify()
4385   Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104082"></a>

## FLevelOfDetailSettingsLayout::OnLODScreenSizeCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4389 · function

```
void FLevelOfDetailSettingsLayout::OnLODScreenSizeCommitted(float NewValue,ETextCommit::Type CommitType,FName PlatformGroupName,int32 LODIndex)
```

Передаёт управление OnLODScreenSizeChanged с аргументами NewValue, PlatformGroupName, LODIndex. Сам вызов записан как отдельная инструкция.

AST · строки 4389–4392

```
4391 Вызывает OnLODScreenSizeChanged(NewValue, PlatformGroupName, LODIndex)
```

<a id="sym-1104083"></a>

## FLevelOfDetailSettingsLayout::UpdateLODNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4394 · function

```
void FLevelOfDetailSettingsLayout::UpdateLODNames()
```

AST · строки 4394–4403

```
4396 Вызывает LODNames.Empty()
4397 Вызывает LODNames.Add( MakeShareable( new FString( LOCTEXT("BaseLOD", "LOD 0").ToString() ) ) )
4398 Цикл — for(int32 LODLevelID = 1; LODLevelID < LODCount; ++LODLevelID)
4400   Вызывает LODNames.Add( MakeShareable( new FString( FText::Format( NSLOCTEXT("LODSettingsLayout", "LODLevel_Reimport", "Reimport LOD Level {0}"), FText::AsNumber( LODLevelID ) ).ToString() ) ) )
4402 Вызывает LODNames.Add( MakeShareable( new FString( FText::Format( NSLOCTEXT("LODSettingsLayout", "LODLevel_Import", "Import LOD Level {0}"), FText::AsNumber( LODCount ) ).ToString() ) ) )
```

<a id="sym-1104084"></a>

## FLevelOfDetailSettingsLayout::OnBuildSettingsExpanded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4405 · function

```
void FLevelOfDetailSettingsLayout::OnBuildSettingsExpanded(bool bIsExpanded,int32 LODIndex)
```

AST · строки 4405–4409

```
4407 Вызывает check(LODIndex >= 0 && LODIndex < MAX_STATIC_MESH_LODS)
4408 Записывает в bBuildSettingsExpanded[LODIndex] значение bIsExpanded
```

<a id="sym-1104085"></a>

## FLevelOfDetailSettingsLayout::OnReductionSettingsExpanded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4411 · function

```
void FLevelOfDetailSettingsLayout::OnReductionSettingsExpanded(bool bIsExpanded,int32 LODIndex)
```

AST · строки 4411–4415

```
4413 Вызывает check(LODIndex >= 0 && LODIndex < MAX_STATIC_MESH_LODS)
4414 Записывает в bReductionSettingsExpanded[LODIndex] значение bIsExpanded
```

<a id="sym-1104086"></a>

## FLevelOfDetailSettingsLayout::OnSectionSettingsExpanded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4417 · function

```
void FLevelOfDetailSettingsLayout::OnSectionSettingsExpanded(bool bIsExpanded,int32 LODIndex)
```

AST · строки 4417–4421

```
4419 Вызывает check(LODIndex >= 0 && LODIndex < MAX_STATIC_MESH_LODS)
4420 Записывает в bSectionSettingsExpanded[LODIndex] значение bIsExpanded
```

<a id="sym-1104087"></a>

## FLevelOfDetailSettingsLayout::OnLODGroupChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4423 · function

```
void FLevelOfDetailSettingsLayout::OnLODGroupChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 4423–4459

```
4425 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4426 Вызывает check(StaticMesh)
4427 Объявляет — int32 GroupIndex = LODGroupOptions.Find(NewValue);
4428 Объявляет — FName NewGroup = LODGroupNames[GroupIndex];
4429 Если (StaticMesh->GetLODGroup() != NewGroup)
4431   Если (NewGroup != NAME_None)
4433     Объявляет — EAppReturnType::Type DialogResult = FMessageDialog::Open( EAppMsgType::YesNo, FText::Format(LOCTEXT("ApplyDefaultLODSettings", "Changing LOD group will overwrite the current settings with the defaults from LOD group '{0}'. Do you wish to continue?"), FText::FromString(**NewValue)) );
4437     Если (DialogResult == EAppReturnType::Yes)
4439       Вызывает StaticMesh->SetLODGroup(NewGroup)
4441       Записывает в LODCount значение StaticMesh->GetNumSourceModels()
4442       Вызывает StaticMeshEditor.RefreshTool()
4444     Иначе
4447       Объявляет — int32 Index = LODGroupNames.Find(StaticMesh->GetLODGroup());
4448       Вызывает check(Index != INDEX_NONE)
4449       Вызывает LODGroupComboBox->SetSelectedItem(LODGroupOptions[Index])
4452   Иначе
4455     Вызывает StaticMesh->SetLODGroup(NewGroup)
4456     Вызывает StaticMeshEditor.RefreshTool()
```

<a id="sym-1104088"></a>

## FLevelOfDetailSettingsLayout::IsAutoLODEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4461 · function

```
bool FLevelOfDetailSettingsLayout::IsAutoLODEnabled() const
```

AST · строки 4461–4466

```
4463 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4464 Вызывает check(StaticMesh)
4465 Возвращает StaticMesh->GetAutoComputeLODScreenSize()
```

<a id="sym-1104089"></a>

## FLevelOfDetailSettingsLayout::IsAutoLODChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4468 · function

```
ECheckBoxState FLevelOfDetailSettingsLayout::IsAutoLODChecked() const
```

AST · строки 4468–4471

```
4470 Возвращает IsAutoLODEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1104090"></a>

## FLevelOfDetailSettingsLayout::OnAutoLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4473 · function

```
void FLevelOfDetailSettingsLayout::OnAutoLODChanged(ECheckBoxState NewState)
```

AST · строки 4473–4492

```
4475 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4476 Вызывает check(StaticMesh)
4477 Вызывает StaticMesh->Modify()
4478 Вызывает StaticMesh->SetAutoComputeLODScreenSize((NewState == ECheckBoxState::Checked) ? true : false)
4479 Если (!StaticMesh->GetAutoComputeLODScreenSize())
4481   Если (StaticMesh->GetNumSourceModels() > 0)
4483     Записывает в StaticMesh->GetSourceModel(0).ScreenSize.Default значение 1.0f
4485   Цикл — for (int32 LODIndex = 1; LODIndex < StaticMesh->GetNumSourceModels(); ++LODIndex)
4487     Записывает в StaticMesh->GetSourceModel(LODIndex).ScreenSize.Default значение StaticMesh->GetRenderData()->ScreenSize[LODIndex].Default
4490 Вызывает StaticMesh->PostEditChange()
4491 Вызывает StaticMeshEditor.RefreshTool()
```

<a id="sym-1104091"></a>

## FLevelOfDetailSettingsLayout::OnImportLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4494 · function

```
void FLevelOfDetailSettingsLayout::OnImportLOD(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 4494–4552

```
4496 Объявляет — int32 LODIndex = 0;
4497 Если ( LODNames.Find(NewValue, LODIndex) && LODIndex > 0 )
4499   Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4500   Вызывает check(StaticMesh)
4502   Если (StaticMesh->GetLODGroup() != NAME_None && StaticMesh->IsSourceModelValid(LODIndex))
4505     Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
4506     Объявляет — ITargetPlatform* RunningPlatform = TargetPlatformManager.GetRunningTargetPlatform();
4507     Вызывает check(RunningPlatform)
4508     Объявляет — const FStaticMeshLODSettings& LODSettings = RunningPlatform->GetStaticMeshLODSettings();
4509     Объявляет — const FStaticMeshLODGroup& LODGroup = LODSettings.GetLODGroup(StaticMesh->GetLODGroup());
4510     Если (LODIndex < LODGroup.GetDefaultNumLODs())
4514       Объявляет — EAppReturnType::Type ReturnResult = FMessageDialog::Open(EAppMsgType::OkCancel, EAppReturnType::Ok, FText::Format(LOCTEXT("LODImport_LODGroupVersusCustomLODConflict", "This static mesh uses the LOD group \"{0}\" which controls generated LODs. Continuing this process will reset the LOD group, clear all existing LODs, and import the selected file."), FText::FromName(StaticMesh->GetLODGroup())));
4518       Если (ReturnResult == EAppReturnType::Cancel)
4520         Вызывает StaticMeshEditor.RefreshTool()
4521         Завершает вызов без значения
4524       Вызывает StaticMesh->SetLODGroup(NAME_None, false)
4526       Объявляет — UFbxStaticMeshImportData* ImportData = Cast<UFbxStaticMeshImportData>(StaticMesh->GetAssetImportData());
4527       Если (ImportData != nullptr)
4529         Записывает в ImportData->StaticMeshLODGroup значение NAME_None
4536   Объявляет — bool bImportCustomLOD = (LODIndex >= StaticMesh->GetNumSourceModels());
4538   Вызывает FbxMeshUtils::ImportMeshLODDialog(StaticMesh, LODIndex).Then([this, StaticMesh, bImportCustomLOD, LODIndex](TFuture<bool> FutureResult) { bool bResult = FutureResult.Get(); if (bImportCustomLOD && bResult && StaticMesh->IsSourceModelValid(LODIndex)) { //Custom LOD should reduce base on them self when they get imported. StaticMesh->GetSourceModel(LODIndex).ReductionSettings.BaseLODModel = LODIndex; } StaticMesh->PostEditChange(); StaticMeshEditor.RefreshTool(); })
```

<a id="sym-1104092"></a>

## FLevelOfDetailSettingsLayout::OnImportLOD::__anon278214ce0e02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4539 · function

```
FLevelOfDetailSettingsLayout::OnImportLOD::__anon278214ce0e02(TFuture<bool> FutureResult)
```

Лямбда AST · строки 4539–4549

```
4538 Захват лямбды — [this, StaticMesh, bImportCustomLOD, LODIndex]
4540 Объявляет — bool bResult = FutureResult.Get();
4541 Если (bImportCustomLOD && bResult && StaticMesh->IsSourceModelValid(LODIndex))
4544   Записывает в StaticMesh->GetSourceModel(LODIndex).ReductionSettings.BaseLODModel значение LODIndex
4547 Вызывает StaticMesh->PostEditChange()
4548 Вызывает StaticMeshEditor.RefreshTool()
```

<a id="sym-1104093"></a>

## FLevelOfDetailSettingsLayout::IsApplyNeeded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4554 · function

```
bool FLevelOfDetailSettingsLayout::IsApplyNeeded() const
```

AST · строки 4554–4586

```
4556 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4557 Вызывает check(StaticMesh)
4559 Если (StaticMesh->GetNumSourceModels() != LODCount)
4561   Возвращает true
4564 Цикл — for (int32 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
4566   Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->GetSourceModel(LODIndex);
4567   Если (BuildSettingsWidgets[LODIndex].IsValid() && SrcModel.BuildSettings != BuildSettingsWidgets[LODIndex]->GetSettings())
4570     Возвращает true
4572   Если (ReductionSettingsWidgets[LODIndex].IsValid() && SrcModel.ReductionSettings != ReductionSettingsWidgets[LODIndex]->GetSettings())
4575     Возвращает true
4580 Если (MeshCardRepresentation::IsDebugMode())
4582   Возвращает true
4585 Возвращает false
```

<a id="sym-1104094"></a>

## FLevelOfDetailSettingsLayout::ApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4588 · function

```
void FLevelOfDetailSettingsLayout::ApplyChanges()
```

AST · строки 4588–4639

```
4590 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4591 Вызывает check(StaticMesh)
4596 Объявляет — FFormatNamedArguments Args;
4597 Вызывает Args.Add( TEXT("StaticMeshName"), FText::FromString( StaticMesh->GetName() ) )
4598 Вызывает GWarn->BeginSlowTask( FText::Format( LOCTEXT("ApplyLODChanges", "Applying changes to {StaticMeshName}..."), Args ), true )
4599 Вызывает FlushRenderingCommands()
4601 Вызывает StaticMesh->Modify()
4602 Вызывает StaticMesh->SetNumSourceModels(LODCount)
4604 Цикл — for (int32 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
4606   Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->GetSourceModel(LODIndex);
4607   Если (BuildSettingsWidgets[LODIndex].IsValid())
4609     Записывает в SrcModel.BuildSettings значение BuildSettingsWidgets[LODIndex]->GetSettings()
4611   Если (ReductionSettingsWidgets[LODIndex].IsValid())
4613     Записывает в SrcModel.ReductionSettings значение ReductionSettingsWidgets[LODIndex]->GetSettings()
4616   Если (LODIndex == 0)
4618     Записывает в SrcModel.ScreenSize.Default значение 1.0f
4620   Иначе
4622     Записывает в SrcModel.ScreenSize значение LODScreenSizes[LODIndex]
4623     Объявляет — FStaticMeshSourceModel& PrevModel = StaticMesh->GetSourceModel(LODIndex-1);
4624     Если (SrcModel.ScreenSize.Default >= PrevModel.ScreenSize.Default)
4626       Объявляет — const float DefaultScreenSizeDifference = 0.01f;
4627       Записывает в LODScreenSizes[LODIndex].Default значение LODScreenSizes[LODIndex-1].Default - DefaultScreenSizeDifference
4630       Записывает в SrcModel.ScreenSize.Default значение 1.0f - 0.01f * LODIndex
4634 Вызывает StaticMesh->PostEditChange()
4636 Вызывает GWarn->EndSlowTask()
4638 Вызывает StaticMeshEditor.RefreshTool()
```

<a id="sym-1104095"></a>

## FLevelOfDetailSettingsLayout::OnApply

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4641 · function

```
FReply FLevelOfDetailSettingsLayout::OnApply()
```

AST · строки 4641–4645

```
4643 Вызывает ApplyChanges()
4644 Возвращает FReply::Handled()
```

<a id="sym-1104096"></a>

## FLevelOfDetailSettingsLayout::OnLODCountChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4647 · function

```
void FLevelOfDetailSettingsLayout::OnLODCountChanged(int32 NewValue)
```

AST · строки 4647–4652

```
4649 Записывает в LODCount значение FMath::Clamp<int32>(NewValue, 1, MAX_STATIC_MESH_LODS)
4651 Вызывает UpdateLODNames()
```

<a id="sym-1104097"></a>

## FLevelOfDetailSettingsLayout::OnLODCountCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4654 · function

```
void FLevelOfDetailSettingsLayout::OnLODCountCommitted(int32 InValue,ETextCommit::Type CommitInfo)
```

Передаёт управление OnLODCountChanged с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 4654–4657

```
4656 Вызывает OnLODCountChanged(InValue)
```

<a id="sym-1104098"></a>

## FLevelOfDetailSettingsLayout::GetLODCountTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4659 · function

```
FText FLevelOfDetailSettingsLayout::GetLODCountTooltip() const
```

AST · строки 4659–4667

```
4661 Если (IsAutoMeshReductionAvailable())
4663   Возвращает LOCTEXT("LODCountTooltip", "The number of LODs for this static mesh. If auto mesh reduction is available, setting this number will determine the number of LOD levels to auto generate.")
4666 Возвращает LOCTEXT("LODCountTooltip_Disabled", "Auto mesh reduction is unavailable! Please provide a mesh reduction interface such as Simplygon to use this feature or manually import LOD levels.")
```

<a id="sym-1104099"></a>

## FLevelOfDetailSettingsLayout::GetMinLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4669 · function

```
int32 FLevelOfDetailSettingsLayout::GetMinLOD(FName Platform) const
```

AST · строки 4669–4676

```
4671 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4672 Вызывает check(StaticMesh)
4674 Объявляет — const int32* ValuePtr = (Platform == NAME_None) ? nullptr : StaticMesh->GetMinLOD().PerPlatform.Find(Platform);
4675 Возвращает (ValuePtr != nullptr) ? *ValuePtr : StaticMesh->GetMinLOD().Default
```

<a id="sym-1104100"></a>

## FLevelOfDetailSettingsLayout::GetMinLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4678 · function

```
FPerPlatformInt FLevelOfDetailSettingsLayout::GetMinLOD() const
```

AST · строки 4678–4684

```
4680 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4681 Вызывает check(StaticMesh)
4683 Возвращает StaticMesh->GetMinLOD()
```

<a id="sym-1104101"></a>

## FLevelOfDetailSettingsLayout::OnMinLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4686 · function

```
void FLevelOfDetailSettingsLayout::OnMinLODChanged(int32 NewValue,FName Platform)
```

AST · строки 4686–4711

```
4688 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4689 Вызывает check(StaticMesh)
4692 Объявляет — FStaticMeshComponentRecreateRenderStateContext ReregisterContext(StaticMesh, false);
4693 Записывает в NewValue значение FMath::Clamp<int32>(NewValue, 0, MAX_STATIC_MESH_LODS - 1)
4694 Объявляет — FPerPlatformInt MinLOD = StaticMesh->GetMinLOD();
4695 Если (Platform == NAME_None)
4697   Записывает в MinLOD.Default значение NewValue
4699 Иначе
4701   Объявляет — int32* ValuePtr = MinLOD.PerPlatform.Find(Platform);
4702   Если (ValuePtr != nullptr)
4704     Записывает в *ValuePtr значение NewValue
4707 Вызывает StaticMesh->SetMinLOD(MoveTemp(MinLOD))
4708 Вызывает StaticMesh->Modify()
4710 Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104102"></a>

## FLevelOfDetailSettingsLayout::OnMinLODCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4713 · function

```
void FLevelOfDetailSettingsLayout::OnMinLODCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName Platform)
```

Передаёт управление OnMinLODChanged с аргументами InValue, Platform. Сам вызов записан как отдельная инструкция.

AST · строки 4713–4716

```
4715 Вызывает OnMinLODChanged(InValue, Platform)
```

<a id="sym-1104103"></a>

## FLevelOfDetailSettingsLayout::GetMinLODTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4718 · function

```
FText FLevelOfDetailSettingsLayout::GetMinLODTooltip() const
```

Возвращает результат LOCTEXT с аргументами "MinLODTooltip", "The minimum LOD to use for rendering.  This can be overridden in components.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4718–4721

```
4720 Возвращает LOCTEXT("MinLODTooltip", "The minimum LOD to use for rendering.  This can be overridden in components.")
```

<a id="sym-1104104"></a>

## FLevelOfDetailSettingsLayout::GetMinLODWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4723 · function

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetMinLODWidget(FName PlatformGroupName) const
```

AST · строки 4723–4734

```
4725 Возвращает SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FLevelOfDetailSettingsLayout::GetMinLOD, PlatformGroupName) .OnValueChanged(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnMinLODChanged, PlatformGroupName) .OnValueCommitted(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnMinLODCommitted, PlatformGroupName) .MinValue(0) .MaxValue(MAX_STATIC_MESH_LODS) .ToolTipText(this, &FLevelOfDetailSettingsLayout::GetMinLODTooltip) .IsEnabled(FLevelOfDetailSettingsLayout::GetLODCount() > 1)
```

<a id="sym-1104105"></a>

## FLevelOfDetailSettingsLayout::AddMinLODPlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4736 · function

```
bool FLevelOfDetailSettingsLayout::AddMinLODPlatformOverride(FName PlatformGroupName)
```

AST · строки 4736–4752

```
4738 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMinLODPlatformOverride", "Add Min LOD Platform Override"));
4739 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4740 Вызывает check(StaticMesh)
4741 Вызывает StaticMesh->Modify()
4742 Если (StaticMesh->GetMinLOD().PerPlatform.Find(PlatformGroupName) == nullptr)
4744   Объявляет — FPerPlatformInt MinLOD = StaticMesh->GetMinLOD();
4745   Объявляет — int32 Value = MinLOD.Default;
4746   Вызывает MinLOD.PerPlatform.Add(PlatformGroupName, Value)
4747   Вызывает StaticMesh->SetMinLOD(MoveTemp(MinLOD))
4748   Вызывает OnMinLODChanged(Value, PlatformGroupName)
4749   Возвращает true
4751 Возвращает false
```

<a id="sym-1104106"></a>

## FLevelOfDetailSettingsLayout::RemoveMinLODPlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4754 · function

```
bool FLevelOfDetailSettingsLayout::RemoveMinLODPlatformOverride(FName PlatformGroupName)
```

AST · строки 4754–4769

```
4756 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveMinLODPlatformOverride", "Remove Min LOD Platform Override"));
4757 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4758 Вызывает check(StaticMesh)
4759 Вызывает StaticMesh->Modify()
4760 Объявляет — FPerPlatformInt MinLOD = StaticMesh->GetMinLOD();
4761 Если (MinLOD.PerPlatform.Remove(PlatformGroupName) != 0)
4763   Объявляет — int32 Value = MinLOD.Default;
4764   Вызывает StaticMesh->SetMinLOD(MoveTemp(MinLOD))
4765   Вызывает OnMinLODChanged(Value, PlatformGroupName)
4766   Возвращает true
4768 Возвращает false
```

<a id="sym-1104107"></a>

## FLevelOfDetailSettingsLayout::GetMinLODPlatformOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4771 · function

```
TArray<FName> FLevelOfDetailSettingsLayout::GetMinLODPlatformOverrideNames() const
```

AST · строки 4771–4779

```
4773 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4774 Вызывает check(StaticMesh)
4775 Объявляет — TArray<FName> KeyArray;
4776 Вызывает StaticMesh->GetMinLOD().PerPlatform.GenerateKeyArray(KeyArray)
4777 Вызывает KeyArray.Sort(FNameLexicalLess())
4778 Возвращает KeyArray
```

<a id="sym-1104108"></a>

## FLevelOfDetailSettingsLayout::GetMinQualityLevelLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4781 · function

```
int32 FLevelOfDetailSettingsLayout::GetMinQualityLevelLOD(FName QualityLevel) const
```

AST · строки 4781–4789

```
4783 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4784 Вызывает check(StaticMesh)
4786 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevel);
4787 Объявляет — const int32* ValuePtr = (QualityLevel == NAME_None) ? nullptr : StaticMesh->GetQualityLevelMinLOD().PerQuality.Find(QLKey);
4788 Возвращает (ValuePtr != nullptr) ? *ValuePtr : StaticMesh->GetQualityLevelMinLOD().Default
```

<a id="sym-1104109"></a>

## FLevelOfDetailSettingsLayout::OnMinQualityLevelLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4791 · function

```
void FLevelOfDetailSettingsLayout::OnMinQualityLevelLODChanged(int32 NewValue,FName QualityLevel)
```

AST · строки 4791–4818

```
4793 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4794 Вызывает check(StaticMesh)
4797 Объявляет — FStaticMeshComponentRecreateRenderStateContext ReregisterContext(StaticMesh, false);
4798 Записывает в NewValue значение FMath::Clamp<int32>(NewValue, 0, MAX_STATIC_MESH_LODS - 1)
4799 Объявляет — FPerQualityLevelInt MinLOD = StaticMesh->GetQualityLevelMinLOD();
4800 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevel);
4801 Если (QualityLevel == NAME_None || QLKey == INDEX_NONE)
4803   Записывает в MinLOD.Default значение NewValue
4805 Иначе
4807   Объявляет — int32* ValuePtr = MinLOD.PerQuality.Find(QLKey);
4808   Если (ValuePtr != nullptr)
4810     Записывает в *ValuePtr значение NewValue
4813 Вызывает StaticMesh->SetQualityLevelMinLOD(MoveTemp(MinLOD))
4814 Вызывает StaticMesh->Modify()
4815 Вызывает StaticMesh->GetOnMeshChanged().Broadcast()
4817 Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104110"></a>

## FLevelOfDetailSettingsLayout::OnMinQualityLevelLODCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4820 · function

```
void FLevelOfDetailSettingsLayout::OnMinQualityLevelLODCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName QualityLevel)
```

Передаёт управление OnMinQualityLevelLODChanged с аргументами InValue, QualityLevel. Сам вызов записан как отдельная инструкция.

AST · строки 4820–4823

```
4822 Вызывает OnMinQualityLevelLODChanged(InValue, QualityLevel)
```

<a id="sym-1104111"></a>

## FLevelOfDetailSettingsLayout::GetMinQualityLevelLODWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4825 · function

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetMinQualityLevelLODWidget(FName QualityLevelName) const
```

AST · строки 4825–4836

```
4827 Возвращает SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FLevelOfDetailSettingsLayout::GetMinQualityLevelLOD, QualityLevelName) .OnValueChanged(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnMinQualityLevelLODChanged, QualityLevelName) .OnValueCommitted(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnMinQualityLevelLODCommitted, QualityLevelName) .MinValue(0) .MaxValue(MAX_STATIC_MESH_LODS) .ToolTipText(this, &FLevelOfDetailSettingsLayout::GetMinLODTooltip) .IsEnabled(FLevelOfDetailSettingsLayout::GetLODCount() > 1)
```

<a id="sym-1104112"></a>

## FLevelOfDetailSettingsLayout::AddMinLODQualityLevelOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4838 · function

```
bool FLevelOfDetailSettingsLayout::AddMinLODQualityLevelOverride(FName QualityLevelName)
```

AST · строки 4838–4855

```
4840 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMinLODQualityLevelOverride", "Add Min LOD Quality Level Override"));
4841 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4842 Вызывает check(StaticMesh)
4843 Вызывает StaticMesh->Modify()
4844 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevelName);
4845 Если (StaticMesh->GetQualityLevelMinLOD().PerQuality.Find(QLKey) == nullptr)
4847   Объявляет — FPerQualityLevelInt MinLOD = StaticMesh->GetQualityLevelMinLOD();
4848   Объявляет — int32 Value = MinLOD.Default;
4849   Вызывает MinLOD.PerQuality.Add(QLKey, Value)
4850   Вызывает StaticMesh->SetQualityLevelMinLOD(MoveTemp(MinLOD))
4851   Вызывает OnMinQualityLevelLODChanged(Value, QualityLevelName)
4852   Возвращает true
4854 Возвращает false
```

<a id="sym-1104113"></a>

## FLevelOfDetailSettingsLayout::RemoveMinLODQualityLevelOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4857 · function

```
bool FLevelOfDetailSettingsLayout::RemoveMinLODQualityLevelOverride(FName QualityLevelName)
```

AST · строки 4857–4874

```
4859 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveMinLODQualityLevelOverride", "Remove Min LOD Quality Level Override"));
4860 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4861 Вызывает check(StaticMesh)
4862 Вызывает StaticMesh->Modify()
4864 Объявляет — FPerQualityLevelInt MinLOD = StaticMesh->GetQualityLevelMinLOD();
4865 Объявляет — int32 QL = QualityLevelProperty::FNameToQualityLevel(QualityLevelName);
4866 Если (QL != INDEX_NONE && MinLOD.PerQuality.Remove(QL) != 0)
4868   Объявляет — int32 Value = MinLOD.Default;
4869   Вызывает StaticMesh->SetQualityLevelMinLOD(MoveTemp(MinLOD))
4870   Вызывает OnMinQualityLevelLODChanged(Value, QualityLevelName)
4871   Возвращает true
4873 Возвращает false
```

<a id="sym-1104114"></a>

## FLevelOfDetailSettingsLayout::GetMinQualityLevelLODOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4876 · function

```
TArray<FName> FLevelOfDetailSettingsLayout::GetMinQualityLevelLODOverrideNames() const
```

AST · строки 4876–4888

```
4878 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4879 Вызывает check(StaticMesh)
4881 Объявляет — TArray<FName> OverrideNames;
4882 Перебор — for (const TPair<int32, int32>& Pair : StaticMesh->GetQualityLevelMinLOD().PerQuality)
4884   Вызывает OverrideNames.Add(QualityLevelProperty::QualityLevelToFName(Pair.Key))
4886 Вызывает OverrideNames.Sort(FNameLexicalLess())
4887 Возвращает OverrideNames
```

<a id="sym-1104115"></a>

## FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4890 · function

```
void FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasChanged(int32 NewValue,FName QualityLevel)
```

AST · строки 4890–4916

```
4892 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4893 Вызывает check(StaticMesh)
4896 Объявляет — FStaticMeshComponentRecreateRenderStateContext ReregisterContext(StaticMesh, false);
4897 Записывает в NewValue значение FMath::Clamp<int32>(NewValue, -1, MAX_STATIC_MESH_LODS - 1)
4898 Объявляет — FPerQualityLevelInt NoRefStreamingLODBias = StaticMesh->GetNoRefStreamingLODBias();
4899 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevel);
4900 Если (QualityLevel == NAME_None || QLKey == INDEX_NONE)
4902   Записывает в NoRefStreamingLODBias.Default значение NewValue
4904 Иначе
4906   Объявляет — int32* ValuePtr = NoRefStreamingLODBias.PerQuality.Find(QLKey);
4907   Если (ValuePtr != nullptr)
4909     Записывает в *ValuePtr значение NewValue
4912 Вызывает StaticMesh->SetNoRefStreamingLODBias(MoveTemp(NoRefStreamingLODBias))
4913 Вызывает StaticMesh->Modify()
4915 Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104116"></a>

## FLevelOfDetailSettingsLayout::ResetToDefault

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4918 · function

```
FReply FLevelOfDetailSettingsLayout::ResetToDefault()
```

AST · строки 4918–4932

```
4920 Если (GEngine->UseStaticMeshMinLODPerQualityLevels)
4922   Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4923   Вызывает check(StaticMesh)
4925   Объявляет — FPerPlatformInt PlatformMinLOD;
4926   Вызывает StaticMesh->SetMinLOD(MoveTemp(PlatformMinLOD))
4927   Вызывает StaticMesh->Modify()
4929   Вызывает StaticMeshEditor.RefreshTool()
4931 Возвращает FReply::Handled()
```

<a id="sym-1104117"></a>

## FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4934 · function

```
void FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName QualityLevel)
```

Передаёт управление OnNoRefStreamingLODBiasChanged с аргументами InValue, QualityLevel. Сам вызов записан как отдельная инструкция.

AST · строки 4934–4937

```
4936 Вызывает OnNoRefStreamingLODBiasChanged(InValue, QualityLevel)
```

<a id="sym-1104118"></a>

## FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBias

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4939 · function

```
int32 FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBias(FName QualityLevel) const
```

AST · строки 4939–4947

```
4941 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4942 Вызывает check(StaticMesh)
4944 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevel);
4945 Объявляет — const int32* ValuePtr = (QualityLevel == NAME_None) ? nullptr : StaticMesh->GetNoRefStreamingLODBias().PerQuality.Find(QLKey);
4946 Возвращает (ValuePtr != nullptr) ? *ValuePtr : StaticMesh->GetNoRefStreamingLODBias().Default
```

<a id="sym-1104119"></a>

## FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4949 · function

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasWidget(FName QualityLevelName) const
```

AST · строки 4949–4960

```
4951 Возвращает SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBias, QualityLevelName) .OnValueChanged(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasChanged, QualityLevelName) .OnValueCommitted(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasCommitted, QualityLevelName) .MinValue(-1) .MaxValue(MAX_STATIC_MESH_LODS - 1) .ToolTipText(this, &FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasTooltip) .IsEnabled(FLevelOfDetailSettingsLayout::GetLODCount() > 1)
```

<a id="sym-1104120"></a>

## FLevelOfDetailSettingsLayout::AddNoRefStreamingLODBiasOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4962 · function

```
bool FLevelOfDetailSettingsLayout::AddNoRefStreamingLODBiasOverride(FName QualityLevelName)
```

AST · строки 4962–4979

```
4964 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNoRefStreamingLODBiasOverride", "Add NoRef Streaming LOD Bias Override"));
4965 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4966 Вызывает check(StaticMesh)
4967 Вызывает StaticMesh->Modify()
4968 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevelName);
4969 Если (StaticMesh->GetNoRefStreamingLODBias().PerQuality.Find(QLKey) == nullptr)
4971   Объявляет — FPerQualityLevelInt NoRefStreamingLODBias = StaticMesh->GetNoRefStreamingLODBias();
4972   Объявляет — int32 Value = NoRefStreamingLODBias.Default;
4973   Вызывает NoRefStreamingLODBias.PerQuality.Add(QLKey, Value)
4974   Вызывает StaticMesh->SetNoRefStreamingLODBias(MoveTemp(NoRefStreamingLODBias))
4975   Вызывает OnNoRefStreamingLODBiasChanged(Value, QualityLevelName)
4976   Возвращает true
4978 Возвращает false
```

<a id="sym-1104121"></a>

## FLevelOfDetailSettingsLayout::RemoveNoRefStreamingLODBiasOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 4981 · function

```
bool FLevelOfDetailSettingsLayout::RemoveNoRefStreamingLODBiasOverride(FName QualityLevelName)
```

AST · строки 4981–4998

```
4983 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveNoRefStreamingLODBiasOverride", "Remove NoRef Streaming LOD Bias Override"));
4984 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
4985 Вызывает check(StaticMesh)
4986 Вызывает StaticMesh->Modify()
4988 Объявляет — FPerQualityLevelInt NoRefStreamingLODBias = StaticMesh->GetNoRefStreamingLODBias();
4989 Объявляет — int32 QL = QualityLevelProperty::FNameToQualityLevel(QualityLevelName);
4990 Если (QL != INDEX_NONE && NoRefStreamingLODBias.PerQuality.Remove(QL) != 0)
4992   Объявляет — int32 Value = NoRefStreamingLODBias.Default;
4993   Вызывает StaticMesh->SetNoRefStreamingLODBias(MoveTemp(NoRefStreamingLODBias))
4994   Вызывает OnNoRefStreamingLODBiasChanged(Value, QualityLevelName)
4995   Возвращает true
4997 Возвращает false
```

<a id="sym-1104122"></a>

## FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5000 · function

```
TArray<FName> FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasOverrideNames() const
```

AST · строки 5000–5012

```
5002 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5003 Вызывает check(StaticMesh)
5005 Объявляет — TArray<FName> OverrideNames;
5006 Перебор — for (const TPair<int32, int32>& Pair : StaticMesh->GetNoRefStreamingLODBias().PerQuality)
5008   Вызывает OverrideNames.Add(QualityLevelProperty::QualityLevelToFName(Pair.Key))
5010 Вызывает OverrideNames.Sort(FNameLexicalLess())
5011 Возвращает OverrideNames
```

<a id="sym-1104123"></a>

## FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5014 · function

```
FText FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasTooltip() const
```

Возвращает результат LOCTEXT с аргументами "NoRefStreamingLODBiasTooltip", "LOD bias for preloading no-ref mesh LODs. To use platform default, set to -1.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5014–5017

```
5016 Возвращает LOCTEXT("NoRefStreamingLODBiasTooltip", "LOD bias for preloading no-ref mesh LODs. To use platform default, set to -1.")
```

<a id="sym-1104124"></a>

## UpdateStaticMeshNumStreamedLODsHelper

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5020 · function

```
bool UpdateStaticMeshNumStreamedLODsHelper(UStaticMesh * StaticMesh,int32 NewValue,FName Platform)
```

AST · строки 5020–5043

```
5022 Объявляет — bool bWasDifferent = false;
5023 Вызывает StaticMesh->Modify()
5025 Объявляет — FStaticMeshComponentRecreateRenderStateContext ReregisterContext(StaticMesh, false);
5026 Записывает в NewValue значение FMath::Clamp<int32>(NewValue, -1, MAX_STATIC_MESH_LODS)
5027 Если (Platform == NAME_None)
5029   Записывает в bWasDifferent значение StaticMesh->GetNumStreamedLODs().Default != NewValue
5030   Записывает в StaticMesh->GetNumStreamedLODs().Default значение NewValue
5032 Иначе
5034   Объявляет — int32* ValuePtr = StaticMesh->GetNumStreamedLODs().PerPlatform.Find(Platform);
5035   Если (ValuePtr != nullptr)
5037     Записывает в bWasDifferent значение *ValuePtr != NewValue
5038     Записывает в *ValuePtr значение NewValue
5042 Возвращает bWasDifferent
```

<a id="sym-1104125"></a>

## FLevelOfDetailSettingsLayout::OnNumStreamedLODsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5045 · function

```
void FLevelOfDetailSettingsLayout::OnNumStreamedLODsChanged(int32 NewValue,FName Platform)
```

AST · строки 5045–5051

```
5047 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5048 Вызывает check(StaticMesh)
5049 Вызывает UpdateStaticMeshNumStreamedLODsHelper(StaticMesh, NewValue, Platform)
5050 Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104126"></a>

## FLevelOfDetailSettingsLayout::OnNumStreamedLODsCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5053 · function

```
void FLevelOfDetailSettingsLayout::OnNumStreamedLODsCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName Platform)
```

AST · строки 5053–5068

```
5055 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5056 Вызывает check(StaticMesh)
5057 Если (UpdateStaticMeshNumStreamedLODsHelper(StaticMesh, InValue, Platform))
5059   Если (IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::StaticMesh))
5062     Вызывает IStreamingManager::Get().GetRenderAssetStreamingManager().BlockTillAllRequestsFinished()
5065   Вызывает ApplyChanges()
5067 Вызывает StaticMeshEditor.RefreshViewport()
```

<a id="sym-1104127"></a>

## FLevelOfDetailSettingsLayout::GetNumStreamedLODs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5070 · function

```
int32 FLevelOfDetailSettingsLayout::GetNumStreamedLODs(FName Platform) const
```

AST · строки 5070–5077

```
5072 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5073 Вызывает check(StaticMesh)
5075 Объявляет — int32* ValuePtr = (Platform == NAME_None) ? nullptr : StaticMesh->GetNumStreamedLODs().PerPlatform.Find(Platform);
5076 Возвращает (ValuePtr != nullptr) ? *ValuePtr : StaticMesh->GetNumStreamedLODs().Default
```

<a id="sym-1104128"></a>

## FLevelOfDetailSettingsLayout::GetNumStreamedLODsWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5079 · function

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetNumStreamedLODsWidget(FName PlatformGroupName) const
```

AST · строки 5079–5090

```
5081 Возвращает SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FLevelOfDetailSettingsLayout::GetNumStreamedLODs, PlatformGroupName) .OnValueChanged(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnNumStreamedLODsChanged, PlatformGroupName) .OnValueCommitted(const_cast<FLevelOfDetailSettingsLayout*>(this), &FLevelOfDetailSettingsLayout::OnNumStreamedLODsCommitted, PlatformGroupName) .MinValue(-1) .MaxValue(MAX_STATIC_MESH_LODS) .ToolTipText(this, &FLevelOfDetailSettingsLayout::GetNumStreamedLODsTooltip) .IsEnabled(FLevelOfDetailSettingsLayout::GetLODCount() > 1)
```

<a id="sym-1104129"></a>

## FLevelOfDetailSettingsLayout::AddNumStreamedLODsPlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5092 · function

```
bool FLevelOfDetailSettingsLayout::AddNumStreamedLODsPlatformOverride(FName PlatformGroupName)
```

AST · строки 5092–5106

```
5094 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNumStreamedLODsPlatformOverride", "Add NumStreamdLODs Platform Override"));
5095 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5096 Вызывает check(StaticMesh)
5097 Вызывает StaticMesh->Modify()
5098 Если (StaticMesh->GetNumStreamedLODs().PerPlatform.Find(PlatformGroupName) == nullptr)
5100   Объявляет — int32 Value = StaticMesh->GetNumStreamedLODs().Default;
5101   Вызывает StaticMesh->GetNumStreamedLODs().PerPlatform.Add(PlatformGroupName, Value)
5102   Вызывает OnNumStreamedLODsChanged(Value, PlatformGroupName)
5103   Возвращает true
5105 Возвращает false
```

<a id="sym-1104130"></a>

## FLevelOfDetailSettingsLayout::RemoveNumStreamedLODsPlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5108 · function

```
bool FLevelOfDetailSettingsLayout::RemoveNumStreamedLODsPlatformOverride(FName PlatformGroupName)
```

AST · строки 5108–5120

```
5110 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveNumStreamedLODsPlatformOverride", "Remove NumStreamedLODs Platform Override"));
5111 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5112 Вызывает check(StaticMesh)
5113 Вызывает StaticMesh->Modify()
5114 Если (StaticMesh->GetNumStreamedLODs().PerPlatform.Remove(PlatformGroupName) != 0)
5116   Вызывает OnNumStreamedLODsChanged(StaticMesh->GetNumStreamedLODs().Default, PlatformGroupName)
5117   Возвращает true
5119 Возвращает false
```

<a id="sym-1104131"></a>

## FLevelOfDetailSettingsLayout::GetNumStreamedLODsPlatformOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5122 · function

```
TArray<FName> FLevelOfDetailSettingsLayout::GetNumStreamedLODsPlatformOverrideNames() const
```

AST · строки 5122–5130

```
5124 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5125 Вызывает check(StaticMesh)
5126 Объявляет — TArray<FName> KeyArray;
5127 Вызывает StaticMesh->GetNumStreamedLODs().PerPlatform.GenerateKeyArray(KeyArray)
5128 Вызывает KeyArray.Sort(FNameLexicalLess())
5129 Возвращает KeyArray
```

<a id="sym-1104132"></a>

## FLevelOfDetailSettingsLayout::GetNumStreamedLODsTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5132 · function

```
FText FLevelOfDetailSettingsLayout::GetNumStreamedLODsTooltip() const
```

Возвращает результат LOCTEXT с аргументами "NumStreamedLODsTooltip", "If non-negative, the number of LODs that can be streamed. Only has effect if mesh LOD streaming is enabled on the target platform.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5132–5135

```
5134 Возвращает LOCTEXT("NumStreamedLODsTooltip", "If non-negative, the number of LODs that can be streamed. Only has effect if mesh LOD streaming is enabled on the target platform.")
```

<a id="sym-1104133"></a>

## FLevelOfDetailSettingsLayout::GetLODCustomModeNameContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5137 · function

```
FText FLevelOfDetailSettingsLayout::GetLODCustomModeNameContent(int32 LODIndex) const
```

AST · строки 5137–5150

```
5139 Объявляет — int32 CurrentLodIndex = 0;
5140 Если (StaticMeshEditor.GetStaticMeshComponent() != nullptr)
5142   Записывает в CurrentLodIndex значение StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel
5144 Объявляет — int32 RealCurrentLODIndex = (CurrentLodIndex == 0 ? 0 : CurrentLodIndex - 1);
5145 Если (LODIndex == INDEX_NONE)
5147   Возвращает LOCTEXT("GetLODCustomModeNameContent", "Custom")
5149 Возвращает FText::Format(LOCTEXT("GetLODModeNameContent", "LOD{0}"), LODIndex)
```

<a id="sym-1104134"></a>

## FLevelOfDetailSettingsLayout::IsLODCustomModeCheck

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5152 · function

```
ECheckBoxState FLevelOfDetailSettingsLayout::IsLODCustomModeCheck(int32 LODIndex) const
```

AST · строки 5152–5164

```
5154 Объявляет — int32 CurrentLodIndex = 0;
5155 Если (StaticMeshEditor.GetStaticMeshComponent() != nullptr)
5157   Записывает в CurrentLodIndex значение StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel
5159 Если (LODIndex == INDEX_NONE)
5161   Возвращает StaticMeshEditor.GetCustomData(CustomDataKey_LODEditMode) > 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
5163 Возвращает DetailDisplayLODs[LODIndex] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1104135"></a>

## FLevelOfDetailSettingsLayout::SetLODCustomModeCheck

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5166 · function

```
void FLevelOfDetailSettingsLayout::SetLODCustomModeCheck(ECheckBoxState NewState,int32 LODIndex)
```

AST · строки 5166–5216

```
5168 Объявляет — int32 CurrentLodIndex = 0;
5169 Если (StaticMeshEditor.GetStaticMeshComponent() != nullptr)
5171   Записывает в CurrentLodIndex значение StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel
5173 Если (LODIndex == INDEX_NONE)
5175   Если (NewState == ECheckBoxState::Unchecked)
5177     Вызывает StaticMeshEditor.SetCustomData(CustomDataKey_LODEditMode, 0)
5178     Вызывает SectionSettingsWidgets[0]->SetCurrentLOD(CurrentLodIndex)
5179     Цикл — for (int32 DetailLODIndex = 0; DetailLODIndex < MAX_STATIC_MESH_LODS; ++DetailLODIndex)
5181       Если (!LodCategories.IsValidIndex(DetailLODIndex))
5183         Выходит из ближайшего цикла или switch — break;
5185       Вызывает LodCategories[DetailLODIndex]->SetCategoryVisibility(DetailLODIndex == (CurrentLodIndex == 0 ? 0 : CurrentLodIndex-1))
5188   Иначе
5190     Вызывает StaticMeshEditor.SetCustomData(CustomDataKey_LODEditMode, 1)
5191     Вызывает SectionSettingsWidgets[0]->SetCurrentLOD(0)
5194 Иначе
5194   Если (StaticMeshEditor.GetCustomData(CustomDataKey_LODEditMode) > 0)
5196     Записывает в DetailDisplayLODs[LODIndex] значение NewState == ECheckBoxState::Checked
5197     Вызывает StaticMeshEditor.SetCustomData(CustomDataKey_LODVisibilityState + LODIndex, DetailDisplayLODs[LODIndex] ? 1 : 0)
5200 Если (StaticMeshEditor.GetCustomData(CustomDataKey_LODEditMode) > 0)
5202   Цикл — for (int32 DetailLODIndex = 0; DetailLODIndex < MAX_STATIC_MESH_LODS; ++DetailLODIndex)
5204     Если (!LodCategories.IsValidIndex(DetailLODIndex))
5206       Выходит из ближайшего цикла или switch — break;
5208     Вызывает LodCategories[DetailLODIndex]->SetCategoryVisibility(DetailDisplayLODs[DetailLODIndex])
5212 Если (LodCustomCategory != nullptr)
5214   Вызывает LodCustomCategory->SetShowAdvanced(StaticMeshEditor.GetCustomData(CustomDataKey_LODEditMode) > 0)
```

<a id="sym-1104136"></a>

## FLevelOfDetailSettingsLayout::IsLODCustomModeEnable

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5218 · function

```
bool FLevelOfDetailSettingsLayout::IsLODCustomModeEnable(int32 LODIndex) const
```

AST · строки 5218–5226

```
5220 Если (LODIndex == INDEX_NONE)
5223   Возвращает true
5225 Возвращает StaticMeshEditor.GetCustomData(CustomDataKey_LODEditMode) > 0
```

<a id="sym-1104137"></a>

## FLevelOfDetailSettingsLayout::OnGenerateLodComboBoxForLodPicker

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5228 · function

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::OnGenerateLodComboBoxForLodPicker()
```

AST · строки 5228–5242

```
5230 Возвращает SNew(SComboButton) //.Visibility(this, &FLevelOfDetailSettingsLayout::LodComboBoxVisibilityForLodPicker) .IsEnabled(this, &FLevelOfDetailSettingsLayout::IsLodComboBoxEnabledForLodPicker) .OnGetMenuContent(this, &FLevelOfDetailSettingsLayout::OnGenerateLodMenuForLodPicker) .VAlign(VAlign_Center) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FLevelOfDetailSettingsLayout::GetCurrentLodName) .ToolTipText(this, &FLevelOfDetailSettingsLayout::GetCurrentLodTooltip) ]
```

<a id="sym-1104138"></a>

## FLevelOfDetailSettingsLayout::LodComboBoxVisibilityForLodPicker

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5244 · function

```
EVisibility FLevelOfDetailSettingsLayout::LodComboBoxVisibilityForLodPicker() const
```

AST · строки 5244–5252

```
5247 Если (StaticMeshEditor.GetCustomData(CustomDataKey_LODEditMode) > 0)
5249   Возвращает EVisibility::Hidden
5251 Возвращает EVisibility::All
```

<a id="sym-1104139"></a>

## FLevelOfDetailSettingsLayout::IsLodComboBoxEnabledForLodPicker

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5254 · function

```
bool FLevelOfDetailSettingsLayout::IsLodComboBoxEnabledForLodPicker() const
```

AST · строки 5254–5258

```
5257 Возвращает StaticMeshEditor.GetCustomData(CustomDataKey_LODEditMode) <= 0
```

<a id="sym-1104140"></a>

## FLevelOfDetailSettingsLayout::OnGenerateLodMenuForLodPicker

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5260 · function

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::OnGenerateLodMenuForLodPicker()
```

AST · строки 5260–5293

```
5262 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5264 Если (StaticMesh == nullptr)
5266   Возвращает SNullWidget::NullWidget
5269 Объявляет — bool bAutoLod = false;
5270 Если (StaticMeshEditor.GetStaticMeshComponent() != nullptr)
5272   Записывает в bAutoLod значение StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel == 0
5274 Объявляет — const int32 StaticMeshLODCount = StaticMesh->GetNumLODs();
5275 Если (StaticMeshLODCount < 2)
5277   Возвращает SNullWidget::NullWidget
5279 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
5281 Объявляет — FText AutoLodText = FText::FromString((TEXT("LOD Auto")));
5282 Объявляет — FUIAction AutoLodAction(FExecuteAction::CreateSP(this, &FLevelOfDetailSettingsLayout::OnSelectedLODChanged, 0));
5283 Вызывает MenuBuilder.AddMenuEntry(AutoLodText, LOCTEXT("OnGenerateLodMenuForLodPicker_Auto_ToolTip", "With Auto LOD selected, LOD0's properties are visible for editing."), FSlateIcon(), AutoLodAction)
5285 Цикл — for (int32 AllLodIndex = 0; AllLodIndex < StaticMeshLODCount; ++AllLodIndex)
5287   Объявляет — FText LODLevelString = FText::FromString((TEXT("LOD ") + FString::FromInt(AllLodIndex)));
5288   Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &FLevelOfDetailSettingsLayout::OnSelectedLODChanged, AllLodIndex + 1));
5289   Вызывает MenuBuilder.AddMenuEntry(LODLevelString, FText::GetEmpty(), FSlateIcon(), Action)
5292 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1104141"></a>

## FLevelOfDetailSettingsLayout::OnSelectedLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5295 · function

```
void FLevelOfDetailSettingsLayout::OnSelectedLODChanged(int32 NewLodIndex)
```

AST · строки 5295–5317

```
5297 Если (StaticMeshEditor.GetStaticMeshComponent() == nullptr)
5299   Завершает вызов без значения
5301 Объявляет — int32 CurrentDisplayLOD = StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel;
5302 Объявляет — int32 RealNewLOD = NewLodIndex == 0 ? 0 : NewLodIndex - 1;
5304 Если (CurrentDisplayLOD == NewLodIndex || !LodCategories.IsValidIndex(RealNewLOD))
5306   Завершает вызов без значения
5309 Вызывает StaticMeshEditor.GetStaticMeshComponent()->SetForcedLodModel(NewLodIndex)
5312 Вызывает StaticMeshEditor.GetStaticMeshComponent()->SetSectionPreview(INDEX_NONE)
5313 Записывает в StaticMeshEditor.GetStaticMeshComponent()->SelectedEditorSection значение INDEX_NONE
5316 Вызывает StaticMeshEditor.BroadcastOnSelectedLODChanged()
```

<a id="sym-1104142"></a>

## FLevelOfDetailSettingsLayout::GetCurrentLodName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5319 · function

```
FText FLevelOfDetailSettingsLayout::GetCurrentLodName() const
```

AST · строки 5319–5328

```
5321 Объявляет — bool bAutoLod = false;
5322 Если (StaticMeshEditor.GetStaticMeshComponent() != nullptr)
5324   Записывает в bAutoLod значение StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel == 0
5326 Объявляет — int32 CurrentDisplayLOD = bAutoLod ? 0 : StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel - 1;
5327 Возвращает FText::FromString(bAutoLod ? FString(TEXT("LOD Auto")) : (FString(TEXT("LOD ")) + FString::FromInt(CurrentDisplayLOD)))
```

<a id="sym-1104143"></a>

## FLevelOfDetailSettingsLayout::GetCurrentLodTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5330 · function

```
FText FLevelOfDetailSettingsLayout::GetCurrentLodTooltip() const
```

AST · строки 5330–5337

```
5332 Если (StaticMeshEditor.GetStaticMeshComponent() != nullptr && StaticMeshEditor.GetStaticMeshComponent()->ForcedLodModel == 0)
5334   Возвращает LOCTEXT("StaticMeshEditorLODPickerCurrentLODTooltip", "With Auto LOD selected, LOD0's properties are visible for editing")
5336 Возвращает FText::GetEmpty()
```

<a id="sym-1104144"></a>

## FLevelOfDetailSettingsLayout::IsNaniteEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5339 · function

```
bool FLevelOfDetailSettingsLayout::IsNaniteEnabled() const
```

AST · строки 5339–5344

```
5341 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5342 Вызывает check(StaticMesh != nullptr)
5343 Возвращает StaticMesh->IsNaniteEnabled()
```

<a id="sym-1104145"></a>

## FRayTracingProxySettingsLayout::FRayTracingProxySettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5350 · function

```
FRayTracingProxySettingsLayout::FRayTracingProxySettingsLayout(FStaticMeshEditor & InStaticMeshEditor)
```

AST · строки 5350–5356

```
5351 Инициализирует — : StaticMeshEditor(InStaticMeshEditor)
5353 Объявляет — const UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5354 Вызывает check(StaticMesh)
5355 Записывает в RayTracingProxySettings значение StaticMesh->GetRayTracingProxySettings()
```

<a id="sym-1104146"></a>

## FRayTracingProxySettingsLayout::~FRayTracingProxySettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5358 · function

```
FRayTracingProxySettingsLayout::~FRayTracingProxySettingsLayout()
```

AST · строки 5358–5360

```
5359 Пустое тело функции.
```

<a id="sym-1104147"></a>

## FRayTracingProxySettingsLayout::GetSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5362 · function

```
const FMeshRayTracingProxySettings & FRayTracingProxySettingsLayout::GetSettings() const
```

Границы Ctags · строки 5362–5365

```
5364 Возвращает RayTracingProxySettings
```

<a id="sym-1104148"></a>

## FRayTracingProxySettingsLayout::UpdateSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5367 · function

```
void FRayTracingProxySettingsLayout::UpdateSettings(const FMeshRayTracingProxySettings & InSettings)
```

AST · строки 5367–5373

```
5369 Вызывает checkf(!ShouldGenerateRayTracingProxiesByDefault() || RayTracingProxySettings.bEnabled == InSettings.bEnabled, TEXT("RayTracingProxySettings.bEnabled shouldn't be modified when ray tracing proxies are enabled by default."))
5372 Записывает в RayTracingProxySettings значение InSettings
```

<a id="sym-1104149"></a>

## FRayTracingProxySettingsLayout::IsApplyNeeded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5375 · function

```
bool FRayTracingProxySettingsLayout::IsApplyNeeded() const
```

AST · строки 5375–5380

```
5377 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5378 Вызывает check(StaticMesh)
5379 Возвращает StaticMesh->GetRayTracingProxySettings() != RayTracingProxySettings
```

<a id="sym-1104150"></a>

## FRayTracingProxySettingsLayout::ApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5382 · function

```
void FRayTracingProxySettingsLayout::ApplyChanges()
```

AST · строки 5382–5404

```
5384 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5385 Вызывает check(StaticMesh)
5387 Вызывает checkf(!ShouldGenerateRayTracingProxiesByDefault() || StaticMesh->GetRayTracingProxySettings().bEnabled == RayTracingProxySettings.bEnabled, TEXT("RayTracingProxySettings.bEnabled shouldn't be modified when ray tracing proxies are enabled by default."))
5391 Объявляет — FFormatNamedArguments Args;
5392 Вызывает Args.Add(TEXT("StaticMeshName"), FText::FromString(StaticMesh->GetName()))
5393 Объявляет — FScopedSlowTask SlowTask(0, FText::Format(LOCTEXT("ApplyRayTracingChanges", "Applying changes to {StaticMeshName}..."), Args), true);
5394 Вызывает SlowTask.MakeDialog()
5396 Вызывает StaticMesh->Modify()
5397 Вызывает StaticMesh->SetRayTracingProxySettings(RayTracingProxySettings)
5399 Вызывает StaticMesh->NotifyRayTracingProxySettingsChanged()
5403 Вызывает StaticMeshEditor.RefreshTool()
```

<a id="sym-1104151"></a>

## FRayTracingProxySettingsLayout::OnApply

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5406 · function

```
FReply FRayTracingProxySettingsLayout::OnApply()
```

AST · строки 5406–5410

```
5408 Вызывает ApplyChanges()
5409 Возвращает FReply::Handled()
```

<a id="sym-1104152"></a>

## FRayTracingProxySettingsLayout::IsEnabledChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5412 · function

```
ECheckBoxState FRayTracingProxySettingsLayout::IsEnabledChecked() const
```

AST · строки 5412–5421

```
5414 Если (ShouldGenerateRayTracingProxiesByDefault())
5416   Возвращает ShouldEnable() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
5419 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5420 Возвращает RayTracingProxySettings.bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1104153"></a>

## FRayTracingProxySettingsLayout::OnEnabledChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5423 · function

```
void FRayTracingProxySettingsLayout::OnEnabledChanged(ECheckBoxState NewState)
```

AST · строки 5423–5427

```
5425 Вызывает checkf(!ShouldGenerateRayTracingProxiesByDefault(), TEXT("RayTracingProxySettings.bEnabled shouldn't be modified when ray tracing proxies are enabled by default."))
5426 Записывает в RayTracingProxySettings.bEnabled значение NewState == ECheckBoxState::Checked ? true : false
```

<a id="sym-1104154"></a>

## FRayTracingProxySettingsLayout::GetFallbackPercentTriangles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5429 · function

```
float FRayTracingProxySettingsLayout::GetFallbackPercentTriangles() const
```

AST · строки 5429–5432

```
5431 Возвращает RayTracingProxySettings.FallbackPercentTriangles * 100.0f
```

<a id="sym-1104155"></a>

## FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5434 · function

```
void FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesChanged(float NewValue)
```

AST · строки 5434–5437

```
5436 Записывает в RayTracingProxySettings.FallbackPercentTriangles значение NewValue * 0.01f
```

<a id="sym-1104156"></a>

## FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5439 · function

```
void FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 5439–5446

```
5441 Если (FEngineAnalytics::IsAvailable())
5443   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.RayTracingProxySettings"), TEXT("FallbackPercentTriangles"), FString::Printf(TEXT("%.1f"), NewValue))
5445 Вызывает OnFallbackPercentTrianglesChanged(NewValue)
```

<a id="sym-1104157"></a>

## FRayTracingProxySettingsLayout::GetFallbackRelativeError

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5448 · function

```
float FRayTracingProxySettingsLayout::GetFallbackRelativeError() const
```

AST · строки 5448–5451

```
5450 Возвращает RayTracingProxySettings.FallbackRelativeError
```

<a id="sym-1104158"></a>

## FRayTracingProxySettingsLayout::OnFallbackRelativeErrorChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5453 · function

```
void FRayTracingProxySettingsLayout::OnFallbackRelativeErrorChanged(float NewValue)
```

Выполняет присваивание RayTracingProxySettings.FallbackRelativeError из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5453–5456

```
5455 Записывает в RayTracingProxySettings.FallbackRelativeError значение NewValue
```

<a id="sym-1104159"></a>

## FRayTracingProxySettingsLayout::OnFallbackRelativeErrorCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5458 · function

```
void FRayTracingProxySettingsLayout::OnFallbackRelativeErrorCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 5458–5465

```
5460 Если (FEngineAnalytics::IsAvailable())
5462   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.RayTracingProxySettings"), TEXT("FallbackRelativeError"), FString::Printf(TEXT("%.1f"), NewValue))
5464 Вызывает OnFallbackRelativeErrorChanged(NewValue)
```

<a id="sym-1104160"></a>

## FRayTracingProxySettingsLayout::GetFoliageOverOcclusionBias

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5467 · function

```
float FRayTracingProxySettingsLayout::GetFoliageOverOcclusionBias() const
```

AST · строки 5467–5470

```
5469 Возвращает RayTracingProxySettings.FoliageOverOcclusionBias
```

<a id="sym-1104161"></a>

## FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5472 · function

```
void FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasChanged(float NewValue)
```

Выполняет присваивание RayTracingProxySettings.FoliageOverOcclusionBias из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5472–5475

```
5474 Записывает в RayTracingProxySettings.FoliageOverOcclusionBias значение NewValue
```

<a id="sym-1104162"></a>

## FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5477 · function

```
void FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 5477–5484

```
5479 Если (FEngineAnalytics::IsAvailable())
5481   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.RayTracingProxySettings"), TEXT("FoliageOverOcclusionBias"), FString::Printf(TEXT("%.2f"), NewValue))
5483 Вызывает OnFoliageOverOcclusionBiasChanged(NewValue)
```

<a id="sym-1104163"></a>

## FRayTracingProxySettingsLayout::GenerateHeaderRowContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5486 · function

```
void FRayTracingProxySettingsLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 5486–5494

```
5488 Операция — NodeRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("RayTracingProxySettings", "Ray Tracing Proxy Settings")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1104164"></a>

## FRayTracingProxySettingsLayout::ShouldEnable

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5496 · function

```
bool FRayTracingProxySettingsLayout::ShouldEnable() const
```

AST · строки 5496–5500

```
5498 Объявляет — const UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
5499 Возвращает StaticMesh && StaticMesh->bSupportRayTracing && StaticMesh->GetNaniteSettings().bEnabled
```

<a id="sym-1104165"></a>

## FRayTracingProxySettingsLayout::CanToggleEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5502 · function

```
bool FRayTracingProxySettingsLayout::CanToggleEnabled() const
```

AST · строки 5502–5506

```
5505 Возвращает ShouldEnable() && !ShouldGenerateRayTracingProxiesByDefault()
```

<a id="sym-1104166"></a>

## FRayTracingProxySettingsLayout::GenerateChildContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5509 · function

```
void FRayTracingProxySettingsLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 5509–5670

```
5511 Объявляет — TAttribute<bool> CanToggleEnabledAttr = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateRaw(this, &FRayTracingProxySettingsLayout::CanToggleEnabled));
5513 Объявляет — TSharedPtr<SCheckBox> RayTracingProxyEnabledCheck;
5515 Объявляет — FText EnabledRayTracingSupportTooltipText = LOCTEXT("EnabledRayTracingSupportTooltip", "Use dedicated ray tracing proxy mesh instead of reusing the Nanite Fallback Mesh.");
5517 Если (!ShouldEnable())
5519   Объявляет — const FText ExtraTooltipText = LOCTEXT("EnabledRayTracingSupportNaniteOnlyTooltip", "(Currently only supported for Nanite meshes).");
5520   Записывает в EnabledRayTracingSupportTooltipText значение FText::Format(FText::FromString("{0}\n{1}"), EnabledRayTracingSupportTooltipText, ExtraTooltipText)
5522 Иначе
5522   Если (ShouldGenerateRayTracingProxiesByDefault())
5524     Объявляет — const FText ExtraTooltipText = LOCTEXT("EnabledRayTracingSupportProjectOverrideTooltip", "(This setting is being overriden by the project setting \"Generate Ray Tracing Proxies\").");
5525     Записывает в EnabledRayTracingSupportTooltipText значение FText::Format(FText::FromString("{0}\n{1}"), EnabledRayTracingSupportTooltipText, ExtraTooltipText)
5528 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("Enabled", "Enabled")) .RowTag("EnabledRayTracingSupport") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("EnabledRayTracingSupport", "Enable Ray Tracing Proxy Support")) .ToolTipText(EnabledRayTracingSupportTooltipText) ] .ValueContent() [ SAssignNew(RayTracingProxyEnabledCheck, SCheckBox) .IsChecked(this, &FRayTracingProxySettingsLayout::IsEnabledChecked) .OnCheckStateChanged(this, &FRayTracingProxySettingsLayout::OnEnabledChanged) ] .IsEnabled(CanToggleEnabledAttr)
5546 Объявляет — TAttribute<bool> RayTracingProxyEnabledAttr = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda( [this, RayTracingProxyEnabledCheck]() { return ShouldEnable() && RayTracingProxyEnabledCheck->IsChecked(); }));
5553 Объявляет — TSharedRef<FStructOnScope> TempStruct = MakeShared<FStructOnScope>(FMeshRayTracingProxySettings::StaticStruct());
5554 Вызывает FMeshRayTracingProxySettings::StaticStruct()->CopyScriptStruct(TempStruct->GetStructMemory(), &RayTracingProxySettings, 1)
5555 Объявляет — IDetailPropertyRow* PropertyRow = ChildrenBuilder.AddExternalStructureProperty(TempStruct, GET_MEMBER_NAME_CHECKED(FMeshRayTracingProxySettings, FallbackTarget));
5556 Вызывает PropertyRow->GetPropertyHandle()->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda( [this, TempStruct] { FMeshRayTracingProxySettings* TempStruct2 = (FMeshRayTracingProxySettings*)TempStruct->GetStructMemory(); RayTracingProxySettings.FallbackTarget = TempStruct2->FallbackTarget; } ))
5563 Вызывает PropertyRow->GetPropertyHandle()->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateLambda( [this, TempStruct] { FMeshRayTracingProxySettings* TempStruct2 = (FMeshRayTracingProxySettings*)TempStruct->GetStructMemory(); RayTracingProxySettings.FallbackTarget = TempStruct2->FallbackTarget; } ))
5570 Вызывает PropertyRow->IsEnabled(RayTracingProxyEnabledAttr)
5574 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("FallbackTrianglePercent", "Fallback Triangle Percent")) .RowTag("FallbackTrianglePercent") .IsEnabled(RayTracingProxyEnabledAttr) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("FallbackTrianglePercent", "Fallback Triangle Percent")) .ToolTipText(LOCTEXT("FallbackTrianglePercentTooltip", "Reduce until no more than this percentage of triangles remain when generating a fallback\nmesh that will be used anywhere the full detail Nanite data can't,\nincluding platforms that don't support Nanite rendering.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .MaxValue(100.0f) .Value(this, &FRayTracingProxySettingsLayout::GetFallbackPercentTriangles) .OnValueChanged(this, &FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesChanged) .OnValueCommitted(this, &FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesCommitted) ] .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this]() { return RayTracingProxySettings.FallbackTarget == ENaniteFallbackTarget::PercentTriangles ? EVisibility::Visible : EVisibility::Hidden; })))
5602 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("FallbackRelativeError", "Fallback Relative Error")) .RowTag("FallbackRelativeError") .IsEnabled(RayTracingProxyEnabledAttr) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("FallbackRelativeError", "Fallback Relative Error")) .ToolTipText(LOCTEXT("FallbackRelativeErrorTooltip", "Reduce until at least this amount of error is reached relative to its size\nwhen generating a fallback mesh that will be used anywhere the full detail Nanite data can't,\nincluding platforms that don't support Nanite rendering.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .Value(this, &FRayTracingProxySettingsLayout::GetFallbackRelativeError) .OnValueChanged(this, &FRayTracingProxySettingsLayout::OnFallbackRelativeErrorChanged) .OnValueCommitted(this, &FRayTracingProxySettingsLayout::OnFallbackRelativeErrorCommitted) ] .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this]() { return RayTracingProxySettings.FallbackTarget == ENaniteFallbackTarget::RelativeError ? EVisibility::Visible : EVisibility::Hidden; })))
5629 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("FoliageOverOcclusionBias", "Foliage OverOcclusion Bias")) .RowTag("FoliageOverOcclusionBias") .IsEnabled(RayTracingProxyEnabledAttr) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("FoliageOverOcclusionBias", "Foliage OverOcclusion Bias")) .ToolTipText(LOCTEXT("FoliageOverOcclusionBiasTooltip", "A bias to reduce foliage over occlusion in Lumen GI. 0: no adjustment, 1: full strength.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .MaxValue(0.9f) .Value(this, &FRayTracingProxySettingsLayout::GetFoliageOverOcclusionBias) .OnValueChanged(this, &FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasChanged) .OnValueCommitted(this, &FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasCommitted) ]
5653 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("ApplyChanges", "Apply Changes")) .RowTag("ApplyChanges") .ValueContent() .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(this, &FRayTracingProxySettingsLayout::OnApply) .IsEnabled(this, &FRayTracingProxySettingsLayout::IsApplyNeeded) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ApplyChanges", "Apply Changes")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1104167"></a>

## FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce0f02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5548 · function

```
FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce0f02()
```

Лямбда AST · строки 5548–5550

```
5547 Захват лямбды — [this, RayTracingProxyEnabledCheck]
5549 Возвращает ShouldEnable() && RayTracingProxyEnabledCheck->IsChecked()
```

<a id="sym-1104168"></a>

## FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce1002

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5558 · function

```
FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce1002
```

Лямбда AST · строки 5558–5561

```
5557 Захват лямбды — [this, TempStruct]
5559 Объявляет — FMeshRayTracingProxySettings* TempStruct2 = (FMeshRayTracingProxySettings*)TempStruct->GetStructMemory();
5560 Записывает в RayTracingProxySettings.FallbackTarget значение TempStruct2->FallbackTarget
```

<a id="sym-1104169"></a>

## FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce1102

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5565 · function

```
FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce1102
```

Лямбда AST · строки 5565–5568

```
5564 Захват лямбды — [this, TempStruct]
5566 Объявляет — FMeshRayTracingProxySettings* TempStruct2 = (FMeshRayTracingProxySettings*)TempStruct->GetStructMemory();
5567 Записывает в RayTracingProxySettings.FallbackTarget значение TempStruct2->FallbackTarget
```

<a id="sym-1104170"></a>

## FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce1202

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5596 · function

```
FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce1202()
```

Лямбда AST · строки 5596–5598

```
5595 Захват лямбды — [this]
5597 Возвращает RayTracingProxySettings.FallbackTarget == ENaniteFallbackTarget::PercentTriangles ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1104171"></a>

## FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce1302

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 5623 · function

```
FRayTracingProxySettingsLayout::GenerateChildContent::__anon278214ce1302()
```

Лямбда AST · строки 5623–5625

```
5622 Захват лямбды — [this]
5624 Возвращает RayTracingProxySettings.FallbackTarget == ENaniteFallbackTarget::RelativeError ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1104172"></a>

## FStaticMeshDetails::FStaticMeshDetails

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 51 · prototype

```
FStaticMeshDetails::FStaticMeshDetails(class FStaticMeshEditor & InStaticMeshEditor)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103866)

<a id="sym-1104173"></a>

## FStaticMeshDetails::~FStaticMeshDetails

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 52 · prototype

```
FStaticMeshDetails::~FStaticMeshDetails()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103867)

<a id="sym-1104174"></a>

## FStaticMeshDetails::CustomizeDetails

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 55 · prototype

```
void FStaticMeshDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103868)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1104175"></a>

## FStaticMeshDetails::IsApplyNeeded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 58 · prototype

```
bool FStaticMeshDetails::IsApplyNeeded() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103873)

Комментарий исходника

```
@return true if settings have been changed and need to be applied to the static mesh
```

<a id="sym-1104176"></a>

## FStaticMeshDetails::ApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 61 · prototype

```
void FStaticMeshDetails::ApplyChanges()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103874)

Комментарий исходника

```
Applies changes to the static mesh
```

<a id="sym-1104177"></a>

## FStaticMeshDetails::OnInstancedFbxStaticMeshImportDataPropertyIteration

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 83 · prototype

```
void FStaticMeshDetails::OnInstancedFbxStaticMeshImportDataPropertyIteration(IDetailCategoryBuilder & BaseCategory,IDetailGroup * PropertyGroup,TSharedRef<IPropertyHandle> & Property) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103869)

Комментарий исходника

```
Delegate implementation of FOnInstancedPropertyIteration used during DataImport UI construction
```

<a id="sym-1104178"></a>

## FStaticMeshDetails::OnLightmapSettingsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 86 · prototype

```
void FStaticMeshDetails::OnLightmapSettingsChanged()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103870)

Комментарий исходника

```
Delegate to ensure the lightmap settings are always valid.
```

<a id="sym-1104179"></a>

## FStaticMeshDetails::GetVertexOverrideColorEnabledState

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 89 · prototype

```
bool FStaticMeshDetails::GetVertexOverrideColorEnabledState() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103871)

Комментарий исходника

```
Delegate used at runtime to determine the state of the VertexOverrideColor property
```

<a id="sym-1104180"></a>

## SConvexDecomposition::SLATE_BEGIN_ARGS

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 99 · function

```
SConvexDecomposition::SLATE_BEGIN_ARGS(SConvexDecomposition)
```

AST · строки 99–102

```
99 Инициализирует — : _StaticMeshEditorPtr()
101 Пустое тело функции.
```

<a id="sym-1104181"></a>

## SConvexDecomposition::SLATE_ARGUMENT

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 104 · prototype

```
SConvexDecomposition::SLATE_ARGUMENT(TWeakPtr<IStaticMeshEditor>,StaticMeshEditorPtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The Static Mesh Editor this tool is associated with.
```

<a id="sym-1104182"></a>

## SConvexDecomposition::~SConvexDecomposition

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 110 · prototype

```
SConvexDecomposition::~SConvexDecomposition()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103875)

<a id="sym-1104183"></a>

## SConvexDecomposition::OnApplyDecomp

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 114 · prototype

```
FReply SConvexDecomposition::OnApplyDecomp()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103876)

Комментарий исходника

```
Callback when the "Apply" button is clicked.
```

<a id="sym-1104184"></a>

## SConvexDecomposition::OnDefaults

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 117 · prototype

```
FReply SConvexDecomposition::OnDefaults()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103877)

Комментарий исходника

```
Callback when the "Defaults" button is clicked.
```

<a id="sym-1104185"></a>

## SConvexDecomposition::OnHullCountCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 120 · prototype

```
void SConvexDecomposition::OnHullCountCommitted(uint32 InNewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103878)

Комментарий исходника

```
Assigns the accuracy of hulls based on the spinbox's value.
```

<a id="sym-1104186"></a>

## SConvexDecomposition::OnHullCountChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 123 · prototype

```
void SConvexDecomposition::OnHullCountChanged(uint32 InNewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103879)

Комментарий исходника

```
Assigns the accuracy of hulls based on the spinbox's value.
```

<a id="sym-1104187"></a>

## SConvexDecomposition::GetHullPrecision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 126 · prototype

```
uint32 SConvexDecomposition::GetHullPrecision() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103883)

Комментарий исходника

```
Retrieves the precision of hulls created.
```

<a id="sym-1104188"></a>

## SConvexDecomposition::OnHullPrecisionCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 129 · prototype

```
void SConvexDecomposition::OnHullPrecisionCommitted(uint32 InNewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103881)

Комментарий исходника

```
Assigns the precision of hulls based on the spinbox's value.
```

<a id="sym-1104189"></a>

## SConvexDecomposition::OnHullPrecisionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 132 · prototype

```
void SConvexDecomposition::OnHullPrecisionChanged(uint32 InNewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103882)

Комментарий исходника

```
Assigns the precision of hulls based on the spinbox's value.
```

<a id="sym-1104190"></a>

## SConvexDecomposition::GetHullCount

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 135 · prototype

```
uint32 SConvexDecomposition::GetHullCount() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103880)

Комментарий исходника

```
Retrieves the accuracy of hulls created.
```

<a id="sym-1104191"></a>

## SConvexDecomposition::OnVertsPerHullCountCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 138 · prototype

```
void SConvexDecomposition::OnVertsPerHullCountCommitted(int32 InNewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103884)

Комментарий исходника

```
Assigns the max number of hulls based on the spinbox's value.
```

<a id="sym-1104192"></a>

## SConvexDecomposition::OnVertsPerHullCountChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 141 · prototype

```
void SConvexDecomposition::OnVertsPerHullCountChanged(int32 InNewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103885)

Комментарий исходника

```
Assigns the max number of hulls based on the spinbox's value.
```

<a id="sym-1104193"></a>

## SConvexDecomposition::GetVertsPerHullCount

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 148 · prototype

```
int32 SConvexDecomposition::GetVertsPerHullCount() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103886)

Комментарий исходника

```
Retrieves the max number of verts per hull allowed.

@return			The max number of verts per hull selected.
```

<a id="sym-1104194"></a>

## FMeshBuildSettingsLayout::FMeshBuildSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 178 · prototype

```
FMeshBuildSettingsLayout::FMeshBuildSettingsLayout(TSharedRef<FLevelOfDetailSettingsLayout> InParentLODSettings,int32 InLODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103890)

<a id="sym-1104195"></a>

## FMeshBuildSettingsLayout::~FMeshBuildSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 179 · prototype

```
FMeshBuildSettingsLayout::~FMeshBuildSettingsLayout()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103891)

<a id="sym-1104196"></a>

## FMeshBuildSettingsLayout::GetSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 181 · function

```
const FMeshBuildSettings & FMeshBuildSettingsLayout::GetSettings() const
```

Границы Ctags · строки 181–181

```
181 Возвращает BuildSettings
```

<a id="sym-1104197"></a>

## FMeshBuildSettingsLayout::UpdateSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 182 · prototype

```
void FMeshBuildSettingsLayout::UpdateSettings(const FMeshBuildSettings & InSettings)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103896)

<a id="sym-1104198"></a>

## FMeshBuildSettingsLayout::SetOnRebuildChildren

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 186 · function

```
void FMeshBuildSettingsLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1104199"></a>

## FMeshBuildSettingsLayout::GenerateHeaderRowContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 187 · prototype

```
void FMeshBuildSettingsLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103892)

<a id="sym-1104200"></a>

## FMeshBuildSettingsLayout::GenerateChildContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 188 · prototype

```
void FMeshBuildSettingsLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103895)

<a id="sym-1104201"></a>

## FMeshBuildSettingsLayout::Tick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 189 · function

```
void FMeshBuildSettingsLayout::Tick(float DeltaTime)
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1104202"></a>

## FMeshBuildSettingsLayout::RequiresTick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 190 · function

```
bool FMeshBuildSettingsLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–190

```
190 Возвращает false
```

<a id="sym-1104203"></a>

## FMeshBuildSettingsLayout::GetName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 191 · function

```
FName FMeshBuildSettingsLayout::GetName() const
```

AST · строки 191–191

```
191 Объявляет — static FName MeshBuildSettings("MeshBuildSettings");
191 Возвращает MeshBuildSettings
```

<a id="sym-1104204"></a>

## FMeshBuildSettingsLayout::InitiallyCollapsed

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 192 · function

```
bool FMeshBuildSettingsLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 192–192

```
192 Возвращает true
```

<a id="sym-1104205"></a>

## FMeshBuildSettingsLayout::OnApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 194 · prototype

```
FReply FMeshBuildSettingsLayout::OnApplyChanges()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103897)

<a id="sym-1104206"></a>

## FMeshBuildSettingsLayout::ShouldRecomputeNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 195 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldRecomputeNormals() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103898)

<a id="sym-1104207"></a>

## FMeshBuildSettingsLayout::ShouldRecomputeTangents

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 196 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldRecomputeTangents() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103899)

<a id="sym-1104208"></a>

## FMeshBuildSettingsLayout::ShouldUseMikkTSpace

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 197 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldUseMikkTSpace() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103900)

<a id="sym-1104209"></a>

## FMeshBuildSettingsLayout::ShouldComputeWeightedNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 198 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldComputeWeightedNormals() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103901)

<a id="sym-1104210"></a>

## FMeshBuildSettingsLayout::ShouldRemoveDegenerates

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 199 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldRemoveDegenerates() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103902)

<a id="sym-1104211"></a>

## FMeshBuildSettingsLayout::ShouldBuildReversedIndexBuffer

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 200 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldBuildReversedIndexBuffer() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103903)

<a id="sym-1104212"></a>

## FMeshBuildSettingsLayout::ShouldUseHighPrecisionTangentBasis

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 201 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldUseHighPrecisionTangentBasis() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103904)

<a id="sym-1104213"></a>

## FMeshBuildSettingsLayout::ShouldUseFullPrecisionUVs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 202 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldUseFullPrecisionUVs() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103905)

<a id="sym-1104214"></a>

## FMeshBuildSettingsLayout::ShouldUseBackwardsCompatibleF16TruncUVs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 203 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldUseBackwardsCompatibleF16TruncUVs() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103906)

<a id="sym-1104215"></a>

## FMeshBuildSettingsLayout::ShouldGenerateLightmapUVs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 204 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldGenerateLightmapUVs() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103907)

<a id="sym-1104216"></a>

## FMeshBuildSettingsLayout::ShouldGenerateDistanceFieldAsIfTwoSided

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 205 · prototype

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldGenerateDistanceFieldAsIfTwoSided() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103908)

<a id="sym-1104217"></a>

## FMeshBuildSettingsLayout::IsRemoveDegeneratesDisabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 206 · prototype

```
bool FMeshBuildSettingsLayout::IsRemoveDegeneratesDisabled() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103909)

<a id="sym-1104218"></a>

## FMeshBuildSettingsLayout::GetMinLightmapResolution

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 207 · prototype

```
int32 FMeshBuildSettingsLayout::GetMinLightmapResolution() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103910)

<a id="sym-1104219"></a>

## FMeshBuildSettingsLayout::GetSrcLightmapIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 208 · prototype

```
int32 FMeshBuildSettingsLayout::GetSrcLightmapIndex() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103911)

<a id="sym-1104220"></a>

## FMeshBuildSettingsLayout::GetDstLightmapIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 209 · prototype

```
int32 FMeshBuildSettingsLayout::GetDstLightmapIndex() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103912)

<a id="sym-1104221"></a>

## FMeshBuildSettingsLayout::GetBuildScaleX

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 210 · prototype

```
TOptional<float> FMeshBuildSettingsLayout::GetBuildScaleX() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103913)

<a id="sym-1104222"></a>

## FMeshBuildSettingsLayout::GetBuildScaleY

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 211 · prototype

```
TOptional<float> FMeshBuildSettingsLayout::GetBuildScaleY() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103914)

<a id="sym-1104223"></a>

## FMeshBuildSettingsLayout::GetBuildScaleZ

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 212 · prototype

```
TOptional<float> FMeshBuildSettingsLayout::GetBuildScaleZ() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103915)

<a id="sym-1104224"></a>

## FMeshBuildSettingsLayout::GetDistanceFieldResolutionScale

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 213 · prototype

```
float FMeshBuildSettingsLayout::GetDistanceFieldResolutionScale() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103916)

<a id="sym-1104225"></a>

## FMeshBuildSettingsLayout::GetMaxLumenMeshCards

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 214 · prototype

```
int32 FMeshBuildSettingsLayout::GetMaxLumenMeshCards() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103917)

<a id="sym-1104226"></a>

## FMeshBuildSettingsLayout::OnRecomputeNormalsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 216 · prototype

```
void FMeshBuildSettingsLayout::OnRecomputeNormalsChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103918)

<a id="sym-1104227"></a>

## FMeshBuildSettingsLayout::OnRecomputeTangentsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 217 · prototype

```
void FMeshBuildSettingsLayout::OnRecomputeTangentsChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103919)

<a id="sym-1104228"></a>

## FMeshBuildSettingsLayout::OnUseMikkTSpaceChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 218 · prototype

```
void FMeshBuildSettingsLayout::OnUseMikkTSpaceChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103920)

<a id="sym-1104229"></a>

## FMeshBuildSettingsLayout::OnComputeWeightedNormalsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 219 · prototype

```
void FMeshBuildSettingsLayout::OnComputeWeightedNormalsChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103921)

<a id="sym-1104230"></a>

## FMeshBuildSettingsLayout::OnRemoveDegeneratesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 220 · prototype

```
void FMeshBuildSettingsLayout::OnRemoveDegeneratesChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103922)

<a id="sym-1104231"></a>

## FMeshBuildSettingsLayout::OnBuildReversedIndexBufferChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 221 · prototype

```
void FMeshBuildSettingsLayout::OnBuildReversedIndexBufferChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103923)

<a id="sym-1104232"></a>

## FMeshBuildSettingsLayout::OnUseHighPrecisionTangentBasisChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 222 · prototype

```
void FMeshBuildSettingsLayout::OnUseHighPrecisionTangentBasisChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103924)

<a id="sym-1104233"></a>

## FMeshBuildSettingsLayout::OnUseFullPrecisionUVsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 223 · prototype

```
void FMeshBuildSettingsLayout::OnUseFullPrecisionUVsChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103925)

<a id="sym-1104234"></a>

## FMeshBuildSettingsLayout::OnUseBackwardsCompatibleF16TruncUVsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 224 · prototype

```
void FMeshBuildSettingsLayout::OnUseBackwardsCompatibleF16TruncUVsChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103926)

<a id="sym-1104235"></a>

## FMeshBuildSettingsLayout::OnGenerateLightmapUVsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 225 · prototype

```
void FMeshBuildSettingsLayout::OnGenerateLightmapUVsChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103927)

<a id="sym-1104236"></a>

## FMeshBuildSettingsLayout::OnGenerateDistanceFieldAsIfTwoSidedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 226 · prototype

```
void FMeshBuildSettingsLayout::OnGenerateDistanceFieldAsIfTwoSidedChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103928)

<a id="sym-1104237"></a>

## FMeshBuildSettingsLayout::OnMinLightmapResolutionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 227 · prototype

```
void FMeshBuildSettingsLayout::OnMinLightmapResolutionChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103929)

<a id="sym-1104238"></a>

## FMeshBuildSettingsLayout::OnSrcLightmapIndexChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 228 · prototype

```
void FMeshBuildSettingsLayout::OnSrcLightmapIndexChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103930)

<a id="sym-1104239"></a>

## FMeshBuildSettingsLayout::OnDstLightmapIndexChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 229 · prototype

```
void FMeshBuildSettingsLayout::OnDstLightmapIndexChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103931)

<a id="sym-1104240"></a>

## FMeshBuildSettingsLayout::OnBuildScaleXChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 230 · prototype

```
void FMeshBuildSettingsLayout::OnBuildScaleXChanged(float NewScaleX,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103932)

<a id="sym-1104241"></a>

## FMeshBuildSettingsLayout::OnBuildScaleYChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 231 · prototype

```
void FMeshBuildSettingsLayout::OnBuildScaleYChanged(float NewScaleY,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103933)

<a id="sym-1104242"></a>

## FMeshBuildSettingsLayout::OnBuildScaleZChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 232 · prototype

```
void FMeshBuildSettingsLayout::OnBuildScaleZChanged(float NewScaleZ,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103934)

<a id="sym-1104243"></a>

## FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 233 · prototype

```
void FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103935)

<a id="sym-1104244"></a>

## FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 234 · prototype

```
void FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103936)

<a id="sym-1104245"></a>

## FMeshBuildSettingsLayout::GetCurrentDistanceFieldReplacementMeshPath

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 235 · prototype

```
FString FMeshBuildSettingsLayout::GetCurrentDistanceFieldReplacementMeshPath() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103893)

<a id="sym-1104246"></a>

## FMeshBuildSettingsLayout::OnDistanceFieldReplacementMeshSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 236 · prototype

```
void FMeshBuildSettingsLayout::OnDistanceFieldReplacementMeshSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103894)

<a id="sym-1104247"></a>

## FMeshBuildSettingsLayout::OnMaxLumenMeshCardsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 237 · prototype

```
void FMeshBuildSettingsLayout::OnMaxLumenMeshCardsChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103937)

<a id="sym-1104248"></a>

## FMeshBuildSettingsLayout::OnMaxLumenMeshCardsCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 238 · prototype

```
void FMeshBuildSettingsLayout::OnMaxLumenMeshCardsCommitted(int32 NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103938)

<a id="sym-1104249"></a>

## FMeshReductionSettingsLayout::FMeshReductionSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 249 · prototype

```
FMeshReductionSettingsLayout::FMeshReductionSettingsLayout(TSharedRef<FLevelOfDetailSettingsLayout> InParentLODSettings,int32 InCurrentLODIndex,bool InCanReduceMyself)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103939)

<a id="sym-1104250"></a>

## FMeshReductionSettingsLayout::~FMeshReductionSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 250 · prototype

```
FMeshReductionSettingsLayout::~FMeshReductionSettingsLayout()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103940)

<a id="sym-1104251"></a>

## FMeshReductionSettingsLayout::GetSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 252 · prototype

```
const FMeshReductionSettings & FMeshReductionSettingsLayout::GetSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1104252"></a>

## FMeshReductionSettingsLayout::UpdateSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 253 · prototype

```
void FMeshReductionSettingsLayout::UpdateSettings(const FMeshReductionSettings & InSettings)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103947)

<a id="sym-1104253"></a>

## FMeshReductionSettingsLayout::SetOnRebuildChildren

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 256 · function

```
void FMeshReductionSettingsLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1104254"></a>

## FMeshReductionSettingsLayout::GenerateHeaderRowContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 257 · prototype

```
void FMeshReductionSettingsLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103941)

<a id="sym-1104255"></a>

## FMeshReductionSettingsLayout::GenerateChildContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 258 · prototype

```
void FMeshReductionSettingsLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1104256"></a>

## FMeshReductionSettingsLayout::Tick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 259 · function

```
void FMeshReductionSettingsLayout::Tick(float DeltaTime)
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-1104257"></a>

## FMeshReductionSettingsLayout::RequiresTick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 260 · function

```
bool FMeshReductionSettingsLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 260–260

```
260 Возвращает false
```

<a id="sym-1104258"></a>

## FMeshReductionSettingsLayout::GetName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 261 · function

```
FName FMeshReductionSettingsLayout::GetName() const
```

AST · строки 261–261

```
261 Объявляет — static FName MeshReductionSettings("MeshReductionSettings");
261 Возвращает MeshReductionSettings
```

<a id="sym-1104259"></a>

## FMeshReductionSettingsLayout::InitiallyCollapsed

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 262 · function

```
bool FMeshReductionSettingsLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 262–262

```
262 Возвращает true
```

<a id="sym-1104260"></a>

## FMeshReductionSettingsLayout::OnApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 264 · prototype

```
FReply FMeshReductionSettingsLayout::OnApplyChanges()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103948)

<a id="sym-1104261"></a>

## FMeshReductionSettingsLayout::GetPercentTriangles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 267 · prototype

```
float FMeshReductionSettingsLayout::GetPercentTriangles() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103949)

Комментарий исходника

```
used by native tool and simplygon
```

<a id="sym-1104262"></a>

## FMeshReductionSettingsLayout::GetMaxNumOfPercentTriangles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 268 · prototype

```
uint32 FMeshReductionSettingsLayout::GetMaxNumOfPercentTriangles() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103950)

<a id="sym-1104263"></a>

## FMeshReductionSettingsLayout::GetPercentVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 271 · prototype

```
float FMeshReductionSettingsLayout::GetPercentVertices() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103951)

Комментарий исходника

```
used by native quadric simplifier
```

<a id="sym-1104264"></a>

## FMeshReductionSettingsLayout::GetMaxNumOfPercentVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 272 · prototype

```
uint32 FMeshReductionSettingsLayout::GetMaxNumOfPercentVertices() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103952)

<a id="sym-1104265"></a>

## FMeshReductionSettingsLayout::GetMaxDeviation

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 275 · prototype

```
float FMeshReductionSettingsLayout::GetMaxDeviation() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103953)

Комментарий исходника

```
used by simplygon only
```

<a id="sym-1104266"></a>

## FMeshReductionSettingsLayout::GetPixelError

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 276 · prototype

```
float FMeshReductionSettingsLayout::GetPixelError() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103954)

<a id="sym-1104267"></a>

## FMeshReductionSettingsLayout::GetWeldingThreshold

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 277 · prototype

```
float FMeshReductionSettingsLayout::GetWeldingThreshold() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103955)

<a id="sym-1104268"></a>

## FMeshReductionSettingsLayout::ShouldRecalculateNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 278 · prototype

```
ECheckBoxState FMeshReductionSettingsLayout::ShouldRecalculateNormals() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103956)

<a id="sym-1104269"></a>

## FMeshReductionSettingsLayout::GetHardAngleThreshold

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 279 · prototype

```
float FMeshReductionSettingsLayout::GetHardAngleThreshold() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103957)

<a id="sym-1104270"></a>

## FMeshReductionSettingsLayout::OnPercentTrianglesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 282 · prototype

```
void FMeshReductionSettingsLayout::OnPercentTrianglesChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103958)

Комментарий исходника

```
used by native tool and simplygon
```

<a id="sym-1104271"></a>

## FMeshReductionSettingsLayout::OnPercentTrianglesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 283 · prototype

```
void FMeshReductionSettingsLayout::OnPercentTrianglesCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103960)

<a id="sym-1104272"></a>

## FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 284 · prototype

```
void FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesChanged(uint32 NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103962)

<a id="sym-1104273"></a>

## FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 285 · prototype

```
void FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103963)

<a id="sym-1104274"></a>

## FMeshReductionSettingsLayout::OnPercentVerticesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 288 · prototype

```
void FMeshReductionSettingsLayout::OnPercentVerticesChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103959)

Комментарий исходника

```
Used by native code only
```

<a id="sym-1104275"></a>

## FMeshReductionSettingsLayout::OnPercentVerticesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 289 · prototype

```
void FMeshReductionSettingsLayout::OnPercentVerticesCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103961)

<a id="sym-1104276"></a>

## FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 290 · prototype

```
void FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesChanged(uint32 NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103964)

<a id="sym-1104277"></a>

## FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 291 · prototype

```
void FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103965)

<a id="sym-1104278"></a>

## FMeshReductionSettingsLayout::OnMaxDeviationChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 295 · prototype

```
void FMeshReductionSettingsLayout::OnMaxDeviationChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103966)

Комментарий исходника

```
used by simplygon only
```

<a id="sym-1104279"></a>

## FMeshReductionSettingsLayout::OnMaxDeviationCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 296 · prototype

```
void FMeshReductionSettingsLayout::OnMaxDeviationCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103967)

<a id="sym-1104280"></a>

## FMeshReductionSettingsLayout::OnPixelErrorChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 297 · prototype

```
void FMeshReductionSettingsLayout::OnPixelErrorChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103968)

<a id="sym-1104281"></a>

## FMeshReductionSettingsLayout::OnPixelErrorCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 298 · prototype

```
void FMeshReductionSettingsLayout::OnPixelErrorCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103969)

<a id="sym-1104282"></a>

## FMeshReductionSettingsLayout::OnRecalculateNormalsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 299 · prototype

```
void FMeshReductionSettingsLayout::OnRecalculateNormalsChanged(ECheckBoxState NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103972)

<a id="sym-1104283"></a>

## FMeshReductionSettingsLayout::OnWeldingThresholdChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 302 · prototype

```
void FMeshReductionSettingsLayout::OnWeldingThresholdChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103970)

Комментарий исходника

```
used by native tool and simplygon
```

<a id="sym-1104284"></a>

## FMeshReductionSettingsLayout::OnWeldingThresholdCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 303 · prototype

```
void FMeshReductionSettingsLayout::OnWeldingThresholdCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103971)

<a id="sym-1104285"></a>

## FMeshReductionSettingsLayout::OnHardAngleThresholdChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 306 · prototype

```
void FMeshReductionSettingsLayout::OnHardAngleThresholdChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103973)

Комментарий исходника

```
used by simplygon only
```

<a id="sym-1104286"></a>

## FMeshReductionSettingsLayout::OnHardAngleThresholdCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 307 · prototype

```
void FMeshReductionSettingsLayout::OnHardAngleThresholdCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103974)

<a id="sym-1104287"></a>

## FMeshReductionSettingsLayout::OnSilhouetteImportanceChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 309 · prototype

```
void FMeshReductionSettingsLayout::OnSilhouetteImportanceChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103975)

<a id="sym-1104288"></a>

## FMeshReductionSettingsLayout::OnTextureImportanceChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 310 · prototype

```
void FMeshReductionSettingsLayout::OnTextureImportanceChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103976)

<a id="sym-1104289"></a>

## FMeshReductionSettingsLayout::OnShadingImportanceChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 311 · prototype

```
void FMeshReductionSettingsLayout::OnShadingImportanceChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103977)

<a id="sym-1104290"></a>

## FMeshReductionSettingsLayout::OnTerminationCriterionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 314 · prototype

```
void FMeshReductionSettingsLayout::OnTerminationCriterionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103978)

Комментарий исходника

```
Used by native tool only.
```

<a id="sym-1104291"></a>

## FMeshReductionSettingsLayout::UseNativeToolLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 317 · prototype

```
bool FMeshReductionSettingsLayout::UseNativeToolLayout() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103942)

Комментарий исходника

```
Are we using our tool, or simplygon?  The tool is only changed during editor restarts
```

<a id="sym-1104292"></a>

## FMeshReductionSettingsLayout::GetTriangleCriterionVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 319 · prototype

```
EVisibility FMeshReductionSettingsLayout::GetTriangleCriterionVisibility() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103943)

<a id="sym-1104293"></a>

## FMeshReductionSettingsLayout::GetVertexCriterionVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 320 · prototype

```
EVisibility FMeshReductionSettingsLayout::GetVertexCriterionVisibility() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103944)

<a id="sym-1104294"></a>

## FMeshReductionSettingsLayout::GetBaseLODIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 322 · prototype

```
TOptional<int32> FMeshReductionSettingsLayout::GetBaseLODIndex() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103979)

<a id="sym-1104295"></a>

## FMeshReductionSettingsLayout::SetBaseLODIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 323 · prototype

```
void FMeshReductionSettingsLayout::SetBaseLODIndex(int32 NewLODBaseIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103980)

<a id="sym-1104296"></a>

## FMeshSectionSettingsLayout::FMeshSectionSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 348 · function

```
FMeshSectionSettingsLayout::FMeshSectionSettingsLayout(IStaticMeshEditor & InStaticMeshEditor,int32 InLODIndex,TArray<class IDetailCategoryBuilder * > & InLodCategories)
```

AST · строки 348–352

```
349 Инициализирует — : StaticMeshEditor( InStaticMeshEditor ) , LODIndex( InLODIndex ) , LodCategoriesPtr(&InLodCategories)
352 Пустое тело функции.
```

<a id="sym-1104297"></a>

## FMeshSectionSettingsLayout::~FMeshSectionSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 354 · prototype

```
FMeshSectionSettingsLayout::~FMeshSectionSettingsLayout()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103981)

<a id="sym-1104298"></a>

## FMeshSectionSettingsLayout::AddToCategory

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 356 · prototype

```
void FMeshSectionSettingsLayout::AddToCategory(IDetailCategoryBuilder & CategoryBuilder)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103983)

<a id="sym-1104299"></a>

## FMeshSectionSettingsLayout::SetCurrentLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 358 · prototype

```
void FMeshSectionSettingsLayout::SetCurrentLOD(int32 NewLodIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104011)

<a id="sym-1104300"></a>

## FMeshSectionSettingsLayout::GetStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 362 · prototype

```
UStaticMesh & FMeshSectionSettingsLayout::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103982)

<a id="sym-1104301"></a>

## FMeshSectionSettingsLayout::OnCopySectionList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 364 · prototype

```
void FMeshSectionSettingsLayout::OnCopySectionList(int32 CurrentLODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103984)

<a id="sym-1104302"></a>

## FMeshSectionSettingsLayout::OnCanCopySectionList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 365 · prototype

```
bool FMeshSectionSettingsLayout::OnCanCopySectionList(int32 CurrentLODIndex) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103985)

<a id="sym-1104303"></a>

## FMeshSectionSettingsLayout::OnPasteSectionList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 366 · prototype

```
void FMeshSectionSettingsLayout::OnPasteSectionList(int32 CurrentLODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103986)

<a id="sym-1104304"></a>

## FMeshSectionSettingsLayout::OnCopySectionItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 368 · prototype

```
void FMeshSectionSettingsLayout::OnCopySectionItem(int32 CurrentLODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103987)

<a id="sym-1104305"></a>

## FMeshSectionSettingsLayout::OnCanCopySectionItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 369 · prototype

```
bool FMeshSectionSettingsLayout::OnCanCopySectionItem(int32 CurrentLODIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103988)

<a id="sym-1104306"></a>

## FMeshSectionSettingsLayout::OnPasteSectionItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 370 · prototype

```
void FMeshSectionSettingsLayout::OnPasteSectionItem(int32 CurrentLODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103989)

<a id="sym-1104307"></a>

## FMeshSectionSettingsLayout::OnGetSectionsForView

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 377 · prototype

```
void FMeshSectionSettingsLayout::OnGetSectionsForView(class ISectionListBuilder & OutSections,int32 ForLODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103990)

Комментарий исходника

```
Called by the material list widget when we need to get new materials for the list

@param OutMaterials	Handle to a material list builder that materials should be added to
```

<a id="sym-1104308"></a>

## FMeshSectionSettingsLayout::OnSectionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 387 · prototype

```
void FMeshSectionSettingsLayout::OnSectionChanged(int32 ForLODIndex,int32 SectionIndex,int32 NewMaterialSlotIndex,FName NewMaterialSlotName)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103991)

Комментарий исходника

```
Called when a user drags a new material over a list item to replace it

@param NewMaterial	The material that should replace the existing material
@param PrevMaterial	The material that should be replaced
@param SlotIndex		The index of the slot on the component where materials should be replaces
@param bReplaceAll	If true all materials in the slot should be replaced not just ones using PrevMaterial
```

<a id="sym-1104309"></a>

## FMeshSectionSettingsLayout::OnGenerateCustomNameWidgetsForSection

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 395 · prototype

```
TSharedRef<SWidget> FMeshSectionSettingsLayout::OnGenerateCustomNameWidgetsForSection(int32 ForLODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103992)

Комментарий исходника

```
Called by the material list widget on generating each name widget

@param Material		The material that is being displayed
@param SlotIndex		The index of the material slot
```

<a id="sym-1104310"></a>

## FMeshSectionSettingsLayout::OnGenerateCustomSectionWidgetsForSection

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 403 · prototype

```
TSharedRef<SWidget> FMeshSectionSettingsLayout::OnGenerateCustomSectionWidgetsForSection(int32 ForLODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103993)

Комментарий исходника

```
Called by the material list widget on generating each thumbnail widget

@param Material		The material that is being displayed
@param SlotIndex		The index of the material slot
```

<a id="sym-1104311"></a>

## FMeshSectionSettingsLayout::IsSectionVisibleInRayTracing

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 405 · prototype

```
ECheckBoxState FMeshSectionSettingsLayout::IsSectionVisibleInRayTracing(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103994)

<a id="sym-1104312"></a>

## FMeshSectionSettingsLayout::OnSectionVisibleInRayTracingChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 406 · prototype

```
void FMeshSectionSettingsLayout::OnSectionVisibleInRayTracingChanged(ECheckBoxState NewState,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103995)

<a id="sym-1104313"></a>

## FMeshSectionSettingsLayout::DoesSectionAffectDistanceFieldLighting

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 408 · prototype

```
ECheckBoxState FMeshSectionSettingsLayout::DoesSectionAffectDistanceFieldLighting(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103996)

<a id="sym-1104314"></a>

## FMeshSectionSettingsLayout::OnSectionAffectDistanceFieldLightingChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 409 · prototype

```
void FMeshSectionSettingsLayout::OnSectionAffectDistanceFieldLightingChanged(ECheckBoxState NewState,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103997)

<a id="sym-1104315"></a>

## FMeshSectionSettingsLayout::IsSectionOpaque

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 411 · prototype

```
ECheckBoxState FMeshSectionSettingsLayout::IsSectionOpaque(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103998)

<a id="sym-1104316"></a>

## FMeshSectionSettingsLayout::OnSectionForceOpaqueFlagChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 412 · prototype

```
void FMeshSectionSettingsLayout::OnSectionForceOpaqueFlagChanged(ECheckBoxState NewState,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103999)

<a id="sym-1104317"></a>

## FMeshSectionSettingsLayout::DoesSectionCastShadow

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 414 · prototype

```
ECheckBoxState FMeshSectionSettingsLayout::DoesSectionCastShadow(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1104000)

<a id="sym-1104318"></a>

## FMeshSectionSettingsLayout::OnSectionCastShadowChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 415 · prototype

```
void FMeshSectionSettingsLayout::OnSectionCastShadowChanged(ECheckBoxState NewState,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104001)

<a id="sym-1104319"></a>

## FMeshSectionSettingsLayout::DoesSectionCollide

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 416 · prototype

```
ECheckBoxState FMeshSectionSettingsLayout::DoesSectionCollide(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104004)

<a id="sym-1104320"></a>

## FMeshSectionSettingsLayout::SectionCollisionEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 417 · prototype

```
bool FMeshSectionSettingsLayout::SectionCollisionEnabled() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104002)

<a id="sym-1104321"></a>

## FMeshSectionSettingsLayout::GetCollisionEnabledToolTip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 418 · prototype

```
FText FMeshSectionSettingsLayout::GetCollisionEnabledToolTip() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104003)

<a id="sym-1104322"></a>

## FMeshSectionSettingsLayout::OnSectionCollisionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 419 · prototype

```
void FMeshSectionSettingsLayout::OnSectionCollisionChanged(ECheckBoxState NewState,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104005)

<a id="sym-1104323"></a>

## FMeshSectionSettingsLayout::IsSectionHighlighted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 421 · prototype

```
ECheckBoxState FMeshSectionSettingsLayout::IsSectionHighlighted(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104006)

<a id="sym-1104324"></a>

## FMeshSectionSettingsLayout::OnSectionHighlightedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 422 · prototype

```
void FMeshSectionSettingsLayout::OnSectionHighlightedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104007)

<a id="sym-1104325"></a>

## FMeshSectionSettingsLayout::IsSectionIsolatedEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 423 · prototype

```
ECheckBoxState FMeshSectionSettingsLayout::IsSectionIsolatedEnabled(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104008)

<a id="sym-1104326"></a>

## FMeshSectionSettingsLayout::OnSectionIsolatedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 424 · prototype

```
void FMeshSectionSettingsLayout::OnSectionIsolatedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104009)

<a id="sym-1104327"></a>

## FMeshSectionSettingsLayout::CallPostEditChange

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 426 · prototype

```
void FMeshSectionSettingsLayout::CallPostEditChange(FProperty * PropertyChanged=nullptr)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104010)

<a id="sym-1104328"></a>

## FMeshSectionSettingsLayout::UpdateLODCategoryVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 427 · prototype

```
void FMeshSectionSettingsLayout::UpdateLODCategoryVisibility()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104012)

<a id="sym-1104329"></a>

## FSectionLocalizer::FSectionLocalizer

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 437 · function

```
FSectionLocalizer::FSectionLocalizer(int32 InLODIndex,int32 InSectionIndex)
```

AST · строки 437–440

```
438 Инициализирует — : LODIndex(InLODIndex) , SectionIndex(InSectionIndex)
440 Пустое тело функции.
```

<a id="sym-1104330"></a>

## FSectionLocalizer::operator ==

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 442 · function

```
bool FSectionLocalizer::operator ==(const FSectionLocalizer & Other) const
```

AST · строки 442–445

```
444 Возвращает (LODIndex == Other.LODIndex && SectionIndex == Other.SectionIndex)
```

<a id="sym-1104331"></a>

## FSectionLocalizer::operator !=

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 447 · function

```
bool FSectionLocalizer::operator !=(const FSectionLocalizer & Other) const
```

AST · строки 447–450

```
449 Возвращает !((*this) == Other)
```

<a id="sym-1104332"></a>

## FMeshMaterialsLayout::FMeshMaterialsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 460 · function

```
FMeshMaterialsLayout::FMeshMaterialsLayout(IStaticMeshEditor & InStaticMeshEditor)
```

AST · строки 460–464

```
461 Инициализирует — : StaticMeshEditor(InStaticMeshEditor)
463 Записывает в bDeleteWarningConsumed значение false
```

<a id="sym-1104333"></a>

## FMeshMaterialsLayout::~FMeshMaterialsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 466 · prototype

```
FMeshMaterialsLayout::~FMeshMaterialsLayout()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104013)

<a id="sym-1104334"></a>

## FMeshMaterialsLayout::AddToCategory

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 468 · prototype

```
void FMeshMaterialsLayout::AddToCategory(IDetailCategoryBuilder & CategoryBuilder,const TArray<FAssetData> & AssetDataArray)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104015)

<a id="sym-1104335"></a>

## FMeshMaterialsLayout::GetStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 471 · prototype

```
UStaticMesh & FMeshMaterialsLayout::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104014)

<a id="sym-1104336"></a>

## FMeshMaterialsLayout::AddMaterialSlot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 472 · prototype

```
FReply FMeshMaterialsLayout::AddMaterialSlot()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104022)

<a id="sym-1104337"></a>

## FMeshMaterialsLayout::GetMaterialArrayText

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 473 · prototype

```
FText FMeshMaterialsLayout::GetMaterialArrayText() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104023)

<a id="sym-1104338"></a>

## FMeshMaterialsLayout::GetMaterials

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 475 · prototype

```
void FMeshMaterialsLayout::GetMaterials(class IMaterialListBuilder & ListBuilder)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104024)

<a id="sym-1104339"></a>

## FMeshMaterialsLayout::OnMaterialChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 476 · prototype

```
void FMeshMaterialsLayout::OnMaterialChanged(UMaterialInterface * NewMaterial,UMaterialInterface * PrevMaterial,int32 SlotIndex,bool bReplaceAll)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104025)

<a id="sym-1104340"></a>

## FMeshMaterialsLayout::OnGenerateWidgetsForMaterial

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 477 · prototype

```
TSharedRef<SWidget> FMeshMaterialsLayout::OnGenerateWidgetsForMaterial(UMaterialInterface * Material,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104026)

<a id="sym-1104341"></a>

## FMeshMaterialsLayout::OnGenerateNameWidgetsForMaterial

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 478 · prototype

```
TSharedRef<SWidget> FMeshMaterialsLayout::OnGenerateNameWidgetsForMaterial(UMaterialInterface * Material,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104027)

<a id="sym-1104342"></a>

## FMeshMaterialsLayout::OnGenerateMaterialListExtraBottomWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 487 · prototype

```
TSharedRef<SWidget> FMeshMaterialsLayout::OnGenerateMaterialListExtraBottomWidget(UMaterialInterface * Material,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104028)

Комментарий исходника

```
Called by the material list widget on generating each thumbnail widget
Those generated widget will be stack under the material list row

@param Material		The material that is being displayed
@param SlotIndex		The index of the material slot
```

<a id="sym-1104343"></a>

## FMeshMaterialsLayout::OnMaterialSlotOverlayMaterialChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 490 · prototype

```
void FMeshMaterialsLayout::OnMaterialSlotOverlayMaterialChanged(UMaterialInterface * NewOverlayMaterial,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104031)

Комментарий исходника

```
Call when user change the material slot overlay material.
```

<a id="sym-1104344"></a>

## FMeshMaterialsLayout::OnResetMaterialToDefaultClicked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 492 · prototype

```
void FMeshMaterialsLayout::OnResetMaterialToDefaultClicked(UMaterialInterface * Material,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104036)

<a id="sym-1104345"></a>

## FMeshMaterialsLayout::IsMaterialHighlighted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 494 · prototype

```
ECheckBoxState FMeshMaterialsLayout::IsMaterialHighlighted(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104032)

<a id="sym-1104346"></a>

## FMeshMaterialsLayout::OnMaterialHighlightedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 495 · prototype

```
void FMeshMaterialsLayout::OnMaterialHighlightedChanged(ECheckBoxState NewState,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104033)

<a id="sym-1104347"></a>

## FMeshMaterialsLayout::IsMaterialIsolatedEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 496 · prototype

```
ECheckBoxState FMeshMaterialsLayout::IsMaterialIsolatedEnabled(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104034)

<a id="sym-1104348"></a>

## FMeshMaterialsLayout::OnMaterialIsolatedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 497 · prototype

```
void FMeshMaterialsLayout::OnMaterialIsolatedChanged(ECheckBoxState NewState,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104035)

<a id="sym-1104349"></a>

## FMeshMaterialsLayout::GetOriginalImportMaterialNameText

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 499 · prototype

```
FText FMeshMaterialsLayout::GetOriginalImportMaterialNameText(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104037)

<a id="sym-1104350"></a>

## FMeshMaterialsLayout::GetMaterialNameText

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 500 · prototype

```
FText FMeshMaterialsLayout::GetMaterialNameText(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104038)

<a id="sym-1104351"></a>

## FMeshMaterialsLayout::OnMaterialNameCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 501 · prototype

```
void FMeshMaterialsLayout::OnMaterialNameCommitted(const FText & InValue,ETextCommit::Type CommitType,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104039)

<a id="sym-1104352"></a>

## FMeshMaterialsLayout::CanDeleteMaterialSlot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 502 · prototype

```
bool FMeshMaterialsLayout::CanDeleteMaterialSlot(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104040)

<a id="sym-1104353"></a>

## FMeshMaterialsLayout::OnDeleteMaterialSlot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 503 · prototype

```
void FMeshMaterialsLayout::OnDeleteMaterialSlot(int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104041)

<a id="sym-1104354"></a>

## FMeshMaterialsLayout::OnGetMaterialSlotUsedByMenuContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 504 · prototype

```
TSharedRef<SWidget> FMeshMaterialsLayout::OnGetMaterialSlotUsedByMenuContent(int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104042)

<a id="sym-1104355"></a>

## FMeshMaterialsLayout::GetFirstMaterialSlotUsedBySection

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 505 · prototype

```
FText FMeshMaterialsLayout::GetFirstMaterialSlotUsedBySection(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104043)

<a id="sym-1104356"></a>

## FMeshMaterialsLayout::OnMaterialListDirty

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 508 · prototype

```
bool FMeshMaterialsLayout::OnMaterialListDirty()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104044)

Комментарий исходника

```
If the material list is dirty this function will return true
```

<a id="sym-1104357"></a>

## FMeshMaterialsLayout::IsShadowCastingEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 510 · prototype

```
ECheckBoxState FMeshMaterialsLayout::IsShadowCastingEnabled(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104045)

<a id="sym-1104358"></a>

## FMeshMaterialsLayout::OnShadowCastingChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 511 · prototype

```
void FMeshMaterialsLayout::OnShadowCastingChanged(ECheckBoxState NewState,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104046)

<a id="sym-1104359"></a>

## FMeshMaterialsLayout::GetOverrideUVDensityVisibililty

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 513 · prototype

```
EVisibility FMeshMaterialsLayout::GetOverrideUVDensityVisibililty() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104047)

<a id="sym-1104360"></a>

## FMeshMaterialsLayout::IsUVDensityOverridden

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 514 · prototype

```
ECheckBoxState FMeshMaterialsLayout::IsUVDensityOverridden(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104048)

<a id="sym-1104361"></a>

## FMeshMaterialsLayout::OnOverrideUVDensityChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 515 · prototype

```
void FMeshMaterialsLayout::OnOverrideUVDensityChanged(ECheckBoxState NewState,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104049)

<a id="sym-1104362"></a>

## FMeshMaterialsLayout::GetUVDensityVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 517 · prototype

```
EVisibility FMeshMaterialsLayout::GetUVDensityVisibility(int32 SlotIndex,int32 UVChannelIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104050)

<a id="sym-1104363"></a>

## FMeshMaterialsLayout::GetUVDensityValue

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 518 · prototype

```
TOptional<float> FMeshMaterialsLayout::GetUVDensityValue(int32 SlotIndex,int32 UVChannelIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104051)

<a id="sym-1104364"></a>

## FMeshMaterialsLayout::SetUVDensityValue

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 519 · prototype

```
void FMeshMaterialsLayout::SetUVDensityValue(float InDensity,ETextCommit::Type CommitType,int32 SlotIndex,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104052)

<a id="sym-1104365"></a>

## FMeshMaterialsLayout::GetUVDensitySlot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 521 · prototype

```
SVerticalBox::FSlot & FMeshMaterialsLayout::GetUVDensitySlot(int32 SlotIndex,int32 UVChannelIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1104366"></a>

## FMeshMaterialsLayout::CallPostEditChange

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 523 · prototype

```
void FMeshMaterialsLayout::CallPostEditChange(FProperty * PropertyChanged=nullptr)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104053)

<a id="sym-1104367"></a>

## FMeshMaterialsLayout::OnCopyMaterialList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 525 · prototype

```
void FMeshMaterialsLayout::OnCopyMaterialList()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104016)

<a id="sym-1104368"></a>

## FMeshMaterialsLayout::OnCanCopyMaterialList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 526 · prototype

```
bool FMeshMaterialsLayout::OnCanCopyMaterialList() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104017)

<a id="sym-1104369"></a>

## FMeshMaterialsLayout::OnPasteMaterialList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 527 · prototype

```
void FMeshMaterialsLayout::OnPasteMaterialList()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104018)

<a id="sym-1104370"></a>

## FMeshMaterialsLayout::OnCopyMaterialItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 529 · prototype

```
void FMeshMaterialsLayout::OnCopyMaterialItem(int32 CurrentSlot)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104019)

<a id="sym-1104371"></a>

## FMeshMaterialsLayout::OnCanCopyMaterialItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 530 · prototype

```
bool FMeshMaterialsLayout::OnCanCopyMaterialItem(int32 CurrentSlot) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104020)

<a id="sym-1104372"></a>

## FMeshMaterialsLayout::OnPasteMaterialItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 531 · prototype

```
void FMeshMaterialsLayout::OnPasteMaterialItem(int32 CurrentSlot)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104021)

<a id="sym-1104373"></a>

## FLevelOfDetailSettingsLayout::FLevelOfDetailSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 550 · prototype

```
FLevelOfDetailSettingsLayout::FLevelOfDetailSettingsLayout(FStaticMeshEditor & StaticMeshEditor)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104054)

<a id="sym-1104374"></a>

## FLevelOfDetailSettingsLayout::~FLevelOfDetailSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 551 · prototype

```
FLevelOfDetailSettingsLayout::~FLevelOfDetailSettingsLayout()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104069)

<a id="sym-1104375"></a>

## FLevelOfDetailSettingsLayout::AddToDetailsPanel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 553 · prototype

```
void FLevelOfDetailSettingsLayout::AddToDetailsPanel(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104057)

<a id="sym-1104376"></a>

## FLevelOfDetailSettingsLayout::IsApplyNeeded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 556 · prototype

```
bool FLevelOfDetailSettingsLayout::IsApplyNeeded() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104093)

Комментарий исходника

```
Returns true if settings have been changed and an Apply is needed to update the asset.
```

<a id="sym-1104377"></a>

## FLevelOfDetailSettingsLayout::ApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 559 · prototype

```
void FLevelOfDetailSettingsLayout::ApplyChanges()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104094)

Комментарий исходника

```
Apply current LOD settings to the mesh.
```

<a id="sym-1104378"></a>

## FLevelOfDetailSettingsLayout::IsNaniteEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 562 · prototype

```
bool FLevelOfDetailSettingsLayout::IsNaniteEnabled() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104144)

Комментарий исходника

```
Returns true if the LOD's static mesh has Nanite enabled
```

<a id="sym-1104379"></a>

## FLevelOfDetailSettingsLayout::AddLODLevelCategories

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 567 · prototype

```
void FLevelOfDetailSettingsLayout::AddLODLevelCategories(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104067)

Комментарий исходника

```
Creates the UI for Current LOD panel
```

<a id="sym-1104380"></a>

## FLevelOfDetailSettingsLayout::OnApply

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 570 · prototype

```
FReply FLevelOfDetailSettingsLayout::OnApply()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104095)

Комментарий исходника

```
Callbacks.
```

<a id="sym-1104381"></a>

## FLevelOfDetailSettingsLayout::OnLODCountChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 571 · prototype

```
void FLevelOfDetailSettingsLayout::OnLODCountChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104096)

<a id="sym-1104382"></a>

## FLevelOfDetailSettingsLayout::OnLODCountCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 572 · prototype

```
void FLevelOfDetailSettingsLayout::OnLODCountCommitted(int32 InValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104097)

<a id="sym-1104383"></a>

## FLevelOfDetailSettingsLayout::GetLODCount

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 573 · prototype

```
int32 FLevelOfDetailSettingsLayout::GetLODCount() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104072)

<a id="sym-1104384"></a>

## FLevelOfDetailSettingsLayout::OnSelectedLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 575 · prototype

```
void FLevelOfDetailSettingsLayout::OnSelectedLODChanged(int32 NewLodIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104141)

<a id="sym-1104385"></a>

## FLevelOfDetailSettingsLayout::OnMinLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 577 · prototype

```
void FLevelOfDetailSettingsLayout::OnMinLODChanged(int32 NewValue,FName Platform)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104101)

<a id="sym-1104386"></a>

## FLevelOfDetailSettingsLayout::OnMinLODCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 578 · prototype

```
void FLevelOfDetailSettingsLayout::OnMinLODCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName Platform)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104102)

<a id="sym-1104387"></a>

## FLevelOfDetailSettingsLayout::GetMinLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 579 · prototype

```
int32 FLevelOfDetailSettingsLayout::GetMinLOD(FName Platform) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104099)

<a id="sym-1104388"></a>

## FLevelOfDetailSettingsLayout::GetMinLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 580 · prototype

```
FPerPlatformInt FLevelOfDetailSettingsLayout::GetMinLOD() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104100)

<a id="sym-1104389"></a>

## FLevelOfDetailSettingsLayout::GetMinLODWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 581 · prototype

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetMinLODWidget(FName PlatformGroupName) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104104)

<a id="sym-1104390"></a>

## FLevelOfDetailSettingsLayout::AddMinLODPlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 582 · prototype

```
bool FLevelOfDetailSettingsLayout::AddMinLODPlatformOverride(FName PlatformGroupName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104105)

<a id="sym-1104391"></a>

## FLevelOfDetailSettingsLayout::RemoveMinLODPlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 583 · prototype

```
bool FLevelOfDetailSettingsLayout::RemoveMinLODPlatformOverride(FName PlatformGroupName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104106)

<a id="sym-1104392"></a>

## FLevelOfDetailSettingsLayout::GetMinLODPlatformOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 584 · prototype

```
TArray<FName> FLevelOfDetailSettingsLayout::GetMinLODPlatformOverrideNames() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104107)

<a id="sym-1104393"></a>

## FLevelOfDetailSettingsLayout::OnMinQualityLevelLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 586 · prototype

```
void FLevelOfDetailSettingsLayout::OnMinQualityLevelLODChanged(int32 NewValue,FName QualityLevel)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104109)

<a id="sym-1104394"></a>

## FLevelOfDetailSettingsLayout::OnMinQualityLevelLODCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 587 · prototype

```
void FLevelOfDetailSettingsLayout::OnMinQualityLevelLODCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName QualityLevel)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104110)

<a id="sym-1104395"></a>

## FLevelOfDetailSettingsLayout::GetMinQualityLevelLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 588 · prototype

```
int32 FLevelOfDetailSettingsLayout::GetMinQualityLevelLOD(FName QualityLevel) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104108)

<a id="sym-1104396"></a>

## FLevelOfDetailSettingsLayout::GetMinQualityLevelLODWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 589 · prototype

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetMinQualityLevelLODWidget(FName QualityLevelName) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104111)

<a id="sym-1104397"></a>

## FLevelOfDetailSettingsLayout::AddMinLODQualityLevelOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 590 · prototype

```
bool FLevelOfDetailSettingsLayout::AddMinLODQualityLevelOverride(FName QualityLevelName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104112)

<a id="sym-1104398"></a>

## FLevelOfDetailSettingsLayout::RemoveMinLODQualityLevelOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 591 · prototype

```
bool FLevelOfDetailSettingsLayout::RemoveMinLODQualityLevelOverride(FName QualityLevelName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104113)

<a id="sym-1104399"></a>

## FLevelOfDetailSettingsLayout::GetMinQualityLevelLODOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 592 · prototype

```
TArray<FName> FLevelOfDetailSettingsLayout::GetMinQualityLevelLODOverrideNames() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104114)

<a id="sym-1104400"></a>

## FLevelOfDetailSettingsLayout::ResetToDefault

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 593 · prototype

```
FReply FLevelOfDetailSettingsLayout::ResetToDefault()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104116)

<a id="sym-1104401"></a>

## FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 595 · prototype

```
void FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasChanged(int32 NewValue,FName QualityLevel)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104115)

<a id="sym-1104402"></a>

## FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 596 · prototype

```
void FLevelOfDetailSettingsLayout::OnNoRefStreamingLODBiasCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName QualityLevel)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104117)

<a id="sym-1104403"></a>

## FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBias

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 597 · prototype

```
int32 FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBias(FName QualityLevel) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104118)

<a id="sym-1104404"></a>

## FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 598 · prototype

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasWidget(FName QualityLevelName) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104119)

<a id="sym-1104405"></a>

## FLevelOfDetailSettingsLayout::AddNoRefStreamingLODBiasOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 599 · prototype

```
bool FLevelOfDetailSettingsLayout::AddNoRefStreamingLODBiasOverride(FName QualityLevelName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104120)

<a id="sym-1104406"></a>

## FLevelOfDetailSettingsLayout::RemoveNoRefStreamingLODBiasOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 600 · prototype

```
bool FLevelOfDetailSettingsLayout::RemoveNoRefStreamingLODBiasOverride(FName QualityLevelName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104121)

<a id="sym-1104407"></a>

## FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 601 · prototype

```
TArray<FName> FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasOverrideNames() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104122)

<a id="sym-1104408"></a>

## FLevelOfDetailSettingsLayout::OnNumStreamedLODsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 603 · prototype

```
void FLevelOfDetailSettingsLayout::OnNumStreamedLODsChanged(int32 NewValue,FName Platform)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104125)

<a id="sym-1104409"></a>

## FLevelOfDetailSettingsLayout::OnNumStreamedLODsCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 604 · prototype

```
void FLevelOfDetailSettingsLayout::OnNumStreamedLODsCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName Platform)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104126)

<a id="sym-1104410"></a>

## FLevelOfDetailSettingsLayout::GetNumStreamedLODs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 605 · prototype

```
int32 FLevelOfDetailSettingsLayout::GetNumStreamedLODs(FName Platform) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104127)

<a id="sym-1104411"></a>

## FLevelOfDetailSettingsLayout::GetNumStreamedLODsWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 606 · prototype

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetNumStreamedLODsWidget(FName PlatformGroupName) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104128)

<a id="sym-1104412"></a>

## FLevelOfDetailSettingsLayout::AddNumStreamedLODsPlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 607 · prototype

```
bool FLevelOfDetailSettingsLayout::AddNumStreamedLODsPlatformOverride(FName PlatformGroupName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104129)

<a id="sym-1104413"></a>

## FLevelOfDetailSettingsLayout::RemoveNumStreamedLODsPlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 608 · prototype

```
bool FLevelOfDetailSettingsLayout::RemoveNumStreamedLODsPlatformOverride(FName PlatformGroupName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104130)

<a id="sym-1104414"></a>

## FLevelOfDetailSettingsLayout::GetNumStreamedLODsPlatformOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 609 · prototype

```
TArray<FName> FLevelOfDetailSettingsLayout::GetNumStreamedLODsPlatformOverrideNames() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104131)

<a id="sym-1104415"></a>

## FLevelOfDetailSettingsLayout::CanRemoveLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 611 · prototype

```
bool FLevelOfDetailSettingsLayout::CanRemoveLOD(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104065)

<a id="sym-1104416"></a>

## FLevelOfDetailSettingsLayout::OnRemoveLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 612 · prototype

```
FReply FLevelOfDetailSettingsLayout::OnRemoveLOD(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104066)

<a id="sym-1104417"></a>

## FLevelOfDetailSettingsLayout::GetLODScreenSize

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 614 · prototype

```
float FLevelOfDetailSettingsLayout::GetLODScreenSize(FName PlatformGroupName,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104073)

<a id="sym-1104418"></a>

## FLevelOfDetailSettingsLayout::GetLODScreenSizeTitle

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 615 · prototype

```
FText FLevelOfDetailSettingsLayout::GetLODScreenSizeTitle(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104074)

<a id="sym-1104419"></a>

## FLevelOfDetailSettingsLayout::CanChangeLODScreenSize

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 616 · prototype

```
bool FLevelOfDetailSettingsLayout::CanChangeLODScreenSize() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104075)

<a id="sym-1104420"></a>

## FLevelOfDetailSettingsLayout::GetLODScreenSizeWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 617 · prototype

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::GetLODScreenSizeWidget(FName PlatformGroupName,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104076)

<a id="sym-1104421"></a>

## FLevelOfDetailSettingsLayout::GetLODScreenSizePlatformOverrideNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 618 · prototype

```
TArray<FName> FLevelOfDetailSettingsLayout::GetLODScreenSizePlatformOverrideNames(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104077)

<a id="sym-1104422"></a>

## FLevelOfDetailSettingsLayout::AddLODScreenSizePlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 619 · prototype

```
bool FLevelOfDetailSettingsLayout::AddLODScreenSizePlatformOverride(FName PlatformGroupName,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104079)

<a id="sym-1104423"></a>

## FLevelOfDetailSettingsLayout::RemoveLODScreenSizePlatformOverride

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 620 · prototype

```
bool FLevelOfDetailSettingsLayout::RemoveLODScreenSizePlatformOverride(FName PlatformGroupName,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104080)

<a id="sym-1104424"></a>

## FLevelOfDetailSettingsLayout::OnLODScreenSizeChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 621 · prototype

```
void FLevelOfDetailSettingsLayout::OnLODScreenSizeChanged(float NewValue,FName PlatformGroupName,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104081)

<a id="sym-1104425"></a>

## FLevelOfDetailSettingsLayout::OnLODScreenSizeCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 622 · prototype

```
void FLevelOfDetailSettingsLayout::OnLODScreenSizeCommitted(float NewValue,ETextCommit::Type CommitType,FName PlatformGroupName,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104082)

<a id="sym-1104426"></a>

## FLevelOfDetailSettingsLayout::GetScreenSizeWidgetWidth

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 623 · prototype

```
float FLevelOfDetailSettingsLayout::GetScreenSizeWidgetWidth(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104078)

<a id="sym-1104427"></a>

## FLevelOfDetailSettingsLayout::GetSourceImportFilename

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 625 · prototype

```
FString FLevelOfDetailSettingsLayout::GetSourceImportFilename(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104070)

<a id="sym-1104428"></a>

## FLevelOfDetailSettingsLayout::SetSourceImportFilename

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 626 · prototype

```
void FLevelOfDetailSettingsLayout::SetSourceImportFilename(const FString & SourceFileName,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104071)

<a id="sym-1104429"></a>

## FLevelOfDetailSettingsLayout::OnBuildSettingsExpanded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 628 · prototype

```
void FLevelOfDetailSettingsLayout::OnBuildSettingsExpanded(bool bIsExpanded,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104084)

<a id="sym-1104430"></a>

## FLevelOfDetailSettingsLayout::OnReductionSettingsExpanded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 629 · prototype

```
void FLevelOfDetailSettingsLayout::OnReductionSettingsExpanded(bool bIsExpanded,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104085)

<a id="sym-1104431"></a>

## FLevelOfDetailSettingsLayout::OnSectionSettingsExpanded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 630 · prototype

```
void FLevelOfDetailSettingsLayout::OnSectionSettingsExpanded(bool bIsExpanded,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104086)

<a id="sym-1104432"></a>

## FLevelOfDetailSettingsLayout::OnLODGroupChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 631 · prototype

```
void FLevelOfDetailSettingsLayout::OnLODGroupChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104087)

<a id="sym-1104433"></a>

## FLevelOfDetailSettingsLayout::IsAutoLODEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 632 · prototype

```
bool FLevelOfDetailSettingsLayout::IsAutoLODEnabled() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104088)

<a id="sym-1104434"></a>

## FLevelOfDetailSettingsLayout::IsAutoLODChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 633 · prototype

```
ECheckBoxState FLevelOfDetailSettingsLayout::IsAutoLODChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104089)

<a id="sym-1104435"></a>

## FLevelOfDetailSettingsLayout::OnAutoLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 634 · prototype

```
void FLevelOfDetailSettingsLayout::OnAutoLODChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104090)

<a id="sym-1104436"></a>

## FLevelOfDetailSettingsLayout::OnImportLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 635 · prototype

```
void FLevelOfDetailSettingsLayout::OnImportLOD(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104091)

<a id="sym-1104437"></a>

## FLevelOfDetailSettingsLayout::UpdateLODNames

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 636 · prototype

```
void FLevelOfDetailSettingsLayout::UpdateLODNames()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104083)

<a id="sym-1104438"></a>

## FLevelOfDetailSettingsLayout::GetLODCountTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 637 · prototype

```
FText FLevelOfDetailSettingsLayout::GetLODCountTooltip() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104098)

<a id="sym-1104439"></a>

## FLevelOfDetailSettingsLayout::GetMinLODTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 638 · prototype

```
FText FLevelOfDetailSettingsLayout::GetMinLODTooltip() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104103)

<a id="sym-1104440"></a>

## FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 639 · prototype

```
FText FLevelOfDetailSettingsLayout::GetNoRefStreamingLODBiasTooltip() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104123)

<a id="sym-1104441"></a>

## FLevelOfDetailSettingsLayout::GetNumStreamedLODsTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 640 · prototype

```
FText FLevelOfDetailSettingsLayout::GetNumStreamedLODsTooltip() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104132)

<a id="sym-1104442"></a>

## FLevelOfDetailSettingsLayout::GetLODCustomModeNameContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 642 · prototype

```
FText FLevelOfDetailSettingsLayout::GetLODCustomModeNameContent(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104133)

<a id="sym-1104443"></a>

## FLevelOfDetailSettingsLayout::IsLODCustomModeCheck

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 643 · prototype

```
ECheckBoxState FLevelOfDetailSettingsLayout::IsLODCustomModeCheck(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104134)

<a id="sym-1104444"></a>

## FLevelOfDetailSettingsLayout::SetLODCustomModeCheck

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 644 · prototype

```
void FLevelOfDetailSettingsLayout::SetLODCustomModeCheck(ECheckBoxState NewState,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104135)

<a id="sym-1104445"></a>

## FLevelOfDetailSettingsLayout::IsLODCustomModeEnable

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 645 · prototype

```
bool FLevelOfDetailSettingsLayout::IsLODCustomModeEnable(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104136)

<a id="sym-1104446"></a>

## FLevelOfDetailSettingsLayout::OnGenerateLodComboBoxForLodPicker

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 647 · prototype

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::OnGenerateLodComboBoxForLodPicker()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104137)

<a id="sym-1104447"></a>

## FLevelOfDetailSettingsLayout::LodComboBoxVisibilityForLodPicker

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 648 · prototype

```
EVisibility FLevelOfDetailSettingsLayout::LodComboBoxVisibilityForLodPicker() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104138)

<a id="sym-1104448"></a>

## FLevelOfDetailSettingsLayout::IsLodComboBoxEnabledForLodPicker

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 649 · prototype

```
bool FLevelOfDetailSettingsLayout::IsLodComboBoxEnabledForLodPicker() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104139)

<a id="sym-1104449"></a>

## FLevelOfDetailSettingsLayout::OnGenerateLodMenuForLodPicker

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 650 · prototype

```
TSharedRef<SWidget> FLevelOfDetailSettingsLayout::OnGenerateLodMenuForLodPicker()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104140)

<a id="sym-1104450"></a>

## FLevelOfDetailSettingsLayout::GetCurrentLodName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 651 · prototype

```
FText FLevelOfDetailSettingsLayout::GetCurrentLodName() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104142)

<a id="sym-1104451"></a>

## FLevelOfDetailSettingsLayout::GetCurrentLodTooltip

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 652 · prototype

```
FText FLevelOfDetailSettingsLayout::GetCurrentLodTooltip() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104143)

<a id="sym-1104452"></a>

## FRayTracingProxySettingsLayout::FRayTracingProxySettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 702 · prototype

```
FRayTracingProxySettingsLayout::FRayTracingProxySettingsLayout(FStaticMeshEditor & StaticMeshEditor)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104145)

<a id="sym-1104453"></a>

## FRayTracingProxySettingsLayout::~FRayTracingProxySettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 703 · prototype

```
FRayTracingProxySettingsLayout::~FRayTracingProxySettingsLayout()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104146)

<a id="sym-1104454"></a>

## FRayTracingProxySettingsLayout::GetSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 705 · prototype

```
const FMeshRayTracingProxySettings & FRayTracingProxySettingsLayout::GetSettings() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104147)

<a id="sym-1104455"></a>

## FRayTracingProxySettingsLayout::UpdateSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 706 · prototype

```
void FRayTracingProxySettingsLayout::UpdateSettings(const FMeshRayTracingProxySettings & InSettings)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104148)

<a id="sym-1104456"></a>

## FRayTracingProxySettingsLayout::IsApplyNeeded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 709 · prototype

```
bool FRayTracingProxySettingsLayout::IsApplyNeeded() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104149)

Комментарий исходника

```
Returns true if settings have been changed and an Apply is needed to update the asset.
```

<a id="sym-1104457"></a>

## FRayTracingProxySettingsLayout::ApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 712 · prototype

```
void FRayTracingProxySettingsLayout::ApplyChanges()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104150)

Комментарий исходника

```
Apply current Nanite settings to the mesh.
```

<a id="sym-1104458"></a>

## FRayTracingProxySettingsLayout::OnApply

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 715 · prototype

```
FReply FRayTracingProxySettingsLayout::OnApply()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104151)

<a id="sym-1104459"></a>

## FRayTracingProxySettingsLayout::IsEnabledChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 717 · prototype

```
ECheckBoxState FRayTracingProxySettingsLayout::IsEnabledChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104152)

<a id="sym-1104460"></a>

## FRayTracingProxySettingsLayout::OnEnabledChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 718 · prototype

```
void FRayTracingProxySettingsLayout::OnEnabledChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104153)

<a id="sym-1104461"></a>

## FRayTracingProxySettingsLayout::GetFallbackPercentTriangles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 720 · prototype

```
float FRayTracingProxySettingsLayout::GetFallbackPercentTriangles() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104154)

<a id="sym-1104462"></a>

## FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 721 · prototype

```
void FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104155)

<a id="sym-1104463"></a>

## FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 722 · prototype

```
void FRayTracingProxySettingsLayout::OnFallbackPercentTrianglesCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104156)

<a id="sym-1104464"></a>

## FRayTracingProxySettingsLayout::GetFallbackRelativeError

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 724 · prototype

```
float FRayTracingProxySettingsLayout::GetFallbackRelativeError() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104157)

<a id="sym-1104465"></a>

## FRayTracingProxySettingsLayout::OnFallbackRelativeErrorChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 725 · prototype

```
void FRayTracingProxySettingsLayout::OnFallbackRelativeErrorChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104158)

<a id="sym-1104466"></a>

## FRayTracingProxySettingsLayout::OnFallbackRelativeErrorCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 726 · prototype

```
void FRayTracingProxySettingsLayout::OnFallbackRelativeErrorCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104159)

<a id="sym-1104467"></a>

## FRayTracingProxySettingsLayout::GetFoliageOverOcclusionBias

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 728 · prototype

```
float FRayTracingProxySettingsLayout::GetFoliageOverOcclusionBias() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104160)

<a id="sym-1104468"></a>

## FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 729 · prototype

```
void FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104161)

<a id="sym-1104469"></a>

## FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 730 · prototype

```
void FRayTracingProxySettingsLayout::OnFoliageOverOcclusionBiasCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104162)

<a id="sym-1104470"></a>

## FRayTracingProxySettingsLayout::ShouldEnable

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 732 · prototype

```
bool FRayTracingProxySettingsLayout::ShouldEnable() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104164)

<a id="sym-1104471"></a>

## FRayTracingProxySettingsLayout::CanToggleEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 733 · prototype

```
bool FRayTracingProxySettingsLayout::CanToggleEnabled() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104165)

<a id="sym-1104472"></a>

## FRayTracingProxySettingsLayout::SetOnRebuildChildren

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 736 · function

```
void FRayTracingProxySettingsLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 736–736

```
736 Пустое тело функции.
```

<a id="sym-1104473"></a>

## FRayTracingProxySettingsLayout::GenerateHeaderRowContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 737 · prototype

```
void FRayTracingProxySettingsLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104163)

<a id="sym-1104474"></a>

## FRayTracingProxySettingsLayout::GenerateChildContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 738 · prototype

```
void FRayTracingProxySettingsLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104166)

<a id="sym-1104475"></a>

## FRayTracingProxySettingsLayout::Tick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 739 · function

```
void FRayTracingProxySettingsLayout::Tick(float DeltaTime)
```

AST · строки 739–739

```
739 Пустое тело функции.
```

<a id="sym-1104476"></a>

## FRayTracingProxySettingsLayout::RequiresTick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 740 · function

```
bool FRayTracingProxySettingsLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 740–740

```
740 Возвращает false
```

<a id="sym-1104477"></a>

## FRayTracingProxySettingsLayout::GetName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 741 · function

```
FName FRayTracingProxySettingsLayout::GetName() const
```

AST · строки 741–741

```
741 Объявляет — static FName RayTracingProxySettingsName("RayTracingProxySettings");
741 Возвращает RayTracingProxySettingsName
```

<a id="sym-1104478"></a>

## FRayTracingProxySettingsLayout::InitiallyCollapsed

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.h, строка 742 · function

```
bool FRayTracingProxySettingsLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 742–742

```
742 Возвращает true
```

<a id="sym-1104479"></a>

## FStaticMeshEditorViewportClient::FStaticMeshEditorViewportClient

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 56 · function

```
FStaticMeshEditorViewportClient::FStaticMeshEditorViewportClient(TWeakPtr<IStaticMeshEditor> InStaticMeshEditor,const TSharedRef<SStaticMeshEditorViewport> & InStaticMeshEditorViewport,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene,UStaticMesh * InPreviewStaticMesh,UStaticMeshComponent * InPreviewStaticMeshComponent)
```

AST · строки 56–99

```
57 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene.Get(), StaticCastSharedRef<SEditorViewport>(InStaticMeshEditorViewport)) , StaticMeshEditorPtr(InStaticMeshEditor) , StaticMeshEditorViewportPtr(InStaticMeshEditorViewport)
62 Записывает в DrawHelper.bDrawPivot значение false
63 Записывает в DrawHelper.bDrawWorldBox значение false
64 Записывает в DrawHelper.bDrawKillZ значение false
65 Записывает в DrawHelper.bDrawGrid значение true
66 Записывает в DrawHelper.GridColorAxis значение FColor(160,160,160)
67 Записывает в DrawHelper.GridColorMajor значение FColor(144,144,144)
68 Записывает в DrawHelper.GridColorMinor значение FColor(128,128,128)
69 Записывает в DrawHelper.PerspectiveGridSize значение GridSize
70 Записывает в DrawHelper.NumCells значение FMath::FloorToInt32(DrawHelper.PerspectiveGridSize / (CellSize * 2))
72 Вызывает SetViewMode(VMI_Lit)
74 Записывает в WidgetMode значение UE::Widget::WM_None
76 Вызывает EngineShowFlags.SetSeparateTranslucency(true)
77 Вызывает EngineShowFlags.SetSnap(0)
78 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
79 Вызывает EngineShowFlags.SetSelectionOutline(GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
80 Вызывает OverrideNearClipPlane(1.0f)
81 Записывает в bUsingOrbitCamera значение true
83 Записывает в bShowSimpleCollision значение false
84 Записывает в bShowComplexCollision значение false
85 Записывает в bShowSockets значение true
86 Записывает в bDrawUVs значение false
87 Записывает в bDrawNormals значение false
88 Записывает в bDrawTangents значение false
89 Записывает в bDrawBinormals значение false
90 Записывает в bShowPivot значение false
91 Записывает в bDrawAdditionalData значение true
92 Записывает в bDrawVertices значение false
94 Записывает в bManipulating значение false
96 Записывает в AdvancedPreviewScene значение static_cast<FAdvancedPreviewScene*>(PreviewScene)
98 Вызывает SetPreviewMesh(InPreviewStaticMesh, InPreviewStaticMeshComponent)
```

<a id="sym-1104480"></a>

## FStaticMeshEditorViewportClient::~FStaticMeshEditorViewportClient

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 101 · function

```
FStaticMeshEditorViewportClient::~FStaticMeshEditorViewportClient()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1104481"></a>

## FStaticMeshEditorViewportClient::Tick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 105 · function

```
void FStaticMeshEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 105–111

```
107 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
110 Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-1104482"></a>

## HSMECollisionProxy::DECLARE_HIT_PROXY

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 118 · prototype

```
HSMECollisionProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1104483"></a>

## HSMECollisionProxy::HSMECollisionProxy

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 122 · function

```
HSMECollisionProxy::HSMECollisionProxy(const IStaticMeshEditor::FPrimData & InPrimData)
```

AST · строки 122–124

```
122 Инициализирует — : HHitProxy(HPP_UI), PrimData(InPrimData)
124 Пустое тело функции.
```

<a id="sym-1104484"></a>

## HSMECollisionProxy::HSMECollisionProxy

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 126 · function

```
HSMECollisionProxy::HSMECollisionProxy(EAggCollisionShape::Type InPrimType,int32 InPrimIndex)
```

AST · строки 126–128

```
126 Инициализирует — : HHitProxy(HPP_UI), PrimData(InPrimType, InPrimIndex)
128 Пустое тело функции.
```

<a id="sym-1104485"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 130 · prototype

```
IMPLEMENT_HIT_PROXY(HSMECollisionProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1104486"></a>

## HSMESocketProxy::DECLARE_HIT_PROXY

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 137 · prototype

```
HSMESocketProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1104487"></a>

## HSMESocketProxy::HSMESocketProxy

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 141 · function

```
HSMESocketProxy::HSMESocketProxy(int32 InSocketIndex)
```

AST · строки 141–143

```
141 Инициализирует — : HHitProxy( HPP_UI ), SocketIndex( InSocketIndex )
143 Пустое тело функции.
```

<a id="sym-1104488"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 145 · prototype

```
IMPLEMENT_HIT_PROXY(HSMESocketProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1104489"></a>

## HSMEVertexProxy::DECLARE_HIT_PROXY

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 152 · prototype

```
HSMEVertexProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1104490"></a>

## HSMEVertexProxy::HSMEVertexProxy

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 156 · function

```
HSMEVertexProxy::HSMEVertexProxy(uint32 InIndex)
```

AST · строки 156–159

```
157 Инициализирует — : HHitProxy( HPP_UI ) , Index( InIndex )
159 Пустое тело функции.
```

<a id="sym-1104491"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 161 · prototype

```
IMPLEMENT_HIT_PROXY(HSMEVertexProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1104492"></a>

## FStaticMeshEditorViewportClient::InputWidgetDelta

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 163 · function

```
bool FStaticMeshEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

AST · строки 163–245

```
165 Объявляет — bool bHandled = FEditorViewportClient::InputWidgetDelta(InViewport, CurrentAxis, Drag, Rot, Scale);
167 Если (!bHandled && bManipulating)
169   Если (CurrentAxis != EAxisList::None)
171     Объявляет — const TArray<UStaticMeshSocket*> SelectedSockets = StaticMeshEditorPtr.Pin()->GetSelectedSockets();
172     Если (SelectedSockets.Num())
174       Перебор — for (UStaticMeshSocket* SelectedSocket : SelectedSockets)
176         Объявляет — FProperty* ChangedProperty = NULL;
177         Объявляет — const UE::Widget::EWidgetMode MoveMode = GetWidgetMode();
178         Если (MoveMode == UE::Widget::WM_Rotate)
180           Записывает в ChangedProperty значение FindFProperty<FProperty>(UStaticMeshSocket::StaticClass(), "RelativeRotation")
181           Вызывает SelectedSocket->PreEditChange(ChangedProperty)
183           Объявляет — const FRotator CurrentRot = SelectedSocket->RelativeRotation;
184           Объявляет — FRotator SocketWinding, SocketRotRemainder;
185           Вызывает CurrentRot.GetWindingAndRemainder(SocketWinding, SocketRotRemainder)
187           Объявляет — const FQuat ActorQ = SocketRotRemainder.Quaternion();
188           Объявляет — const FQuat DeltaQ = Rot.Quaternion();
189           Объявляет — const FQuat ResultQ = DeltaQ * ActorQ;
190           Объявляет — const FRotator NewSocketRotRem = FRotator(ResultQ);
191           Объявляет — FRotator DeltaRot = NewSocketRotRem - SocketRotRemainder;
192           Вызывает DeltaRot.Normalize()
194           Обновляет SelectedSocket->RelativeRotation операцией += с DeltaRot
195           Записывает в SelectedSocket->RelativeRotation значение SelectedSocket->RelativeRotation.Clamp()
197         Иначе
197           Если (MoveMode == UE::Widget::WM_Translate)
199             Записывает в ChangedProperty значение FindFProperty<FProperty>(UStaticMeshSocket::StaticClass(), "RelativeLocation")
200             Вызывает SelectedSocket->PreEditChange(ChangedProperty)
205             Обновляет SelectedSocket->RelativeLocation операцией += с Drag
207         Если (ChangedProperty)
209           Объявляет — FPropertyChangedEvent PropertyChangedEvent(ChangedProperty);
210           Вызывает SelectedSocket->PostEditChangeProperty(PropertyChangedEvent)
213         Вызывает StaticMeshEditorPtr.Pin()->GetStaticMesh()->MarkPackageDirty()
216     Иначе
218       Объявляет — const bool bSelectedPrim = StaticMeshEditorPtr.Pin()->HasSelectedPrims();
219       Если (bSelectedPrim && CurrentAxis != EAxisList::None)
221         Объявляет — const UE::Widget::EWidgetMode MoveMode = GetWidgetMode();
222         Если (MoveMode == UE::Widget::WM_Rotate)
224           Вызывает StaticMeshEditorPtr.Pin()->RotateSelectedPrims(Rot)
226         Иначе
226           Если (MoveMode == UE::Widget::WM_Scale)
228             Вызывает StaticMeshEditorPtr.Pin()->ScaleSelectedPrims(Scale)
230           Иначе
230             Если (MoveMode == UE::Widget::WM_Translate)
232               Вызывает StaticMeshEditorPtr.Pin()->TranslateSelectedPrims(Drag)
235         Вызывает StaticMeshEditorPtr.Pin()->GetStaticMesh()->MarkPackageDirty()
240   Вызывает Invalidate()
241   Записывает в bHandled значение true
244 Возвращает bHandled
```

<a id="sym-1104493"></a>

## FStaticMeshEditorViewportClient::TrackingStarted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 247 · function

```
void FStaticMeshEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

AST · строки 247–260

```
249 Объявляет — const bool bTrackingHandledExternally = ModeTools->StartTracking(this, Viewport);
251 Если ( !bManipulating && bIsDraggingWidget && !bTrackingHandledExternally)
253   Объявляет — const bool bDuplicate = InInputState.IsLeftMouseButtonPressed() && InInputState.IsAltButtonPressed() && (Widget->GetCurrentAxis() & EAxisList::XYZ);
257   Вызывает BeginManipulation(bDuplicate)
```

<a id="sym-1104494"></a>

## FStaticMeshEditorViewportClient::GetWidgetMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 262 · function

```
UE::Widget::EWidgetMode FStaticMeshEditorViewportClient::GetWidgetMode() const
```

AST · строки 262–278

```
264 Если (IsCustomModeUsingWidget())
266   Возвращает ModeTools->GetWidgetMode()
268 Иначе
268   Если (StaticMeshEditorPtr.Pin()->HasSelectedSockets())
270     Возвращает WidgetMode
272   Иначе
272     Если (StaticMeshEditorPtr.Pin()->HasSelectedPrims())
274       Возвращает WidgetMode
277 Возвращает UE::Widget::WM_Max
```

<a id="sym-1104495"></a>

## FStaticMeshEditorViewportClient::SetWidgetMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 280 · function

```
void FStaticMeshEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

AST · строки 280–292

```
282 Если (IsCustomModeUsingWidget())
284   Вызывает ModeTools->SetWidgetMode(NewMode)
286 Иначе
288   Записывает в WidgetMode значение NewMode
291 Вызывает Invalidate()
```

<a id="sym-1104496"></a>

## FStaticMeshEditorViewportClient::CanSetWidgetMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 294 · function

```
bool FStaticMeshEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

AST · строки 294–312

```
296 Если (!Widget->IsDragging())
298   Если (IsCustomModeUsingWidget())
300     Возвращает ModeTools->UsesTransformWidget(NewMode)
302   Иначе
302     Если (StaticMeshEditorPtr.Pin()->HasSelectedPrims())
304       Возвращает true
306     Иначе
306       Если (NewMode != UE::Widget::WM_Scale)
308         Возвращает StaticMeshEditorPtr.Pin()->HasSelectedSockets()
311 Возвращает false
```

<a id="sym-1104497"></a>

## FStaticMeshEditorViewportClient::CanCycleWidgetMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 314 · function

```
bool FStaticMeshEditorViewportClient::CanCycleWidgetMode() const
```

AST · строки 314–326

```
316 Если (!Widget->IsDragging())
318   Объявляет — const bool bHasSelectedSockets = StaticMeshEditorPtr.Pin()->HasSelectedSockets();
319   Объявляет — const bool bSelectedPrim = StaticMeshEditorPtr.Pin()->HasSelectedPrims();
320   Если ((bHasSelectedSockets || bSelectedPrim || IsCustomModeUsingWidget()))
322     Возвращает true
325 Возвращает false
```

<a id="sym-1104498"></a>

## FStaticMeshEditorViewportClient::TrackingStopped

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 328 · function

```
void FStaticMeshEditorViewportClient::TrackingStopped()
```

AST · строки 328–337

```
330 Объявляет — const bool bTrackingHandledExternally = ModeTools->EndTracking(this, Viewport);
332 Если ( bManipulating && !bTrackingHandledExternally)
334   Записывает в bManipulating значение false
335   Вызывает GEditor->EndTransaction()
```

<a id="sym-1104499"></a>

## FStaticMeshEditorViewportClient::BeginTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 339 · function

```
bool FStaticMeshEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

AST · строки 339–343

```
341 Вызывает BeginManipulation(IsAltDown(Viewport) && GetWidgetMode() == UE::Widget::WM_Translate)
342 Возвращает true
```

<a id="sym-1104500"></a>

## FStaticMeshEditorViewportClient::BeginManipulation

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 345 · function

```
void FStaticMeshEditorViewportClient::BeginManipulation(bool bDuplicate)
```

AST · строки 345–406

```
347 Вызывает Widget->SetSnapEnabled(true)
348 Объявляет — const TArray<UStaticMeshSocket*> SelectedSockets = StaticMeshEditorPtr.Pin()->GetSelectedSockets();
349 Если (SelectedSockets.Num())
351   Объявляет — FText TransText;
352   Если ( GetWidgetMode() == UE::Widget::WM_Rotate )
354     Записывает в TransText значение LOCTEXT("FStaticMeshEditorViewportClient_RotateSocket", "Rotate Socket")
356   Иначе
356     Если (GetWidgetMode() == UE::Widget::WM_Translate)
358       Если (bDuplicate)
361         Вызывает StaticMeshEditorPtr.Pin()->DuplicateSelectedSockets()
364       Записывает в TransText значение LOCTEXT("FStaticMeshEditorViewportClient_TranslateSocket", "Translate Socket")
367   Если (!TransText.IsEmpty())
369     Вызывает GEditor->BeginTransaction(TransText)
373 Объявляет — const bool bSelectedPrim = StaticMeshEditorPtr.Pin()->HasSelectedPrims();
374 Если (bSelectedPrim)
376   Объявляет — FText TransText;
377   Если (GetWidgetMode() == UE::Widget::WM_Rotate)
379     Записывает в TransText значение LOCTEXT("FStaticMeshEditorViewportClient_RotateCollision", "Rotate Collision")
381   Иначе
381     Если (GetWidgetMode() == UE::Widget::WM_Scale)
383       Записывает в TransText значение LOCTEXT("FStaticMeshEditorViewportClient_ScaleCollision", "Scale Collision")
385     Иначе
385       Если (GetWidgetMode() == UE::Widget::WM_Translate)
387         Если (bDuplicate)
390           Вызывает StaticMeshEditorPtr.Pin()->DuplicateSelectedPrims(NULL)
393         Записывает в TransText значение LOCTEXT("FStaticMeshEditorViewportClient_TranslateCollision", "Translate Collision")
395   Если (!TransText.IsEmpty())
397     Вызывает GEditor->BeginTransaction(TransText)
398     Если (StaticMesh->GetBodySetup())
400       Вызывает StaticMesh->GetBodySetup()->Modify()
405 Записывает в bManipulating значение true
```

<a id="sym-1104501"></a>

## FStaticMeshEditorViewportClient::EndTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 408 · function

```
bool FStaticMeshEditorViewportClient::EndTransform(const FGizmoState & InState)
```

AST · строки 408–417

```
410 Если (bManipulating)
412   Записывает в bManipulating значение false
413   Вызывает GEditor->EndTransaction()
414   Возвращает true
416 Возвращает false
```

<a id="sym-1104502"></a>

## FStaticMeshEditorViewportClient::GetWidgetLocation

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 419 · function

```
FVector FStaticMeshEditorViewportClient::GetWidgetLocation() const
```

AST · строки 419–445

```
421 Если (IsCustomModeUsingWidget())
423   Возвращает ModeTools->GetWidgetLocation()
425 Иначе
425   Если (StaticMeshEditorPtr.Pin()->HasSelectedSockets())
427     Объявляет — const UStaticMeshSocket* SelectedSocket = StaticMeshEditorPtr.Pin()->GetSelectedSockets()[0];
428     Объявляет — FMatrix SocketTM;
429     Вызывает SelectedSocket->GetSocketMatrix(SocketTM, StaticMeshComponent)
431     Возвращает SocketTM.GetOrigin()
434 Объявляет — FTransform PrimTransform = FTransform::Identity;
435 Объявляет — const bool bSelectedPrim = StaticMeshEditorPtr.Pin()->GetLastSelectedPrimTransform(PrimTransform);
436 Если (bSelectedPrim)
438   Возвращает PrimTransform.GetLocation()
440 Иначе
442   Вызывает StaticMeshEditorPtr.Pin()->ClearSelectedPrims()
443   Возвращает FVector::ZeroVector
```

<a id="sym-1104503"></a>

## FStaticMeshEditorViewportClient::GetWidgetCoordSystem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 447 · function

```
FMatrix FStaticMeshEditorViewportClient::GetWidgetCoordSystem() const
```

AST · строки 447–473

```
449 Если (IsCustomModeUsingWidget())
451   Возвращает ModeTools->GetCustomInputCoordinateSystem()
454 Если (StaticMeshEditorPtr.Pin()->HasSelectedSockets())
458   Объявляет — const UStaticMeshSocket* SelectedSocket = StaticMeshEditorPtr.Pin()->GetSelectedSockets()[0];
459   Возвращает FRotationMatrix(SelectedSocket->RelativeRotation)
462 Объявляет — FTransform PrimTransform = FTransform::Identity;
463 Объявляет — const bool bSelectedPrim = StaticMeshEditorPtr.Pin()->GetLastSelectedPrimTransform(PrimTransform);
464 Если (bSelectedPrim)
466   Возвращает FRotationMatrix(PrimTransform.Rotator())
468 Иначе
470   Вызывает StaticMeshEditorPtr.Pin()->ClearSelectedPrims()
471   Возвращает FMatrix::Identity
```

<a id="sym-1104504"></a>

## FStaticMeshEditorViewportClient::GetWidgetCoordSystemSpace

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 475 · function

```
ECoordSystem FStaticMeshEditorViewportClient::GetWidgetCoordSystemSpace() const
```

AST · строки 475–483

```
477 Если (IsCustomModeUsingWidget())
479   Возвращает ModeTools->GetCoordSystem()
482 Возвращает COORD_Local
```

<a id="sym-1104505"></a>

## FStaticMeshEditorViewportClient::ShouldOrbitCamera

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 485 · function

```
bool FStaticMeshEditorViewportClient::ShouldOrbitCamera() const
```

AST · строки 485–494

```
487 Если (GetDefault<ULevelEditorViewportSettings>()->bUseUE3OrbitControls)
490   Возвращает true
493 Возвращает FEditorViewportClient::ShouldOrbitCamera()
```

<a id="sym-1104506"></a>

## DrawCustomComplex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 496 · function

```
void DrawCustomComplex(FPrimitiveDrawInterface * PDI,FTriMeshCollisionData Mesh,const FColor Color)
```

AST · строки 496–504

```
498 Цикл — for (int i = 0; i < Mesh.Indices.Num(); ++i)
500   Вызывает PDI->DrawLine((FVector)Mesh.Vertices[Mesh.Indices[i].v0], (FVector)Mesh.Vertices[Mesh.Indices[i].v1], Color, SDPG_World)
501   Вызывает PDI->DrawLine((FVector)Mesh.Vertices[Mesh.Indices[i].v1], (FVector)Mesh.Vertices[Mesh.Indices[i].v2], Color, SDPG_World)
502   Вызывает PDI->DrawLine((FVector)Mesh.Vertices[Mesh.Indices[i].v2], (FVector)Mesh.Vertices[Mesh.Indices[i].v0], Color, SDPG_World)
```

<a id="sym-1104507"></a>

## FStaticMeshEditorViewportClient::Draw

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 506 · function

```
void FStaticMeshEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 506–722

```
508 Вызывает FEditorViewportClient::Draw(View, PDI)
510 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditor = StaticMeshEditorPtr.Pin();
512 Если (!StaticMesh->GetRenderData() || !StaticMesh->GetRenderData()->LODResources.IsValidIndex(StaticMeshEditor->GetCurrentLODIndex()))
515   Завершает вызов без значения
518 Объявляет — UBodySetup* MeshBodySetup = StaticMesh->GetBodySetup();
519 Объявляет — const bool bHasCookedPhysicsState = MeshBodySetup && !MeshBodySetup->bNeverNeedsCookedCollisionData;
522 Если (StaticMesh->GetBodySetup() && bHasCookedPhysicsState && (bShowSimpleCollision || (bShowComplexCollision && StaticMesh->GetBodySetup()->CollisionTraceFlag == ECollisionTraceFlag::CTF_UseSimpleAsComplex)))
525   Вызывает StaticMesh->GetBodySetup()->CreatePhysicsMeshes()
527   Объявляет — const FColor SelectedColor(20, 220, 20);
528   Объявляет — const FColor UnselectedColor(0, 125, 0);
530   Объявляет — const FVector VectorScaleOne(1.0f);
533   Объявляет — FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
535   Цикл — for (int32 i = 0; i < AggGeom->SphereElems.Num(); ++i)
537     Объявляет — HSMECollisionProxy* HitProxy = new HSMECollisionProxy(EAggCollisionShape::Sphere, i);
538     Вызывает PDI->SetHitProxy(HitProxy)
540     Объявляет — const FColor CollisionColor = StaticMeshEditor->IsSelectedPrim(HitProxy->PrimData) ? SelectedColor : UnselectedColor;
541     Объявляет — const FKSphereElem& SphereElem = AggGeom->SphereElems[i];
542     Объявляет — const FTransform ElemTM = SphereElem.GetTransform();
543     Вызывает SphereElem.DrawElemWire(PDI, ElemTM, VectorScaleOne, CollisionColor)
545     Вызывает PDI->SetHitProxy(NULL)
548   Цикл — for (int32 i = 0; i < AggGeom->BoxElems.Num(); ++i)
550     Объявляет — HSMECollisionProxy* HitProxy = new HSMECollisionProxy(EAggCollisionShape::Box, i);
551     Вызывает PDI->SetHitProxy(HitProxy)
553     Объявляет — const FColor CollisionColor = StaticMeshEditor->IsSelectedPrim(HitProxy->PrimData) ? SelectedColor : UnselectedColor;
554     Объявляет — const FKBoxElem& BoxElem = AggGeom->BoxElems[i];
555     Объявляет — const FTransform ElemTM = BoxElem.GetTransform();
556     Вызывает BoxElem.DrawElemWire(PDI, ElemTM, VectorScaleOne, CollisionColor)
558     Вызывает PDI->SetHitProxy(NULL)
561   Цикл — for (int32 i = 0; i < AggGeom->SphylElems.Num(); ++i)
563     Объявляет — HSMECollisionProxy* HitProxy = new HSMECollisionProxy(EAggCollisionShape::Sphyl, i);
564     Вызывает PDI->SetHitProxy(HitProxy)
566     Объявляет — const FColor CollisionColor = StaticMeshEditor->IsSelectedPrim(HitProxy->PrimData) ? SelectedColor : UnselectedColor;
567     Объявляет — const FKSphylElem& SphylElem = AggGeom->SphylElems[i];
568     Объявляет — const FTransform ElemTM = SphylElem.GetTransform();
569     Вызывает SphylElem.DrawElemWire(PDI, ElemTM, VectorScaleOne, CollisionColor)
571     Вызывает PDI->SetHitProxy(NULL)
574   Цикл — for (int32 i = 0; i < AggGeom->ConvexElems.Num(); ++i)
576     Объявляет — HSMECollisionProxy* HitProxy = new HSMECollisionProxy(EAggCollisionShape::Convex, i);
577     Вызывает PDI->SetHitProxy(HitProxy)
579     Объявляет — const FColor CollisionColor = StaticMeshEditor->IsSelectedPrim(HitProxy->PrimData) ? SelectedColor : UnselectedColor;
580     Объявляет — const FKConvexElem& ConvexElem = AggGeom->ConvexElems[i];
581     Объявляет — const FTransform ElemTM = ConvexElem.GetTransform();
582     Вызывает ConvexElem.DrawElemWire(PDI, ElemTM, 1.f, CollisionColor)
584     Вызывает PDI->SetHitProxy(NULL)
587   Цикл — for (int32 i = 0; i < AggGeom->LevelSetElems.Num(); ++i)
589     Объявляет — HSMECollisionProxy* HitProxy = new HSMECollisionProxy(EAggCollisionShape::LevelSet, i);
590     Вызывает PDI->SetHitProxy(HitProxy)
592     Объявляет — const FColor CollisionColor = StaticMeshEditor->IsSelectedPrim(HitProxy->PrimData) ? SelectedColor : UnselectedColor;
593     Объявляет — const FKLevelSetElem& LevelSetElem = AggGeom->LevelSetElems[i];
594     Объявляет — const FTransform ElemTM = LevelSetElem.GetTransform();
595     Вызывает LevelSetElem.DrawElemWire(PDI, ElemTM, 1.f, CollisionColor)
597     Вызывает PDI->SetHitProxy(NULL)
601 Если (bShowComplexCollision && bHasCookedPhysicsState && StaticMesh->ComplexCollisionMesh && StaticMesh->GetBodySetup()->CollisionTraceFlag != ECollisionTraceFlag::CTF_UseSimpleAsComplex)
603   Объявляет — const FColor UnselectedColor(0, 0, 125);
606   Вызывает PDI->SetHitProxy(nullptr)
607   Вызывает DrawCustomComplex(PDI, CollisionMeshData, UnselectedColor)
610 Если ( bShowSockets )
612   Объявляет — const FColor UnselectedSocketColor = FColor(255, 128, 128);
613   Объявляет — const FColor SelectedSocketColor = FColor(255, 220, 220);
615   Цикл — for(int32 i=0; i < StaticMesh->Sockets.Num(); i++)
617     Объявляет — UStaticMeshSocket* Socket = StaticMesh->Sockets[i];
618     Если (Socket)
620       Объявляет — const bool bIsSocketSelected = StaticMeshEditor->GetSelectedSockets().Contains(Socket);
622       Объявляет — FMatrix SocketTM;
623       Вызывает Socket->GetSocketMatrix(SocketTM, StaticMeshComponent)
624       Вызывает PDI->SetHitProxy( new HSMESocketProxy(i) )
625       Вызывает DrawWireDiamond(PDI, SocketTM, 5.f, bIsSocketSelected ? SelectedSocketColor : UnselectedSocketColor, SDPG_Foreground)
626       Вызывает PDI->SetHitProxy( NULL )
632 Если ( SelectedEdgeIndices.Num() > 0 )
634   Цикл — for(int32 VertexIndex = 0; VertexIndex < SelectedEdgeVertices.Num(); VertexIndex += 2)
636     Объявляет — FVector EdgeVertices[ 2 ];
637     Записывает в EdgeVertices[ 0 ] значение SelectedEdgeVertices[VertexIndex]
638     Записывает в EdgeVertices[ 1 ] значение SelectedEdgeVertices[VertexIndex + 1]
640     Вызывает PDI->DrawLine( StaticMeshComponent->GetComponentTransform().TransformPosition( EdgeVertices[ 0 ] ), StaticMeshComponent->GetComponentTransform().TransformPosition( EdgeVertices[ 1 ] ), FColor( 255, 255, 0 ), SDPG_World )
649 Если ( bDrawNormals || bDrawTangents || bDrawBinormals || bDrawVertices )
651   Объявляет — FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[StaticMeshEditor->GetCurrentLODIndex()];
652   Объявляет — FIndexArrayView Indices = LODModel.IndexBuffer.GetArrayView();
653   Объявляет — uint32 NumIndices = Indices.Num();
655   Объявляет — FMatrix LocalToWorldInverseTranspose = StaticMeshComponent->GetComponentTransform().ToMatrixWithScale().InverseFast().GetTransposed();
656   Цикл — for (uint32 i = 0; i < NumIndices; i++)
658     Объявляет — const FVector3f& VertexPos = LODModel.VertexBuffers.PositionVertexBuffer.VertexPosition( Indices[i] );
660     Объявляет — const FVector WorldPos = StaticMeshComponent->GetComponentTransform().TransformPosition( (FVector)VertexPos );
661     Объявляет — const FVector3f& Normal = LODModel.VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ( Indices[i] );
662     Объявляет — const FVector3f& Binormal = LODModel.VertexBuffers.StaticMeshVertexBuffer.VertexTangentY( Indices[i] );
663     Объявляет — const FVector3f& Tangent = LODModel.VertexBuffers.StaticMeshVertexBuffer.VertexTangentX( Indices[i] );
665     Объявляет — const float Len = 5.0f;
666     Объявляет — const float BoxLen = 2.0f;
667     Объявляет — const FVector Box(BoxLen);
669     Если ( bDrawNormals )
671       Вызывает PDI->DrawLine( WorldPos, WorldPos+LocalToWorldInverseTranspose.TransformVector( (FVector)Normal ).GetSafeNormal() * Len, FLinearColor( 0.0f, 1.0f, 0.0f), SDPG_World )
674     Если ( bDrawTangents )
676       Вызывает PDI->DrawLine( WorldPos, WorldPos+LocalToWorldInverseTranspose.TransformVector( (FVector)Tangent ).GetSafeNormal() * Len, FLinearColor( 1.0f, 0.0f, 0.0f), SDPG_World )
679     Если ( bDrawBinormals )
681       Вызывает PDI->DrawLine( WorldPos, WorldPos+LocalToWorldInverseTranspose.TransformVector( (FVector)Binormal ).GetSafeNormal() * Len, FLinearColor( 0.0f, 0.0f, 1.0f), SDPG_World )
684     Если ( bDrawVertices )
686       Вызывает PDI->SetHitProxy(new HSMEVertexProxy(i))
687       Вызывает DrawWireBox( PDI, FBox((FVector)VertexPos - Box, (FVector)VertexPos + Box), FLinearColor(0.0f, 1.0f, 0.0f), SDPG_World )
688       Вызывает PDI->SetHitProxy(NULL)
694 Если ( bShowPivot )
696   Вызывает FUnrealEdUtils::DrawWidget(View, PDI, StaticMeshComponent->GetComponentTransform().ToMatrixWithScale(), 0, 0, EAxisList::All, EWidgetMovementMode::WMM_Translate, false)
699 Если ( bDrawAdditionalData )
701   Объявляет — const TArray<UAssetUserData*>* UserDataArray = StaticMesh->GetAssetUserDataArray();
702   Если (UserDataArray != NULL)
704     Цикл — for (int32 AdditionalDataIndex = 0; AdditionalDataIndex < UserDataArray->Num(); ++AdditionalDataIndex)
706       Если ((*UserDataArray)[AdditionalDataIndex] != NULL)
708         Вызывает (*UserDataArray)[AdditionalDataIndex]->Draw(PDI, View)
713   Если (StaticMesh->GetNavCollision() && StaticMesh->bHasNavigationData)
717     Объявляет — FTransform GeomTransform(StaticMeshComponent->GetComponentTransform());
718     Объявляет — FColor NavCollisionColor = FColor(118, 84, 255, 255);
719     Вызывает StaticMesh->GetNavCollision()->DrawSimpleGeom(PDI, GeomTransform, FColorList::LimeGreen)
```

<a id="sym-1104508"></a>

## DrawAngles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 724 · function

```
void DrawAngles(FCanvas * Canvas,int32 XPos,int32 YPos,EAxisList::Type ManipAxis,UE::Widget::EWidgetMode MoveMode,const FRotator & Rotation,const FVector & Translation)
```

AST · строки 724–766

```
726 Объявляет — FString OutputString(TEXT(""));
727 Если (MoveMode == UE::Widget::WM_Rotate && Rotation.IsZero() == false)
730   Объявляет — const FVector EulerAngles = Rotation.Euler();
731   Если (ManipAxis == EAxisList::X)
733     Обновляет OutputString операцией += с FString::Printf(TEXT("Roll: %0.2f"), EulerAngles.X)
735   Иначе
735     Если (ManipAxis == EAxisList::Y)
737       Обновляет OutputString операцией += с FString::Printf(TEXT("Pitch: %0.2f"), EulerAngles.Y)
739     Иначе
739       Если (ManipAxis == EAxisList::Z)
741         Обновляет OutputString операцией += с FString::Printf(TEXT("Yaw: %0.2f"), EulerAngles.Z)
744 Иначе
744   Если (MoveMode == UE::Widget::WM_Translate && Translation.IsZero() == false)
747     Если (ManipAxis == EAxisList::X)
749       Обновляет OutputString операцией += с FString::Printf(TEXT(" %0.2f"), Translation.X)
751     Иначе
751       Если (ManipAxis == EAxisList::Y)
753         Обновляет OutputString операцией += с FString::Printf(TEXT(" %0.2f"), Translation.Y)
755       Иначе
755         Если (ManipAxis == EAxisList::Z)
757           Обновляет OutputString операцией += с FString::Printf(TEXT(" %0.2f"), Translation.Z)
761 Если (OutputString.Len() > 0)
763   Объявляет — FCanvasTextItem TextItem( FVector2D(XPos, YPos), FText::FromString( OutputString ), GEngine->GetSmallFont(), FLinearColor::White );
764   Вызывает Canvas->DrawItem( TextItem )
```

<a id="sym-1104509"></a>

## FStaticMeshEditorViewportClient::DrawCanvas

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 768 · function

```
void FStaticMeshEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 768–1032

```
770 Объявляет — auto StaticMeshEditor = StaticMeshEditorPtr.Pin();
771 Объявляет — auto StaticMeshEditorViewport = StaticMeshEditorViewportPtr.Pin();
772 Если (!StaticMeshEditor.IsValid() || !StaticMeshEditorViewport.IsValid() || !StaticMesh || StaticMesh->IsCompiling())
774   Завершает вызов без значения
777 Объявляет — const int32 HalfX = FMath::FloorToInt32(Viewport->GetSizeXY().X / 2 / GetDPIScale());
778 Объявляет — const int32 HalfY = FMath::FloorToInt32(Viewport->GetSizeXY().Y / 2 / GetDPIScale());
781 Если (bShowSockets)
783   Цикл — for (int32 i = 0; i < StaticMesh->Sockets.Num(); i++)
785     Объявляет — UStaticMeshSocket* Socket = StaticMesh->Sockets[i];
786     Если (Socket != nullptr)
788       Объявляет — FMatrix SocketTM;
789       Вызывает Socket->GetSocketMatrix(SocketTM, StaticMeshComponent)
790       Объявляет — const FVector SocketPos = SocketTM.GetOrigin();
791       Объявляет — const FPlane proj = View.Project(SocketPos);
792       Если (proj.W > 0.f)
794         Объявляет — const int32 XPos = FMath::FloorToInt32( HalfX + (HalfX * proj.X) );
795         Объявляет — const int32 YPos = FMath::FloorToInt32( HalfY + (HalfY * (proj.Y * -1)) );
797         Объявляет — FCanvasTextItem TextItem(FVector2D(XPos, YPos), FText::FromString(Socket->SocketName.ToString()), GEngine->GetSmallFont(), FLinearColor(FColor(255, 196, 196)));
798         Вызывает Canvas.DrawItem(TextItem)
800         Если (bManipulating && StaticMeshEditor->GetSelectedSockets().Contains(Socket))
803           Объявляет — FTextSizingParameters Parameters(GEngine->GetSmallFont(), 1.0f, 1.0f);
804           Вызывает UCanvas::CanvasStringSize(Parameters, *Socket->SocketName.ToString())
805           Объявляет — int32 YL = FMath::TruncToInt(Parameters.DrawYL);
807           Вызывает DrawAngles(&Canvas, XPos, YPos + YL, Widget->GetCurrentAxis(), GetWidgetMode(), Socket->RelativeRotation, Socket->RelativeLocation)
818 Если ( bDrawAdditionalData )
820   Объявляет — const TArray<UAssetUserData*>* UserDataArray = StaticMesh->GetAssetUserDataArray();
821   Если (UserDataArray != NULL)
823     Цикл — for (int32 AdditionalDataIndex = 0; AdditionalDataIndex < UserDataArray->Num(); ++AdditionalDataIndex)
825       Если ((*UserDataArray)[AdditionalDataIndex] != NULL)
827         Вызывает (*UserDataArray)[AdditionalDataIndex]->DrawCanvas(Canvas, View)
833 Объявляет — TArray<SStaticMeshEditorViewport::FOverlayTextItem, TInlineAllocator<10>> TextItems;
835 Объявляет — const int32 CurrentLODLevel = [this, &StaticMeshEditor, &View]() { int32 LOD = StaticMeshEditor->GetCurrentLODLevel(); return (LOD == 0) ? ComputeStaticMeshLOD(StaticMesh->GetRenderData(), StaticMeshComponent->Bounds.Origin, static_cast<float>(StaticMeshComponent->Bounds.SphereRadius), View, StaticMesh->GetDefaultMinLOD()) : LOD - 1; }();
844 Если (StaticMesh->IsNaniteEnabled())
846   Операция — typedef Nanite::FSettingsLayout<UStaticMesh, true /* ForceEnable */, true /* HighRes */> TNaniteStaticMeshSettings;
848   Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "NaniteEnabled", "<TextBlock.ShadowedText>Nanite Enabled</> <TextBlock.ShadowedTextWarning>{0}</>"), StaticMeshComponent->bDisplayNaniteFallbackMesh ? NSLOCTEXT("UnrealEd", "ShowingNaniteFallback", "(Showing Fallback)") : FText::GetEmpty()), false, true)
850   Если (StaticMesh->GetRenderData())
852     Объявляет — const Nanite::FResources& Resources = *StaticMesh->GetRenderData()->NaniteResourcesPtr.Get();
853     Если (Resources.RootData.Num() > 0)
855       Объявляет — const FString PositionStr = TNaniteStaticMeshSettings::PositionPrecisionValueToDisplayString(Resources.PositionPrecision);
856       Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "NanitePositionPrecision", "Position Precision: {0}"), FText::FromString(PositionStr)))
858       Объявляет — const FString NormalStr = TNaniteStaticMeshSettings::NormalPrecisionValueToDisplayString(Resources.NormalPrecision);
859       Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "NaniteNormalPrecision", "Normal Precision: {0}"), FText::FromString(NormalStr)))
861       Объявляет — const uint32 NumStreamingPages = Resources.PageStreamingStates.Num() - Resources.NumRootPages;
862       Объявляет — const uint64 RootKB = uint64(Resources.NumRootPages) * NANITE_ROOT_PAGE_GPU_SIZE;
863       Объявляет — const uint64 StreamingKB = uint64(NumStreamingPages) * NANITE_STREAMING_PAGE_GPU_SIZE;
864       Объявляет — const uint64 TotalKB = RootKB + StreamingKB;
866       Объявляет — FNumberFormattingOptions NumberOptions;
867       Записывает в NumberOptions.MinimumFractionalDigits значение 2
868       Записывает в NumberOptions.MaximumFractionalDigits значение 2
870       Вызывает TextItems.Emplace(FText::Format( NSLOCTEXT("UnrealEd", "NaniteResidency", "GPU Memory: Always allocated {0} MB. Streaming {1} MB. Total {2} MB."), FText::AsNumber(RootKB / 1048576.0f, &NumberOptions), FText::AsNumber(StreamingKB / 1048576.0f, &NumberOptions), FText::AsNumber(TotalKB / 1048576.0f, &NumberOptions) ))
880 Если (!StaticMesh->IsNaniteEnabled() || StaticMeshComponent->bDisplayNaniteFallbackMesh)
882   Объявляет — const int32 CurrentMinLODLevel = StaticMesh->GetMinLOD().GetValue();
883   Объявляет — const bool bBelowMinLOD = CurrentLODLevel < CurrentMinLODLevel;
885   Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "LOD_F", "LOD:  {0}"), FText::AsNumber(CurrentLODLevel)), bBelowMinLOD)
887   Если ( bBelowMinLOD )
889     Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "BelowMinLODWarning_F", "Selected LOD is below the minimum of {0}"),FText::AsNumber(CurrentMinLODLevel)), true)
893 Объявляет — const float CurrentScreenSize = ComputeBoundsScreenSize(StaticMeshComponent->Bounds.Origin, static_cast<float>(StaticMeshComponent->Bounds.SphereRadius), View);
894 Объявляет — FNumberFormattingOptions FormatOptions;
895 Записывает в FormatOptions.MinimumFractionalDigits значение 3
896 Записывает в FormatOptions.MaximumFractionalDigits значение 6
897 Записывает в FormatOptions.MaximumIntegralDigits значение 6
898 Вызывает StaticMeshEditorViewport->SetCurrentScreenPercentage(CurrentScreenSize)
900 Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "ScreenSize_F", "Current Screen Size:  {0}"), FText::AsNumber(CurrentScreenSize, &FormatOptions)))
902 Объявляет — const FText StaticMeshTriangleCount = FText::AsNumber(StaticMeshEditorPtr.Pin()->GetNumTriangles(CurrentLODLevel));
903 Объявляет — const FText StaticMeshVertexCount = FText::AsNumber(StaticMeshEditorPtr.Pin()->GetNumVertices(CurrentLODLevel));
905 Если (StaticMesh->IsNaniteEnabled() && StaticMesh->GetRenderData())
907   Объявляет — const Nanite::FResources& Resources = *StaticMesh->GetRenderData()->NaniteResourcesPtr.Get();
908   Если (Resources.RootData.Num() > 0)
911     Объявляет — const FText NaniteTriangleCount = FText::AsNumber(Resources.NumInputTriangles);
912     Объявляет — const FText NaniteVertexCount = FText::AsNumber(Resources.NumInputVertices);
914     Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "Nanite_Triangles_F", "Nanite Triangles:  {0}"), NaniteTriangleCount))
915     Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "Nanite_Vertices_F", "Nanite Vertices:  {0}"), NaniteVertexCount))
918     Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "Fallback_Triangles_F", "Fallback Triangles:  {0}"), StaticMeshTriangleCount))
919     Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "Fallback_Vertices_F", "Fallback Vertices:  {0}"), StaticMeshVertexCount))
922     Объявляет — const FStaticMeshRayTracingProxy* RayTracingProxy = StaticMesh->GetRenderData()->RayTracingProxy;
923     Если (RayTracingProxy && !RayTracingProxy->bUsingRenderingLODs && RayTracingProxy->LODs.Num() > 0)
925       Объявляет — const int32 PreviewLODIndex = FMath::Clamp(RayTracingProxy->PreviewLODLevel, 0, RayTracingProxy->LODs.Num() - 1);
926       Объявляет — const FStaticMeshRayTracingProxyLOD& PreviewLOD = RayTracingProxy->LODs[PreviewLODIndex];
927       Объявляет — const FStaticMeshVertexBuffers* VertexBuffers = RayTracingProxy->LODs[PreviewLODIndex].VertexBuffers;
928       Объявляет — const FRawStaticIndexBuffer* IndexBuffer = RayTracingProxy->LODs[PreviewLODIndex].IndexBuffer;
930       Объявляет — uint32 RayTracingFallbackTriangleCount = 0;
931       Объявляет — uint32 RayTracingFallbackVertexCount = 0;
933       Если (VertexBuffers && IndexBuffer)
935         Записывает в RayTracingFallbackTriangleCount значение IndexBuffer->GetNumIndices() / 3
936         Записывает в RayTracingFallbackVertexCount значение VertexBuffers->PositionVertexBuffer.GetNumVertices()
939       Если (RayTracingFallbackTriangleCount > 0 && RayTracingFallbackVertexCount > 0)
941         Вызывает TextItems.Emplace(FText::Format( NSLOCTEXT("UnrealEd", "RayTracingFallback_Triangles_F", "Ray Tracing Fallback Triangles:  {0}"), FText::AsNumber(RayTracingFallbackTriangleCount)))
944         Вызывает TextItems.Emplace(FText::Format( NSLOCTEXT("UnrealEd", "RayTracingFallback_Vertices_F", "Ray Tracing Fallback Vertices:  {0}"), FText::AsNumber(RayTracingFallbackVertexCount)))
951 Иначе
953   Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "Triangles_F", "Triangles:  {0}"), StaticMeshTriangleCount))
954   Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "Vertices_F", "Vertices:  {0}"), StaticMeshVertexCount))
957 Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "UVChannels_F", "UV Channels:  {0}"), FText::AsNumber(StaticMeshEditorPtr.Pin()->GetNumUVChannels(CurrentLODLevel))))
959 Если (StaticMesh->GetRenderData() && StaticMesh->GetRenderData()->LODResources.Num() > 0)
961   Если (StaticMesh->GetRenderData()->LODResources[0].DistanceFieldData != nullptr )
963     Объявляет — const FDistanceFieldVolumeData& VolumeData = *(StaticMesh->GetRenderData()->LODResources[0].DistanceFieldData);
964     Объявляет — const FIntVector VolumeSize = VolumeData.Mips[0].IndirectionDimensions * DistanceField::UniqueDataBrickSize;
966     Объявляет — float AlwaysLoadedMemoryMb = VolumeData.GetResourceSizeBytes() / (1024.0f * 1024.0f);
967     Объявляет — float HighestResMipMemoryMb = VolumeData.Mips[0].BulkSize / (1024.0f * 1024.0f);
969     Объявляет — FNumberFormattingOptions NumberOptions;
970     Записывает в NumberOptions.MinimumFractionalDigits значение 2
971     Записывает в NumberOptions.MaximumFractionalDigits значение 2
973     Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "DistanceFieldRes_F", "Distance Field:  {0}x{1}x{2} = {3}Mb always loaded, {4}Mb streamed"), FText::AsNumber(VolumeSize.X), FText::AsNumber(VolumeSize.Y), FText::AsNumber(VolumeSize.Z), FText::AsNumber(AlwaysLoadedMemoryMb, &NumberOptions), FText::AsNumber(HighestResMipMemoryMb, &NumberOptions)))
978 Вызывает TextItems.Emplace( FText::Format(NSLOCTEXT("UnrealEd", "ApproxSize_F", "Approx Size: {0}x{1}x{2}"), FText::AsNumber(int32(StaticMesh->GetBounds().BoxExtent.X * 2.0f)), // x2 as artists wanted length not radius FText::AsNumber(int32(StaticMesh->GetBounds().BoxExtent.Y * 2.0f)), FText::AsNumber(int32(StaticMesh->GetBounds().BoxExtent.Z * 2.0f))))
985 Если (StaticMesh->GetBodySetup())
987   Объявляет — UBodySetup* MeshBodySetup = StaticMesh->GetBodySetup();
988   Вызывает TextItems.Emplace(FText::Format(NSLOCTEXT("UnrealEd", "NumPrimitives_F", "Num Collision Primitives:  {0}"), FText::AsNumber(MeshBodySetup->AggGeom.GetElementCount())))
990   Если (MeshBodySetup->bNeverNeedsCookedCollisionData)
992     Вызывает TextItems.Emplace(NSLOCTEXT("UnrealEd", "NumPrimitivesCookWarning", "\tbNeverNeedsCookedCollisionData Enabled, no collision data will be used."), true)
997 Если (StaticMesh->GetRenderData())
999   Объявляет — FNumberFormattingOptions NumberOptions;
1000   Записывает в NumberOptions.MinimumFractionalDigits значение 2
1001   Записывает в NumberOptions.MaximumFractionalDigits значение 2
1003   Вызывает TextItems.Emplace( FText::Format(NSLOCTEXT("UnrealEd", "EstimatedCompressedSize", "Estimated Compressed Disk Size: {0} MB ({1} MB Nanite)"), FText::AsNumber(StaticMesh->GetRenderData()->EstimatedCompressedSize / 1048576.0f, &NumberOptions), FText::AsNumber(StaticMesh->GetRenderData()->EstimatedNaniteTotalCompressedSize / 1048576.0f, &NumberOptions)))
1009 Если (StaticMeshComponent && StaticMeshComponent->SectionIndexPreview != INDEX_NONE)
1011   Вызывает TextItems.Emplace(NSLOCTEXT("UnrealEd", "MeshSectionsHiddenWarning", "Mesh Sections Hidden"))
1014 Вызывает StaticMeshEditorViewport->PopulateOverlayText(MakeArrayView(TextItems))
1016 Объявляет — int32 X = Canvas.GetRenderTarget()->GetSizeXY().X - 300;
1017 Объявляет — int32 Y = 30;
1019 Если (StaticMesh->GetBodySetup() && (!(StaticMesh->GetBodySetup()->bHasCookedCollisionData || StaticMesh->GetBodySetup()->bNeverNeedsCookedCollisionData) || StaticMesh->GetBodySetup()->bFailedToCreatePhysicsMeshes))
1021   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "NoCookedCollisionObject", "NO COOKED COLLISION OBJECT: TOO SMALL?");
1022   Вызывает Canvas.DrawShadowedText(static_cast<float>(X), static_cast<float>(Y), Message, GetStatsFont(), FLinearColor(1.0f, 0.05f, 0.05f, 1.0f))
1025 Если (bDrawUVs && StaticMesh->GetRenderData() && StaticMesh->GetRenderData()->LODResources.Num() > 0)
1027   Объявляет — const int32 YPos = 160;
1028   Вызывает DrawUVsForMesh(Viewport, &Canvas, YPos)
1031 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
```

<a id="sym-1104510"></a>

## FStaticMeshEditorViewportClient::DrawCanvas::__anone9028afc0202

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 836 · function

```
FStaticMeshEditorViewportClient::DrawCanvas::__anone9028afc0202()
```

Лямбда AST · строки 836–842

```
835 Захват лямбды — [this, &StaticMeshEditor, &View]
837 Объявляет — int32 LOD = StaticMeshEditor->GetCurrentLODLevel();
838 Возвращает (LOD == 0) ? ComputeStaticMeshLOD(StaticMesh->GetRenderData(), StaticMeshComponent->Bounds.Origin, static_cast<float>(StaticMeshComponent->Bounds.SphereRadius), View, StaticMesh->GetDefaultMinLOD()) : LOD - 1
```

<a id="sym-1104511"></a>

## FStaticMeshEditorViewportClient::DrawUVsForMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1034 · function

```
void FStaticMeshEditorViewportClient::DrawUVsForMesh(FViewport * InViewport,FCanvas * InCanvas,int32 InTextYPos)
```

AST · строки 1034–1042

```
1037 Объявляет — const uint32 LODLevel = FMath::Clamp(StaticMeshComponent->ForcedLodModel - 1, 0, StaticMesh->GetRenderData()->LODResources.Num() - 1);
1039 Объявляет — int32 UVChannel = StaticMeshEditorPtr.Pin()->GetCurrentUVChannel();
1041 Вызывает DrawUVs(InViewport, InCanvas, InTextYPos, LODLevel, UVChannel, SelectedEdgeTexCoords[UVChannel], StaticMeshComponent->GetStaticMesh()->GetRenderData(), NULL)
```

<a id="sym-1104512"></a>

## FStaticMeshEditorViewportClient::MouseMove

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1044 · function

```
void FStaticMeshEditorViewportClient::MouseMove(FViewport * InViewport,int32 x,int32 y)
```

Передаёт управление FEditorViewportClient::MouseMove с аргументами InViewport,x,y. Сам вызов записан как отдельная инструкция.

AST · строки 1044–1047

```
1046 Вызывает FEditorViewportClient::MouseMove(InViewport,x,y)
```

<a id="sym-1104513"></a>

## FStaticMeshEditorViewportClient::InputKey

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1049 · function

```
bool FStaticMeshEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 1049–1059

```
1051 Объявляет — bool bHandled = FEditorViewportClient::InputKey(EventArgs);
1054 Обновляет bHandled операцией |= с InputTakeScreenshot( EventArgs.Viewport, EventArgs.Key, EventArgs.Event )
1056 Обновляет bHandled операцией |= с AdvancedPreviewScene->HandleInputKey(EventArgs)
1058 Возвращает bHandled
```

<a id="sym-1104514"></a>

## FStaticMeshEditorViewportClient::InputAxis

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1061 · function

```
bool FStaticMeshEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

AST · строки 1061–1079

```
1063 Объявляет — bool bResult = true;
1065 Если (!bDisableInput)
1067   Записывает в bResult значение AdvancedPreviewScene->HandleViewportInput(Args.Viewport, Args.InputDevice, Args.Key, Args.AmountDepressed, Args.DeltaTime, Args.NumSamples, Args.IsGamepad())
1068   Если (bResult)
1070     Вызывает Invalidate()
1072   Иначе
1074     Записывает в bResult значение FEditorViewportClient::InputAxis(Args)
1078 Возвращает bResult
```

<a id="sym-1104515"></a>

## FStaticMeshEditorViewportClient::ProcessClick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1081 · function

```
void FStaticMeshEditorViewportClient::ProcessClick(class FSceneView & InView,class HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 1081–1419

```
1083 Объявляет — const bool bCtrlDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
1085 Объявляет — bool ClearSelectedSockets = true;
1086 Объявляет — bool ClearSelectedPrims = true;
1087 Объявляет — bool ClearSelectedEdges = true;
1089 Если ( HitProxy )
1091   Если (HitProxy->IsA( HSMESocketProxy::StaticGetType() ) )
1093     Объявляет — HSMESocketProxy* SocketProxy = (HSMESocketProxy*)HitProxy;
1095     Объявляет — UStaticMeshSocket* Socket = NULL;
1097     Если (SocketProxy->SocketIndex < StaticMesh->Sockets.Num())
1099       Записывает в Socket значение StaticMesh->Sockets[SocketProxy->SocketIndex]
1102     Если (Socket)
1104       Если (!bCtrlDown)
1106         Вызывает StaticMeshEditorPtr.Pin()->SetSelectedSocket(Socket)
1108       Иначе
1111         Если (StaticMeshEditorPtr.Pin()->GetSelectedSockets().Contains(Socket))
1113           Вызывает StaticMeshEditorPtr.Pin()->RemoveSelectedSocket(Socket)
1115         Иначе
1117           Вызывает StaticMeshEditorPtr.Pin()->AddSelectedSocket(Socket)
1122     Записывает в ClearSelectedSockets значение false
1124   Иначе
1124     Если (HitProxy->IsA(HSMECollisionProxy::StaticGetType()) && StaticMesh->GetBodySetup())
1126       Объявляет — HSMECollisionProxy* CollisionProxy = (HSMECollisionProxy*)HitProxy;
1128       Если (StaticMeshEditorPtr.Pin()->IsSelectedPrim(CollisionProxy->PrimData))
1130         Если (!bCtrlDown)
1132           Вызывает StaticMeshEditorPtr.Pin()->AddSelectedPrim(CollisionProxy->PrimData, true)
1134         Иначе
1136           Вызывает StaticMeshEditorPtr.Pin()->RemoveSelectedPrim(CollisionProxy->PrimData)
1139       Иначе
1141         Вызывает StaticMeshEditorPtr.Pin()->AddSelectedPrim(CollisionProxy->PrimData, !bCtrlDown)
1145       Если (WidgetMode == UE::Widget::WM_None)
1147         Записывает в WidgetMode значение UE::Widget::WM_Translate
1150       Записывает в ClearSelectedPrims значение false
1152     Иначе
1152       Если (IsShowSocketsChecked() && HitProxy->IsA(HSMEVertexProxy::StaticGetType()))
1154         Объявляет — TArray<UStaticMeshSocket*> Sockets = StaticMeshEditorPtr.Pin()->GetSelectedSockets();
1156         Перебор — for (UStaticMeshSocket* Socket : Sockets)
1158           Объявляет — HSMEVertexProxy* VertexProxy = (HSMEVertexProxy*)HitProxy;
1159           Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditor = StaticMeshEditorPtr.Pin();
1160           Если (StaticMeshEditor.IsValid())
1162             Объявляет — FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[StaticMeshEditor->GetCurrentLODIndex()];
1163             Объявляет — FIndexArrayView Indices = LODModel.IndexBuffer.GetArrayView();
1164             Объявляет — const uint32 Index = Indices[VertexProxy->Index];
1166             Записывает в Socket->RelativeLocation значение (FVector)LODModel.VertexBuffers.PositionVertexBuffer.VertexPosition(Index)
1167             Записывает в Socket->RelativeRotation значение FRotator(FRotationMatrix44f::MakeFromYZ(LODModel.VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(Index), LODModel.VertexBuffers.StaticMeshVertexBuffer.VertexTangentX(Index)).Rotator())
1169             Записывает в ClearSelectedSockets значение false
1174 Иначе
1176   Объявляет — const bool bShiftDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
1178   Если (!bCtrlDown && !bShiftDown)
1180     Вызывает SelectedEdgeIndices.Empty()
1184   Если ( StaticMeshComponent != NULL && Viewport->GetSizeXY().X > 0 && Viewport->GetSizeXY().Y > 0 )
1186     Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( Viewport, GetScene(), EngineShowFlags ));
1187     Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
1188     Объявляет — FViewportClick ViewportClick(View, this, Key, Event, HitX, HitY);
1190     Объявляет — const FVector ClickLineStart( ViewportClick.GetOrigin() );
1191     Объявляет — const FVector ClickLineEnd( ViewportClick.GetOrigin() + ViewportClick.GetDirection() * HALF_WORLD_MAX );
1203     Объявляет — const float WorldSpaceMinClickDistance = 100.0f;
1205     Объявляет — float ClosestEdgeDistance = FLT_MAX;
1206     Объявляет — TArray< int32 > ClosestEdgeIndices;
1207     Объявляет — FVector ClosestEdgeVertices[ 2 ];
1209     Объявляет — const uint32 LODLevel = FMath::Clamp( StaticMeshComponent->ForcedLodModel - 1, 0, StaticMeshComponent->GetStaticMesh()->GetNumLODs() - 1 );
1210     Если (StaticMeshComponent->GetStaticMesh()->HasValidRenderData(true, LODLevel))
1212       Объявляет — FStaticMeshLODResources& RenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[LODLevel];
1214       Объявляет — int32 NumBackFacingTriangles = 0;
1215       Цикл — for (int32 SectionIndex = 0; SectionIndex < RenderData.Sections.Num(); ++SectionIndex)
1217         Объявляет — const FStaticMeshSection& Section = RenderData.Sections[SectionIndex];
1218         Объявляет — const int32 FaceMaterialIndex = Section.MaterialIndex;
1219         Объявляет — const int32 NumFaces = Section.NumTriangles;
1220         Объявляет — uint32 IndexBufferIndex = Section.FirstIndex;
1221         Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
1223           Объявляет — FVector VertexPosition[3];
1224           Объявляет — uint32 VertexIndex[3];
1225           Объявляет — uint32 WedgeIndex[3];
1226           Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
1228             Записывает в WedgeIndex[Corner] значение IndexBufferIndex
1229             Записывает в VertexIndex[Corner] значение RenderData.IndexBuffer.GetIndex(IndexBufferIndex)
1230             Записывает в VertexPosition[Corner] значение (FVector)RenderData.VertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex[Corner])
1231             Операция — IndexBufferIndex++
1235           Объявляет — bool bIsBackFacing = false;
1236           Объявляет — bool bIsTwoSided = false;
1237           Объявляет — UMaterialInterface* Material = StaticMeshComponent->GetMaterial(FaceMaterialIndex);
1238           Если (Material && Material->GetMaterial())
1240             Записывает в bIsTwoSided значение Material->IsTwoSided()
1242           Если (!bIsTwoSided)
1245             Объявляет — const FVector A = VertexPosition[0];
1246             Объявляет — const FVector B = VertexPosition[1];
1247             Объявляет — const FVector C = VertexPosition[2];
1250             Объявляет — const FVector BA = A - B;
1251             Объявляет — const FVector CA = A - C;
1252             Объявляет — const FVector TriangleNormal = (CA ^ BA).GetSafeNormal();
1255             Объявляет — const FVector ComponentSpaceViewOrigin = StaticMeshComponent->GetComponentTransform().InverseTransformPosition(View->ViewMatrices.GetViewOrigin());
1258             Записывает в bIsBackFacing значение (FVector::PointPlaneDist(ComponentSpaceViewOrigin, A, TriangleNormal) < 0.0f)
1261           Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
1263             Объявляет — const int32 Corner2 = (Corner + 1) % 3;
1265             Объявляет — FVector EdgeVertices[2];
1266             Записывает в EdgeVertices[0] значение VertexPosition[Corner]
1267             Записывает в EdgeVertices[1] значение VertexPosition[Corner2]
1273             Если (ClosestEdgeIndices.Num() > 0 && ((EdgeVertices[0].Equals(ClosestEdgeVertices[0]) && EdgeVertices[1].Equals(ClosestEdgeVertices[1])) || (EdgeVertices[0].Equals(ClosestEdgeVertices[1]) && EdgeVertices[1].Equals(ClosestEdgeVertices[0]))))
1278               Вызывает ClosestEdgeIndices.Add(WedgeIndex[Corner])
1281               Если (bIsBackFacing && !bIsTwoSided)
1283                 Операция — ++NumBackFacingTriangles
1286             Иначе
1288               Объявляет — FVector WorldSpaceEdgeStart(StaticMeshComponent->GetComponentTransform().TransformPosition(EdgeVertices[0]));
1289               Объявляет — FVector WorldSpaceEdgeEnd(StaticMeshComponent->GetComponentTransform().TransformPosition(EdgeVertices[1]));
1292               Объявляет — FVector ClosestPointToEdgeOnClickLine;
1293               Объявляет — FVector ClosestPointToClickLineOnEdge;
1294               Вызывает FMath::SegmentDistToSegment( ClickLineStart, ClickLineEnd, WorldSpaceEdgeStart, WorldSpaceEdgeEnd, ClosestPointToEdgeOnClickLine, ClosestPointToClickLineOnEdge)
1303               Объявляет — const float MinDistanceToEdgeSquared = static_cast<float>( (ClosestPointToClickLineOnEdge - ClosestPointToEdgeOnClickLine).SizeSquared() );
1305               Если (MinDistanceToEdgeSquared <= WorldSpaceMinClickDistance)
1307                 Если (MinDistanceToEdgeSquared <= ClosestEdgeDistance)
1310                   Записывает в ClosestEdgeDistance значение MinDistanceToEdgeSquared
1311                   Записывает в ClosestEdgeVertices[0] значение EdgeVertices[0]
1312                   Записывает в ClosestEdgeVertices[1] значение EdgeVertices[1]
1314                   Вызывает ClosestEdgeIndices.Reset()
1315                   Вызывает ClosestEdgeIndices.Add(WedgeIndex[Corner])
1318                   Записывает в NumBackFacingTriangles значение (bIsBackFacing && !bIsTwoSided) ? 1 : 0
1329       Если (ClosestEdgeIndices.Num() > 0 && ClosestEdgeIndices.Num() > NumBackFacingTriangles)
1331         Цикл — for (int32 CurIndex = 0; CurIndex < ClosestEdgeIndices.Num(); ++CurIndex)
1333           Объявляет — const int32 CurEdgeIndex = ClosestEdgeIndices[CurIndex];
1335           Если (bCtrlDown)
1338             Если (SelectedEdgeIndices.Contains(CurEdgeIndex))
1340               Вызывает SelectedEdgeIndices.Remove(CurEdgeIndex)
1342             Иначе
1344               Вызывает SelectedEdgeIndices.Add(CurEdgeIndex)
1347           Иначе
1350             Вызывает SelectedEdgeIndices.Add(CurEdgeIndex)
1355         Вызывает SelectedEdgeVertices.Reset()
1356         Цикл — for (int32 TexCoordIndex = 0; TexCoordIndex < MAX_STATIC_TEXCOORDS; ++TexCoordIndex)
1358           Вызывает SelectedEdgeTexCoords[TexCoordIndex].Reset()
1361         Цикл — for (FSelectedEdgeSet::TIterator SelectionIt(SelectedEdgeIndices); SelectionIt; ++SelectionIt)
1363           Объявляет — const uint32 EdgeIndex = *SelectionIt;
1364           Объявляет — const uint32 FaceIndex = EdgeIndex / 3;
1366           Объявляет — const uint32 WedgeIndex = FaceIndex * 3 + (EdgeIndex % 3);
1367           Объявляет — const uint32 WedgeIndex2 = FaceIndex * 3 + ((EdgeIndex + 1) % 3);
1369           Объявляет — const uint32 VertexIndex = RenderData.IndexBuffer.GetIndex(WedgeIndex);
1370           Объявляет — const uint32 VertexIndex2 = RenderData.IndexBuffer.GetIndex(WedgeIndex2);
1372           Объявляет — FVector EdgeVertices[2];
1373           Записывает в EdgeVertices[0] значение (FVector)RenderData.VertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex)
1374           Записывает в EdgeVertices[1] значение (FVector)RenderData.VertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex2)
1376           Вызывает SelectedEdgeVertices.Add(EdgeVertices[0])
1377           Вызывает SelectedEdgeVertices.Add(EdgeVertices[1])
1380           Цикл — for (uint32 TexCoordIndex = 0; TexCoordIndex < MAX_STATIC_TEXCOORDS; ++TexCoordIndex)
1382             Если (RenderData.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() > TexCoordIndex)
1384               Объявляет — FVector2D UVIndex1, UVIndex2;
1385               Записывает в UVIndex1 значение FVector2D(RenderData.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, TexCoordIndex))
1386               Записывает в UVIndex2 значение FVector2D(RenderData.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex2, TexCoordIndex))
1387               Вызывает SelectedEdgeTexCoords[TexCoordIndex].Add(UVIndex1)
1388               Вызывает SelectedEdgeTexCoords[TexCoordIndex].Add(UVIndex2)
1393         Записывает в ClearSelectedEdges значение false
1400 Если (ClearSelectedSockets && StaticMeshEditorPtr.Pin()->HasSelectedSockets())
1402   Вызывает StaticMeshEditorPtr.Pin()->SetSelectedSocket(NULL)
1404 Если (ClearSelectedPrims)
1406   Вызывает StaticMeshEditorPtr.Pin()->ClearSelectedPrims()
1408 Если (ClearSelectedEdges)
1410   Вызывает SelectedEdgeIndices.Empty()
1411   Вызывает SelectedEdgeVertices.Empty()
1412   Цикл — for (int32 TexCoordIndex = 0; TexCoordIndex < MAX_STATIC_TEXCOORDS; ++TexCoordIndex)
1414     Вызывает SelectedEdgeTexCoords[TexCoordIndex].Empty()
1418 Вызывает Invalidate()
```

<a id="sym-1104516"></a>

## FStaticMeshEditorViewportClient::PerspectiveCameraMoved

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1421 · function

```
void FStaticMeshEditorViewportClient::PerspectiveCameraMoved()
```

AST · строки 1421–1449

```
1423 Вызывает FEditorViewportClient::PerspectiveCameraMoved()
1428 Если (GetViewTransform().IsPlaying())
1430   Завершает вызов без значения
1435 Объявляет — const bool bWasOrbit = bUsingOrbitCamera;
1436 Объявляет — const FVector OldCameraLocation = GetViewLocation();
1437 Объявляет — const FRotator OldCameraRotation = GetViewRotation();
1438 Вызывает ToggleOrbitCamera(true)
1440 Объявляет — const FVector OrbitPoint = GetLookAtLocation();
1441 Объявляет — const FVector OrbitZoom = GetViewLocation() - OrbitPoint;
1442 Вызывает StaticMesh->SetEditorCameraPosition(FAssetEditorOrbitCameraPosition( OrbitPoint, OrbitZoom, GetViewRotation() ))
1448 Вызывает ToggleOrbitCamera(bWasOrbit)
```

<a id="sym-1104517"></a>

## FStaticMeshEditorViewportClient::UpdateSimpleCollisionDisplay

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1451 · function

```
void FStaticMeshEditorViewportClient::UpdateSimpleCollisionDisplay()
```

AST · строки 1451–1461

```
1453 Если (StaticMeshComponent != nullptr)
1456   Записывает в StaticMeshComponent->bDrawMeshCollisionIfSimple значение bShowSimpleCollision
1457   Вызывает StaticMeshComponent->MarkRenderStateDirty()
1460 Вызывает Invalidate()
```

<a id="sym-1104518"></a>

## FStaticMeshEditorViewportClient::UpdateComplexCollisionDisplay

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1463 · function

```
void FStaticMeshEditorViewportClient::UpdateComplexCollisionDisplay()
```

AST · строки 1463–1488

```
1465 Если (StaticMesh)
1467   Если (UObject* CDPObj = StaticMesh->ComplexCollisionMesh)
1469     Если (IInterface_CollisionDataProvider* CDP = Cast<IInterface_CollisionDataProvider>(CDPObj))
1471       Записывает в CollisionMeshData значение FTriMeshCollisionData()
1472       Вызывает CDP->GetPhysicsTriMeshData(&CollisionMeshData, true)
1474     Если (StaticMeshComponent != nullptr)
1476       Записывает в StaticMeshComponent->bDrawMeshCollisionIfComplex значение false
1477       Вызывает StaticMeshComponent->MarkRenderStateDirty()
1480   Иначе
1480     Если (StaticMeshComponent != nullptr)
1482       Записывает в StaticMeshComponent->bDrawMeshCollisionIfComplex значение bShowComplexCollision
1483       Вызывает StaticMeshComponent->MarkRenderStateDirty()
1487 Вызывает Invalidate()
```

<a id="sym-1104519"></a>

## FStaticMeshEditorViewportClient::SetFloorAndEnvironmentVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1490 · function

```
void FStaticMeshEditorViewportClient::SetFloorAndEnvironmentVisibility(const bool bVisible)
```

AST · строки 1490–1494

```
1492 Вызывает AdvancedPreviewScene->SetFloorVisibility(bVisible, true)
1493 Вызывает AdvancedPreviewScene->SetEnvironmentVisibility(bVisible, true)
```

<a id="sym-1104520"></a>

## FStaticMeshEditorViewportClient::SetPreviewMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1496 · function

```
void FStaticMeshEditorViewportClient::SetPreviewMesh(UStaticMesh * InStaticMesh,UStaticMeshComponent * InStaticMeshComponent,bool bResetCamera)
```

AST · строки 1496–1545

```
1498 Записывает в StaticMesh значение InStaticMesh
1499 Записывает в StaticMeshComponent значение InStaticMeshComponent
1501 Вызывает UpdateSimpleCollisionDisplay()
1502 Вызывает UpdateComplexCollisionDisplay()
1504 Если (bResetCamera)
1508   Объявляет — const USceneThumbnailInfo* const AssetThumbnailInfo = Cast<USceneThumbnailInfo>(StaticMesh->GetThumbnailInfo());
1509   Объявляет — const USceneThumbnailInfo* const DefaultThumbnailInfo = USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>();
1512   Объявляет — const USceneThumbnailInfo* const ThumbnailInfo = (AssetThumbnailInfo) ? AssetThumbnailInfo : DefaultThumbnailInfo;
1513   Вызывает check(ThumbnailInfo)
1515   Объявляет — FRotator ThumbnailAngle;
1516   Записывает в ThumbnailAngle.Pitch значение ThumbnailInfo->OrbitPitch
1517   Записывает в ThumbnailAngle.Yaw значение ThumbnailInfo->OrbitYaw
1518   Записывает в ThumbnailAngle.Roll значение 0
1519   Объявляет — const float ThumbnailDistance = ThumbnailInfo->OrbitZoom;
1521   Объявляет — const float CameraY = static_cast<float>( StaticMesh->GetBounds().SphereRadius / (75.0f * PI / 360.0f) );
1522   Вызывает SetCameraSetup( FVector::ZeroVector, ThumbnailAngle, FVector(0.0f, CameraY + ThumbnailDistance - AutoViewportOrbitCameraTranslate, 0.0f), StaticMesh->GetBounds().Origin, -FVector(0, CameraY, 0), FRotator(0, 90.f, 0) )
1531   Если (!AssetThumbnailInfo && StaticMesh->GetEditorCameraPosition().bIsSet)
1535     Объявляет — const bool bWasOrbit = bUsingOrbitCamera;
1536     Вызывает ToggleOrbitCamera(true)
1538     Вызывает SetViewRotation(StaticMesh->GetEditorCameraPosition().CamOrbitRotation)
1539     Вызывает SetViewLocation(StaticMesh->GetEditorCameraPosition().CamOrbitPoint + StaticMesh->GetEditorCameraPosition().CamOrbitZoom)
1540     Вызывает SetLookAtLocation(StaticMesh->GetEditorCameraPosition().CamOrbitPoint)
1542     Вызывает ToggleOrbitCamera(bWasOrbit)
```

<a id="sym-1104521"></a>

## FStaticMeshEditorViewportClient::ToggleShowNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1547 · function

```
void FStaticMeshEditorViewportClient::ToggleShowNormals()
```

AST · строки 1547–1555

```
1549 Записывает в bDrawNormals значение !bDrawNormals
1550 Если (FEngineAnalytics::IsAvailable())
1552   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawNormals"), bDrawNormals ? TEXT("True") : TEXT("False"))
1554 Вызывает Invalidate()
```

<a id="sym-1104522"></a>

## FStaticMeshEditorViewportClient::SetShowNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1558 · function

```
void FStaticMeshEditorViewportClient::SetShowNormals(bool bShowOn)
```

AST · строки 1558–1566

```
1560 Записывает в bDrawNormals значение bShowOn
1561 Если (FEngineAnalytics::IsAvailable())
1563   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawNormals"), bDrawNormals ? TEXT("True") : TEXT("False"))
1565 Вызывает Invalidate()
```

<a id="sym-1104523"></a>

## FStaticMeshEditorViewportClient::SetShowTangents

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1568 · function

```
void FStaticMeshEditorViewportClient::SetShowTangents(bool bShowOn)
```

AST · строки 1568–1576

```
1570 Записывает в bDrawTangents значение bShowOn
1571 Если (FEngineAnalytics::IsAvailable())
1573   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawTangents"), bDrawTangents ? TEXT("True") : TEXT("False"))
1575 Вызывает Invalidate()
```

<a id="sym-1104524"></a>

## FStaticMeshEditorViewportClient::SetShowBinormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1578 · function

```
void FStaticMeshEditorViewportClient::SetShowBinormals(bool bShowOn)
```

AST · строки 1578–1586

```
1580 Записывает в bDrawBinormals значение bShowOn
1581 Если (FEngineAnalytics::IsAvailable())
1583   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawBinormals"), bDrawBinormals ? TEXT("True") : TEXT("False"))
1585 Вызывает Invalidate()
```

<a id="sym-1104525"></a>

## FStaticMeshEditorViewportClient::SetShowSimpleCollisions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1588 · function

```
void FStaticMeshEditorViewportClient::SetShowSimpleCollisions(bool bShowOn)
```

AST · строки 1588–1608

```
1591 Если (bShowSimpleCollision != bShowOn)
1593   Вызывает ToggleShowSimpleCollision()
1594   Если (FEngineAnalytics::IsAvailable())
1596     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bShowComplexCollision"), bShowPivot ? TEXT("True") : TEXT("False"))
1598   Вызывает Invalidate()
1602 Записывает в bShowSimpleCollision значение bShowOn
1603 Если (FEngineAnalytics::IsAvailable())
1605   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bShowSimpleCollision"), bShowPivot ? TEXT("True") : TEXT("False"))
1607 Вызывает Invalidate()
```

<a id="sym-1104526"></a>

## FStaticMeshEditorViewportClient::SetShowComplexCollisions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1610 · function

```
void FStaticMeshEditorViewportClient::SetShowComplexCollisions(bool bShowOn)
```

AST · строки 1610–1622

```
1613 Если (bShowComplexCollision != bShowOn)
1615   Вызывает ToggleShowComplexCollision()
1616   Если (FEngineAnalytics::IsAvailable())
1618     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bShowComplexCollision"), bShowPivot ? TEXT("True") : TEXT("False"))
1620   Вызывает Invalidate()
```

<a id="sym-1104527"></a>

## FStaticMeshEditorViewportClient::SetShowPivots

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1624 · function

```
void FStaticMeshEditorViewportClient::SetShowPivots(bool bShowOn)
```

AST · строки 1624–1632

```
1626 Записывает в bShowPivot значение bShowOn
1627 Если (FEngineAnalytics::IsAvailable())
1629   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bShowPivot"), bShowPivot ? TEXT("True") : TEXT("False"))
1631 Вызывает Invalidate()
```

<a id="sym-1104528"></a>

## FStaticMeshEditorViewportClient::SetShowGrids

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1634 · function

```
void FStaticMeshEditorViewportClient::SetShowGrids(bool bShowOn)
```

AST · строки 1634–1642

```
1636 Записывает в EngineShowFlags.Grid значение bShowOn
1637 Если (FEngineAnalytics::IsAvailable())
1639   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("EngineShowFlags.Grid"), EngineShowFlags.Grid ? TEXT("True") : TEXT("False"))
1641 Вызывает Invalidate()
```

<a id="sym-1104529"></a>

## FStaticMeshEditorViewportClient::SetShowVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1644 · function

```
void FStaticMeshEditorViewportClient::SetShowVertices(bool bShowOn)
```

AST · строки 1644–1652

```
1646 Записывает в bDrawVertices значение bShowOn
1647 Если (FEngineAnalytics::IsAvailable())
1649   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawVertices"), bDrawVertices ? TEXT("True") : TEXT("False"))
1651 Вызывает Invalidate()
```

<a id="sym-1104530"></a>

## FStaticMeshEditorViewportClient::SetShowWireframes

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1655 · function

```
void FStaticMeshEditorViewportClient::SetShowWireframes(bool bShowOn)
```

AST · строки 1655–1658

```
1656 Пустое тело функции.
```

<a id="sym-1104531"></a>

## FStaticMeshEditorViewportClient::SetShowVertexColors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1661 · function

```
void FStaticMeshEditorViewportClient::SetShowVertexColors(bool bShowOn)
```

AST · строки 1661–1664

```
1662 Пустое тело функции.
```

<a id="sym-1104532"></a>

## FStaticMeshEditorViewportClient::ToggleDrawUVOverlay

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1667 · function

```
void FStaticMeshEditorViewportClient::ToggleDrawUVOverlay()
```

Передаёт управление SetDrawUVOverlay с аргументами !bDrawUVs. Сам вызов записан как отдельная инструкция.

AST · строки 1667–1670

```
1669 Вызывает SetDrawUVOverlay(!bDrawUVs)
```

<a id="sym-1104533"></a>

## FStaticMeshEditorViewportClient::SetDrawUVOverlay

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1672 · function

```
void FStaticMeshEditorViewportClient::SetDrawUVOverlay(bool bShouldDraw)
```

AST · строки 1672–1680

```
1674 Записывает в bDrawUVs значение bShouldDraw
1675 Если (FEngineAnalytics::IsAvailable())
1677   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawUVs"), bDrawUVs ? TEXT("True") : TEXT("False"))
1679 Вызывает Invalidate()
```

<a id="sym-1104534"></a>

## FStaticMeshEditorViewportClient::IsDrawUVOverlayChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1682 · function

```
bool FStaticMeshEditorViewportClient::IsDrawUVOverlayChecked() const
```

AST · строки 1682–1685

```
1684 Возвращает bDrawUVs
```

<a id="sym-1104535"></a>

## FStaticMeshEditorViewportClient::IsShowNormalsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1687 · function

```
bool FStaticMeshEditorViewportClient::IsShowNormalsChecked() const
```

AST · строки 1687–1690

```
1689 Возвращает bDrawNormals
```

<a id="sym-1104536"></a>

## FStaticMeshEditorViewportClient::ToggleShowTangents

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1692 · function

```
void FStaticMeshEditorViewportClient::ToggleShowTangents()
```

AST · строки 1692–1700

```
1694 Записывает в bDrawTangents значение !bDrawTangents
1695 Если (FEngineAnalytics::IsAvailable())
1697   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawTangents"), bDrawTangents ? TEXT("True") : TEXT("False"))
1699 Вызывает Invalidate()
```

<a id="sym-1104537"></a>

## FStaticMeshEditorViewportClient::IsShowTangentsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1702 · function

```
bool FStaticMeshEditorViewportClient::IsShowTangentsChecked() const
```

AST · строки 1702–1705

```
1704 Возвращает bDrawTangents
```

<a id="sym-1104538"></a>

## FStaticMeshEditorViewportClient::ToggleShowBinormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1707 · function

```
void FStaticMeshEditorViewportClient::ToggleShowBinormals()
```

AST · строки 1707–1715

```
1709 Записывает в bDrawBinormals значение !bDrawBinormals
1710 Если (FEngineAnalytics::IsAvailable())
1712   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawBinormals"), bDrawBinormals ? TEXT("True") : TEXT("False"))
1714 Вызывает Invalidate()
```

<a id="sym-1104539"></a>

## FStaticMeshEditorViewportClient::IsShowBinormalsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1717 · function

```
bool FStaticMeshEditorViewportClient::IsShowBinormalsChecked() const
```

AST · строки 1717–1720

```
1719 Возвращает bDrawBinormals
```

<a id="sym-1104540"></a>

## FStaticMeshEditorViewportClient::ToggleDrawVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1722 · function

```
void FStaticMeshEditorViewportClient::ToggleDrawVertices()
```

AST · строки 1722–1730

```
1724 Записывает в bDrawVertices значение !bDrawVertices
1725 Если (FEngineAnalytics::IsAvailable())
1727   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawVertices"), bDrawVertices ? TEXT("True") : TEXT("False"))
1729 Вызывает Invalidate()
```

<a id="sym-1104541"></a>

## FStaticMeshEditorViewportClient::IsDrawVerticesChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1732 · function

```
bool FStaticMeshEditorViewportClient::IsDrawVerticesChecked() const
```

AST · строки 1732–1735

```
1734 Возвращает bDrawVertices
```

<a id="sym-1104542"></a>

## FStaticMeshEditorViewportClient::ToggleShowSimpleCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1737 · function

```
void FStaticMeshEditorViewportClient::ToggleShowSimpleCollision()
```

AST · строки 1737–1747

```
1739 Записывает в bShowSimpleCollision значение !bShowSimpleCollision
1740 Вызывает StaticMeshEditorPtr.Pin()->ClearSelectedPrims()
1741 Вызывает UpdateSimpleCollisionDisplay()
1743 Если (FEngineAnalytics::IsAvailable())
1745   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bShowCollision"), (bShowSimpleCollision || bShowComplexCollision) ? TEXT("True") : TEXT("False"))
```

<a id="sym-1104543"></a>

## FStaticMeshEditorViewportClient::IsShowSimpleCollisionChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1749 · function

```
bool FStaticMeshEditorViewportClient::IsShowSimpleCollisionChecked() const
```

AST · строки 1749–1752

```
1751 Возвращает bShowSimpleCollision
```

<a id="sym-1104544"></a>

## FStaticMeshEditorViewportClient::ToggleShowComplexCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1754 · function

```
void FStaticMeshEditorViewportClient::ToggleShowComplexCollision()
```

AST · строки 1754–1763

```
1756 Записывает в bShowComplexCollision значение !bShowComplexCollision
1757 Вызывает UpdateComplexCollisionDisplay()
1759 Если (FEngineAnalytics::IsAvailable())
1761   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bShowCollision"), (bShowSimpleCollision || bShowComplexCollision) ? TEXT("True") : TEXT("False"))
```

<a id="sym-1104545"></a>

## FStaticMeshEditorViewportClient::IsShowComplexCollisionChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1765 · function

```
bool FStaticMeshEditorViewportClient::IsShowComplexCollisionChecked() const
```

AST · строки 1765–1768

```
1767 Возвращает bShowComplexCollision
```

<a id="sym-1104546"></a>

## FStaticMeshEditorViewportClient::ToggleShowSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1770 · function

```
void FStaticMeshEditorViewportClient::ToggleShowSockets()
```

AST · строки 1770–1778

```
1772 Записывает в bShowSockets значение !bShowSockets
1773 Если (FEngineAnalytics::IsAvailable())
1775   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bShowSockets"), bShowSockets ? TEXT("True") : TEXT("False"))
1777 Вызывает Invalidate()
```

<a id="sym-1104547"></a>

## FStaticMeshEditorViewportClient::IsShowSocketsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1779 · function

```
bool FStaticMeshEditorViewportClient::IsShowSocketsChecked() const
```

AST · строки 1779–1782

```
1781 Возвращает bShowSockets
```

<a id="sym-1104548"></a>

## FStaticMeshEditorViewportClient::ToggleShowPivot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1784 · function

```
void FStaticMeshEditorViewportClient::ToggleShowPivot()
```

AST · строки 1784–1792

```
1786 Записывает в bShowPivot значение !bShowPivot
1787 Если (FEngineAnalytics::IsAvailable())
1789   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bShowPivot"), bShowPivot ? TEXT("True") : TEXT("False"))
1791 Вызывает Invalidate()
```

<a id="sym-1104549"></a>

## FStaticMeshEditorViewportClient::IsShowPivotChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1794 · function

```
bool FStaticMeshEditorViewportClient::IsShowPivotChecked() const
```

AST · строки 1794–1797

```
1796 Возвращает bShowPivot
```

<a id="sym-1104550"></a>

## FStaticMeshEditorViewportClient::ToggleDrawAdditionalData

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1799 · function

```
void FStaticMeshEditorViewportClient::ToggleDrawAdditionalData()
```

AST · строки 1799–1807

```
1801 Записывает в bDrawAdditionalData значение !bDrawAdditionalData
1802 Если (FEngineAnalytics::IsAvailable())
1804   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawAdditionalData"), bDrawAdditionalData ? TEXT("True") : TEXT("False"))
1806 Вызывает Invalidate()
```

<a id="sym-1104551"></a>

## FStaticMeshEditorViewportClient::IsDrawAdditionalDataChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1809 · function

```
bool FStaticMeshEditorViewportClient::IsDrawAdditionalDataChecked() const
```

AST · строки 1809–1812

```
1811 Возвращает bDrawAdditionalData
```

<a id="sym-1104552"></a>

## FStaticMeshEditorViewportClient::GetSelectedEdges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1814 · function

```
TSet<int32> & FStaticMeshEditorViewportClient::GetSelectedEdges()
```

Границы Ctags · строки 1814–1817

```
1816 Возвращает SelectedEdgeIndices
```

<a id="sym-1104553"></a>

## FStaticMeshEditorViewportClient::OnMeshChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1819 · function

```
void FStaticMeshEditorViewportClient::OnMeshChanged()
```

Передаёт управление UpdateComplexCollisionDisplay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1819–1822

```
1821 Вызывает UpdateComplexCollisionDisplay()
```

<a id="sym-1104554"></a>

## FStaticMeshEditorViewportClient::OnSocketSelectionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1824 · function

```
void FStaticMeshEditorViewportClient::OnSocketSelectionChanged(UStaticMeshSocket * SelectedSocket)
```

AST · строки 1824–1837

```
1826 Если (SelectedSocket)
1828   Вызывает SelectedEdgeIndices.Empty()
1830   Если (WidgetMode == UE::Widget::WM_None || WidgetMode == UE::Widget::WM_Scale)
1832     Записывает в WidgetMode значение UE::Widget::WM_Translate
1836 Вызывает Invalidate()
```

<a id="sym-1104555"></a>

## FStaticMeshEditorViewportClient::IsCustomModeUsingWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.cpp, строка 1839 · function

```
bool FStaticMeshEditorViewportClient::IsCustomModeUsingWidget() const
```

AST · строки 1839–1845

```
1841 Объявляет — const UE::Widget::EWidgetMode ToolsWidgetMode = ModeTools->GetWidgetMode();
1842 Объявляет — const bool bDisplayToolWidget = ModeTools->GetShowWidget();
1844 Возвращает bDisplayToolWidget && ToolsWidgetMode != UE::Widget::EWidgetMode::WM_None
```

<a id="sym-1104556"></a>

## FStaticMeshEditorViewportClient::FStaticMeshEditorViewportClient

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 24 · prototype

```
FStaticMeshEditorViewportClient::FStaticMeshEditorViewportClient(TWeakPtr<IStaticMeshEditor> InStaticMeshEditor,const TSharedRef<SStaticMeshEditorViewport> & InStaticMeshEditorViewport,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene,UStaticMesh * InPreviewStaticMesh,UStaticMeshComponent * InPreviewStaticMeshComponent)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104479)

<a id="sym-1104557"></a>

## FStaticMeshEditorViewportClient::~FStaticMeshEditorViewportClient

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 25 · prototype

```
FStaticMeshEditorViewportClient::~FStaticMeshEditorViewportClient()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104480)

<a id="sym-1104558"></a>

## FStaticMeshEditorViewportClient::MouseMove

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 28 · prototype

```
void FStaticMeshEditorViewportClient::MouseMove(FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104512)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-1104559"></a>

## FStaticMeshEditorViewportClient::InputKey

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 29 · prototype

```
bool FStaticMeshEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104513)

<a id="sym-1104560"></a>

## FStaticMeshEditorViewportClient::InputAxis

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 30 · prototype

```
bool FStaticMeshEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104514)

<a id="sym-1104561"></a>

## FStaticMeshEditorViewportClient::ProcessClick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 31 · prototype

```
void FStaticMeshEditorViewportClient::ProcessClick(class FSceneView & View,class HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104515)

<a id="sym-1104562"></a>

## FStaticMeshEditorViewportClient::Tick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 32 · prototype

```
void FStaticMeshEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104481)

<a id="sym-1104563"></a>

## FStaticMeshEditorViewportClient::Draw

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 33 · prototype

```
void FStaticMeshEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104507)

<a id="sym-1104564"></a>

## FStaticMeshEditorViewportClient::DrawCanvas

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 34 · prototype

```
void FStaticMeshEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104509)

<a id="sym-1104565"></a>

## FStaticMeshEditorViewportClient::InputWidgetDelta

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 35 · prototype

```
bool FStaticMeshEditorViewportClient::InputWidgetDelta(FViewport * Viewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104492)

<a id="sym-1104566"></a>

## FStaticMeshEditorViewportClient::TrackingStarted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 36 · prototype

```
void FStaticMeshEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104493)

<a id="sym-1104567"></a>

## FStaticMeshEditorViewportClient::TrackingStopped

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 37 · prototype

```
void FStaticMeshEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104498)

<a id="sym-1104568"></a>

## FStaticMeshEditorViewportClient::GetWidgetMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 38 · prototype

```
UE::Widget::EWidgetMode FStaticMeshEditorViewportClient::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104494)

<a id="sym-1104569"></a>

## FStaticMeshEditorViewportClient::SetWidgetMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 39 · prototype

```
void FStaticMeshEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104495)

<a id="sym-1104570"></a>

## FStaticMeshEditorViewportClient::CanSetWidgetMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 40 · prototype

```
bool FStaticMeshEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104496)

<a id="sym-1104571"></a>

## FStaticMeshEditorViewportClient::CanCycleWidgetMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 41 · prototype

```
bool FStaticMeshEditorViewportClient::CanCycleWidgetMode() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104497)

<a id="sym-1104572"></a>

## FStaticMeshEditorViewportClient::GetWidgetLocation

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 42 · prototype

```
FVector FStaticMeshEditorViewportClient::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104502)

<a id="sym-1104573"></a>

## FStaticMeshEditorViewportClient::GetWidgetCoordSystem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 43 · prototype

```
FMatrix FStaticMeshEditorViewportClient::GetWidgetCoordSystem() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104503)

<a id="sym-1104574"></a>

## FStaticMeshEditorViewportClient::GetWidgetCoordSystemSpace

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 44 · prototype

```
ECoordSystem FStaticMeshEditorViewportClient::GetWidgetCoordSystemSpace() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104504)

<a id="sym-1104575"></a>

## FStaticMeshEditorViewportClient::ShouldOrbitCamera

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 45 · prototype

```
bool FStaticMeshEditorViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104505)

<a id="sym-1104576"></a>

## FStaticMeshEditorViewportClient::BeginTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 47 · prototype

```
bool FStaticMeshEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104499)

<a id="sym-1104577"></a>

## FStaticMeshEditorViewportClient::EndTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 48 · prototype

```
bool FStaticMeshEditorViewportClient::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104501)

<a id="sym-1104578"></a>

## FStaticMeshEditorViewportClient::SetPreviewMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 56 · prototype

```
void FStaticMeshEditorViewportClient::SetPreviewMesh(UStaticMesh * InStaticMesh,UStaticMeshComponent * InPreviewStaticMeshComponent,bool bResetCamera=true)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104520)

Комментарий исходника

```
Updates the static mesh and static mesh component being used in the Static Mesh Editor.

@param	InStaticMesh				The static mesh handled by the editor.
@param	InStaticMeshComponent		The static mesh component component from the viewport's scene.
```

<a id="sym-1104579"></a>

## FStaticMeshEditorViewportClient::GetSelectedEdges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 59 · prototype

```
TSet<int32> & FStaticMeshEditorViewportClient::GetSelectedEdges()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104552)

Комментарий исходника

```
Retrieves the selected edge set.
```

<a id="sym-1104580"></a>

## FStaticMeshEditorViewportClient::OnMeshChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 62 · prototype

```
void FStaticMeshEditorViewportClient::OnMeshChanged()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104553)

Комментарий исходника

```
Called when the mesh changes *
```

<a id="sym-1104581"></a>

## FStaticMeshEditorViewportClient::OnSocketSelectionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 69 · prototype

```
void FStaticMeshEditorViewportClient::OnSocketSelectionChanged(UStaticMeshSocket * SelectedSocket)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104554)

Комментарий исходника

```
Called when the selected socket changes

@param SelectedSocket	The newly selected socket or NULL if no socket is selected
```

<a id="sym-1104582"></a>

## FStaticMeshEditorViewportClient::DrawUVsForMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 78 · prototype

```
void FStaticMeshEditorViewportClient::DrawUVsForMesh(FViewport * InViewport,FCanvas * InCanvas,int32 InTextYPos)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104511)

Комментарий исходника

```
Draws the UV overlay for the current LOD.

@param	InViewport					The viewport to draw to
@param	InCanvas					The canvas to draw to
@param	InTextYPos					The Y-position to begin drawing the UV-Overlay at (due to text displayed above it).
```

<a id="sym-1104583"></a>

## FStaticMeshEditorViewportClient::ToggleDrawUVOverlay

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 81 · prototype

```
void FStaticMeshEditorViewportClient::ToggleDrawUVOverlay()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104532)

Комментарий исходника

```
Callback for toggling the UV overlay show flag.
```

<a id="sym-1104584"></a>

## FStaticMeshEditorViewportClient::SetDrawUVOverlay

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 83 · prototype

```
void FStaticMeshEditorViewportClient::SetDrawUVOverlay(bool bShouldDraw)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104533)

<a id="sym-1104585"></a>

## FStaticMeshEditorViewportClient::IsDrawUVOverlayChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 86 · prototype

```
bool FStaticMeshEditorViewportClient::IsDrawUVOverlayChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104534)

Комментарий исходника

```
Callback for checking the UV overlay show flag.
```

<a id="sym-1104586"></a>

## FStaticMeshEditorViewportClient::SetShowNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 90 · prototype

```
void FStaticMeshEditorViewportClient::SetShowNormals(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104522)

Комментарий исходника

```
Set the normals show flag.
```

<a id="sym-1104587"></a>

## FStaticMeshEditorViewportClient::SetShowTangents

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 93 · prototype

```
void FStaticMeshEditorViewportClient::SetShowTangents(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104523)

Комментарий исходника

```
Set the tangents show flag.
```

<a id="sym-1104588"></a>

## FStaticMeshEditorViewportClient::SetShowBinormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 96 · prototype

```
void FStaticMeshEditorViewportClient::SetShowBinormals(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104524)

Комментарий исходника

```
Set the binormals show flag.
```

<a id="sym-1104589"></a>

## FStaticMeshEditorViewportClient::SetShowSimpleCollisions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 99 · prototype

```
void FStaticMeshEditorViewportClient::SetShowSimpleCollisions(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104525)

Комментарий исходника

```
Set the simple collisions show flag.
```

<a id="sym-1104590"></a>

## FStaticMeshEditorViewportClient::SetShowComplexCollisions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 102 · prototype

```
void FStaticMeshEditorViewportClient::SetShowComplexCollisions(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104526)

Комментарий исходника

```
Set the complex collisions show flag.
```

<a id="sym-1104591"></a>

## FStaticMeshEditorViewportClient::SetShowPivots

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 105 · prototype

```
void FStaticMeshEditorViewportClient::SetShowPivots(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104527)

Комментарий исходника

```
Set the pivots show flag.
```

<a id="sym-1104592"></a>

## FStaticMeshEditorViewportClient::SetShowGrids

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 108 · prototype

```
void FStaticMeshEditorViewportClient::SetShowGrids(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104528)

Комментарий исходника

```
Set the grids show flag.
```

<a id="sym-1104593"></a>

## FStaticMeshEditorViewportClient::SetShowVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 111 · prototype

```
void FStaticMeshEditorViewportClient::SetShowVertices(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104529)

Комментарий исходника

```
Set the vertices show flag.
```

<a id="sym-1104594"></a>

## FStaticMeshEditorViewportClient::SetShowWireframes

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 114 · prototype

```
void FStaticMeshEditorViewportClient::SetShowWireframes(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104530)

Комментарий исходника

```
Set the wireframes show flag.
```

<a id="sym-1104595"></a>

## FStaticMeshEditorViewportClient::SetShowVertexColors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 117 · prototype

```
void FStaticMeshEditorViewportClient::SetShowVertexColors(bool bShowOn)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104531)

Комментарий исходника

```
Set the vertex colors show flag.
```

<a id="sym-1104596"></a>

## FStaticMeshEditorViewportClient::ToggleShowNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 120 · prototype

```
void FStaticMeshEditorViewportClient::ToggleShowNormals()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104521)

Комментарий исходника

```
Callback for toggling the normals show flag.
```

<a id="sym-1104597"></a>

## FStaticMeshEditorViewportClient::IsShowNormalsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 123 · prototype

```
bool FStaticMeshEditorViewportClient::IsShowNormalsChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104535)

Комментарий исходника

```
Callback for checking the normals show flag.
```

<a id="sym-1104598"></a>

## FStaticMeshEditorViewportClient::ToggleShowTangents

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 126 · prototype

```
void FStaticMeshEditorViewportClient::ToggleShowTangents()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104536)

Комментарий исходника

```
Callback for toggling the tangents show flag.
```

<a id="sym-1104599"></a>

## FStaticMeshEditorViewportClient::IsShowTangentsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 129 · prototype

```
bool FStaticMeshEditorViewportClient::IsShowTangentsChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104537)

Комментарий исходника

```
Callback for checking the tangents show flag.
```

<a id="sym-1104600"></a>

## FStaticMeshEditorViewportClient::ToggleShowBinormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 132 · prototype

```
void FStaticMeshEditorViewportClient::ToggleShowBinormals()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104538)

Комментарий исходника

```
Callback for toggling the binormals show flag.
```

<a id="sym-1104601"></a>

## FStaticMeshEditorViewportClient::IsShowBinormalsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 135 · prototype

```
bool FStaticMeshEditorViewportClient::IsShowBinormalsChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104539)

Комментарий исходника

```
Callback for checking the binormals show flag.
```

<a id="sym-1104602"></a>

## FStaticMeshEditorViewportClient::ToggleShowSimpleCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 138 · prototype

```
void FStaticMeshEditorViewportClient::ToggleShowSimpleCollision()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104542)

Комментарий исходника

```
Callback for toggling simple collision drawing.
```

<a id="sym-1104603"></a>

## FStaticMeshEditorViewportClient::IsShowSimpleCollisionChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 141 · prototype

```
bool FStaticMeshEditorViewportClient::IsShowSimpleCollisionChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104543)

Комментарий исходника

```
Callback for checking simple collision drawing.
```

<a id="sym-1104604"></a>

## FStaticMeshEditorViewportClient::ToggleShowComplexCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 144 · prototype

```
void FStaticMeshEditorViewportClient::ToggleShowComplexCollision()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104544)

Комментарий исходника

```
Callback for toggling complex collision drawing.
```

<a id="sym-1104605"></a>

## FStaticMeshEditorViewportClient::IsShowComplexCollisionChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 147 · prototype

```
bool FStaticMeshEditorViewportClient::IsShowComplexCollisionChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104545)

Комментарий исходника

```
Callback for checking complex collision drawing.
```

<a id="sym-1104606"></a>

## FStaticMeshEditorViewportClient::ToggleShowSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 150 · prototype

```
void FStaticMeshEditorViewportClient::ToggleShowSockets()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104546)

Комментарий исходника

```
Callback for toggling the socket show flag.
```

<a id="sym-1104607"></a>

## FStaticMeshEditorViewportClient::IsShowSocketsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 153 · prototype

```
bool FStaticMeshEditorViewportClient::IsShowSocketsChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104547)

Комментарий исходника

```
Callback for checking the socket show flag.
```

<a id="sym-1104608"></a>

## FStaticMeshEditorViewportClient::ToggleShowPivot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 156 · prototype

```
void FStaticMeshEditorViewportClient::ToggleShowPivot()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104548)

Комментарий исходника

```
Callback for toggling the pivot show flag.
```

<a id="sym-1104609"></a>

## FStaticMeshEditorViewportClient::IsShowPivotChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 159 · prototype

```
bool FStaticMeshEditorViewportClient::IsShowPivotChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104549)

Комментарий исходника

```
Callback for checking the pivot show flag.
```

<a id="sym-1104610"></a>

## FStaticMeshEditorViewportClient::ToggleDrawAdditionalData

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 162 · prototype

```
void FStaticMeshEditorViewportClient::ToggleDrawAdditionalData()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104550)

Комментарий исходника

```
Callback for toggling the additional data drawing flag.
```

<a id="sym-1104611"></a>

## FStaticMeshEditorViewportClient::IsDrawAdditionalDataChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 165 · prototype

```
bool FStaticMeshEditorViewportClient::IsDrawAdditionalDataChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104551)

Комментарий исходника

```
Callback for checking the additional data drawing flag.
```

<a id="sym-1104612"></a>

## FStaticMeshEditorViewportClient::ToggleDrawVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 168 · prototype

```
void FStaticMeshEditorViewportClient::ToggleDrawVertices()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104540)

Комментарий исходника

```
Callback for toggling the vertices drawing flag.
```

<a id="sym-1104613"></a>

## FStaticMeshEditorViewportClient::IsDrawVerticesChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 171 · prototype

```
bool FStaticMeshEditorViewportClient::IsDrawVerticesChecked() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104541)

Комментарий исходника

```
Callback for checking the vertices drawing flag.
```

<a id="sym-1104614"></a>

## FStaticMeshEditorViewportClient::SetFloorAndEnvironmentVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 174 · prototype

```
void FStaticMeshEditorViewportClient::SetFloorAndEnvironmentVisibility(const bool bVisible)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104519)

Комментарий исходника

```
Used to toggle the floor when vertex colours should be shown
```

<a id="sym-1104615"></a>

## FStaticMeshEditorViewportClient::PerspectiveCameraMoved

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 177 · prototype

```
void FStaticMeshEditorViewportClient::PerspectiveCameraMoved()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104516)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-1104616"></a>

## FStaticMeshEditorViewportClient::UpdateSimpleCollisionDisplay

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 180 · prototype

```
void FStaticMeshEditorViewportClient::UpdateSimpleCollisionDisplay()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104517)

Комментарий исходника

```
Used to update the display of simple collision *
```

<a id="sym-1104617"></a>

## FStaticMeshEditorViewportClient::UpdateComplexCollisionDisplay

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 182 · prototype

```
void FStaticMeshEditorViewportClient::UpdateComplexCollisionDisplay()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104518)

Комментарий исходника

```
Used to update the display of complex collision *
```

<a id="sym-1104618"></a>

## FStaticMeshEditorViewportClient::IsCustomModeUsingWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 184 · prototype

```
bool FStaticMeshEditorViewportClient::IsCustomModeUsingWidget() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104555)

<a id="sym-1104619"></a>

## FStaticMeshEditorViewportClient::BeginManipulation

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportClient.h, строка 186 · prototype

```
void FStaticMeshEditorViewportClient::BeginManipulation(bool bDuplicate)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104500)

<a id="sym-1104620"></a>

## UE::StaticMeshEditor::GetLODMenuLabel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 17 · function

```
FText UE::StaticMeshEditor::GetLODMenuLabel(const TSharedPtr<SStaticMeshEditorViewport> & InStaticMeshEditorViewport)
```

Границы Ctags · строки 17–33

```
19 Объявляет — FText Label = LOCTEXT("LODMenu_AutoLabel", "LOD Auto");
21 Если (InStaticMeshEditorViewport)
23   Объявляет — const int32 LODSelectionType = InStaticMeshEditorViewport->GetCurrentLOD();
25   Если (LODSelectionType >= 0)
27     Объявляет — FString TitleLabel = FString::Printf(TEXT("LOD %d"), LODSelectionType);
28     Записывает в Label значение FText::FromString(TitleLabel)
32 Возвращает Label
```

<a id="sym-1104621"></a>

## UE::StaticMeshEditor::CreateLODSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 35 · function

```
FToolMenuEntry UE::StaticMeshEditor::CreateLODSubmenu()
```

Границы Ctags · строки 35–52

```
37 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitDynamicEntry( "DynamicLODOptions", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { if (UUnrealEdViewportToolbarContext* const EditorViewportContext = InDynamicSection.FindContext<UUnrealEdViewportToolbarContext>()) { TWeakPtr<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastWeakPtr<SStaticMeshEditorViewport>(EditorViewportContext->Viewport); FToolMenuEntry& Entry = InDynamicSection.AddEntry(UE::UnrealEd::CreatePreviewLODSelectionSubmenu(StaticMeshEditorViewport)); Entry.ToolBarData.ResizeParams.ClippingPriority = 800; } } ) );
51 Возвращает Entry
```

<a id="sym-1104622"></a>

## UE::StaticMeshEditor::CreateLODSubmenu::__anon495489180102

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 41 · function

```
void UE::StaticMeshEditor::CreateLODSubmenu::__anon495489180102(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 41–48

```
40 Захват лямбды — []
42 Если (UUnrealEdViewportToolbarContext* const EditorViewportContext = InDynamicSection.FindContext<UUnrealEdViewportToolbarContext>())
44   Объявляет — TWeakPtr<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastWeakPtr<SStaticMeshEditorViewport>(EditorViewportContext->Viewport);
45   Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddEntry(UE::UnrealEd::CreatePreviewLODSelectionSubmenu(StaticMeshEditorViewport));
46   Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
```

<a id="sym-1104623"></a>

## UE::StaticMeshEditor::CreateShowSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 54 · function

```
FToolMenuEntry UE::StaticMeshEditor::CreateShowSubmenu()
```

Границы Ctags · строки 54–57

```
56 Возвращает UE::UnrealEd::CreateShowSubmenu(FNewToolMenuDelegate::CreateLambda(&FillShowSubmenu))
```

<a id="sym-1104624"></a>

## UE::StaticMeshEditor::CreateAspectRatioSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 59 · function

```
FToolMenuEntry UE::StaticMeshEditor::CreateAspectRatioSubmenu()
```

Границы Ctags · строки 59–75

```
61 Объявляет — const FNewToolMenuChoice InSubmenuChoice = FNewToolMenuDelegate::CreateLambda(&FillAspectRatioSubmenu);
63 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Aspect Ratio", LOCTEXT("AspectSubmenuLabel", "Aspect Ratio"), LOCTEXT("AspectSubmenuTooltip", "Control the aspect ratio of the current viewport"), InSubmenuChoice );
70 Записывает в Entry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelViewport.ToggleAllowConstrainedAspectRatioInPreview")
71 Записывает в Entry.ToolBarData.LabelOverride значение FText()
72 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
74 Возвращает Entry
```

<a id="sym-1104625"></a>

## UE::StaticMeshEditor::GenerateLODMenuWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 78 · function

```
TSharedRef<SWidget> UE::StaticMeshEditor::GenerateLODMenuWidget(const TSharedPtr<SStaticMeshEditorViewport> & InStaticMeshEditorViewport)
```

Границы Ctags · строки 78–122

```
81 Если (!InStaticMeshEditorViewport)
83   Возвращает SNullWidget::NullWidget
87 Объявляет — FName OldShowMenuName = "StaticMeshEditor.OldViewportToolbar.LODMenu";
89 Если (!UToolMenus::Get()->IsMenuRegistered(OldShowMenuName))
91   Если (UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(OldShowMenuName, NAME_None, EMultiBoxType::Menu, false))
93     Вызывает Menu->AddDynamicSection( "BaseSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { if (UUnrealEdViewportToolbarContext* const EditorViewportContext = InMenu->FindContext<UUnrealEdViewportToolbarContext>()) { UE::UnrealEd::FillPreviewLODSelectionSubmenu(InMenu, StaticCastWeakPtr<SStaticMeshEditorViewport>(EditorViewportContext->Viewport)); } } ) )
108 Объявляет — FToolMenuContext MenuContext;
110 Вызывает MenuContext.AppendCommandList(InStaticMeshEditorViewport->GetCommandList())
114 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(InStaticMeshEditorViewport);
117 Вызывает MenuContext.AddObject(ContextObject)
121 Возвращает UToolMenus::Get()->GenerateWidget(OldShowMenuName, MenuContext)
```

<a id="sym-1104626"></a>

## UE::StaticMeshEditor::GenerateLODMenuWidget::__anon495489180202

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 97 · function

```
UE::StaticMeshEditor::GenerateLODMenuWidget::__anon495489180202(UToolMenu* InMenu)
```

Лямбда AST · строки 97–102

```
96 Захват лямбды — []
98 Если (UUnrealEdViewportToolbarContext* const EditorViewportContext = InMenu->FindContext<UUnrealEdViewportToolbarContext>())
100   Вызывает UE::UnrealEd::FillPreviewLODSelectionSubmenu(InMenu, StaticCastWeakPtr<SStaticMeshEditorViewport>(EditorViewportContext->Viewport))
```

<a id="sym-1104627"></a>

## UE::StaticMeshEditor::GenerateShowMenuWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 124 · function

```
TSharedRef<SWidget> UE::StaticMeshEditor::GenerateShowMenuWidget(const TSharedPtr<SStaticMeshEditorViewport> & InStaticMeshEditorViewport)
```

Границы Ctags · строки 124–166

```
127 Если (!InStaticMeshEditorViewport)
129   Возвращает SNullWidget::NullWidget
132 Вызывает InStaticMeshEditorViewport->OnFloatingButtonClicked()
135 Объявляет — FName OldShowMenuName = "StaticMesh.OldViewportToolbar.Show";
137 Если (!UToolMenus::Get()->IsMenuRegistered(OldShowMenuName))
139   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(OldShowMenuName, NAME_None, EMultiBoxType::Menu, false);
140   Вызывает Menu->AddDynamicSection( "BaseSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { constexpr bool bShowGridToggle = true; FillShowSubmenu(InMenu); } ) )
152 Объявляет — FToolMenuContext MenuContext;
154 Вызывает MenuContext.AppendCommandList(InStaticMeshEditorViewport->GetCommandList())
158 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(InStaticMeshEditorViewport);
161 Вызывает MenuContext.AddObject(ContextObject)
165 Возвращает UToolMenus::Get()->GenerateWidget(OldShowMenuName, MenuContext)
```

<a id="sym-1104628"></a>

## UE::StaticMeshEditor::GenerateShowMenuWidget::__anon495489180302

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 144 · function

```
UE::StaticMeshEditor::GenerateShowMenuWidget::__anon495489180302(UToolMenu* InMenu)
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — []
145 Объявляет — constexpr bool bShowGridToggle = true;
146 Вызывает FillShowSubmenu(InMenu)
```

<a id="sym-1104629"></a>

## UE::StaticMeshEditor::FillShowSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 168 · function

```
void UE::StaticMeshEditor::FillShowSubmenu(UToolMenu * InMenu)
```

Границы Ctags · строки 168–204

```
170 Если (UUnrealEdViewportToolbarContext* const EditorViewportContext = InMenu->FindContext<UUnrealEdViewportToolbarContext>())
173   Если (TSharedPtr<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedPtr<SStaticMeshEditorViewport>(EditorViewportContext->Viewport.Pin()))
176     Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
177     Объявляет — const FStaticMeshEditorCommands& Commands = FStaticMeshEditorCommands::Get();
179     Вызывает UnnamedSection.AddMenuEntry(Commands.SetShowNaniteFallback)
180     Вызывает UnnamedSection.AddMenuEntry(Commands.SetShowDistanceField)
181     Вызывает UnnamedSection.AddMenuEntry(Commands.SetShowRayTracingFallback)
183     Объявляет — FToolMenuSection& MeshComponentsSection = InMenu->FindOrAddSection("MeshComponents", LOCTEXT("MeshComponments", "Mesh Components"));
186     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowSockets)
187     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowVertices)
188     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowVertexColor)
189     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowNormals)
190     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowTangents)
191     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowBinormals)
193     Вызывает MeshComponentsSection.AddSeparator(NAME_None)
195     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowPivot)
196     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowGrid)
198     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowBounds)
199     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowSimpleCollision)
200     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowComplexCollision)
201     Вызывает MeshComponentsSection.AddMenuEntry(Commands.SetShowPhysicalMaterialMasks)
```

<a id="sym-1104630"></a>

## UE::StaticMeshEditor::FillAspectRatioSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 206 · function

```
void UE::StaticMeshEditor::FillAspectRatioSubmenu(UToolMenu * InMenu)
```

Границы Ctags · строки 206–235

```
208 Если (UUnrealEdViewportToolbarContext* const EditorViewportContext = InMenu->FindContext<UUnrealEdViewportToolbarContext>())
211   Если (TSharedPtr<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedPtr<SStaticMeshEditorViewport>(EditorViewportContext->Viewport.Pin()))
214     Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
215     Объявляет — const FStaticMeshEditorCommands& Commands = FStaticMeshEditorCommands::Get();
217     Вызывает UnnamedSection.AddMenuEntry(Commands.SetAspectRatio_Free)
218     Вызывает UnnamedSection.AddMenuEntry(Commands.SetAspectRatio_Platform)
220     Объявляет — FToolMenuSection& MobileAspectRatiosSection = InMenu->FindOrAddSection("MobileAspectRatios", LOCTEXT("MobileAspectRatios", "Mobile Aspect Ratios"));
223     Вызывает MobileAspectRatiosSection.AddMenuEntry(Commands.SetAspectRatio_6_13)
224     Вызывает MobileAspectRatiosSection.AddMenuEntry(Commands.SetAspectRatio_13_6)
226     Объявляет — FToolMenuSection& DesktopAspectRatiosSection = InMenu->FindOrAddSection("DesktopAspectRatios", LOCTEXT("DesktopAspectRatios", "Desktop Aspect Ratios"));
229     Вызывает DesktopAspectRatiosSection.AddMenuEntry(Commands.SetAspectRatio_1_1)
230     Вызывает DesktopAspectRatiosSection.AddMenuEntry(Commands.SetAspectRatio_4_3)
231     Вызывает DesktopAspectRatiosSection.AddMenuEntry(Commands.SetAspectRatio_16_10)
232     Вызывает DesktopAspectRatiosSection.AddMenuEntry(Commands.SetAspectRatio_16_9)
```

<a id="sym-1104631"></a>

## UE::StaticMeshEditor::ExtendViewModesSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 237 · function

```
void UE::StaticMeshEditor::ExtendViewModesSubmenu(FName InViewModesSubmenuName)
```

Границы Ctags · строки 237–280

```
239 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InViewModesSubmenuName);
241 Вызывает Submenu->AddDynamicSection( "LevelEditorViewModesExtensionDynamicSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InDynamicMenu) { if (UUnrealEdViewportToolbarContext* const EditorViewportContext = InDynamicMenu->FindContext<UUnrealEdViewportToolbarContext>()) { if (TSharedPtr<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedPtr<SStaticMeshEditorViewport>(EditorViewportContext->Viewport.Pin())) { FToolMenuSection& Section = InDynamicMenu->FindOrAddSection("ViewMode"); Section.AddSubMenu( "RayTracingDebugSubMenu", LOCTEXT("RayTracingDebugSubMenu", "Ray Tracing Debug"), LOCTEXT("RayTracing_ToolTip", "Select ray tracing buffer visualization view modes"), FNewToolMenuDelegate::CreateStatic(&FRayTracingDebugVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = StaticMeshEditorViewport.ToWeakPtr()]() { const TSharedPtr<SStaticMeshEditorViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FEditorViewportClient& ViewportClient = Viewport->GetViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_RayTracingDebug); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.RayTracingDebugMode") ); } } } ) )
```

<a id="sym-1104632"></a>

## UE::StaticMeshEditor::ExtendViewModesSubmenu::__anon495489180402

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 245 · function

```
UE::StaticMeshEditor::ExtendViewModesSubmenu::__anon495489180402(UToolMenu* InDynamicMenu)
```

Лямбда AST · строки 245–277

```
244 Захват лямбды — []
246 Если (UUnrealEdViewportToolbarContext* const EditorViewportContext = InDynamicMenu->FindContext<UUnrealEdViewportToolbarContext>())
249   Если (TSharedPtr<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedPtr<SStaticMeshEditorViewport>(EditorViewportContext->Viewport.Pin()))
252     Объявляет — FToolMenuSection& Section = InDynamicMenu->FindOrAddSection("ViewMode");
253     Вызывает Section.AddSubMenu( "RayTracingDebugSubMenu", LOCTEXT("RayTracingDebugSubMenu", "Ray Tracing Debug"), LOCTEXT("RayTracing_ToolTip", "Select ray tracing buffer visualization view modes"), FNewToolMenuDelegate::CreateStatic(&FRayTracingDebugVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = StaticMeshEditorViewport.ToWeakPtr()]() { const TSharedPtr<SStaticMeshEditorViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FEditorViewportClient& ViewportClient = Viewport->GetViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_RayTracingDebug); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.RayTracingDebugMode") )
```

<a id="sym-1104633"></a>

## UE::StaticMeshEditor::ExtendViewModesSubmenu::__anon495489180402::__anon495489180502

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.cpp, строка 263 · function

```
UE::StaticMeshEditor::ExtendViewModesSubmenu::__anon495489180402::__anon495489180502()
```

Лямбда AST · строки 263–268

```
262 Захват лямбды — [WeakViewport = StaticMeshEditorViewport.ToWeakPtr()]
264 Объявляет — const TSharedPtr<SStaticMeshEditorViewport> Viewport = WeakViewport.Pin();
265 Вызывает check(Viewport.IsValid())
266 Объявляет — FEditorViewportClient& ViewportClient = Viewport->GetViewportClient();
267 Возвращает ViewportClient.IsViewModeEnabled(VMI_RayTracingDebug)
```

<a id="sym-1104634"></a>

## UE::StaticMeshEditor::CreateLODSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.h, строка 13 · prototype

```
FToolMenuEntry UE::StaticMeshEditor::CreateLODSubmenu()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104621)

<a id="sym-1104635"></a>

## UE::StaticMeshEditor::CreateShowSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.h, строка 14 · prototype

```
FToolMenuEntry UE::StaticMeshEditor::CreateShowSubmenu()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104623)

<a id="sym-1104636"></a>

## UE::StaticMeshEditor::CreateAspectRatioSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.h, строка 15 · prototype

```
FToolMenuEntry UE::StaticMeshEditor::CreateAspectRatioSubmenu()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104624)

<a id="sym-1104637"></a>

## UE::StaticMeshEditor::GenerateLODMenuWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.h, строка 17 · prototype

```
TSharedRef<SWidget> UE::StaticMeshEditor::GenerateLODMenuWidget(const TSharedPtr<SStaticMeshEditorViewport> & InStaticMeshEditorViewport)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104625)

<a id="sym-1104638"></a>

## UE::StaticMeshEditor::GenerateShowMenuWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::StaticMeshEditor::GenerateShowMenuWidget(const TSharedPtr<SStaticMeshEditorViewport> & InStaticMeshEditorViewport)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104627)

<a id="sym-1104639"></a>

## UE::StaticMeshEditor::FillShowSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.h, строка 20 · prototype

```
void UE::StaticMeshEditor::FillShowSubmenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104629)

<a id="sym-1104640"></a>

## UE::StaticMeshEditor::FillAspectRatioSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.h, строка 21 · prototype

```
void UE::StaticMeshEditor::FillAspectRatioSubmenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104630)

<a id="sym-1104641"></a>

## UE::StaticMeshEditor::GetLODMenuLabel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.h, строка 23 · prototype

```
FText UE::StaticMeshEditor::GetLODMenuLabel(const TSharedPtr<SStaticMeshEditorViewport> & InStaticMeshEditorViewport)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104620)

<a id="sym-1104642"></a>

## UE::StaticMeshEditor::ExtendViewModesSubmenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorViewportToolbarSections.h, строка 25 · prototype

```
void UE::StaticMeshEditor::ExtendViewModesSubmenu(FName InViewModesSubmenuName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104631)

<a id="sym-1104643"></a>

## FStaticMeshViewportLODCommands::RegisterCommands

Source/Editor/StaticMeshEditor/Private/StaticMeshViewportLODCommands.cpp, строка 10 · function

```
void FStaticMeshViewportLODCommands::RegisterCommands()
```

AST · строки 10–14

```
12 Вызывает UI_COMMAND( LODAuto, "LOD Auto", "Automatically select LOD", EUserInterfaceActionType::RadioButton, FInputChord() )
13 Вызывает UI_COMMAND( LOD0, "LOD 0", "Force select LOD 0", EUserInterfaceActionType::RadioButton, FInputChord() )
```

<a id="sym-1104644"></a>

## FStaticMeshViewportLODCommands::FStaticMeshViewportLODCommands

Source/Editor/StaticMeshEditor/Private/StaticMeshViewportLODCommands.h, строка 21 · function

```
FStaticMeshViewportLODCommands::FStaticMeshViewportLODCommands()
```

AST · строки 21–30

```
22 Инициализирует — : TCommands<FStaticMeshViewportLODCommands> ( TEXT("StaticMeshViewportLODCmd"), // Context name for fast lookup NSLOCTEXT("Contexts", "StaticMeshViewportLODCmd", "Static Mesh Viewport LOD Command"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
29 Пустое тело функции.
```

<a id="sym-1104645"></a>

## FStaticMeshViewportLODCommands::RegisterCommands

Source/Editor/StaticMeshEditor/Private/StaticMeshViewportLODCommands.h, строка 40 · prototype

```
void FStaticMeshViewportLODCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104643)

Комментарий исходника

```
Registers our commands with the binding system
```

<a id="sym-1104646"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnSelectedLODChangedMulticaster)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectedLODChangedMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1104647"></a>

## IStaticMeshEditor::FPrimData::FPrimData

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 34 · function

```
IStaticMeshEditor::FPrimData::FPrimData(EAggCollisionShape::Type InPrimType,int32 InPrimIndex)
```

AST · строки 34–37

```
34 Инициализирует — : PrimType(InPrimType), PrimIndex(InPrimIndex)
36 Пустое тело функции.
```

<a id="sym-1104648"></a>

## IStaticMeshEditor::FPrimData::operator ==

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 39 · function

```
bool IStaticMeshEditor::FPrimData::operator ==(const FPrimData & Other) const
```

AST · строки 39–42

```
41 Возвращает (PrimType == Other.PrimType && PrimIndex == Other.PrimIndex)
```

<a id="sym-1104649"></a>

## IStaticMeshEditor::DECLARE_MULTICAST_DELEGATE

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 46 · prototype

```
IStaticMeshEditor::DECLARE_MULTICAST_DELEGATE(FOnPostUndoMulticaster)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostUndoMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1104650"></a>

## IStaticMeshEditor::GetStaticMesh

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 52 · prototype

```
UStaticMesh * IStaticMeshEditor::GetStaticMesh()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104651"></a>

## IStaticMeshEditor::GetStaticMeshComponent

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 55 · prototype

```
UStaticMeshComponent * IStaticMeshEditor::GetStaticMeshComponent() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104652"></a>

## IStaticMeshEditor::GetSelectedSocket

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 59 · prototype

```
UStaticMeshSocket * IStaticMeshEditor::GetSelectedSocket() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104653"></a>

## IStaticMeshEditor::GetSelectedSockets

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 62 · prototype

```
TArray<UStaticMeshSocket * > IStaticMeshEditor::GetSelectedSockets() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104654"></a>

## IStaticMeshEditor::HasSelectedSockets

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 65 · prototype

```
bool IStaticMeshEditor::HasSelectedSockets() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104655"></a>

## IStaticMeshEditor::SetSelectedSocket

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 72 · prototype

```
void IStaticMeshEditor::SetSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104656"></a>

## IStaticMeshEditor::AddSelectedSocket

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 79 · prototype

```
void IStaticMeshEditor::AddSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104657"></a>

## IStaticMeshEditor::RemoveSelectedSocket

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 86 · prototype

```
void IStaticMeshEditor::RemoveSelectedSocket(const UStaticMeshSocket * InSelectedSocket)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104658"></a>

## IStaticMeshEditor::DuplicateSelectedSocket

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 90 · prototype

```
void IStaticMeshEditor::DuplicateSelectedSocket()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104659"></a>

## IStaticMeshEditor::DuplicateSelectedSockets

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 93 · prototype

```
void IStaticMeshEditor::DuplicateSelectedSockets()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104660"></a>

## IStaticMeshEditor::RequestRenameSelectedSocket

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 96 · prototype

```
void IStaticMeshEditor::RequestRenameSelectedSocket()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104661"></a>

## IStaticMeshEditor::IsPrimValid

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 103 · prototype

```
bool IStaticMeshEditor::IsPrimValid(const FPrimData & InPrimData) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104662"></a>

## IStaticMeshEditor::HasSelectedPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 106 · prototype

```
bool IStaticMeshEditor::HasSelectedPrims() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104663"></a>

## IStaticMeshEditor::GetSelectedPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 109 · prototype

```
const TArray<FPrimData> & IStaticMeshEditor::GetSelectedPrims() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104664"></a>

## IStaticMeshEditor::AddSelectedPrim

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 117 · prototype

```
void IStaticMeshEditor::AddSelectedPrim(const FPrimData & InPrimData,bool bClearSelection)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104665"></a>

## IStaticMeshEditor::RemoveSelectedPrim

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 124 · prototype

```
void IStaticMeshEditor::RemoveSelectedPrim(const FPrimData & InPrimData)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104666"></a>

## IStaticMeshEditor::RemoveInvalidPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 127 · prototype

```
void IStaticMeshEditor::RemoveInvalidPrims()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104667"></a>

## IStaticMeshEditor::IsSelectedPrim

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 135 · prototype

```
bool IStaticMeshEditor::IsSelectedPrim(const FPrimData & InPrimData) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104668"></a>

## IStaticMeshEditor::ClearSelectedPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 138 · prototype

```
void IStaticMeshEditor::ClearSelectedPrims()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104669"></a>

## IStaticMeshEditor::DuplicateSelectedPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 145 · prototype

```
void IStaticMeshEditor::DuplicateSelectedPrims(const FVector * InOffset)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104670"></a>

## IStaticMeshEditor::CopySelectedPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 150 · prototype

```
int32 IStaticMeshEditor::CopySelectedPrims() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104671"></a>

## IStaticMeshEditor::PasteCopiedPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 155 · prototype

```
int32 IStaticMeshEditor::PasteCopiedPrims()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104672"></a>

## IStaticMeshEditor::TranslateSelectedPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 162 · prototype

```
void IStaticMeshEditor::TranslateSelectedPrims(const FVector & InDrag)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104673"></a>

## IStaticMeshEditor::RotateSelectedPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 169 · prototype

```
void IStaticMeshEditor::RotateSelectedPrims(const FRotator & InRot)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104674"></a>

## IStaticMeshEditor::ScaleSelectedPrims

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 176 · prototype

```
void IStaticMeshEditor::ScaleSelectedPrims(const FVector & InScale)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104675"></a>

## IStaticMeshEditor::CalcSelectedPrimsAABB

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 184 · prototype

```
bool IStaticMeshEditor::CalcSelectedPrimsAABB(FBox & OutBox) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104676"></a>

## IStaticMeshEditor::GetLastSelectedPrimTransform

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 192 · prototype

```
bool IStaticMeshEditor::GetLastSelectedPrimTransform(FTransform & OutTransform) const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104677"></a>

## IStaticMeshEditor::GetPrimTransform

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 200 · prototype

```
FTransform IStaticMeshEditor::GetPrimTransform(const FPrimData & InPrimData) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104678"></a>

## IStaticMeshEditor::SetPrimTransform

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 208 · prototype

```
void IStaticMeshEditor::SetPrimTransform(const FPrimData & InPrimData,const FTransform & InPrimTransform) const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104679"></a>

## IStaticMeshEditor::GetNumTriangles

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 216 · prototype

```
int32 IStaticMeshEditor::GetNumTriangles(int32 LODLevel=0) const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104680"></a>

## IStaticMeshEditor::GetNumVertices

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 224 · prototype

```
int32 IStaticMeshEditor::GetNumVertices(int32 LODLevel=0) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104681"></a>

## IStaticMeshEditor::GetNumUVChannels

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 232 · prototype

```
int32 IStaticMeshEditor::GetNumUVChannels(int32 LODLevel=0) const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104682"></a>

## IStaticMeshEditor::GetCurrentUVChannel

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 235 · prototype

```
int32 IStaticMeshEditor::GetCurrentUVChannel()
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104683"></a>

## IStaticMeshEditor::GetCurrentLODLevel

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 238 · prototype

```
int32 IStaticMeshEditor::GetCurrentLODLevel()
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104684"></a>

## IStaticMeshEditor::GetCurrentLODIndex

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 241 · prototype

```
int32 IStaticMeshEditor::GetCurrentLODIndex()
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104685"></a>

## IStaticMeshEditor::GetCustomData

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 244 · function

```
int32 IStaticMeshEditor::GetCustomData(const int32 Key) const
```

AST · строки 244–244

```
244 Возвращает INDEX_NONE
```

<a id="sym-1104686"></a>

## IStaticMeshEditor::SetCustomData

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 252 · function

```
void IStaticMeshEditor::SetCustomData(const int32 Key,const int32 CustomData)
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-1104687"></a>

## IStaticMeshEditor::RefreshViewport

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 255 · prototype

```
void IStaticMeshEditor::RefreshViewport()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104688"></a>

## IStaticMeshEditor::IsShowSimpleCollisionChecked

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 258 · prototype

```
bool IStaticMeshEditor::IsShowSimpleCollisionChecked() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104689"></a>

## IStaticMeshEditor::ToggleShowSimpleCollision

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 261 · prototype

```
void IStaticMeshEditor::ToggleShowSimpleCollision()
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104690"></a>

## IStaticMeshEditor::RefreshTool

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 264 · prototype

```
void IStaticMeshEditor::RefreshTool()
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104691"></a>

## IStaticMeshEditor::DoDecomp

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 273 · prototype

```
void IStaticMeshEditor::DoDecomp(uint32 InHullCount,int32 InMaxHullVerts,uint32 InHullPrecision)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104692"></a>

## IStaticMeshEditor::GetSelectedEdges

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 277 · prototype

```
TSet<int32> & IStaticMeshEditor::GetSelectedEdges()
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104693"></a>

## IStaticMeshEditor::RegisterOnPostUndo

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 280 · prototype

```
void IStaticMeshEditor::RegisterOnPostUndo(const FOnPostUndo & Delegate)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104694"></a>

## IStaticMeshEditor::UnregisterOnPostUndo

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 283 · prototype

```
void IStaticMeshEditor::UnregisterOnPostUndo(SWidget * Widget)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104695"></a>

## IStaticMeshEditor::GetViewMode

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 286 · prototype

```
EViewModeIndex IStaticMeshEditor::GetViewMode() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104696"></a>

## IStaticMeshEditor::RegisterOnSelectedLODChanged

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 289 · prototype

```
void IStaticMeshEditor::RegisterOnSelectedLODChanged(const FOnSelectedLODChanged & Delegate,bool UnregisterOnRefresh)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104697"></a>

## IStaticMeshEditor::UnRegisterOnSelectedLODChanged

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 291 · prototype

```
void IStaticMeshEditor::UnRegisterOnSelectedLODChanged(FDelegateUserObject Thing)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104698"></a>

## IStaticMeshEditor::BroadcastOnSelectedLODChanged

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 294 · prototype

```
void IStaticMeshEditor::BroadcastOnSelectedLODChanged()
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104699"></a>

## IStaticMeshEditor::GetViewportClient

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 297 · prototype

```
class:FEditorViewportClient & IStaticMeshEditor::GetViewportClient()
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104700"></a>

## IStaticMeshEditor::SetSecondaryToolbarDisplayName

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 300 · prototype

```
void IStaticMeshEditor::SetSecondaryToolbarDisplayName(FText DisplayName)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104701"></a>

## IStaticMeshEditor::DECLARE_EVENT_OneParam

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 302 · function

```
IStaticMeshEditor::DECLARE_EVENT_OneParam(IStaticMeshEditor,FStaticMeshEditorDockingExtentionTabsEvent,const TSharedRef<FTabManager::FStack> &)
```

Границы Ctags · строки 302–303

```
303 Возвращает StaticMeshEditorDockingExtentionTabsEvent
```

<a id="sym-1104702"></a>

## IStaticMeshEditor::DECLARE_EVENT

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 305 · prototype

```
IStaticMeshEditor::DECLARE_EVENT(IStaticMeshEditor,FStaticMeshEditorClosedEvent)
```

Явное объявление · строки 305–305

```
Объявляет событие. Аргументы объявления — (IStaticMeshEditor,FStaticMeshEditorClosedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1104703"></a>

## IStaticMeshEditor::OnStaticMeshEditorClosed

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 306 · function

```
FStaticMeshEditorClosedEvent & IStaticMeshEditor::OnStaticMeshEditorClosed()
```

Границы Ctags · строки 306–306

```
306 Возвращает StaticMeshEditorClosedEvent
```

<a id="sym-1104704"></a>

## IStaticMeshEditor::DECLARE_EVENT_OneParam

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 309 · prototype

```
IStaticMeshEditor::DECLARE_EVENT_OneParam(IStaticMeshEditor,FRegisterTabSpawnersEvent,const TSharedRef<class FTabManager> &)
```

Явное объявление · строки 309–309

```
Объявляет событие. Аргументы объявления — (IStaticMeshEditor,FRegisterTabSpawnersEvent,const TSharedRef<class FTabManager> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1104705"></a>

## IStaticMeshEditor::OnRegisterTabSpawners

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 310 · function

```
FRegisterTabSpawnersEvent & IStaticMeshEditor::OnRegisterTabSpawners()
```

Границы Ctags · строки 310–310

```
310 Возвращает RegisterTabSpawnersEvent
```

<a id="sym-1104706"></a>

## IStaticMeshEditor::DECLARE_EVENT_OneParam

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 313 · prototype

```
IStaticMeshEditor::DECLARE_EVENT_OneParam(IStaticMeshEditor,FUnregisterTabSpawnersEvent,const TSharedRef<class FTabManager> &)
```

Явное объявление · строки 313–313

```
Объявляет событие. Аргументы объявления — (IStaticMeshEditor,FUnregisterTabSpawnersEvent,const TSharedRef<class FTabManager> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1104707"></a>

## IStaticMeshEditor::OnUnregisterTabSpawners

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 314 · function

```
FUnregisterTabSpawnersEvent & IStaticMeshEditor::OnUnregisterTabSpawners()
```

Границы Ctags · строки 314–314

```
314 Возвращает UnregisterTabSpawnersEvent
```

<a id="sym-1104708"></a>

## IStaticMeshEditor::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 316 · prototype

```
IStaticMeshEditor::DECLARE_DELEGATE_RetVal_OneParam(bool,FAddSaveAssetValidator,FString &)
```

Явное объявление · строки 316–316

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAddSaveAssetValidator,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1104709"></a>

## IStaticMeshEditor::AddSaveAssetValidator

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 317 · function

```
FDelegateHandle IStaticMeshEditor::AddSaveAssetValidator(const FAddSaveAssetValidator & Validator)
```

AST · строки 317–323

```
319 Вызывает check(Validator.IsBound())
320 Объявляет — const FDelegateHandle ValidatorHandle = Validator.GetHandle();
321 Вызывает SaveAssetValidators.Add(ValidatorHandle, Validator)
322 Возвращает ValidatorHandle
```

<a id="sym-1104710"></a>

## IStaticMeshEditor::RemoveSaveAssetValidator

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 324 · function

```
bool IStaticMeshEditor::RemoveSaveAssetValidator(const FDelegateHandle & ValidatorHandle)
```

AST · строки 324–327

```
326 Возвращает SaveAssetValidators.Remove(ValidatorHandle) > 0
```

<a id="sym-1104711"></a>

## IStaticMeshEditor::SaveAsset_Execute

Source/Editor/StaticMeshEditor/Public/IStaticMeshEditor.h, строка 331 · function

```
void IStaticMeshEditor::SaveAsset_Execute()
```

AST · строки 331–354

```
333 Объявляет — TArray<FDelegateHandle> ValidatorHandles;
334 Вызывает SaveAssetValidators.GetKeys(ValidatorHandles)
336 Перебор — for (const FDelegateHandle& Handle : ValidatorHandles)
338   Объявляет — const FAddSaveAssetValidator* Validator = SaveAssetValidators.Find(Handle);
339   Если (Validator && Validator->IsBound())
341     Объявляет — FString Err;
342     Если (!Validator->Execute(Err))
344       Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::FromString(Err) )
348       Завершает вызов без значения
353 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
```

<a id="sym-1104712"></a>

## FStaticMeshEditorCommands::FStaticMeshEditorCommands

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorActions.h, строка 23 · function

```
FStaticMeshEditorCommands::FStaticMeshEditorCommands()
```

AST · строки 23–31

```
23 Инициализирует — : TCommands<FStaticMeshEditorCommands> ( "StaticMeshEditor", // Context name for fast lookup NSLOCTEXT("Contexts", "StaticMeshEditor", "StaticMesh Editor"), // Localized context name for displaying "EditorViewport", // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
30 Пустое тело функции.
```

<a id="sym-1104713"></a>

## FStaticMeshEditorCommands::RegisterCommands

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorActions.h, строка 121 · prototype

```
void FStaticMeshEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103750)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1104714"></a>

## IStaticMeshEditorModule::CreateStaticMeshEditor

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorModule.h, строка 24 · prototype

```
TSharedRef<IStaticMeshEditor> IStaticMeshEditorModule::CreateStaticMeshEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UStaticMesh * StaticMesh)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104715"></a>

## IStaticMeshEditorModule::DECLARE_EVENT_OneParam

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorModule.h, строка 27 · prototype

```
IStaticMeshEditorModule::DECLARE_EVENT_OneParam(IStaticMeshEditorModule,FStaticMeshEditorOpenedEvent,TWeakPtr<IStaticMeshEditor>)
```

Явное объявление · строки 27–27

```
Объявляет событие. Аргументы объявления — (IStaticMeshEditorModule,FStaticMeshEditorOpenedEvent,TWeakPtr<IStaticMeshEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1104716"></a>

## IStaticMeshEditorModule::OnStaticMeshEditorOpened

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorModule.h, строка 28 · function

```
FStaticMeshEditorOpenedEvent & IStaticMeshEditorModule::OnStaticMeshEditorOpened()
```

Границы Ctags · строки 28–28

```
28 Возвращает StaticMeshEditorOpenedEvent
```

<a id="sym-1104717"></a>

## IStaticMeshEditorModule::GetSecondaryToolBarExtensibilityManager

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorModule.h, строка 30 · prototype

```
TSharedPtr<FExtensibilityManager> IStaticMeshEditorModule::GetSecondaryToolBarExtensibilityManager()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104718"></a>

## IStaticMeshEditorModule::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorModule.h, строка 32 · prototype

```
IStaticMeshEditorModule::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FExtender>,FStaticMeshEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<IStaticMeshEditor>)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FStaticMeshEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<IStaticMeshEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1104719"></a>

## IStaticMeshEditorModule::GetAllStaticMeshEditorToolbarExtenders

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorModule.h, строка 33 · prototype

```
TArray<FStaticMeshEditorToolbarExtender> & IStaticMeshEditorModule::GetAllStaticMeshEditorToolbarExtenders()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104720"></a>

## IStaticMeshEditorModule::DECLARE_EVENT_OneParam

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorModule.h, строка 35 · prototype

```
IStaticMeshEditorModule::DECLARE_EVENT_OneParam(IStaticMeshEditor,FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (IStaticMeshEditor,FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1104721"></a>

## IStaticMeshEditorModule::OnRegisterLayoutExtensions

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorModule.h, строка 36 · prototype

```
FOnRegisterLayoutExtensions & IStaticMeshEditorModule::OnRegisterLayoutExtensions()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1104722"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStaticMeshEditorSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1104723"></a>

## UStaticMeshEditorSubsystem::UStaticMeshEditorSubsystem

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 30 · prototype

```
UStaticMeshEditorSubsystem::UStaticMeshEditorSubsystem()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103791)

<a id="sym-1104724"></a>

## UStaticMeshEditorSubsystem::SetLodsWithNotification

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 45 · prototype

```
int32 UStaticMeshEditorSubsystem::SetLodsWithNotification(UStaticMesh * StaticMesh,const FStaticMeshReductionOptions & ReductionOptions,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103792)

Комментарий исходника

```
Remove then add LODs on a static mesh.
The static mesh must have at least LOD 0.
The LOD 0 of the static mesh is kept after removal.
The build settings of LOD 0 will be applied to all subsequent LODs.
@param	StaticMesh				Mesh to process.
@param	ReductionOptions		Options on how to generate LODs on the mesh.
@param	bApplyChanges				Indicates if change must be notified.
@return the number of LODs generated on the input mesh.
An negative value indicates that the reduction could not be performed. See log for explanation.
No action will be performed if ReductionOptions.ReductionSettings is empty
```

<a id="sym-1104725"></a>

## UStaticMeshEditorSubsystem::SetLods

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 51 · function

```
int32 UStaticMeshEditorSubsystem::SetLods(UStaticMesh * StaticMesh,const FStaticMeshReductionOptions & ReductionOptions)
```

Возвращает результат SetLodsWithNotification с аргументами StaticMesh, ReductionOptions, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает SetLodsWithNotification(StaticMesh, ReductionOptions, true)
```

<a id="sym-1104726"></a>

## UStaticMeshEditorSubsystem::GetLodReductionSettings

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 63 · prototype

```
void UStaticMeshEditorSubsystem::GetLodReductionSettings(const UStaticMesh * StaticMesh,const int32 LodIndex,FMeshReductionSettings & OutReductionOptions)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103793)

Комментарий исходника

```
Copy the reduction options with the specified LOD reduction settings.
@param StaticMesh - Mesh to process.
@param LodIndex - The LOD we get the reduction settings.
@param OutReductionOptions - The reduction settings where we copy the reduction options.
```

<a id="sym-1104727"></a>

## UStaticMeshEditorSubsystem::SetLodReductionSettings

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 72 · prototype

```
void UStaticMeshEditorSubsystem::SetLodReductionSettings(UStaticMesh * StaticMesh,const int32 LodIndex,const FMeshReductionSettings & ReductionOptions)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103794)

Комментарий исходника

```
Set the LOD reduction for the specified LOD index.
@param StaticMesh - Mesh to process.
@param LodIndex - The LOD we will apply the reduction settings.
@param ReductionOptions - The reduction settings we want to apply to the LOD.
```

<a id="sym-1104728"></a>

## UStaticMeshEditorSubsystem::GetLodBuildSettings

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 81 · prototype

```
void UStaticMeshEditorSubsystem::GetLodBuildSettings(const UStaticMesh * StaticMesh,const int32 LodIndex,FMeshBuildSettings & OutBuildOptions)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103795)

Комментарий исходника

```
Copy the build options with the specified LOD build settings.
@param StaticMesh - Mesh to process.
@param LodIndex - The LOD we get the reduction settings.
@param OutBuildOptions - The build settings where we copy the build options.
```

<a id="sym-1104729"></a>

## UStaticMeshEditorSubsystem::SetLodBuildSettings

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 90 · prototype

```
void UStaticMeshEditorSubsystem::SetLodBuildSettings(UStaticMesh * StaticMesh,const int32 LodIndex,const FMeshBuildSettings & BuildOptions)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103796)

Комментарий исходника

```
Set the LOD build options for the specified LOD index.
@param StaticMesh - Mesh to process.
@param LodIndex - The LOD we will apply the build settings.
@param BuildOptions - The build settings we want to apply to the LOD.
```

<a id="sym-1104730"></a>

## UStaticMeshEditorSubsystem::GetLODGroup

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 98 · prototype

```
FName UStaticMeshEditorSubsystem::GetLODGroup(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103797)

Комментарий исходника

```
Get the LODGroup for the specified static mesh
@param StaticMesh
@return LODGroup
```

<a id="sym-1104731"></a>

## UStaticMeshEditorSubsystem::SetLODGroup

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 108 · prototype

```
bool UStaticMeshEditorSubsystem::SetLODGroup(UStaticMesh * StaticMesh,FName LODGroup,bool bRebuildImmediately=true)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103798)

Комментарий исходника

```
Set the LODGroup for the specified static mesh
@param StaticMesh - Mesh to process.
@param LODGroup - Name of the LODGroup to apply
@param bRebuildImmediately - If true, rebuild the static mesh immediately
@return Success
```

<a id="sym-1104732"></a>

## UStaticMeshEditorSubsystem::ImportLOD

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 120 · prototype

```
int32 UStaticMeshEditorSubsystem::ImportLOD(UStaticMesh * BaseStaticMesh,const int32 LODIndex,const FString & SourceFilename)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103799)

Комментарий исходника

```
Import or re-import a LOD into the specified base mesh. If the LOD do not exist it will import it and add it to the base static mesh. If the LOD already exist it will re-import the specified LOD.

@param BaseStaticMesh: The static mesh we import or re-import a LOD.
@param LODIndex: The index of the LOD to import or re-import. Valid value should be between 0 and the base static mesh LOD number. Invalid value will return INDEX_NONE
@param SourceFilename: The fbx source filename. If we are re-importing an existing LOD, it can be empty in this case it will use the last import file. Otherwise it must be an existing fbx file.

@return the index of the LOD that was imported or re-imported. Will return INDEX_NONE if anything goes bad.
```

<a id="sym-1104733"></a>

## UStaticMeshEditorSubsystem::ReimportAllCustomLODs

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 130 · prototype

```
bool UStaticMeshEditorSubsystem::ReimportAllCustomLODs(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103800)

Комментарий исходника

```
Re-import all the custom LODs present in the specified static mesh.

@param StaticMesh: is the static mesh we import or re-import all LODs.

@return true if re-import all LODs works, false otherwise see log for explanation.
```

<a id="sym-1104734"></a>

## UStaticMeshEditorSubsystem::SetLodFromStaticMesh

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 143 · prototype

```
int32 UStaticMeshEditorSubsystem::SetLodFromStaticMesh(UStaticMesh * DestinationStaticMesh,int32 DestinationLodIndex,UStaticMesh * SourceStaticMesh,int32 SourceLodIndex,bool bReuseExistingMaterialSlots)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103801)

Комментарий исходника

```
Adds or create a LOD at DestinationLodIndex using the geometry from SourceStaticMesh SourceLodIndex
@param	DestinationStaticMesh		The static mesh to set the LOD in.
@param	DestinationLodIndex			The index of the LOD to set.
@param	SourceStaticMesh			The static mesh to get the LOD from.
@param	SourceLodIndex				The index of the LOD to get.
@param	bReuseExistingMaterialSlots	If true, sections from SourceStaticMesh will be remapped to match the material slots of DestinationStaticMesh
when they have the same material assigned. If false, all material slots of SourceStaticMesh will be appended in DestinationStaticMesh.
@return	The index of the LOD that was set. It can be different than DestinationLodIndex if it wasn't a valid index.
		A negative value indicates that the LOD was not set. See log for explanation.
```

<a id="sym-1104735"></a>

## UStaticMeshEditorSubsystem::GetLodCount

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 152 · prototype

```
int32 UStaticMeshEditorSubsystem::GetLodCount(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103803)

Комментарий исходника

```
Get number of LODs present on a static mesh.
@param	StaticMesh				Mesh to process.
@return the number of LODs present on the input mesh.
An negative value indicates that the command could not be executed. See log for explanation.
```

<a id="sym-1104736"></a>

## UStaticMeshEditorSubsystem::RemoveLods

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 160 · prototype

```
bool UStaticMeshEditorSubsystem::RemoveLods(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103804)

Комментарий исходника

```
Remove LODs on a static mesh except LOD 0.
@param	StaticMesh			Mesh to remove LOD from.
@return A boolean indicating if the removal was successful, true, or not.
```

<a id="sym-1104737"></a>

## UStaticMeshEditorSubsystem::GetLodScreenSizes

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 168 · prototype

```
TArray<float> UStaticMeshEditorSubsystem::GetLodScreenSizes(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103805)

Комментарий исходника

```
Get an array of LOD screen sizes for evaluation.
@param	StaticMesh			Mesh to process.
@return array of LOD screen sizes.
```

<a id="sym-1104738"></a>

## UStaticMeshEditorSubsystem::SetLodScreenSizes

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 177 · prototype

```
bool UStaticMeshEditorSubsystem::SetLodScreenSizes(UStaticMesh * StaticMesh,const TArray<float> & ScreenSizes)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103806)

Комментарий исходника

```
Set LOD screen sizes.
@param	StaticMesh			Mesh to process.
@param	ScreenSizes			Array of LOD screen sizes to set.
@return A boolean indicating if setting the screen sizes was successful.
```

<a id="sym-1104739"></a>

## UStaticMeshEditorSubsystem::ImportNaniteHiResMesh

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 192 · prototype

```
bool UStaticMeshEditorSubsystem::ImportNaniteHiResMesh(UStaticMesh * StaticMesh,const FString & SourceFilename,bool bShowDialogWhenFileMissing)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103807)

Комментарий исходника

```
Import or re-import the nanite hi-res mesh into the specified base mesh.

@param StaticMesh:	The static mesh we import or re-import the nanite hi-res mesh.
@param SourceFilename:	The source filename containing the hi-res mesh data. If we are re-importing an existing nanite hi-res mesh,
						it can be empty, in this case it will use the last import file. Otherwise it must be an existing file.
@param bShowDialogWhenFileMissing: If true a file picker will show in case the provided filename and the existing source filename are empty or do not exist.

@return true if the nanite hi-res mesh import/re-import is successful, false otherwise.
```

<a id="sym-1104740"></a>

## UStaticMeshEditorSubsystem::GetNaniteSourceFilename

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 200 · prototype

```
FString UStaticMeshEditorSubsystem::GetNaniteSourceFilename(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103808)

Комментарий исходника

```
Get the Nanite hi-res source filename
@param StaticMesh        Mesh to access
@return the source filename use by the static mesh nanite hi-res.
```

<a id="sym-1104741"></a>

## UStaticMeshEditorSubsystem::UpdateNaniteSourceFilename

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 209 · prototype

```
bool UStaticMeshEditorSubsystem::UpdateNaniteSourceFilename(UStaticMesh * StaticMesh,const FString & NewSourceFilename)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103809)

Комментарий исходника

```
Update the Nanite hi-res source filename.
@param StaticMesh			Mesh to update the nanite source filename
@param NewSourceFilename	The source filename we want to set. If empty, imported nanite mesh will be remove. If not empty, the file must exist otherwise nothing will be done.
@return true if the source filename was updated (cleared or replace by an existing filename), false otherwise.
```

<a id="sym-1104742"></a>

## UStaticMeshEditorSubsystem::GetNaniteSettings

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 217 · prototype

```
FMeshNaniteSettings UStaticMeshEditorSubsystem::GetNaniteSettings(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103810)

Комментарий исходника

```
Get the Nanite Settings for the mesh
@param StaticMesh        Mesh to access
@return FMeshNaniteSettings struct for the given static mesh
```

<a id="sym-1104743"></a>

## UStaticMeshEditorSubsystem::SetNaniteSettings

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 226 · prototype

```
void UStaticMeshEditorSubsystem::SetNaniteSettings(UStaticMesh * StaticMesh,FMeshNaniteSettings NaniteSettings,bool bApplyChanges=true)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103811)

Комментарий исходника

```
Get the Nanite Settings for the mesh
@param StaticMesh        Mesh to update nanite settings for
@param NaniteSettings    Settings with which to update the mesh
@param bApplyChanges     Indicates if changes must be applied or not.
```

<a id="sym-1104744"></a>

## UStaticMeshEditorSubsystem::AddSimpleCollisionsWithNotification

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 241 · prototype

```
int32 UStaticMeshEditorSubsystem::AddSimpleCollisionsWithNotification(UStaticMesh * StaticMesh,const EScriptCollisionShapeType ShapeType,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103812)

Комментарий исходника

```
Add simple collisions to a static mesh.
This method replicates what is done when invoking menu entries "Collision > Add [...] Simplified Collision" in the Mesh Editor.
@param	StaticMesh			Mesh to generate simple collision for.
@param	ShapeType			Options on which simple collision to add to the mesh.
@param	bApplyChanges		Indicates if changes must be apply or not.
@return An integer indicating the index of the collision newly created.
A negative value indicates the addition failed.
```

<a id="sym-1104745"></a>

## UStaticMeshEditorSubsystem::AddSimpleCollisions

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 247 · function

```
int32 UStaticMeshEditorSubsystem::AddSimpleCollisions(UStaticMesh * StaticMesh,const EScriptCollisionShapeType ShapeType)
```

Возвращает результат AddSimpleCollisionsWithNotification с аргументами StaticMesh, ShapeType, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает AddSimpleCollisionsWithNotification(StaticMesh, ShapeType, true)
```

<a id="sym-1104746"></a>

## UStaticMeshEditorSubsystem::GetSimpleCollisionCount

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 259 · prototype

```
int32 UStaticMeshEditorSubsystem::GetSimpleCollisionCount(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103813)

Комментарий исходника

```
Get number of simple collisions present on a static mesh.
@param	StaticMesh				Mesh to query on.
@return An integer representing the number of simple collisions on the input static mesh.
An negative value indicates that the command could not be executed. See log for explanation.
```

<a id="sym-1104747"></a>

## UStaticMeshEditorSubsystem::GetCollisionComplexity

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 267 · prototype

```
TEnumAsByte<ECollisionTraceFlag> UStaticMeshEditorSubsystem::GetCollisionComplexity(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103814)

Комментарий исходника

```
Get the Collision Trace behavior of a static mesh
@param	StaticMesh				Mesh to query on.
@return the Collision Trace behavior.
```

<a id="sym-1104748"></a>

## UStaticMeshEditorSubsystem::GetConvexCollisionCount

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 276 · prototype

```
int32 UStaticMeshEditorSubsystem::GetConvexCollisionCount(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103815)

Комментарий исходника

```
Get number of convex collisions present on a static mesh.
@param	StaticMesh				Mesh to query on.
@return An integer representing the number of convex collisions on the input static mesh.
An negative value indicates that the command could not be executed. See log for explanation.
```

<a id="sym-1104749"></a>

## UStaticMeshEditorSubsystem::SetConvexDecompositionCollisionsWithNotification

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 290 · prototype

```
bool UStaticMeshEditorSubsystem::SetConvexDecompositionCollisionsWithNotification(UStaticMesh * StaticMesh,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103822)

Комментарий исходника

```
Add a convex collision to a static mesh.
Any existing collisions will be removed from the static mesh.
This method replicates what is done when invoking menu entry "Collision > Auto Convex Collision" in the Mesh Editor.
@param	StaticMesh				Static mesh to add convex collision on.
@param	HullCount				Maximum number of convex pieces that will be created. Must be positive.
@param	MaxHullVerts			Maximum number of vertices allowed for any generated convex hull.
@param	HullPrecision			Number of voxels to use when generating collision. Must be positive.
@param	bApplyChanges			Indicates if changes must be apply or not.
@return A boolean indicating if the addition was successful or not.
```

<a id="sym-1104750"></a>

## UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 304 · prototype

```
bool UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification(const TArray<UStaticMesh * > & StaticMeshes,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103816)

Комментарий исходника

```
Compute convex collisions for a set of static meshes.
Any existing collisions will be removed from the static meshes.
This method replicates what is done when invoking menu entry "Collision > Auto Convex Collision" in the Mesh Editor.
@param	StaticMeshes			Set of Static mesh to add convex collision on.
@param	HullCount				Maximum number of convex pieces that will be created. Must be positive.
@param	MaxHullVerts			Maximum number of vertices allowed for any generated convex hull.
@param	HullPrecision			Number of voxels to use when generating collision. Must be positive.
@param	bApplyChanges			Indicates if changes must be apply or not.
@return A boolean indicating if the addition was successful or not.
```

<a id="sym-1104751"></a>

## UStaticMeshEditorSubsystem::SetConvexDecompositionCollisions

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 310 · function

```
bool UStaticMeshEditorSubsystem::SetConvexDecompositionCollisions(UStaticMesh * StaticMesh,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision)
```

Возвращает результат SetConvexDecompositionCollisionsWithNotification с аргументами StaticMesh, HullCount, MaxHullVerts, HullPrecision, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает SetConvexDecompositionCollisionsWithNotification(StaticMesh, HullCount, MaxHullVerts, HullPrecision, true)
```

<a id="sym-1104752"></a>

## UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisions

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 319 · function

```
bool UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisions(const TArray<UStaticMesh * > & StaticMeshes,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision)
```

Возвращает результат BulkSetConvexDecompositionCollisionsWithNotification с аргументами StaticMeshes, HullCount, MaxHullVerts, HullPrecision, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает BulkSetConvexDecompositionCollisionsWithNotification(StaticMeshes, HullCount, MaxHullVerts, HullPrecision, true)
```

<a id="sym-1104753"></a>

## UStaticMeshEditorSubsystem::RemoveCollisionsWithNotification

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 332 · prototype

```
bool UStaticMeshEditorSubsystem::RemoveCollisionsWithNotification(UStaticMesh * StaticMesh,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103823)

Комментарий исходника

```
Remove collisions from a static mesh.
This method replicates what is done when invoking menu entries "Collision > Remove Collision" in the Mesh Editor.
@param	StaticMesh			Static mesh to remove collisions from.
@param	bApplyChanges		Indicates if changes must be apply or not.
@return A boolean indicating if the removal was successful or not.
```

<a id="sym-1104754"></a>

## UStaticMeshEditorSubsystem::RemoveCollisions

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 338 · function

```
bool UStaticMeshEditorSubsystem::RemoveCollisions(UStaticMesh * StaticMesh)
```

Возвращает результат RemoveCollisionsWithNotification с аргументами StaticMesh, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает RemoveCollisionsWithNotification(StaticMesh, true)
```

<a id="sym-1104755"></a>

## UStaticMeshEditorSubsystem::CanModifyStaticMeshSection

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 347 · prototype

```
bool UStaticMeshEditorSubsystem::CanModifyStaticMeshSection(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex,const FString & LogFunctionName)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103824)

Комментарий исходника

```
Checks if section and lod indices are valid indices.
```

<a id="sym-1104756"></a>

## UStaticMeshEditorSubsystem::EnableSectionCastShadow

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 358 · prototype

```
void UStaticMeshEditorSubsystem::EnableSectionCastShadow(UStaticMesh * StaticMesh,bool bCastShadow,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103825)

Комментарий исходника

```
Enables/disables mesh section shadow casting for a specific LOD.
@param	StaticMesh			Static mesh to enable/disable section's shadow casting from.
@param	bCastShadow			If the section should cast shadow.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-1104757"></a>

## UStaticMeshEditorSubsystem::IsSectionCastShadowEnabled

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 367 · prototype

```
bool UStaticMeshEditorSubsystem::IsSectionCastShadowEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103826)

Комментарий исходника

```
Checks if a specific LOD mesh section can cast shadows.
@param	StaticMesh			Static mesh to check if its section is casting shadows.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-1104758"></a>

## UStaticMeshEditorSubsystem::EnableSectionCollision

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 377 · prototype

```
void UStaticMeshEditorSubsystem::EnableSectionCollision(UStaticMesh * StaticMesh,bool bCollisionEnabled,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103827)

Комментарий исходника

```
Enables/disables mesh section collision for a specific LOD.
@param	StaticMesh			Static mesh to Enables/disables collisions from.
@param	bCollisionEnabled	If the collision is enabled or not.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-1104759"></a>

## UStaticMeshEditorSubsystem::IsSectionCollisionEnabled

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 387 · prototype

```
bool UStaticMeshEditorSubsystem::IsSectionCollisionEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103828)

Комментарий исходника

```
Checks if a specific LOD mesh section has collision.
@param	StaticMesh			Static mesh to check section collisions from.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
@return True if the collision is enabled for the specified LOD of the StaticMesh section.
```

<a id="sym-1104760"></a>

## UStaticMeshEditorSubsystem::EnableSectionVisibleInRayTracing

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 397 · prototype

```
void UStaticMeshEditorSubsystem::EnableSectionVisibleInRayTracing(UStaticMesh * StaticMesh,bool bVisibleInRayTracing,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103829)

Комментарий исходника

```
Enables/disables mesh section's visibility in ray tracing for a specific LOD.
@param	StaticMesh				Static mesh to enable/disable section's visibility in ray tracing from.
@param	bVisibleInRayTracing	If the section visible in ray tracing.
@param	LODIndex				Index of the StaticMesh LOD.
@param	SectionIndex			Index of the StaticMesh Section.
```

<a id="sym-1104761"></a>

## UStaticMeshEditorSubsystem::IsSectionVisibleInRayTracingEnabled

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 406 · prototype

```
bool UStaticMeshEditorSubsystem::IsSectionVisibleInRayTracingEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103830)

Комментарий исходника

```
Checks if a specific LOD mesh section is visible in ray tracing.
@param	StaticMesh			Static mesh to check if its section is visible in ray tracing.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-1104762"></a>

## UStaticMeshEditorSubsystem::EnableSectionAffectDistanceFieldLighting

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 416 · prototype

```
void UStaticMeshEditorSubsystem::EnableSectionAffectDistanceFieldLighting(UStaticMesh * StaticMesh,bool bAffectDistanceFieldLighting,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103831)

Комментарий исходника

```
Enables/disables mesh section affects distance field lighting for a specific LOD.
@param	StaticMesh						Static mesh to enable/disable section affecting distance field lighting from.
@param	bAffectDistanceFieldLighting	If the section affects distance field lighting.
@param	LODIndex						Index of the StaticMesh LOD.
@param	SectionIndex					Index of the StaticMesh Section.
```

<a id="sym-1104763"></a>

## UStaticMeshEditorSubsystem::IsSectionAffectDistanceFieldLightingEnabled

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 425 · prototype

```
bool UStaticMeshEditorSubsystem::IsSectionAffectDistanceFieldLightingEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103832)

Комментарий исходника

```
Checks if a specific LOD mesh section affects distance field lighting.
@param	StaticMesh			Static mesh to check if its section affects distance field lighting.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-1104764"></a>

## UStaticMeshEditorSubsystem::EnableSectionForceOpaque

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 436 · prototype

```
void UStaticMeshEditorSubsystem::EnableSectionForceOpaque(UStaticMesh * StaticMesh,bool bForceOpaque,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103833)

Комментарий исходника

```
Set/unset mesh section to be forcefully opaque for a specific LOD.
@param	StaticMesh			Static mesh to make section forcefully opaque from.
@param	bForceOpaque		If the section is forced to be opaque.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-1104765"></a>

## UStaticMeshEditorSubsystem::IsSectionForceOpaqueEnabled

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 445 · prototype

```
bool UStaticMeshEditorSubsystem::IsSectionForceOpaqueEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103834)

Комментарий исходника

```
Checks if a specific LOD mesh section is forced to be opaque.
@param	StaticMesh			Static mesh to is forced to be opaque.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-1104766"></a>

## UStaticMeshEditorSubsystem::SetLODMaterialSlot

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 456 · prototype

```
void UStaticMeshEditorSubsystem::SetLODMaterialSlot(UStaticMesh * StaticMesh,int32 MaterialSlotIndex,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103835)

Комментарий исходника

```
Sets the material slot for a specific LOD.
@param	StaticMesh			Static mesh to Enables/disables shadow casting from.
@param	MaterialSlotIndex	Index of the material slot to use.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-1104767"></a>

## UStaticMeshEditorSubsystem::GetLODMaterialSlot

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 466 · prototype

```
int32 UStaticMeshEditorSubsystem::GetLODMaterialSlot(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103836)

Комментарий исходника

```
Gets the material slot used for a specific LOD section.
@param	StaticMesh			Static mesh to get the material index from.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
@return  MaterialSlotIndex	Index of the material slot used by the section or INDEX_NONE in case of error.
```

<a id="sym-1104768"></a>

## UStaticMeshEditorSubsystem::HasVertexColors

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 470 · prototype

```
bool UStaticMeshEditorSubsystem::HasVertexColors(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103837)

Комментарий исходника

```
Check whether a static mesh has vertex colors
```

<a id="sym-1104769"></a>

## UStaticMeshEditorSubsystem::HasInstanceVertexColors

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 474 · prototype

```
bool UStaticMeshEditorSubsystem::HasInstanceVertexColors(const UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103838)

Комментарий исходника

```
Check whether a static mesh component has vertex colors
```

<a id="sym-1104770"></a>

## UStaticMeshEditorSubsystem::SetGenerateLightmapUVs

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 478 · prototype

```
bool UStaticMeshEditorSubsystem::SetGenerateLightmapUVs(UStaticMesh * StaticMesh,bool bGenerateLightmapUVs)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103839)

Комментарий исходника

```
Set Generate Lightmap UVs for StaticMesh
```

<a id="sym-1104771"></a>

## UStaticMeshEditorSubsystem::GetNumberVerts

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 482 · prototype

```
int32 UStaticMeshEditorSubsystem::GetNumberVerts(const UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103840)

Комментарий исходника

```
Get number of StaticMesh verts for an LOD
```

<a id="sym-1104772"></a>

## UStaticMeshEditorSubsystem::GetNumberMaterials

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 486 · prototype

```
int32 UStaticMeshEditorSubsystem::GetNumberMaterials(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103841)

Комментарий исходника

```
Get number of Materials for a StaticMesh
```

<a id="sym-1104773"></a>

## UStaticMeshEditorSubsystem::SetAllowCPUAccess

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 490 · prototype

```
void UStaticMeshEditorSubsystem::SetAllowCPUAccess(UStaticMesh * StaticMesh,bool bAllowCPUAccess)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103842)

Комментарий исходника

```
Sets StaticMeshFlag bAllowCPUAccess
```

<a id="sym-1104774"></a>

## UStaticMeshEditorSubsystem::GetNumUVChannels

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 501 · prototype

```
int32 UStaticMeshEditorSubsystem::GetNumUVChannels(const UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103843)

Комментарий исходника

```
Returns the number of UV channels for the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh to query.
@param	LODIndex			Index of the StaticMesh LOD.
@return the number of UV channels.
```

<a id="sym-1104775"></a>

## UStaticMeshEditorSubsystem::AddUVChannel

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 510 · prototype

```
bool UStaticMeshEditorSubsystem::AddUVChannel(UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103844)

Комментарий исходника

```
Adds an empty UV channel at the end of the existing channels on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to add a UV channel.
@param	LODIndex			Index of the StaticMesh LOD.
@return true if a UV channel was added.
```

<a id="sym-1104776"></a>

## UStaticMeshEditorSubsystem::InsertUVChannel

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 520 · prototype

```
bool UStaticMeshEditorSubsystem::InsertUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103845)

Комментарий исходника

```
Inserts an empty UV channel at the specified channel index on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to insert a UV channel.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Index where to insert the UV channel.
@return true if a UV channel was added.
```

<a id="sym-1104777"></a>

## UStaticMeshEditorSubsystem::RemoveUVChannel

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 530 · prototype

```
bool UStaticMeshEditorSubsystem::RemoveUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103846)

Комментарий исходника

```
Removes the UV channel at the specified channel index on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to remove the UV channel.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Index where to remove the UV channel.
@return true if the UV channel was removed.
```

<a id="sym-1104778"></a>

## UStaticMeshEditorSubsystem::GeneratePlanarUVChannel

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 543 · prototype

```
bool UStaticMeshEditorSubsystem::GeneratePlanarUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector2D & Tiling)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103847)

Комментарий исходника

```
Generates planar UV mapping in the specified UV channel on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to generate the UV mapping.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Channel where to save the UV mapping.
@param	Position			Position of the center of the projection gizmo.
@param	Orientation			Rotation to apply to the projection gizmo.
@param	Tiling				The UV tiling to use to generate the UV mapping.
@return true if the UV mapping was generated.
```

<a id="sym-1104779"></a>

## UStaticMeshEditorSubsystem::GenerateCylindricalUVChannel

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 556 · prototype

```
bool UStaticMeshEditorSubsystem::GenerateCylindricalUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector2D & Tiling)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103848)

Комментарий исходника

```
Generates cylindrical UV mapping in the specified UV channel on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to generate the UV mapping.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Channel where to save the UV mapping.
@param	Position			Position of the center of the projection gizmo.
@param	Orientation			Rotation to apply to the projection gizmo.
@param	Tiling				The UV tiling to use to generate the UV mapping.
@return true if the UV mapping was generated.
```

<a id="sym-1104780"></a>

## UStaticMeshEditorSubsystem::GenerateBoxUVChannel

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 569 · prototype

```
bool UStaticMeshEditorSubsystem::GenerateBoxUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector & Size)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103849)

Комментарий исходника

```
Generates box UV mapping in the specified UV channel on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to generate the UV mapping.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Channel where to save the UV mapping.
@param	Position			Position of the center of the projection gizmo.
@param	Orientation			Rotation to apply to the projection gizmo.
@param	Size				The size of the box projection gizmo.
@return true if the UV mapping was generated.
```

<a id="sym-1104781"></a>

## UStaticMeshEditorSubsystem::ReplaceMeshComponentsMaterials

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 578 · prototype

```
void UStaticMeshEditorSubsystem::ReplaceMeshComponentsMaterials(const TArray<class UMeshComponent * > & MeshComponents,class UMaterialInterface * MaterialToBeReplaced,class UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103850)

Комментарий исходника

```
Find the references of the material MaterialToReplaced on all the MeshComponents provided and replace it by NewMaterial.
@param	MeshComponents			List of MeshComponent to search from.
@param	MaterialToBeReplaced	Material we want to replace.
@param	NewMaterial				Material to replace MaterialToBeReplaced by.
```

<a id="sym-1104782"></a>

## UStaticMeshEditorSubsystem::ReplaceMeshComponentsMaterialsOnActors

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 587 · prototype

```
void UStaticMeshEditorSubsystem::ReplaceMeshComponentsMaterialsOnActors(const TArray<class AActor * > & Actors,class UMaterialInterface * MaterialToBeReplaced,class UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103851)

Комментарий исходника

```
Find the references of the material MaterialToReplaced on all the MeshComponents of all the Actors provided and replace it by NewMaterial.
@param	Actors					List of Actors to search from.
@param	MaterialToBeReplaced	Material we want to replace.
@param	NewMaterial				Material to replace MaterialToBeReplaced by.
```

<a id="sym-1104783"></a>

## UStaticMeshEditorSubsystem::ReplaceMeshComponentsMeshes

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 597 · prototype

```
void UStaticMeshEditorSubsystem::ReplaceMeshComponentsMeshes(const TArray<class UStaticMeshComponent * > & MeshComponents,class UStaticMesh * MeshToBeReplaced,class UStaticMesh * NewMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103852)

Комментарий исходника

```
Find the references of the mesh MeshToBeReplaced on all the MeshComponents provided and replace it by NewMesh.
The editor should not be in play in editor mode.
@param	MeshComponents			List of MeshComponent to search from.
@param	MeshToBeReplaced		Mesh we want to replace.
@param	NewMesh					Mesh to replace MeshToBeReplaced by.
```

<a id="sym-1104784"></a>

## UStaticMeshEditorSubsystem::ReplaceMeshComponentsMeshesOnActors

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 606 · prototype

```
void UStaticMeshEditorSubsystem::ReplaceMeshComponentsMeshesOnActors(const TArray<class AActor * > & Actors,class UStaticMesh * MeshToBeReplaced,class UStaticMesh * NewMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103853)

Комментарий исходника

```
Find the references of the mesh MeshToBeReplaced on all the MeshComponents of all the Actors provided and replace it by NewMesh.
@param	Actors					List of Actors to search from.
@param	MeshToBeReplaced		Mesh we want to replace.
@param	NewMesh					Mesh to replace MeshToBeReplaced by.
```

<a id="sym-1104785"></a>

## UStaticMeshEditorSubsystem::JoinStaticMeshActors

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 617 · prototype

```
class:AActor * UStaticMeshEditorSubsystem::JoinStaticMeshActors(const TArray<class AStaticMeshActor * > & ActorsToJoin,const FJoinStaticMeshActorsOptions & JoinOptions)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103854)

Комментарий исходника

```
Create a new Actor in the level that contains a duplicate of all the Actors Static Meshes Component.
The ActorsToJoin need to be in the same Level.
This will have a low impact on performance but may help the edition by grouping the meshes under a single Actor.
@param	ActorsToJoin			List of Actors to join.
@param	JoinOptions				Options on how to join the actors.
@return The new created actor.
```

<a id="sym-1104786"></a>

## UStaticMeshEditorSubsystem::MergeStaticMeshActors

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 629 · prototype

```
bool UStaticMeshEditorSubsystem::MergeStaticMeshActors(const TArray<class AStaticMeshActor * > & ActorsToMerge,const FMergeStaticMeshActorsOptions & MergeOptions,class AStaticMeshActor * & OutMergedActor)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103855)

Комментарий исходника

```
Merge the meshes into a unique mesh with the provided StaticMeshActors. There are multiple options on how to merge the meshes and their materials.
The ActorsToMerge need to be in the same Level.
This may have a high impact on performance depending of the MeshMergingSettings options.
@param	ActorsToMerge			List of Actors to merge.
@param	MergeOptions			Options on how to merge the actors.
@param	OutMergedActor			The new created actor, if requested.
@return	if the operation is successful.
```

<a id="sym-1104787"></a>

## UStaticMeshEditorSubsystem::CreateProxyMeshActor

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystem.h, строка 639 · prototype

```
bool UStaticMeshEditorSubsystem::CreateProxyMeshActor(const TArray<class AStaticMeshActor * > & ActorsToMerge,const FCreateProxyMeshActorOptions & MergeOptions,class AStaticMeshActor * & OutMergedActor)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103856)

Комментарий исходника

```
Build a proxy mesh actor that can replace a set of mesh actors.
@param   ActorsToMerge  List of actors to build a proxy for.
@param   MergeOptions
@param   OutMergedActor generated actor if requested
@return  Success of the proxy creation
```

<a id="sym-1104788"></a>

## FStaticMeshReductionSettings::FStaticMeshReductionSettings

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystemHelpers.h, строка 22 · function

```
FStaticMeshReductionSettings::FStaticMeshReductionSettings()
```

AST · строки 22–25

```
23 Инициализирует — : PercentTriangles(0.5f) , ScreenSize(0.5f)
25 Пустое тело функции.
```

<a id="sym-1104789"></a>

## FStaticMeshReductionOptions::FStaticMeshReductionOptions

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystemHelpers.h, строка 41 · function

```
FStaticMeshReductionOptions::FStaticMeshReductionOptions()
```

AST · строки 41–43

```
42 Инициализирует — : bAutoComputeLODScreenSize(true)
43 Пустое тело функции.
```

<a id="sym-1104790"></a>

## FJoinStaticMeshActorsOptions::FJoinStaticMeshActorsOptions

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystemHelpers.h, строка 75 · function

```
FJoinStaticMeshActorsOptions::FJoinStaticMeshActorsOptions()
```

AST · строки 75–78

```
76 Инициализирует — : bDestroySourceActors(true) , bRenameComponentsFromSource(true)
78 Пустое тело функции.
```

<a id="sym-1104791"></a>

## FMergeStaticMeshActorsOptions::FMergeStaticMeshActorsOptions

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystemHelpers.h, строка 98 · function

```
FMergeStaticMeshActorsOptions::FMergeStaticMeshActorsOptions()
```

AST · строки 98–100

```
99 Инициализирует — : bSpawnMergedActor(true)
100 Пустое тело функции.
```

<a id="sym-1104792"></a>

## FCreateProxyMeshActorOptions::FCreateProxyMeshActorOptions

Source/Editor/StaticMeshEditor/Public/StaticMeshEditorSubsystemHelpers.h, строка 119 · function

```
FCreateProxyMeshActorOptions::FCreateProxyMeshActorOptions()
```

AST · строки 119–121

```
120 Инициализирует — : bSpawnMergedActor(true)
121 Пустое тело функции.
```

<a id="sym-1104793"></a>

## ULightingBuildInfo::Set

Source/Editor/StatsViewer/Classes/LightingBuildInfo.h, строка 58 · prototype

```
void ULightingBuildInfo::Set(TWeakObjectPtr<UObject> Object,double LightingTime,float UnmappedTexelsPercentage,int32 UnmappedTexelsMemory,int32 TotalTexelMemory)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104896)

Комментарий исходника

```
Set the values for this stats entry 
@param	Object						The object this lighting info relates to
@param	LightingTime				The time in seconds that this objects lighting build took
@param	UnmappedTexelsPercentage	The percentage of unmapped texels for this object
@param	UnmappedTexelsMemory		The memory consumed by unmapped texels for this object, in bytes
@param	TotalTexelMemory			The memory consumed by all texels for this object, in bytes
```

<a id="sym-1104794"></a>

## ULightingBuildInfo::UpdateNames

Source/Editor/StatsViewer/Classes/LightingBuildInfo.h, строка 63 · prototype

```
void ULightingBuildInfo::UpdateNames()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104897)

Комментарий исходника

```
Update internal strings
```

<a id="sym-1104795"></a>

## UPrimitiveStats::UpdateNames

Source/Editor/StatsViewer/Classes/PrimitiveStats.h, строка 115 · prototype

```
void UPrimitiveStats::UpdateNames()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104899)

Комментарий исходника

```
Update internal strings
```

<a id="sym-1104796"></a>

## UStaticMeshLightingInfo::UpdateNames

Source/Editor/StatsViewer/Classes/StaticMeshLightingInfo.h, строка 92 · prototype

```
void UStaticMeshLightingInfo::UpdateNames()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104902)

Комментарий исходника

```
Update internal strings
```

<a id="sym-1104797"></a>

## FActorArrayHyperlinkCellPresenter::FActorArrayHyperlinkCellPresenter

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.cpp, строка 23 · function

```
FActorArrayHyperlinkCellPresenter::FActorArrayHyperlinkCellPresenter(TSharedPtr<IPropertyHandleArray> InActors)
```

AST · строки 23–54

```
23 Инициализирует — : Actors( InActors )
26 Объявляет — uint32 NumElements = 0;
27 Вызывает Actors->GetNumElements(NumElements)
29 Если (NumElements == 1)
31   Объявляет — TSharedRef<IPropertyHandle> FirstElement = Actors->GetElement(0);
32   Объявляет — UObject* Object = NULL;
33   Вызывает FirstElement->GetValue(Object)
34   Если (Object != NULL)
36     Записывает в Text значение FText::FromString( Object->GetName() )
38   Иначе
40     Записывает в Text значение LOCTEXT("ActorArrayHyperlinkNone", "None")
43 Иначе
43   Если (NumElements > 1)
45     Объявляет — FFormatNamedArguments Arguments;
46     Вызывает Arguments.Add(TEXT("NumActors"), NumElements)
48     Записывает в Text значение FText::Format(LOCTEXT("ActorArrayHyperlinkMany", "{NumActors} Actors"), Arguments)
50   Иначе
52     Записывает в Text значение LOCTEXT("ActorArrayHyperlinkNone", "None")
```

<a id="sym-1104798"></a>

## FActorArrayHyperlinkCellPresenter::~FActorArrayHyperlinkCellPresenter

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.cpp, строка 56 · function

```
FActorArrayHyperlinkCellPresenter::~FActorArrayHyperlinkCellPresenter()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1104799"></a>

## FActorArrayHyperlinkCellPresenter::ConstructDisplayWidget

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.cpp, строка 58 · function

```
TSharedRef<class SWidget> FActorArrayHyperlinkCellPresenter::ConstructDisplayWidget()
```

AST · строки 58–70

```
60 Возвращает SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SHyperlink ) .Text( GetValueAsText() ) .OnNavigate( this, &FActorArrayHyperlinkCellPresenter::OnHyperlinkClicked ) .Style(FAppStyle::Get(), "DarkHyperlink") ]
```

<a id="sym-1104800"></a>

## FActorArrayHyperlinkCellPresenter::OnHyperlinkClicked

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.cpp, строка 72 · function

```
void FActorArrayHyperlinkCellPresenter::OnHyperlinkClicked()
```

AST · строки 72–117

```
74 Объявляет — uint32 NumElements = 0;
75 Вызывает Actors->GetNumElements(NumElements)
76 Если (NumElements > 0)
78   Объявляет — TArray<AActor*> ActorsToFocus;
79   Объявляет — TArray<UObject*> ObjectsToSync;
81   Объявляет — const FScopedTransaction Transaction( LOCTEXT("SelectActors", "Statistics Select Actors") );
82   Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
83   Вызывает GEditor->SelectNone(/*bNotify*/false, /*bDeselectBSPSurfs*/true)
84   Цикл — for(uint32 ElementIndex = 0; ElementIndex < NumElements; ElementIndex++)
86     Объявляет — TSharedRef<IPropertyHandle> Element = Actors->GetElement(ElementIndex);
87     Объявляет — UObject* Object = NULL;
88     Вызывает Element->GetValue(Object)
89     Если (Object != NULL)
91       Объявляет — AActor* Actor = Cast<AActor>(Object);
93       Если (Actor != nullptr)
95         Вызывает GEditor->SelectActor(Actor, /*bInSelected*/true, /*bNotify*/false, /*bSelectEvenIfHidden*/true)
96         Вызывает ActorsToFocus.Add(Actor)
98       Иначе
100         Вызывает ObjectsToSync.Add(Object)
105   Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(/*bNotify*/true)
107   Если (ActorsToFocus.Num() > 0)
109     Вызывает GEditor->MoveViewportCamerasToActor(ActorsToFocus, false)
112   Если (ObjectsToSync.Num() > 0)
114     Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
```

<a id="sym-1104801"></a>

## FActorArrayHyperlinkColumn::Supports

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.cpp, строка 125 · function

```
bool FActorArrayHyperlinkColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

AST · строки 125–146

```
127 Если ( Column->GetDataSource()->IsValid() )
129   Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
130   Если ( PropertyPath.IsValid() && PropertyPath->GetNumProperties() > 0 )
132     Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
133     Объявляет — const FProperty* Property = PropertyInfo.Property.Get();
134     Если ( Property->IsA( FArrayProperty::StaticClass() ) )
136       Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
137       Если ( ArrayProperty->Inner->IsA(FWeakObjectProperty::StaticClass()) )
139         Возвращает true
145 Возвращает false
```

<a id="sym-1104802"></a>

## FActorArrayHyperlinkColumn::CreateColumnLabel

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.cpp, строка 148 · function

```
TSharedPtr<SWidget> FActorArrayHyperlinkColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 148–151

```
150 Возвращает NULL
```

<a id="sym-1104803"></a>

## FActorArrayHyperlinkColumn::CreateCellPresenter

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.cpp, строка 153 · function

```
TSharedPtr<IPropertyTableCellPresenter> FActorArrayHyperlinkColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 153–166

```
155 Объявляет — TSharedPtr< IPropertyHandle > PropertyHandle = Cell->GetPropertyHandle();
156 Если ( PropertyHandle.IsValid() )
158   Объявляет — TSharedPtr<IPropertyHandleArray> PropertyArray = PropertyHandle->AsArray();
159   Если ( PropertyArray.IsValid() )
161     Возвращает MakeShareable( new FActorArrayHyperlinkCellPresenter(PropertyArray) )
165 Возвращает NULL
```

<a id="sym-1104804"></a>

## FActorArrayHyperlinkColumn::Supports

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.h, строка 21 · prototype

```
bool FActorArrayHyperlinkColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104801)

Комментарий исходника

```
Begin IPropertyTableCustomColumn interface
```

<a id="sym-1104805"></a>

## FActorArrayHyperlinkColumn::CreateColumnLabel

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.h, строка 22 · prototype

```
TSharedPtr<SWidget> FActorArrayHyperlinkColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104802)

<a id="sym-1104806"></a>

## FActorArrayHyperlinkColumn::CreateCellPresenter

Source/Editor/StatsViewer/Private/ActorArrayHyperlinkColumn.h, строка 23 · prototype

```
TSharedPtr<IPropertyTableCellPresenter> FActorArrayHyperlinkColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104803)

<a id="sym-1104807"></a>

## FObjectHyperlinkCellPresenter::FObjectHyperlinkCellPresenter

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 25 · function

```
FObjectHyperlinkCellPresenter::FObjectHyperlinkCellPresenter(TWeakObjectPtr<UObject> InObject,const FOnGenerateWidget & InOnGenerateWidget)
```

AST · строки 25–37

```
26 Инициализирует — : Object( InObject ) , OnGenerateWidget(InOnGenerateWidget)
29 Если (InObject.IsValid())
31   Записывает в Text значение StatsViewerUtils::GetAssetName( InObject )
33 Иначе
35   Записывает в Text значение LOCTEXT("PrimitiveHyperlinkNone", "<None>")
```

<a id="sym-1104808"></a>

## FObjectHyperlinkCellPresenter::~FObjectHyperlinkCellPresenter

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 39 · function

```
FObjectHyperlinkCellPresenter::~FObjectHyperlinkCellPresenter()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1104809"></a>

## FObjectHyperlinkCellPresenter::ConstructDisplayWidget

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 41 · function

```
TSharedRef<class SWidget> FObjectHyperlinkCellPresenter::ConstructDisplayWidget()
```

AST · строки 41–44

```
43 Возвращает OnGenerateWidget.Execute(GetValueAsText(), Object)
```

<a id="sym-1104810"></a>

## FObjectHyperlinkColumn::FObjectHyperlinkColumn

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 55 · function

```
FObjectHyperlinkColumn::FObjectHyperlinkColumn(const FObjectHyperlinkColumnInitializationOptions & InOptions)
```

AST · строки 55–130

```
56 Инициализирует — : OnGenerateWidget(InOptions.OnGenerateWidget) , OnObjectHyperlinkClicked(InOptions.OnObjectHyperlinkClicked) , OnIsClassSupported(InOptions.OnIsClassSupported)
60 Операция — struct Local { static void HandleNavigate(TWeakObjectPtr<UObject> InObjectPtr, FOnObjectHyperlinkClicked OnObjectHyperlinkClicked) { OnObjectHyperlinkClicked.ExecuteIfBound(InObjectPtr); } static TSharedRef<SWidget> HandleGenerateWidget(const FText& InValueAsText, const TWeakObjectPtr<UObject>& InObjectPtr, FOnObjectHyperlinkClicked OnObjectHyperlinkClicked) { return SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SHyperlink ) .Text( InValueAsText ) .OnNavigate( FSimpleDelegate::CreateStatic(&Local::HandleNavigate, InObjectPtr, OnObjectHyperlinkClicked) ) .Style(FAppStyle::Get(), "DarkHyperlink") ]; } static void HandleHyperlinkClicked(const TWeakObjectPtr<UObject>& InObjectPtr) { if (InObjectPtr.IsValid()) { AActor* Actor = StatsViewerUtils::GetActor( InObjectPtr ); if( Actor ) { const FScopedTransaction Transaction( LOCTEXT("SelectActors", "Statistics Select Actors") ); GEditor->SelectNone(false, false); GEditor->SelectActor(Actor, true, true, true); GEditor->MoveViewportCamerasToActor(*Actor, false); } else { TArray< UObject* > ObjectsToSelect; ObjectsToSelect.Add( InObjectPtr.Get() ); GEditor->SyncBrowserToObjects(ObjectsToSelect); } } } static bool HandleIsClassSupported(const UClass* InClass) { if( InClass == UObject::StaticClass() || InClass == AActor::StaticClass() || InClass == UStaticMesh::StaticClass() || InClass == UTexture::StaticClass() ) { return true; } return false; } }
116 Если (!OnObjectHyperlinkClicked.IsBound())
118   Записывает в OnObjectHyperlinkClicked значение FOnObjectHyperlinkClicked::CreateStatic(&Local::HandleHyperlinkClicked)
121 Если (!OnIsClassSupported.IsBound())
123   Записывает в OnIsClassSupported значение FOnIsClassSupported::CreateStatic(&Local::HandleIsClassSupported)
126 Если (!OnGenerateWidget.IsBound())
128   Записывает в OnGenerateWidget значение FOnGenerateWidget::CreateStatic(&Local::HandleGenerateWidget, OnObjectHyperlinkClicked)
```

<a id="sym-1104811"></a>

## FObjectHyperlinkColumn::FObjectHyperlinkColumn::Local::HandleNavigate

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 62 · function

```
void FObjectHyperlinkColumn::FObjectHyperlinkColumn::Local::HandleNavigate(TWeakObjectPtr<UObject> InObjectPtr,FOnObjectHyperlinkClicked OnObjectHyperlinkClicked)
```

Передаёт управление OnObjectHyperlinkClicked.ExecuteIfBound с аргументами InObjectPtr. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает OnObjectHyperlinkClicked.ExecuteIfBound(InObjectPtr)
```

<a id="sym-1104812"></a>

## FObjectHyperlinkColumn::FObjectHyperlinkColumn::Local::HandleGenerateWidget

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 67 · function

```
TSharedRef<SWidget> FObjectHyperlinkColumn::FObjectHyperlinkColumn::Local::HandleGenerateWidget(const FText & InValueAsText,const TWeakObjectPtr<UObject> & InObjectPtr,FOnObjectHyperlinkClicked OnObjectHyperlinkClicked)
```

AST · строки 67–79

```
69 Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SHyperlink ) .Text( InValueAsText ) .OnNavigate( FSimpleDelegate::CreateStatic(&Local::HandleNavigate, InObjectPtr, OnObjectHyperlinkClicked) ) .Style(FAppStyle::Get(), "DarkHyperlink") ]
```

<a id="sym-1104813"></a>

## FObjectHyperlinkColumn::FObjectHyperlinkColumn::Local::HandleHyperlinkClicked

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 81 · function

```
void FObjectHyperlinkColumn::FObjectHyperlinkColumn::Local::HandleHyperlinkClicked(const TWeakObjectPtr<UObject> & InObjectPtr)
```

AST · строки 81–100

```
83 Если (InObjectPtr.IsValid())
85   Объявляет — AActor* Actor = StatsViewerUtils::GetActor( InObjectPtr );
86   Если ( Actor )
88     Объявляет — const FScopedTransaction Transaction( LOCTEXT("SelectActors", "Statistics Select Actors") );
89     Вызывает GEditor->SelectNone(false, false)
90     Вызывает GEditor->SelectActor(Actor, true, true, true)
91     Вызывает GEditor->MoveViewportCamerasToActor(*Actor, false)
93   Иначе
95     Объявляет — TArray< UObject* > ObjectsToSelect;
96     Вызывает ObjectsToSelect.Add( InObjectPtr.Get() )
97     Вызывает GEditor->SyncBrowserToObjects(ObjectsToSelect)
```

<a id="sym-1104814"></a>

## FObjectHyperlinkColumn::FObjectHyperlinkColumn::Local::HandleIsClassSupported

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 102 · function

```
bool FObjectHyperlinkColumn::FObjectHyperlinkColumn::Local::HandleIsClassSupported(const UClass * InClass)
```

AST · строки 102–113

```
104 Если ( InClass == UObject::StaticClass() || InClass == AActor::StaticClass() || InClass == UStaticMesh::StaticClass() || InClass == UTexture::StaticClass() )
109   Возвращает true
112 Возвращает false
```

<a id="sym-1104815"></a>

## FObjectHyperlinkColumn::Supports

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 132 · function

```
bool FObjectHyperlinkColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

AST · строки 132–155

```
134 Вызывает check(OnIsClassSupported.IsBound())
136 Если ( Column->GetDataSource()->IsValid() )
138   Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
139   Если ( PropertyPath.IsValid() && PropertyPath->GetNumProperties() > 0 )
141     Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
142     Объявляет — const FProperty* Property = PropertyInfo.Property.Get();
143     Если ( Property->IsA( FWeakObjectProperty::StaticClass() ) )
145       Объявляет — const UClass* PropertyClass = CastField<FWeakObjectProperty>(Property)->PropertyClass;
146       Если (OnIsClassSupported.Execute(PropertyClass))
148         Возвращает true
154 Возвращает false
```

<a id="sym-1104816"></a>

## FObjectHyperlinkColumn::CreateColumnLabel

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 157 · function

```
TSharedPtr<SWidget> FObjectHyperlinkColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 157–160

```
159 Возвращает NULL
```

<a id="sym-1104817"></a>

## FObjectHyperlinkColumn::CreateCellPresenter

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.cpp, строка 162 · function

```
TSharedPtr<IPropertyTableCellPresenter> FObjectHyperlinkColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 162–175

```
164 Объявляет — TSharedPtr< IPropertyHandle > PropertyHandle = Cell->GetPropertyHandle();
165 Если ( PropertyHandle.IsValid() )
167   Объявляет — UObject* Object = NULL;
168   Если ( PropertyHandle->GetValue( Object ) == FPropertyAccess::Success )
170     Возвращает MakeShareable( new FObjectHyperlinkCellPresenter(Object, OnGenerateWidget) )
174 Возвращает NULL
```

<a id="sym-1104818"></a>

## FObjectHyperlinkColumn::FObjectHyperlinkColumn

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.h, строка 21 · prototype

```
FObjectHyperlinkColumn::FObjectHyperlinkColumn(const FObjectHyperlinkColumnInitializationOptions & InOptions=FObjectHyperlinkColumnInitializationOptions ())
```

[Разбор связанной реализации](symbols-1105.md#sym-1104810)

<a id="sym-1104819"></a>

## FObjectHyperlinkColumn::Supports

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.h, строка 24 · prototype

```
bool FObjectHyperlinkColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104815)

Комментарий исходника

```
Begin IPropertyTableCustomColumn interface
```

<a id="sym-1104820"></a>

## FObjectHyperlinkColumn::CreateColumnLabel

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.h, строка 25 · prototype

```
TSharedPtr<SWidget> FObjectHyperlinkColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104816)

<a id="sym-1104821"></a>

## FObjectHyperlinkColumn::CreateCellPresenter

Source/Editor/StatsViewer/Private/ObjectHyperlinkColumn.h, строка 26 · prototype

```
TSharedPtr<IPropertyTableCellPresenter> FObjectHyperlinkColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104817)

<a id="sym-1104822"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStatsViewer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1104823"></a>

## SStatsViewer::Construct

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 52 · function

```
void SStatsViewer::Construct(const FArguments & InArgs)
```

AST · строки 52–234

```
54 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
56 Записывает в StatsPageManagerPtr значение InArgs._StatsPageManager
59 Записывает в PropertyTable значение PropertyEditorModule.CreatePropertyTable()
60 Вызывает PropertyTable->SetIsUserAllowedToChangeRoot( false )
61 Вызывает PropertyTable->SetOrientation( EPropertyTableOrientation::AlignPropertiesInColumns )
62 Вызывает PropertyTable->SetShowRowHeader( false )
63 Вызывает PropertyTable->SetShowObjectName( false )
66 Объявляет — TArray< TSharedRef< IPropertyTableCustomColumn > > CustomColumns;
67 Объявляет — FStatsPageManager& StatsPageManager = GetStatsPageManager();
68 Цикл — for( int32 PageIndex = 0; PageIndex < StatsPageManager.NumPages(); PageIndex++ )
70   Объявляет — TSharedRef<IStatsPage> StatsPage = StatsPageManager.GetPageByIndex( PageIndex );
71   Объявляет — TArray< TSharedRef< IPropertyTableCustomColumn > > PagesCustomColumns;
72   Вызывает StatsPage->GetCustomColumns(PagesCustomColumns)
73   Если (PagesCustomColumns.Num() > 0)
75     Вызывает CustomColumns.Append(PagesCustomColumns)
79 Вызывает CustomColumns.Add( MakeShareable(new FObjectHyperlinkColumn) )
80 Вызывает CustomColumns.Add( MakeShareable(new FActorArrayHyperlinkColumn) )
81 Вызывает CustomColumns.Add( CustomColumn )
83 Операция — ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) .AutoHeight() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .Padding(4.0f) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew( SComboButton ) .ContentPadding(3.f) .OnGetMenuContent( this, &SStatsViewer::OnGetDisplayMenuContent ) .ButtonContent() [ SNew( STextBlock ) .Text( this, &SStatsViewer::OnGetDisplayMenuLabel ) .ToolTipText( LOCTEXT( "DisplayedStatistic_Tooltip", "Choose the statistics to display" ) ) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew( SButton ) .Visibility( this, &SStatsViewer::OnGetStatsVisibility ) .ContentPadding(3.f) .OnClicked( this, &SStatsViewer::OnRefreshClicked ) .Content() [ SNew( STextBlock ) .Text( LOCTEXT( "Refresh", "Refresh" ) ) .ToolTipText( LOCTEXT( "Refresh_Tooltip", "Refresh the displayed statistics" ) ) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew( SButton ) .Visibility( this, &SStatsViewer::OnGetStatsVisibility ) .ContentPadding(3.f) .OnClicked( this, &SStatsViewer::OnExportClicked ) .Content() [ SNew( STextBlock ) .Text( LOCTEXT( "Export", "Export" ) ) .ToolTipText( LOCTEXT( "Export_Tooltip", "Export the displayed statistics to a CSV file" ) ) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SAssignNew( CustomContent, SBorder ) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Padding(0.0f) .Visibility( this, &SStatsViewer::OnGetStatsVisibility ) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) .HAlign(HAlign_Right) [ SAssignNew( CustomFilter, SBorder ) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Padding(0.0f) ] ] ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) .FillHeight(1.0f) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .Visibility( this, &SStatsViewer::OnGetStatsVisibility ) .Padding(4.0f) [ PropertyEditorModule.CreatePropertyTableWidget( PropertyTable.ToSharedRef(), CustomColumns ) ] ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) .AutoHeight() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .Visibility( this, &SStatsViewer::OnGetStatsVisibility ) .Padding(4.0f) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew( FilterTextBoxWidget, SSearchBox ) .HintText( LOCTEXT( "FilterDisplayedStatistics", "Filter Displayed Statistics" ) ) .ToolTipText( LOCTEXT( "FilterDisplayedStatistics_Tooltip", "Type here to filter displayed statistics" ) ) .OnTextChanged( this, &SStatsViewer::OnFilterTextChanged ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 1, 0, 0) .VAlign(VAlign_Center) [ SNew( SComboButton ) .Visibility( this, &SStatsViewer::OnGetStatsVisibility ) .ContentPadding(2.f) .OnGetMenuContent( this, &SStatsViewer::OnGetFilterMenuContent ) .ButtonContent() [ SNew( STextBlock ) .Text( this, &SStatsViewer::OnGetFilterComboButtonLabel ) .ToolTipText( LOCTEXT( "FilterColumnToUse_Tooltip", "Choose the statistic to filter when searching" ) ) ] ] ] ] ]
211 Если (!CurrentStats.IsValid())
213   Объявляет — TSharedPtr<IStatsPage> InitialStatsPage;
214   Объявляет — FString DisplayedStatsPageName;
215   Объявляет — FString ConfigKey = TEXT("DisplayedStatsPageName");
216   Если (StatsPageManager.GetName() != NAME_None)
218     Обновляет ConfigKey операцией += с TEXT("_") + StatsPageManager.GetName().ToString()
221   Если (GConfig->GetString(*StatsViewerConstants::ConfigSectionName, *ConfigKey, DisplayedStatsPageName, GEditorPerProjectIni))
223     Записывает в InitialStatsPage значение StatsPageManager.GetPage(FName(*DisplayedStatsPageName))
226   Если (!InitialStatsPage.IsValid())
229     Записывает в InitialStatsPage значение StatsPageManager.GetPage(EStatsPage::PrimitiveStats)
232   Вызывает SetDisplayedStats(InitialStatsPage.ToSharedRef())
```

<a id="sym-1104824"></a>

## SStatsViewer::SStatsViewer

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 236 · function

```
SStatsViewer::SStatsViewer()
```

AST · строки 236–243

```
236 Инициализирует — : bNeedsRefresh( false ), bNeedsRefreshForFilterChange( false ), CurrentObjectSetIndex( 0 ), CurrentFilterIndex( 0 ), CustomColumn( new FStatsCustomColumn )
242 Пустое тело функции.
```

<a id="sym-1104825"></a>

## SStatsViewer::~SStatsViewer

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 245 · function

```
SStatsViewer::~SStatsViewer()
```

AST · строки 245–251

```
247 Если ( CurrentStats.IsValid() )
249   Вызывает CurrentStats->OnHide()
```

<a id="sym-1104826"></a>

## GetCellString

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 254 · function

```
FString GetCellString(const TSharedPtr<IPropertyTableCell> Cell,bool bGetRawValue=false)
```

AST · строки 254–286

```
256 Объявляет — FString String = TEXT("");
260 Объявляет — TSharedPtr< IPropertyHandle > PropertyHandle = Cell->GetPropertyHandle();
261 Если ( PropertyHandle.IsValid() )
263   Объявляет — UObject* Object = NULL;
264   Если ( PropertyHandle->GetValue( Object ) == FPropertyAccess::Success )
266     Если ( Object != NULL )
268       Записывает в String значение StatsViewerUtils::GetAssetName( Object ).ToString()
274 Если ( FStatsCustomColumn::SupportsProperty(PropertyHandle->GetProperty()) )
276   Записывает в String значение FStatsCustomColumn::GetPropertyAsText(PropertyHandle, bGetRawValue).ToString()
280 Если (String.Len() == 0)
282   Записывает в String значение Cell->GetValueAsString()
285 Возвращает String
```

<a id="sym-1104827"></a>

## SStatsViewer::Tick

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 288 · function

```
void SStatsViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 288–426

```
291 Объявляет — FStatsPageManager& StatsPageManager = GetStatsPageManager();
292 Цикл — for( int32 PageIndex = 0; PageIndex < StatsPageManager.NumPages(); PageIndex++ )
294   Объявляет — TSharedRef<IStatsPage> StatsPage = StatsPageManager.GetPageByIndex( PageIndex );
295   Если ( StatsPage->IsShowPending() )
297     Вызывает SetDisplayedStats( StatsPage )
298     Вызывает StatsPage->Show( false )
303 Объявляет — bool bTimerActive = SearchTextUpdateTimer >= 0.0f;
304 Обновляет SearchTextUpdateTimer операцией -= с InDeltaTime
305 Если ( bTimerActive && SearchTextUpdateTimer < 0.0f )
307   Записывает в bNeedsRefreshForFilterChange значение true
310 Если ( CurrentStats.IsValid() )
312   Если ( CurrentStats->IsRefreshPending() )
314     Записывает в bNeedsRefresh значение true
315     Вызывает CurrentStats->Refresh( false )
319 Если ( bNeedsRefresh || bNeedsRefreshForFilterChange)
321   Если ( CurrentStats.IsValid() )
323     Если (bNeedsRefresh)
326       Цикл — for (auto Iter = LastGeneratedObjectList.CreateIterator(); Iter; Iter++)
328         Если ((*Iter).IsValid())
330           Вызывает (*Iter)->RemoveFromRoot()
335       Вызывает LastGeneratedObjectList.Empty()
336       Вызывает CurrentObjects.Empty()
337       Вызывает CurrentStats->Generate(CurrentObjects)
340       Записывает в LastGeneratedObjectList значение CurrentObjects
342     Иначе
342       Если (bNeedsRefreshForFilterChange)
345         Записывает в CurrentObjects значение LastGeneratedObjectList
349     Вызывает CustomColumn->TotalsMap.Empty()
352     Вызывает PropertyTable->SetObjects(CurrentObjects)
355     Объявляет — const TArray< TSharedRef< IPropertyTableColumn > >& Columns = PropertyTable->GetColumns();
356     Цикл — for (int32 ColumnIndex = 0; ColumnIndex < Columns.Num(); ++ColumnIndex)
358       Объявляет — TSharedRef< IPropertyTableColumn > Column = Columns[ColumnIndex];
359       Если (Columns[ColumnIndex]->GetDataSource()->IsValid())
361         Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
362         Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
363         Объявляет — const FString& ColumnWidthString = PropertyInfo.Property->GetMetaData(StatsViewerMetadata::ColumnWidth);
364         Объявляет — const float ColumnWidth = ColumnWidthString.Len() > 0 ? FCString::Atof(*ColumnWidthString) : 100.0f;
365         Вызывает Column->SetWidth(ColumnWidth)
367         Объявляет — const FString& SortModeString = PropertyInfo.Property->GetMetaData(StatsViewerMetadata::SortMode);
368         Если (SortModeString.Len() > 0)
370           Объявляет — EColumnSortMode::Type SortType = SortModeString == TEXT("Ascending") ? EColumnSortMode::Ascending : EColumnSortMode::Descending;
371           Вызывает PropertyTable->SortByColumn(Column, SortType, EColumnSortPriority::Primary)
375       Вызывает Column->SetFrozen(true)
381     Если (FilterText.Len() > 0)
383       Объявляет — TArray< TSharedRef< IPropertyTableRow > >& Rows = PropertyTable->GetRows();
384       Цикл — for( int32 RowIndex = 0; RowIndex < Rows.Num(); RowIndex++ )
386         Объявляет — bool bFoundMatchingCell = false;
388         Объявляет — int32 ColumnIndex = 0;
389         Цикл — for( TSharedPtr< IPropertyTableCell > Cell = PropertyTable->GetFirstCellInRow(Rows[RowIndex]); Cell.IsValid(); Cell = PropertyTable->GetNextCellInRow(Cell.ToSharedRef()), ColumnIndex++ )
391           Если ( CurrentFilterIndex == ColumnIndex )
393             Объявляет — FString String = GetCellString( Cell );
395             Если ( String.Contains(FilterText) )
397               Записывает в bFoundMatchingCell значение true
399             Выходит из ближайшего цикла или switch — break;
403         Если ( !bFoundMatchingCell )
405           Вызывает CurrentObjects.Remove( Rows[RowIndex]->GetDataSource()->AsUObject() )
411     Вызывает CurrentStats->GenerateTotals( CurrentObjects, CustomColumn->TotalsMap )
418     Вызывает PropertyTable->SetObjects( CurrentObjects )
420     Вызывает PropertyTable->RequestRefresh()
423   Записывает в bNeedsRefresh значение false
424   Записывает в bNeedsRefreshForFilterChange значение false
```

<a id="sym-1104828"></a>

## SStatsViewer::Refresh

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 428 · function

```
void SStatsViewer::Refresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 428–431

```
430 Записывает в bNeedsRefresh значение true
```

<a id="sym-1104829"></a>

## SStatsViewer::GetPropertyTable

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 433 · function

```
TSharedPtr<IPropertyTable> SStatsViewer::GetPropertyTable()
```

AST · строки 433–436

```
435 Возвращает PropertyTable
```

<a id="sym-1104830"></a>

## SStatsViewer::OnRefreshClicked

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 438 · function

```
FReply SStatsViewer::OnRefreshClicked()
```

AST · строки 438–443

```
440 Вызывает Refresh()
442 Возвращает FReply::Handled()
```

<a id="sym-1104831"></a>

## SStatsViewer::OnExportClicked

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 445 · function

```
FReply SStatsViewer::OnExportClicked()
```

AST · строки 445–582

```
447 Если ( !CurrentStats.IsValid() || CurrentObjects.Num() == 0 )
449   Возвращает FReply::Handled()
453 Объявляет — FText Message;
454 Объявляет — bool bSuccessful = false;
457 Объявляет — FString CSVFilename = FPaths::ProjectLogDir();
458 Обновляет CSVFilename операцией /= с CurrentStats->GetName().ToString()
459 Обновляет CSVFilename операцией /= с GWorld->GetOutermost()->GetName()
460 Обновляет CSVFilename операцией /= с FString::Printf( TEXT("%s-%i-%s.csv"), FApp::GetProjectName(), FEngineVersion::Current().GetChangelist(), *FDateTime::Now().ToString() )
467 Объявляет — FArchive* CSVFile = IFileManager::Get().CreateFileWriter( *CSVFilename );
468 Если ( CSVFile )
470   Объявляет — const FString Delimiter = TEXT(",");
474   Объявляет — FString HeaderRow;
475   Объявляет — const TArray< TSharedRef< IPropertyTableColumn > >& Columns = PropertyTable->GetColumns();
476   Цикл — for( int32 ColumnIndex = 0; ColumnIndex < Columns.Num(); ++ColumnIndex )
478     Объявляет — TSharedRef< IPropertyTableColumn > Column = Columns[ColumnIndex];
479     Если ( Columns[ColumnIndex]->GetDataSource()->IsValid() )
481       Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
482       Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
483       Объявляет — const TWeakFieldPtr< const FProperty > Property = PropertyInfo.Property;
484       Объявляет — FString Name = UEditorEngine::GetFriendlyName(Property.Get());
485       Вызывает Name.ReplaceInline( *Delimiter, TEXT(" ") )
486       Обновляет HeaderRow операцией += с Name + Delimiter
489   Обновляет HeaderRow операцией += с LINE_TERMINATOR
490   Вызывает CSVFile->Serialize( TCHAR_TO_ANSI( *HeaderRow ), HeaderRow.Len() )
495   Объявляет — FString Data;
496   Объявляет — TArray< TSharedRef< IPropertyTableRow > >& Rows = PropertyTable->GetRows();
497   Цикл — for( int32 RowIndex = 0; RowIndex < Rows.Num(); ++RowIndex )
499     Объявляет — TSharedRef< IPropertyTableRow > Row = Rows[RowIndex];
500     Цикл — for( TSharedPtr< IPropertyTableCell > Cell = PropertyTable->GetFirstCellInRow(Row); Cell.IsValid(); Cell = PropertyTable->GetNextCellInRow(Cell.ToSharedRef()) )
502       Объявляет — FString CellData = GetCellString( Cell , true );
503       Вызывает CellData.ReplaceInline( *Delimiter, TEXT(" ") )
504       Обновляет Data операцией += с CellData + Delimiter
506     Обновляет Data операцией += с LINE_TERMINATOR
508   Вызывает CSVFile->Serialize( TCHAR_TO_ANSI( *Data ), Data.Len() )
513   Объявляет — FString Total;
514   Объявляет — const TArray< TSharedRef< IPropertyTableColumn > >& Columns = PropertyTable->GetColumns();
515   Цикл — for( int32 ColumnIndex = 0; ColumnIndex < Columns.Num(); ++ColumnIndex )
517     Объявляет — TSharedRef< IPropertyTableColumn > Column = Columns[ColumnIndex];
518     Если ( Columns[ColumnIndex]->GetDataSource()->IsValid() )
520       Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
521       Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
522       Объявляет — const FString& ShowTotal = PropertyInfo.Property->GetMetaData(TEXT("ShowTotal"));
523       Если ( ShowTotal.Len() > 0 )
525         Объявляет — FText* TotalText = CustomColumn->TotalsMap.Find( PropertyInfo.Property->GetNameCPP() );
526         Если ( TotalText != NULL )
528           Объявляет — FString TotalString = TotalText->ToString();
529           Вызывает TotalString.ReplaceInline( *Delimiter, TEXT(" ") )
530           Обновляет Total операцией += с TotalString
535     Обновляет Total операцией += с Delimiter
537   Обновляет Total операцией += с LINE_TERMINATOR
538   Вызывает CSVFile->Serialize( TCHAR_TO_ANSI( *Total ), Total.Len() )
542   Вызывает CSVFile->Close()
543   Операция — delete CSVFile
544   Записывает в CSVFile значение NULL
546   Записывает в Message значение LOCTEXT("ExportMessage", "Wrote statistics to file")
547   Записывает в bSuccessful значение true
549 Иначе
551   Записывает в Message значение LOCTEXT("ExportErrorMessage", "Could not write statistics to file")
552   Записывает в bSuccessful значение false
555 Операция — struct Local { static void NavigateToExportedFile( FString InCSVFilename, bool bInSuccessful ) { InCSVFilename = FPaths::ConvertRelativePathToFull(InCSVFilename); if (bInSuccessful) { FPlatformProcess::LaunchFileInDefaultExternalApplication(*InCSVFilename); } else { FPlatformProcess::ExploreFolder(*FPaths::GetPath(InCSVFilename)); } } }
571 Объявляет — FNotificationInfo Info(Message);
572 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic(&Local::NavigateToExportedFile, CSVFilename, false)
573 Записывает в Info.HyperlinkText значение FText::FromString( CSVFilename )
574 Записывает в Info.bUseLargeFont значение false
575 Записывает в Info.bFireAndForget значение true
576 Записывает в Info.ExpireDuration значение 8.0f
577 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
579 Вызывает UE_LOGF( LogStatsViewer, Log, "%ls %ls", *Message.ToString(), *CSVFilename )
581 Возвращает FReply::Handled()
```

<a id="sym-1104832"></a>

## SStatsViewer::OnExportClicked::Local::NavigateToExportedFile

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 557 · function

```
void SStatsViewer::OnExportClicked::Local::NavigateToExportedFile(FString InCSVFilename,bool bInSuccessful)
```

AST · строки 557–568

```
559 Записывает в InCSVFilename значение FPaths::ConvertRelativePathToFull(InCSVFilename)
560 Если (bInSuccessful)
562   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*InCSVFilename)
564 Иначе
566   Вызывает FPlatformProcess::ExploreFolder(*FPaths::GetPath(InCSVFilename))
```

<a id="sym-1104833"></a>

## SStatsViewer::GetStatsPageManager

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 584 · function

```
FStatsPageManager & SStatsViewer::GetStatsPageManager() const
```

Границы Ctags · строки 584–588

```
587 Возвращает StatsPageManagerPtr.IsValid() ? *StatsPageManagerPtr : FStatsPageManager::Get()
```

<a id="sym-1104834"></a>

## SStatsViewer::GetObjectSetIndex

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 590 · function

```
int32 SStatsViewer::GetObjectSetIndex() const
```

AST · строки 590–593

```
592 Возвращает CurrentObjectSetIndex
```

<a id="sym-1104835"></a>

## SStatsViewer::SwitchAndFilterPage

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 595 · function

```
void SStatsViewer::SwitchAndFilterPage(int32 Page,const FString & FilterValue,const FString & FilterProperty)
```

AST · строки 595–633

```
597 Объявляет — FStatsPageManager& Manager = FStatsPageManager::Get();
598 Если (Page < Manager.NumPages())
600   Объявляет — TSharedRef<IStatsPage> StatsPage = FStatsPageManager::Get().GetPage(Page);
601   Вызывает SetDisplayedStats(StatsPage)
603   Объявляет — int32 FilterIndex = -1;
604   Если (FilterProperty.Len())
606     Объявляет — int32 ColumnIndex = 0;
607     Цикл — for (TFieldIterator<FProperty> PropertyIter( CurrentStats->GetEntryClass(), EFieldIteratorFlags::IncludeSuper ); PropertyIter; ++PropertyIter )
609       Объявляет — FProperty* Property = *PropertyIter;
610       Если ( Property->HasAnyPropertyFlags(CPF_AssetRegistrySearchable) )
612         Объявляет — FString FilterName = Property->GetDisplayNameText().ToString();
613         Если ( FilterName.Len() == 0 )
615           Записывает в FilterName значение UEditorEngine::GetFriendlyName(Property)
617         Если (FilterName == FilterProperty)
619           Записывает в FilterIndex значение ColumnIndex
620           Выходит из ближайшего цикла или switch — break;
622         Операция — ColumnIndex++
626   Если (FilterIndex >= 0)
628     Вызывает FilterTextBoxWidget->SetText(FText::FromString(FilterValue))
629     Вызывает SetSearchFilter(FilterIndex)
631   Вызывает Refresh()
```

<a id="sym-1104836"></a>

## SStatsViewer::OnFilterTextChanged

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 634 · function

```
void SStatsViewer::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 634–638

```
636 Записывает в FilterText значение InFilterText.ToString()
637 Записывает в SearchTextUpdateTimer значение StatsViewerConstants::SearchTextUpdateDelay
```

<a id="sym-1104837"></a>

## SStatsViewer::OnGetDisplayMenuLabel

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 640 · function

```
FText SStatsViewer::OnGetDisplayMenuLabel() const
```

AST · строки 640–648

```
642 Если ( CurrentStats.IsValid() )
644   Возвращает CurrentStats->GetDisplayName()
647 Возвращает LOCTEXT( "NoDisplayedStatistic", "Display" )
```

<a id="sym-1104838"></a>

## SStatsViewer::OnGetObjectSetMenuLabel

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 650 · function

```
FText SStatsViewer::OnGetObjectSetMenuLabel() const
```

AST · строки 650–658

```
652 Если ( CurrentStats.IsValid() )
654   Возвращает FText::FromString( CurrentStats->GetObjectSetName(CurrentObjectSetIndex) )
657 Возвращает LOCTEXT( "NoDisplayedObjectSet", "Objects" )
```

<a id="sym-1104839"></a>

## SStatsViewer::OnGetDisplayMenuContent

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 660 · function

```
TSharedRef<SWidget> SStatsViewer::OnGetDisplayMenuContent() const
```

AST · строки 660–683

```
662 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
663 Объявляет — FStatsPageManager& StatsPageManager = GetStatsPageManager();
665 Цикл — for( int32 PageIndex = 0; PageIndex < StatsPageManager.NumPages(); PageIndex++ )
667   Объявляет — TSharedRef<IStatsPage> StatsPage = StatsPageManager.GetPageByIndex( PageIndex );
668   Вызывает MenuBuilder.AddMenuEntry( StatsPage->GetDisplayName(), StatsPage->GetToolTip(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( const_cast<SStatsViewer*>(this), &SStatsViewer::SetDisplayedStats, StatsPage ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SStatsViewer::AreStatsDisplayed, StatsPage ) ), NAME_None, EUserInterfaceActionType::RadioButton )
682 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1104840"></a>

## SStatsViewer::OnGetObjectSetMenuContent

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 685 · function

```
TSharedRef<SWidget> SStatsViewer::OnGetObjectSetMenuContent() const
```

AST · строки 685–709

```
687 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
689 Если ( CurrentStats.IsValid() )
691   Цикл — for( int32 ObjectSetIndex = 0; ObjectSetIndex < CurrentStats->GetObjectSetCount(); ++ObjectSetIndex )
693     Вызывает MenuBuilder.AddMenuEntry( FText::FromString( CurrentStats->GetObjectSetName( ObjectSetIndex ) ), FText::FromString( CurrentStats->GetObjectSetToolTip( ObjectSetIndex ) ), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( const_cast<SStatsViewer*>(this), &SStatsViewer::SetObjectSet, ObjectSetIndex ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SStatsViewer::IsObjectSetSelected, ObjectSetIndex ) ), NAME_None, EUserInterfaceActionType::RadioButton )
708 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1104841"></a>

## SStatsViewer::OnGetFilterMenuContent

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 711 · function

```
TSharedRef<SWidget> SStatsViewer::OnGetFilterMenuContent() const
```

AST · строки 711–758

```
713 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
715 Если ( CurrentStats.IsValid() )
717   Объявляет — int32 ColumnIndex = 0;
718   Цикл — for (TFieldIterator<FProperty> PropertyIter( CurrentStats->GetEntryClass(), EFieldIteratorFlags::IncludeSuper ); PropertyIter; ++PropertyIter )
720     Объявляет — FProperty* Property = *PropertyIter;
721     Если ( Property->HasAnyPropertyFlags(CPF_AssetRegistrySearchable) )
723       Объявляет — FText FilterName = Property->GetDisplayNameText();
724       Если ( FilterName.IsEmpty() )
726         Записывает в FilterName значение FText::AsCultureInvariant(UEditorEngine::GetFriendlyName(Property))
729       Объявляет — FText FilterDesc = Property->GetToolTipText();
730       Если ( FilterDesc.IsEmpty() )
732         Записывает в FilterDesc значение FText::AsCultureInvariant(UEditorEngine::GetFriendlyName(Property))
735       Объявляет — FFormatNamedArguments Arguments;
736       Вызывает Arguments.Add(TEXT("FilterName"), FilterName)
737       Вызывает Arguments.Add(TEXT("FilterDesc"), FilterDesc)
739       Вызывает MenuBuilder.AddMenuEntry( FilterName, FText::Format( LOCTEXT( "FilterMenuEntry_Tooltip", "Search statistics by {FilterName}.\n{FilterDesc}" ), Arguments ), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( const_cast<SStatsViewer*>(this), &SStatsViewer::SetSearchFilter, ColumnIndex ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SStatsViewer::IsSearchFilterSelected, ColumnIndex ) ), NAME_None, EUserInterfaceActionType::RadioButton )
752       Операция — ++ColumnIndex
757 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1104842"></a>

## SStatsViewer::OnGetObjectSetsVisibility

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 760 · function

```
EVisibility SStatsViewer::OnGetObjectSetsVisibility() const
```

AST · строки 760–768

```
762 Если ( CurrentStats.IsValid() )
764   Возвращает CurrentStats->GetObjectSetCount() > 1 ? EVisibility::Visible : EVisibility::Collapsed
767 Возвращает CurrentStats.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1104843"></a>

## SStatsViewer::OnGetStatsVisibility

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 770 · function

```
EVisibility SStatsViewer::OnGetStatsVisibility() const
```

AST · строки 770–773

```
772 Возвращает CurrentStats.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1104844"></a>

## SStatsViewer::SetDisplayedStats

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 775 · function

```
void SStatsViewer::SetDisplayedStats(TSharedRef<IStatsPage> StatsPage)
```

AST · строки 775–824

```
777 Если ( CurrentStats.IsValid() )
779   Вызывает CurrentStats->OnHide()
782 Записывает в CurrentStats значение StatsPage
783 Вызывает GConfig->SetString(*StatsViewerConstants::ConfigSectionName, TEXT("DisplayedStatsPageName"), *StatsPage->GetName().ToString(), GEditorPerProjectIni)
784 Вызывает CurrentStats->OnShow( SharedThis(this) )
785 Записывает в CurrentObjectSetIndex значение CurrentStats->GetSelectedObjectSet()
786 Записывает в CurrentFilterIndex значение 0
787 Вызывает FilterTextBoxWidget->SetText( FText::FromString(TEXT("")) )
790 Объявляет — TSharedPtr<SWidget> CustomContentWidget = CurrentStats->GetCustomWidget( SharedThis(this) );
792 Если (CustomContentWidget.IsValid())
794   Вызывает CustomContent->SetContent( CustomContentWidget.ToSharedRef() )
795   Вызывает CustomContent->SetVisibility( EVisibility::Visible )
797 Иначе
799   Вызывает CustomContent->SetVisibility( EVisibility::Collapsed )
804 Объявляет — TSharedPtr<SWidget> CustomFilterWidget = CurrentStats->GetCustomFilter( SharedThis(this) );
806 Если (!CustomFilterWidget.IsValid())
808   Записывает в CustomFilterWidget значение SNew( SComboButton ) .Visibility( this, &SStatsViewer::OnGetObjectSetsVisibility ) .ContentPadding(3.f) .OnGetMenuContent( this, &SStatsViewer::OnGetObjectSetMenuContent ) .ButtonContent() [ SNew( STextBlock ) .Text( this, &SStatsViewer::OnGetObjectSetMenuLabel ) .ToolTipText( LOCTEXT( "DisplayedObjects_Tooltip", "Choose the objects whose statistics you want to display" ) ) ]
820 Вызывает CustomFilter->SetContent(CustomFilterWidget.ToSharedRef())
823 Вызывает Refresh()
```

<a id="sym-1104845"></a>

## SStatsViewer::AreStatsDisplayed

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 826 · function

```
bool SStatsViewer::AreStatsDisplayed(TSharedRef<IStatsPage> StatsPage) const
```

Результат определяет оператор == для левого операнда CurrentStats и правого операнда StatsPage.

AST · строки 826–829

```
828 Возвращает CurrentStats == StatsPage
```

<a id="sym-1104846"></a>

## SStatsViewer::OnGetFilterComboButtonLabel

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 831 · function

```
FText SStatsViewer::OnGetFilterComboButtonLabel() const
```

AST · строки 831–858

```
833 Если ( CurrentStats.IsValid() )
835   Объявляет — int32 ColumnIndex = 0;
836   Цикл — for (TFieldIterator<FProperty> PropertyIter( CurrentStats->GetEntryClass(), EFieldIteratorFlags::IncludeSuper ); PropertyIter; ++PropertyIter )
838     Если ( PropertyIter->HasAnyPropertyFlags(CPF_AssetRegistrySearchable) )
840       Если ( ColumnIndex == CurrentFilterIndex )
842         Объявляет — FString FilterName = PropertyIter->GetDisplayNameText().ToString();
843         Если ( FilterName.Len() == 0 )
845           Записывает в FilterName значение UEditorEngine::GetFriendlyName(*PropertyIter)
848         Объявляет — FFormatNamedArguments Arguments;
849         Вызывает Arguments.Add(TEXT("FilterName"), FText::FromString(FilterName))
850         Возвращает FText::Format( LOCTEXT( "FilterSelected", "Filter: {FilterName}" ), Arguments )
852       Операция — ++ColumnIndex
857 Возвращает LOCTEXT( "Filter", "Filter" )
```

<a id="sym-1104847"></a>

## SStatsViewer::SetObjectSet

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 860 · function

```
void SStatsViewer::SetObjectSet(int32 InSetIndex)
```

AST · строки 860–869

```
862 Записывает в CurrentObjectSetIndex значение InSetIndex
863 Если ( CurrentStats.IsValid() )
865   Вызывает CurrentStats->SetSelectedObjectSet( InSetIndex )
868 Вызывает Refresh()
```

<a id="sym-1104848"></a>

## SStatsViewer::IsObjectSetSelected

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 871 · function

```
bool SStatsViewer::IsObjectSetSelected(int32 InSetIndex) const
```

Результат определяет оператор == для левого операнда CurrentObjectSetIndex и правого операнда InSetIndex.

AST · строки 871–874

```
873 Возвращает CurrentObjectSetIndex == InSetIndex
```

<a id="sym-1104849"></a>

## SStatsViewer::SetSearchFilter

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 876 · function

```
void SStatsViewer::SetSearchFilter(int32 InFilterIndex)
```

AST · строки 876–881

```
878 Записывает в CurrentFilterIndex значение InFilterIndex
880 Записывает в bNeedsRefreshForFilterChange значение true
```

<a id="sym-1104850"></a>

## SStatsViewer::IsSearchFilterSelected

Source/Editor/StatsViewer/Private/SStatsViewer.cpp, строка 883 · function

```
bool SStatsViewer::IsSearchFilterSelected(int32 InFilterIndex) const
```

Результат определяет оператор == для левого операнда CurrentFilterIndex и правого операнда InFilterIndex.

AST · строки 883–886

```
885 Возвращает CurrentFilterIndex == InFilterIndex
```

<a id="sym-1104851"></a>

## SStatsViewer::SLATE_BEGIN_ARGS

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 23 · function

```
SStatsViewer::SLATE_BEGIN_ARGS(SStatsViewer)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1104852"></a>

## SStatsViewer::SLATE_ARGUMENT

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 24 · prototype

```
SStatsViewer::SLATE_ARGUMENT(TSharedPtr<FStatsPageManager>,StatsPageManager)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1104853"></a>

## SStatsViewer::SStatsViewer

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 35 · prototype

```
SStatsViewer::SStatsViewer()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104824)

Комментарий исходника

```
SStatsViewer constructor
```

<a id="sym-1104854"></a>

## SStatsViewer::~SStatsViewer

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 38 · prototype

```
SStatsViewer::~SStatsViewer()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104825)

Комментарий исходника

```
SStatsViewer destructor
```

<a id="sym-1104855"></a>

## SStatsViewer::Tick

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 41 · prototype

```
void SStatsViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104827)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1104856"></a>

## SStatsViewer::Refresh

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 44 · prototype

```
void SStatsViewer::Refresh()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104828)

Комментарий исходника

```
Begin IStatsViewer interface
```

<a id="sym-1104857"></a>

## SStatsViewer::GetPropertyTable

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 45 · prototype

```
TSharedPtr<class IPropertyTable> SStatsViewer::GetPropertyTable()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104829)

<a id="sym-1104858"></a>

## SStatsViewer::GetObjectSetIndex

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 46 · prototype

```
int32 SStatsViewer::GetObjectSetIndex() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104834)

<a id="sym-1104859"></a>

## SStatsViewer::SwitchAndFilterPage

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 47 · prototype

```
void SStatsViewer::SwitchAndFilterPage(int32 Page,const FString & FilterValue,const FString & FilterProperty)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104835)

<a id="sym-1104860"></a>

## SStatsViewer::OnFilterTextChanged

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 57 · prototype

```
void SStatsViewer::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104836)

Комментарий исходника

```
Called by the editable text control when the filter text is changed by the user

@param	InFilterText	The new text
```

<a id="sym-1104861"></a>

## SStatsViewer::OnFilterTextCommitted

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 64 · prototype

```
void SStatsViewer::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitInfo)
```

Комментарий исходника

```
Called by the editable text control when a user presses enter or commits their text change 
@param	InFilterText	The new text
@param	CommitInfo		The type of commit
```

<a id="sym-1104862"></a>

## SStatsViewer::OnGetDisplayMenuLabel

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 67 · prototype

```
FText SStatsViewer::OnGetDisplayMenuLabel() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104837)

Комментарий исходника

```
Generate label for the display combobox
```

<a id="sym-1104863"></a>

## SStatsViewer::OnGetObjectSetMenuLabel

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 70 · prototype

```
FText SStatsViewer::OnGetObjectSetMenuLabel() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104838)

Комментарий исходника

```
Generate label for the displayed objects combobox
```

<a id="sym-1104864"></a>

## SStatsViewer::OnGetDisplayMenuContent

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 73 · prototype

```
TSharedRef<SWidget> SStatsViewer::OnGetDisplayMenuContent() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104839)

Комментарий исходника

```
Build the menu for the display combobox
```

<a id="sym-1104865"></a>

## SStatsViewer::OnGetObjectSetMenuContent

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 76 · prototype

```
TSharedRef<SWidget> SStatsViewer::OnGetObjectSetMenuContent() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104840)

Комментарий исходника

```
Build the menu for the object set combobox
```

<a id="sym-1104866"></a>

## SStatsViewer::OnGetFilterMenuContent

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 79 · prototype

```
TSharedRef<SWidget> SStatsViewer::OnGetFilterMenuContent() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104841)

Комментарий исходника

```
Build the menu for the filter combobox
```

<a id="sym-1104867"></a>

## SStatsViewer::OnGetObjectSetsVisibility

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 82 · prototype

```
EVisibility SStatsViewer::OnGetObjectSetsVisibility() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104842)

Комментарий исходника

```
Check whether the object sets combo box is visible for the currently selected stats
```

<a id="sym-1104868"></a>

## SStatsViewer::OnGetStatsVisibility

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 85 · prototype

```
EVisibility SStatsViewer::OnGetStatsVisibility() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104843)

Комментарий исходника

```
Check whether the various UI elements are visible for the currently selected stats
```

<a id="sym-1104869"></a>

## SStatsViewer::SetDisplayedStats

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 91 · prototype

```
void SStatsViewer::SetDisplayedStats(TSharedRef<class IStatsPage> StatsPage)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104844)

Комментарий исходника

```
Set the displayed set of stats 
@param	StatsPage The stats page to set
```

<a id="sym-1104870"></a>

## SStatsViewer::AreStatsDisplayed

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 98 · prototype

```
bool SStatsViewer::AreStatsDisplayed(TSharedRef<class IStatsPage> StatsPage) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104845)

Комментарий исходника

```
Check if the displayed set of stats is currently visible
@param	StatsPage The stats page to set
@returns true if the page is currently visible
```

<a id="sym-1104871"></a>

## SStatsViewer::OnGetFilterComboButtonLabel

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 101 · prototype

```
FText SStatsViewer::OnGetFilterComboButtonLabel() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104846)

Комментарий исходника

```
Get the label for the filter combo button
```

<a id="sym-1104872"></a>

## SStatsViewer::SetObjectSet

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 107 · prototype

```
void SStatsViewer::SetObjectSet(int32 InSetIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104847)

Комментарий исходника

```
Set the currently displayed object set 
@param	InSetIndex	The index of the object set to display
```

<a id="sym-1104873"></a>

## SStatsViewer::IsObjectSetSelected

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 114 · prototype

```
bool SStatsViewer::IsObjectSetSelected(int32 InSetIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104848)

Комментарий исходника

```
Check whether the currently displayed object set matches the passed-in index
@param	InSetIndex	The index of the object set to check
@returns true if the displayed object set matches the passed in index
```

<a id="sym-1104874"></a>

## SStatsViewer::SetSearchFilter

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 120 · prototype

```
void SStatsViewer::SetSearchFilter(int32 InFilterIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104849)

Комментарий исходника

```
Set the currently selected search filter 
@param	InFilterIndex	The filter index to set
```

<a id="sym-1104875"></a>

## SStatsViewer::IsSearchFilterSelected

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 127 · prototype

```
bool SStatsViewer::IsSearchFilterSelected(int32 InFilterIndex) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104850)

Комментарий исходника

```
Check whether the currently displayed search filter matches the passed-in index
@param	InFilterIndex	The index of the search filter to check
@returns true if the displayed search filter matches the passed in index
```

<a id="sym-1104876"></a>

## SStatsViewer::OnRefreshClicked

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 130 · prototype

```
FReply SStatsViewer::OnRefreshClicked()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104830)

Комментарий исходника

```
We just clicked the refresh button
```

<a id="sym-1104877"></a>

## SStatsViewer::OnExportClicked

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 133 · prototype

```
FReply SStatsViewer::OnExportClicked()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104831)

Комментарий исходника

```
We just clicked the export button
```

<a id="sym-1104878"></a>

## SStatsViewer::GetStatsPageManager

Source/Editor/StatsViewer/Private/SStatsViewer.h, строка 136 · prototype

```
FStatsPageManager & SStatsViewer::GetStatsPageManager() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104833)

Комментарий исходника

```
Get a valid stats page manager
```

<a id="sym-1104879"></a>

## FNumericStatCellPresenter::FNumericStatCellPresenter

Source/Editor/StatsViewer/Private/StatsCustomColumn.cpp, строка 36 · function

```
FNumericStatCellPresenter::FNumericStatCellPresenter(const TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 36–39

```
38 Записывает в Text значение FStatsCustomColumn::GetPropertyAsText( PropertyHandle )
```

<a id="sym-1104880"></a>

## FNumericStatCellPresenter::~FNumericStatCellPresenter

Source/Editor/StatsViewer/Private/StatsCustomColumn.cpp, строка 41 · function

```
FNumericStatCellPresenter::~FNumericStatCellPresenter()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1104881"></a>

## FNumericStatCellPresenter::ConstructDisplayWidget

Source/Editor/StatsViewer/Private/StatsCustomColumn.cpp, строка 43 · function

```
TSharedRef<class SWidget> FNumericStatCellPresenter::ConstructDisplayWidget()
```

AST · строки 43–53

```
45 Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew( STextBlock ) .Text( Text ) ]
```

<a id="sym-1104882"></a>

## FStatsCustomColumn::Supports

Source/Editor/StatsViewer/Private/StatsCustomColumn.cpp, строка 56 · function

```
bool FStatsCustomColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

AST · строки 56–69

```
58 Если ( Column->GetDataSource()->IsValid() )
60   Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
61   Если ( PropertyPath->GetNumProperties() > 0 )
63     Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
64     Возвращает FStatsCustomColumn::SupportsProperty( PropertyInfo.Property.Get() )
68 Возвращает false
```

<a id="sym-1104883"></a>

## FStatsCustomColumn::CreateColumnLabel

Source/Editor/StatsViewer/Private/StatsCustomColumn.cpp, строка 71 · function

```
TSharedPtr<SWidget> FStatsCustomColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 71–106

```
73 Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
74 Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
75 Если ( PropertyInfo.Property.Get()->HasMetaData( "ShowTotal" ) )
77   Возвращает SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( Style ) ) .Text( Column->GetDisplayName() ) ] +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle(TEXT("BoldFont") ) ) .Text( this, &FStatsCustomColumn::GetTotalText, Column ) ]
94 Иначе
96   Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( Style ) ) .Text( Column->GetDisplayName() ) ]
```

<a id="sym-1104884"></a>

## FStatsCustomColumn::CreateCellPresenter

Source/Editor/StatsViewer/Private/StatsCustomColumn.cpp, строка 108 · function

```
TSharedPtr<IPropertyTableCellPresenter> FStatsCustomColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 108–117

```
110 Объявляет — TSharedPtr< IPropertyHandle > PropertyHandle = Cell->GetPropertyHandle();
111 Если ( PropertyHandle.IsValid() )
113   Возвращает MakeShareable( new FNumericStatCellPresenter( PropertyHandle ) )
116 Возвращает NULL
```

<a id="sym-1104885"></a>

## FStatsCustomColumn::GetTotalText

Source/Editor/StatsViewer/Private/StatsCustomColumn.cpp, строка 119 · function

```
FText FStatsCustomColumn::GetTotalText(TSharedRef<IPropertyTableColumn> Column) const
```

AST · строки 119–141

```
121 Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
122 Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
123 Объявляет — const FString PropertyName = PropertyInfo.Property->GetNameCPP();
124 Объявляет — const FText* TotalText = TotalsMap.Find( PropertyName );
126 Если ( TotalText != NULL )
128   Объявляет — FText OutText = *TotalText;
129   Если ( PropertyInfo.Property.Get()->HasMetaData("Unit") )
131     Объявляет — FFormatNamedArguments Args;
132     Вызывает Args.Add( TEXT("Value"), OutText )
133     Вызывает Args.Add( TEXT("Unit"), FText::FromString( PropertyInfo.Property.Get()->GetMetaData("Unit") ) )
134     Записывает в OutText значение FText::Format( NSLOCTEXT("Stats", "Value + Unit", "{Value} {Unit}"), Args )
137   Возвращает OutText
140 Возвращает FText::GetEmpty()
```

<a id="sym-1104886"></a>

## FStatsCustomColumn::SupportsProperty

Source/Editor/StatsViewer/Private/StatsCustomColumn.cpp, строка 143 · function

```
bool FStatsCustomColumn::SupportsProperty(const FProperty * Property)
```

AST · строки 143–156

```
145 Если ( Property->IsA( FFloatProperty::StaticClass() ) || Property->IsA( FIntProperty::StaticClass() ) )
147   Возвращает true
150 Если ( Property->IsA( FStructProperty::StaticClass() ) )
152   Возвращает ( CastField<const FStructProperty>(Property)->Struct->GetFName() == NAME_Vector2D )
155 Возвращает false
```

<a id="sym-1104887"></a>

## FStatsCustomColumn::GetPropertyAsText

Source/Editor/StatsViewer/Private/StatsCustomColumn.cpp, строка 158 · function

```
FText FStatsCustomColumn::GetPropertyAsText(const TSharedPtr<IPropertyHandle> PropertyHandle,bool bGetRawValue)
```

AST · строки 158–230

```
160 Объявляет — FText Text;
163 Объявляет — FNumberFormattingOptions RawFormattingOptions;
164 Объявляет — FNumberFormattingOptions *RFOPointer = nullptr;
166 Вызывает RawFormattingOptions.SetUseGrouping(false)
169 Если (bGetRawValue)
171   Записывает в RFOPointer значение &RawFormattingOptions
175 Если ( PropertyHandle->GetProperty()->IsA( FIntProperty::StaticClass() ) )
177   Объявляет — int32 IntValue = INT_MAX;
178   Вызывает PropertyHandle->GetValue( IntValue )
179   Если ( IntValue == INT_MAX )
181     Записывает в Text значение NSLOCTEXT("Stats", "UnknownIntegerValue", "?")
183   Иначе
185     Записывает в Text значение FText::AsNumber( IntValue, RFOPointer)
188 Иначе
188   Если ( PropertyHandle->GetProperty()->IsA( FFloatProperty::StaticClass() ) )
190     Объявляет — float FloatValue = FLT_MAX;
191     Вызывает PropertyHandle->GetValue( FloatValue )
192     Если ( FloatValue == FLT_MAX )
194       Записывает в Text значение NSLOCTEXT("Stats", "UnknownFloatValue", "?")
196     Иначе
198       Записывает в Text значение FText::AsNumber( FloatValue, RFOPointer)
201   Иначе
201     Если ( PropertyHandle->GetProperty()->IsA( FStructProperty::StaticClass() ) )
203       Если ( CastField<const FStructProperty>(PropertyHandle->GetProperty())->Struct->GetFName() == NAME_Vector2D )
205         Объявляет — FVector2D VectorValue(0.0f, 0.0f);
206         Вызывает PropertyHandle->GetValue( VectorValue )
207         Если ( VectorValue.X == FLT_MAX || VectorValue.Y == FLT_MAX )
209           Записывает в Text значение NSLOCTEXT("Stats", "UnknownVectorValue", "?")
211         Иначе
213           Объявляет — FFormatNamedArguments Args;
214           Вызывает Args.Add( TEXT("VectorX"), VectorValue.X )
215           Вызывает Args.Add( TEXT("VectorY"), VectorValue.Y )
216           Записывает в Text значение FText::Format( NSLOCTEXT("Stats", "VectorValue", "{VectorX}x{VectorY}"), Args )
221 Если (PropertyHandle->GetProperty()->HasMetaData("Unit") && !bGetRawValue)
223   Объявляет — FFormatNamedArguments Args;
224   Вызывает Args.Add( TEXT("Value"), Text )
225   Вызывает Args.Add( TEXT("Unit"), FText::FromString( PropertyHandle->GetProperty()->GetMetaData("Unit") ) )
226   Записывает в Text значение FText::Format( NSLOCTEXT("Stats", "Value + Unit", "{Value} {Unit}"), Args )
229 Возвращает Text
```

<a id="sym-1104888"></a>

## FStatsCustomColumn::Supports

Source/Editor/StatsViewer/Private/StatsCustomColumn.h, строка 32 · prototype

```
bool FStatsCustomColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104882)

Комментарий исходника

```
Begin IPropertyTableCustomColumn interface
```

<a id="sym-1104889"></a>

## FStatsCustomColumn::CreateColumnLabel

Source/Editor/StatsViewer/Private/StatsCustomColumn.h, строка 33 · prototype

```
TSharedPtr<SWidget> FStatsCustomColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104883)

<a id="sym-1104890"></a>

## FStatsCustomColumn::CreateCellPresenter

Source/Editor/StatsViewer/Private/StatsCustomColumn.h, строка 34 · prototype

```
TSharedPtr<IPropertyTableCellPresenter> FStatsCustomColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104884)

<a id="sym-1104891"></a>

## FStatsCustomColumn::SupportsProperty

Source/Editor/StatsViewer/Private/StatsCustomColumn.h, строка 42 · prototype

```
bool FStatsCustomColumn::SupportsProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104886)

Комментарий исходника

```
Helper function to check if we can support displaying this property 
@param	Property	The property to check
@returns true if this property is supported for display by this column type
```

<a id="sym-1104892"></a>

## FStatsCustomColumn::GetPropertyAsText

Source/Editor/StatsViewer/Private/StatsCustomColumn.h, строка 49 · prototype

```
FText FStatsCustomColumn::GetPropertyAsText(const TSharedPtr<IPropertyHandle> PropertyHandle,bool bGetRawValue=false)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104887)

Комментарий исходника

```
Helper function to get the text we would display for this property 
@param	PropertyHandle	The property handle to retrieve the text from
returns a string representation of the properties data, or an empty string if the property is unsupported
```

<a id="sym-1104893"></a>

## FStatsCustomColumn::GetTotalText

Source/Editor/StatsViewer/Private/StatsCustomColumn.h, строка 62 · prototype

```
FText FStatsCustomColumn::GetTotalText(TSharedRef<IPropertyTableColumn> Column) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104885)

Комментарий исходника

```
Delegate to display the total text 
@param	Column	The column to get the total text for
```

<a id="sym-1104894"></a>

## UCookerStats::UCookerStats

Source/Editor/StatsViewer/Private/StatsEntries/CookerStats.cpp, строка 8 · function

```
UCookerStats::UCookerStats(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–10

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1104895"></a>

## ULightingBuildInfo::ULightingBuildInfo

Source/Editor/StatsViewer/Private/StatsEntries/LightingBuildInfo.cpp, строка 12 · function

```
ULightingBuildInfo::ULightingBuildInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1104896"></a>

## ULightingBuildInfo::Set

Source/Editor/StatsViewer/Private/StatsEntries/LightingBuildInfo.cpp, строка 17 · function

```
void ULightingBuildInfo::Set(TWeakObjectPtr<UObject> InObject,double InLightingTime,float InUnmappedTexelsPercentage,int32 InUnmappedTexelsMemory,int32 InTotalTexelMemory)
```

AST · строки 17–26

```
19 Записывает в Object значение InObject
20 Записывает в LightingTime значение (float)InLightingTime
21 Записывает в UnmappedTexelsPercentage значение InUnmappedTexelsPercentage
22 Записывает в UnmappedTexelsMemory значение (float)InUnmappedTexelsMemory / 1024.0f
23 Записывает в TotalTexelMemory значение (float)InTotalTexelMemory / 1024.0f
25 Вызывает UpdateNames()
```

<a id="sym-1104897"></a>

## ULightingBuildInfo::UpdateNames

Source/Editor/StatsViewer/Private/StatsEntries/LightingBuildInfo.cpp, строка 28 · function

```
void ULightingBuildInfo::UpdateNames()
```

AST · строки 28–54

```
30 Если ( Object.IsValid() )
32   Объявляет — AActor* Actor = Cast<AActor>(Object.Get());
33   Объявляет — ULightmappedSurfaceCollection* SurfaceCollection = Cast<ULightmappedSurfaceCollection>(Object.Get());
35   Если (SurfaceCollection && SurfaceCollection->SourceModel)
37     Записывает в LevelName значение SurfaceCollection->SourceModel->GetOutermost()->GetName()
39   Иначе
39     Если (Actor)
41       Записывает в LevelName значение Actor->GetLevel()->GetOutermost()->GetName()
43     Иначе
45       Записывает в LevelName значение Object->GetOutermost()->GetName()
48   Объявляет — const int32 NameIndex = LevelName.Find( TEXT("/"), ESearchCase::CaseSensitive);
49   Если ( NameIndex != INDEX_NONE )
51     Вызывает LevelName.RightChopInline( NameIndex + 1, EAllowShrinking::No )
```

<a id="sym-1104898"></a>

## UPrimitiveStats::UPrimitiveStats

Source/Editor/StatsViewer/Private/StatsEntries/PrimitiveStats.cpp, строка 10 · function

```
UPrimitiveStats::UPrimitiveStats(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1104899"></a>

## UPrimitiveStats::UpdateNames

Source/Editor/StatsViewer/Private/StatsEntries/PrimitiveStats.cpp, строка 15 · function

```
void UPrimitiveStats::UpdateNames()
```

AST · строки 15–21

```
17 Если ( Object.IsValid() )
19   Записывает в Type значение Object.Get()->GetClass()->GetName()
```

<a id="sym-1104900"></a>

## UShaderCookerStats::UShaderCookerStats

Source/Editor/StatsViewer/Private/StatsEntries/ShaderCookerStats.cpp, строка 7 · function

```
UShaderCookerStats::UShaderCookerStats(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
7 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1104901"></a>

## UStaticMeshLightingInfo::UStaticMeshLightingInfo

Source/Editor/StatsViewer/Private/StatsEntries/StaticMeshLightingInfo.cpp, строка 13 · function

```
UStaticMeshLightingInfo::UStaticMeshLightingInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1104902"></a>

## UStaticMeshLightingInfo::UpdateNames

Source/Editor/StatsViewer/Private/StatsEntries/StaticMeshLightingInfo.cpp, строка 18 · function

```
void UStaticMeshLightingInfo::UpdateNames()
```

AST · строки 18–47

```
20 Если ( LevelName.Len() == 0 || StaticMeshActor.IsValid() )
22   Объявляет — const AActor* Actor = StaticMeshActor.Get();
23   Если (Actor)
25     Записывает в LevelName значение Actor->GetLevel()->GetOutermost()->GetName()
27   Иначе
29     Записывает в LevelName значение TEXT("<None>")
32   Объявляет — const int32 NameIndex = LevelName.Find( TEXT("/"), ESearchCase::CaseSensitive);
33   Если ( NameIndex != INDEX_NONE )
35     Вызывает LevelName.RightChopInline( NameIndex + 1, EAllowShrinking::No )
39 Если ( bTextureMapping )
41   Записывает в TextureMapping значение LOCTEXT("LightingUsesTextureMapping", "Texture" ).ToString()
43 Иначе
45   Записывает в TextureMapping значение LOCTEXT("LightingUsesVertexMapping", "Vertex" ).ToString()
```

<a id="sym-1104903"></a>

## UTextureStats::UTextureStats

Source/Editor/StatsViewer/Private/StatsEntries/TextureStats.cpp, строка 11 · function

```
UTextureStats::UTextureStats(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
11 Инициализирует — : Super(ObjectInitializer), LastTimeRendered( FLT_MAX )
14 Пустое тело функции.
```

<a id="sym-1104904"></a>

## FStatsPageManager::Get

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 12 · function

```
FStatsPageManager & FStatsPageManager::Get()
```

Границы Ctags · строки 12–20

```
14 Объявляет — static FStatsPageManager* Instance = NULL;
15 Если ( Instance == NULL )
17   Записывает в Instance значение new FStatsPageManager
19 Возвращает *Instance
```

<a id="sym-1104905"></a>

## FStatsPageManager::RegisterPage

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 22 · function

```
void FStatsPageManager::RegisterPage(int32 PageId,TSharedRef<IStatsPage> InPage)
```

AST · строки 22–29

```
25 Вызывает check(GetPageIndex(PageId) == -1)
27 Вызывает StatsPages.Add( InPage )
28 Вызывает StatsPageIds.Add( PageId )
```

<a id="sym-1104906"></a>

## FStatsPageManager::RegisterPage

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 31 · function

```
void FStatsPageManager::RegisterPage(TSharedRef<class IStatsPage> InPage)
```

AST · строки 31–35

```
33 Вызывает StatsPages.Add(InPage)
34 Вызывает StatsPageIds.Add(PageIdNone)
```

<a id="sym-1104907"></a>

## FStatsPageManager::UnregisterPage

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 37 · function

```
void FStatsPageManager::UnregisterPage(TSharedRef<IStatsPage> InPage)
```

AST · строки 37–44

```
39 Объявляет — int PageIndex = GetPageIndex( InPage );
40 Вызывает check(PageIndex >= 0)
42 Вызывает StatsPages.RemoveAt(PageIndex)
43 Вызывает StatsPageIds.Remove(PageIndex)
```

<a id="sym-1104908"></a>

## FStatsPageManager::UnregisterAllPages

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 46 · function

```
void FStatsPageManager::UnregisterAllPages()
```

AST · строки 46–50

```
48 Вызывает StatsPages.Empty()
49 Вызывает StatsPageIds.Empty()
```

<a id="sym-1104909"></a>

## FStatsPageManager::NumPages

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 52 · function

```
int32 FStatsPageManager::NumPages() const
```

Возвращает результат StatsPages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает StatsPages.Num()
```

<a id="sym-1104910"></a>

## FStatsPageManager::GetPageByIndex

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 57 · function

```
TSharedRef<class IStatsPage> FStatsPageManager::GetPageByIndex(int32 InPageIndex)
```

AST · строки 57–61

```
59 Вызывает check(InPageIndex < StatsPages.Num())
60 Возвращает StatsPages[InPageIndex]
```

<a id="sym-1104911"></a>

## FStatsPageManager::GetPage

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 63 · function

```
TSharedRef<IStatsPage> FStatsPageManager::GetPage(int32 InPageId)
```

AST · строки 63–68

```
65 Объявляет — int PageIndex = GetPageIndex(InPageId);
66 Вызывает check(PageIndex >= 0)
67 Возвращает StatsPages[PageIndex]
```

<a id="sym-1104912"></a>

## FStatsPageManager::GetPage

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 70 · function

```
TSharedPtr<IStatsPage> FStatsPageManager::GetPage(const FName & InPageName)
```

AST · строки 70–82

```
72 Цикл — for( auto Iter = StatsPages.CreateIterator(); Iter; Iter++ )
74   Объявляет — TSharedRef<class IStatsPage> Page = *Iter;
75   Если (Page.Get().GetName() == InPageName)
77     Возвращает Page
81 Возвращает NULL
```

<a id="sym-1104913"></a>

## FStatsPageManager::GetPageIndex

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 84 · function

```
int FStatsPageManager::GetPageIndex(TSharedRef<IStatsPage> InPage) const
```

AST · строки 84–95

```
86 Цикл — for (int PageIndex = 0; PageIndex < StatsPages.Num(); ++PageIndex)
88   Если (InPage == StatsPages[PageIndex])
90     Возвращает PageIndex
94 Возвращает -1
```

<a id="sym-1104914"></a>

## FStatsPageManager::GetPageIndex

Source/Editor/StatsViewer/Private/StatsPageManager.cpp, строка 97 · function

```
int FStatsPageManager::GetPageIndex(int32 PageId) const
```

AST · строки 97–108

```
99 Цикл — for (int PageIndex = 0; PageIndex < StatsPages.Num(); ++PageIndex)
101   Если (PageId == StatsPageIds[PageIndex])
103     Возвращает PageIndex
107 Возвращает -1
```

<a id="sym-1104915"></a>

## FStatsPageManager::FStatsPageManager

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 19 · function

```
FStatsPageManager::FStatsPageManager(const FName & InName=NAME_None)
```

AST · строки 19–19

```
19 Инициализирует — : Name( InName )
19 Пустое тело функции.
```

<a id="sym-1104916"></a>

## FStatsPageManager::~FStatsPageManager

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 20 · prototype

```
FStatsPageManager::~FStatsPageManager()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1104917"></a>

## FStatsPageManager::Get

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 23 · prototype

```
FStatsPageManager & FStatsPageManager::Get()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104904)

Комментарий исходника

```
Gets the instance of this manager
```

<a id="sym-1104918"></a>

## FStatsPageManager::GetName

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 25 · function

```
const FName & FStatsPageManager::GetName() const
```

Границы Ctags · строки 25–25

```
25 Возвращает Name
```

<a id="sym-1104919"></a>

## FStatsPageManager::RegisterPage

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 32 · prototype

```
void FStatsPageManager::RegisterPage(int32 PageId,TSharedRef<class IStatsPage> InPage)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104905)

Комментарий исходника

```
Register a page with the manager 
@param	PageId	Use specific page id (must be unique)
@param	InPage	The page to register
```

<a id="sym-1104920"></a>

## FStatsPageManager::RegisterPage

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 38 · prototype

```
void FStatsPageManager::RegisterPage(TSharedRef<class IStatsPage> InPage)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104906)

Комментарий исходника

```
Register a page with the manager
@param	InPage	The page to register
```

<a id="sym-1104921"></a>

## FStatsPageManager::UnregisterPage

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 44 · prototype

```
void FStatsPageManager::UnregisterPage(TSharedRef<class IStatsPage> InPage)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104907)

Комментарий исходника

```
Unregister a page from the manager 
@param	InPage	The page to unregister
```

<a id="sym-1104922"></a>

## FStatsPageManager::UnregisterAllPages

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 47 · prototype

```
void FStatsPageManager::UnregisterAllPages()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104908)

Комментарий исходника

```
Unregister & delete all registered pages
```

<a id="sym-1104923"></a>

## FStatsPageManager::NumPages

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 50 · prototype

```
int32 FStatsPageManager::NumPages() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104909)

Комментарий исходника

```
Get the number of stats pages we have
```

<a id="sym-1104924"></a>

## FStatsPageManager::GetPageByIndex

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 53 · prototype

```
TSharedRef<class IStatsPage> FStatsPageManager::GetPageByIndex(int32 InPageIndex)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104910)

Комментарий исходника

```
Get the page at the specified index
```

<a id="sym-1104925"></a>

## FStatsPageManager::GetPage

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 56 · prototype

```
TSharedRef<class IStatsPage> FStatsPageManager::GetPage(int32 InPageId)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104911)

Комментарий исходника

```
Get page by its type
```

<a id="sym-1104926"></a>

## FStatsPageManager::GetPage

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 59 · prototype

```
TSharedPtr<class IStatsPage> FStatsPageManager::GetPage(const FName & InPageName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104912)

Комментарий исходника

```
Get the factory with the specified name
```

<a id="sym-1104927"></a>

## FStatsPageManager::GetPageIndex

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 62 · prototype

```
int FStatsPageManager::GetPageIndex(int32 PageId) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104914)

<a id="sym-1104928"></a>

## FStatsPageManager::GetPageIndex

Source/Editor/StatsViewer/Private/StatsPageManager.h, строка 63 · prototype

```
int FStatsPageManager::GetPageIndex(TSharedRef<IStatsPage> InPage) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104913)

<a id="sym-1104929"></a>

## FCookerStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 22 · function

```
FCookerStatsPage & FCookerStatsPage::Get()
```

Границы Ctags · строки 22–32

```
24 Объявляет — static FCookerStatsPage* Instance = nullptr;
26 Если (Instance == nullptr)
28   Записывает в Instance значение new FCookerStatsPage
31 Возвращает *Instance
```

<a id="sym-1104930"></a>

## FCookerStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 38 · function

```
void FCookerStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

AST · строки 38–103

```
41 Операция — class FPlatformDirectoryVisitor : public IPlatformFile::FDirectoryVisitor { public: FPlatformDirectoryVisitor( IAssetRegistry& InAssetRegistry, TArray<TWeakObjectPtr<UObject>>& InOutObjects, const FString& InPlatformName ) : AssetRegistry(InAssetRegistry) , OutObjects(InOutObjects) , PlatformName(InPlatformName) { } virtual bool Visit( const TCHAR* FilenameOrDirectory, bool bIsDirectory ) override { if (!bIsDirectory) { FString OriginalFileName = FString(FilenameOrDirectory).Replace(*(FPaths::ProjectSavedDir() / TEXT("Cooked") / PlatformName), *FPaths::RootDir()); if (OriginalFileName.EndsWith(TEXT(".uasset")) || OriginalFileName.EndsWith(TEXT(".umap"))) { UCookerStats* Entry = NewObject<UCookerStats>(); Entry->AddToRoot(); Entry->Path = FilenameOrDirectory; Entry->SizeAfter = (int32)IFileManager::Get().FileSize(FilenameOrDirectory) / 1024.0f; Entry->SizeBefore = FMath::Max(0.0f, (int32)IFileManager::Get().FileSize(*OriginalFileName) / 1024.0f); FString PackageName; if (FPackageName::TryConvertFilenameToLongPackageName(OriginalFileName, PackageName)) { TArray<FAssetData> Assets; AssetRegistry.GetAssetsByPackageName(FName(*PackageName), Assets); for (auto Asset : Assets) { Entry->Assets.Add(Asset.GetAsset()); } } OutObjects.Add(Entry); } } return true; } private: IAssetRegistry& AssetRegistry; TArray<TWeakObjectPtr<UObject>>& OutObjects; FString PlatformName; }
94 Если (SelectedPlatformName.IsEmpty())
96   Завершает вызов без значения
100 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
101 Объявляет — FPlatformDirectoryVisitor PlatformDirectoryVisitor(AssetRegistryModule.Get(), OutObjects, SelectedPlatformName);
102 Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectoryRecursively(*(FPaths::ProjectSavedDir() / TEXT("Cooked") / SelectedPlatformName), PlatformDirectoryVisitor)
```

<a id="sym-1104931"></a>

## FCookerStatsPage::Generate::FPlatformDirectoryVisitor::FPlatformDirectoryVisitor

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 46 · function

```
FCookerStatsPage::Generate::FPlatformDirectoryVisitor::FPlatformDirectoryVisitor(IAssetRegistry & InAssetRegistry,TArray<TWeakObjectPtr<UObject>> & InOutObjects,const FString & InPlatformName)
```

AST · строки 46–50

```
47 Инициализирует — : AssetRegistry(InAssetRegistry) , OutObjects(InOutObjects) , PlatformName(InPlatformName)
50 Пустое тело функции.
```

<a id="sym-1104932"></a>

## FCookerStatsPage::Generate::FPlatformDirectoryVisitor::Visit

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 52 · function

```
bool FCookerStatsPage::Generate::FPlatformDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 52–84

```
54 Если (!bIsDirectory)
56   Объявляет — FString OriginalFileName = FString(FilenameOrDirectory).Replace(*(FPaths::ProjectSavedDir() / TEXT("Cooked") / PlatformName), *FPaths::RootDir());
58   Если (OriginalFileName.EndsWith(TEXT(".uasset")) || OriginalFileName.EndsWith(TEXT(".umap")))
60     Объявляет — UCookerStats* Entry = NewObject<UCookerStats>();
61     Вызывает Entry->AddToRoot()
62     Записывает в Entry->Path значение FilenameOrDirectory
63     Записывает в Entry->SizeAfter значение (int32)IFileManager::Get().FileSize(FilenameOrDirectory) / 1024.0f
64     Записывает в Entry->SizeBefore значение FMath::Max(0.0f, (int32)IFileManager::Get().FileSize(*OriginalFileName) / 1024.0f)
66     Объявляет — FString PackageName;
68     Если (FPackageName::TryConvertFilenameToLongPackageName(OriginalFileName, PackageName))
70       Объявляет — TArray<FAssetData> Assets;
71       Вызывает AssetRegistry.GetAssetsByPackageName(FName(*PackageName), Assets)
73       Перебор — for (auto Asset : Assets)
75         Вызывает Entry->Assets.Add(Asset.GetAsset())
79     Вызывает OutObjects.Add(Entry)
83 Возвращает true
```

<a id="sym-1104933"></a>

## FCookerStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 106 · function

```
void FCookerStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

AST · строки 106–126

```
108 Если (InObjects.Num() == 0)
110   Завершает вызов без значения
113 Объявляет — UCookerStats* TotalEntry = NewObject<UCookerStats>();
115 Цикл — for (auto It = InObjects.CreateConstIterator(); It; ++It)
117   Объявляет — UCookerStats* StatsEntry = Cast<UCookerStats>(It->Get());
119   Обновляет TotalEntry->SizeBefore операцией += с StatsEntry->SizeBefore
120   Обновляет TotalEntry->SizeAfter операцией += с StatsEntry->SizeAfter
123 Вызывает OutTotals.Add(TEXT("SizeBefore"), FText::AsNumber(TotalEntry->SizeBefore))
124 Вызывает OutTotals.Add(TEXT("SizeAfter"), FText::AsNumber(TotalEntry->SizeAfter))
```

<a id="sym-1104934"></a>

## FCookerStatsPage::GetCustomFilter

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 129 · function

```
TSharedPtr<SWidget> FCookerStatsPage::GetCustomFilter(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 129–141

```
131 Возвращает SNew(SComboButton) .ContentPadding(2.0f) .Visibility_Raw(this, &FCookerStatsPage::HandleFilterComboButtonVisibility) .OnGetMenuContent_Raw(this, &FCookerStatsPage::HandleFilterComboButtonGetMenuContent) .ButtonContent() [ SNew(STextBlock) .Text_Raw(this, &FCookerStatsPage::HandleFilterComboButtonText) .ToolTipText(LOCTEXT("FilterColumnToUse_Tooltip", "Choose the target platform to filter when searching")) ]
```

<a id="sym-1104935"></a>

## FCookerStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 144 · function

```
void FCookerStatsPage::OnShow(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

AST · строки 144–147

```
145 Пустое тело функции.
```

<a id="sym-1104936"></a>

## FCookerStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 150 · function

```
void FCookerStatsPage::OnHide()
```

AST · строки 150–153

```
151 Пустое тело функции.
```

<a id="sym-1104937"></a>

## FCookerStatsPage::HandleFilterComboButtonGetMenuContent

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 159 · function

```
TSharedRef<SWidget> FCookerStatsPage::HandleFilterComboButtonGetMenuContent() const
```

AST · строки 159–210

```
162 Операция — class FCookedDirectoryVisitor : public IPlatformFile::FDirectoryVisitor { public: FCookedDirectoryVisitor( const FCookerStatsPage& InCookerStatsPage, FMenuBuilder& InMenuBuilder ) : CookerStatsPage(InCookerStatsPage) , MenuBuilder(InMenuBuilder) { } virtual bool Visit( const TCHAR* FilenameOrDirectory, bool bIsDirectory ) override { if (bIsDirectory) { FString PlatformName = FPaths::GetBaseFilename(FilenameOrDirectory); MenuBuilder.AddMenuEntry( FText::FromString(PlatformName), FText::FromString(PlatformName), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(const_cast<FCookerStatsPage*>(&CookerStatsPage), &FCookerStatsPage::HandleFilterMenuEntryExecute, PlatformName), FCanExecuteAction(), FIsActionChecked::CreateRaw(&CookerStatsPage, &FCookerStatsPage::HandleFilterMenuEntryIsChecked, PlatformName) ), NAME_None, EUserInterfaceActionType::RadioButton ); } return true; } private: const FCookerStatsPage& CookerStatsPage; FMenuBuilder& MenuBuilder; }
203 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
205 Объявляет — FCookedDirectoryVisitor CookedDirectoryVisitor(*this, MenuBuilder);
206 Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectory(*(FPaths::ProjectSavedDir() / TEXT("Cooked")), CookedDirectoryVisitor)
209 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1104938"></a>

## FCookerStatsPage::HandleFilterComboButtonGetMenuContent::FCookedDirectoryVisitor::FCookedDirectoryVisitor

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 167 · function

```
FCookerStatsPage::HandleFilterComboButtonGetMenuContent::FCookedDirectoryVisitor::FCookedDirectoryVisitor(const FCookerStatsPage & InCookerStatsPage,FMenuBuilder & InMenuBuilder)
```

AST · строки 167–170

```
168 Инициализирует — : CookerStatsPage(InCookerStatsPage) , MenuBuilder(InMenuBuilder)
170 Пустое тело функции.
```

<a id="sym-1104939"></a>

## FCookerStatsPage::HandleFilterComboButtonGetMenuContent::FCookedDirectoryVisitor::Visit

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 172 · function

```
bool FCookerStatsPage::HandleFilterComboButtonGetMenuContent::FCookedDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 172–193

```
174 Если (bIsDirectory)
176   Объявляет — FString PlatformName = FPaths::GetBaseFilename(FilenameOrDirectory);
178   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(PlatformName), FText::FromString(PlatformName), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(const_cast<FCookerStatsPage*>(&CookerStatsPage), &FCookerStatsPage::HandleFilterMenuEntryExecute, PlatformName), FCanExecuteAction(), FIsActionChecked::CreateRaw(&CookerStatsPage, &FCookerStatsPage::HandleFilterMenuEntryIsChecked, PlatformName) ), NAME_None, EUserInterfaceActionType::RadioButton )
192 Возвращает true
```

<a id="sym-1104940"></a>

## FCookerStatsPage::HandleFilterComboButtonText

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 213 · function

```
FText FCookerStatsPage::HandleFilterComboButtonText() const
```

AST · строки 213–221

```
215 Если (SelectedPlatformName.IsEmpty())
217   Возвращает LOCTEXT("SelectPlatformLabel", "Select platform...")
220 Возвращает FText::FromString(SelectedPlatformName)
```

<a id="sym-1104941"></a>

## FCookerStatsPage::HandleFilterComboButtonVisibility

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 224 · function

```
EVisibility FCookerStatsPage::HandleFilterComboButtonVisibility() const
```

AST · строки 224–227

```
226 Возвращает EVisibility::Visible
```

<a id="sym-1104942"></a>

## FCookerStatsPage::HandleFilterMenuEntryExecute

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 230 · function

```
void FCookerStatsPage::HandleFilterMenuEntryExecute(FString PlatformName)
```

AST · строки 230–235

```
232 Записывает в SelectedPlatformName значение PlatformName
234 Вызывает Refresh()
```

<a id="sym-1104943"></a>

## FCookerStatsPage::HandleFilterMenuEntryIsChecked

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.cpp, строка 238 · function

```
bool FCookerStatsPage::HandleFilterMenuEntryIsChecked(FString PlatformName) const
```

AST · строки 238–241

```
240 Возвращает (PlatformName == SelectedPlatformName)
```

<a id="sym-1104944"></a>

## FCookerStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 22 · prototype

```
FCookerStatsPage & FCookerStatsPage::Get()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104929)

Комментарий исходника

```
Singleton accessor.
```

<a id="sym-1104945"></a>

## FCookerStatsPage::~FCookerStatsPage

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 25 · prototype

```
FCookerStatsPage::~FCookerStatsPage()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1104946"></a>

## FCookerStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 31 · prototype

```
void FCookerStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104930)

<a id="sym-1104947"></a>

## FCookerStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 32 · prototype

```
void FCookerStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104933)

<a id="sym-1104948"></a>

## FCookerStatsPage::GetCustomFilter

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 33 · prototype

```
TSharedPtr<SWidget> FCookerStatsPage::GetCustomFilter(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104934)

<a id="sym-1104949"></a>

## FCookerStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 34 · prototype

```
void FCookerStatsPage::OnShow(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104935)

<a id="sym-1104950"></a>

## FCookerStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 35 · prototype

```
void FCookerStatsPage::OnHide()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104936)

<a id="sym-1104951"></a>

## FCookerStatsPage::HandleFilterComboButtonGetMenuContent

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 40 · prototype

```
TSharedRef<SWidget> FCookerStatsPage::HandleFilterComboButtonGetMenuContent() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104937)

Комментарий исходника

```
Callback for getting the filter combo button's menu content.
```

<a id="sym-1104952"></a>

## FCookerStatsPage::HandleFilterComboButtonText

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 43 · prototype

```
FText FCookerStatsPage::HandleFilterComboButtonText() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104940)

Комментарий исходника

```
Callback for getting the filter combo button's text label.
```

<a id="sym-1104953"></a>

## FCookerStatsPage::HandleFilterComboButtonVisibility

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 46 · prototype

```
EVisibility FCookerStatsPage::HandleFilterComboButtonVisibility() const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104941)

Комментарий исходника

```
Callback for getting the filter combo button's visibility.
```

<a id="sym-1104954"></a>

## FCookerStatsPage::HandleFilterMenuEntryExecute

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 49 · prototype

```
void FCookerStatsPage::HandleFilterMenuEntryExecute(FString PlatformName)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104942)

Комментарий исходника

```
Callback for executing a filter menu entry.
```

<a id="sym-1104955"></a>

## FCookerStatsPage::HandleFilterMenuEntryIsChecked

Source/Editor/StatsViewer/Private/StatsPages/CookerStatsPage.h, строка 52 · prototype

```
bool FCookerStatsPage::HandleFilterMenuEntryIsChecked(FString PlatformName) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104943)

Комментарий исходника

```
Callback for determining whether a filter menu entry should be marked checked.
```

<a id="sym-1104956"></a>

## FLightingBuildInfoStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.cpp, строка 7 · function

```
FLightingBuildInfoStatsPage & FLightingBuildInfoStatsPage::Get()
```

Границы Ctags · строки 7–15

```
9 Объявляет — static FLightingBuildInfoStatsPage* Instance = NULL;
10 Если ( Instance == NULL )
12   Записывает в Instance значение new FLightingBuildInfoStatsPage
14 Возвращает *Instance
```

<a id="sym-1104957"></a>

## FLightingBuildInfoStatsPage::Clear

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.cpp, строка 17 · function

```
void FLightingBuildInfoStatsPage::Clear()
```

AST · строки 17–29

```
19 Цикл — for( auto It = Entries.CreateIterator(); It; ++It )
21   Объявляет — TWeakObjectPtr<ULightingBuildInfo> Entry = *It;
22   Если (Entry.IsValid())
24     Вызывает Entry->RemoveFromRoot()
28 Вызывает Entries.Empty()
```

<a id="sym-1104958"></a>

## FLightingBuildInfoStatsPage::AddEntry

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.cpp, строка 31 · function

```
void FLightingBuildInfoStatsPage::AddEntry(UObject * InEntry)
```

AST · строки 31–39

```
33 Если ( InEntry->IsA( ULightingBuildInfo::StaticClass() ) )
35   Объявляет — ULightingBuildInfo* LightingBuildInfo = Cast<ULightingBuildInfo>(InEntry);
36   Вызывает LightingBuildInfo->AddToRoot()
37   Вызывает Entries.Add( LightingBuildInfo )
```

<a id="sym-1104959"></a>

## FLightingBuildInfoStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.cpp, строка 41 · function

```
void FLightingBuildInfoStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

AST · строки 41–56

```
43 Если (Entries.Num())
45   Цикл — for( auto It = Entries.CreateConstIterator(); It; ++It )
47     Объявляет — TWeakObjectPtr<ULightingBuildInfo> Entry = *It;
48     Если (Entry.IsValid())
50       Объявляет — ULightingBuildInfo* NewObject = DuplicateObject<ULightingBuildInfo>(Entry.Get(), Entry->GetOuter());
51       Вызывает NewObject->AddToRoot()
52       Вызывает OutObjects.Add( NewObject )
```

<a id="sym-1104960"></a>

## FLightingBuildInfoStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.cpp, строка 58 · function

```
void FLightingBuildInfoStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

AST · строки 58–77

```
60 Если (InObjects.Num())
62   Объявляет — ULightingBuildInfo* TotalEntry = NewObject<ULightingBuildInfo>();
63   Цикл — for( auto It = InObjects.CreateConstIterator(); It; ++It )
65     Объявляет — ULightingBuildInfo* Entry = Cast<ULightingBuildInfo>( It->Get() );
66     Обновляет TotalEntry->LightingTime операцией += с Entry->LightingTime
67     Обновляет TotalEntry->UnmappedTexelsPercentage операцией += с Entry->UnmappedTexelsPercentage
68     Обновляет TotalEntry->UnmappedTexelsMemory операцией += с Entry->UnmappedTexelsMemory
69     Обновляет TotalEntry->TotalTexelMemory операцией += с Entry->TotalTexelMemory
72   Вызывает OutTotals.Add( TEXT("LightingTime"), FText::AsNumber( TotalEntry->LightingTime ) )
73   Вызывает OutTotals.Add( TEXT("UnmappedTexelsPercentage"), FText::AsNumber( TotalEntry->UnmappedTexelsPercentage ) )
74   Вызывает OutTotals.Add( TEXT("UnmappedTexelsMemory"), FText::AsNumber( TotalEntry->UnmappedTexelsMemory ) )
75   Вызывает OutTotals.Add( TEXT("TotalTexelMemory"), FText::AsNumber( TotalEntry->TotalTexelMemory ) )
```

<a id="sym-1104961"></a>

## FLightingBuildInfoStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.h, строка 14 · prototype

```
FLightingBuildInfoStatsPage & FLightingBuildInfoStatsPage::Get()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104956)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1104962"></a>

## FLightingBuildInfoStatsPage::Clear

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.h, строка 17 · prototype

```
void FLightingBuildInfoStatsPage::Clear()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104957)

Комментарий исходника

```
Begin IStatsPage interface
```

<a id="sym-1104963"></a>

## FLightingBuildInfoStatsPage::AddEntry

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.h, строка 18 · prototype

```
void FLightingBuildInfoStatsPage::AddEntry(UObject * InEntry)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104958)

<a id="sym-1104964"></a>

## FLightingBuildInfoStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.h, строка 19 · prototype

```
void FLightingBuildInfoStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104959)

<a id="sym-1104965"></a>

## FLightingBuildInfoStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.h, строка 20 · prototype

```
void FLightingBuildInfoStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104960)

<a id="sym-1104966"></a>

## FLightingBuildInfoStatsPage::~FLightingBuildInfoStatsPage

Source/Editor/StatsViewer/Private/StatsPages/LightingBuildInfoStatsPage.h, строка 23 · prototype

```
FLightingBuildInfoStatsPage::~FLightingBuildInfoStatsPage()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1104967"></a>

## FPrimitiveStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 29 · function

```
FPrimitiveStatsPage & FPrimitiveStatsPage::Get()
```

Границы Ctags · строки 29–37

```
31 Объявляет — static FPrimitiveStatsPage* Instance = NULL;
32 Если ( Instance == NULL )
34   Записывает в Instance значение new FPrimitiveStatsPage
36 Возвращает *Instance
```

<a id="sym-1104968"></a>

## PrimitiveStatsGenerator::IsInVisibleLevel

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 46 · function

```
bool PrimitiveStatsGenerator::IsInVisibleLevel(UObject * InObject,UWorld * InWorld) const
```

AST · строки 46–62

```
48 Вызывает check( InObject )
49 Вызывает check( InWorld )
51 Объявляет — UObject* ObjectTopMostPackage = InObject->GetOutermostObject()->GetPackage();
53 Цикл — for( int32 LevelIndex=0; LevelIndex<InWorld->GetNumLevels(); LevelIndex++ )
55   Объявляет — ULevel* Level = InWorld->GetLevel(LevelIndex);
56   Если ( Level && Level->GetPackage() == ObjectTopMostPackage )
58     Возвращает true
61 Возвращает false
```

<a id="sym-1104969"></a>

## PrimitiveStatsGenerator::Add

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 65 · function

```
UPrimitiveStats * PrimitiveStatsGenerator::Add(UPrimitiveComponent * InPrimitiveComponent,EPrimitiveObjectSets InObjectSet,bool bAllowTransientWorld)
```

AST · строки 65–390

```
68 Если ( (!bAllowTransientWorld && InPrimitiveComponent->GetOutermost() == GetTransientPackage()) || InPrimitiveComponent->HasAnyFlags( RF_Transient ) )
70   Возвращает NULL
74 Если (InPrimitiveComponent->GetOuter() && InPrimitiveComponent->GetOuter()->IsTemplate())
76   Возвращает NULL
79 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InPrimitiveComponent);
80 Объявляет — UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(InPrimitiveComponent);
81 Объявляет — UModelComponent* ModelComponent = Cast<UModelComponent>(InPrimitiveComponent);
82 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InPrimitiveComponent);
83 Объявляет — ULandscapeComponent* LandscapeComponent = Cast<ULandscapeComponent>(InPrimitiveComponent);
84 Объявляет — UObject* Resource = NULL;
85 Объявляет — AActor* ActorOuter = Cast<AActor>(InPrimitiveComponent->GetOuter());
87 Объявляет — int32 VertexColorMem = 0;
88 Объявляет — int32 InstVertexColorMem = 0;
90 Объявляет — int32 LightsLMCount = 0;
91 Объявляет — int32 LightsOtherCount = 0;
92 Объявляет — bool bUsesOnlyUnlitMaterials = InPrimitiveComponent->UsesOnlyUnlitMaterials();
93 Объявляет — int32 NumHWInstances = InstancedStaticMeshComponent ? InstancedStaticMeshComponent->GetNumRenderInstances() : 1;
96 Если ( StaticMeshComponent )
98   Объявляет — UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh();
99   Записывает в Resource значение Mesh
102   Если ( Mesh && Mesh->GetRenderData())
105     Цикл — for( int32 LODIndex = 0; LODIndex < Mesh->GetRenderData()->LODResources.Num(); ++LODIndex )
107       Обновляет VertexColorMem операцией += с Mesh->GetRenderData()->LODResources[LODIndex].VertexBuffers.ColorVertexBuffer.GetAllocatedSize()
112   Цикл — for( int32 LODIndex = 0; LODIndex < StaticMeshComponent->LODData.Num(); ++LODIndex )
115     Объявляет — const FStaticMeshComponentLODInfo& LODInfo = StaticMeshComponent->LODData[ LODIndex ];
116     Если ( LODInfo.OverrideVertexColors )
118       Обновляет InstVertexColorMem операцией += с LODInfo.OverrideVertexColors->GetAllocatedSize()
122   Если ( !bUsesOnlyUnlitMaterials )
124     Если ( StaticMeshComponent->LODData.Num() > 0 )
126       Объявляет — FStaticMeshComponentLODInfo& ComponentLODInfo = StaticMeshComponent->LODData[0];
127       Объявляет — const FMeshMapBuildData* MeshMapBuildData = StaticMeshComponent->GetMeshMapBuildData(ComponentLODInfo);
128       Если ( MeshMapBuildData && MeshMapBuildData->LightMap )
130         Записывает в LightsLMCount значение MeshMapBuildData->LightMap->LightGuids.Num()
136 Иначе
136   Если ( ModelComponent )
139     Объявляет — ULevel* Level = CastChecked<ULevel>(ModelComponent->GetOuter());
140     Если ( Level->ModelComponents.Find( ModelComponent ) != INDEX_NONE )
142       Записывает в Resource значение ModelComponent->GetModel()
145       Если ( !bUsesOnlyUnlitMaterials )
147         Объявляет — const TIndirectArray<FModelElement> Elements = ModelComponent->GetElements();
148         Если ( Elements.Num() > 0 )
150           Объявляет — const FMeshMapBuildData* MeshMapBuildData = Elements[0].GetMeshMapBuildData();
151           Если ( MeshMapBuildData && MeshMapBuildData->LightMap )
153             Записывает в LightsLMCount значение MeshMapBuildData->LightMap->LightGuids.Num()
160   Иначе
160     Если ( SkeletalMeshComponent )
162       Объявляет — USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
163       Записывает в Resource значение Mesh
165       Если ( Mesh )
167         Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = Mesh->GetResourceForRendering();
168         Цикл — for( int32 LODIndex = 0; LODIndex < SkelMeshRenderData->LODRenderData.Num(); ++LODIndex )
170           Объявляет — const FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[ LODIndex ];
171           Обновляет VertexColorMem операцией += с LODData.StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize()
176     Иначе
176       Если (LandscapeComponent)
178         Записывает в Resource значение LandscapeComponent->GetLandscapeProxy()
179         Объявляет — const FMeshMapBuildData* MeshMapBuildData = LandscapeComponent->GetMeshMapBuildData();
181         Если (MeshMapBuildData && MeshMapBuildData->LightMap)
183           Записывает в LightsLMCount значение MeshMapBuildData->LightMap->LightGuids.Num()
187 Объявляет — UWorld* World = InPrimitiveComponent->GetWorld();
190 Объявляет — const bool bShouldSkip = ActorOuter == NULL || (ActorOuter != NULL && InObjectSet == PrimitiveObjectSets_SelectedObjects && ActorOuter->IsSelected() == false );
192 Если ( Resource && World != NULL // Require actor association for selection and to disregard mesh emitter components. The exception being model components. && (!bShouldSkip || (ModelComponent && InObjectSet != PrimitiveObjectSets_SelectedObjects ) ) // Only list primitives in visible levels && IsInVisibleLevel( InPrimitiveComponent, World ) // Don't list pending kill components. && IsValid(InPrimitiveComponent) )
202   Объявляет — const int32 RelevantLightCount = World->Scene->GetRelevantLightCount(InPrimitiveComponent);
205   Если ( !bUsesOnlyUnlitMaterials )
208     Записывает в LightsOtherCount значение RelevantLightCount >= LightsLMCount ? RelevantLightCount - LightsLMCount : 0
212   Объявляет — int32 LightMapWidth = 0;
213   Объявляет — int32 LightMapHeight = 0;
214   Вызывает InPrimitiveComponent->GetLightMapResolution( LightMapWidth, LightMapHeight )
215   Объявляет — int32 LMSMResolution = FMath::TruncToInt32(FMath::Sqrt( static_cast<float>(LightMapHeight * LightMapWidth) ));
216   Объявляет — int32 LightMapData = 0;
217   Объявляет — int32 LegacyShadowMapData = 0;
218   Вызывает InPrimitiveComponent->GetLightAndShadowMapMemoryUsage( LightMapData, LegacyShadowMapData )
221   Объявляет — UPrimitiveStats** StatsEntryPtr = ResourceToStatsMap.Find( Resource );
222   Если ( StatsEntryPtr )
224     Вызывает check(*StatsEntryPtr)
225     Объявляет — UPrimitiveStats* StatsEntry = *StatsEntryPtr;
228     Операция — StatsEntry->Count++
229     Обновляет StatsEntry->HWInstances операцией += с NumHWInstances
230     Вызывает StatsEntry->Actors.AddUnique(ActorOuter)
231     Записывает в StatsEntry->RadiusMin значение FMath::Min( StatsEntry->RadiusMin, InPrimitiveComponent->Bounds.SphereRadius )
232     Записывает в StatsEntry->RadiusMax значение FMath::Max( StatsEntry->RadiusMax, InPrimitiveComponent->Bounds.SphereRadius )
233     Обновляет StatsEntry->RadiusAvg операцией += с InPrimitiveComponent->Bounds.SphereRadius
234     Обновляет StatsEntry->LightsLM операцией += с LightsLMCount
235     Обновляет StatsEntry->LightsOther операцией += с LightsOtherCount
236     Обновляет StatsEntry->LightMapData операцией += с (float)LightMapData / 1024.0f
237     Обновляет StatsEntry->LMSMResolution операцией += с LMSMResolution
238     Вызывает StatsEntry->UpdateNames()
240     Если ( !ModelComponent && !LandscapeComponent )
243       Обновляет StatsEntry->InstSections операцией += с StatsEntry->Sections * NumHWInstances
244       Обновляет StatsEntry->InstTriangles операцией += с StatsEntry->Triangles * NumHWInstances
248     Если ( ModelComponent )
251       Операция — StatsEntry->Count--
253       Перебор — for (const auto& Element : ModelComponent->GetElements())
255         Обновляет StatsEntry->Triangles операцией += с Element.NumTriangles
256         Операция — StatsEntry->Sections++
259       Записывает в StatsEntry->InstSections значение StatsEntry->Sections
260       Записывает в StatsEntry->InstTriangles значение StatsEntry->Triangles
262     Иначе
262       Если ( StaticMeshComponent )
265         Обновляет StatsEntry->InstVertexColorMem операцией += с (float)InstVertexColorMem / 1024.0f
267       Иначе
267         Если (LandscapeComponent)
270           Операция — StatsEntry->Count--
273   Иначе
276     Объявляет — UPrimitiveStats* NewStatsEntry = NewObject<UPrimitiveStats>();
277     Вызывает NewStatsEntry->AddToRoot()
278     Записывает в NewStatsEntry->Object значение Resource
279     Вызывает NewStatsEntry->Actors.AddUnique(ActorOuter)
280     Записывает в NewStatsEntry->Count значение 1
281     Записывает в NewStatsEntry->HWInstances значение NumHWInstances
282     Записывает в NewStatsEntry->Triangles значение 0
283     Записывает в NewStatsEntry->InstTriangles значение 0
284     Записывает в NewStatsEntry->ResourceSize значение (float)(FArchiveCountMem(Resource).GetNum() + Resource->GetResourceSizeBytes(EResourceSizeMode::EstimatedTotal)) / 1024.0f
285     Записывает в NewStatsEntry->Sections значение 0
286     Записывает в NewStatsEntry->InstSections значение 0
287     Записывает в NewStatsEntry->RadiusMin значение InPrimitiveComponent->Bounds.SphereRadius
288     Записывает в NewStatsEntry->RadiusAvg значение InPrimitiveComponent->Bounds.SphereRadius
289     Записывает в NewStatsEntry->RadiusMax значение InPrimitiveComponent->Bounds.SphereRadius
290     Записывает в NewStatsEntry->LightsLM значение LightsLMCount
291     Записывает в NewStatsEntry->LightsOther значение (float)LightsOtherCount
292     Записывает в NewStatsEntry->LightMapData значение (float)LightMapData / 1024.0f
293     Записывает в NewStatsEntry->LMSMResolution значение (float)LMSMResolution
294     Записывает в NewStatsEntry->VertexColorMem значение (float)VertexColorMem / 1024.0f
295     Записывает в NewStatsEntry->InstVertexColorMem значение (float)InstVertexColorMem / 1024.0f
296     Вызывает NewStatsEntry->UpdateNames()
301     Если ( StaticMeshComponent )
303       Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
304       Если ( StaticMesh && StaticMesh->GetRenderData())
306         Цикл — for( int32 SectionIndex=0; SectionIndex<StaticMesh->GetRenderData()->LODResources[0].Sections.Num(); SectionIndex++ )
308           Объявляет — const FStaticMeshSection& StaticMeshSection = StaticMesh->GetRenderData()->LODResources[0].Sections[SectionIndex];
309           Обновляет NewStatsEntry->Triangles операцией += с StaticMeshSection.NumTriangles
310           Операция — NewStatsEntry->Sections++
315     Иначе
315       Если ( ModelComponent )
317         Объявляет — TIndirectArray<FModelElement> Elements = ModelComponent->GetElements();
318         Цикл — for( int32 ElementIndex=0; ElementIndex<Elements.Num(); ElementIndex++ )
320           Объявляет — const FModelElement& Element = Elements[ElementIndex];
321           Обновляет NewStatsEntry->Triangles операцией += с Element.NumTriangles
322           Операция — NewStatsEntry->Sections++
327       Иначе
327         Если ( SkeletalMeshComponent )
329           Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
330           Если ( SkeletalMesh )
332             Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = SkeletalMesh->GetResourceForRendering();
333             Если (SkelMeshRenderData->LODRenderData.Num())
335               Объявляет — const FSkeletalMeshLODRenderData& BaseLOD = SkelMeshRenderData->LODRenderData[0];
336               Цикл — for( int32 SectionIndex=0; SectionIndex<BaseLOD.RenderSections.Num(); SectionIndex++ )
338                 Объявляет — const FSkelMeshRenderSection& Section = BaseLOD.RenderSections[SectionIndex];
339                 Обновляет NewStatsEntry->Triangles операцией += с Section.NumTriangles
340                 Операция — NewStatsEntry->Sections++
345         Иначе
345           Если (LandscapeComponent)
347             Объявляет — TSet<UTexture2D*> UniqueTextures;
348             Цикл — for (auto ItComponents = LandscapeComponent->GetLandscapeProxy()->LandscapeComponents.CreateConstIterator(); ItComponents; ++ItComponents)
350               Объявляет — const ULandscapeComponent* CurrentComponent = *ItComponents;
353               Обновляет NewStatsEntry->Triangles операцией += с FMath::Square(CurrentComponent->ComponentSizeQuads) * 2
354               Обновляет NewStatsEntry->Sections операцией += с FMath::Square(CurrentComponent->NumSubsections)
357               Объявляет — bool bNotUnique = false;
358               Вызывает UniqueTextures.Add(CurrentComponent->GetHeightmap(), &bNotUnique)
359               Если (!bNotUnique)
361                 Объявляет — const SIZE_T HeightmapResourceSize = CurrentComponent->GetHeightmap()->GetResourceSizeBytes(EResourceSizeMode::EstimatedTotal);
362                 Обновляет NewStatsEntry->ResourceSize операцией += с (float)HeightmapResourceSize / 1024.0f
365               Объявляет — const TArray<UTexture2D*>& ComponentWeightmapTextures = CurrentComponent->GetWeightmapTextures();
367               Перебор — for (UTexture2D* Weightmap : ComponentWeightmapTextures)
369                 Вызывает UniqueTextures.Add(Weightmap, &bNotUnique)
370                 Если (!bNotUnique)
372                   Объявляет — const SIZE_T WeightmapResourceSize = Weightmap->GetResourceSizeBytes(EResourceSizeMode::EstimatedTotal);
373                   Обновляет NewStatsEntry->ResourceSize операцией += с (float)WeightmapResourceSize / 1024.f
379     Записывает в NewStatsEntry->InstTriangles значение NewStatsEntry->Triangles * NumHWInstances
380     Записывает в NewStatsEntry->InstSections значение NewStatsEntry->Sections * NumHWInstances
383     Вызывает ResourceToStatsMap.Add( Resource, NewStatsEntry )
385     Возвращает NewStatsEntry
389 Возвращает NULL
```

<a id="sym-1104970"></a>

## PrimitiveStatsGenerator::Generate

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 393 · function

```
void PrimitiveStatsGenerator::Generate()
```

AST · строки 393–405

```
396 Цикл — for( auto It = ResourceToStatsMap.CreateIterator(); It; ++It )
398   Записывает в It.Value()->InstTriangles значение It.Value()->Count * It.Value()->Triangles
399   Записывает в It.Value()->LightsTotal значение ( (float)It.Value()->LightsLM + It.Value()->LightsOther ) / (float)It.Value()->Count
400   Записывает в It.Value()->ObjLightCost значение It.Value()->LightsOther * It.Value()->Sections
401   Записывает в It.Value()->LightsOther значение It.Value()->LightsOther / It.Value()->Count
402   Обновляет It.Value()->RadiusAvg операцией /= с It.Value()->Count
403   Обновляет It.Value()->LMSMResolution операцией /= с It.Value()->Count
```

<a id="sym-1104971"></a>

## FPrimitiveStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 408 · function

```
void FPrimitiveStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

AST · строки 408–506

```
410 Объявляет — PrimitiveStatsGenerator Generator;
411 Вызывает Generator.Generate()
413 Объявляет — UWorld* World = GetWorld();
414 Объявляет — bool bAllowTransientWorld = false;
416 Если (StatsWorld.IsValid())
418   Записывает в bAllowTransientWorld значение (StatsWorld->GetOutermost() == GetTransientPackage())
421 Выбор ветви — switch ((EPrimitiveObjectSets)ObjectSetIndex)
423   Ветка PrimitiveObjectSets_CurrentLevel
425     Цикл — for (TObjectIterator<UPrimitiveComponent> It; It; ++It)
427       Объявляет — AActor* Owner = (*It)->GetOwner();
429       Если (Owner != nullptr && !Owner->HasAnyFlags(RF_ClassDefaultObject) && Owner->IsInLevel(World->GetCurrentLevel()))
431         Объявляет — UPrimitiveStats* StatsEntry = Generator.Add(*It, (EPrimitiveObjectSets)ObjectSetIndex, bAllowTransientWorld);
433         Если (StatsEntry != nullptr)
435           Вызывает OutObjects.Add(StatsEntry)
440     Выходит из ближайшего цикла или switch — break;
442   Ветка PrimitiveObjectSets_AllObjects
444     Если (World)
446       Объявляет — TArray<ULevel*> Levels;
449       Вызывает Levels.AddUnique(World->PersistentLevel)
452       Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
454         Если (StreamingLevel)
456           Если (ULevel* Level = StreamingLevel->GetLoadedLevel())
458             Вызывает Levels.AddUnique(Level)
463       Цикл — for (TObjectIterator<UPrimitiveComponent> It; It; ++It)
465         Объявляет — AActor* Owner = (*It)->GetOwner();
467         Если (Owner != nullptr && !Owner->HasAnyFlags(RF_ClassDefaultObject))
469           Объявляет — ULevel* CheckLevel = Owner->GetLevel();
471           Если (CheckLevel != nullptr && (Levels.Contains(CheckLevel)))
473             Объявляет — UPrimitiveStats* StatsEntry = Generator.Add(*It, (EPrimitiveObjectSets)ObjectSetIndex, bAllowTransientWorld);
475             Если (StatsEntry != nullptr)
477               Вызывает OutObjects.Add(StatsEntry)
484     Выходит из ближайшего цикла или switch — break;
486   Ветка PrimitiveObjectSets_SelectedObjects
488     Объявляет — TArray<UObject*> SelectedActors;
489     Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(AActor::StaticClass(), SelectedActors)
491     Цикл — for (TObjectIterator<UPrimitiveComponent> It; It; ++It)
493       Объявляет — AActor* Owner = (*It)->GetOwner();
494       Если (Owner != nullptr && !Owner->HasAnyFlags(RF_ClassDefaultObject) && SelectedActors.Contains(Owner))
496         Объявляет — UPrimitiveStats* StatsEntry = Generator.Add(*It, (EPrimitiveObjectSets)ObjectSetIndex, bAllowTransientWorld);
497         Если (StatsEntry != nullptr)
499           Вызывает OutObjects.Add(StatsEntry)
504     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1104972"></a>

## FPrimitiveStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 508 · function

```
void FPrimitiveStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

AST · строки 508–565

```
510 Если (InObjects.Num())
512   Объявляет — UPrimitiveStats* TotalEntry = NewObject<UPrimitiveStats>();
514   Записывает в TotalEntry->RadiusMin значение TNumericLimits<double>::Max()
515   Записывает в TotalEntry->RadiusMax значение 0.0f
518   Цикл — for( auto It = InObjects.CreateConstIterator(); It; ++It )
520     Объявляет — UPrimitiveStats* StatsEntry = Cast<UPrimitiveStats>( It->Get() );
522     Обновляет TotalEntry->Count операцией += с StatsEntry->Count
523     Обновляет TotalEntry->Sections операцией += с StatsEntry->Sections
524     Обновляет TotalEntry->HWInstances операцией += с StatsEntry->HWInstances
525     Обновляет TotalEntry->InstSections операцией += с StatsEntry->InstSections
526     Обновляет TotalEntry->Triangles операцией += с StatsEntry->Triangles
527     Обновляет TotalEntry->InstTriangles операцией += с StatsEntry->InstTriangles
528     Обновляет TotalEntry->ResourceSize операцией += с StatsEntry->ResourceSize
529     Обновляет TotalEntry->VertexColorMem операцией += с StatsEntry->VertexColorMem
530     Обновляет TotalEntry->InstVertexColorMem операцией += с StatsEntry->InstVertexColorMem
531     Обновляет TotalEntry->LightsLM операцией += с StatsEntry->LightsLM
532     Обновляет TotalEntry->LightsOther операцией += с StatsEntry->LightsOther
533     Обновляет TotalEntry->LightsTotal операцией += с StatsEntry->LightsTotal
534     Обновляет TotalEntry->ObjLightCost операцией += с FMath::TruncToFloat( StatsEntry->ObjLightCost )
535     Обновляет TotalEntry->LightMapData операцией += с StatsEntry->LightMapData
536     Обновляет TotalEntry->LMSMResolution операцией += с StatsEntry->LMSMResolution
537     Записывает в TotalEntry->RadiusMin значение FMath::Min(TotalEntry->RadiusMin, StatsEntry->RadiusMin)
538     Записывает в TotalEntry->RadiusMax значение FMath::Max(TotalEntry->RadiusMax, StatsEntry->RadiusMax)
539     Обновляет TotalEntry->RadiusAvg операцией += с StatsEntry->RadiusAvg
542   Обновляет TotalEntry->LMSMResolution операцией /= с InObjects.Num()
543   Обновляет TotalEntry->LightsTotal операцией /= с InObjects.Num()
544   Обновляет TotalEntry->LightsOther операцией /= с InObjects.Num()
545   Обновляет TotalEntry->RadiusAvg операцией /= с InObjects.Num()
547   Вызывает OutTotals.Add( TEXT("Count"), FText::AsNumber( TotalEntry->Count ) )
548   Вызывает OutTotals.Add( TEXT("HWInstances"), FText::AsNumber(TotalEntry->HWInstances) )
549   Вызывает OutTotals.Add( TEXT("InstSections"), FText::AsNumber( TotalEntry->InstSections ) )
550   Вызывает OutTotals.Add( TEXT("Triangles"), FText::AsNumber( TotalEntry->Triangles ) )
551   Вызывает OutTotals.Add( TEXT("InstTriangles"), FText::AsNumber( TotalEntry->InstTriangles ) )
552   Вызывает OutTotals.Add( TEXT("ResourceSize"), FText::AsNumber( TotalEntry->ResourceSize ) )
553   Вызывает OutTotals.Add( TEXT("VertexColorMem"), FText::AsNumber( TotalEntry->VertexColorMem ) )
554   Вызывает OutTotals.Add( TEXT("InstVertexColorMem"), FText::AsNumber( TotalEntry->InstVertexColorMem ) )
555   Вызывает OutTotals.Add( TEXT("LightsLM"), FText::AsNumber( TotalEntry->LightsLM ) )
556   Вызывает OutTotals.Add( TEXT("LightsOther"), FText::AsNumber( TotalEntry->LightsOther ) )
557   Вызывает OutTotals.Add( TEXT("LightsTotal"), FText::AsNumber( TotalEntry->LightsTotal ) )
558   Вызывает OutTotals.Add( TEXT("ObjLightCost"), FText::AsNumber( TotalEntry->ObjLightCost ) )
559   Вызывает OutTotals.Add( TEXT("LightMapData"), FText::AsNumber( TotalEntry->LightMapData ) )
560   Вызывает OutTotals.Add( TEXT("LMSMResolution"), FText::AsNumber( TotalEntry->LMSMResolution ) )
561   Вызывает OutTotals.Add( TEXT("RadiusMin"), FText::AsNumber( TotalEntry->RadiusMin ) )
562   Вызывает OutTotals.Add( TEXT("RadiusMax"), FText::AsNumber( TotalEntry->RadiusMax ) )
563   Вызывает OutTotals.Add( TEXT("RadiusAvg"), FText::AsNumber( TotalEntry->RadiusAvg ) )
```

<a id="sym-1104973"></a>

## FPrimitiveStatsPage::OnEditorSelectionChanged

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 567 · function

```
void FPrimitiveStatsPage::OnEditorSelectionChanged(UObject * NewSelection,TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 567–577

```
569 Если (InParentStatsViewer.IsValid())
571   Объявляет — const int32 ObjSetIndex = InParentStatsViewer.Pin()->GetObjectSetIndex();
572   Если ( ObjSetIndex == PrimitiveObjectSets_SelectedObjects )
574     Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1104974"></a>

## FPrimitiveStatsPage::OnEditorNewCurrentLevel

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 579 · function

```
void FPrimitiveStatsPage::OnEditorNewCurrentLevel(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 579–589

```
581 Если (InParentStatsViewer.IsValid())
583   Объявляет — const int32 ObjSetIndex = InParentStatsViewer.Pin()->GetObjectSetIndex();
584   Если ( ObjSetIndex == PrimitiveObjectSets_CurrentLevel )
586     Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1104975"></a>

## FPrimitiveStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 591 · function

```
void FPrimitiveStatsPage::OnShow(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 591–596

```
594 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &FPrimitiveStatsPage::OnEditorSelectionChanged, InParentStatsViewer)
595 Вызывает FEditorDelegates::NewCurrentLevel.AddRaw(this, &FPrimitiveStatsPage::OnEditorNewCurrentLevel, InParentStatsViewer)
```

<a id="sym-1104976"></a>

## FPrimitiveStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.cpp, строка 598 · function

```
void FPrimitiveStatsPage::OnHide()
```

AST · строки 598–603

```
601 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
602 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
```

<a id="sym-1104977"></a>

## FPrimitiveStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.h, строка 15 · prototype

```
FPrimitiveStatsPage & FPrimitiveStatsPage::Get()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104967)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1104978"></a>

## FPrimitiveStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.h, строка 18 · prototype

```
void FPrimitiveStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104971)

Комментарий исходника

```
Begin IStatsPage interface
```

<a id="sym-1104979"></a>

## FPrimitiveStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.h, строка 19 · prototype

```
void FPrimitiveStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

[Разбор связанной реализации](symbols-1105.md#sym-1104972)

<a id="sym-1104980"></a>

## FPrimitiveStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.h, строка 20 · prototype

```
void FPrimitiveStatsPage::OnShow(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104975)

<a id="sym-1104981"></a>

## FPrimitiveStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.h, строка 21 · prototype

```
void FPrimitiveStatsPage::OnHide()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104976)

<a id="sym-1104982"></a>

## FPrimitiveStatsPage::~FPrimitiveStatsPage

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.h, строка 24 · prototype

```
FPrimitiveStatsPage::~FPrimitiveStatsPage()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1104983"></a>

## FPrimitiveStatsPage::OnEditorSelectionChanged

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.h, строка 33 · prototype

```
void FPrimitiveStatsPage::OnEditorSelectionChanged(UObject * NewSelection,TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104973)

Комментарий исходника

```
Delegate to allow is to trigger a refresh on object selection 
@param	NewSelection		The new selected object
@param	InParentStatsViewer	The parent stats viewer of this page
```

<a id="sym-1104984"></a>

## FPrimitiveStatsPage::OnEditorNewCurrentLevel

Source/Editor/StatsViewer/Private/StatsPages/PrimitiveStatsPage.h, строка 39 · prototype

```
void FPrimitiveStatsPage::OnEditorNewCurrentLevel(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104974)

Комментарий исходника

```
Delegate to allow is to trigger a refresh on new level 
@param	InParentStatsViewer	The parent stats viewer of this page
```

<a id="sym-1104985"></a>

## FShaderCookerStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 20 · function

```
FShaderCookerStatsPage & FShaderCookerStatsPage::Get()
```

Границы Ctags · строки 20–28

```
22 Объявляет — static FShaderCookerStatsPage* Instance = NULL;
23 Если ( Instance == NULL )
25   Записывает в Instance значение new FShaderCookerStatsPage
27 Возвращает *Instance
```

<a id="sym-1104986"></a>

## FShaderCookerStats::Get

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 43 · prototype

```
FShaderCookerStats & FShaderCookerStats::Get()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104998)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1104987"></a>

## FShaderCookerStats::FShaderCookerStats

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 44 · prototype

```
FShaderCookerStats::FShaderCookerStats()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104999)

<a id="sym-1104988"></a>

## FShaderCookerStats::~FShaderCookerStats

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 45 · prototype

```
FShaderCookerStats::~FShaderCookerStats()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105001)

<a id="sym-1104989"></a>

## FShaderCookerStats::FindCategory

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 48 · function

```
TPair<FString,int32> FShaderCookerStats::FindCategory(FString Path)
```

AST · строки 48–59

```
50 Перебор — for(TPair<FString, int32>& Pair : StatPatterns)
52   Объявляет — int32 Index = Path.Find(Pair.Key, ESearchCase::IgnoreCase);
53   Если (Index >= 0 && Index < 2)
55     Возвращает TPair<FString, int32>(StatCategoryNames[Pair.Value], Pair.Value)
58 Возвращает TPair<FString, int32>(FString(""), 0)
```

<a id="sym-1104990"></a>

## FShaderCookerStats::GetStatSetNames

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 60 · function

```
TArray<FString> FShaderCookerStats::GetStatSetNames()
```

AST · строки 60–68

```
62 Объявляет — TArray<FString> Temp;
63 Перебор — for(FShaderCookerStatsSet& Set : StatSets)
65   Вызывает Temp.Emplace(Set.Name)
67 Возвращает Temp
```

<a id="sym-1104991"></a>

## FShaderCookerStats::GetStatSetName

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 70 · function

```
FString FShaderCookerStats::GetStatSetName(int32 Index)
```

AST · строки 70–80

```
72 Если ((uint32)Index < NumSets())
74   Возвращает StatSets[Index].Name
76 Иначе
78   Возвращает ""
```

<a id="sym-1104992"></a>

## FShaderCookerStats::GetShaderCookerStats

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 82 · function

```
const TArray<TWeakObjectPtr<UShaderCookerStats>> & FShaderCookerStats::GetShaderCookerStats(uint32 Index)
```

Границы Ctags · строки 82–96

```
84 Вызывает check(Index < (uint32)StatSets.Num())
85 Объявляет — FShaderCookerStatsSet& Set = StatSets[Index];
86 Если (!Set.bInitialized)
88   Вызывает Initialize(Index)
90 Иначе
90   Если (!ensureMsgf(Set.Stats.IsEmpty() || Set.Stats[0].IsValid(), TEXT("Shader cook statistics set got stale. This should not happen and indicates an issue with refreshing FShaderCookerStatsPage!")))
92     Вызывает Set.Stats.Empty()
93     Вызывает Initialize(Index)
95 Возвращает Set.Stats
```

<a id="sym-1104993"></a>

## FShaderCookerStats::NumSets

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 97 · function

```
uint32 FShaderCookerStats::NumSets()
```

Возвращает результат StatSets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает StatSets.Num()
```

<a id="sym-1104994"></a>

## FShaderCookerStats::NumCategories

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 102 · function

```
uint32 FShaderCookerStats::NumCategories()
```

Возвращает результат StatCategoryNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает StatCategoryNames.Num()
```

<a id="sym-1104995"></a>

## FShaderCookerStats::GetCategoryName

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 106 · function

```
FString FShaderCookerStats::GetCategoryName(int32 Index)
```

AST · строки 106–116

```
108 Если (Index < StatCategoryNames.Num() && Index >= 0)
110   Возвращает StatCategoryNames[Index]
112 Иначе
114   Возвращает FString("All")
```

<a id="sym-1104996"></a>

## FShaderCookerStats::Initialize

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 121 · prototype

```
void FShaderCookerStats::Initialize(uint32 Index)
```

[Разбор связанной реализации](symbols-1105.md#sym-1104997)

<a id="sym-1104997"></a>

## FShaderCookerStats::Initialize

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 124 · function

```
void FShaderCookerStats::Initialize(uint32 Index)
```

AST · строки 124–242

```
126 Объявляет — TArray<FString> PlatformNames;
127 Вызывает PlatformNames.Reserve(SP_NumPlatforms)
129 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < SP_NumPlatforms; ++PlatformIndex)
131   Объявляет — const EShaderPlatform Platform = static_cast<EShaderPlatform>(PlatformIndex);
133   Объявляет — const FName ShaderFormatName = FDataDrivenShaderPlatformInfo::IsValid(Platform) ? FDataDrivenShaderPlatformInfo::GetShaderFormat(Platform) : NAME_None;
136   Если (ShaderFormatName != NAME_None)
138     Объявляет — FString FormatName = ShaderFormatName.ToString();
139     Если (FormatName.StartsWith(TEXT("SF_")))
141       Вызывает FormatName.MidInline(3, MAX_int32, EAllowShrinking::No)
143     Вызывает PlatformNames.Add(MoveTemp(FormatName))
145   Иначе
147     Вызывает PlatformNames.Add(TEXT("unknown"))
150 Объявляет — FShaderCookerStatsSet& Set = StatSets[Index];
151 Объявляет — FString CSVData;
152 Если (FFileHelper::LoadFileToString(CSVData, *Set.Name))
154   Объявляет — FCsvParser CsvParser(CSVData);
155   Объявляет — const FCsvParser::FRows& Rows = CsvParser.GetRows();
156   Объявляет — int32 RowIndex = 0;
157   Объявляет — int32 IndexPath = -1;
158   Объявляет — int32 IndexPlatform = -1;
159   Объявляет — int32 IndexCompiled = -1;
160   Объявляет — int32 IndexCooked = -1;
161   Объявляет — int32 IndexPermutations = -1;
162   Объявляет — int32 IndexCompileTime = -1;
163   Перебор — for (const TArray<const TCHAR*>& Row : Rows)
165     Если (RowIndex == 0)
167       Цикл — for (int32 Column = 0; Column < Row.Num(); ++Column)
169         Объявляет — FString Key = Row[Column];
170         Если (Key == TEXT("Path"))
172           Записывает в IndexPath значение Column
174         Иначе
174           Если (Key == TEXT("Name"))
176             Если (IndexPath == -1)
178               Записывает в IndexPath значение Column
181           Иначе
181             Если (Key == TEXT("Platform"))
183               Записывает в IndexPlatform значение Column
185             Иначе
185               Если (Key == TEXT("Compiled"))
187                 Записывает в IndexCompiled значение Column
189               Иначе
189                 Если (Key == TEXT("Cooked"))
191                   Записывает в IndexCooked значение Column
193                 Иначе
193                   Если (Key == TEXT("Permutations"))
195                     Записывает в IndexPermutations значение Column
197                   Иначе
197                     Если (Key == TEXT("Compiletime"))
199                       Записывает в IndexCompileTime значение Column
203     Иначе
205       Объявляет — FString Path = IndexPath >= 0 && IndexPath < Row.Num() ? Row[IndexPath] : TEXT("?");
206       Операция — #define GET_INT(Index) (Index >= 0 && Index < Row.Num() ? FCString::Atoi(Row[Index]) : 424242)
207       Операция — #define GET_FLOAT(Index) (Index >= 0 && Index < Row.Num() ? FCString::Atof(Row[Index]) : 0.f)
208       Объявляет — int32 Platform = GET_INT(IndexPlatform);
209       Объявляет — int32 Compiled = GET_INT(IndexCompiled);
210       Объявляет — int32 Cooked = GET_INT(IndexCooked);
211       Объявляет — int32 Permutations = GET_INT(IndexPermutations);
212       Объявляет — float CompileTime = GET_FLOAT(IndexCompileTime);
213       Операция — #undef GET_INT
214       Операция — #undef GET_FLOAT
217       Объявляет — UShaderCookerStats* Stat = NewObject<UShaderCookerStats>();
219       Объявляет — int32 LastSlash = -1;
220       Объявляет — int32 LastDot = -1;
221       Объявляет — FString Name = Path;
222       Если (Path.FindLastChar('/', LastSlash) && Path.FindLastChar('.', LastDot))
224         Записывает в Name значение Path.Mid(LastSlash + 1, LastDot - LastSlash - 1)
226       Записывает в Stat->Name значение Name
227       Записывает в Stat->Path значение Path
228       Записывает в Stat->Platform значение Platform < PlatformNames.Num() ? PlatformNames[Platform] : TEXT("unknown")
229       Записывает в Stat->Compiled значение Compiled
230       Записывает в Stat->Cooked значение Cooked
231       Записывает в Stat->Permutations значение Permutations
232       Записывает в Stat->CompileTime значение CompileTime
233       Объявляет — TPair<FString, int32> Category = FindCategory(Path);
234       Записывает в Stat->Category значение Category.Key
235       Записывает в Stat->CategoryIndex значение Category.Value
236       Вызывает Set.Stats.Emplace(Stat)
238     Операция — RowIndex++
241 Записывает в Set.bInitialized значение true
```

<a id="sym-1104998"></a>

## FShaderCookerStats::Get

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 245 · function

```
FShaderCookerStats & FShaderCookerStats::Get()
```

Границы Ctags · строки 245–253

```
247 Объявляет — static FShaderCookerStats* Instance = NULL;
248 Если (Instance == NULL)
250   Записывает в Instance значение new FShaderCookerStats
252 Возвращает *Instance
```

<a id="sym-1104999"></a>

## FShaderCookerStats::FShaderCookerStats

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 255 · function

```
FShaderCookerStats::FShaderCookerStats()
```

AST · строки 255–330

```
257 Объявляет — TArray<FString> Files;
258 Объявляет — FString BasePath = FString::Printf(TEXT("%s/MaterialStats/"), *FPaths::ProjectSavedDir());
259 Вызывает FPlatformFileManager::Get().GetPlatformFile().FindFiles(Files, *BasePath, TEXT("csv"))
261 Объявляет — FString MirrorLocation;
262 Вызывает GConfig->GetString(TEXT("/Script/Engine.ShaderCompilerStats"), TEXT("MaterialStatsLocation"), MirrorLocation, GGameIni)
263 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MaterialStatsMirror="), MirrorLocation)
264 Если (!MirrorLocation.IsEmpty())
266   Объявляет — TArray<FString> RemoteFiles;
267   Объявляет — FString RemotePath = FPaths::Combine(*MirrorLocation, FApp::GetProjectName(), *FApp::GetBranchName());
268   Вызывает FPlatformFileManager::Get().GetPlatformFile().FindFiles(RemoteFiles, *RemotePath, TEXT("csv"))
269   Вызывает Files.Append(RemoteFiles)
272 Перебор — for (FString Filename : Files)
274   Объявляет — FShaderCookerStatsSet Set;
275   Записывает в Set.Name значение Filename
276   Записывает в Set.bInitialized значение false
277   Вызывает StatSets.Emplace(Set)
280 Объявляет — TMap<FString, int32> CategoryToIndex;
281 Вызывает StatCategoryNames.Add("*All*")
283 Объявляет — auto LoadCategories =[this, &CategoryToIndex](FString Path) { FString CSVData; if(FFileHelper::LoadFileToString(CSVData, *Path)) { FCsvParser CsvParser(CSVData); const FCsvParser::FRows& Rows = CsvParser.GetRows(); for (const TArray<const TCHAR*>& Row : Rows) { if (Row.Num() != 2) { continue; } FString Category = Row[0]; FString Pattern = Row[1]; Category = Category.TrimStart().TrimEnd().TrimQuotes(); Pattern = Pattern.TrimStart().TrimEnd().TrimQuotes(); //allow comments if (Category[0] == TCHAR('#') || Category[0] == TCHAR(';')) { continue; } if (Pattern[0] == TCHAR('\\') || Pattern[0] == TCHAR('/')) { Pattern = Pattern.Mid(1); } int32 Index = -1; if (CategoryToIndex.Contains(Category)) { Index = CategoryToIndex[Category]; } else { Index = StatCategoryNames.Num(); CategoryToIndex.FindOrAdd(Category) = Index; StatCategoryNames.Add(Category); } TPair<FString, int32> Pair(Pattern, Index); StatPatterns.Add(Pair); } } };
328 Вызывает LoadCategories(FPaths::Combine(FPaths::ProjectConfigDir(), TEXT("ShaderCategories.csv")))
329 Вызывает LoadCategories(FPaths::Combine(FPaths::EngineConfigDir(), TEXT("ShaderCategories.csv")))
```

<a id="sym-1105000"></a>

## FShaderCookerStats::FShaderCookerStats::__anon2c1d047a0102

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 284 · function

```
FShaderCookerStats::FShaderCookerStats::__anon2c1d047a0102(FString Path)
```

Лямбда AST · строки 284–325

```
283 Захват лямбды — [this, &CategoryToIndex]
285 Объявляет — FString CSVData;
286 Если (FFileHelper::LoadFileToString(CSVData, *Path))
288   Объявляет — FCsvParser CsvParser(CSVData);
289   Объявляет — const FCsvParser::FRows& Rows = CsvParser.GetRows();
290   Перебор — for (const TArray<const TCHAR*>& Row : Rows)
292     Если (Row.Num() != 2)
294       Переходит к следующей итерации — continue;
296     Объявляет — FString Category = Row[0];
297     Объявляет — FString Pattern = Row[1];
298     Записывает в Category значение Category.TrimStart().TrimEnd().TrimQuotes()
299     Записывает в Pattern значение Pattern.TrimStart().TrimEnd().TrimQuotes()
301     Если (Category[0] == TCHAR('#') || Category[0] == TCHAR(';'))
303       Переходит к следующей итерации — continue;
305     Если (Pattern[0] == TCHAR('\\') || Pattern[0] == TCHAR('/'))
307       Записывает в Pattern значение Pattern.Mid(1)
310     Объявляет — int32 Index = -1;
311     Если (CategoryToIndex.Contains(Category))
313       Записывает в Index значение CategoryToIndex[Category]
315     Иначе
317       Записывает в Index значение StatCategoryNames.Num()
318       Записывает в CategoryToIndex.FindOrAdd(Category) значение Index
319       Вызывает StatCategoryNames.Add(Category)
321     Объявляет — TPair<FString, int32> Pair(Pattern, Index);
322     Вызывает StatPatterns.Add(Pair)
```

