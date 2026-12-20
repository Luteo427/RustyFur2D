# Записи 878001–879000

[По модулям](README.md) · [Предыдущий том](symbols-0878.md) · [Следующий том](symbols-0880.md)

<a id="sym-878001"></a>

## UDMMaterialStageInputValue::IsSharedStageValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 637 · function

```
bool UDMMaterialStageInputValue::IsSharedStageValue() const
```

AST · строки 637–689

```
639 Если (!Value)
641   Возвращает false
644 Объявляет — UDMMaterialStage* MyStage = GetTypedParent<UDMMaterialStage>(/* bInAllowSubclasses */ true);
646 Если (!MyStage)
648   Возвращает false
651 Если (UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(MyStage))
653   Записывает в MyStage значение SubStage->GetParentMostStage()
656 Объявляет — UDMMaterialLayerObject* Layer = MyStage->GetLayer();
658 Если (!Layer)
660   Возвращает false
663 Объявляет — bool bIsBase = Layer->GetStageType(MyStage) != EDMMaterialLayerStage::Mask;
665 Объявляет — UDMMaterialStage* OtherStage = Layer->GetStage(bIsBase ? EDMMaterialLayerStage::Mask : EDMMaterialLayerStage::Base);
667 Если (!OtherStage)
669   Возвращает false
672 Перебор — for (UDMMaterialStageInput* OtherInput : OtherStage->GetInputs())
674   Если (this == OtherInput)
676     Возвращает true
679   Если (UDMMaterialStageInputValue* OtherInputValue = Cast<UDMMaterialStageInputValue>(OtherInput))
681     Если (Value == OtherInputValue->GetValue())
683       Возвращает true
688 Возвращает false
```

<a id="sym-878002"></a>

## UDMMaterialStageInputValue::InitInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 691 · function

```
void UDMMaterialStageInputValue::InitInputValue()
```

AST · строки 691–705

```
693 Если (Value)
695   Если (Value->IsLocal())
697     Если (GUndo)
699       Вызывает Value->Modify()
702     Вызывает Value->SetParentComponent(this)
```

<a id="sym-878003"></a>

## UDMMaterialStageInputValue::DeinitInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 707 · function

```
void UDMMaterialStageInputValue::DeinitInputValue()
```

AST · строки 707–721

```
709 Если (Value)
711   Если (Value->IsLocal())
713     Если (GUndo)
715       Вызывает Value->Modify()
718     Вызывает Value->SetParentComponent(nullptr)
```

<a id="sym-878004"></a>

## UDMMaterialStageInputValue::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 723 · function

```
void UDMMaterialStageInputValue::PostLoad()
```

AST · строки 723–733

```
725 Вызывает Super::PostLoad()
727 Если (!IsComponentValid())
729   Завершает вызов без значения
732 Вызывает InitInputValue()
```

<a id="sym-878005"></a>

## UDMMaterialStageInputValue::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 735 · function

```
void UDMMaterialStageInputValue::PostEditImport()
```

AST · строки 735–745

```
737 Вызывает Super::PostEditImport()
739 Если (!IsComponentValid())
741   Завершает вызов без значения
744 Вызывает InitInputValue()
```

<a id="sym-878006"></a>

## UDMMaterialStageInputValue::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 747 · function

```
void UDMMaterialStageInputValue::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 747–762

```
749 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
751 Если (Value)
753   Если (GUndo)
755     Вызывает Value->Modify()
758   Вызывает Value->PostEditorDuplicate(InMaterialModel, this)
761 Вызывает InitInputValue()
```

<a id="sym-878007"></a>

## UDMMaterialStageInputValue::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 764 · function

```
bool UDMMaterialStageInputValue::IsPropertyVisible(FName InProperty) const
```

AST · строки 764–772

```
766 Если (InProperty == GET_MEMBER_NAME_CHECKED(UDMMaterialStageInputValue, Value))
768   Возвращает IsTextureValueVisible()
771 Возвращает Super::IsPropertyVisible(InProperty)
```

<a id="sym-878008"></a>

## UDMMaterialStageInputValue::UDMMaterialStageInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 774 · function

```
UDMMaterialStageInputValue::UDMMaterialStageInputValue()
```

AST · строки 774–778

```
775 Инициализирует — : Value(nullptr)
777 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageInputValue, Value))
```

<a id="sym-878009"></a>

## UDMMaterialStageInputValue::OnValueUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 780 · function

```
void UDMMaterialStageInputValue::OnValueUpdated(UDMMaterialComponent * InComponent,EDMUpdateType InUpdateType)
```

AST · строки 780–793

```
782 Если (!IsComponentValid())
784   Завершает вызов без значения
787 Если (Value != InComponent)
789   Завершает вызов без значения
792 Вызывает Update(InComponent, EDMUpdateType::Value)
```

<a id="sym-878010"></a>

## UDMMaterialStageInputValue::UpdateOutputConnectors

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 795 · function

```
void UDMMaterialStageInputValue::UpdateOutputConnectors()
```

AST · строки 795–799

```
797 Вызывает OutputConnectors.Empty()
798 Вызывает OutputConnectors.Add({0, LOCTEXT("MaterialValue", "Value"), Value ? Value->GetType() : EDMValueType::VT_None})
```

<a id="sym-878011"></a>

## UDMMaterialStageInputValue::ApplyWholeLayerValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 801 · function

```
void UDMMaterialStageInputValue::ApplyWholeLayerValue()
```

AST · строки 801–848

```
803 Если (!Value.Get() || !Value->IsWholeLayerValue())
805   Завершает вызов без значения
808 Объявляет — UDMMaterialStage* Stage = GetStage();
810 Если (!Stage)
812   Завершает вызов без значения
815 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
817 Если (!Layer)
819   Завершает вызов без значения
822 Если (!Layer || Layer->GetStageType(Stage) != EDMMaterialLayerStage::Base || !Layer->IsStageEnabled(EDMMaterialLayerStage::Mask))
826   Завершает вызов без значения
829 Объявляет — UDMMaterialStage* MaskStage = Layer->GetStage(EDMMaterialLayerStage::Mask);
831 Если (!IsValid(MaskStage))
833   Завершает вызов без значения
836 Если (GUndo)
838   Вызывает MaskStage->Modify()
841 Вызывает ChangeStageInput_Value( MaskStage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, Value.Get(), FDMMaterialStageConnectorChannel::FOURTH_CHANNEL )
```

<a id="sym-878012"></a>

## UDMMaterialStageInputValue::IsTextureValueVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 850 · function

```
bool UDMMaterialStageInputValue::IsTextureValueVisible() const
```

AST · строки 850–912

```
852 Объявляет — UDMMaterialValueTexture* TextureValue = Cast<UDMMaterialValueTexture>(Value);
854 Если (!TextureValue)
856   Возвращает true
859 Объявляет — UDMMaterialStage* Stage = GetStage();
861 Если (!Stage)
863   Возвращает true
866 Если (UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(Stage))
868   Записывает в Stage значение SubStage->GetParentMostStage()
870   Если (!Stage)
872     Возвращает true
876 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
878 Если (!Layer)
880   Возвращает true
883 Объявляет — UDMMaterialStage* MaskStage = Layer->GetFirstEnabledStage(EDMMaterialLayerStage::Mask);
885 Если (MaskStage != Stage)
887   Возвращает true
890 Объявляет — UDMMaterialStageThroughputLayerBlend* LayerBlend = Cast<UDMMaterialStageThroughputLayerBlend>(Stage->GetSource());
892 Если (!LayerBlend)
894   Возвращает true
897 Объявляет — UDMMaterialStageInputExpression* InputExpression = Cast<UDMMaterialStageInputExpression>(LayerBlend->GetInputMask());
899 Если (!InputExpression)
901   Возвращает true
904 Объявляет — UDMMaterialStageExpressionTextureSample* TextureSample = Cast<UDMMaterialStageExpressionTextureSample>(InputExpression->GetMaterialStageExpression());
906 Если (!TextureSample)
908   Возвращает true
911 Возвращает !TextureSample->GetUseBaseTexture() || !TextureSample->CanUseBaseTexture()
```

<a id="sym-878013"></a>

## FDMContentBrowserIntegration::Integrate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 34 · function

```
void FDMContentBrowserIntegration::Integrate()
```

AST · строки 34–44

```
36 Вызывает Disintegrate()
38 Записывает в TextureSetPopulateHandle значение FDMTextureSetContentBrowserIntegration::GetPopulateExtenderDelegate().AddStatic(&FDMContentBrowserIntegration::ExtendMenu)
40 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
41 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
42 Вызывает CBMenuExtenderDelegates.Add(FContentBrowserMenuExtender_SelectedAssets::CreateStatic(&FDMContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu))
43 Записывает в ContentBrowserAssetHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-878014"></a>

## FDMContentBrowserIntegration::Disintegrate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 46 · function

```
void FDMContentBrowserIntegration::Disintegrate()
```

AST · строки 46–69

```
48 Если (TextureSetPopulateHandle.IsValid())
50   Вызывает FDMTextureSetContentBrowserIntegration::GetPopulateExtenderDelegate().Remove(TextureSetPopulateHandle)
51   Вызывает TextureSetPopulateHandle.Reset()
54 Если (ContentBrowserAssetHandle.IsValid())
56   Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
58     Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule->GetAllAssetViewContextMenuExtenders();
60     Вызывает CBMenuExtenderDelegates.RemoveAll( [](const FContentBrowserMenuExtender_SelectedAssets& InElement) { return InElement.GetHandle() == ContentBrowserAssetHandle; })
66     Вызывает ContentBrowserAssetHandle.Reset()
```

<a id="sym-878015"></a>

## FDMContentBrowserIntegration::Disintegrate::__anon192ef1cf0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 62 · function

```
FDMContentBrowserIntegration::Disintegrate::__anon192ef1cf0102(const FContentBrowserMenuExtender_SelectedAssets& InElement)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает InElement.GetHandle() == ContentBrowserAssetHandle
```

<a id="sym-878016"></a>

## FDMContentBrowserIntegration::ExtendMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 71 · function

```
void FDMContentBrowserIntegration::ExtendMenu(FMenuBuilder & InMenuBuilder,const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 71–93

```
73 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CreateMaterialDesignerMaterialFromTextureSet", "Create Material Designer Material"), LOCTEXT("CreateMaterialDesignerInstanceFromTextureSetTooltip", "Creates a Material Designer Material in the content browser using a Texture Set."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()), FUIAction(FExecuteAction::CreateStatic(&FDMContentBrowserIntegration::CreateMaterialDesignerMaterialFromTextureSet, InSelectedAssets)) )
80 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("UpdateMaterialDesignerInstanceFromTextureSetAdd", "Update Material Designer Material (Add)"), LOCTEXT("UpdateMaterialDesignerInstanceFromTextureAddSetTooltip", "Updates the opened Material Designer Material using a Texture Set, adding new layers to the Material Model."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()), FUIAction(FExecuteAction::CreateStatic(&FDMContentBrowserIntegration::UpdateMaterialDesignerMaterialFromTextureSet, InSelectedAssets, /* Replace */ false)) )
87 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("UpdateMaterialDesignerInstanceFromTextureSetReplace", "Update Material Designer Material (Replace)"), LOCTEXT("UpdateMaterialDesignerInstanceFromTextureSetReplaceTooltip", "Updates the opened Material Designer Material using a Texture Set, replacing layers in the Material Model."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()), FUIAction(FExecuteAction::CreateStatic(&FDMContentBrowserIntegration::UpdateMaterialDesignerMaterialFromTextureSet, InSelectedAssets, /* Replace */ true)) )
```

<a id="sym-878017"></a>

## FDMContentBrowserIntegration::CreateMaterialDesignerMaterialFromTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 95 · function

```
void FDMContentBrowserIntegration::CreateMaterialDesignerMaterialFromTextureSet(TArray<FAssetData> InSelectedAssets)
```

AST · строки 95–109

```
97 Если (InSelectedAssets.IsEmpty())
99   Завершает вызов без значения
102 Вызывает UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssetsInteractive( InSelectedAssets, FDMTextureSetBuilderOnComplete::CreateStatic( &FDMContentBrowserIntegration::OnCreateMaterialDesignerMaterialFromTextureSetComplete, InSelectedAssets[0].PackagePath.ToString() ) )
```

<a id="sym-878018"></a>

## FDMContentBrowserIntegration::OnCreateMaterialDesignerMaterialFromTextureSetComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 111 · function

```
void FDMContentBrowserIntegration::OnCreateMaterialDesignerMaterialFromTextureSetComplete(UDMTextureSet * InTextureSet,bool bInAccepted,FString InPath)
```

AST с фрагментами · строки 111–172

```
114 Если (!InTextureSet || !bInAccepted)
116   Завершает вызов без значения
119 Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(GetMutableDefault<UDynamicMaterialInstanceFactory>()->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), GetTransientPackage(), NAME_None, RF_Transactional, /* Context */ nullptr, GWarn ));
128 Если (!NewInstance)
130   Завершает вызов без значения
133 Операция — ON_SCOPE_EXIT { const IDynamicMaterialEditorModule& MaterialDesignerModule = IDynamicMaterialEditorModule::Get(); MaterialDesignerModule.OpenMaterial(NewInstance, nullptr, /* Invoke Tab */ true); }
139 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(NewInstance);
141 Если (!EditorOnlyData)
143   Завершает вызов без значения
146 Вызывает EditorOnlyData->SetChannelListPreset("All")
148 Если (!UDMTextureSetFunctionLibrary::AddTextureSetToModel(EditorOnlyData, InTextureSet, /* Replace */ true))
150   Завершает вызов без значения
153 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
155 Объявляет — FString UniquePackageName;
156 Объявляет — FString UniqueAssetName;
158 Объявляет — const FString BasePackageName = InPath / TEXT("MD_NewMaterial");
159 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, TEXT(""), UniquePackageName, UniqueAssetName)
161 Объявляет — UPackage* Package = CreatePackage(*UniquePackageName);
163 Если (!Package)
165   Завершает вызов без значения
168 Вызывает NewInstance->SetFlags(RF_Standalone | RF_Public)
169 Вызывает NewInstance->Rename(*UniqueAssetName, Package, REN_DontCreateRedirectors)
171 Вызывает FAssetRegistryModule::AssetCreated(NewInstance)
```

<a id="sym-878019"></a>

## FDMContentBrowserIntegration::UpdateMaterialDesignerMaterialFromTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 174 · function

```
void FDMContentBrowserIntegration::UpdateMaterialDesignerMaterialFromTextureSet(TArray<FAssetData> InSelectedAssets,bool bInReplace)
```

AST · строки 174–188

```
176 Если (InSelectedAssets.IsEmpty())
178   Завершает вызов без значения
181 Вызывает UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssetsInteractive( InSelectedAssets, FDMTextureSetBuilderOnComplete::CreateStatic( &FDMContentBrowserIntegration::OnUpdateMaterialDesignerMaterialFromTextureSetComplete, bInReplace ) )
```

<a id="sym-878020"></a>

## FDMContentBrowserIntegration::OnUpdateMaterialDesignerMaterialFromTextureSetComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 190 · function

```
void FDMContentBrowserIntegration::OnUpdateMaterialDesignerMaterialFromTextureSetComplete(UDMTextureSet * InTextureSet,bool bInAccepted,bool bInReplace)
```

AST · строки 190–223

```
193 Если (!InTextureSet || !bInAccepted)
195   Завершает вызов без значения
198 Объявляет — IDynamicMaterialEditorModule& DynamicMaterialEditorModule = IDynamicMaterialEditorModule::Get();
200 Объявляет — UDynamicMaterialModelBase* Model = DynamicMaterialEditorModule.GetOpenedMaterialModel(nullptr);
202 Если (!Model)
204   Завершает вызов без значения
207 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(Model);
209 Если (!EditorOnlyData)
211   Завершает вызов без значения
214 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddTextureSet", "Add Texture Set"));
215 Вызывает EditorOnlyData->Modify()
217 Объявляет — const bool bSuccess = UDMTextureSetFunctionLibrary::AddTextureSetToModel(EditorOnlyData, InTextureSet, bInReplace);
219 Если (!bSuccess)
221   Вызывает Transaction.Cancel()
```

<a id="sym-878021"></a>

## FDMContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 225 · function

```
TSharedRef<FExtender> FDMContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 225–265

```
227 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
228 Объявляет — bool bHasMaterialDesignerAsset = false;
230 Перебор — for (const FAssetData& SelectedAsset : InSelectedAssets)
232   Если (UClass* AssetClass = SelectedAsset.GetClass(EResolveClass::Yes))
234     Если (AssetClass->IsChildOf<UDynamicMaterialInstance>() || AssetClass->IsChildOf<UDynamicMaterialModel>())
236       Записывает в bHasMaterialDesignerAsset значение true
237       Выходит из ближайшего цикла или switch — break;
242 Если (!bHasMaterialDesignerAsset)
244   Возвращает Extender
247 Вызывает Extender->AddMenuExtension( "GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [InSelectedAssets](FMenuBuilder& InMenuBuilder) { InMenuBuilder.AddMenuEntry( LOCTEXT("CreateInstance", "Create Material Designer Instance"), LOCTEXT("CreateInstanceTooltip", "Create a Material Designer Instance from a Material Designer Material."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()), FUIAction(FExecuteAction::CreateStatic(&FDMContentBrowserIntegration::CreateInstance, InSelectedAssets)) ); } ) )
264 Возвращает Extender
```

<a id="sym-878022"></a>

## FDMContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu::__anon192ef1cf0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 253 · function

```
FDMContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu::__anon192ef1cf0202(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 253–260

```
252 Захват лямбды — [InSelectedAssets]
254 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CreateInstance", "Create Material Designer Instance"), LOCTEXT("CreateInstanceTooltip", "Create a Material Designer Instance from a Material Designer Material."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()), FUIAction(FExecuteAction::CreateStatic(&FDMContentBrowserIntegration::CreateInstance, InSelectedAssets)) )
```

<a id="sym-878023"></a>

## FDMContentBrowserIntegration::CreateInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 267 · function

```
void FDMContentBrowserIntegration::CreateInstance(TArray<FAssetData> InSelectedAssets)
```

AST · строки 267–286

```
269 Перебор — for (const FAssetData& SelectedAsset : InSelectedAssets)
271   Если (UClass* AssetClass = SelectedAsset.GetClass(EResolveClass::Yes))
273     Если (AssetClass->IsChildOf<UDynamicMaterialModel>())
275       Вызывает CreateModelInstance(Cast<UDynamicMaterialModel>(SelectedAsset.GetAsset()))
276       Выходит из ближайшего цикла или switch — break;
279     Если (AssetClass->IsChildOf<UDynamicMaterialInstance>())
281       Вызывает CreateMaterialInstance(Cast<UDynamicMaterialInstance>(SelectedAsset.GetAsset()))
282       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-878024"></a>

## FDMContentBrowserIntegration::CreateModelInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 288 · function

```
void FDMContentBrowserIntegration::CreateModelInstance(UDynamicMaterialModel * InModel)
```

AST · строки 288–371

```
290 Если (!InModel)
292   Завершает вызов без значения
295 Объявляет — UMaterial* ParentMaterial = InModel->GetGeneratedMaterial();
297 Если (!ParentMaterial)
299   Завершает вызов без значения
302 Если (!ParentMaterial->HasAnyFlags(RF_Public))
304   Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("ExportMaterialFromModel", "Generating a Material Designer Instance requires that the Generated Material be exported from its package.\n\n" "The package containing the material will be saved. This may be a level.\n\n" "Continue?") );
312   Выбор ветви — switch (Result)
314     Ветка EAppReturnType::Yes
315       Вызывает ParentMaterial->Modify(/* Always Mark Dirty */ true)
316       Вызывает ParentMaterial->SetFlags(RF_Public)
317       Вызывает UPackageTools::SavePackagesForObjects({InModel})
318       Выходит из ближайшего цикла или switch — break;
320     Ветка default
321       Завершает вызов без значения
325 Объявляет — UDynamicMaterialModelDynamic* ModelDynamic = UDynamicMaterialModelDynamic::Create(GetTransientPackage(), InModel);
327 Если (!ModelDynamic)
329   Завершает вызов без значения
332 Объявляет — const FString CurrentName = TEXT("MDM_") + UDMMaterialModelFunctionLibrary::RemoveAssetPrefix(InModel->GetName());
334 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
335 Объявляет — FString PackageName, AssetName;
336 Вызывает AssetTools.CreateUniqueAssetName(CurrentName, TEXT(""), PackageName, AssetName)
338 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
339 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
340 Объявляет — const FString PathStr = CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : "/Game";
342 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
343 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
344 Записывает в SaveAssetDialogConfig.DefaultPath значение PathStr
345 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
346 Записывает в SaveAssetDialogConfig.DefaultAssetName значение AssetName
348 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
349 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
351 Если (SaveObjectPath.IsEmpty())
353   Завершает вызов без значения
356 Записывает в PackageName значение FPaths::GetBaseFilename(*SaveObjectPath, false)
358 Объявляет — UPackage* Package = CreatePackage(*PackageName);
360 Если (!Package)
362   Завершает вызов без значения
365 Записывает в AssetName значение FPaths::GetBaseFilename(*SaveObjectPath, true)
367 Вызывает ModelDynamic->SetFlags(RF_Standalone | RF_Public)
368 Вызывает ModelDynamic->Rename(*AssetName, Package, REN_DontCreateRedirectors)
370 Вызывает FAssetRegistryModule::AssetCreated(ModelDynamic)
```

<a id="sym-878025"></a>

## FDMContentBrowserIntegration::CreateMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.cpp, строка 373 · function

```
void FDMContentBrowserIntegration::CreateMaterialInstance(UDynamicMaterialInstance * InInstance)
```

AST · строки 373–478

```
375 Если (!InInstance)
377   Завершает вызов без значения
380 Объявляет — UDynamicMaterialModel* Model = InInstance->GetMaterialModel();
382 Если (!Model)
384   Завершает вызов без значения
387 Объявляет — UMaterial* ParentMaterial = Model->GetGeneratedMaterial();
389 Если (!ParentMaterial)
391   Завершает вызов без значения
394 Если (!ParentMaterial->HasAnyFlags(RF_Public) || !Model->HasAnyFlags(RF_Public))
396   Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("ExportMaterialFromInstance", "Generating a Material Designer Instance requires that the Generated Material and Material Model be exported from this package.\n\n" "The package containing the material will be saved. This may be a level.\n\n" "Continue?") );
404   Выбор ветви — switch (Result)
406     Ветка EAppReturnType::Yes
407       Вызывает Model->Modify(/* Always Mark Dirty */ true)
408       Вызывает Model->SetFlags(RF_Public)
409       Вызывает ParentMaterial->Modify(/* Always Mark Dirty */ true)
410       Вызывает ParentMaterial->SetFlags(RF_Public)
411       Вызывает UPackageTools::SavePackagesForObjects({InInstance})
412       Выходит из ближайшего цикла или switch — break;
414     Ветка default
415       Завершает вызов без значения
419 Объявляет — UDynamicMaterialModelDynamic* ModelDynamic = UDynamicMaterialModelDynamic::Create(GetTransientPackage(), Model);
421 Если (!ModelDynamic)
423   Завершает вызов без значения
426 Объявляет — UDynamicMaterialInstance* Instance = NewObject<UDynamicMaterialInstance>( GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UDynamicMaterialInstance::StaticClass(), TEXT("MaterialDesigner")) );
431 Если (!Instance)
433   Завершает вызов без значения
436 Вызывает Instance->SetMaterialModel(ModelDynamic)
437 Вызывает ModelDynamic->SetDynamicMaterialInstance(Instance)
438 Вызывает Instance->InitializeMIDPublic()
440 Объявляет — const FString CurrentName = TEXT("MDI_") + UDMMaterialModelFunctionLibrary::RemoveAssetPrefix(InInstance->GetName());
442 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
443 Объявляет — FString PackageName, AssetName;
444 Вызывает AssetTools.CreateUniqueAssetName(CurrentName, TEXT(""), PackageName, AssetName)
446 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
447 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
448 Объявляет — const FString PathStr = CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : "/Game";
450 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
451 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
452 Записывает в SaveAssetDialogConfig.DefaultPath значение PathStr
453 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
454 Записывает в SaveAssetDialogConfig.DefaultAssetName значение AssetName
456 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
457 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
459 Если (SaveObjectPath.IsEmpty())
461   Завершает вызов без значения
464 Записывает в PackageName значение FPaths::GetBaseFilename(*SaveObjectPath, false)
465 Объявляет — UPackage* Package = CreatePackage(*PackageName);
467 Если (!Package)
469   Завершает вызов без значения
472 Записывает в AssetName значение FPaths::GetBaseFilename(*SaveObjectPath, true)
474 Вызывает Instance->SetFlags(RF_Standalone | RF_Public | RF_Transactional)
475 Вызывает Instance->Rename(*AssetName, Package, REN_DontCreateRedirectors)
477 Вызывает FAssetRegistryModule::AssetCreated(Instance)
```

<a id="sym-878026"></a>

## FDMContentBrowserIntegration::Integrate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 19 · prototype

```
void FDMContentBrowserIntegration::Integrate()
```

[Разбор связанной реализации](symbols-0879.md#sym-878013)

<a id="sym-878027"></a>

## FDMContentBrowserIntegration::Disintegrate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 21 · prototype

```
void FDMContentBrowserIntegration::Disintegrate()
```

[Разбор связанной реализации](symbols-0879.md#sym-878014)

<a id="sym-878028"></a>

## FDMContentBrowserIntegration::UpdateMaterialDesignerMaterialFromTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 23 · prototype

```
void FDMContentBrowserIntegration::UpdateMaterialDesignerMaterialFromTextureSet(TArray<FAssetData> InSelectedAssets,bool bInReplace)
```

[Разбор связанной реализации](symbols-0879.md#sym-878019)

<a id="sym-878029"></a>

## FDMContentBrowserIntegration::ExtendMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 29 · prototype

```
void FDMContentBrowserIntegration::ExtendMenu(FMenuBuilder & InMenuBuilder,const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-0879.md#sym-878016)

<a id="sym-878030"></a>

## FDMContentBrowserIntegration::CreateMaterialDesignerMaterialFromTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 31 · prototype

```
void FDMContentBrowserIntegration::CreateMaterialDesignerMaterialFromTextureSet(TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0879.md#sym-878017)

<a id="sym-878031"></a>

## FDMContentBrowserIntegration::OnCreateMaterialDesignerMaterialFromTextureSetComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 33 · prototype

```
void FDMContentBrowserIntegration::OnCreateMaterialDesignerMaterialFromTextureSetComplete(UDMTextureSet * InTextureSet,bool bInAccepted,FString InPath)
```

[Разбор связанной реализации](symbols-0879.md#sym-878018)

<a id="sym-878032"></a>

## FDMContentBrowserIntegration::OnUpdateMaterialDesignerMaterialFromTextureSetComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 35 · prototype

```
void FDMContentBrowserIntegration::OnUpdateMaterialDesignerMaterialFromTextureSetComplete(UDMTextureSet * InTextureSet,bool bInAccepted,bool bInReplace)
```

[Разбор связанной реализации](symbols-0879.md#sym-878020)

<a id="sym-878033"></a>

## FDMContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 37 · prototype

```
TSharedRef<FExtender> FDMContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-0879.md#sym-878021)

<a id="sym-878034"></a>

## FDMContentBrowserIntegration::CreateInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 39 · prototype

```
void FDMContentBrowserIntegration::CreateInstance(TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0879.md#sym-878023)

<a id="sym-878035"></a>

## FDMContentBrowserIntegration::CreateModelInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 41 · prototype

```
void FDMContentBrowserIntegration::CreateModelInstance(UDynamicMaterialModel * InModel)
```

[Разбор связанной реализации](symbols-0879.md#sym-878024)

<a id="sym-878036"></a>

## FDMContentBrowserIntegration::CreateMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMContentBrowserIntegration.h, строка 43 · prototype

```
void FDMContentBrowserIntegration::CreateMaterialInstance(UDynamicMaterialInstance * InInstance)
```

[Разбор связанной реализации](symbols-0879.md#sym-878025)

<a id="sym-878037"></a>

## FDMObjectMaterialProperty::FDMObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 19 · function

```
FDMObjectMaterialProperty::FDMObjectMaterialProperty()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-878038"></a>

## FDMObjectMaterialProperty::FDMObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 23 · function

```
FDMObjectMaterialProperty::FDMObjectMaterialProperty(UPrimitiveComponent * InOuter,int32 InIndex)
```

AST · строки 23–27

```
24 Инициализирует — : OuterWeak(InOuter) , Index(InIndex)
26 Пустое тело функции.
```

<a id="sym-878039"></a>

## FDMObjectMaterialProperty::FDMObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 29 · function

```
FDMObjectMaterialProperty::FDMObjectMaterialProperty(UObject * InOuter,FProperty * InProperty,int32 InIndex)
```

AST · строки 29–34

```
30 Инициализирует — : OuterWeak(InOuter) , Property(InProperty) , Index(InIndex)
33 Пустое тело функции.
```

<a id="sym-878040"></a>

## FDMObjectMaterialProperty::GetOuter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 36 · function

```
UObject * FDMObjectMaterialProperty::GetOuter() const
```

Возвращает результат OuterWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает OuterWeak.Get()
```

<a id="sym-878041"></a>

## FDMObjectMaterialProperty::GetProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 41 · function

```
FProperty * FDMObjectMaterialProperty::GetProperty() const
```

AST · строки 41–44

```
43 Возвращает Property
```

<a id="sym-878042"></a>

## FDMObjectMaterialProperty::GetIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 46 · function

```
int32 FDMObjectMaterialProperty::GetIndex() const
```

AST · строки 46–49

```
48 Возвращает Index
```

<a id="sym-878043"></a>

## FDMObjectMaterialProperty::GetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 51 · function

```
UDynamicMaterialModelBase * FDMObjectMaterialProperty::GetMaterialModelBase() const
```

AST · строки 51–59

```
53 Если (UDynamicMaterialInstance* Instance = GetMaterial())
55   Возвращает Instance->GetMaterialModelBase()
58 Возвращает nullptr
```

<a id="sym-878044"></a>

## FDMObjectMaterialProperty::GetMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 61 · function

```
UDynamicMaterialInstance * FDMObjectMaterialProperty::GetMaterial() const
```

AST · строки 61–64

```
63 Возвращает Cast<UDynamicMaterialInstance>(GetMaterialInterface())
```

<a id="sym-878045"></a>

## FDMObjectMaterialProperty::GetMaterialInterface

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 66 · function

```
UMaterialInterface * FDMObjectMaterialProperty::GetMaterialInterface() const
```

AST · строки 66–118

```
68 Объявляет — UObject* Outer = OuterWeak.Get();
70 Если (!Outer)
72   Возвращает nullptr
75 Если (Property != nullptr)
77   Объявляет — UMaterialInterface* Material = nullptr;
79   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
81     Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner);
83     Если (ObjectProperty && ObjectProperty->PropertyClass->IsChildOf(UMaterialInterface::StaticClass()))
85       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(Outer));
87       Если (ArrayHelper.IsValidIndex(Index))
89         Объявляет — void* Value = ArrayHelper.GetRawPtr(Index);
90         Записывает в Material значение *static_cast<UMaterialInterface**>(Value)
94   Иначе
96     Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
98     Если (ObjectProperty && ObjectProperty->PropertyClass->IsChildOf(UMaterialInterface::StaticClass()))
100       Вызывает Property->GetValue_InContainer(Outer, &Material)
104   Возвращает Material
106 Иначе
106   Если (Index != INDEX_NONE)
108     Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(Outer))
110       Если (Index >= 0 && Index < Component->GetNumMaterials())
112         Возвращает Component->GetMaterial(Index)
117 Возвращает nullptr
```

<a id="sym-878046"></a>

## FDMObjectMaterialProperty::SetMaterialSetterDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 120 · function

```
void FDMObjectMaterialProperty::SetMaterialSetterDelegate(const FDMSetMaterialObjectProperty & InDelegate)
```

Выполняет присваивание MaterialSetterDelegate из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в MaterialSetterDelegate значение InDelegate
```

<a id="sym-878047"></a>

## FDMObjectMaterialProperty::SetMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 125 · function

```
void FDMObjectMaterialProperty::SetMaterial(UDynamicMaterialInstance * InDynamicMaterial)
```

AST · строки 125–188

```
127 Если (MaterialSetterDelegate.IsBound())
129   Если (MaterialSetterDelegate.Execute(*this, InDynamicMaterial))
131     Завершает вызов без значения
135 Объявляет — UObject* Outer = OuterWeak.Get();
137 Если (!Outer)
139   Завершает вызов без значения
142 Если (GUndo)
144   Вызывает Outer->Modify()
147 Если (Property != nullptr)
149   Вызывает Outer->PreEditChange(Property)
151   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
153     Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner);
155     Если (ObjectProperty && ObjectProperty->PropertyClass->IsChildOf(UMaterialInterface::StaticClass()))
157       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(Outer));
159       Если (ArrayHelper.IsValidIndex(Index))
161         Записывает в *reinterpret_cast<UMaterialInterface**>(ArrayHelper.GetRawPtr(Index)) значение InDynamicMaterial
165   Иначе
167     Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
169     Если (ObjectProperty && ObjectProperty->PropertyClass->IsChildOf(UMaterialInterface::StaticClass()))
171       Вызывает Property->SetValue_InContainer(Outer, &InDynamicMaterial)
175   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
176   Вызывает Outer->PostEditChangeProperty(PropertyChangedEvent)
178 Иначе
178   Если (Index != INDEX_NONE)
180     Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(Outer))
182       Если (Index >= 0 && Index < Component->GetNumMaterials())
184         Вызывает Component->SetMaterial(Index, InDynamicMaterial)
```

<a id="sym-878048"></a>

## FDMObjectMaterialProperty::IsValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 190 · function

```
bool FDMObjectMaterialProperty::IsValid() const
```

AST · строки 190–236

```
192 Объявляет — UObject* Outer = OuterWeak.Get();
194 Если (!Outer)
196   Возвращает false
199 Если (Property != nullptr)
201   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
203     Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner);
205     Если (ObjectProperty && ObjectProperty->PropertyClass->IsChildOf(UMaterialInterface::StaticClass()))
207       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(Outer));
209       Возвращает ArrayHelper.IsValidIndex(Index)
212   Иначе
214     Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
216     Если (ObjectProperty && ObjectProperty->PropertyClass->IsChildOf(UMaterialInterface::StaticClass()))
218       Возвращает true
222   Возвращает false
224 Иначе
224   Если (Index != INDEX_NONE)
226     Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(Outer))
228       Если (Index >= 0 && Index < Component->GetNumMaterials())
230         Возвращает true
235 Возвращает false
```

<a id="sym-878049"></a>

## FDMObjectMaterialProperty::GetPropertyName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 238 · function

```
FText FDMObjectMaterialProperty::GetPropertyName(bool bInIgnoreNewStatus) const
```

AST · строки 238–304

```
240 Объявляет — UObject* Outer = OuterWeak.Get();
242 Если (!Outer)
244   Возвращает FText::GetEmpty()
247 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetMaterialModelBase();
249 Если (Property != nullptr)
251   Объявляет — FText PropertyNameText = Property->GetDisplayNameText();
253   Если (CastField<FArrayProperty>(Property))
255     Записывает в PropertyNameText значение FText::Format( LOCTEXT("PropertyNameFormatArray", "{0} [{1}]"), PropertyNameText, FText::AsNumber(Index) )
262   Если (MaterialModelBase || bInIgnoreNewStatus)
264     Возвращает FText::Format( LOCTEXT("PropertyNameFormat", "{0}"), PropertyNameText )
269   Иначе
271     Возвращает FText::Format( LOCTEXT("PropertyNameFormatNew", "{0} (Create New)"), PropertyNameText )
277 Иначе
277   Если (Index != INDEX_NONE)
279     Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(Outer))
281       Если (Index >= 0 && Index <= Component->GetNumMaterials())
283         Если (MaterialModelBase || bInIgnoreNewStatus)
285           Возвращает FText::Format( LOCTEXT("MaterialListNameFormat", "Element {0}"), FText::AsNumber(Index) )
290         Иначе
292           Возвращает FText::Format( LOCTEXT("MaterialListNameFormatNew", "Element {0} (Create New)"), FText::AsNumber(Index) )
300     Возвращает FText::GetEmpty()
303 Возвращает FText::GetEmpty()
```

<a id="sym-878050"></a>

## FDMObjectMaterialProperty::Reset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 306 · function

```
void FDMObjectMaterialProperty::Reset()
```

AST · строки 306–311

```
308 Записывает в OuterWeak значение nullptr
309 Записывает в Property значение nullptr
310 Записывает в Index значение INDEX_NONE
```

<a id="sym-878051"></a>

## FDMObjectMaterialProperty::IsProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 313 · function

```
bool FDMObjectMaterialProperty::IsProperty() const
```

AST · строки 313–316

```
315 Возвращает !!Property
```

<a id="sym-878052"></a>

## FDMObjectMaterialProperty::IsElement

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMObjectMaterialProperty.cpp, строка 318 · function

```
bool FDMObjectMaterialProperty::IsElement() const
```

Возвращает результат применения оператора ! к Property.

AST · строки 318–321

```
320 Возвращает !Property
```

<a id="sym-878053"></a>

## UDMWorldSubsystem::UDMWorldSubsystem

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMWorldSubsystem.cpp, строка 11 · function

```
UDMWorldSubsystem::UDMWorldSubsystem()
```

AST · строки 11–16

```
12 Инициализирует — : KeyframeHandler(nullptr)
15 Вызывает InvokeTabDelegate.BindWeakLambda(this, [this]() { FDMLevelEditorIntegration::InvokeTabForWorld(GetWorld()); })
```

<a id="sym-878054"></a>

## UDMWorldSubsystem::UDMWorldSubsystem::__anon21c924c30102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMWorldSubsystem.cpp, строка 15 · function

```
UDMWorldSubsystem::UDMWorldSubsystem::__anon21c924c30102()
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — [this]
15 Вызывает FDMLevelEditorIntegration::InvokeTabForWorld(GetWorld())
```

<a id="sym-878055"></a>

## UDMWorldSubsystem::ExecuteGetCustomEditorModelDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMWorldSubsystem.cpp, строка 18 · function

```
UDynamicMaterialModelBase * UDMWorldSubsystem::ExecuteGetCustomEditorModelDelegate()
```

AST · строки 18–27

```
20 Если (CustomModelEditorGetDelegate.IsBound())
22   Возвращает CustomModelEditorGetDelegate.Execute()
26 Возвращает nullptr
```

<a id="sym-878056"></a>

## UDMWorldSubsystem::ExecuteSetCustomEditorModelDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMWorldSubsystem.cpp, строка 29 · function

```
void UDMWorldSubsystem::ExecuteSetCustomEditorModelDelegate(UDynamicMaterialModelBase * InMaterialModel)
```

AST · строки 29–35

```
31 Если (!InMaterialModel || IsValid(InMaterialModel))
33   Вызывает CustomModelEditorSetDelegate.ExecuteIfBound(InMaterialModel)
```

<a id="sym-878057"></a>

## UDMWorldSubsystem::ExecuteCustomObjectPropertyEditorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMWorldSubsystem.cpp, строка 37 · function

```
void UDMWorldSubsystem::ExecuteCustomObjectPropertyEditorDelegate(const FDMObjectMaterialProperty & InObjectProperty)
```

Передаёт управление CustomObjectPropertyEditorDelegate.ExecuteIfBound с аргументами InObjectProperty. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает CustomObjectPropertyEditorDelegate.ExecuteIfBound(InObjectProperty)
```

<a id="sym-878058"></a>

## UDMWorldSubsystem::ExecuteSetCustomEditorActorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMWorldSubsystem.cpp, строка 42 · function

```
void UDMWorldSubsystem::ExecuteSetCustomEditorActorDelegate(AActor * InActor)
```

AST · строки 42–48

```
44 Если (!InActor || IsValid(InActor))
46   Вызывает CustomActorEditorDelegate.ExecuteIfBound(InActor)
```

<a id="sym-878059"></a>

## UDMWorldSubsystem::ExecuteIsValidDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMWorldSubsystem.cpp, строка 50 · function

```
bool UDMWorldSubsystem::ExecuteIsValidDelegate(UDynamicMaterialModelBase * InMaterialModel)
```

AST · строки 50–64

```
52 Если (!IsValid(InMaterialModel))
54   Возвращает false
57 Если (IsValidDelegate.IsBound())
59   Возвращает IsValidDelegate.Execute(InMaterialModel)
63 Возвращает true
```

<a id="sym-878060"></a>

## UDMWorldSubsystem::ExecuteMaterialValueSetterDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMWorldSubsystem.cpp, строка 66 · function

```
bool UDMWorldSubsystem::ExecuteMaterialValueSetterDelegate(const FDMObjectMaterialProperty & InObjectProperty,UDynamicMaterialInstance * InMaterialInstance)
```

AST · строки 66–75

```
68 Если (SetMaterialValueDelegate.IsBound())
70   Возвращает SetMaterialValueDelegate.Execute(InObjectProperty, InMaterialInstance)
74 Возвращает false
```

<a id="sym-878061"></a>

## UDMWorldSubsystem::ExecuteInvokeTabDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DMWorldSubsystem.cpp, строка 77 · function

```
void UDMWorldSubsystem::ExecuteInvokeTabDelegate()
```

Передаёт управление InvokeTabDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает InvokeTabDelegate.ExecuteIfBound()
```

<a id="sym-878062"></a>

## FDMStageEditDetailsCustomization::MakeInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Customizations/DMStageEditDetailsCustomization.cpp, строка 11 · function

```
TSharedRef<IPropertyTypeCustomization> FDMStageEditDetailsCustomization::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FDMStageEditDetailsCustomization>()
```

<a id="sym-878063"></a>

## FDMStageEditDetailsCustomization::CustomizeHeader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Customizations/DMStageEditDetailsCustomization.cpp, строка 16 · function

```
void FDMStageEditDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 16–31

```
20 Записывает в StructPropertyHandle значение InStructPropertyHandle
22 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-878064"></a>

## FDMStageEditDetailsCustomization::MakeInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Customizations/DMStageEditDetailsCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMStageEditDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0879.md#sym-878062)

<a id="sym-878065"></a>

## FDMStageEditDetailsCustomization::CustomizeHeader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Customizations/DMStageEditDetailsCustomization.h, строка 19 · prototype

```
void FDMStageEditDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0879.md#sym-878063)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-878066"></a>

## FDMStageEditDetailsCustomization::CustomizeChildren

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Customizations/DMStageEditDetailsCustomization.h, строка 22 · function

```
void FDMStageEditDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-878067"></a>

## FDMMaterialInterfaceTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.cpp, строка 10 · function

```
bool FDMMaterialInterfaceTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 10–13

```
12 Возвращает InPropertyHandle.GetNumOuterObjects() > 0
```

<a id="sym-878068"></a>

## FDMMaterialInterfaceTypeCustomizer::MakeInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.cpp, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FDMMaterialInterfaceTypeCustomizer::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FDMMaterialInterfaceTypeCustomizer>()
```

<a id="sym-878069"></a>

## FDMMaterialInterfaceTypeCustomizer::CustomizeHeader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.cpp, строка 20 · function

```
void FDMMaterialInterfaceTypeCustomizer::CustomizeHeader(TSharedRef<IPropertyHandle> EditorPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 20–33

```
23 Операция — HeaderRow.NameContent() [ EditorPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SDMDetailsPanelMaterialInterfaceWidget, EditorPropertyHandle) .ThumbnailPool(CustomizationUtils.GetThumbnailPool()) ]
```

<a id="sym-878070"></a>

## FDMMaterialInterfaceTypeCustomizer::CustomizeChildren

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.cpp, строка 35 · function

```
void FDMMaterialInterfaceTypeCustomizer::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 35–38

```
37 Пустое тело функции.
```

<a id="sym-878071"></a>

## FDMMaterialInterfaceTypeCustomizer::FDMMaterialInterfaceTypeCustomizer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.cpp, строка 40 · function

```
FDMMaterialInterfaceTypeCustomizer::FDMMaterialInterfaceTypeCustomizer()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-878072"></a>

## FDMMaterialInterfaceTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.h, строка 14 · prototype

```
bool FDMMaterialInterfaceTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878067)

Комментарий исходника

```
~ Begin IPropertyTypeIdentifier
```

<a id="sym-878073"></a>

## FDMMaterialInterfaceTypeCustomizer::MakeInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMMaterialInterfaceTypeCustomizer::MakeInstance()
```

[Разбор связанной реализации](symbols-0879.md#sym-878068)

<a id="sym-878074"></a>

## FDMMaterialInterfaceTypeCustomizer::FDMMaterialInterfaceTypeCustomizer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.h, строка 23 · prototype

```
FDMMaterialInterfaceTypeCustomizer::FDMMaterialInterfaceTypeCustomizer()
```

[Разбор связанной реализации](symbols-0879.md#sym-878071)

<a id="sym-878075"></a>

## FDMMaterialInterfaceTypeCustomizer::CustomizeHeader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.h, строка 26 · prototype

```
void FDMMaterialInterfaceTypeCustomizer::CustomizeHeader(TSharedRef<IPropertyHandle> EditorPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0879.md#sym-878069)

Комментарий исходника

```
BEGIN IPropertyTypeCustomization interface
```

<a id="sym-878076"></a>

## FDMMaterialInterfaceTypeCustomizer::CustomizeChildren

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMMaterialInterfaceTypeCustomizer.h, строка 29 · prototype

```
void FDMMaterialInterfaceTypeCustomizer::CustomizeChildren(TSharedRef<IPropertyHandle> EditorPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0879.md#sym-878070)

<a id="sym-878077"></a>

## FDMPropertyTypeCustomizer::MakeInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMPropertyTypeCustomizer.cpp, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FDMPropertyTypeCustomizer::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FDMPropertyTypeCustomizer>()
```

<a id="sym-878078"></a>

## FDMPropertyTypeCustomizer::CustomizeHeader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMPropertyTypeCustomizer.cpp, строка 15 · function

```
void FDMPropertyTypeCustomizer::CustomizeHeader(TSharedRef<IPropertyHandle> EditorPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 15–27

```
18 Операция — HeaderRow.NameContent() [ EditorPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SDMDetailsPanelTabSpawner, EditorPropertyHandle) ]
```

<a id="sym-878079"></a>

## FDMPropertyTypeCustomizer::CustomizeChildren

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMPropertyTypeCustomizer.cpp, строка 29 · function

```
void FDMPropertyTypeCustomizer::CustomizeChildren(TSharedRef<IPropertyHandle> EditorPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 29–33

```
31 Пустое тело функции.
```

<a id="sym-878080"></a>

## FDMPropertyTypeCustomizer::FDMPropertyTypeCustomizer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMPropertyTypeCustomizer.cpp, строка 35 · function

```
FDMPropertyTypeCustomizer::FDMPropertyTypeCustomizer()
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-878081"></a>

## FDMPropertyTypeCustomizer::MakeInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMPropertyTypeCustomizer.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMPropertyTypeCustomizer::MakeInstance()
```

[Разбор связанной реализации](symbols-0879.md#sym-878077)

<a id="sym-878082"></a>

## FDMPropertyTypeCustomizer::FDMPropertyTypeCustomizer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMPropertyTypeCustomizer.h, строка 14 · prototype

```
FDMPropertyTypeCustomizer::FDMPropertyTypeCustomizer()
```

[Разбор связанной реализации](symbols-0879.md#sym-878080)

<a id="sym-878083"></a>

## FDMPropertyTypeCustomizer::CustomizeHeader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMPropertyTypeCustomizer.h, строка 17 · prototype

```
void FDMPropertyTypeCustomizer::CustomizeHeader(TSharedRef<IPropertyHandle> EditorPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0879.md#sym-878078)

Комментарий исходника

```
Begin IPropertyTypeCustomization interface
```

<a id="sym-878084"></a>

## FDMPropertyTypeCustomizer::CustomizeChildren

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMPropertyTypeCustomizer.h, строка 20 · prototype

```
void FDMPropertyTypeCustomizer::CustomizeChildren(TSharedRef<IPropertyHandle> EditorPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0879.md#sym-878079)

<a id="sym-878085"></a>

## FDMValueDetailsRowExtensions::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 39 · function

```
FDMValueDetailsRowExtensions & FDMValueDetailsRowExtensions::Get()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FDMValueDetailsRowExtensions Instance;
42 Возвращает Instance
```

<a id="sym-878086"></a>

## FDMValueDetailsRowExtensions::~FDMValueDetailsRowExtensions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 45 · function

```
FDMValueDetailsRowExtensions::~FDMValueDetailsRowExtensions()
```

Передаёт управление UnregisterRowExtensions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает UnregisterRowExtensions()
```

<a id="sym-878087"></a>

## FDMValueDetailsRowExtensions::RegisterRowExtensions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 50 · function

```
void FDMValueDetailsRowExtensions::RegisterRowExtensions()
```

AST · строки 50–57

```
52 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
54 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
55 Объявляет — FOnGenerateGlobalRowExtension& RowExtensionDelegate = PropertyEditorModule.GetGlobalRowExtensionDelegate();
56 Записывает в RowExtensionHandle значение RowExtensionDelegate.AddStatic(&HandleCreatePropertyRowExtension)
```

<a id="sym-878088"></a>

## FDMValueDetailsRowExtensions::UnregisterRowExtensions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 59 · function

```
void FDMValueDetailsRowExtensions::UnregisterRowExtensions()
```

AST · строки 59–69

```
61 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
63 Если (RowExtensionHandle.IsValid() && FModuleManager::Get().IsModuleLoaded(PropertyEditorModuleName))
65   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
66   Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Remove(RowExtensionHandle)
67   Вызывает RowExtensionHandle.Reset()
```

<a id="sym-878089"></a>

## FDMValueDetailsRowExtensions::HandleCreatePropertyRowExtension

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 71 · function

```
void FDMValueDetailsRowExtensions::HandleCreatePropertyRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

AST · строки 71–94

```
73 Если (!InArgs.Property && !InArgs.PropertyHandle.IsValid())
75   Завершает вызов без значения
78 Объявляет — UToolMenus* Menus = UToolMenus::Get();
79 Вызывает check(Menus)
81 Объявляет — UToolMenu* ContextMenu = Menus->FindMenu(UE::PropertyEditor::RowContextMenuName);
83 Объявляет — static const FName DetailViewRowExtensionName = "DMValueRowExtensionContextSection";
85 Если (ContextMenu->ContainsSection(DetailViewRowExtensionName))
87   Завершает вызов без значения
90 Вызывает ContextMenu->AddDynamicSection( DetailViewRowExtensionName, FNewToolMenuDelegate::CreateStatic(&FillPropertyRightClickMenu) )
```

<a id="sym-878090"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 96 · function

```
void FDMValueDetailsRowExtensions::FillPropertyRightClickMenu(UToolMenu * InToolMenu)
```

AST · строки 96–159

```
98 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
100 Объявляет — UDetailRowMenuContext* RowMenuContext = InToolMenu->FindContext<UDetailRowMenuContext>();
102 Если (!RowMenuContext)
104   Завершает вызов без значения
107 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
109 Перебор — for (const TSharedPtr<IPropertyHandle>& ContextPropertyHandle : RowMenuContext->PropertyHandles)
111   Если (ContextPropertyHandle.IsValid())
113     Записывает в PropertyHandle значение ContextPropertyHandle
114     Выходит из ближайшего цикла или switch — break;
118 Если (!PropertyHandle.IsValid())
120   Завершает вызов без значения
123 Если (TSharedPtr<IDetailsView> DetailsView = RowMenuContext->DetailsView.Pin())
125   Если (!DetailsView->IsPropertyEditingEnabled())
127     Завершает вызов без значения
131 Если (PropertyHandle->IsEditConst() || !PropertyHandle->IsEditable())
133   Завершает вызов без значения
136 Объявляет — TArray<UObject*> Outers;
137 Вызывает PropertyHandle->GetOuterObjects(Outers)
139 Если (Outers.IsEmpty())
141   Завершает вызов без значения
144 Объявляет — static const FName MaterialDesignerMenuName = "MaterialDesigner";
145 Объявляет — static const FText MaterialDesignerSectionName = LOCTEXT("MaterialDesigner", "Material Designer");
147 Объявляет — FText CurrentParameterName;
149 Объявляет — FToolMenuSection& Section = InToolMenu->AddSection(MaterialDesignerMenuName, MaterialDesignerSectionName);
151 Если (UDMMaterialValue* Value = Cast<UDMMaterialValue>(Outers[0]))
153   Вызывает FillPropertyRightClickMenu_Value(Section, Value)
155 Иначе
155   Если (UDMTextureUV* TextureUV = Cast<UDMTextureUV>(Outers[0]))
157     Вызывает FillPropertyRightClickMenu_TextureUV(Section, TextureUV, PropertyHandle->GetProperty()->GetFName())
```

<a id="sym-878091"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 161 · function

```
void FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV(FToolMenuSection & InSection,UDMTextureUV * InTextureUV,FName InPropertyName)
```

AST · строки 161–285

```
163 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
165 Объявляет — TWeakObjectPtr<UDMTextureUV> TextureUVWeak = InTextureUV;
167 Объявляет — auto CreateParameterExposeMenuEntry = [&InSection, &TextureUVWeak, &InPropertyName](const FText& InMenuText, int32 InComponent) { FUIAction ExposeTextureUVXAction; ExposeTextureUVXAction.ExecuteAction = FExecuteAction::CreateLambda( [TextureUVWeak, InPropertyName, InComponent]() { if (UDMTextureUV* TextureUV = TextureUVWeak.Get()) { TextureUV->SetShouldExposeParameter(InPropertyName, InComponent, !TextureUV->GetShouldExposeParameter(InPropertyName, InComponent)); } }); ExposeTextureUVXAction.CanExecuteAction = FCanExecuteAction::CreateLambda( [TextureUVWeak]() { return TextureUVWeak.IsValid(); }); ExposeTextureUVXAction.GetActionCheckState = FGetActionCheckState::CreateLambda( [TextureUVWeak, InPropertyName, InComponent]() { if (UDMTextureUV* TextureUV = TextureUVWeak.Get()) { if (TextureUV->GetShouldExposeParameter(InPropertyName, InComponent)) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; }); const FName MenuNameBase = *(InPropertyName.ToString() + TEXT("Expose")); const FName MenuName = FName(MenuNameBase, InComponent); InSection.AddEntry(FToolMenuEntry::InitMenuEntry( MenuName, InMenuText, ExposeParameterToolTip, TAttribute<FSlateIcon>(), FToolUIActionChoice(ExposeTextureUVXAction), EUserInterfaceActionType::ToggleButton )); };
212 Объявляет — auto CreateParameterNameMenuEntry = [&InSection, &TextureUVWeak, &InPropertyName](const FText& InMenuText, int32 InComponent) { FNewToolMenuChoice RenameChoice(FOnGetContent::CreateLambda( [TextureUVWeak, InPropertyName, InComponent]() -> TSharedRef<SWidget> { UDMTextureUV* TextureUV = TextureUVWeak.Get(); if (!IsValid(TextureUV)) { return SNullWidget::NullWidget; } return SNew(SEditableTextBox) .Text(FText::FromName(TextureUV->GetMaterialParameterName(InPropertyName, InComponent))) .OnVerifyTextChanged_Static(&VerifyParameterName) .AllowContextMenu(false) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(100.f) .OnTextCommitted_Lambda( [TextureUVWeak, InPropertyName, InComponent](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType != ETextCommit::OnEnter) { return; } UDMTextureUV* TextureUV = TextureUVWeak.Get(); if (!IsValid(TextureUV)) { return; } FText Unused; if (!VerifyParameterName(InText, Unused)) { return; } SetTextureUVParameterName(TextureUVWeak, InPropertyName, InComponent, FName(*InText.ToString())); }); })); const FName MenuNameBase = *(InPropertyName.ToString() + TEXT("Name")); const FName MenuName = FName(MenuNameBase, InComponent); InSection.AddSubMenu( MenuName, InMenuText, SetParameterNameToolTip, RenameChoice, /* Open submenu on click */ true, TAttribute<FSlateIcon>(), /* Should close after selection */ false ); };
270 Если (InPropertyName == UDMTextureUV::NAME_Rotation)
272   Вызывает CreateParameterExposeMenuEntry(ParameterExposeMenuEntry, ComponentX)
273   Вызывает CreateParameterNameMenuEntry(ParameterNameMenuEntry, ComponentX)
276 Если (InPropertyName == UDMTextureUV::NAME_Offset || InPropertyName == UDMTextureUV::NAME_Pivot || InPropertyName == UDMTextureUV::NAME_Tiling)
280   Вызывает CreateParameterExposeMenuEntry(ParameterExposeMenuEntryX, ComponentX)
281   Вызывает CreateParameterExposeMenuEntry(ParameterExposeMenuEntryY, ComponentY)
282   Вызывает CreateParameterNameMenuEntry(ParameterNameMenuEntryX, ComponentX)
283   Вызывает CreateParameterNameMenuEntry(ParameterNameMenuEntryY, ComponentY)
```

<a id="sym-878092"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 168 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0102(const FText& InMenuText, int32 InComponent)
```

Лямбда AST · строки 168–210

```
167 Захват лямбды — [&InSection, &TextureUVWeak, &InPropertyName]
169 Объявляет — FUIAction ExposeTextureUVXAction;
170 Записывает в ExposeTextureUVXAction.ExecuteAction значение FExecuteAction::CreateLambda( [TextureUVWeak, InPropertyName, InComponent]() { if (UDMTextureUV* TextureUV = TextureUVWeak.Get()) { TextureUV->SetShouldExposeParameter(InPropertyName, InComponent, !TextureUV->GetShouldExposeParameter(InPropertyName, InComponent)); } })
179 Записывает в ExposeTextureUVXAction.CanExecuteAction значение FCanExecuteAction::CreateLambda( [TextureUVWeak]() { return TextureUVWeak.IsValid(); })
185 Записывает в ExposeTextureUVXAction.GetActionCheckState значение FGetActionCheckState::CreateLambda( [TextureUVWeak, InPropertyName, InComponent]() { if (UDMTextureUV* TextureUV = TextureUVWeak.Get()) { if (TextureUV->GetShouldExposeParameter(InPropertyName, InComponent)) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; })
199 Объявляет — const FName MenuNameBase = *(InPropertyName.ToString() + TEXT("Expose"));
200 Объявляет — const FName MenuName = FName(MenuNameBase, InComponent);
202 Вызывает InSection.AddEntry(FToolMenuEntry::InitMenuEntry( MenuName, InMenuText, ExposeParameterToolTip, TAttribute<FSlateIcon>(), FToolUIActionChoice(ExposeTextureUVXAction), EUserInterfaceActionType::ToggleButton ))
```

<a id="sym-878093"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0102::__anon7c9965bc0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 172 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0102::__anon7c9965bc0202()
```

Лямбда AST · строки 172–177

```
171 Захват лямбды — [TextureUVWeak, InPropertyName, InComponent]
173 Если (UDMTextureUV* TextureUV = TextureUVWeak.Get())
175   Вызывает TextureUV->SetShouldExposeParameter(InPropertyName, InComponent, !TextureUV->GetShouldExposeParameter(InPropertyName, InComponent))
```

<a id="sym-878094"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0102::__anon7c9965bc0302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 181 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0102::__anon7c9965bc0302()
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [TextureUVWeak]
182 Возвращает TextureUVWeak.IsValid()
```

<a id="sym-878095"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0102::__anon7c9965bc0402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 187 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0102::__anon7c9965bc0402()
```

Лямбда AST · строки 187–197

```
186 Захват лямбды — [TextureUVWeak, InPropertyName, InComponent]
188 Если (UDMTextureUV* TextureUV = TextureUVWeak.Get())
190   Если (TextureUV->GetShouldExposeParameter(InPropertyName, InComponent))
192     Возвращает ECheckBoxState::Checked
196 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-878096"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0502

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 213 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0502(const FText& InMenuText, int32 InComponent)
```

Лямбда AST · строки 213–268

```
212 Захват лямбды — [&InSection, &TextureUVWeak, &InPropertyName]
214 Объявляет — FNewToolMenuChoice RenameChoice(FOnGetContent::CreateLambda( [TextureUVWeak, InPropertyName, InComponent]() -> TSharedRef<SWidget> { UDMTextureUV* TextureUV = TextureUVWeak.Get(); if (!IsValid(TextureUV)) { return SNullWidget::NullWidget; } return SNew(SEditableTextBox) .Text(FText::FromName(TextureUV->GetMaterialParameterName(InPropertyName, InComponent))) .OnVerifyTextChanged_Static(&VerifyParameterName) .AllowContextMenu(false) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(100.f) .OnTextCommitted_Lambda( [TextureUVWeak, InPropertyName, InComponent](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType != ETextCommit::OnEnter) { return; } UDMTextureUV* TextureUV = TextureUVWeak.Get(); if (!IsValid(TextureUV)) { return; } FText Unused; if (!VerifyParameterName(InText, Unused)) { return; } SetTextureUVParameterName(TextureUVWeak, InPropertyName, InComponent, FName(*InText.ToString())); }); }));
256 Объявляет — const FName MenuNameBase = *(InPropertyName.ToString() + TEXT("Name"));
257 Объявляет — const FName MenuName = FName(MenuNameBase, InComponent);
259 Вызывает InSection.AddSubMenu( MenuName, InMenuText, SetParameterNameToolTip, RenameChoice, /* Open submenu on click */ true, TAttribute<FSlateIcon>(), /* Should close after selection */ false )
```

<a id="sym-878097"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0502::__anon7c9965bc0602

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 216 · function

```
TSharedRef<SWidget> FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0502::__anon7c9965bc0602()
```

Лямбда AST · строки 216–254

```
215 Захват лямбды — [TextureUVWeak, InPropertyName, InComponent]
217 Объявляет — UDMTextureUV* TextureUV = TextureUVWeak.Get();
219 Если (!IsValid(TextureUV))
221   Возвращает SNullWidget::NullWidget
224 Возвращает SNew(SEditableTextBox) .Text(FText::FromName(TextureUV->GetMaterialParameterName(InPropertyName, InComponent))) .OnVerifyTextChanged_Static(&VerifyParameterName) .AllowContextMenu(false) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(100.f) .OnTextCommitted_Lambda( [TextureUVWeak, InPropertyName, InComponent](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType != ETextCommit::OnEnter) { return; } UDMTextureUV* TextureUV = TextureUVWeak.Get(); if (!IsValid(TextureUV)) { return; } FText Unused; if (!VerifyParameterName(InText, Unused)) { return; } SetTextureUVParameterName(TextureUVWeak, InPropertyName, InComponent, FName(*InText.ToString())); })
```

<a id="sym-878098"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0502::__anon7c9965bc0602::__anon7c9965bc0702

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 232 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV::__anon7c9965bc0502::__anon7c9965bc0602::__anon7c9965bc0702(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 232–253

```
231 Захват лямбды — [TextureUVWeak, InPropertyName, InComponent]
233 Если (InCommitType != ETextCommit::OnEnter)
235   Завершает вызов без значения
238 Объявляет — UDMTextureUV* TextureUV = TextureUVWeak.Get();
240 Если (!IsValid(TextureUV))
242   Завершает вызов без значения
245 Объявляет — FText Unused;
247 Если (!VerifyParameterName(InText, Unused))
249   Завершает вызов без значения
252 Вызывает SetTextureUVParameterName(TextureUVWeak, InPropertyName, InComponent, FName(*InText.ToString()))
```

<a id="sym-878099"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 287 · function

```
void FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value(FToolMenuSection & InSection,UDMMaterialValue * InValue)
```

AST · строки 287–383

```
289 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
291 Объявляет — TWeakObjectPtr<UDMMaterialValue> ValueWeak = InValue;
293 Объявляет — FUIAction ExposeValueAction;
294 Записывает в ExposeValueAction.ExecuteAction значение FExecuteAction::CreateLambda( [ValueWeak]() { if (UDMMaterialValue* Value = ValueWeak.Get()) { Value->SetShouldExposeParameter(!Value->GetShouldExposeParameter()); } })
303 Записывает в ExposeValueAction.CanExecuteAction значение FCanExecuteAction::CreateLambda( [ValueWeak]() { return ValueWeak.IsValid(); })
309 Записывает в ExposeValueAction.GetActionCheckState значение FGetActionCheckState::CreateLambda( [ValueWeak]() { if (UDMMaterialValue* Value = ValueWeak.Get()) { if (Value->GetShouldExposeParameter()) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; })
323 Вызывает InSection.AddEntry(FToolMenuEntry::InitMenuEntry( "ExposeParameter", LOCTEXT("ExposeParameter", "Expose Parameter"), ExposeParameterToolTip, TAttribute<FSlateIcon>(), FToolUIActionChoice(ExposeValueAction), EUserInterfaceActionType::ToggleButton ))
332 Объявляет — FNewToolMenuChoice RenameChoice(FOnGetContent::CreateLambda( [ValueWeak]() -> TSharedRef<SWidget> { UDMMaterialValue* Value = ValueWeak.Get(); if (!IsValid(Value)) { return SNullWidget::NullWidget; } return SNew(SEditableTextBox) .Text(FText::FromName(Value->GetMaterialParameterName())) .OnVerifyTextChanged_Static(&VerifyParameterName) .AllowContextMenu(false) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(100.f) .OnTextCommitted_Lambda( [ValueWeak](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType != ETextCommit::OnEnter) { return; } UDMMaterialValue* Value = ValueWeak.Get(); if (!IsValid(Value)) { return; } FText Unused; if (!VerifyParameterName(InText, Unused)) { return; } SetValueParameterName(ValueWeak, FName(*InText.ToString())); }); }));
374 Вызывает InSection.AddSubMenu( "RenameParameter", ParameterNameMenuEntry, SetParameterNameToolTip, RenameChoice, /* Open submenu on click */ true, TAttribute<FSlateIcon>(), /* Should close after selection */ false )
```

<a id="sym-878100"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0802

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 296 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0802()
```

Лямбда AST · строки 296–301

```
295 Захват лямбды — [ValueWeak]
297 Если (UDMMaterialValue* Value = ValueWeak.Get())
299   Вызывает Value->SetShouldExposeParameter(!Value->GetShouldExposeParameter())
```

<a id="sym-878101"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0902

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 305 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0902()
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [ValueWeak]
306 Возвращает ValueWeak.IsValid()
```

<a id="sym-878102"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0a02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 311 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0a02()
```

Лямбда AST · строки 311–321

```
310 Захват лямбды — [ValueWeak]
312 Если (UDMMaterialValue* Value = ValueWeak.Get())
314   Если (Value->GetShouldExposeParameter())
316     Возвращает ECheckBoxState::Checked
320 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-878103"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0b02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 334 · function

```
TSharedRef<SWidget> FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0b02()
```

Лямбда AST · строки 334–372

```
333 Захват лямбды — [ValueWeak]
335 Объявляет — UDMMaterialValue* Value = ValueWeak.Get();
337 Если (!IsValid(Value))
339   Возвращает SNullWidget::NullWidget
342 Возвращает SNew(SEditableTextBox) .Text(FText::FromName(Value->GetMaterialParameterName())) .OnVerifyTextChanged_Static(&VerifyParameterName) .AllowContextMenu(false) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(100.f) .OnTextCommitted_Lambda( [ValueWeak](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType != ETextCommit::OnEnter) { return; } UDMMaterialValue* Value = ValueWeak.Get(); if (!IsValid(Value)) { return; } FText Unused; if (!VerifyParameterName(InText, Unused)) { return; } SetValueParameterName(ValueWeak, FName(*InText.ToString())); })
```

<a id="sym-878104"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0b02::__anon7c9965bc0c02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 350 · function

```
FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value::__anon7c9965bc0b02::__anon7c9965bc0c02(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 350–371

```
349 Захват лямбды — [ValueWeak]
351 Если (InCommitType != ETextCommit::OnEnter)
353   Завершает вызов без значения
356 Объявляет — UDMMaterialValue* Value = ValueWeak.Get();
358 Если (!IsValid(Value))
360   Завершает вызов без значения
363 Объявляет — FText Unused;
365 Если (!VerifyParameterName(InText, Unused))
367   Завершает вызов без значения
370 Вызывает SetValueParameterName(ValueWeak, FName(*InText.ToString()))
```

<a id="sym-878105"></a>

## FDMValueDetailsRowExtensions::SetValueParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 385 · function

```
void FDMValueDetailsRowExtensions::SetValueParameterName(TWeakObjectPtr<UDMMaterialValue> InValueWeak,FName InName)
```

AST · строки 385–413

```
387 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
389 Объявляет — UDMMaterialValue* Value = InValueWeak.Get();
391 Если (!Value)
393   Завершает вызов без значения
396 Если (InName.IsNone())
398   Завершает вызов без значения
401 Объявляет — const FName CurrentName = Value->GetMaterialParameterName();
403 Если (CurrentName == InName)
405   Завершает вызов без значения
408 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetParameterName", "Set Parameter Name"));
409 Вызывает Value->Modify()
410 Вызывает Value->SetParameterName(InName)
412 Вызывает UE_LOGF(LogDynamicMaterialEditor, Log, "Parameter renamed to: %ls", *Value->GetMaterialParameterName().ToString())
```

<a id="sym-878106"></a>

## FDMValueDetailsRowExtensions::SetTextureUVParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 415 · function

```
void FDMValueDetailsRowExtensions::SetTextureUVParameterName(TWeakObjectPtr<UDMTextureUV> InTextureUVWeak,FName InPropertyName,int32 InComponent,FName InName)
```

AST · строки 415–441

```
418 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
420 Объявляет — UDMTextureUV* TextureUV = InTextureUVWeak.Get();
422 Если (!TextureUV)
424   Завершает вызов без значения
427 Если (InName.IsNone())
429   Завершает вызов без значения
432 Объявляет — const FName CurrentName = TextureUV->GetMaterialParameterName(InPropertyName, InComponent);
434 Если (CurrentName == InName)
436   Завершает вызов без значения
439 Вызывает TextureUV->SetMaterialParameterName(InPropertyName, InComponent, InName)
440 Вызывает UE_LOGF(LogDynamicMaterialEditor, Log, "Parameter renamed to: %ls", *TextureUV->GetMaterialParameterName(InPropertyName, InComponent).ToString())
```

<a id="sym-878107"></a>

## FDMValueDetailsRowExtensions::VerifyParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.cpp, строка 443 · function

```
bool FDMValueDetailsRowExtensions::VerifyParameterName(const FText & InValue,FText & OutErrorText)
```

AST · строки 443–493

```
445 Объявляет — static const FText TooShortError = LOCTEXT("TooShortError", "Min 3 characters.");
446 Объявляет — static const FText TooLongError = LOCTEXT("TooLongError", "Max 50 characters.");
447 Объявляет — static const FText InvalidCharacterError = LOCTEXT("InvalidCharacterError", "Valid characters are A-Z, A-z, _ and -");
449 Объявляет — static const TArray<TPair<TCHAR, TCHAR>> ValidCharacterRanges = { {'A', 'Z'}, {'a', 'z'}, {'0', '9'}, {'-', '-'}, {'_', '_'} };
457 Объявляет — const FString ValueStr = InValue.ToString();
458 Объявляет — const int32 ValueLen = ValueStr.Len();
460 Если (ValueLen < 3)
462   Записывает в OutErrorText значение TooShortError
463   Возвращает false
466 Если (ValueLen > 50)
468   Записывает в OutErrorText значение TooLongError
469   Возвращает false
472 Цикл — for (int32 Index = 0; Index < ValueLen; ++Index)
474   Объявляет — bool bInRange = false;
476   Перебор — for (const TPair<TCHAR, TCHAR>& ValidCharacterRange : ValidCharacterRanges)
478     Если (ValueStr[Index] >= ValidCharacterRange.Key && ValueStr[Index] <= ValidCharacterRange.Value)
480       Записывает в bInRange значение true
481       Выходит из ближайшего цикла или switch — break;
485   Если (!bInRange)
487     Записывает в OutErrorText значение InvalidCharacterError
488     Возвращает false
492 Возвращает true
```

<a id="sym-878108"></a>

## FDMValueDetailsRowExtensions::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 21 · prototype

```
FDMValueDetailsRowExtensions & FDMValueDetailsRowExtensions::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878085)

<a id="sym-878109"></a>

## FDMValueDetailsRowExtensions::~FDMValueDetailsRowExtensions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 23 · prototype

```
FDMValueDetailsRowExtensions::~FDMValueDetailsRowExtensions()
```

[Разбор связанной реализации](symbols-0879.md#sym-878086)

<a id="sym-878110"></a>

## FDMValueDetailsRowExtensions::RegisterRowExtensions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 25 · prototype

```
void FDMValueDetailsRowExtensions::RegisterRowExtensions()
```

[Разбор связанной реализации](symbols-0879.md#sym-878087)

<a id="sym-878111"></a>

## FDMValueDetailsRowExtensions::UnregisterRowExtensions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 27 · prototype

```
void FDMValueDetailsRowExtensions::UnregisterRowExtensions()
```

[Разбор связанной реализации](symbols-0879.md#sym-878088)

<a id="sym-878112"></a>

## FDMValueDetailsRowExtensions::HandleCreatePropertyRowExtension

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 32 · prototype

```
void FDMValueDetailsRowExtensions::HandleCreatePropertyRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

[Разбор связанной реализации](symbols-0879.md#sym-878089)

<a id="sym-878113"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 34 · prototype

```
void FDMValueDetailsRowExtensions::FillPropertyRightClickMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878090)

<a id="sym-878114"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 36 · prototype

```
void FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_TextureUV(FToolMenuSection & InSection,UDMTextureUV * InTextureUV,FName InPropertyName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878091)

<a id="sym-878115"></a>

## FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 38 · prototype

```
void FDMValueDetailsRowExtensions::FillPropertyRightClickMenu_Value(FToolMenuSection & InSection,UDMMaterialValue * InValue)
```

[Разбор связанной реализации](symbols-0879.md#sym-878099)

<a id="sym-878116"></a>

## FDMValueDetailsRowExtensions::SetValueParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 40 · prototype

```
void FDMValueDetailsRowExtensions::SetValueParameterName(TWeakObjectPtr<UDMMaterialValue> InValueWeak,FName InName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878105)

<a id="sym-878117"></a>

## FDMValueDetailsRowExtensions::SetTextureUVParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 42 · prototype

```
void FDMValueDetailsRowExtensions::SetTextureUVParameterName(TWeakObjectPtr<UDMTextureUV> InTextureUVWeak,FName InPropertyName,int32 InComponent,FName InName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878106)

<a id="sym-878118"></a>

## FDMValueDetailsRowExtensions::VerifyParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/DMValueDetailsRowExtensions.h, строка 45 · prototype

```
bool FDMValueDetailsRowExtensions::VerifyParameterName(const FText & InValue,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0879.md#sym-878107)

<a id="sym-878119"></a>

## SDMDetailsPanelMaterialInterfaceWidget::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 19 · function

```
void SDMDetailsPanelMaterialInterfaceWidget::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 19–86

```
21 Записывает в PropertyHandle значение InPropertyHandle
23 Объявляет — TArray<UObject*> OuterObjects;
24 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
26 Если (OuterObjects.IsEmpty())
28   Завершает вызов без значения
31 Объявляет — UObject* Value = nullptr;
32 Вызывает InPropertyHandle->GetValue(Value)
34 Объявляет — UDynamicMaterialInstance* Material = GetMaterialDesignerMaterial();
36 Объявляет — FObjectPropertyBase* const ObjectProperty = CastField<FObjectPropertyBase>(PropertyHandle->GetProperty());
38 Объявляет — UClass* const ObjectClass = ObjectProperty ? ToRawPtr(ObjectProperty->PropertyClass) : ToRawPtr(UMaterialInterface::StaticClass());
42 Объявляет — TSharedRef<SVerticalBox> Container = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SObjectPropertyEntryBox) .AllowClear(true) .AllowedClass(ObjectClass) .DisplayBrowse(true) .DisplayCompactSize(false) .DisplayThumbnail(true) .DisplayUseSelected(true) .EnableContentPicker(true) .PropertyHandle(PropertyHandle) .ThumbnailPool(InArgs._ThumbnailPool) ];
60 Объявляет — const UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
62 Если (Settings && Settings->bAddDetailsPanelButton)
64   Операция — Container->AddSlot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(10.f, 5.f, 10.f, 5.f) .AutoHeight() [ SNew(SButton) .OnClicked(this, &SDMDetailsPanelMaterialInterfaceWidget::OnButtonClicked) .IsEnabled(InPropertyHandle, &IPropertyHandle::IsEditable) .Content() [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(this, &SDMDetailsPanelMaterialInterfaceWidget::GetButtonText) ] ]
82 Операция — ChildSlot [ Container ]
```

<a id="sym-878120"></a>

## SDMDetailsPanelMaterialInterfaceWidget::GetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 88 · function

```
UObject * SDMDetailsPanelMaterialInterfaceWidget::GetAsset() const
```

AST · строки 88–102

```
90 Объявляет — TArray<UObject*> OuterObjects;
91 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
93 Если (OuterObjects.IsEmpty())
95   Возвращает nullptr
98 Объявляет — UObject* Value = nullptr;
99 Вызывает PropertyHandle->GetValue(Value)
101 Возвращает Value
```

<a id="sym-878121"></a>

## SDMDetailsPanelMaterialInterfaceWidget::GetMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 104 · function

```
UDynamicMaterialInstance * SDMDetailsPanelMaterialInterfaceWidget::GetMaterialDesignerMaterial() const
```

AST · строки 104–107

```
106 Возвращает Cast<UDynamicMaterialInstance>(GetAsset())
```

<a id="sym-878122"></a>

## SDMDetailsPanelMaterialInterfaceWidget::SetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 109 · function

```
void SDMDetailsPanelMaterialInterfaceWidget::SetAsset(UObject * NewAsset)
```

AST · строки 109–120

```
111 Объявляет — TArray<UObject*> OuterObjects;
112 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
114 Если (OuterObjects.IsEmpty())
116   Завершает вызов без значения
119 Вызывает PropertyHandle->SetValueFromFormattedString(NewAsset ? NewAsset->GetPathName() : "")
```

<a id="sym-878123"></a>

## SDMDetailsPanelMaterialInterfaceWidget::SetMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 122 · function

```
void SDMDetailsPanelMaterialInterfaceWidget::SetMaterialDesignerMaterial(UDynamicMaterialInstance * InMaterial)
```

Передаёт управление SetAsset с аргументами InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает SetAsset(InMaterial)
```

<a id="sym-878124"></a>

## SDMDetailsPanelMaterialInterfaceWidget::GetButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 127 · function

```
FText SDMDetailsPanelMaterialInterfaceWidget::GetButtonText() const
```

AST · строки 127–135

```
129 Если (GetMaterialDesignerMaterial())
131   Возвращает LOCTEXT("OpenMaterialDesignerModel", "Edit with Material Designer")
134 Возвращает LOCTEXT("CreateMaterialDesignerModel", "Create with Material Designer")
```

<a id="sym-878125"></a>

## SDMDetailsPanelMaterialInterfaceWidget::OnButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 137 · function

```
FReply SDMDetailsPanelMaterialInterfaceWidget::OnButtonClicked()
```

AST · строки 137–145

```
139 Если (GetMaterialDesignerMaterial())
141   Возвращает OpenMaterialDesignerTab()
144 Возвращает CreateMaterialDesignerMaterial()
```

<a id="sym-878126"></a>

## SDMDetailsPanelMaterialInterfaceWidget::CreateMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 147 · function

```
FReply SDMDetailsPanelMaterialInterfaceWidget::CreateMaterialDesignerMaterial()
```

AST · строки 147–177

```
149 Объявляет — UDynamicMaterialInstance* Instance = GetMaterialDesignerMaterial();
152 Если (Instance)
154   Возвращает FReply::Handled()
157 Объявляет — TArray<UObject*> OuterObjects;
158 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
160 Если (OuterObjects.IsEmpty() || !IsValid(OuterObjects[0]))
162   Возвращает FReply::Handled()
165 Объявляет — const IDynamicMaterialEditorModule& MaterialDesignerModule = IDynamicMaterialEditorModule::Get();
166 Объявляет — constexpr bool bInvokeTab = true;
168 Если (FProperty* Property = PropertyHandle->GetProperty())
170   Если (Property->IsA<FObjectPropertyBase>())
172     Вызывает MaterialDesignerModule.OpenMaterialObjectProperty({OuterObjects[0], Property}, OuterObjects[0]->GetWorld(), bInvokeTab)
176 Возвращает FReply::Handled()
```

<a id="sym-878127"></a>

## SDMDetailsPanelMaterialInterfaceWidget::ClearMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 179 · function

```
FReply SDMDetailsPanelMaterialInterfaceWidget::ClearMaterialDesignerMaterial()
```

AST · строки 179–192

```
181 Объявляет — UDynamicMaterialInstance* Instance = GetMaterialDesignerMaterial();
184 Если (!Instance)
186   Возвращает FReply::Handled()
189 Вызывает SetMaterialDesignerMaterial(nullptr)
191 Возвращает FReply::Handled()
```

<a id="sym-878128"></a>

## SDMDetailsPanelMaterialInterfaceWidget::OpenMaterialDesignerTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.cpp, строка 194 · function

```
FReply SDMDetailsPanelMaterialInterfaceWidget::OpenMaterialDesignerTab()
```

AST · строки 194–238

```
196 Объявляет — UDynamicMaterialInstance* Instance = GetMaterialDesignerMaterial();
199 Если (!Instance)
201   Возвращает FReply::Handled()
204 Объявляет — const IDynamicMaterialEditorModule& MaterialDesignerModule = IDynamicMaterialEditorModule::Get();
205 Объявляет — constexpr bool bInvokeTab = true;
207 Объявляет — TArray<UObject*> Outers;
208 Вызывает PropertyHandle->GetOuterObjects(Outers)
210 Если (Outers.Num() == 0)
212   Вызывает MaterialDesignerModule.OpenMaterialModel(Instance->GetMaterialModel(), nullptr, bInvokeTab)
213   Возвращает FReply::Handled()
216 Объявляет — UWorld* OuterWorld = Outers[0]->GetWorld();
217 Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Outers[0]);
219 Если (!PrimitiveComponent)
221   Вызывает MaterialDesignerModule.OpenMaterialModel(Instance->GetMaterialModel(), OuterWorld, bInvokeTab)
222   Возвращает FReply::Handled()
225 Объявляет — const int32 NumMaterials = PrimitiveComponent->GetNumMaterials();
227 Цикл — for (int32 Index = 0; Index < NumMaterials; ++Index)
229   Если (PrimitiveComponent->GetMaterial(Index) == Instance)
231     Вызывает MaterialDesignerModule.OpenMaterialObjectProperty({PrimitiveComponent, Index}, OuterWorld, bInvokeTab)
232     Возвращает FReply::Handled()
236 Вызывает MaterialDesignerModule.OpenMaterialModel(Instance->GetMaterialModel(), OuterWorld, bInvokeTab)
237 Возвращает FReply::Handled()
```

<a id="sym-878129"></a>

## SDMDetailsPanelMaterialInterfaceWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 18 · function

```
SDMDetailsPanelMaterialInterfaceWidget::SLATE_BEGIN_ARGS(SDMDetailsPanelMaterialInterfaceWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-878130"></a>

## SDMDetailsPanelMaterialInterfaceWidget::SLATE_ARGUMENT

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 19 · prototype

```
SDMDetailsPanelMaterialInterfaceWidget::SLATE_ARGUMENT(TSharedPtr<FAssetThumbnailPool>,ThumbnailPool)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-878131"></a>

## SDMDetailsPanelMaterialInterfaceWidget::GetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 27 · prototype

```
UObject * SDMDetailsPanelMaterialInterfaceWidget::GetAsset() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878120)

<a id="sym-878132"></a>

## SDMDetailsPanelMaterialInterfaceWidget::SetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 28 · prototype

```
void SDMDetailsPanelMaterialInterfaceWidget::SetAsset(UObject * NewAsset)
```

[Разбор связанной реализации](symbols-0879.md#sym-878122)

<a id="sym-878133"></a>

## SDMDetailsPanelMaterialInterfaceWidget::GetMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 30 · prototype

```
UDynamicMaterialInstance * SDMDetailsPanelMaterialInterfaceWidget::GetMaterialDesignerMaterial() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878121)

<a id="sym-878134"></a>

## SDMDetailsPanelMaterialInterfaceWidget::SetMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 31 · prototype

```
void SDMDetailsPanelMaterialInterfaceWidget::SetMaterialDesignerMaterial(UDynamicMaterialInstance * InMaterial)
```

[Разбор связанной реализации](symbols-0879.md#sym-878123)

<a id="sym-878135"></a>

## SDMDetailsPanelMaterialInterfaceWidget::OnButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 33 · prototype

```
FReply SDMDetailsPanelMaterialInterfaceWidget::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0879.md#sym-878125)

<a id="sym-878136"></a>

## SDMDetailsPanelMaterialInterfaceWidget::CreateMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 34 · prototype

```
FReply SDMDetailsPanelMaterialInterfaceWidget::CreateMaterialDesignerMaterial()
```

[Разбор связанной реализации](symbols-0879.md#sym-878126)

<a id="sym-878137"></a>

## SDMDetailsPanelMaterialInterfaceWidget::ClearMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 35 · prototype

```
FReply SDMDetailsPanelMaterialInterfaceWidget::ClearMaterialDesignerMaterial()
```

[Разбор связанной реализации](symbols-0879.md#sym-878127)

<a id="sym-878138"></a>

## SDMDetailsPanelMaterialInterfaceWidget::OpenMaterialDesignerTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 36 · prototype

```
FReply SDMDetailsPanelMaterialInterfaceWidget::OpenMaterialDesignerTab()
```

[Разбор связанной реализации](symbols-0879.md#sym-878128)

<a id="sym-878139"></a>

## SDMDetailsPanelMaterialInterfaceWidget::GetButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelMaterialInterfaceWidget.h, строка 38 · prototype

```
FText SDMDetailsPanelMaterialInterfaceWidget::GetButtonText() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878124)

<a id="sym-878140"></a>

## SDMDetailsPanelTabSpawner::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 19 · function

```
void SDMDetailsPanelTabSpawner::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 19–78

```
21 Записывает в PropertyHandle значение InPropertyHandle
23 Объявляет — TArray<UObject*> OuterObjects;
24 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
26 Если (OuterObjects.IsEmpty())
28   Завершает вызов без значения
31 Объявляет — UObject* Value = nullptr;
32 Вызывает InPropertyHandle->GetValue(Value)
34 Объявляет — TSharedRef<SVerticalBox> Container = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(10.f, 5.f, 10.f, 5.f) [ SNew(SObjectPropertyEntryBox) .AllowClear(true) .AllowedClass(UDynamicMaterialModelBase::StaticClass()) .DisplayBrowse(true) .DisplayThumbnail(false) .DisplayCompactSize(true) .DisplayUseSelected(true) .EnableContentPicker(true) .ObjectPath(this, &SDMDetailsPanelTabSpawner::GetEditorPath) .OnObjectChanged(this, &SDMDetailsPanelTabSpawner::OnEditorChanged) ];
53 Объявляет — const UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
55 Если (Settings && Settings->bAddDetailsPanelButton)
57   Операция — Container->AddSlot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(10.f, 5.f, 10.f, 5.f) .AutoHeight() [ SNew(SButton) .OnClicked(this, &SDMDetailsPanelTabSpawner::OnButtonClicked) .Content() [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(this, &SDMDetailsPanelTabSpawner::GetButtonText) ] ]
74 Операция — ChildSlot [ Container ]
```

<a id="sym-878141"></a>

## SDMDetailsPanelTabSpawner::GetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 80 · function

```
UDynamicMaterialModelBase * SDMDetailsPanelTabSpawner::GetMaterialModelBase() const
```

AST · строки 80–94

```
82 Объявляет — TArray<UObject*> OuterObjects;
83 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
85 Если (OuterObjects.IsEmpty())
87   Возвращает nullptr
90 Объявляет — UObject* Value = nullptr;
91 Вызывает PropertyHandle->GetValue(Value)
93 Возвращает Cast<UDynamicMaterialModelBase>(Value)
```

<a id="sym-878142"></a>

## SDMDetailsPanelTabSpawner::SetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 96 · function

```
void SDMDetailsPanelTabSpawner::SetMaterialModelBase(UDynamicMaterialModelBase * InNewModel)
```

AST · строки 96–107

```
98 Объявляет — TArray<UObject*> OuterObjects;
99 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
101 Если (OuterObjects.IsEmpty())
103   Завершает вызов без значения
106 Вызывает PropertyHandle->SetValueFromFormattedString(InNewModel ? InNewModel->GetPathName() : "")
```

<a id="sym-878143"></a>

## SDMDetailsPanelTabSpawner::GetButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 109 · function

```
FText SDMDetailsPanelTabSpawner::GetButtonText() const
```

AST · строки 109–117

```
111 Если (GetMaterialModelBase())
113   Возвращает LOCTEXT("OpenMaterialDesignerModel", "Edit with Material Designer")
116 Возвращает LOCTEXT("CreateMaterialDesignerModel", "Create with Material Designer")
```

<a id="sym-878144"></a>

## SDMDetailsPanelTabSpawner::OnButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 119 · function

```
FReply SDMDetailsPanelTabSpawner::OnButtonClicked()
```

AST · строки 119–127

```
121 Если (GetMaterialModelBase())
123   Возвращает OpenDynamicMaterialModelTab()
126 Возвращает CreateDynamicMaterialModel()
```

<a id="sym-878145"></a>

## SDMDetailsPanelTabSpawner::CreateDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 129 · function

```
FReply SDMDetailsPanelTabSpawner::CreateDynamicMaterialModel()
```

AST · строки 129–159

```
131 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetMaterialModelBase();
134 Если (MaterialModelBase)
136   Возвращает FReply::Handled()
139 Объявляет — TArray<UObject*> OuterObjects;
140 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
142 Если (OuterObjects.IsEmpty() || !IsValid(OuterObjects[0]))
144   Возвращает FReply::Handled()
147 Объявляет — const IDynamicMaterialEditorModule& MaterialDesignerModule = IDynamicMaterialEditorModule::Get();
148 Объявляет — constexpr bool bInvokeTab = true;
150 Если (FProperty* Property = PropertyHandle->GetProperty())
152   Если (Property->IsA<FObjectPropertyBase>())
154     Вызывает MaterialDesignerModule.OpenMaterialObjectProperty({OuterObjects[0], Property}, OuterObjects[0]->GetWorld(), bInvokeTab)
158 Возвращает FReply::Handled()
```

<a id="sym-878146"></a>

## SDMDetailsPanelTabSpawner::ClearDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 161 · function

```
FReply SDMDetailsPanelTabSpawner::ClearDynamicMaterialModel()
```

AST · строки 161–174

```
163 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetMaterialModelBase();
166 Если (!MaterialModelBase)
168   Возвращает FReply::Handled()
171 Вызывает SetMaterialModelBase(nullptr)
173 Возвращает FReply::Handled()
```

<a id="sym-878147"></a>

## SDMDetailsPanelTabSpawner::OpenDynamicMaterialModelTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 176 · function

```
FReply SDMDetailsPanelTabSpawner::OpenDynamicMaterialModelTab()
```

AST · строки 176–190

```
178 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetMaterialModelBase();
181 Если (!MaterialModelBase)
183   Возвращает FReply::Handled()
186 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
187 Вызывает AssetTools.OpenEditorForAssets({MaterialModelBase})
189 Возвращает FReply::Handled()
```

<a id="sym-878148"></a>

## SDMDetailsPanelTabSpawner::GetEditorPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 192 · function

```
FString SDMDetailsPanelTabSpawner::GetEditorPath() const
```

AST · строки 192–197

```
194 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetMaterialModelBase();
196 Возвращает MaterialModelBase ? MaterialModelBase->GetPathName() : ""
```

<a id="sym-878149"></a>

## SDMDetailsPanelTabSpawner::OnEditorChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.cpp, строка 199 · function

```
void SDMDetailsPanelTabSpawner::OnEditorChanged(const FAssetData & InAssetData)
```

AST · строки 199–202

```
201 Вызывает SetMaterialModelBase(Cast<UDynamicMaterialModelBase>(InAssetData.GetAsset()))
```

<a id="sym-878150"></a>

## SDMDetailsPanelTabSpawner::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 17 · function

```
SDMDetailsPanelTabSpawner::SLATE_BEGIN_ARGS(SDMDetailsPanelTabSpawner)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-878151"></a>

## SDMDetailsPanelTabSpawner::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 21 · prototype

```
void SDMDetailsPanelTabSpawner::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0879.md#sym-878140)

<a id="sym-878152"></a>

## SDMDetailsPanelTabSpawner::GetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 26 · prototype

```
UDynamicMaterialModelBase * SDMDetailsPanelTabSpawner::GetMaterialModelBase() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878141)

<a id="sym-878153"></a>

## SDMDetailsPanelTabSpawner::SetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 27 · prototype

```
void SDMDetailsPanelTabSpawner::SetMaterialModelBase(UDynamicMaterialModelBase * InNewModel)
```

[Разбор связанной реализации](symbols-0879.md#sym-878142)

<a id="sym-878154"></a>

## SDMDetailsPanelTabSpawner::OnButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 29 · prototype

```
FReply SDMDetailsPanelTabSpawner::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0879.md#sym-878144)

<a id="sym-878155"></a>

## SDMDetailsPanelTabSpawner::CreateDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 30 · prototype

```
FReply SDMDetailsPanelTabSpawner::CreateDynamicMaterialModel()
```

[Разбор связанной реализации](symbols-0879.md#sym-878145)

<a id="sym-878156"></a>

## SDMDetailsPanelTabSpawner::ClearDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 31 · prototype

```
FReply SDMDetailsPanelTabSpawner::ClearDynamicMaterialModel()
```

[Разбор связанной реализации](symbols-0879.md#sym-878146)

<a id="sym-878157"></a>

## SDMDetailsPanelTabSpawner::OpenDynamicMaterialModelTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 32 · prototype

```
FReply SDMDetailsPanelTabSpawner::OpenDynamicMaterialModelTab()
```

[Разбор связанной реализации](symbols-0879.md#sym-878147)

<a id="sym-878158"></a>

## SDMDetailsPanelTabSpawner::GetButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 34 · prototype

```
FText SDMDetailsPanelTabSpawner::GetButtonText() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878143)

<a id="sym-878159"></a>

## SDMDetailsPanelTabSpawner::GetEditorPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 35 · prototype

```
FString SDMDetailsPanelTabSpawner::GetEditorPath() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878148)

<a id="sym-878160"></a>

## SDMDetailsPanelTabSpawner::OnEditorChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMDetailsPanelTabSpawner.h, строка 36 · prototype

```
void SDMDetailsPanelTabSpawner::OnEditorChanged(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0879.md#sym-878149)

<a id="sym-878161"></a>

## SDMMaterialListExtensionWidget::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 26 · function

```
void SDMMaterialListExtensionWidget::Construct(const FArguments & InArgs,const TSharedRef<FMaterialItemView> & InMaterialItemView,UPrimitiveComponent * InCurrentComponent,IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 26–54

```
29 Записывает в MaterialItemViewWeak значение InMaterialItemView
30 Записывает в CurrentComponentWeak значение InCurrentComponent
32 Если (!CurrentComponentWeak.IsValid())
34   Завершает вызов без значения
38 Операция — ChildSlot [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(SButton) .OnClicked(this, &SDMMaterialListExtensionWidget::OnButtonClicked) .Content() [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(this, &SDMMaterialListExtensionWidget::GetButtonText) ] ] ]
```

<a id="sym-878162"></a>

## SDMMaterialListExtensionWidget::GetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 56 · function

```
UObject * SDMMaterialListExtensionWidget::GetAsset() const
```

AST · строки 56–77

```
58 Объявляет — UPrimitiveComponent* CurrentComponent = CurrentComponentWeak.Get();
59 Если (!ensure(CurrentComponent))
61   Возвращает nullptr
64 Объявляет — const TSharedPtr<FMaterialItemView> MaterialItemView = MaterialItemViewWeak.Pin();
65 Если (!ensure(MaterialItemView.IsValid()))
67   Возвращает nullptr
70 Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(MaterialItemView->GetMaterialListItem().Material.Get());
71 Если (!MaterialInterface)
73   Возвращает nullptr
76 Возвращает MaterialInterface
```

<a id="sym-878163"></a>

## SDMMaterialListExtensionWidget::GetMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 79 · function

```
UDynamicMaterialInstance * SDMMaterialListExtensionWidget::GetMaterialDesignerMaterial() const
```

AST · строки 79–82

```
81 Возвращает Cast<UDynamicMaterialInstance>(GetAsset())
```

<a id="sym-878164"></a>

## SDMMaterialListExtensionWidget::SetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 84 · function

```
void SDMMaterialListExtensionWidget::SetAsset(UObject * NewAsset)
```

AST · строки 84–105

```
86 Объявляет — UPrimitiveComponent* CurrentComponent = CurrentComponentWeak.Get();
87 Если (!ensure(CurrentComponent))
89   Завершает вызов без значения
92 Объявляет — const TSharedPtr<FMaterialItemView> MaterialItemView = MaterialItemViewWeak.Pin();
93 Если (!ensure(MaterialItemView.IsValid()))
95   Завершает вызов без значения
98 Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(NewAsset);
99 Если (!MaterialInterface)
101   Завершает вызов без значения
104 Вызывает MaterialItemView->ReplaceMaterial(MaterialInterface)
```

<a id="sym-878165"></a>

## SDMMaterialListExtensionWidget::SetMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 107 · function

```
void SDMMaterialListExtensionWidget::SetMaterialDesignerMaterial(UDynamicMaterialInstance * InMaterial)
```

AST · строки 107–136

```
109 Если (MaterialItemViewWeak.IsValid())
111   Если (UPrimitiveComponent* CurrentComponent = CurrentComponentWeak.Get())
113     Если (UWorld* World = CurrentComponent->GetWorld())
115       Если (UDMWorldSubsystem* WorldSubsystem = World->GetSubsystem<UDMWorldSubsystem>())
117         Если (WorldSubsystem->GetInvokeTabDelegate().IsBound())
119           Если (WorldSubsystem->GetMaterialValueSetterDelegate().IsBound())
121             Объявляет — const FMaterialListItem& ListItem = MaterialItemViewWeak.Pin()->GetMaterialListItem();
122             Объявляет — const FDMObjectMaterialProperty MaterialProperty(CurrentComponent, ListItem.SlotIndex);
124             Если (WorldSubsystem->ExecuteMaterialValueSetterDelegate(MaterialProperty, InMaterial))
126               Завершает вызов без значения
135 Вызывает SetAsset(InMaterial)
```

<a id="sym-878166"></a>

## SDMMaterialListExtensionWidget::GetButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 138 · function

```
FText SDMMaterialListExtensionWidget::GetButtonText() const
```

AST · строки 138–146

```
140 Если (GetMaterialDesignerMaterial())
142   Возвращает LOCTEXT("OpenMaterialDesignerModel", "Edit with Material Designer")
145 Возвращает LOCTEXT("CreateMaterialDesignerModel", "Create with Material Designer")
```

<a id="sym-878167"></a>

## SDMMaterialListExtensionWidget::OnButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 148 · function

```
FReply SDMMaterialListExtensionWidget::OnButtonClicked()
```

AST · строки 148–156

```
150 Если (GetMaterialDesignerMaterial())
152   Возвращает OpenMaterialDesignerTab()
155 Возвращает CreateMaterialDesignerMaterial()
```

<a id="sym-878168"></a>

## SDMMaterialListExtensionWidget::CreateMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 158 · function

```
FReply SDMMaterialListExtensionWidget::CreateMaterialDesignerMaterial()
```

AST · строки 158–190

```
160 Объявляет — UDynamicMaterialInstance* Material = GetMaterialDesignerMaterial();
163 Если (Material)
165   Возвращает FReply::Handled()
168 Объявляет — TSharedPtr<FMaterialItemView> ListItem = MaterialItemViewWeak.Pin();
170 Если (!ListItem.IsValid())
172   Возвращает FReply::Handled()
175 Объявляет — UPrimitiveComponent* Component = CurrentComponentWeak.Get();
177 Если (!Component)
179   Возвращает FReply::Handled()
182 Объявляет — const FDMObjectMaterialProperty MaterialProperty(Component, ListItem->GetMaterialListItem().SlotIndex);
184 Объявляет — constexpr bool bInvokeTab = true;
186 Объявляет — const IDynamicMaterialEditorModule& MaterialDesignerModule = IDynamicMaterialEditorModule::Get();
187 Вызывает MaterialDesignerModule.OpenMaterialObjectProperty(MaterialProperty, Component->GetWorld(), bInvokeTab)
189 Возвращает FReply::Handled()
```

<a id="sym-878169"></a>

## SDMMaterialListExtensionWidget::ClearMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 192 · function

```
FReply SDMMaterialListExtensionWidget::ClearMaterialDesignerMaterial()
```

AST · строки 192–205

```
194 Объявляет — UDynamicMaterialInstance* Material = GetMaterialDesignerMaterial();
197 Если (!Material)
199   Возвращает FReply::Handled()
202 Вызывает SetMaterialDesignerMaterial(nullptr)
204 Возвращает FReply::Handled()
```

<a id="sym-878170"></a>

## SDMMaterialListExtensionWidget::OpenMaterialDesignerTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.cpp, строка 207 · function

```
FReply SDMMaterialListExtensionWidget::OpenMaterialDesignerTab()
```

AST · строки 207–245

```
209 Объявляет — UPrimitiveComponent* CurrentComponent = CurrentComponentWeak.Get();
210 Если (!ensure(CurrentComponent))
212   Возвращает FReply::Handled()
215 Объявляет — const TSharedPtr<FMaterialItemView> MaterialItemView = MaterialItemViewWeak.Pin();
216 Если (!ensure(MaterialItemView.IsValid()))
218   Возвращает FReply::Handled()
221 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
223   Объявляет — UDynamicMaterialInstance* MaterialInstance = Cast<UDynamicMaterialInstance>(CurrentComponent->GetMaterial(MaterialItemView->GetMaterialListItem().SlotIndex));
224   Если (!MaterialInstance)
226     Возвращает FReply::Handled()
229   Объявляет — UDynamicMaterialModelBase* MaterialModel = MaterialInstance->GetMaterialModelBase();
230   Если (!MaterialModel)
232     Возвращает FReply::Handled()
235   Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
236   Вызывает AssetTools.OpenEditorForAssets({MaterialModel->GetGeneratedMaterial()})
238   Возвращает FReply::Handled()
241 Вызывает IDynamicMaterialEditorModule::Get().OpenMaterialObjectProperty({CurrentComponent, MaterialItemView->GetMaterialListItem().SlotIndex}, CurrentComponent->GetWorld(), /* Invoke Tab */ true)
244 Возвращает FReply::Handled()
```

<a id="sym-878171"></a>

## SDMMaterialListExtensionWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 20 · function

```
SDMMaterialListExtensionWidget::SLATE_BEGIN_ARGS(SDMMaterialListExtensionWidget)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-878172"></a>

## SDMMaterialListExtensionWidget::~SDMMaterialListExtensionWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 23 · prototype

```
SLATE_END_ARGS () SDMMaterialListExtensionWidget::~SDMMaterialListExtensionWidget()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878173"></a>

## SDMMaterialListExtensionWidget::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 25 · prototype

```
void SDMMaterialListExtensionWidget::Construct(const FArguments & InArgs,const TSharedRef<FMaterialItemView> & InMaterialItemView,UPrimitiveComponent * InCurrentComponent,IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0879.md#sym-878161)

<a id="sym-878174"></a>

## SDMMaterialListExtensionWidget::GetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 32 · prototype

```
UObject * SDMMaterialListExtensionWidget::GetAsset() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878162)

<a id="sym-878175"></a>

## SDMMaterialListExtensionWidget::SetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 33 · prototype

```
void SDMMaterialListExtensionWidget::SetAsset(UObject * NewAsset)
```

[Разбор связанной реализации](symbols-0879.md#sym-878164)

<a id="sym-878176"></a>

## SDMMaterialListExtensionWidget::GetMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 35 · prototype

```
UDynamicMaterialInstance * SDMMaterialListExtensionWidget::GetMaterialDesignerMaterial() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878163)

<a id="sym-878177"></a>

## SDMMaterialListExtensionWidget::SetMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 36 · prototype

```
void SDMMaterialListExtensionWidget::SetMaterialDesignerMaterial(UDynamicMaterialInstance * InMaterial)
```

[Разбор связанной реализации](symbols-0879.md#sym-878165)

<a id="sym-878178"></a>

## SDMMaterialListExtensionWidget::OnButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 38 · prototype

```
FReply SDMMaterialListExtensionWidget::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0879.md#sym-878167)

<a id="sym-878179"></a>

## SDMMaterialListExtensionWidget::CreateMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 39 · prototype

```
FReply SDMMaterialListExtensionWidget::CreateMaterialDesignerMaterial()
```

[Разбор связанной реализации](symbols-0879.md#sym-878168)

<a id="sym-878180"></a>

## SDMMaterialListExtensionWidget::ClearMaterialDesignerMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 40 · prototype

```
FReply SDMMaterialListExtensionWidget::ClearMaterialDesignerMaterial()
```

[Разбор связанной реализации](symbols-0879.md#sym-878169)

<a id="sym-878181"></a>

## SDMMaterialListExtensionWidget::OpenMaterialDesignerTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 41 · prototype

```
FReply SDMMaterialListExtensionWidget::OpenMaterialDesignerTab()
```

[Разбор связанной реализации](symbols-0879.md#sym-878170)

<a id="sym-878182"></a>

## SDMMaterialListExtensionWidget::GetButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DetailsPanel/Widgets/SDMMaterialListExtensionWidget.h, строка 43 · prototype

```
FText SDMMaterialListExtensionWidget::GetButtonText() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878166)

<a id="sym-878183"></a>

## FDynamicMaterialEditorCommands::FDynamicMaterialEditorCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorCommands.cpp, строка 8 · function

```
FDynamicMaterialEditorCommands::FDynamicMaterialEditorCommands()
```

AST · строки 8–15

```
9 Инициализирует — : TCommands<FDynamicMaterialEditorCommands>(TEXT("MaterialDesigner") , LOCTEXT("MaterialDesigner", "MaterialDesigner") , NAME_None , FAppStyle::GetAppStyleSetName() )
14 Пустое тело функции.
```

<a id="sym-878184"></a>

## FDynamicMaterialEditorCommands::RegisterCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorCommands.cpp, строка 17 · function

```
void FDynamicMaterialEditorCommands::RegisterCommands()
```

AST · строки 17–237

```
19 Вызывает UI_COMMAND(OpenEditorSettingsWindow , "Open Material Designer Settings..." , "Opens the Material Designer settings window." , EUserInterfaceActionType::Button , FInputChord())
25 Вызывает UI_COMMAND(AddDefaultLayer , "Add Layer" , "Adds a new default texture layer at the top of the slot currently being edited." , EUserInterfaceActionType::Button , FInputChord(EKeys::Insert))
31 Вызывает UI_COMMAND(InsertDefaultLayerAbove , "Insert Layer Above" , "Inserts a new default texture layer above the selected layer in the slot currently being edited." , EUserInterfaceActionType::Button , FInputChord(EKeys::Insert, EModifierKey::Shift))
37 Вызывает UI_COMMAND(SelectLayerBaseStage , "Select Base Stage" , "Selects the base stage of the currently selected layer." , EUserInterfaceActionType::Button , FInputChord(EKeys::Comma))
43 Вызывает UI_COMMAND(SelectLayerMaskStage , "Select Mask Stage" , "Selects the mask stage of the currently selected layer." , EUserInterfaceActionType::Button , FInputChord(EKeys::Period))
49 Вызывает UI_COMMAND(MoveLayerUp , "Move Layer Up" , "Moves a layer up in the order, moving it closer to the top of the layer stack." , EUserInterfaceActionType::Button , FInputChord(EKeys::LeftBracket, EModifierKey::Alt))
55 Вызывает UI_COMMAND(MoveLayerDown , "Move Layer Down" , "Moves a layer down in the order, moving it closer to the bottom of the layer stack." , EUserInterfaceActionType::Button , FInputChord(EKeys::RightBracket, EModifierKey::Alt))
61 Вызывает UI_COMMAND(SetCustomPreviewMesh , "Custom Mesh" , "Sets the preview mesh to a custom mesh specified in the settings." , EUserInterfaceActionType::ToggleButton , FInputChord())
67 Вызывает UI_COMMAND(NavigateForward , "Navigate Forward" , "Navigates forward in the page history." , EUserInterfaceActionType::Button , FInputChord(EKeys::ThumbMouseButton2))
73 Вызывает UI_COMMAND(NavigateBack , "Navigate Back" , "Navigates back in the page history." , EUserInterfaceActionType::Button , FInputChord(EKeys::ThumbMouseButton))
79 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer1;
80 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer2;
81 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer3;
82 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer4;
83 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer5;
84 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer6;
85 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer7;
86 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer8;
87 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer9;
88 Объявляет — TSharedPtr<FUICommandInfo> SelectLayer10;
90 Вызывает UI_COMMAND(SelectLayer1 , "Select Layer 1" , "Select the first layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::One))
96 Вызывает UI_COMMAND(SelectLayer2 , "Select Layer 2" , "Select the second layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Two))
102 Вызывает UI_COMMAND(SelectLayer3 , "Select Layer 3" , "Select the third layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Three))
108 Вызывает UI_COMMAND(SelectLayer4 , "Select Layer 4" , "Select the fourth layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Four))
114 Вызывает UI_COMMAND(SelectLayer5 , "Select Layer 5" , "Select the fifth layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Five))
120 Вызывает UI_COMMAND(SelectLayer6 , "Select Layer 6" , "Select the sixth layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Six))
126 Вызывает UI_COMMAND(SelectLayer7 , "Select Layer 7" , "Select the seventh layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Seven))
132 Вызывает UI_COMMAND(SelectLayer8 , "Select Layer 8" , "Select the eighth layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Eight))
138 Вызывает UI_COMMAND(SelectLayer9 , "Select Layer 9" , "Select the ninth layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Nine))
144 Вызывает UI_COMMAND(SelectLayer10 , "Select Layer 10" , "Select the tenth layer (from the top of the stack)." , EUserInterfaceActionType::Button , FInputChord(EKeys::Zero))
150 Записывает в SelectLayers значение {SelectLayer1, SelectLayer2, SelectLayer3, SelectLayer4, SelectLayer5, SelectLayer6, SelectLayer7, SelectLayer8, SelectLayer9, SelectLayer10}
153 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity10;
154 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity20;
155 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity30;
156 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity40;
157 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity50;
158 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity60;
159 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity70;
160 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity80;
161 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity90;
162 Объявляет — TSharedPtr<FUICommandInfo> SetOpacity100;
164 Вызывает UI_COMMAND(SetOpacity10 , "Set Opacity to 10%" , "Sets the opacity of the selected layer to 10%." , EUserInterfaceActionType::Button , FInputChord())
170 Вызывает UI_COMMAND(SetOpacity20 , "Set Opacity to 20%" , "Sets the opacity of the selected layer to 20%." , EUserInterfaceActionType::Button , FInputChord())
176 Вызывает UI_COMMAND(SetOpacity30 , "Set Opacity to 30%" , "Sets the opacity of the selected layer to 30%." , EUserInterfaceActionType::Button , FInputChord())
182 Вызывает UI_COMMAND(SetOpacity40 , "Set Opacity to 40%" , "Sets the opacity of the selected layer to 40%." , EUserInterfaceActionType::Button , FInputChord())
188 Вызывает UI_COMMAND(SetOpacity50 , "Set Opacity to 50%" , "Sets the opacity of the selected layer to 50%." , EUserInterfaceActionType::Button , FInputChord())
194 Вызывает UI_COMMAND(SetOpacity60 , "Set Opacity to 60%" , "Sets the opacity of the selected layer to 60%." , EUserInterfaceActionType::Button , FInputChord())
200 Вызывает UI_COMMAND(SetOpacity70 , "Set Opacity to 70%" , "Sets the opacity of the selected layer to 70%." , EUserInterfaceActionType::Button , FInputChord())
206 Вызывает UI_COMMAND(SetOpacity80 , "Set Opacity to 80%" , "Sets the opacity of the selected layer to 80%." , EUserInterfaceActionType::Button , FInputChord())
212 Вызывает UI_COMMAND(SetOpacity90 , "Set Opacity to 90%" , "Sets the opacity of the selected layer to 90%." , EUserInterfaceActionType::Button , FInputChord())
218 Вызывает UI_COMMAND(SetOpacity100 , "Set Opacity to 100%" , "Sets the opacity of the selected layer to 100%." , EUserInterfaceActionType::Button , FInputChord())
225 Записывает в SetOpacities значение { {EKeys::One, {0.1f, SetOpacity10.ToSharedRef()}}, {EKeys::Two, {0.2f, SetOpacity20.ToSharedRef()}}, {EKeys::Three, {0.3f, SetOpacity30.ToSharedRef()}}, {EKeys::Four, {0.4f, SetOpacity40.ToSharedRef()}}, {EKeys::Five, {0.5f, SetOpacity50.ToSharedRef()}}, {EKeys::Six, {0.6f, SetOpacity60.ToSharedRef()}}, {EKeys::Seven, {0.7f, SetOpacity70.ToSharedRef()}}, {EKeys::Eight, {0.8f, SetOpacity80.ToSharedRef()}}, {EKeys::Nine, {0.9f, SetOpacity90.ToSharedRef()}}, {EKeys::Zero, {1.0f, SetOpacity100.ToSharedRef()}} }
```

<a id="sym-878185"></a>

## FDynamicMaterialEditorCommands::FDynamicMaterialEditorCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorCommands.h, строка 10 · prototype

```
FDynamicMaterialEditorCommands::FDynamicMaterialEditorCommands()
```

[Разбор связанной реализации](symbols-0879.md#sym-878183)

<a id="sym-878186"></a>

## FDynamicMaterialEditorCommands::RegisterCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorCommands.h, строка 13 · prototype

```
void FDynamicMaterialEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0879.md#sym-878184)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-878187"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY(LogDynamicMaterialEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-878188"></a>

## UE::DynamicMaterialEditor::Private::AddMaterialListWidgets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 58 · function

```
void UE::DynamicMaterialEditor::Private::AddMaterialListWidgets(const TSharedRef<FMaterialItemView> & InMaterialItemView,UActorComponent * InCurrentComponent,IDetailLayoutBuilder & InDetailBuilder,TArray<TSharedPtr<SWidget>> & OutExtensions)
```

AST · строки 58–78

```
63 Объявляет — const UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
65 Если (!Settings || !Settings->bAddDetailsPanelButton)
67   Завершает вызов без значения
70 Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(InCurrentComponent))
72   Вызывает OutExtensions.Add(SNew(SDMMaterialListExtensionWidget, InMaterialItemView, PrimitiveComponent, InDetailBuilder ))
```

<a id="sym-878189"></a>

## FDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 87 · function

```
void FDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate(UClass * InClass,FDMComponentPropertyRowGeneratorDelegate InComponentPropertyRowGeneratorDelegate)
```

Передаёт управление ComponentPropertyRowGenerators.Emplace с аргументами InClass, InComponentPropertyRowGeneratorDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает ComponentPropertyRowGenerators.Emplace(InClass, InComponentPropertyRowGeneratorDelegate)
```

<a id="sym-878190"></a>

## FDynamicMaterialEditorModule::GetComponentPropertyRowGeneratorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 92 · function

```
FDMComponentPropertyRowGeneratorDelegate FDynamicMaterialEditorModule::GetComponentPropertyRowGeneratorDelegate(UClass * InClass)
```

AST · строки 92–122

```
94 Объявляет — UClass* FoundClass = nullptr;
96 Перебор — for (const TPair<UClass*, FDMComponentPropertyRowGeneratorDelegate>& Pair : ComponentPropertyRowGenerators)
99   Если (Pair.Key == InClass)
101     Возвращает Pair.Value
104   Если (InClass->IsChildOf(Pair.Key))
107     Если (FoundClass == nullptr || Pair.Key->IsChildOf(FoundClass))
109       Записывает в FoundClass значение Pair.Key
114 Если (!FoundClass)
117   Объявляет — static FDMComponentPropertyRowGeneratorDelegate NullLambda;
118   Возвращает NullLambda
121 Возвращает ComponentPropertyRowGenerators[FoundClass]
```

<a id="sym-878191"></a>

## FDynamicMaterialEditorModule::GeneratorComponentPropertyRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 124 · function

```
void FDynamicMaterialEditorModule::GeneratorComponentPropertyRows(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 124–138

```
126 Если (!IsValid(InParams.Object))
128   Завершает вызов без значения
131 Если (InParams.ProcessedObjects.Contains(InParams.Object))
133   Завершает вызов без значения
136 Объявляет — FDMComponentPropertyRowGeneratorDelegate RowGenerator = GetComponentPropertyRowGeneratorDelegate(InParams.Object->GetClass());
137 Вызывает RowGenerator.ExecuteIfBound(InParams)
```

<a id="sym-878192"></a>

## FDynamicMaterialEditorModule::RegisterCustomMaterialPropertyGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 140 · function

```
void FDynamicMaterialEditorModule::RegisterCustomMaterialPropertyGenerator(UClass * InClass,FDMGetObjectMaterialPropertiesDelegate InGenerator)
```

AST · строки 140–148

```
142 Если (!InClass || !InGenerator.IsBound())
144   Завершает вызов без значения
147 Записывает в CustomMaterialPropertyGenerators.FindOrAdd(InClass) значение InGenerator
```

<a id="sym-878193"></a>

## FDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 150 · function

```
void FDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback(const TSharedRef<IDMOnWizardCompleteCallback> InCallback)
```

AST · строки 150–160

```
152 Вызывает OnWizardCompleteCallbacks.Add(InCallback)
154 Вызывает OnWizardCompleteCallbacks.StableSort( [](const TSharedRef<IDMOnWizardCompleteCallback>& InA, const TSharedRef<IDMOnWizardCompleteCallback>& InB) { return InA.Get() < InB.Get(); } )
```

<a id="sym-878194"></a>

## FDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback::__anonc710f71c0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 156 · function

```
FDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback::__anonc710f71c0102(const TSharedRef<IDMOnWizardCompleteCallback>& InA, const TSharedRef<IDMOnWizardCompleteCallback>& InB)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — []
157 Возвращает InA.Get() < InB.Get()
```

<a id="sym-878195"></a>

## FDynamicMaterialEditorModule::UnregisterMaterialModelCreatedCallback

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 162 · function

```
void FDynamicMaterialEditorModule::UnregisterMaterialModelCreatedCallback(const TSharedRef<IDMOnWizardCompleteCallback> InCallback)
```

Передаёт управление OnWizardCompleteCallbacks.Remove с аргументами InCallback. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает OnWizardCompleteCallbacks.Remove(InCallback)
```

<a id="sym-878196"></a>

## FDynamicMaterialEditorModule::OnWizardComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 167 · function

```
void FDynamicMaterialEditorModule::OnWizardComplete(UDynamicMaterialModel * InModel)
```

AST · строки 167–191

```
169 Если (!IsValid(InModel))
171   Завершает вызов без значения
174 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(InModel);
175 Объявляет — UObject* Outer = InModel->GetOuter();
176 Объявляет — UActorComponent* OuterComponent = InModel->GetTypedOuter<UActorComponent>();
177 Объявляет — AActor* OuterActor = InModel->GetTypedOuter<AActor>();
179 Объявляет — const FDMOnWizardCompleteCallbackParams Params = { InModel, EditorOnlyData, Outer, OuterComponent, OuterActor };
187 Перебор — for (const TSharedRef<IDMOnWizardCompleteCallback>& OnWizardCompleteCallback : OnWizardCompleteCallbacks)
189   Вызывает OnWizardCompleteCallback->OnModelCreated(Params)
```

<a id="sym-878197"></a>

## FDynamicMaterialEditorModule::GetCustomMaterialPropertyGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 193 · function

```
FDMGetObjectMaterialPropertiesDelegate FDynamicMaterialEditorModule::GetCustomMaterialPropertyGenerator(UClass * InClass)
```

AST · строки 193–204

```
195 Если (InClass)
197   Если (CustomMaterialPropertyGenerators.Contains(InClass))
199     Возвращает CustomMaterialPropertyGenerators[InClass]
203 Возвращает FDMGetObjectMaterialPropertiesDelegate()
```

<a id="sym-878198"></a>

## FDynamicMaterialEditorModule::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 206 · function

```
FDynamicMaterialEditorModule & FDynamicMaterialEditorModule::Get()
```

Границы Ctags · строки 206–209

```
208 Возвращает FModuleManager::LoadModuleChecked<FDynamicMaterialEditorModule>(ModuleName)
```

<a id="sym-878199"></a>

## FDynamicMaterialEditorModule::FDynamicMaterialEditorModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 211 · function

```
FDynamicMaterialEditorModule::FDynamicMaterialEditorModule()
```

AST · строки 211–214

```
212 Инициализирует — : CommandList(MakeShared<FUICommandList>())
213 Пустое тело функции.
```

<a id="sym-878200"></a>

## FDynamicMaterialEditorModule::StartupModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 216 · function

```
void FDynamicMaterialEditorModule::StartupModule()
```

AST · строки 216–265

```
218 Вызывает FDynamicMaterialEditorStyle::Get()
219 Вызывает FDynamicMaterialEditorCommands::Register()
220 Вызывает FDMContentBrowserIntegration::Integrate()
221 Вызывает MapCommands()
223 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
225 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(UDynamicMaterialModelEditorOnlyData::StaticClass()->GetFName() , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMPropertyTypeCustomizer::MakeInstance))
228 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(UMaterialInterface::StaticClass()->GetFName() , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMMaterialInterfaceTypeCustomizer::MakeInstance), MakeShared<FDMMaterialInterfaceTypeIdentifier>())
231 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
233 Записывает в MateriaListWidgetsDelegate значение FMaterialList::OnAddMaterialItemViewExtraBottomWidget.AddStatic(&AddMaterialListWidgets)
235 Вызывает FDMLevelEditorIntegration::Initialize()
237 Вызывает FDMMaterialModelDefaults::RegisterDefaultsDelegates()
239 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMMaterialComponent, FDMComponentPropertyRowGenerator>()
240 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMMaterialStage, FDMStagePropertyRowGenerator>()
241 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMMaterialValue, FDMMaterialValuePropertyRowGenerator>()
242 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMMaterialValueDynamic, FDMMaterialValueDynamicPropertyRowGenerator>()
243 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMTextureUV, FDMTextureUVPropertyRowGenerator>()
244 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMTextureUVDynamic, FDMTextureUVDynamicPropertyRowGenerator>()
245 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMMaterialStageThroughput, FDMThroughputPropertyRowGenerator>()
246 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMMaterialStageInputThroughput, FDMInputThroughputPropertyRowGenerator>()
247 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMMaterialEffectFunction, FDMMaterialEffectFunctionPropertyRowGenerator>()
248 Вызывает IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate<UDMMaterialStageInputFunction, FDMMaterialStageFunctionPropertyRowGenerator>()
250 Вызывает UDMMaterialValueTexture::GetDefaultRGBTexture.BindLambda([]() { const FDMDefaultMaterialPropertySlotValue& DefaultValue = UDynamicMaterialEditorSettings::Get()->GetDefaultSlotValue(EDMMaterialPropertyType::BaseColor); if (UTexture* DefaultTexture = DefaultValue.Texture.LoadSynchronous()) { return DefaultTexture; } return UDynamicMaterialEditorSettings::Get()->DefaultMask.LoadSynchronous(); })
262 Вызывает FDMValueDetailsRowExtensions::Get().RegisterRowExtensions()
264 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UDynamicMaterialInstance::StaticClass(), UDynamicMaterialInstanceThumbnailRenderer::StaticClass())
```

<a id="sym-878201"></a>

## FDynamicMaterialEditorModule::StartupModule::__anonc710f71c0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 251 · function

```
FDynamicMaterialEditorModule::StartupModule::__anonc710f71c0202()
```

Лямбда AST · строки 251–260

```
250 Захват лямбды — []
252 Объявляет — const FDMDefaultMaterialPropertySlotValue& DefaultValue = UDynamicMaterialEditorSettings::Get()->GetDefaultSlotValue(EDMMaterialPropertyType::BaseColor);
254 Если (UTexture* DefaultTexture = DefaultValue.Texture.LoadSynchronous())
256   Возвращает DefaultTexture
259 Возвращает UDynamicMaterialEditorSettings::Get()->DefaultMask.LoadSynchronous()
```

<a id="sym-878202"></a>

## FDynamicMaterialEditorModule::ShutdownModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 267 · function

```
void FDynamicMaterialEditorModule::ShutdownModule()
```

AST · строки 267–295

```
269 Вызывает FDynamicMaterialEditorCommands::Unregister()
270 Вызывает FDMContentBrowserIntegration::Disintegrate()
272 Если (FDynamicMaterialModule::AreUObjectsSafe())
274   Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
276     Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
277     Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(UDynamicMaterialModelEditorOnlyData::StaticClass()->GetFName())
280   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UDynamicMaterialInstance::StaticClass())
283 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
284 Вызывает FMaterialList::OnAddMaterialItemViewExtraBottomWidget.Remove(MateriaListWidgetsDelegate)
286 Вызывает FDMLevelEditorIntegration::Shutdown()
288 Вызывает FDMMaterialModelDefaults::UnregsiterDefaultsDelegates()
290 Вызывает UDMMaterialValueTexture::GetDefaultRGBTexture.Unbind()
292 Вызывает FDMValueDetailsRowExtensions::Get().UnregisterRowExtensions()
294 Вызывает FDMWidgetLibrary::Get().ClearData()
```

<a id="sym-878203"></a>

## FDynamicMaterialEditorModule::OpenMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 297 · function

```
void FDynamicMaterialEditorModule::OpenMaterialModel(UDynamicMaterialModelBase * InMaterialModel,UWorld * InWorld,bool bInInvokeTab) const
```

AST · строки 297–322

```
299 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
301 Если (TSharedPtr<SDMMaterialDesigner> Designer = FDMLevelEditorIntegration::GetMaterialDesignerForWorld(InWorld))
303   Если (bInInvokeTab)
305     Вызывает FDMLevelEditorIntegration::InvokeTabForWorld(InWorld)
308   Вызывает Designer->OpenMaterialModelBase(InMaterialModel)
310 Иначе
310   Если (IsValid(InWorld))
312     Если (UDMWorldSubsystem* DMWorldSubsystem = InWorld->GetSubsystem<UDMWorldSubsystem>())
314       Если (bInInvokeTab)
316         Вызывает DMWorldSubsystem->ExecuteInvokeTabDelegate()
319       Вызывает DMWorldSubsystem->ExecuteSetCustomEditorModelDelegate(InMaterialModel)
```

<a id="sym-878204"></a>

## FDynamicMaterialEditorModule::OpenMaterialObjectProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 324 · function

```
void FDynamicMaterialEditorModule::OpenMaterialObjectProperty(const FDMObjectMaterialProperty & InObjectProperty,UWorld * InWorld,bool bInInvokeTab) const
```

AST · строки 324–350

```
327 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
329 Если (TSharedPtr<SDMMaterialDesigner> Designer = FDMLevelEditorIntegration::GetMaterialDesignerForWorld(InWorld))
331   Если (bInInvokeTab)
333     Вызывает FDMLevelEditorIntegration::InvokeTabForWorld(InWorld)
336   Вызывает Designer->OpenObjectMaterialProperty(InObjectProperty)
338 Иначе
338   Если (IsValid(InWorld))
340     Если (UDMWorldSubsystem* DMWorldSubsystem = InWorld->GetSubsystem<UDMWorldSubsystem>())
342       Если (bInInvokeTab)
344         Вызывает DMWorldSubsystem->ExecuteInvokeTabDelegate()
347       Вызывает DMWorldSubsystem->ExecuteCustomObjectPropertyEditorDelegate(InObjectProperty)
```

<a id="sym-878205"></a>

## FDynamicMaterialEditorModule::OpenMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 352 · function

```
void FDynamicMaterialEditorModule::OpenMaterial(UDynamicMaterialInstance * InMaterial,UWorld * InWorld,bool bInInvokeTab) const
```

AST · строки 352–362

```
355 Если (IsValid(InMaterial))
357   Если (UDynamicMaterialModel* InstanceModel = InMaterial->GetMaterialModel())
359     Вызывает OpenMaterialModel(InstanceModel, InWorld, bInInvokeTab)
```

<a id="sym-878206"></a>

## FDynamicMaterialEditorModule::OnActorSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 364 · function

```
void FDynamicMaterialEditorModule::OnActorSelected(AActor * InActor,UWorld * InWorld,bool bInInvokeTab) const
```

AST · строки 364–389

```
366 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
368 Если (TSharedPtr<SDMMaterialDesigner> Designer = FDMLevelEditorIntegration::GetMaterialDesignerForWorld(InWorld))
370   Если (bInInvokeTab)
372     Вызывает FDMLevelEditorIntegration::InvokeTabForWorld(InWorld)
375   Вызывает Designer->OnActorSelected(InActor)
377 Иначе
377   Если (IsValid(InWorld))
379     Если (UDMWorldSubsystem* DMWorldSubsystem = InWorld->GetSubsystem<UDMWorldSubsystem>())
381       Если (bInInvokeTab)
383         Вызывает DMWorldSubsystem->ExecuteInvokeTabDelegate()
386       Вызывает DMWorldSubsystem->ExecuteSetCustomEditorActorDelegate(InActor)
```

<a id="sym-878207"></a>

## FDynamicMaterialEditorModule::ClearDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 391 · function

```
void FDynamicMaterialEditorModule::ClearDynamicMaterialModel(UWorld * InWorld) const
```

Передаёт управление OpenMaterialModel с аргументами nullptr, InWorld, /* Invoke tab */ false. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает OpenMaterialModel(nullptr, InWorld, /* Invoke tab */ false)
```

<a id="sym-878208"></a>

## FDynamicMaterialEditorModule::GetWidgetLibrary

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 396 · function

```
IDMWidgetLibrary & FDynamicMaterialEditorModule::GetWidgetLibrary() const
```

Возвращает результат FDMWidgetLibrary::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 396–399

```
398 Возвращает FDMWidgetLibrary::Get()
```

<a id="sym-878209"></a>

## FDynamicMaterialEditorModule::CreateEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 401 · function

```
TSharedRef<SWidget> FDynamicMaterialEditorModule::CreateEditor(UDynamicMaterialModelBase * InMaterialModelBase,UWorld * InAssetEditorWorld)
```

AST · строки 401–434

```
403 Объявляет — TSharedRef<SDMMaterialDesigner> NewDesigner = SNew(SDMMaterialDesigner);
404 Вызывает NewDesigner->OpenMaterialModelBase(InMaterialModelBase)
406 Если (IsValid(InAssetEditorWorld))
408   Объявляет — UDMWorldSubsystem* WorldSubsystem = InAssetEditorWorld->GetSubsystem<UDMWorldSubsystem>();
410   Если (IsValid(WorldSubsystem))
412     Вызывает WorldSubsystem->GetGetCustomEditorModelDelegate().BindSP(NewDesigner, &SDMMaterialDesigner::GetOriginalMaterialModelBase)
413     Вызывает WorldSubsystem->GetSetCustomEditorActorDelegate().BindSP(NewDesigner, &SDMMaterialDesigner::OnActorSelected)
415     Объявляет — TWeakPtr<SDMMaterialDesigner> NewDesignerWeak = NewDesigner;
417     Вызывает WorldSubsystem->GetSetCustomEditorModelDelegate().BindSPLambda( NewDesigner, [NewDesignerWeak](UDynamicMaterialModelBase* InMaterialModelBase) { NewDesignerWeak.Pin()->OpenMaterialModelBase(InMaterialModelBase); })
424     Вызывает WorldSubsystem->GetCustomObjectPropertyEditorDelegate().BindSPLambda( NewDesigner, [NewDesignerWeak](const FDMObjectMaterialProperty& InObjectProperty) { NewDesignerWeak.Pin()->OpenObjectMaterialProperty(InObjectProperty); })
433 Возвращает NewDesigner
```

<a id="sym-878210"></a>

## FDynamicMaterialEditorModule::CreateEditor::__anonc710f71c0302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 420 · function

```
FDynamicMaterialEditorModule::CreateEditor::__anonc710f71c0302(UDynamicMaterialModelBase* InMaterialModelBase)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — [NewDesignerWeak]
421 Вызывает NewDesignerWeak.Pin()->OpenMaterialModelBase(InMaterialModelBase)
```

<a id="sym-878211"></a>

## FDynamicMaterialEditorModule::CreateEditor::__anonc710f71c0402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 427 · function

```
FDynamicMaterialEditorModule::CreateEditor::__anonc710f71c0402(const FDMObjectMaterialProperty& InObjectProperty)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [NewDesignerWeak]
428 Вызывает NewDesignerWeak.Pin()->OpenObjectMaterialProperty(InObjectProperty)
```

<a id="sym-878212"></a>

## FDynamicMaterialEditorModule::OpenEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 436 · function

```
void FDynamicMaterialEditorModule::OpenEditor(UWorld * InWorld) const
```

AST · строки 436–446

```
438 Если (!IsValid(InWorld))
440   Вызывает FDMLevelEditorIntegration::InvokeTabForWorld(InWorld)
442 Иначе
442   Если (UDMWorldSubsystem* DMWorldSubsystem = InWorld->GetSubsystem<UDMWorldSubsystem>())
444     Вызывает DMWorldSubsystem->ExecuteInvokeTabDelegate()
```

<a id="sym-878213"></a>

## FDynamicMaterialEditorModule::GetOpenedMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 448 · function

```
UDynamicMaterialModelBase * FDynamicMaterialEditorModule::GetOpenedMaterialModel(UWorld * InWorld) const
```

AST · строки 448–464

```
450 Если (TSharedPtr<SDMMaterialDesigner> Designer = FDMLevelEditorIntegration::GetMaterialDesignerForWorld(InWorld))
452   Возвращает Designer->GetOriginalMaterialModelBase()
455 Если (IsValid(InWorld))
457   Если (UDMWorldSubsystem* DMWorldSubsystem = InWorld->GetSubsystem<UDMWorldSubsystem>())
459     Возвращает DMWorldSubsystem->ExecuteGetCustomEditorModelDelegate()
463 Возвращает nullptr
```

<a id="sym-878214"></a>

## FDynamicMaterialEditorModule::MapCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 466 · function

```
void FDynamicMaterialEditorModule::MapCommands()
```

AST · строки 466–476

```
468 Объявляет — const FDynamicMaterialEditorCommands& DMEditorCommands = FDynamicMaterialEditorCommands::Get();
470 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
472 Вызывает CommandList->MapAction( DMEditorCommands.OpenEditorSettingsWindow, FExecuteAction::CreateUObject(Settings, &UDynamicMaterialEditorSettings::OpenEditorSettingsWindow) )
```

<a id="sym-878215"></a>

## FDynamicMaterialEditorModule::UnmapCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 478 · function

```
void FDynamicMaterialEditorModule::UnmapCommands()
```

AST · строки 478–491

```
480 Объявляет — const FDynamicMaterialEditorCommands& DMEditorCommands = FDynamicMaterialEditorCommands::Get();
482 Объявляет — auto UnmapAction = [this](const TSharedPtr<const FUICommandInfo>& InCommandInfo) { if (CommandList->IsActionMapped(InCommandInfo)) { CommandList->UnmapAction(InCommandInfo); } };
490 Вызывает UnmapAction(DMEditorCommands.OpenEditorSettingsWindow)
```

<a id="sym-878216"></a>

## FDynamicMaterialEditorModule::UnmapCommands::__anonc710f71c0502

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.cpp, строка 483 · function

```
FDynamicMaterialEditorModule::UnmapCommands::__anonc710f71c0502(const TSharedPtr<const FUICommandInfo>& InCommandInfo)
```

Лямбда AST · строки 483–488

```
482 Захват лямбды — [this]
484 Если (CommandList->IsActionMapped(InCommandInfo))
486   Вызывает CommandList->UnmapAction(InCommandInfo)
```

<a id="sym-878217"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDynamicMaterialEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-878218"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE(FDMOnUIValueUpdate)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnUIValueUpdate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-878219"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 37 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedPtr<SWidget>,FDMCreateValueEditWidgetDelegate,const TSharedPtr<SDMMaterialComponentEditor> &,UDMMaterialValue *)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FDMCreateValueEditWidgetDelegate,const TSharedPtr<SDMMaterialComponentEditor> &,UDMMaterialValue *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-878220"></a>

## FDynamicMaterialEditorModule::GetOnUIValueUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 46 · function

```
FDMOnUIValueUpdate::RegistrationType & FDynamicMaterialEditorModule::GetOnUIValueUpdate()
```

Границы Ctags · строки 46–46

```
46 Возвращает OnUIValueUpdate
```

<a id="sym-878221"></a>

## FDynamicMaterialEditorModule::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 48 · prototype

```
FDynamicMaterialEditorModule & FDynamicMaterialEditorModule::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878198)

<a id="sym-878222"></a>

## FDynamicMaterialEditorModule::GetComponentPropertyRowGeneratorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 50 · prototype

```
FDMComponentPropertyRowGeneratorDelegate FDynamicMaterialEditorModule::GetComponentPropertyRowGeneratorDelegate(UClass * InClass)
```

[Разбор связанной реализации](symbols-0879.md#sym-878190)

<a id="sym-878223"></a>

## FDynamicMaterialEditorModule::GeneratorComponentPropertyRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 51 · prototype

```
void FDynamicMaterialEditorModule::GeneratorComponentPropertyRows(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878191)

<a id="sym-878224"></a>

## FDynamicMaterialEditorModule::GetCustomMaterialPropertyGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 53 · prototype

```
FDMGetObjectMaterialPropertiesDelegate FDynamicMaterialEditorModule::GetCustomMaterialPropertyGenerator(UClass * InClass)
```

[Разбор связанной реализации](symbols-0879.md#sym-878197)

<a id="sym-878225"></a>

## FDynamicMaterialEditorModule::CreateEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 56 · prototype

```
TSharedRef<SWidget> FDynamicMaterialEditorModule::CreateEditor(UDynamicMaterialModelBase * InMaterialModelBase,UWorld * InAssetEditorWorld)
```

[Разбор связанной реализации](symbols-0879.md#sym-878209)

Комментарий исходника

```
With a provided world, the editor will bind to the MD world subsystem to receive model changes.
```

<a id="sym-878226"></a>

## FDynamicMaterialEditorModule::FDynamicMaterialEditorModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 58 · prototype

```
FDynamicMaterialEditorModule::FDynamicMaterialEditorModule()
```

[Разбор связанной реализации](symbols-0879.md#sym-878199)

<a id="sym-878227"></a>

## FDynamicMaterialEditorModule::GetCommandList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 60 · function

```
const TSharedRef<FUICommandList> & FDynamicMaterialEditorModule::GetCommandList() const
```

Границы Ctags · строки 60–60

```
60 Возвращает CommandList
```

<a id="sym-878228"></a>

## FDynamicMaterialEditorModule::OnWizardComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 62 · prototype

```
void FDynamicMaterialEditorModule::OnWizardComplete(UDynamicMaterialModel * InModel)
```

[Разбор связанной реализации](symbols-0879.md#sym-878196)

<a id="sym-878229"></a>

## FDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 65 · prototype

```
void FDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate(UClass * InClass,FDMComponentPropertyRowGeneratorDelegate InComponentPropertyRowGeneratorDelegate)
```

[Разбор связанной реализации](symbols-0879.md#sym-878189)

Комментарий исходника

```
~ Begin IDynamicMaterialEditorModule
```

<a id="sym-878230"></a>

## FDynamicMaterialEditorModule::RegisterCustomMaterialPropertyGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 66 · prototype

```
void FDynamicMaterialEditorModule::RegisterCustomMaterialPropertyGenerator(UClass * InClass,FDMGetObjectMaterialPropertiesDelegate InGenerator)
```

[Разбор связанной реализации](symbols-0879.md#sym-878192)

<a id="sym-878231"></a>

## FDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 67 · prototype

```
void FDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback(const TSharedRef<IDMOnWizardCompleteCallback> InCallback)
```

[Разбор связанной реализации](symbols-0879.md#sym-878193)

<a id="sym-878232"></a>

## FDynamicMaterialEditorModule::UnregisterMaterialModelCreatedCallback

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 68 · prototype

```
void FDynamicMaterialEditorModule::UnregisterMaterialModelCreatedCallback(const TSharedRef<IDMOnWizardCompleteCallback> InCallback)
```

[Разбор связанной реализации](symbols-0879.md#sym-878195)

<a id="sym-878233"></a>

## FDynamicMaterialEditorModule::OpenEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 69 · prototype

```
void FDynamicMaterialEditorModule::OpenEditor(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878212)

<a id="sym-878234"></a>

## FDynamicMaterialEditorModule::GetOpenedMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 70 · prototype

```
UDynamicMaterialModelBase * FDynamicMaterialEditorModule::GetOpenedMaterialModel(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878213)

<a id="sym-878235"></a>

## FDynamicMaterialEditorModule::OpenMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 71 · prototype

```
void FDynamicMaterialEditorModule::OpenMaterialModel(UDynamicMaterialModelBase * InMaterialModel,UWorld * InWorld,bool bInInvokeTab) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878203)

<a id="sym-878236"></a>

## FDynamicMaterialEditorModule::OpenMaterialObjectProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 72 · prototype

```
void FDynamicMaterialEditorModule::OpenMaterialObjectProperty(const FDMObjectMaterialProperty & InObjectProperty,UWorld * InWorld,bool bInInvokeTab) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878204)

<a id="sym-878237"></a>

## FDynamicMaterialEditorModule::OpenMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 73 · prototype

```
void FDynamicMaterialEditorModule::OpenMaterial(UDynamicMaterialInstance * InMaterial,UWorld * InWorld,bool bInInvokeTab) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878205)

<a id="sym-878238"></a>

## FDynamicMaterialEditorModule::OnActorSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 74 · prototype

```
void FDynamicMaterialEditorModule::OnActorSelected(AActor * InActor,UWorld * InWorld,bool bInInvokeTab) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878206)

<a id="sym-878239"></a>

## FDynamicMaterialEditorModule::ClearDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 75 · prototype

```
void FDynamicMaterialEditorModule::ClearDynamicMaterialModel(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878207)

<a id="sym-878240"></a>

## FDynamicMaterialEditorModule::GetWidgetLibrary

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 76 · prototype

```
IDMWidgetLibrary & FDynamicMaterialEditorModule::GetWidgetLibrary() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878208)

<a id="sym-878241"></a>

## FDynamicMaterialEditorModule::StartupModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 80 · prototype

```
void FDynamicMaterialEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0879.md#sym-878200)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-878242"></a>

## FDynamicMaterialEditorModule::ShutdownModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 81 · prototype

```
void FDynamicMaterialEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0879.md#sym-878202)

<a id="sym-878243"></a>

## FDynamicMaterialEditorModule::MapCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 92 · prototype

```
void FDynamicMaterialEditorModule::MapCommands()
```

[Разбор связанной реализации](symbols-0879.md#sym-878214)

<a id="sym-878244"></a>

## FDynamicMaterialEditorModule::UnmapCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorModule.h, строка 93 · prototype

```
void FDynamicMaterialEditorModule::UnmapCommands()
```

[Разбор связанной реализации](symbols-0879.md#sym-878215)

<a id="sym-878245"></a>

## FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 44 · function

```
FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue()
```

AST · строки 44–48

```
45 Инициализирует — : DefaultType(EDMDefaultMaterialPropertySlotValueType::Texture) , Color(FLinearColor::White)
47 Пустое тело функции.
```

<a id="sym-878246"></a>

## FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 50 · function

```
FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue(const TSoftObjectPtr<UTexture> & InTexture)
```

AST · строки 50–55

```
51 Инициализирует — : DefaultType(EDMDefaultMaterialPropertySlotValueType::Texture) , Texture(InTexture) , Color(FLinearColor::Black)
54 Пустое тело функции.
```

<a id="sym-878247"></a>

## FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 57 · function

```
FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue(const FLinearColor & InColor)
```

AST · строки 57–61

```
58 Инициализирует — : DefaultType(EDMDefaultMaterialPropertySlotValueType::Color) , Color(InColor)
60 Пустое тело функции.
```

<a id="sym-878248"></a>

## FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 63 · function

```
FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue(EDMDefaultMaterialPropertySlotValueType InDefaultType,const TSoftObjectPtr<UTexture> & InTexture,const FLinearColor & InColor)
```

AST · строки 63–69

```
65 Инициализирует — : DefaultType(InDefaultType) , Texture(InTexture) , Color(InColor)
68 Пустое тело функции.
```

<a id="sym-878249"></a>

## FDMMaterialChannelListPreset::IsPropertyEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 71 · function

```
bool FDMMaterialChannelListPreset::IsPropertyEnabled(EDMMaterialPropertyType InProperty) const
```

AST · строки 71–127

```
73 Выбор ветви — switch (InProperty)
75   Ветка EDMMaterialPropertyType::BaseColor
76     Возвращает bBaseColor
78   Ветка EDMMaterialPropertyType::EmissiveColor
79     Возвращает bEmissive
81   Ветка EDMMaterialPropertyType::Opacity
82   Ветка EDMMaterialPropertyType::OpacityMask
83     Возвращает bOpacity
85   Ветка EDMMaterialPropertyType::Roughness
86     Возвращает bRoughness
88   Ветка EDMMaterialPropertyType::Specular
89     Возвращает bSpecular
91   Ветка EDMMaterialPropertyType::Metallic
92     Возвращает bMetallic
94   Ветка EDMMaterialPropertyType::Normal
95     Возвращает bNormal
97   Ветка EDMMaterialPropertyType::PixelDepthOffset
98     Возвращает bPixelDepthOffset
100   Ветка EDMMaterialPropertyType::WorldPositionOffset
101     Возвращает bWorldPositionOffset
103   Ветка EDMMaterialPropertyType::AmbientOcclusion
104     Возвращает bAmbientOcclusion
106   Ветка EDMMaterialPropertyType::Anisotropy
107     Возвращает bAnisotropy
109   Ветка EDMMaterialPropertyType::Refraction
110     Возвращает bRefraction
112   Ветка EDMMaterialPropertyType::Tangent
113     Возвращает bTangent
115   Ветка EDMMaterialPropertyType::Displacement
116     Возвращает bDisplacement
118   Ветка EDMMaterialPropertyType::SubsurfaceColor
119     Возвращает bSubsurfaceColor
121   Ветка EDMMaterialPropertyType::SurfaceThickness
122     Возвращает bSurfaceThickness
124   Ветка default
125     Возвращает false
```

<a id="sym-878250"></a>

## UDynamicMaterialEditorSettings::UDynamicMaterialEditorSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 129 · function

```
UDynamicMaterialEditorSettings::UDynamicMaterialEditorSettings()
```

AST · строки 129–218

```
131 Записывает в CategoryName значение TEXT("Plugins")
132 Записывает в SectionName значение TEXT("Material Designer")
134 Записывает в bFollowSelection значение true
135 Записывает в bAddDetailsPanelButton значение false
136 Записывает в bAutomaticallyCopyParametersToSourceMaterial значение true
137 Записывает в bAutomaticallyCompilePreviewMaterial значение false
138 Записывает в bAutomaticallyApplyToSourceOnPreviewCompile значение true
139 Записывает в LiveEditMode значение EDMLiveEditMode::LiveEditOn
140 Записывает в bUseLinearColorForVectors значение true
142 Вызывает ResetAllLayoutSettings()
144 Записывает в DefaultMask значение TSoftObjectPtr<UTexture>(FSoftObjectPath(TEXT("/Script/Engine.Texture2D'/Engine/EngineResources/WhiteSquareTexture.WhiteSquareTexture'")))
146 Записывает в CustomPreviewMesh значение TSoftObjectPtr<UStaticMesh>(FSoftObjectPath(TEXT("/Script/Engine.StaticMesh'/Engine/EngineMeshes/SM_MatPreviewMesh_01.SM_MatPreviewMesh_01'")))
148 Объявляет — FDMMaterialChannelListPreset Opaque;
149 Записывает в Opaque.Name значение TEXT("Opaque")
150 Записывает в Opaque.bBaseColor значение true
151 Записывает в Opaque.bEmissive значение true
152 Записывает в Opaque.DefaultBlendMode значение BLEND_Opaque
153 Записывает в Opaque.DefaultShadingModel значение EDMMaterialShadingModel::DefaultLit
154 Обновляет Opaque.UsageFlag операцией |= с EDMMaterialFlagsUsage::DMMFU_StaticMesh | EDMMaterialFlagsUsage::DMMFU_NiagaraMeshParticles
155 Обновляет Opaque.GeneralFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsGeneral::TwoSided)
157 Объявляет — FDMMaterialChannelListPreset Emissive;
158 Записывает в Emissive.Name значение TEXT("Emissive")
159 Записывает в Emissive.bEmissive значение true
160 Записывает в Emissive.DefaultBlendMode значение BLEND_Opaque
161 Записывает в Emissive.DefaultShadingModel значение EDMMaterialShadingModel::Unlit
162 Обновляет Emissive.UsageFlag операцией |= с EDMMaterialFlagsUsage::DMMFU_StaticMesh | EDMMaterialFlagsUsage::DMMFU_NiagaraMeshParticles
163 Обновляет Emissive.GeneralFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsGeneral::TwoSided)
165 Объявляет — FDMMaterialChannelListPreset Translucent;
166 Записывает в Translucent.Name значение TEXT("Translucent")
167 Записывает в Translucent.bEmissive значение true
168 Записывает в Translucent.bOpacity значение true
169 Записывает в Translucent.DefaultBlendMode значение BLEND_Translucent
170 Записывает в Translucent.DefaultShadingModel значение EDMMaterialShadingModel::Unlit
171 Обновляет Translucent.UsageFlag операцией |= с EDMMaterialFlagsUsage::DMMFU_StaticMesh | EDMMaterialFlagsUsage::DMMFU_NiagaraMeshParticles
172 Обновляет Translucent.GeneralFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsGeneral::TwoSided)
174 Объявляет — FDMMaterialChannelListPreset PBR;
175 Записывает в PBR.Name значение TEXT("PBR")
176 Записывает в PBR.bBaseColor значение true
177 Записывает в PBR.bEmissive значение true
178 Записывает в PBR.bOpacity значение true
179 Записывает в PBR.bMetallic значение true
180 Записывает в PBR.bSpecular значение true
181 Записывает в PBR.bRoughness значение true
182 Записывает в PBR.bNormal значение true
183 Записывает в PBR.bAmbientOcclusion значение true
184 Записывает в PBR.bDisplacement значение true
185 Записывает в PBR.DefaultBlendMode значение BLEND_Opaque
186 Записывает в PBR.DefaultShadingModel значение EDMMaterialShadingModel::DefaultLit
187 Обновляет PBR.UsageFlag операцией |= с EDMMaterialFlagsUsage::DMMFU_StaticMesh | EDMMaterialFlagsUsage::DMMFU_NiagaraMeshParticles
188 Обновляет PBR.GeneralFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsGeneral::TwoSided)
190 Объявляет — FDMMaterialChannelListPreset All;
191 Записывает в All.Name значение TEXT("All")
192 Записывает в All.bBaseColor значение true
193 Записывает в All.bEmissive значение true
194 Записывает в All.bOpacity значение true
195 Записывает в All.bMetallic значение true
196 Записывает в All.bSpecular значение true
197 Записывает в All.bRoughness значение true
198 Записывает в All.bNormal значение true
199 Записывает в All.bAmbientOcclusion значение true
200 Записывает в All.bAnisotropy значение true
201 Записывает в All.bPixelDepthOffset значение true
202 Записывает в All.bRefraction значение true
203 Записывает в All.bTangent значение true
204 Записывает в All.bWorldPositionOffset значение true
205 Записывает в All.bDisplacement значение true
206 Записывает в All.bSubsurfaceColor значение true
207 Записывает в All.bSurfaceThickness значение true
208 Записывает в All.DefaultBlendMode значение BLEND_Opaque
209 Записывает в All.DefaultShadingModel значение EDMMaterialShadingModel::DefaultLit
210 Обновляет All.UsageFlag операцией |= с EDMMaterialFlagsUsage::DMMFU_StaticMesh | EDMMaterialFlagsUsage::DMMFU_NiagaraMeshParticles
211 Обновляет All.GeneralFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsGeneral::TwoSided)
213 Вызывает MaterialChannelPresets.Add(PBR)
214 Вызывает MaterialChannelPresets.Add(Opaque)
215 Вызывает MaterialChannelPresets.Add(Emissive)
216 Вызывает MaterialChannelPresets.Add(Translucent)
217 Вызывает MaterialChannelPresets.Add(All)
```

<a id="sym-878251"></a>

## UDynamicMaterialEditorSettings::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 220 · function

```
UDynamicMaterialEditorSettings * UDynamicMaterialEditorSettings::Get()
```

AST · строки 220–230

```
222 Объявляет — UDynamicMaterialEditorSettings* DefaultSettings = GetMutableDefault<UDynamicMaterialEditorSettings>();
223 Объявляет — static bool bInitialized = false;
224 Если (!bInitialized)
226   Записывает в bInitialized значение true
227   Вызывает DefaultSettings->SetFlags(RF_Transactional)
229 Возвращает DefaultSettings
```

<a id="sym-878252"></a>

## UDynamicMaterialEditorSettings::IsUseLinearColorForVectorsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 232 · function

```
bool UDynamicMaterialEditorSettings::IsUseLinearColorForVectorsEnabled()
```

AST · строки 232–240

```
234 Если (const UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
236   Возвращает Settings->bUseLinearColorForVectors
239 Возвращает true
```

<a id="sym-878253"></a>

## UDynamicMaterialEditorSettings::PostInitProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 242 · function

```
void UDynamicMaterialEditorSettings::PostInitProperties()
```

AST · строки 242–262

```
244 Вызывает Super::PostInitProperties()
246 Если (!bValidatedPresets)
248   Перебор — for (FDMMaterialChannelListPreset& Preset : MaterialChannelPresets)
250     Записывает в Preset.bBaseColor значение Preset.Name != TEXT("Emissive")
251     Записывает в Preset.bEmissive значение true
254   Записывает в bValidatedPresets значение true
257 Если (!bConvertedVarsToFlags)
259   Вызывает ConvertDeprecatedVarsToFlags()
260   Записывает в bConvertedVarsToFlags значение true
```

<a id="sym-878254"></a>

## UDynamicMaterialEditorSettings::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 264 · function

```
void UDynamicMaterialEditorSettings::PreEditChange(FEditPropertyChain & InPropertyAboutToChange)
```

AST · строки 264–275

```
266 Вызывает Super::PreEditChange(InPropertyAboutToChange)
268 Вызывает PreEditPresetNames.Empty()
269 Вызывает PreEditPresetNames.Reserve(MaterialChannelPresets.Num())
271 Перебор — for (const FDMMaterialChannelListPreset& Preset : MaterialChannelPresets)
273   Вызывает PreEditPresetNames.Add(Preset.Name)
```

<a id="sym-878255"></a>

## UDynamicMaterialEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 277 · function

```
void UDynamicMaterialEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 277–307

```
279 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
281 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
283 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, Layout) || PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, bUseFullChannelNamesInTopSlimLayout) || PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, SplitterLocation) || PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, bPreviewImagesUseTextureUVs) || PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, PreviewMesh) || PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, bShowPreviewBackground) || PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, StagePreviewSize) || PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, PropertyPreviewSize))
292   Вызывает OnSettingsChanged.Broadcast(InPropertyChangedEvent)
295 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, bPreviewImagesUseTextureUVs))
297   Перебор — for (UDMMaterialComponent* Component : TObjectRange<UDMMaterialComponent>())
299     Вызывает Component->MarkComponentDirty()
303 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, MaterialChannelPresets))
305   Вызывает EnsureUniqueChannelPresetNames()
```

<a id="sym-878256"></a>

## UDynamicMaterialEditorSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 309 · function

```
void UDynamicMaterialEditorSettings::OpenEditorSettingsWindow() const
```

AST · строки 309–313

```
311 Объявляет — static ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
312 Вызывает SettingsModule.ShowViewer(GetContainerName(), CategoryName, SectionName)
```

<a id="sym-878257"></a>

## UDynamicMaterialEditorSettings::ResetAllLayoutSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 315 · function

```
void UDynamicMaterialEditorSettings::ResetAllLayoutSettings()
```

AST · строки 315–333

```
317 Записывает в Layout значение EDMMaterialEditorLayout::Top
318 Записывает в bUseFullChannelNamesInTopSlimLayout значение false
319 Записывает в SplitterLocation значение 0.5
320 Записывает в PreviewSplitterLocation значение 0.333f
321 Записывает в ThumbnailSize значение 256.f
322 Записывает в PreviewMesh значение EDMMaterialPreviewMesh::Plane
323 Записывает в bShowPreviewBackground значение true
324 Записывает в bPreviewImagesUseTextureUVs значение true
325 Записывает в bUVVisualizerVisible значение true
326 Записывает в StagePreviewSize значение 40.f
327 Записывает в PropertyPreviewSize значение 64.f
329 Объявляет — FPropertyChangedEvent PropertyChangeEvent(UDynamicMaterialEditorSettings::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, Layout) ));
332 Вызывает OnSettingsChanged.Broadcast(PropertyChangeEvent)
```

<a id="sym-878258"></a>

## UDynamicMaterialEditorSettings::GetEffectList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 335 · function

```
TArray<FDMMaterialEffectList> UDynamicMaterialEditorSettings::GetEffectList() const
```

AST · строки 335–443

```
337 Объявляет — TArray<FDMMaterialEffectList> Effects;
339 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
341 Если (!AssetRegistry)
343   Возвращает Effects
346 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
348 Если (!Plugin.IsValid())
350   Возвращает Effects
353 Объявляет — const FString PluginEffectPath = Plugin->GetMountedAssetPath() / "MaterialFunctions" / "Effects";
355 Объявляет — TArray<FName> AssetPaths = {*PluginEffectPath};
356 Вызывает AssetPaths.Append(UDynamicMaterialEditorSettings::Get()->CustomEffectsFolders)
358 Объявляет — TArray<FAssetData> Assets;
359 Вызывает AssetRegistry->GetAssetsByPaths(AssetPaths, Assets, /* bRecursive */ true, /* Only Assets on Disk */ true)
361 Объявляет — TArray<FString> AssetPathStrings;
362 Вызывает AssetPathStrings.Reserve(AssetPaths.Num())
363 Вызывает Algo::Transform(AssetPaths, AssetPathStrings, [](const FName& InElement) { return InElement.ToString(); })
365 Перебор — for (FString& AssetPathString : AssetPathStrings)
367   Если (AssetPathString.EndsWith(TEXT("/")) || AssetPathString.EndsWith(TEXT("\\")))
369     Записывает в AssetPathString значение AssetPathString.LeftChop(1)
373 Объявляет — auto FindBasePath = [&AssetPathStrings](const FString& InPath) { for (const FString& AssetPathString : AssetPathStrings) { if (InPath.StartsWith(AssetPathString)) { return AssetPathString; } } return FString(""); };
386 Перебор — for (const FAssetData& Asset : Assets)
388   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
390   Если (!AssetClass || !AssetClass->IsChildOf(UMaterialFunctionInterface::StaticClass()))
392     Переходит к следующей итерации — continue;
395   Объявляет — const FString AssetPath = Asset.GetObjectPathString();
396   Объявляет — const FString AssetBasePath = FindBasePath(AssetPath);
398   Объявляет — FString Path = AssetPath;
399   Объявляет — FString Category = "";
402   Цикл с условием — while (true)
404     Объявляет — const FString ParentPath = FPaths::GetPath(Path);
406     Если (ParentPath == AssetBasePath)
408       Записывает в Category значение Path.Mid(AssetBasePath.Len() + 1)
409       Выходит из ближайшего цикла или switch — break;
411     Иначе
411       Если (ParentPath.IsEmpty())
413         Выходит из ближайшего цикла или switch — break;
416     Записывает в Path значение ParentPath
419   Если (Category.IsEmpty())
421     Переходит к следующей итерации — continue;
424   Объявляет — FDMMaterialEffectList* EffectList = Effects.FindByPredicate( [Category](const FDMMaterialEffectList& InElement) { return InElement.Name == Category; });
430   Если (!EffectList)
432     Вызывает Effects.Add({Category, {}})
433     Записывает в EffectList значение &Effects.Last()
436   Объявляет — TSoftObjectPtr<UMaterialFunctionInterface> SoftPtr;
437   Записывает в SoftPtr значение Asset.GetSoftObjectPath()
439   Вызывает EffectList->Effects.Add(SoftPtr)
442 Возвращает Effects
```

<a id="sym-878259"></a>

## UDynamicMaterialEditorSettings::GetEffectList::__anon0166c9870102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 363 · function

```
UDynamicMaterialEditorSettings::GetEffectList::__anon0166c9870102(const FName& InElement)
```

Лямбда AST · строки 363–363

```
363 Захват лямбды — []
363 Возвращает InElement.ToString()
```

<a id="sym-878260"></a>

## UDynamicMaterialEditorSettings::GetEffectList::__anon0166c9870202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 374 · function

```
UDynamicMaterialEditorSettings::GetEffectList::__anon0166c9870202(const FString& InPath)
```

Лямбда AST · строки 374–384

```
373 Захват лямбды — [&AssetPathStrings]
375 Перебор — for (const FString& AssetPathString : AssetPathStrings)
377   Если (InPath.StartsWith(AssetPathString))
379     Возвращает AssetPathString
383 Возвращает FString("")
```

<a id="sym-878261"></a>

## UDynamicMaterialEditorSettings::GetEffectList::__anon0166c9870302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 426 · function

```
UDynamicMaterialEditorSettings::GetEffectList::__anon0166c9870302(const FDMMaterialEffectList& InElement)
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [Category]
427 Возвращает InElement.Name == Category
```

<a id="sym-878262"></a>

## UDynamicMaterialEditorSettings::GetDefaultSlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 445 · function

```
const FDMDefaultMaterialPropertySlotValue & UDynamicMaterialEditorSettings::GetDefaultSlotValue(EDMMaterialPropertyType InProperty) const
```

Границы Ctags · строки 445–482

```
447 Если (const FDMDefaultMaterialPropertySlotValue* OverridePtr = DefaultSlotValueOverrides.Find(InProperty))
449   Выбор ветви — switch (OverridePtr->DefaultType)
451     Ветка EDMDefaultMaterialPropertySlotValueType::Texture
452       Если (!OverridePtr->Texture.IsNull() && OverridePtr->Texture.LoadSynchronous())
454         Возвращает *OverridePtr
456       Выходит из ближайшего цикла или switch — break;
458     Ветка EDMDefaultMaterialPropertySlotValueType::Color
459       Возвращает *OverridePtr
463 Если (const FDMDefaultMaterialPropertySlotValue* DefaultPtr = UE::DynamicMaterialEditor::Private::DefaultSlotValues.Find(InProperty))
465   Выбор ветви — switch (DefaultPtr->DefaultType)
467     Ветка EDMDefaultMaterialPropertySlotValueType::Texture
468       Если (!DefaultPtr->Texture.IsNull() && DefaultPtr->Texture.LoadSynchronous())
470         Возвращает *DefaultPtr
472       Выходит из ближайшего цикла или switch — break;
474     Ветка EDMDefaultMaterialPropertySlotValueType::Color
475       Возвращает *DefaultPtr
479 Объявляет — static const FDMDefaultMaterialPropertySlotValue Default = {GetDefault<UDMMaterialValueFloat3RGB>()->GetValue()};
481 Возвращает Default
```

<a id="sym-878263"></a>

## UDynamicMaterialEditorSettings::GetPresetByName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 484 · function

```
const FDMMaterialChannelListPreset * UDynamicMaterialEditorSettings::GetPresetByName(FName InName) const
```

AST · строки 484–495

```
486 Перебор — for (const FDMMaterialChannelListPreset& Preset : MaterialChannelPresets)
488   Если (InName == Preset.Name)
490     Возвращает &Preset
494 Возвращает nullptr
```

<a id="sym-878264"></a>

## UDynamicMaterialEditorSettings::GetOnSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 497 · function

```
FOnFinishedChangingProperties::RegistrationType & UDynamicMaterialEditorSettings::GetOnSettingsChanged()
```

Границы Ctags · строки 497–500

```
499 Возвращает OnSettingsChanged
```

<a id="sym-878265"></a>

## UDynamicMaterialEditorSettings::EnsureUniqueChannelPresetNames

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 502 · function

```
void UDynamicMaterialEditorSettings::EnsureUniqueChannelPresetNames()
```

AST · строки 502–605

```
506 Объявляет — auto SplitName = [](FString InName, FString& OutName, int32& OutNumber) { const int32 NameLen = InName.Len(); for (int32 CharIndex = NameLen - 1; CharIndex >= 0; --CharIndex) { if (InName[CharIndex] >= '0' && InName[CharIndex] <= '9') { continue; } OutName = InName.Left(CharIndex + 1); if (CharIndex < (NameLen - 1)) { OutNumber = FCString::Atoi(*InName.Mid(CharIndex + 1)); } else { OutNumber = 0; } return; } OutName = ""; // Every char was a digit. if (NameLen > 0) { OutNumber = FCString::Atoi(*InName); } else { OutNumber = 0; } };
544 Объявляет — const int32 Count = MaterialChannelPresets.Num();
546 Цикл — for (int32 IndexBase = 0; IndexBase < Count; ++IndexBase)
549   Если (PreEditPresetNames.IsValidIndex(IndexBase) && PreEditPresetNames[IndexBase] == MaterialChannelPresets[IndexBase].Name)
551     Переходит к следующей итерации — continue;
554   Цикл — for (int32 IndexCheck = 0; IndexCheck < Count; ++IndexCheck)
556     Если (IndexCheck == IndexBase)
558       Переходит к следующей итерации — continue;
561     Объявляет — const bool bEqual = MaterialChannelPresets[IndexBase].Name.IsEqual( MaterialChannelPresets[IndexCheck].Name, ENameCase::IgnoreCase, /* Check number */ false );
567     Если (!bEqual)
569       Переходит к следующей итерации — continue;
572     Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Duplicate channel list preset name detected.")
574     Объявляет — FString BaseName;
575     Объявляет — int32 NumberSuffix;
576     Вызывает SplitName(MaterialChannelPresets[IndexBase].Name.GetPlainNameString(), BaseName, NumberSuffix)
578     Если (NumberSuffix < 2)
580       Записывает в NumberSuffix значение 2
583     Цикл — for (int32 IndexSameNameCheck = 0; IndexSameNameCheck < Count; ++IndexSameNameCheck)
585       Если (IndexSameNameCheck == IndexBase)
587         Переходит к следующей итерации — continue;
590       Объявляет — FString BaseNameCheck;
591       Объявляет — int32 NumberSuffixCheck;
592       Вызывает SplitName(MaterialChannelPresets[IndexSameNameCheck].Name.GetPlainNameString(), BaseNameCheck, NumberSuffixCheck)
594       Если (BaseNameCheck.Equals(BaseName, ESearchCase::IgnoreCase))
596         Записывает в NumberSuffix значение FMath::Max(NumberSuffix, NumberSuffixCheck + 1)
600     Записывает в MaterialChannelPresets[IndexBase].Name значение *(BaseName + FString::FromInt(NumberSuffix))
604 Вызывает PreEditPresetNames.Empty()
```

<a id="sym-878266"></a>

## UDynamicMaterialEditorSettings::EnsureUniqueChannelPresetNames::__anon0166c9870402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 507 · function

```
UDynamicMaterialEditorSettings::EnsureUniqueChannelPresetNames::__anon0166c9870402(FString InName, FString& OutName, int32& OutNumber)
```

Лямбда AST · строки 507–542

```
506 Захват лямбды — []
508 Объявляет — const int32 NameLen = InName.Len();
510 Цикл — for (int32 CharIndex = NameLen - 1; CharIndex >= 0; --CharIndex)
512   Если (InName[CharIndex] >= '0' && InName[CharIndex] <= '9')
514     Переходит к следующей итерации — continue;
517   Записывает в OutName значение InName.Left(CharIndex + 1)
519   Если (CharIndex < (NameLen - 1))
521     Записывает в OutNumber значение FCString::Atoi(*InName.Mid(CharIndex + 1))
523   Иначе
525     Записывает в OutNumber значение 0
528   Завершает вызов без значения
531 Записывает в OutName значение ""
534 Если (NameLen > 0)
536   Записывает в OutNumber значение FCString::Atoi(*InName)
538 Иначе
540   Записывает в OutNumber значение 0
```

<a id="sym-878267"></a>

## UDynamicMaterialEditorSettings::ConvertDeprecatedVarsToFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.cpp, строка 607 · function

```
void UDynamicMaterialEditorSettings::ConvertDeprecatedVarsToFlags()
```

AST с фрагментами · строки 607–625

```
609 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (FDMMaterialChannelListPreset& Preset : MaterialChannelPresets)
613 Если (Preset.bDefaultTwoSided_DEPRECATED)
615   Обновляет Preset.GeneralFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsGeneral::TwoSided)
618 Если (Preset.bDefaultAnimated_DEPRECATED)
620   Обновляет Preset.MotionFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsMotion::PixelAnimation)
624 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-878268"></a>

## FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 44 · prototype

```
FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue()
```

[Разбор связанной реализации](symbols-0879.md#sym-878245)

<a id="sym-878269"></a>

## FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 45 · prototype

```
FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue(const TSoftObjectPtr<UTexture> & InTexture)
```

[Разбор связанной реализации](symbols-0879.md#sym-878246)

<a id="sym-878270"></a>

## FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 46 · prototype

```
FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0879.md#sym-878247)

<a id="sym-878271"></a>

## FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 47 · prototype

```
FDMDefaultMaterialPropertySlotValue::FDMDefaultMaterialPropertySlotValue(EDMDefaultMaterialPropertySlotValueType InDefaultType,const TSoftObjectPtr<UTexture> & InTexture,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0879.md#sym-878248)

<a id="sym-878272"></a>

## FDMMaterialChannelListPreset::IsPropertyEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 146 · prototype

```
bool FDMMaterialChannelListPreset::IsPropertyEnabled(EDMMaterialPropertyType InProperty) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878249)

<a id="sym-878273"></a>

## FDMMaterialChannelListPreset::FDMMaterialChannelListPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 160 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDMMaterialChannelListPreset::FDMMaterialChannelListPreset()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878274"></a>

## FDMMaterialChannelListPreset::FDMMaterialChannelListPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 161 · prototype

```
FDMMaterialChannelListPreset::FDMMaterialChannelListPreset(const FDMMaterialChannelListPreset &)
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878275"></a>

## FDMMaterialChannelListPreset::FDMMaterialChannelListPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 162 · prototype

```
FDMMaterialChannelListPreset::FDMMaterialChannelListPreset(FDMMaterialChannelListPreset &&)
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878276"></a>

## FDMMaterialChannelListPreset::operator =

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 163 · prototype

```
FDMMaterialChannelListPreset & FDMMaterialChannelListPreset::operator =(const FDMMaterialChannelListPreset &)
```

Явное объявление · строки 163–163

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-878277"></a>

## FDMMaterialChannelListPreset::operator =

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 164 · prototype

```
FDMMaterialChannelListPreset & FDMMaterialChannelListPreset::operator =(FDMMaterialChannelListPreset &&)
```

Явное объявление · строки 164–164

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-878278"></a>

## UDynamicMaterialEditorSettings::UDynamicMaterialEditorSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 226 · prototype

```
UDynamicMaterialEditorSettings::UDynamicMaterialEditorSettings()
```

[Разбор связанной реализации](symbols-0879.md#sym-878250)

<a id="sym-878279"></a>

## UDynamicMaterialEditorSettings::~UDynamicMaterialEditorSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 227 · prototype

```
UDynamicMaterialEditorSettings::~UDynamicMaterialEditorSettings()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878280"></a>

## UDynamicMaterialEditorSettings::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 229 · prototype

```
DLLEXPORT UDynamicMaterialEditorSettings * UDynamicMaterialEditorSettings::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 259](symbols-0879.md#sym-878201)

<a id="sym-878281"></a>

## UDynamicMaterialEditorSettings::ShouldAutomaticallyCopyParametersToSourceMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 271 · function

```
bool UDynamicMaterialEditorSettings::ShouldAutomaticallyCopyParametersToSourceMaterial() const
```

AST · строки 271–279

```
273 Если (ShouldAutomaticallyApplyToSourceOnPreviewCompile())
275   Возвращает true
278 Возвращает bAutomaticallyCopyParametersToSourceMaterial
```

<a id="sym-878282"></a>

## UDynamicMaterialEditorSettings::ShouldAutomaticallyCompilePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 282 · function

```
bool UDynamicMaterialEditorSettings::ShouldAutomaticallyCompilePreviewMaterial() const
```

AST · строки 282–295

```
284 Выбор ветви — switch (LiveEditMode)
286   Ветка EDMLiveEditMode::LiveEditOff
287     Возвращает false
289   Ветка EDMLiveEditMode::LiveEditOn
290     Возвращает true
292   Ветка default
293     Возвращает bAutomaticallyCompilePreviewMaterial
```

<a id="sym-878283"></a>

## UDynamicMaterialEditorSettings::ShouldAutomaticallyApplyToSourceOnPreviewCompile

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 298 · function

```
bool UDynamicMaterialEditorSettings::ShouldAutomaticallyApplyToSourceOnPreviewCompile() const
```

AST · строки 298–311

```
300 Выбор ветви — switch (LiveEditMode)
302   Ветка EDMLiveEditMode::LiveEditOff
303     Возвращает false
305   Ветка EDMLiveEditMode::LiveEditOn
306     Возвращает true
308   Ветка default
309     Возвращает bAutomaticallyApplyToSourceOnPreviewCompile
```

<a id="sym-878284"></a>

## UDynamicMaterialEditorSettings::IsUseLinearColorForVectorsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 395 · prototype

```
bool UDynamicMaterialEditorSettings::IsUseLinearColorForVectorsEnabled()
```

[Разбор связанной реализации](symbols-0879.md#sym-878252)

Комментарий исходника

```
This variable is accessed in multiple places, so this is a quick accessor.
```

<a id="sym-878285"></a>

## UDynamicMaterialEditorSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 397 · prototype

```
void UDynamicMaterialEditorSettings::OpenEditorSettingsWindow() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878256)

<a id="sym-878286"></a>

## UDynamicMaterialEditorSettings::ResetAllLayoutSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 399 · prototype

```
void UDynamicMaterialEditorSettings::ResetAllLayoutSettings()
```

[Разбор связанной реализации](symbols-0879.md#sym-878257)

<a id="sym-878287"></a>

## UDynamicMaterialEditorSettings::GetEffectList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 401 · prototype

```
TArray<FDMMaterialEffectList> UDynamicMaterialEditorSettings::GetEffectList() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878258)

<a id="sym-878288"></a>

## UDynamicMaterialEditorSettings::GetDefaultSlotValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 403 · prototype

```
const FDMDefaultMaterialPropertySlotValue & UDynamicMaterialEditorSettings::GetDefaultSlotValue(EDMMaterialPropertyType InProperty) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878262)

<a id="sym-878289"></a>

## UDynamicMaterialEditorSettings::GetPresetByName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 405 · prototype

```
const FDMMaterialChannelListPreset * UDynamicMaterialEditorSettings::GetPresetByName(FName InName) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878263)

<a id="sym-878290"></a>

## UDynamicMaterialEditorSettings::GetOnSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 407 · prototype

```
FOnFinishedChangingProperties::RegistrationType & UDynamicMaterialEditorSettings::GetOnSettingsChanged()
```

[Разбор связанной реализации](symbols-0879.md#sym-878264)

<a id="sym-878291"></a>

## UDynamicMaterialEditorSettings::PostInitProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 410 · prototype

```
void UDynamicMaterialEditorSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0879.md#sym-878253)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-878292"></a>

## UDynamicMaterialEditorSettings::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 411 · prototype

```
void UDynamicMaterialEditorSettings::PreEditChange(FEditPropertyChain & InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0879.md#sym-878254)

<a id="sym-878293"></a>

## UDynamicMaterialEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 412 · prototype

```
void UDynamicMaterialEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0879.md#sym-878255)

<a id="sym-878294"></a>

## UDynamicMaterialEditorSettings::EnsureUniqueChannelPresetNames

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 419 · prototype

```
void UDynamicMaterialEditorSettings::EnsureUniqueChannelPresetNames()
```

[Разбор связанной реализации](symbols-0879.md#sym-878265)

<a id="sym-878295"></a>

## UDynamicMaterialEditorSettings::ConvertDeprecatedVarsToFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorSettings.h, строка 421 · prototype

```
void UDynamicMaterialEditorSettings::ConvertDeprecatedVarsToFlags()
```

[Разбор связанной реализации](symbols-0879.md#sym-878267)

<a id="sym-878296"></a>

## UE::DynamicMaterialEditor::Private::ReplaceColorAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 16 · function

```
FLinearColor UE::DynamicMaterialEditor::Private::ReplaceColorAlpha(const FLinearColor & InColor,const float InNewAlpha)
```

AST · строки 16–21

```
18 Объявляет — FLinearColor OutColor(InColor);
19 Записывает в OutColor.A значение InNewAlpha
20 Возвращает OutColor
```

<a id="sym-878297"></a>

## FDynamicMaterialEditorStyle::FDynamicMaterialEditorStyle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 24 · function

```
FDynamicMaterialEditorStyle::FDynamicMaterialEditorStyle()
```

AST · строки 24–36

```
25 Инициализирует — : FSlateStyleSet(UE_MODULE_NAME)
27 Вызывает SetupGeneralStyles()
28 Вызывает SetupStageStyles()
29 Вызывает SetupLayerViewStyles()
30 Вызывает SetupLayerViewItemHandleStyles()
31 Вызывает SetupEffectsViewStyles()
32 Вызывает SetupTextStyles()
33 Вызывает SetupComponentIcons()
35 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-878298"></a>

## FDynamicMaterialEditorStyle::~FDynamicMaterialEditorStyle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 38 · function

```
FDynamicMaterialEditorStyle::~FDynamicMaterialEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-878299"></a>

## FDynamicMaterialEditorStyle::SetupGeneralStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 43 · function

```
void FDynamicMaterialEditorStyle::SetupGeneralStyles()
```

AST · строки 43–133

```
45 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
47 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
48 Вызывает check(Plugin.IsValid())
50 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate/DynamicMaterial"))
51 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
55 Объявляет — const FLinearColor EngineSelectPressColor = FStyleColors::PrimaryPress.GetSpecifiedColor();
57 Объявляет — const FLinearColor SelectColor = ReplaceColorAlpha(FStyleColors::Select.GetSpecifiedColor(), 0.9f);
58 Объявляет — const FLinearColor SelectHoverColor = FStyleColors::Select.GetSpecifiedColor();
59 Объявляет — const FLinearColor SelectPressColor = EngineSelectPressColor;
61 Вызывает Set("Color.Select", SelectColor)
62 Вызывает Set("Color.Select.Hover", SelectHoverColor)
63 Вызывает Set("Color.Select.Press", SelectPressColor)
67 Вызывает Set("Icons.Menu.Dropdown", new IMAGE_BRUSH_SVG("Icons/MenuDropdown", CoreStyleConstants::Icon16x16))
69 Вызывает Set("Icons.Material.DefaultLit", new IMAGE_BRUSH("Icons/EditorIcons/MaterialTypeDefaultLit", CoreStyleConstants::Icon32x32))
70 Вызывает Set("Icons.Material.Unlit", new IMAGE_BRUSH("Icons/EditorIcons/MaterialTypeUnlit", CoreStyleConstants::Icon32x32))
72 Вызывает Set("Icons.Lock", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Lock", CoreStyleConstants::Icon16x16))
73 Вызывает Set("Icons.Unlock", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Unlock", CoreStyleConstants::Icon16x16))
75 Вызывает Set("Icons.Remove", new IMAGE_BRUSH("Icons/EditorIcons/Remove_16px", CoreStyleConstants::Icon16x16))
77 Вызывает Set("Icons.Normalize", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Normalize", CoreStyleConstants::Icon16x16))
79 Вызывает Set("Icons.Stage.EnabledButton", new IMAGE_BRUSH("Icons/EditorIcons/WhiteBall", CoreStyleConstants::Icon8x8))
80 Вызывает Set("Icons.Stage.BaseToggle", new IMAGE_BRUSH("Icons/EditorIcons/BaseToggle_16x", CoreStyleConstants::Icon16x16))
81 Вызывает Set("Icons.Stage.MaskToggle", new IMAGE_BRUSH("Icons/EditorIcons/MaskToggle_16x", CoreStyleConstants::Icon16x16))
82 Вызывает Set("Icons.Stage.Enabled", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Enable", CoreStyleConstants::Icon24x24))
83 Вызывает Set("Icons.Stage.Disabled", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Disable", CoreStyleConstants::Icon24x24))
85 Вызывает Set("Icons.Stage.ChainLinked", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainLinked", CoreStyleConstants::Icon16x16))
86 Вызывает Set("Icons.Stage.ChainUnlinked", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainUnlinked", CoreStyleConstants::Icon16x16))
87 Вызывает Set("Icons.Stage.ChainLinked.Horizontal", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainLinked_Horizontal", CoreStyleConstants::Icon24x24))
88 Вызывает Set("Icons.Stage.ChainUnlinked.Horizontal", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainUnlinked_Horizontal", CoreStyleConstants::Icon24x24))
89 Вызывает Set("Icons.Stage.ChainLinked.Vertical", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainLinked_Vertical", CoreStyleConstants::Icon24x24))
90 Вызывает Set("Icons.Stage.ChainUnlinked.Vertical", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainUnlinked_Vertical", CoreStyleConstants::Icon24x24))
92 Вызывает Set("ImageBorder", new FSlateRoundedBoxBrush( FLinearColor::Transparent, 10.0f, FStyleColors::Panel.GetSpecifiedColor(), 2.0f))
96 Вызывает Set("Border.SinglePixel", new BORDER_BRUSH(TEXT("Images/Borders/Border_SinglePixel"), FMargin(1.0f / 4.0f)))
97 Вызывает Set("Border.LeftTopRight", new BORDER_BRUSH(TEXT("Images/Borders/Border_LeftTopRight"), FMargin(1.0f / 4.0f, 1.0f / 2.0f)))
98 Вызывает Set("Border.LeftBottomRight", new BORDER_BRUSH(TEXT("Images/Borders/Border_LeftBottomRight"), FMargin(1.0f / 4.0f, 1.0f / 2.0f)))
99 Вызывает Set("Border.TopLeftBottom", new BORDER_BRUSH(TEXT("Images/Borders/Border_TopLeftBottom"), FMargin(1.0f / 2.0f, 1.0f / 4.0f)))
100 Вызывает Set("Border.TopRightBottom", new BORDER_BRUSH(TEXT("Images/Borders/Border_TopRightBottom"), FMargin(1.0f / 2.0f, 1.0f / 4.0f)))
101 Вызывает Set("Border.Top", new BORDER_BRUSH(TEXT("Images/Borders/Border_Top"), FMargin(0.0f, 1.0f / 2.0f)))
102 Вызывает Set("Border.Bottom", new BORDER_BRUSH(TEXT("Images/Borders/Border_Bottom"), FMargin(0.0f, 1.0f / 2.0f)))
103 Вызывает Set("Border.Left", new BORDER_BRUSH(TEXT("Images/Borders/Border_Left"), FMargin(1.0f / 2.0f, 0.0f)))
104 Вызывает Set("Border.Right", new BORDER_BRUSH(TEXT("Images/Borders/Border_Right"), FMargin(1.0f / 2.0f, 0.0f)))
108 Вызывает Set("HoverHintOnly", FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.15f), 4.0f)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.25f), 4.0f)) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
115 Вызывает Set("HoverHintOnly.Bordered", FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FLinearColor::Transparent, 4.0f, FLinearColor(1, 1, 1, 0.25f), 1.0f)) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.15f), 4.0f, FLinearColor(1, 1, 1, 0.4f), 1.0f)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.25f), 4.0f, FLinearColor(1, 1, 1, 0.5f), 1.0f)) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
122 Вызывает Set("HoverHintOnly.Bordered.Dark", FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FLinearColor::Transparent, 4.0f, FStyleColors::InputOutline.GetSpecifiedColor(), 1.0f)) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.15f), 4.0f, FLinearColor(1, 1, 1, 0.4f), 1.0f)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.25f), 4.0f, FLinearColor(1, 1, 1, 0.5f), 1.0f)) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
129 Вызывает Set("DulledSectionButton", FCheckBoxStyle(FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FCheckBoxStyle>("FilterBar.BasicFilterButton")) .SetCheckedImage(FSlateRoundedBoxBrush(FStyleColors::AccentGreen.GetSpecifiedColor() * FLinearColor(0.5f, 0.5f, 0.5f, 1.f), 4.0f, FStyleColors::Input, 1.0f)) .SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::AccentGreen, 4.0f, FStyleColors::Input, 1.0f)) .SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::AccentGreen, 4.0f, FStyleColors::Input, 1.0f)))
```

<a id="sym-878300"></a>

## FDynamicMaterialEditorStyle::SetupStageStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 135 · function

```
void FDynamicMaterialEditorStyle::SetupStageStyles()
```

AST · строки 135–178

```
137 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
139 Объявляет — constexpr float StageCornerRadius = 6.0f;
140 Объявляет — constexpr float StageBorderWidth = 2.0f;
141 Объявляет — constexpr float NonHoverAlpha = 1.f;
142 Объявляет — constexpr float HoverAlpha = 0.75f;
144 Объявляет — const FLinearColor EnabledColor = FStyleColors::Foreground.GetSpecifiedColor();
145 Объявляет — const FLinearColor EnabledSelectedColor = FStyleColors::Primary.GetSpecifiedColor();
146 Объявляет — const FLinearColor DisabledColor = FStyleColors::AccentRed.GetSpecifiedColor() * FLinearColor(0.5f, 0.5f, 0.5f, 1.f);
147 Объявляет — const FLinearColor DisabledSelectedColor = FStyleColors::AccentRed.GetSpecifiedColor();
149 Вызывает Set("Stage.Inactive", new FSlateRoundedBoxBrush( FLinearColor::Transparent, StageCornerRadius, FStyleColors::Panel.GetSpecifiedColor(), StageBorderWidth))
153 Вызывает Set("Stage.Enabled", new FSlateRoundedBoxBrush( FLinearColor::Transparent, StageCornerRadius, ReplaceColorAlpha(EnabledColor, NonHoverAlpha), StageBorderWidth))
156 Вызывает Set("Stage.Enabled.Hover", new FSlateRoundedBoxBrush( FLinearColor::Transparent, StageCornerRadius, ReplaceColorAlpha(EnabledColor, HoverAlpha), StageBorderWidth))
159 Вызывает Set("Stage.Enabled.Select", new FSlateRoundedBoxBrush( FLinearColor::Transparent, StageCornerRadius, ReplaceColorAlpha(EnabledSelectedColor, NonHoverAlpha), StageBorderWidth))
162 Вызывает Set("Stage.Enabled.Select.Hover", new FSlateRoundedBoxBrush( FLinearColor::Transparent, StageCornerRadius, ReplaceColorAlpha(EnabledSelectedColor, HoverAlpha), StageBorderWidth))
166 Вызывает Set("Stage.Disabled", new FSlateRoundedBoxBrush( FLinearColor::Transparent, StageCornerRadius, ReplaceColorAlpha(DisabledColor, NonHoverAlpha), StageBorderWidth))
169 Вызывает Set("Stage.Disabled.Hover", new FSlateRoundedBoxBrush( FLinearColor::Transparent, StageCornerRadius, ReplaceColorAlpha(DisabledColor, HoverAlpha), StageBorderWidth))
172 Вызывает Set("Stage.Disabled.Select", new FSlateRoundedBoxBrush( FLinearColor::Transparent, StageCornerRadius, ReplaceColorAlpha(DisabledSelectedColor, NonHoverAlpha), StageBorderWidth))
175 Вызывает Set("Stage.Disabled.Select.Hover", new FSlateRoundedBoxBrush( FLinearColor::Transparent, StageCornerRadius, ReplaceColorAlpha(DisabledSelectedColor, HoverAlpha), StageBorderWidth))
```

<a id="sym-878301"></a>

## FDynamicMaterialEditorStyle::SetupLayerViewStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 180 · function

```
void FDynamicMaterialEditorStyle::SetupLayerViewStyles()
```

AST · строки 180–251

```
182 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
184 Вызывает Set("LayerView.Background", new FSlateRoundedBoxBrush( FStyleColors::Panel.GetSpecifiedColor()/*FLinearColor(0, 0, 0, 0.25f)*/, 6.0f, FStyleColors::Header.GetSpecifiedColor()/*FLinearColor(1, 1, 1, 0.2f)*/, 1.0f))
193 Вызывает Set("LayerView", FTableViewStyle() .SetBackgroundBrush(*GetBrush("LayerView.Background")) )
197 Объявляет — constexpr float LayerViewItemCornerRadius = 5.0f;
198 Объявляет — constexpr float LayerViewItemBorderWidth = 1.0f;
200 Объявляет — const FLinearColor LayerViewItemFillColor = FLinearColor::Transparent;
201 Объявляет — constexpr FLinearColor LayerViewItemBorderColor = FLinearColor(1, 1, 1, 0.15f);
203 Объявляет — const FLinearColor LayerItemHoverFillColor = FStyleColors::Recessed.GetSpecifiedColor();
204 Объявляет — constexpr FLinearColor LayerItemHoverBorderColor = FLinearColor(1, 1, 1, 0.2f);
206 Объявляет — const FLinearColor LayerItemSelectFillColor = FStyleColors::Header.GetSpecifiedColor();
207 Объявляет — const FLinearColor LayerItemSelectBorderColor = ReplaceColorAlpha(FStyleColors::Select.GetSpecifiedColor(), 0.9f);
209 Вызывает Set("LayerView.Row.Item", new FSlateRoundedBoxBrush( LayerViewItemFillColor, LayerViewItemCornerRadius, LayerViewItemBorderColor, LayerViewItemBorderWidth))
213 Вызывает Set("LayerView.Row.Hovered", new FSlateRoundedBoxBrush( LayerItemHoverFillColor, LayerViewItemCornerRadius, LayerItemHoverBorderColor, LayerViewItemBorderWidth))
217 Вызывает Set("LayerView.Row.Selected", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
221 Вызывает Set("LayerView.Row.ActiveBrush", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
224 Вызывает Set("LayerView.Row.ActiveHoveredBrush", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
227 Вызывает Set("LayerView.Row.InactiveBrush", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
230 Вызывает Set("LayerView.Row.InactiveHoveredBrush", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
234 Вызывает Set("LayerView.Row", FTableRowStyle() .SetTextColor(FStyleColors::Foreground) .SetSelectedTextColor(FStyleColors::ForegroundHover) .SetEvenRowBackgroundBrush(*GetBrush(TEXT("LayerView.Row.Item"))) .SetEvenRowBackgroundHoveredBrush(*GetBrush(TEXT("LayerView.Row.Hovered"))) .SetOddRowBackgroundBrush(*GetBrush(TEXT("LayerView.Row.Item"))) .SetOddRowBackgroundHoveredBrush(*GetBrush(TEXT("LayerView.Row.Hovered"))) .SetSelectorFocusedBrush(*GetBrush(TEXT("LayerView.Row.Selected"))) .SetActiveBrush(*GetBrush(TEXT("LayerView.Row.ActiveBrush"))) .SetActiveHoveredBrush(*GetBrush(TEXT("LayerView.Row.ActiveHoveredBrush"))) .SetInactiveBrush(*GetBrush(TEXT("LayerView.Row.InactiveBrush"))) .SetInactiveHoveredBrush(*GetBrush(TEXT("LayerView.Row.InactiveHoveredBrush"))) .SetSelectorFocusedBrush(BORDER_BRUSH("Images/DropIndicators/DropZoneIndicator_Onto", FMargin(4.f / 16.f), GetColor(TEXT("Color.Select.Hover")))) .SetDropIndicator_Onto(BOX_BRUSH("Images/DropIndicators/LayerView_DropIndicator_Onto", FMargin(4.0f / 16.0f), GetColor(TEXT("Color.Select.Hover")))) .SetDropIndicator_Above(BOX_BRUSH("Images/DropIndicators/LayerView_DropIndicator_Above", FMargin(4.0f / 16.0f, 4.0f / 16.0f, 0.f, 0.f), GetColor(TEXT("Color.Select.Hover")))) .SetDropIndicator_Below(BOX_BRUSH("Images/DropIndicators/LayerView_DropIndicator_Below", FMargin(4.0f / 16.0f, 0.f, 0.f, 4.0f / 16.0f), GetColor(TEXT("Color.Select.Hover")))) )
```

<a id="sym-878302"></a>

## FDynamicMaterialEditorStyle::SetupLayerViewItemHandleStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 253 · function

```
void FDynamicMaterialEditorStyle::SetupLayerViewItemHandleStyles()
```

AST · строки 253–312

```
255 Объявляет — constexpr FLinearColor RowHandleFillColor = FLinearColor(1, 1, 1, 0.3f);
256 Объявляет — const FLinearColor RowHandleHoverFillColor = FLinearColor(1, 1, 1, 0.4f);
257 Объявляет — const FLinearColor RowHandleBorderColor = FLinearColor::Transparent;
258 Объявляет — constexpr float RowHandleCornerRadius = 6.0f;
259 Объявляет — constexpr float RowHandleBorderWidth = 1.0f;
261 Вызывает Set("LayerView.Row.Handle.Left", new FSlateRoundedBoxBrush( RowHandleFillColor, FVector4(RowHandleCornerRadius, 0.0f, 0.0f, RowHandleCornerRadius), RowHandleBorderColor, RowHandleBorderWidth))
264 Вызывает Set("LayerView.Row.Handle.Top", new FSlateRoundedBoxBrush( RowHandleFillColor, FVector4(RowHandleCornerRadius, RowHandleCornerRadius, 0.0f, 0.0f), RowHandleBorderColor, RowHandleBorderWidth))
267 Вызывает Set("LayerView.Row.Handle.Right", new FSlateRoundedBoxBrush( RowHandleFillColor, FVector4(0.0f, RowHandleCornerRadius, RowHandleCornerRadius, 0.0f), RowHandleBorderColor, RowHandleBorderWidth))
270 Вызывает Set("LayerView.Row.Handle.Bottom", new FSlateRoundedBoxBrush( RowHandleFillColor, FVector4(0.0f, 0.0f, RowHandleCornerRadius, RowHandleCornerRadius), RowHandleBorderColor, RowHandleBorderWidth))
274 Вызывает Set("LayerView.Row.Handle.Left.Hover", new FSlateRoundedBoxBrush( RowHandleHoverFillColor, FVector4(RowHandleCornerRadius, 0.0f, 0.0f, RowHandleCornerRadius), RowHandleBorderColor, RowHandleBorderWidth))
277 Вызывает Set("LayerView.Row.Handle.Top.Hover", new FSlateRoundedBoxBrush( RowHandleHoverFillColor, FVector4(RowHandleCornerRadius, RowHandleCornerRadius, 0.0f, 0.0f), RowHandleBorderColor, RowHandleBorderWidth))
280 Вызывает Set("LayerView.Row.Handle.Right.Hover", new FSlateRoundedBoxBrush( RowHandleHoverFillColor, FVector4(0.0f, RowHandleCornerRadius, RowHandleCornerRadius, 0.0f), RowHandleBorderColor, RowHandleBorderWidth))
283 Вызывает Set("LayerView.Row.Handle.Bottom.Hover", new FSlateRoundedBoxBrush( RowHandleHoverFillColor, FVector4(0.0f, 0.0f, RowHandleCornerRadius, RowHandleCornerRadius), RowHandleBorderColor, RowHandleBorderWidth))
287 Вызывает Set("LayerView.Row.Handle.Left.Select", new FSlateRoundedBoxBrush( GetColor(TEXT("Color.Select")), 0.0f, RowHandleBorderColor, 0.0f))
290 Вызывает Set("LayerView.Row.Handle.Top.Select", new FSlateRoundedBoxBrush( GetColor(TEXT("Color.Select")), 0.0f, RowHandleBorderColor, 0.0f))
293 Вызывает Set("LayerView.Row.Handle.Right.Select", new FSlateRoundedBoxBrush( GetColor(TEXT("Color.Select")), 0.0f, RowHandleBorderColor, 0.0f))
296 Вызывает Set("LayerView.Row.Handle.Bottom.Select", new FSlateRoundedBoxBrush( GetColor(TEXT("Color.Select")), 0.0f, RowHandleBorderColor, 0.0f))
300 Вызывает Set("LayerView.Row.Handle.Left.Select.Hover", new FSlateRoundedBoxBrush( GetColor(TEXT("Color.Select.Hover")), 0.0f, RowHandleBorderColor, 0.0f))
303 Вызывает Set("LayerView.Row.Handle.Top.Select.Hover", new FSlateRoundedBoxBrush( GetColor(TEXT("Color.Select.Hover")), 0.0f, RowHandleBorderColor, 0.0f))
306 Вызывает Set("LayerView.Row.Handle.Right.Select.Hover", new FSlateRoundedBoxBrush( GetColor(TEXT("Color.Select.Hover")), 0.0f, RowHandleBorderColor, 0.0f))
309 Вызывает Set("LayerView.Row.Handle.Bottom.Select.Hover", new FSlateRoundedBoxBrush( GetColor(TEXT("Color.Select.Hover")), 0.0f, RowHandleBorderColor, 0.0f))
```

<a id="sym-878303"></a>

## FDynamicMaterialEditorStyle::SetupEffectsViewStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 314 · function

```
void FDynamicMaterialEditorStyle::SetupEffectsViewStyles()
```

AST · строки 314–376

```
316 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
318 Объявляет — const float LayerViewItemCornerRadius = 0.0f;
319 Объявляет — const float LayerViewItemBorderWidth = 1.0f;
321 Объявляет — const FLinearColor LayerViewItemFillColor = FLinearColor::Transparent;
322 Объявляет — constexpr FLinearColor LayerViewItemBorderColor = FLinearColor(1, 1, 1, 0.15f);
324 Объявляет — const FLinearColor LayerItemHoverFillColor = FStyleColors::Recessed.GetSpecifiedColor();
325 Объявляет — constexpr FLinearColor LayerItemHoverBorderColor = FLinearColor(1, 1, 1, 0.2f);
327 Объявляет — const FLinearColor LayerItemSelectFillColor = FStyleColors::Header.GetSpecifiedColor();
328 Объявляет — const FLinearColor LayerItemSelectBorderColor = ReplaceColorAlpha(FStyleColors::Select.GetSpecifiedColor(), 0.9f);
330 Вызывает Set("EffectsView.Row.Item", new FSlateRoundedBoxBrush( LayerViewItemFillColor, LayerViewItemCornerRadius, LayerViewItemBorderColor, LayerViewItemBorderWidth))
334 Вызывает Set("EffectsView.Row.Hovered", new FSlateRoundedBoxBrush( LayerItemHoverFillColor, LayerViewItemCornerRadius, LayerItemHoverBorderColor, LayerViewItemBorderWidth))
338 Вызывает Set("EffectsView.Row.Selected", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
342 Вызывает Set("EffectsView.Row.ActiveBrush", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
345 Вызывает Set("EffectsView.Row.ActiveHoveredBrush", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
348 Вызывает Set("EffectsView.Row.InactiveBrush", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
351 Вызывает Set("EffectsView.Row.InactiveHoveredBrush", new FSlateRoundedBoxBrush( LayerItemSelectFillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
355 Вызывает Set("EffectsView.Row", FTableRowStyle() .SetTextColor(FStyleColors::Foreground) .SetSelectedTextColor(FStyleColors::ForegroundHover) .SetEvenRowBackgroundBrush(*GetBrush(TEXT("EffectsView.Row.Item"))) .SetEvenRowBackgroundHoveredBrush(*GetBrush(TEXT("EffectsView.Row.Hovered"))) .SetOddRowBackgroundBrush(*GetBrush(TEXT("EffectsView.Row.Item"))) .SetOddRowBackgroundHoveredBrush(*GetBrush(TEXT("EffectsView.Row.Hovered"))) .SetSelectorFocusedBrush(*GetBrush(TEXT("EffectsView.Row.Selected"))) .SetActiveBrush(*GetBrush(TEXT("EffectsView.Row.ActiveBrush"))) .SetActiveHoveredBrush(*GetBrush(TEXT("EffectsView.Row.ActiveHoveredBrush"))) .SetInactiveBrush(*GetBrush(TEXT("EffectsView.Row.InactiveBrush"))) .SetInactiveHoveredBrush(*GetBrush(TEXT("EffectsView.Row.InactiveHoveredBrush"))) .SetSelectorFocusedBrush(BORDER_BRUSH("Images/DropIndicators/DropZoneIndicator_Onto", FMargin(4.f / 16.f), GetColor(TEXT("Color.Select.Hover")))) .SetDropIndicator_Onto(BOX_BRUSH("Images/DropIndicators/LayerView_DropIndicator_Onto", FMargin(4.0f / 16.0f), GetColor(TEXT("Color.Select.Hover")))) .SetDropIndicator_Above(BOX_BRUSH("Images/DropIndicators/LayerView_DropIndicator_Above", FMargin(4.0f / 16.0f, 4.0f / 16.0f, 0.f, 0.f), GetColor(TEXT("Color.Select.Hover")))) .SetDropIndicator_Below(BOX_BRUSH("Images/DropIndicators/LayerView_DropIndicator_Below", FMargin(4.0f / 16.0f, 0.f, 0.f, 4.0f / 16.0f), GetColor(TEXT("Color.Select.Hover")))) )
373 Вызывает Set("EffectsView.Row.Fx.Closed", new IMAGE_BRUSH_SVG("Icons/Fx_Closed", CoreStyleConstants::Icon24x24))
374 Вызывает Set("EffectsView.Row.Fx.Opened", new IMAGE_BRUSH_SVG("Icons/Fx_Opened", CoreStyleConstants::Icon24x24))
375 Вызывает Set("EffectsView.Row.Fx", new IMAGE_BRUSH_SVG("Icons/Fx", CoreStyleConstants::Icon24x24))
```

<a id="sym-878304"></a>

## FDynamicMaterialEditorStyle::SetupTextStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 378 · function

```
void FDynamicMaterialEditorStyle::SetupTextStyles()
```

AST · строки 378–454

```
380 Объявляет — const FTextBlockStyle NormalTextStyle(FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("NormalText")));
382 Объявляет — constexpr FLinearColor LayerViewItemTextShadowColor = FLinearColor(0.0f, 0.0f, 0.0f, 0.5f);
384 Объявляет — FFontOutlineSettings HandleFontOutline;
385 Записывает в HandleFontOutline.OutlineColor значение LayerViewItemTextShadowColor
386 Записывает в HandleFontOutline.OutlineSize значение 1
388 Объявляет — FTextBlockStyle SmallTextStyle(NormalTextStyle);
389 Вызывает SmallTextStyle.SetFont(DEFAULT_FONT("Regular", 8))
390 Вызывает Set("SmallFont", SmallTextStyle)
392 Объявляет — FTextBlockStyle RegularTextStyle(NormalTextStyle);
393 Вызывает RegularTextStyle.SetFont(DEFAULT_FONT("Regular", 10))
394 Вызывает Set("RegularFont", RegularTextStyle)
396 Объявляет — FTextBlockStyle BoldTextStyle(NormalTextStyle);
397 Вызывает BoldTextStyle.SetFont(DEFAULT_FONT("Bold", 10))
398 Вызывает Set("BoldFont", BoldTextStyle)
400 Вызывает Set("ActorName", RegularTextStyle)
402 Объявляет — FTextBlockStyle ActorNameBigTextStyle(NormalTextStyle);
403 Вызывает ActorNameBigTextStyle.SetFont(DEFAULT_FONT("Regular", 14))
404 Вызывает Set("ActorNameBig", ActorNameBigTextStyle)
406 Объявляет — FTextBlockStyle ComponentNameBigTextStyle(NormalTextStyle);
407 Вызывает ComponentNameBigTextStyle.SetFont(DEFAULT_FONT("Regular", 12))
408 Вызывает Set("ComponentNameBig", ComponentNameBigTextStyle)
410 Объявляет — FTextBlockStyle SlotLayerInfoTextStyle(NormalTextStyle);
411 Вызывает SlotLayerInfoTextStyle.SetFont(DEFAULT_FONT("Italic", 8))
412 Вызывает Set("SlotLayerInfo", SlotLayerInfoTextStyle)
414 Объявляет — FSlateFontInfo LayerViewItemFont = DEFAULT_FONT("Bold", 12);
415 Записывает в LayerViewItemFont.OutlineSettings значение HandleFontOutline
416 Вызывает Set("LayerView.Row.Font", LayerViewItemFont)
418 Вызывает Set("LayerView.Row.HandleFont", RegularTextStyle)
420 Объявляет — FTextBlockStyle LayerViewItemTextStyle(NormalTextStyle);
421 Вызывает LayerViewItemTextStyle.SetShadowOffset(FVector2D(1.0f, 1.0f))
422 Вызывает LayerViewItemTextStyle.SetColorAndOpacity(LayerViewItemTextShadowColor)
424 Вызывает Set("LayerView.Row.HeaderText", FTextBlockStyle(LayerViewItemTextStyle) .SetColorAndOpacity(FStyleColors::Foreground) .SetFont(LayerViewItemFont))
429 Вызывает Set("LayerView.Row.HeaderText.Small", FTextBlockStyle(LayerViewItemTextStyle) .SetColorAndOpacity(FStyleColors::Foreground) .SetFont(RegularTextStyle.Font))
434 Объявляет — FTextBlockStyle StagePropertyDetailsTextStyle(NormalTextStyle);
435 Вызывает StagePropertyDetailsTextStyle.SetFont(DEFAULT_FONT("Regular", 12))
436 Вызывает Set("Font.Stage.Details", StagePropertyDetailsTextStyle)
438 Вызывает Set("Font.Stage.Details.Bold", BoldTextStyle)
440 Объявляет — FTextBlockStyle StagePropertyDetailsSmallTextStyle(NormalTextStyle);
441 Вызывает StagePropertyDetailsSmallTextStyle.SetFont(IDetailLayoutBuilder::GetDetailFont())
442 Вызывает Set("Font.Stage.Details.Small", StagePropertyDetailsSmallTextStyle)
444 Объявляет — FTextBlockStyle StagePropertyDetailsSmallBoldTextStyle(NormalTextStyle);
445 Вызывает StagePropertyDetailsSmallBoldTextStyle.SetFont(IDetailLayoutBuilder::GetDetailFontBold())
446 Вызывает Set("Font.Stage.Details.Small.Bold", StagePropertyDetailsSmallBoldTextStyle)
448 Вызывает Set("Font.Stage.Details.Small.Bold", FTextBlockStyle(NormalTextStyle) .SetFont(IDetailLayoutBuilder::GetDetailFontBold()))
451 Объявляет — FEditableTextBoxStyle InlineEditableTextBoxStyle;
452 Вызывает InlineEditableTextBoxStyle.SetBackgroundColor(FStyleColors::Transparent)
453 Вызывает Set("InlineEditableTextBoxStyle", InlineEditableTextBoxStyle)
```

<a id="sym-878305"></a>

## FDynamicMaterialEditorStyle::SetupComponentIcons

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.cpp, строка 456 · function

```
void FDynamicMaterialEditorStyle::SetupComponentIcons()
```

AST · строки 456–486

```
458 Вызывает Set(TEXT("ClassIcon.DMMaterialComponent"), new CORE_IMAGE_BRUSH("Icons/icon_help_16x", CoreStyleConstants::Icon16x16))
460 Вызывает Set(TEXT("ClassIcon.DMMaterialValueBool"), new IMAGE_BRUSH("Icons/ValueTypes/Bool", CoreStyleConstants::Icon16x16))
461 Вызывает Set(TEXT("ClassIcon.DMMaterialValueColorAtlas"), new CORE_IMAGE_BRUSH("Icons/icon_help_16x", CoreStyleConstants::Icon16x16))
462 Вызывает Set(TEXT("ClassIcon.DMMaterialValueFloat1"), new IMAGE_BRUSH("Icons/ValueTypes/Float1", CoreStyleConstants::Icon16x16))
463 Вызывает Set(TEXT("ClassIcon.DMMaterialValueFloat2"), new IMAGE_BRUSH("Icons/ValueTypes/Float2", CoreStyleConstants::Icon16x16))
464 Вызывает Set(TEXT("ClassIcon.DMMaterialValueFloat3RGB"), new FSlateImageBrush(FPaths::EngineContentDir() + TEXT("Slate/Common/ColorPicker_Mode_16x.png"), CoreStyleConstants::Icon16x16))
465 Вызывает Set(TEXT("ClassIcon.DMMaterialValueFloat3RPY"), new CORE_IMAGE_BRUSH("Icons/icon_ClockwiseRotation_16x", CoreStyleConstants::Icon16x16))
466 Вызывает Set(TEXT("ClassIcon.DMMaterialValueFloat3XYZ"), new CORE_IMAGE_BRUSH("Icons/Mobility/Movable_16x", CoreStyleConstants::Icon16x16))
467 Вызывает Set(TEXT("ClassIcon.DMMaterialValueFloat4"), new FSlateImageBrush(FPaths::EngineContentDir() + TEXT("Slate/Common/ColorPicker_Mode_16x.png"), CoreStyleConstants::Icon16x16))
468 Вызывает Set(TEXT("ClassIcon.DMMaterialValueRenderTarget"), new CORE_IMAGE_BRUSH("Icons/AssetIcons/TextureRenderTarget2D_16x", CoreStyleConstants::Icon16x16))
469 Вызывает Set(TEXT("ClassIcon.DMMaterialValueTexture"), new IMAGE_BRUSH("Icons/ValueTypes/Texture", CoreStyleConstants::Icon16x16))
471 Вызывает Set(TEXT("ClassIcon.DMRenderTargetRenderer"), new CORE_IMAGE_BRUSH("Icons/icon_help_16x", CoreStyleConstants::Icon16x16))
472 Вызывает Set(TEXT("ClassIcon.DMRenderTargetWidgetRendererBase"), new CORE_IMAGE_BRUSH("Icons/AssetIcons/WidgetBlueprint_16x", CoreStyleConstants::Icon16x16))
473 Вызывает Set(TEXT("ClassIcon.DMRenderTargetTextRenderer"), new CORE_IMAGE_BRUSH("Icons/icon_help_16x", CoreStyleConstants::Icon16x16))
474 Вызывает Set(TEXT("ClassIcon.DMRenderTargetUMGWidgetRenderer"), new CORE_IMAGE_BRUSH("Icons/AssetIcons/WidgetBlueprint_16x", CoreStyleConstants::Icon16x16))
476 Вызывает Set(TEXT("ClassIcon.DMMaterialStageGradientLinear"), new CORE_IMAGE_BRUSH("Icons/icon_help_16x", CoreStyleConstants::Icon16x16))
477 Вызывает Set(TEXT("ClassIcon.DMMaterialStageGradientRadial"), new CORE_IMAGE_BRUSH("Icons/icon_help_16x", CoreStyleConstants::Icon16x16))
479 Вызывает Set(TEXT("ClassIcon.DMMaterialStageExpressionSceneTexture"), new CORE_IMAGE_BRUSH("Icons/AssetIcons/PostProcessVolume_16x", CoreStyleConstants::Icon16x16))
480 Вызывает Set(TEXT("ClassIcon.DMMaterialStageExpressionTextureSampleBase"), new IMAGE_BRUSH("Icons/ValueTypes/Texture", CoreStyleConstants::Icon16x16))
481 Вызывает Set(TEXT("ClassIcon.DMMaterialStageExpressionTextureSampleEdgeColor"), new IMAGE_BRUSH("Icons/ClassIcons/TextureEdgeColor", CoreStyleConstants::Icon16x16))
482 Вызывает Set(TEXT("ClassIcon.DMMaterialStageExpressionWorldPositionNoise"), new CORE_IMAGE_BRUSH("Icons/icon_help_16x", CoreStyleConstants::Icon16x16))
484 Вызывает Set(TEXT("ClassIcon.DMMaterialStageFunction"), new CORE_IMAGE_BRUSH("Icons/AssetIcons/MaterialFunction_16x", CoreStyleConstants::Icon16x16))
485 Вызывает Set(TEXT("ClassIcon.DMMaterialStageInputFunction"), new CORE_IMAGE_BRUSH("Icons/AssetIcons/MaterialFunction_16x", CoreStyleConstants::Icon16x16))
```

<a id="sym-878306"></a>

## FDynamicMaterialEditorStyle::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.h, строка 13 · function

```
FDynamicMaterialEditorStyle & FDynamicMaterialEditorStyle::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FDynamicMaterialEditorStyle Instance;
16 Возвращает Instance
```

<a id="sym-878307"></a>

## FDynamicMaterialEditorStyle::FDynamicMaterialEditorStyle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.h, строка 19 · prototype

```
FDynamicMaterialEditorStyle::FDynamicMaterialEditorStyle()
```

[Разбор связанной реализации](symbols-0879.md#sym-878297)

<a id="sym-878308"></a>

## FDynamicMaterialEditorStyle::SetupGeneralStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.h, строка 23 · prototype

```
void FDynamicMaterialEditorStyle::SetupGeneralStyles()
```

[Разбор связанной реализации](symbols-0879.md#sym-878299)

<a id="sym-878309"></a>

## FDynamicMaterialEditorStyle::SetupStageStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.h, строка 24 · prototype

```
void FDynamicMaterialEditorStyle::SetupStageStyles()
```

[Разбор связанной реализации](symbols-0879.md#sym-878300)

<a id="sym-878310"></a>

## FDynamicMaterialEditorStyle::SetupLayerViewStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.h, строка 25 · prototype

```
void FDynamicMaterialEditorStyle::SetupLayerViewStyles()
```

[Разбор связанной реализации](symbols-0879.md#sym-878301)

<a id="sym-878311"></a>

## FDynamicMaterialEditorStyle::SetupLayerViewItemHandleStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.h, строка 26 · prototype

```
void FDynamicMaterialEditorStyle::SetupLayerViewItemHandleStyles()
```

[Разбор связанной реализации](symbols-0879.md#sym-878302)

<a id="sym-878312"></a>

## FDynamicMaterialEditorStyle::SetupEffectsViewStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.h, строка 27 · prototype

```
void FDynamicMaterialEditorStyle::SetupEffectsViewStyles()
```

[Разбор связанной реализации](symbols-0879.md#sym-878303)

<a id="sym-878313"></a>

## FDynamicMaterialEditorStyle::SetupTextStyles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.h, строка 28 · prototype

```
void FDynamicMaterialEditorStyle::SetupTextStyles()
```

[Разбор связанной реализации](symbols-0879.md#sym-878304)

<a id="sym-878314"></a>

## FDynamicMaterialEditorStyle::SetupComponentIcons

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/DynamicMaterialEditorStyle.h, строка 29 · prototype

```
void FDynamicMaterialEditorStyle::SetupComponentIcons()
```

[Разбор связанной реализации](symbols-0879.md#sym-878305)

<a id="sym-878315"></a>

## UE::DynamicMaterialEditor::Private::GetLevelEditorModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 19 · function

```
FLevelEditorModule & UE::DynamicMaterialEditor::Private::GetLevelEditorModule()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor")
```

<a id="sym-878316"></a>

## UE::DynamicMaterialEditor::Private::GetLevelEditorModulePtr

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 24 · function

```
FLevelEditorModule * UE::DynamicMaterialEditor::Private::GetLevelEditorModulePtr()
```

AST · строки 24–27

```
26 Возвращает FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor")
```

<a id="sym-878317"></a>

## UE::DynamicMaterialEditor::Private::LoadLevelEditorModuleChecked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 29 · function

```
FLevelEditorModule & UE::DynamicMaterialEditor::Private::LoadLevelEditorModuleChecked()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor")
```

<a id="sym-878318"></a>

## FDMLevelEditorIntegration::Initialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 35 · function

```
void FDMLevelEditorIntegration::Initialize()
```

AST · строки 35–66

```
37 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
39 Объявляет — FLevelEditorModule& LevelEditorModule = LoadLevelEditorModuleChecked();
41 Записывает в LevelEditorCreatedHandle значение LevelEditorModule.OnLevelEditorCreated().AddLambda( [](TSharedPtr<ILevelEditor> InLevelEditor) { if (InLevelEditor.IsValid()) { FDMLevelEditorIntegrationInstance::AddIntegration(InLevelEditor.ToSharedRef()); } } )
51 Записывает в LevelEditorMapChangeHandle значение LevelEditorModule.OnMapChanged().AddLambda( [](UWorld* InWorld, EMapChangeType InMapChangeType) { switch (InMapChangeType) { case EMapChangeType::TearDownWorld: OnMapTearDown(InWorld); break; case EMapChangeType::LoadMap: OnMapLoad(InWorld); break; } } )
```

<a id="sym-878319"></a>

## FDMLevelEditorIntegration::Initialize::__anon5f23767d0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 43 · function

```
FDMLevelEditorIntegration::Initialize::__anon5f23767d0102(TSharedPtr<ILevelEditor> InLevelEditor)
```

Лямбда AST · строки 43–48

```
42 Захват лямбды — []
44 Если (InLevelEditor.IsValid())
46   Вызывает FDMLevelEditorIntegrationInstance::AddIntegration(InLevelEditor.ToSharedRef())
```

<a id="sym-878320"></a>

## FDMLevelEditorIntegration::Initialize::__anon5f23767d0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 53 · function

```
FDMLevelEditorIntegration::Initialize::__anon5f23767d0202(UWorld* InWorld, EMapChangeType InMapChangeType)
```

Лямбда AST · строки 53–64

```
52 Захват лямбды — []
54 Выбор ветви — switch (InMapChangeType)
56   Ветка EMapChangeType::TearDownWorld
57     Вызывает OnMapTearDown(InWorld)
58     Выходит из ближайшего цикла или switch — break;
60   Ветка EMapChangeType::LoadMap
61     Вызывает OnMapLoad(InWorld)
62     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-878321"></a>

## FDMLevelEditorIntegration::Shutdown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 68 · function

```
void FDMLevelEditorIntegration::Shutdown()
```

AST · строки 68–85

```
70 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
72 Если (LevelEditorCreatedHandle.IsValid())
74   Если (FLevelEditorModule* ModulePtr = GetLevelEditorModulePtr())
76     Вызывает ModulePtr->OnLevelEditorCreated().Remove(LevelEditorCreatedHandle)
77     Вызывает LevelEditorCreatedHandle.Reset()
79     Вызывает ModulePtr->OnMapChanged().Remove(LevelEditorMapChangeHandle)
80     Вызывает LevelEditorMapChangeHandle.Reset()
84 Вызывает FDMLevelEditorIntegrationInstance::RemoveIntegrations()
```

<a id="sym-878322"></a>

## FDMLevelEditorIntegration::GetMaterialDesignerForWorld

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 87 · function

```
TSharedPtr<SDMMaterialDesigner> FDMLevelEditorIntegration::GetMaterialDesignerForWorld(UWorld * InWorld)
```

AST · строки 87–111

```
90 Если (!IsValid(InWorld))
92   Объявляет — using namespace UE::DynamicMaterialEditor::Private;
94   Если (TSharedPtr<ILevelEditor> FirstLevelEditor = GetLevelEditorModule().GetFirstLevelEditor())
96     Записывает в InWorld значение FirstLevelEditor->GetWorld()
99   Если (!IsValid(InWorld))
101     Возвращает nullptr
105 Если (const FDMLevelEditorIntegrationInstance* Integration = FDMLevelEditorIntegrationInstance::GetIntegrationForWorld(InWorld))
107   Возвращает Integration->GetMaterialDesigner()
110 Возвращает nullptr
```

<a id="sym-878323"></a>

## FDMLevelEditorIntegration::InvokeTabForWorld

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 113 · function

```
TSharedPtr<SDockTab> FDMLevelEditorIntegration::InvokeTabForWorld(UWorld * InWorld)
```

AST · строки 113–137

```
116 Если (!IsValid(InWorld))
118   Объявляет — using namespace UE::DynamicMaterialEditor::Private;
120   Если (TSharedPtr<ILevelEditor> FirstLevelEditor = GetLevelEditorModule().GetFirstLevelEditor())
122     Записывает в InWorld значение FirstLevelEditor->GetWorld()
125   Если (!IsValid(InWorld))
127     Возвращает nullptr
131 Если (const FDMLevelEditorIntegrationInstance* Integration = FDMLevelEditorIntegrationInstance::GetIntegrationForWorld(InWorld))
133   Возвращает Integration->InvokeTab()
136 Возвращает nullptr
```

<a id="sym-878324"></a>

## FDMLevelEditorIntegration::OnMapTearDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 139 · function

```
void FDMLevelEditorIntegration::OnMapTearDown(UWorld * InWorld)
```

AST · строки 139–183

```
141 Если (UDMBuildRequestSubsystem* BuildRequestSubsystem = UDMBuildRequestSubsystem::Get())
143   Вызывает BuildRequestSubsystem->RemoveBuildRequestForOuter(InWorld)
146 Объявляет — FDMLevelEditorIntegrationInstance* Instance = FDMLevelEditorIntegrationInstance::GetMutableIntegrationForWorld(InWorld);
148 Если (!Instance)
150   Завершает вызов без значения
153 Вызывает Instance->SetLastAssetOpenPartialPath("")
155 Объявляет — TSharedPtr<SDMMaterialDesigner> Designer = Instance->GetMaterialDesigner();
157 Если (!Designer.IsValid())
159   Завершает вызов без значения
162 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = Designer->GetOriginalMaterialModelBase();
163 Вызывает Designer->Empty()
165 Если (MaterialModelBase)
167   Объявляет — const FString WorldPath = InWorld->GetPathName();
168   Объявляет — const int32 WorldPathLength = WorldPath.Len();
169   Объявляет — const FString ModelPath = MaterialModelBase->GetPathName();
171   Если (ModelPath.Len() > WorldPathLength && ModelPath.StartsWith(WorldPath))
173     Выбор ветви — switch (ModelPath[WorldPathLength])
175       Ветка '.'
176       Ветка '/'
177       Ветка ':'
178         Вызывает Instance->SetLastAssetOpenPartialPath(ModelPath.RightChop(WorldPath.Len()))
179         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-878325"></a>

## FDMLevelEditorIntegration::OnMapLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.cpp, строка 185 · function

```
void FDMLevelEditorIntegration::OnMapLoad(UWorld * InWorld)
```

AST · строки 185–226

```
187 Объявляет — FDMLevelEditorIntegrationInstance* Instance = FDMLevelEditorIntegrationInstance::GetMutableIntegrationForWorld(InWorld);
189 Если (!Instance)
191   Завершает вызов без значения
194 Объявляет — const FString PartialAssetPath = Instance->GetLastOpenAssetPartialPath();
195 Вызывает Instance->SetLastAssetOpenPartialPath("")
197 Если (PartialAssetPath.IsEmpty())
199   Завершает вызов без значения
202 Объявляет — TSharedPtr<SDMMaterialDesigner> Designer = Instance->GetMaterialDesigner();
204 Если (!Designer.IsValid())
206   Завершает вызов без значения
209 Объявляет — const FString ModelPath = InWorld->GetPathName() + PartialAssetPath;
211 Если (UObject* Object = FindObject<UObject>(nullptr, *ModelPath, EFindObjectFlags::None))
213   Если (UDynamicMaterialModelBase* MaterialModel = Cast<UDynamicMaterialModelBase>(Object))
215     Вызывает Designer->OpenMaterialModelBase(MaterialModel)
217     Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel))
219       Если (UDMBuildRequestSubsystem* BuildRequestSubsystem = UDMBuildRequestSubsystem::Get())
221         Вызывает BuildRequestSubsystem->AddBuildRequest(EditorOnlyData, /* Dirty Assets */ false)
```

<a id="sym-878326"></a>

## FDMLevelEditorIntegration::Initialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.h, строка 14 · prototype

```
void FDMLevelEditorIntegration::Initialize()
```

[Разбор связанной реализации](symbols-0879.md#sym-878318)

<a id="sym-878327"></a>

## FDMLevelEditorIntegration::Shutdown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.h, строка 16 · prototype

```
void FDMLevelEditorIntegration::Shutdown()
```

[Разбор связанной реализации](symbols-0879.md#sym-878321)

<a id="sym-878328"></a>

## FDMLevelEditorIntegration::GetMaterialDesignerForWorld

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.h, строка 18 · prototype

```
TSharedPtr<SDMMaterialDesigner> FDMLevelEditorIntegration::GetMaterialDesignerForWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0879.md#sym-878322)

<a id="sym-878329"></a>

## FDMLevelEditorIntegration::InvokeTabForWorld

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.h, строка 20 · prototype

```
TSharedPtr<SDockTab> FDMLevelEditorIntegration::InvokeTabForWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0879.md#sym-878323)

<a id="sym-878330"></a>

## FDMLevelEditorIntegration::OnMapTearDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.h, строка 23 · prototype

```
void FDMLevelEditorIntegration::OnMapTearDown(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0879.md#sym-878324)

<a id="sym-878331"></a>

## FDMLevelEditorIntegration::OnMapLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegration.h, строка 25 · prototype

```
void FDMLevelEditorIntegration::OnMapLoad(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0879.md#sym-878325)

<a id="sym-878332"></a>

## FDMLevelEditorIntegrationInstance::AddIntegration

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 28 · function

```
const FDMLevelEditorIntegrationInstance * FDMLevelEditorIntegrationInstance::AddIntegration(const TSharedRef<ILevelEditor> & InLevelEditor)
```

AST · строки 28–44

```
30 Вызывает ValidateInstances()
32 Перебор — for (const FDMLevelEditorIntegrationInstance& Instance : Instances)
34   Если (Instance.LevelEditorWeak == InLevelEditor)
36     Возвращает &Instance
41 Операция — new(Instances) FDMLevelEditorIntegrationInstance(InLevelEditor)
43 Возвращает &Instances.Last()
```

<a id="sym-878333"></a>

## FDMLevelEditorIntegrationInstance::RemoveIntegrations

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 46 · function

```
void FDMLevelEditorIntegrationInstance::RemoveIntegrations()
```

Передаёт управление Instances.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Instances.Empty()
```

<a id="sym-878334"></a>

## FDMLevelEditorIntegrationInstance::GetIntegrationForWorld

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 51 · function

```
const FDMLevelEditorIntegrationInstance * FDMLevelEditorIntegrationInstance::GetIntegrationForWorld(UWorld * InWorld)
```

Возвращает результат GetMutableIntegrationForWorld с аргументами InWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает GetMutableIntegrationForWorld(InWorld)
```

<a id="sym-878335"></a>

## FDMLevelEditorIntegrationInstance::~FDMLevelEditorIntegrationInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 56 · function

```
FDMLevelEditorIntegrationInstance::~FDMLevelEditorIntegrationInstance()
```

AST · строки 56–60

```
58 Вызывает UnregisterSelectionChange()
59 Вызывает UnregisterWithTabManager()
```

<a id="sym-878336"></a>

## FDMLevelEditorIntegrationInstance::GetMaterialDesigner

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 62 · function

```
TSharedPtr<SDMMaterialDesigner> FDMLevelEditorIntegrationInstance::GetMaterialDesigner() const
```

Возвращает результат MaterialDesignerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает MaterialDesignerWeak.Pin()
```

<a id="sym-878337"></a>

## FDMLevelEditorIntegrationInstance::InvokeTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 67 · function

```
TSharedPtr<SDockTab> FDMLevelEditorIntegrationInstance::InvokeTab() const
```

AST · строки 67–97

```
69 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
71 Если (!LevelEditor.IsValid())
73   Возвращает nullptr
76 Объявляет — TSharedPtr<FTabManager> TabManager = LevelEditor->GetTabManager();
78 Если (!TabManager.IsValid())
80   Возвращает nullptr
83 Объявляет — TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(FDynamicMaterialEditorModule::TabId);
85 Если (!Tab.IsValid())
87   Записывает в Tab значение TabManager->TryInvokeTab(FDynamicMaterialEditorModule::TabId)
90 Если (Tab.IsValid())
92   Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
93   Вызывает Tab->DrawAttention()
96 Возвращает Tab
```

<a id="sym-878338"></a>

## FDMLevelEditorIntegrationInstance::GetLastOpenAssetPartialPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 99 · function

```
const FString & FDMLevelEditorIntegrationInstance::GetLastOpenAssetPartialPath() const
```

Границы Ctags · строки 99–102

```
101 Возвращает LastOpenAssetPartialPath
```

<a id="sym-878339"></a>

## FDMLevelEditorIntegrationInstance::SetLastAssetOpenPartialPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 104 · function

```
void FDMLevelEditorIntegrationInstance::SetLastAssetOpenPartialPath(const FString & InPath)
```

Выполняет присваивание LastOpenAssetPartialPath из InPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в LastOpenAssetPartialPath значение InPath
```

<a id="sym-878340"></a>

## FDMLevelEditorIntegrationInstance::ValidateInstances

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 109 · function

```
void FDMLevelEditorIntegrationInstance::ValidateInstances()
```

AST · строки 109–119

```
111 Цикл — for (int32 Index = 0; Index < Instances.Num(); ++Index)
113   Если (!Instances[Index].LevelEditorWeak.IsValid())
115     Вызывает Instances.RemoveAt(Index)
116     Операция — --Index
```

<a id="sym-878341"></a>

## FDMLevelEditorIntegrationInstance::GetMutableIntegrationForWorld

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 121 · function

```
FDMLevelEditorIntegrationInstance * FDMLevelEditorIntegrationInstance::GetMutableIntegrationForWorld(UWorld * InWorld)
```

AST · строки 121–148

```
123 Если (!IsValid(InWorld))
125   Возвращает nullptr
128 Вызывает ValidateInstances()
130 Перебор — for (FDMLevelEditorIntegrationInstance& Instance : Instances)
133   Если (!InWorld)
135     Возвращает &Instance
138   Если (TSharedPtr<ILevelEditor> LevelEditor = Instance.LevelEditorWeak.Pin())
140     Если (LevelEditor->GetWorld() == InWorld)
142       Возвращает &Instance
147 Возвращает nullptr
```

<a id="sym-878342"></a>

## FDMLevelEditorIntegrationInstance::FDMLevelEditorIntegrationInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 150 · function

```
FDMLevelEditorIntegrationInstance::FDMLevelEditorIntegrationInstance(const TSharedRef<ILevelEditor> & InLevelEditor)
```

AST · строки 150–156

```
152 Записывает в LevelEditorWeak значение InLevelEditor
154 Вызывает RegisterSelectionChange()
155 Вызывает RegisterWithTabManager()
```

<a id="sym-878343"></a>

## FDMLevelEditorIntegrationInstance::RegisterSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 158 · function

```
void FDMLevelEditorIntegrationInstance::RegisterSelectionChange()
```

AST · строки 158–184

```
160 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
162 Если (!LevelEditor.IsValid())
164   Завершает вызов без значения
167 Если (USelection* Selection = LevelEditor->GetEditorModeManager().GetSelectedActors())
169   Если (UTypedElementSelectionSet* ActorSelectionSet = Selection->GetElementSelectionSet())
171     Вызывает ActorSelectionSet->OnChanged().AddRaw(this, &FDMLevelEditorIntegrationInstance::OnActorSelectionChanged)
172     Записывает в ActorSelectionSetWeak значение ActorSelectionSet
176 Если (USelection* Selection = LevelEditor->GetEditorModeManager().GetSelectedObjects())
178   Если (UTypedElementSelectionSet* ObjectSelectionSet = Selection->GetElementSelectionSet())
180     Вызывает ObjectSelectionSet->OnChanged().AddRaw(this, &FDMLevelEditorIntegrationInstance::OnObjectSelectionChanged)
181     Записывает в ObjectSelectionSetWeak значение ObjectSelectionSet
```

<a id="sym-878344"></a>

## FDMLevelEditorIntegrationInstance::UnregisterSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 186 · function

```
void FDMLevelEditorIntegrationInstance::UnregisterSelectionChange()
```

AST · строки 186–201

```
188 Объявляет — UTypedElementSelectionSet* ActorSelectionSet = ActorSelectionSetWeak.Get();
190 Если (ActorSelectionSet)
192   Вызывает ActorSelectionSet->OnChanged().RemoveAll(this)
195 Объявляет — UTypedElementSelectionSet* ObjectSelectionSet = ObjectSelectionSetWeak.Get();
197 Если (ObjectSelectionSet)
199   Вызывает ObjectSelectionSet->OnChanged().RemoveAll(this)
```

<a id="sym-878345"></a>

## FDMLevelEditorIntegrationInstance::RegisterWithTabManager

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 203 · function

```
void FDMLevelEditorIntegrationInstance::RegisterWithTabManager()
```

AST · строки 203–261

```
205 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
207 Если (!LevelEditor.IsValid())
209   Завершает вызов без значения
212 Объявляет — TSharedPtr<FTabManager> TabManager = LevelEditor->GetTabManager();
214 Если (!TabManager.IsValid())
216   Завершает вызов без значения
219 Объявляет — static const FText TabText = LOCTEXT("MaterialDesignerTabName", "Material Designer");
221 Объявляет — TSharedRef<FWorkspaceItem> Category = WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory();
224 Объявляет — constexpr auto GroupProjection = Projection(&TSharedRef<FWorkspaceItem>::Get, &FWorkspaceItem::GetFName);
225 Если (const TSharedRef<FWorkspaceItem>* RootGroup = Algo::FindBy(Category->GetChildItems(), FName("MotionDesignGroup"), GroupProjection))
227   Если (const TSharedRef<FWorkspaceItem>* ToolsGroup = Algo::FindBy((*RootGroup)->GetChildItems(), FName("MotionDesignToolsGroup"), GroupProjection))
229     Записывает в Category значение *ToolsGroup
233 Вызывает TabManager->RegisterTabSpawner( FDynamicMaterialEditorModule::TabId, FOnSpawnTab::CreateLambda( [this](const FSpawnTabArgs&) { TSharedRef<SDMMaterialDesigner> NewMaterialDesigner = StaticCastSharedRef<SDMMaterialDesigner>( FDynamicMaterialEditorModule::CreateEditor(nullptr, nullptr) ); MaterialDesignerWeak = NewMaterialDesigner; if (AActor* LastSelectedActor = LastSelectedActorWeak.Get()) { NewMaterialDesigner->OnActorSelected(LastSelectedActor); } return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Content() [ NewMaterialDesigner ]; } ) ) .SetDisplayNameAttribute(TabText) .SetDisplayName(TabText) .SetGroup(Category) .SetIcon(FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()))
```

<a id="sym-878346"></a>

## FDMLevelEditorIntegrationInstance::RegisterWithTabManager::__anon5859d0b20102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 237 · function

```
FDMLevelEditorIntegrationInstance::RegisterWithTabManager::__anon5859d0b20102(const FSpawnTabArgs&)
```

Лямбда AST · строки 237–254

```
236 Захват лямбды — [this]
238 Объявляет — TSharedRef<SDMMaterialDesigner> NewMaterialDesigner = StaticCastSharedRef<SDMMaterialDesigner>( FDynamicMaterialEditorModule::CreateEditor(nullptr, nullptr) );
241 Записывает в MaterialDesignerWeak значение NewMaterialDesigner
243 Если (AActor* LastSelectedActor = LastSelectedActorWeak.Get())
245   Вызывает NewMaterialDesigner->OnActorSelected(LastSelectedActor)
248 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Content() [ NewMaterialDesigner ]
```

<a id="sym-878347"></a>

## FDMLevelEditorIntegrationInstance::UnregisterWithTabManager

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 263 · function

```
void FDMLevelEditorIntegrationInstance::UnregisterWithTabManager()
```

AST · строки 263–280

```
265 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
267 Если (!LevelEditor.IsValid())
269   Завершает вызов без значения
272 Объявляет — TSharedPtr<FTabManager> TabManager = LevelEditor->GetTabManager();
274 Если (!TabManager.IsValid())
276   Завершает вызов без значения
279 Вызывает TabManager->UnregisterTabSpawner(FDynamicMaterialEditorModule::TabId)
```

<a id="sym-878348"></a>

## FDMLevelEditorIntegrationInstance::OnActorSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 282 · function

```
void FDMLevelEditorIntegrationInstance::OnActorSelectionChanged(const UTypedElementSelectionSet * InSelectionSet)
```

AST · строки 282–301

```
284 Объявляет — AActor* NewSelectedActor = nullptr;
286 Перебор — for (AActor* Actor : InSelectionSet->GetSelectedObjects<AActor>())
289   Если (NewSelectedActor != nullptr)
291     Завершает вызов без значения
294   Записывает в NewSelectedActor значение Actor
297 Если (NewSelectedActor)
299   Вызывает OnActorSelected(NewSelectedActor)
```

<a id="sym-878349"></a>

## FDMLevelEditorIntegrationInstance::OnActorSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 303 · function

```
void FDMLevelEditorIntegrationInstance::OnActorSelected(AActor * InActor)
```

AST · строки 303–316

```
305 Если (!IsValid(InActor))
307   Завершает вызов без значения
310 Записывает в LastSelectedActorWeak значение InActor
312 Если (TSharedPtr<SDMMaterialDesigner> MaterialDesigner = GetMaterialDesigner())
314   Вызывает MaterialDesigner->OnActorSelected(InActor)
```

<a id="sym-878350"></a>

## FDMLevelEditorIntegrationInstance::OnObjectSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.cpp, строка 318 · function

```
void FDMLevelEditorIntegrationInstance::OnObjectSelectionChanged(const UTypedElementSelectionSet * InSelectionSet)
```

AST · строки 318–363

```
320 Объявляет — TSharedPtr<SDMMaterialDesigner> MaterialDesigner = GetMaterialDesigner();
322 Если (!MaterialDesigner.IsValid())
324   Завершает вызов без значения
327 Объявляет — UDynamicMaterialModelBase* NewSelectedMaterialModelBase = nullptr;
329 Перебор — for (UDynamicMaterialModelBase* MaterialModelBase : InSelectionSet->GetSelectedObjects<UDynamicMaterialModelBase>())
332   Если (NewSelectedMaterialModelBase != nullptr)
334     Завершает вызов без значения
337   Записывает в NewSelectedMaterialModelBase значение MaterialModelBase
340 Если (NewSelectedMaterialModelBase)
342   Вызывает MaterialDesigner->OnMaterialModelBaseSelected(NewSelectedMaterialModelBase)
343   Завершает вызов без значения
346 Объявляет — UDynamicMaterialInstance* NewSelectedMaterialInstance = nullptr;
348 Перебор — for (UDynamicMaterialInstance* MaterialInstance : InSelectionSet->GetSelectedObjects<UDynamicMaterialInstance>())
351   Если (NewSelectedMaterialInstance != nullptr)
353     Завершает вызов без значения
356   Записывает в NewSelectedMaterialInstance значение MaterialInstance
359 Если (NewSelectedMaterialInstance)
361   Вызывает MaterialDesigner->OnMaterialModelBaseSelected(NewSelectedMaterialInstance->GetMaterialModelBase())
```

<a id="sym-878351"></a>

## FDMLevelEditorIntegrationInstance::AddIntegration

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 21 · prototype

```
const FDMLevelEditorIntegrationInstance * FDMLevelEditorIntegrationInstance::AddIntegration(const TSharedRef<ILevelEditor> & InLevelEditor)
```

[Разбор связанной реализации](symbols-0879.md#sym-878332)

<a id="sym-878352"></a>

## FDMLevelEditorIntegrationInstance::RemoveIntegrations

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 23 · prototype

```
void FDMLevelEditorIntegrationInstance::RemoveIntegrations()
```

[Разбор связанной реализации](symbols-0879.md#sym-878333)

<a id="sym-878353"></a>

## FDMLevelEditorIntegrationInstance::GetIntegrationForWorld

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 25 · prototype

```
const FDMLevelEditorIntegrationInstance * FDMLevelEditorIntegrationInstance::GetIntegrationForWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0879.md#sym-878334)

<a id="sym-878354"></a>

## FDMLevelEditorIntegrationInstance::GetMutableIntegrationForWorld

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 27 · prototype

```
FDMLevelEditorIntegrationInstance * FDMLevelEditorIntegrationInstance::GetMutableIntegrationForWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0879.md#sym-878341)

<a id="sym-878355"></a>

## FDMLevelEditorIntegrationInstance::~FDMLevelEditorIntegrationInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 29 · prototype

```
FDMLevelEditorIntegrationInstance::~FDMLevelEditorIntegrationInstance()
```

[Разбор связанной реализации](symbols-0879.md#sym-878335)

<a id="sym-878356"></a>

## FDMLevelEditorIntegrationInstance::GetMaterialDesigner

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 31 · prototype

```
TSharedPtr<SDMMaterialDesigner> FDMLevelEditorIntegrationInstance::GetMaterialDesigner() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878336)

<a id="sym-878357"></a>

## FDMLevelEditorIntegrationInstance::InvokeTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 33 · prototype

```
TSharedPtr<SDockTab> FDMLevelEditorIntegrationInstance::InvokeTab() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878337)

<a id="sym-878358"></a>

## FDMLevelEditorIntegrationInstance::GetLastOpenAssetPartialPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 35 · prototype

```
const FString & FDMLevelEditorIntegrationInstance::GetLastOpenAssetPartialPath() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878338)

<a id="sym-878359"></a>

## FDMLevelEditorIntegrationInstance::SetLastAssetOpenPartialPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 37 · prototype

```
void FDMLevelEditorIntegrationInstance::SetLastAssetOpenPartialPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0879.md#sym-878339)

<a id="sym-878360"></a>

## FDMLevelEditorIntegrationInstance::ValidateInstances

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 42 · prototype

```
void FDMLevelEditorIntegrationInstance::ValidateInstances()
```

[Разбор связанной реализации](symbols-0879.md#sym-878340)

<a id="sym-878361"></a>

## FDMLevelEditorIntegrationInstance::FDMLevelEditorIntegrationInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 51 · prototype

```
FDMLevelEditorIntegrationInstance::FDMLevelEditorIntegrationInstance(const TSharedRef<ILevelEditor> & InLevelEditor)
```

[Разбор связанной реализации](symbols-0879.md#sym-878342)

<a id="sym-878362"></a>

## FDMLevelEditorIntegrationInstance::RegisterSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 53 · prototype

```
void FDMLevelEditorIntegrationInstance::RegisterSelectionChange()
```

[Разбор связанной реализации](symbols-0879.md#sym-878343)

<a id="sym-878363"></a>

## FDMLevelEditorIntegrationInstance::UnregisterSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 55 · prototype

```
void FDMLevelEditorIntegrationInstance::UnregisterSelectionChange()
```

[Разбор связанной реализации](symbols-0879.md#sym-878344)

<a id="sym-878364"></a>

## FDMLevelEditorIntegrationInstance::RegisterWithTabManager

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 57 · prototype

```
void FDMLevelEditorIntegrationInstance::RegisterWithTabManager()
```

[Разбор связанной реализации](symbols-0879.md#sym-878345)

<a id="sym-878365"></a>

## FDMLevelEditorIntegrationInstance::UnregisterWithTabManager

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 59 · prototype

```
void FDMLevelEditorIntegrationInstance::UnregisterWithTabManager()
```

[Разбор связанной реализации](symbols-0879.md#sym-878347)

<a id="sym-878366"></a>

## FDMLevelEditorIntegrationInstance::OnActorSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 61 · prototype

```
void FDMLevelEditorIntegrationInstance::OnActorSelectionChanged(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-0879.md#sym-878348)

<a id="sym-878367"></a>

## FDMLevelEditorIntegrationInstance::OnActorSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 63 · prototype

```
void FDMLevelEditorIntegrationInstance::OnActorSelected(AActor * InActor)
```

[Разбор связанной реализации](symbols-0879.md#sym-878349)

<a id="sym-878368"></a>

## FDMLevelEditorIntegrationInstance::OnObjectSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/LevelEditor/DMLevelEditorIntegrationInstance.h, строка 65 · prototype

```
void FDMLevelEditorIntegrationInstance::OnObjectSelectionChanged(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-0879.md#sym-878350)

<a id="sym-878369"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.cpp, строка 16 · function

```
FText UAssetDefinition_DynamicMaterialInstance::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MaterialDesigner", "Material Designer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("MaterialDesigner", "Material Designer")
```

<a id="sym-878370"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.cpp, строка 21 · function

```
FText UAssetDefinition_DynamicMaterialInstance::GetAssetDisplayName(const FAssetData & InAssetData) const
```

AST · строки 21–36

```
23 Объявляет — const FString ModelTypeTag = UDynamicMaterialInstance::GetMaterialTypeTag(InAssetData);
25 Если (ModelTypeTag == UDynamicMaterialInstance::ModelTypeTag_Material)
27   Возвращает LOCTEXT("MaterialDesignerMaterial", "MD Material")
30 Если (ModelTypeTag == UDynamicMaterialInstance::ModelTypeTag_Instance)
32   Возвращает LOCTEXT("MaterialDesignerInstance", "MD Instance")
35 Возвращает GetAssetDisplayName()
```

<a id="sym-878371"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.cpp, строка 38 · function

```
TSoftClassPtr<> UAssetDefinition_DynamicMaterialInstance::GetAssetClass() const
```

Возвращает результат UDynamicMaterialInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает UDynamicMaterialInstance::StaticClass()
```

<a id="sym-878372"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.cpp, строка 43 · function

```
FLinearColor UAssetDefinition_DynamicMaterialInstance::GetAssetColor() const
```

AST · строки 43–46

```
45 Возвращает FLinearColor(FColor(64, 192, 64))
```

<a id="sym-878373"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetCategories

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.cpp, строка 48 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DynamicMaterialInstance::GetAssetCategories() const
```

AST · строки 48–52

```
50 Объявляет — static TArray<FAssetCategoryPath> Categories = {EAssetCategoryPaths::Material};
51 Возвращает Categories
```

<a id="sym-878374"></a>

## UAssetDefinition_DynamicMaterialInstance::LoadThumbnailInfo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.cpp, строка 54 · function

```
UThumbnailInfo * UAssetDefinition_DynamicMaterialInstance::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 54–71

```
56 Объявляет — const UDynamicMaterialEditorSettings* Settings = GetDefault<UDynamicMaterialEditorSettings>();
58 Если (!Settings)
60   Возвращает nullptr
63 Объявляет — UDynamicMaterialInstance* MaterialInstance = Cast<UDynamicMaterialInstance>(InAsset.GetAsset());
65 Если (!MaterialInstance)
67   Возвращает nullptr
70 Возвращает UE::Editor::FindOrCreateThumbnailInfo<USceneThumbnailInfoWithPrimitive>(MaterialInstance)
```

<a id="sym-878375"></a>

## UAssetDefinition_DynamicMaterialInstance::OpenAssets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.cpp, строка 73 · function

```
EAssetCommandResult UAssetDefinition_DynamicMaterialInstance::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 73–105

```
75 Объявляет — TArray<UObject*> MaterialModels;
77 Перебор — for (UObject* Object : InOpenArgs.LoadObjects<UDynamicMaterialInstance>())
79   Объявляет — UDynamicMaterialInstance* Instance = Cast<UDynamicMaterialInstance>(Object);
81   Если (!Instance)
83     Переходит к следующей итерации — continue;
86   Объявляет — UDynamicMaterialModelBase* MaterialModelBase = Instance->GetMaterialModelBase();
88   Если (!MaterialModelBase)
90     Переходит к следующей итерации — continue;
93   Вызывает MaterialModels.Add(MaterialModelBase)
96 Если (MaterialModels.IsEmpty())
98   Возвращает EAssetCommandResult::Unhandled
101 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
102 Вызывает AssetTools.OpenEditorForAssets(MaterialModels)
104 Возвращает EAssetCommandResult::Handled
```

<a id="sym-878376"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.h, строка 17 · prototype

```
FText UAssetDefinition_DynamicMaterialInstance::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878369)

Комментарий исходника

```
~ Begin UAssetDefinition Begin
```

<a id="sym-878377"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.h, строка 18 · prototype

```
FText UAssetDefinition_DynamicMaterialInstance::GetAssetDisplayName(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878370)

<a id="sym-878378"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DynamicMaterialInstance::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-878379"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.h, строка 20 · prototype

```
FLinearColor UAssetDefinition_DynamicMaterialInstance::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878372)

<a id="sym-878380"></a>

## UAssetDefinition_DynamicMaterialInstance::GetAssetCategories

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DynamicMaterialInstance::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878373)

<a id="sym-878381"></a>

## UAssetDefinition_DynamicMaterialInstance::LoadThumbnailInfo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.h, строка 22 · prototype

```
UThumbnailInfo * UAssetDefinition_DynamicMaterialInstance::LoadThumbnailInfo(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878374)

<a id="sym-878382"></a>

## UAssetDefinition_DynamicMaterialInstance::OpenAssets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/AssetDefinition_DynamicMaterialInstance.h, строка 23 · prototype

```
EAssetCommandResult UAssetDefinition_DynamicMaterialInstance::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878375)

<a id="sym-878383"></a>

## UDynamicMaterialInstanceFactory::UDynamicMaterialInstanceFactory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/DynamicMaterialInstanceFactory.cpp, строка 18 · function

```
UDynamicMaterialInstanceFactory::UDynamicMaterialInstanceFactory()
```

AST · строки 18–26

```
20 Записывает в SupportedClass значение UDynamicMaterialInstance::StaticClass()
22 Записывает в bCreateNew значение true
23 Записывает в bEditAfterNew значение true
24 Записывает в bEditorImport значение false
25 Записывает в bText значение false
```

<a id="sym-878384"></a>

## UDynamicMaterialInstanceFactory::FactoryCreateNew

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/DynamicMaterialInstanceFactory.cpp, строка 28 · function

```
UObject * UDynamicMaterialInstanceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 28–94

```
31 Вызывает check(InClass->IsChildOf(UDynamicMaterialInstance::StaticClass()))
33 Если (InName.IsNone())
35   Записывает в InName значение MakeUniqueObjectName(InParent, UDynamicMaterialInstance::StaticClass(), TEXT("MaterialDesigner"))
38 Объявляет — UDynamicMaterialInstance* NewInstance = NewObject<UDynamicMaterialInstance>(InParent, InClass, InName, InFlags | RF_Transactional);
39 Вызывает check(NewInstance)
41 Объявляет — UDynamicMaterialModelFactory* EditorFactory = NewObject<UDynamicMaterialModelFactory>();
42 Вызывает check(EditorFactory)
44 Объявляет — UDynamicMaterialModelBase* ModelBase = Cast<UDynamicMaterialModelBase>(InContext);
46 Если (!ModelBase)
48   Записывает в ModelBase значение Cast<UDynamicMaterialModel>(EditorFactory->FactoryCreateNew( UDynamicMaterialModel::StaticClass(), NewInstance, NAME_None, RF_Transactional | RF_Public, nullptr, GWarn))
50   Вызывает check(ModelBase)
53 Объявляет — const FDMInitializationGuard InitGuard;
55 Вызывает NewInstance->SetMaterialModel(ModelBase)
57 Вызывает ModelBase->SetDynamicMaterialInstance(NewInstance)
59 Если (UDynamicMaterialModel* MaterialModel = Cast<UDynamicMaterialModel>(ModelBase))
61   Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = MaterialModel->GetEditorOnlyData())
63     Вызывает ModelEditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Async)
67 Вызывает NewInstance->InitializeMIDPublic()
69 Если (InParent)
71   Если (AActor* Actor = InParent->GetTypedOuter<AActor>())
73     Если (Actor->bIsEditorPreviewActor)
76       Возвращает NewInstance
81 Если (FEngineAnalytics::IsAvailable())
83   Объявляет — static const FString AssetType = TEXT("Asset");
84   Объявляет — static const FString SubobjectType = TEXT("Subobject");
86   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
87   Вызывает Attributes.Reserve(2)
88   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Action"), TEXT("MaterialCreated")))
89   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ActionDetails"), NewInstance->IsAsset() ? AssetType : SubobjectType))
90   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MaterialDesigner"), Attributes)
93 Возвращает NewInstance
```

<a id="sym-878385"></a>

## UDynamicMaterialInstanceFactory::GetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/DynamicMaterialInstanceFactory.cpp, строка 96 · function

```
FText UDynamicMaterialInstanceFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MaterialDesignerInstance", "Material Designer Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает LOCTEXT("MaterialDesignerInstance", "Material Designer Material")
```

<a id="sym-878386"></a>

## UDynamicMaterialInstanceFactory::GetToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Material/DynamicMaterialInstanceFactory.cpp, строка 101 · function

```
FText UDynamicMaterialInstanceFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "MaterialDesignerInstanceTooltip", "The Material Designer Material is a combination of a Material Instance Dyanmic and a Material Designer Model.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает LOCTEXT("MaterialDesignerInstanceTooltip", "The Material Designer Material is a combination of a Material Instance Dyanmic and a Material Designer Model.")
```

<a id="sym-878387"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.cpp, строка 13 · function

```
FText UAssetDefinition_DynamicMaterialModel::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DynamicMaterialModel", "Dynamic Material Model". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("DynamicMaterialModel", "Dynamic Material Model")
```

<a id="sym-878388"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.cpp, строка 18 · function

```
FText UAssetDefinition_DynamicMaterialModel::GetAssetDisplayName(const FAssetData & InAssetData) const
```

Возвращает результат GetAssetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает GetAssetDisplayName()
```

<a id="sym-878389"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.cpp, строка 23 · function

```
TSoftClassPtr<> UAssetDefinition_DynamicMaterialModel::GetAssetClass() const
```

Возвращает результат UDynamicMaterialModel::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UDynamicMaterialModel::StaticClass()
```

<a id="sym-878390"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.cpp, строка 28 · function

```
FLinearColor UAssetDefinition_DynamicMaterialModel::GetAssetColor() const
```

AST · строки 28–31

```
30 Возвращает FLinearColor(FColor(96, 192, 96))
```

<a id="sym-878391"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetCategories

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.cpp, строка 33 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DynamicMaterialModel::GetAssetCategories() const
```

AST · строки 33–37

```
35 Объявляет — static const TArray<FAssetCategoryPath> Categories = {EAssetCategoryPaths::Material};
36 Возвращает Categories
```

<a id="sym-878392"></a>

## UAssetDefinition_DynamicMaterialModel::OpenAssets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.cpp, строка 39 · function

```
EAssetCommandResult UAssetDefinition_DynamicMaterialModel::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 39–68

```
41 Перебор — for (UObject* Object : InOpenArgs.LoadObjects<UDynamicMaterialModel>())
43   Объявляет — UDynamicMaterialModel* MaterialModel = Cast<UDynamicMaterialModel>(Object);
45   Если (!MaterialModel)
47     Переходит к следующей итерации — continue;
50   Объявляет — UWorld* World = MaterialModel->GetWorld();
52   Если (!World && InOpenArgs.ToolkitHost.IsValid())
54     Записывает в World значение InOpenArgs.ToolkitHost->GetWorld()
57   Вызывает FDynamicMaterialEditorModule::Get().OpenMaterialModel( MaterialModel, World, /* Invoke Tab */ true )
64   Возвращает EAssetCommandResult::Handled
67 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-878393"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.h, строка 15 · prototype

```
FText UAssetDefinition_DynamicMaterialModel::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878387)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-878394"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.h, строка 16 · prototype

```
FText UAssetDefinition_DynamicMaterialModel::GetAssetDisplayName(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878388)

<a id="sym-878395"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DynamicMaterialModel::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-878396"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_DynamicMaterialModel::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878390)

<a id="sym-878397"></a>

## UAssetDefinition_DynamicMaterialModel::GetAssetCategories

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DynamicMaterialModel::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878391)

<a id="sym-878398"></a>

## UAssetDefinition_DynamicMaterialModel::OpenAssets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModel.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_DynamicMaterialModel::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878392)

<a id="sym-878399"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.cpp, строка 13 · function

```
FText UAssetDefinition_DynamicMaterialModelDynamic::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DynamicMaterialModel", "Dynamic Material Model Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("DynamicMaterialModel", "Dynamic Material Model Instance")
```

<a id="sym-878400"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.cpp, строка 18 · function

```
FText UAssetDefinition_DynamicMaterialModelDynamic::GetAssetDisplayName(const FAssetData & InAssetData) const
```

Возвращает результат GetAssetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает GetAssetDisplayName()
```

<a id="sym-878401"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.cpp, строка 23 · function

```
TSoftClassPtr<> UAssetDefinition_DynamicMaterialModelDynamic::GetAssetClass() const
```

Возвращает результат UDynamicMaterialModelDynamic::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UDynamicMaterialModelDynamic::StaticClass()
```

<a id="sym-878402"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.cpp, строка 28 · function

```
FLinearColor UAssetDefinition_DynamicMaterialModelDynamic::GetAssetColor() const
```

AST · строки 28–32

```
31 Возвращает FLinearColor(FColor(136, 232, 136))
```

<a id="sym-878403"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetCategories

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.cpp, строка 34 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DynamicMaterialModelDynamic::GetAssetCategories() const
```

AST · строки 34–38

```
36 Объявляет — static const TArray<FAssetCategoryPath> Categories = {EAssetCategoryPaths::Material};
37 Возвращает Categories
```

<a id="sym-878404"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::OpenAssets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.cpp, строка 40 · function

```
EAssetCommandResult UAssetDefinition_DynamicMaterialModelDynamic::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 40–69

```
42 Перебор — for (UObject* Object : InOpenArgs.LoadObjects<UDynamicMaterialModelDynamic>())
44   Объявляет — UDynamicMaterialModelDynamic* MaterialModel = Cast<UDynamicMaterialModelDynamic>(Object);
46   Если (!MaterialModel)
48     Переходит к следующей итерации — continue;
51   Объявляет — UWorld* World = MaterialModel->GetWorld();
53   Если (!World && InOpenArgs.ToolkitHost.IsValid())
55     Записывает в World значение InOpenArgs.ToolkitHost->GetWorld()
58   Вызывает FDynamicMaterialEditorModule::Get().OpenMaterialModel( MaterialModel, World, /* Invoke Tab */ true )
65   Возвращает EAssetCommandResult::Handled
68 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-878405"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.h, строка 15 · prototype

```
FText UAssetDefinition_DynamicMaterialModelDynamic::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878399)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-878406"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.h, строка 16 · prototype

```
FText UAssetDefinition_DynamicMaterialModelDynamic::GetAssetDisplayName(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878400)

<a id="sym-878407"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DynamicMaterialModelDynamic::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-878408"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_DynamicMaterialModelDynamic::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878402)

<a id="sym-878409"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::GetAssetCategories

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DynamicMaterialModelDynamic::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878403)

<a id="sym-878410"></a>

## UAssetDefinition_DynamicMaterialModelDynamic::OpenAssets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/AssetDefinition_DynamicMaterialModelDynamic.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_DynamicMaterialModelDynamic::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878404)

<a id="sym-878411"></a>

## FDMMaterialBuildState::FDMMaterialBuildState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 24 · function

```
FDMMaterialBuildState::FDMMaterialBuildState(UMaterial * InDynamicMaterial,UDynamicMaterialModel * InMaterialModel,bool bInDirtyAssets)
```

AST · строки 24–41

```
25 Инициализирует — : DynamicMaterial(InDynamicMaterial) , MaterialModel(InMaterialModel) , bDirtyAssets(bInDirtyAssets) , bIgnoreUVs(false) , Utils(MakeShared<FDMMaterialBuildUtils>(*this))
31 Вызывает check(InDynamicMaterial)
32 Вызывает check(InMaterialModel)
34 Если (GUndo)
36   Вызывает DynamicMaterial->Modify()
39 Вызывает DynamicMaterial->GetEditorOnlyData()->ExpressionCollection.Empty()
40 Вызывает DynamicMaterial->EditorParameters.Empty()
```

<a id="sym-878412"></a>

## FDMMaterialBuildState::~FDMMaterialBuildState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 43 · function

```
FDMMaterialBuildState::~FDMMaterialBuildState()
```

AST · строки 43–48

```
45 Вызывает FDMMaterialNodeArranger(DynamicMaterial).ArrangeNodes()
47 Вызывает BuildMaterial()
```

<a id="sym-878413"></a>

## FDMMaterialBuildState::GetDynamicMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 50 · function

```
UMaterial * FDMMaterialBuildState::GetDynamicMaterial() const
```

AST · строки 50–53

```
52 Возвращает DynamicMaterial
```

<a id="sym-878414"></a>

## FDMMaterialBuildState::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 55 · function

```
UDynamicMaterialModel * FDMMaterialBuildState::GetMaterialModel() const
```

AST · строки 55–58

```
57 Возвращает MaterialModel
```

<a id="sym-878415"></a>

## FDMMaterialBuildState::GetCurrentMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 60 · function

```
const UDMMaterialProperty * FDMMaterialBuildState::GetCurrentMaterialProperty() const
```

AST · строки 60–63

```
62 Возвращает CurrentProperty
```

<a id="sym-878416"></a>

## FDMMaterialBuildState::SetCurrentMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 65 · function

```
void FDMMaterialBuildState::SetCurrentMaterialProperty(const UDMMaterialProperty * InProperty)
```

Выполняет присваивание CurrentProperty из InProperty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в CurrentProperty значение InProperty
```

<a id="sym-878417"></a>

## FDMMaterialBuildState::SetIgnoreUVs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 70 · function

```
void FDMMaterialBuildState::SetIgnoreUVs()
```

Выполняет присваивание bIgnoreUVs из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в bIgnoreUVs значение true
```

<a id="sym-878418"></a>

## FDMMaterialBuildState::SetPreviewObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 75 · function

```
void FDMMaterialBuildState::SetPreviewObject(UObject * InObject)
```

AST · строки 75–84

```
77 Записывает в PreviewObject значение InObject
78 Записывает в DynamicMaterial->MaterialDomain значение EMaterialDomain::MD_UI
80 Если (UDynamicMaterialEditorSettings::Get()->bPreviewImagesUseTextureUVs == false)
82   Вызывает SetIgnoreUVs()
```

<a id="sym-878419"></a>

## FDMMaterialBuildState::GetBuildUtils

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 86 · function

```
IDMMaterialBuildUtilsInterface & FDMMaterialBuildState::GetBuildUtils() const
```

Границы Ctags · строки 86–89

```
88 Возвращает *Utils
```

<a id="sym-878420"></a>

## FDMMaterialBuildState::GetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 91 · function

```
FExpressionInput * FDMMaterialBuildState::GetMaterialProperty(EDMMaterialPropertyType InProperty) const
```

AST · строки 91–156

```
93 Объявляет — UMaterialEditorOnlyData* EditorOnlyData = DynamicMaterial->GetEditorOnlyData();
95 Если (!EditorOnlyData)
97   Возвращает nullptr
100 Выбор ветви — switch (InProperty)
102   Ветка EDMMaterialPropertyType::AmbientOcclusion
103     Возвращает &(EditorOnlyData->AmbientOcclusion)
105   Ветка EDMMaterialPropertyType::Anisotropy
106     Возвращает &(EditorOnlyData->Anisotropy)
108   Ветка EDMMaterialPropertyType::BaseColor
109     Возвращает &(EditorOnlyData->BaseColor)
111   Ветка EDMMaterialPropertyType::EmissiveColor
112     Возвращает &(EditorOnlyData->EmissiveColor)
114   Ветка EDMMaterialPropertyType::Metallic
115     Возвращает &(EditorOnlyData->Metallic)
117   Ветка EDMMaterialPropertyType::Normal
118     Возвращает &(EditorOnlyData->Normal)
120   Ветка EDMMaterialPropertyType::Opacity
121     Возвращает &(EditorOnlyData->Opacity)
123   Ветка EDMMaterialPropertyType::OpacityMask
124     Возвращает &(EditorOnlyData->OpacityMask)
126   Ветка EDMMaterialPropertyType::PixelDepthOffset
127     Возвращает &(EditorOnlyData->PixelDepthOffset)
129   Ветка EDMMaterialPropertyType::Refraction
130     Возвращает &(EditorOnlyData->Refraction)
132   Ветка EDMMaterialPropertyType::Roughness
133     Возвращает &(EditorOnlyData->Roughness)
135   Ветка EDMMaterialPropertyType::Specular
136     Возвращает &(EditorOnlyData->Specular)
138   Ветка EDMMaterialPropertyType::Tangent
139     Возвращает &(EditorOnlyData->Tangent)
141   Ветка EDMMaterialPropertyType::WorldPositionOffset
142     Возвращает &(EditorOnlyData->WorldPositionOffset)
144   Ветка EDMMaterialPropertyType::Displacement
145     Возвращает &(EditorOnlyData->Displacement)
147   Ветка EDMMaterialPropertyType::SubsurfaceColor
148     Возвращает &(EditorOnlyData->SubsurfaceColor)
150   Ветка EDMMaterialPropertyType::SurfaceThickness
151     Возвращает &(EditorOnlyData->SurfaceThickness)
153   Ветка default
154     Возвращает nullptr
```

<a id="sym-878421"></a>

## FDMMaterialBuildState::HasSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 161 · function

```
bool FDMMaterialBuildState::HasSlot(const UDMMaterialSlot * InSlot) const
```

Возвращает результат Slots.Contains с аргументами InSlot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает Slots.Contains(InSlot)
```

<a id="sym-878422"></a>

## FDMMaterialBuildState::GetSlotExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 166 · function

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetSlotExpressions(const UDMMaterialSlot * InSlot) const
```

Границы Ctags · строки 166–174

```
168 Если (const TArray<UMaterialExpression*>* SlotExpressions = Slots.Find(InSlot))
170   Возвращает *SlotExpressions
173 Возвращает UE::DynamicMaterialEditor::Private::EmptyExpressionSet
```

<a id="sym-878423"></a>

## FDMMaterialBuildState::GetLastSlotExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 176 · function

```
UMaterialExpression * FDMMaterialBuildState::GetLastSlotExpression(const UDMMaterialSlot * InSlot) const
```

AST · строки 176–186

```
178 Объявляет — const TArray<UMaterialExpression*>* SlotExpressions = Slots.Find(InSlot);
180 Если (ensure(SlotExpressions))
182   Возвращает SlotExpressions->Last()
185 Возвращает nullptr
```

<a id="sym-878424"></a>

## FDMMaterialBuildState::AddSlotExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 188 · function

```
void FDMMaterialBuildState::AddSlotExpressions(const UDMMaterialSlot * InSlot,const TArray<UMaterialExpression * > & InSlotExpressions)
```

AST · строки 188–201

```
190 Если (ensure(!HasSlot(InSlot)))
192   Если (ensure(!InSlotExpressions.IsEmpty()))
194     Вызывает Slots.Emplace(InSlot, InSlotExpressions)
196   Иначе
198     Вызывает Slots.Emplace(InSlot, {Utils->CreateDefaultExpression()})
```

<a id="sym-878425"></a>

## FDMMaterialBuildState::HasSlotProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 203 · function

```
bool FDMMaterialBuildState::HasSlotProperties(const UDMMaterialSlot * InSlot) const
```

AST · строки 203–211

```
205 Если (ensure(HasSlot(InSlot)))
207   Возвращает SlotProperties.Contains(InSlot)
210 Возвращает false
```

<a id="sym-878426"></a>

## FDMMaterialBuildState::AddSlotPropertyExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 213 · function

```
void FDMMaterialBuildState::AddSlotPropertyExpressions(const UDMMaterialSlot * InSlot,const TMap<EDMMaterialPropertyType,TArray<UMaterialExpression * >> & InSlotPropertyExpressions)
```

AST · строки 213–220

```
215 Если (ensure(!HasSlotProperties(InSlot)))
217   Вызывает ensure(!InSlotPropertyExpressions.IsEmpty())
218   Вызывает SlotProperties.Emplace(InSlot, InSlotPropertyExpressions)
```

<a id="sym-878427"></a>

## FDMMaterialBuildState::GetSlotPropertyExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 222 · function

```
const TMap<EDMMaterialPropertyType,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetSlotPropertyExpressions(const UDMMaterialSlot * InSlot)
```

Границы Ctags · строки 222–230

```
224 Если (ensure(HasSlotProperties(InSlot)))
226   Возвращает SlotProperties[InSlot]
229 Возвращает UE::DynamicMaterialEditor::Private::EmptySlotPropertyMap
```

<a id="sym-878428"></a>

## FDMMaterialBuildState::GetLastSlotPropertyExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 232 · function

```
UMaterialExpression * FDMMaterialBuildState::GetLastSlotPropertyExpression(const UDMMaterialSlot * InSlot,EDMMaterialPropertyType InMaterialProperty) const
```

AST · строки 232–247

```
234 Объявляет — const TMap<EDMMaterialPropertyType, TArray<UMaterialExpression*>>* MapPtr = SlotProperties.Find(InSlot);
236 Если (ensure(MapPtr))
238   Объявляет — const TArray<UMaterialExpression*>* ListPtr = MapPtr->Find(InMaterialProperty);
240   Если (ListPtr && !ListPtr->IsEmpty())
242     Возвращает ListPtr->Last()
246 Возвращает nullptr
```

<a id="sym-878429"></a>

## FDMMaterialBuildState::GetSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 249 · function

```
TArray<const UDMMaterialSlot * > FDMMaterialBuildState::GetSlots() const
```

AST · строки 249–254

```
251 Объявляет — TArray<const UDMMaterialSlot*> Keys;
252 Вызывает Slots.GetKeys(Keys)
253 Возвращает Keys
```

<a id="sym-878430"></a>

## FDMMaterialBuildState::GetSlotMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 256 · function

```
const TMap<const UDMMaterialSlot *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetSlotMap() const
```

Границы Ctags · строки 256–259

```
258 Возвращает Slots
```

<a id="sym-878431"></a>

## FDMMaterialBuildState::HasLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 264 · function

```
bool FDMMaterialBuildState::HasLayer(const UDMMaterialLayerObject * InLayer) const
```

Возвращает результат Layers.Contains с аргументами InLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает Layers.Contains(InLayer)
```

<a id="sym-878432"></a>

## FDMMaterialBuildState::GetLayerExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 269 · function

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetLayerExpressions(const UDMMaterialLayerObject * InLayer) const
```

Границы Ctags · строки 269–277

```
271 Если (const TArray<UMaterialExpression*>* LayerExpressions = Layers.Find(InLayer))
273   Возвращает *LayerExpressions
276 Возвращает UE::DynamicMaterialEditor::Private::EmptyExpressionSet
```

<a id="sym-878433"></a>

## FDMMaterialBuildState::GetLastLayerExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 279 · function

```
UMaterialExpression * FDMMaterialBuildState::GetLastLayerExpression(const UDMMaterialLayerObject * InLayer) const
```

AST · строки 279–289

```
281 Объявляет — const TArray<UMaterialExpression*>* LayerExpressions = Layers.Find(InLayer);
283 Если (ensure(LayerExpressions))
285   Возвращает LayerExpressions->Last()
288 Возвращает nullptr
```

<a id="sym-878434"></a>

## FDMMaterialBuildState::AddLayerExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 291 · function

```
void FDMMaterialBuildState::AddLayerExpressions(const UDMMaterialLayerObject * InLayer,const TArray<UMaterialExpression * > & InLayerExpressions)
```

AST · строки 291–304

```
293 Если (ensure(!HasLayer(InLayer)))
295   Если (ensure(!InLayerExpressions.IsEmpty()))
297     Вызывает Layers.Emplace(InLayer, InLayerExpressions)
299   Иначе
301     Вызывает Layers.Emplace(InLayer, {Utils->CreateDefaultExpression()})
```

<a id="sym-878435"></a>

## FDMMaterialBuildState::GetLayers

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 306 · function

```
TArray<const UDMMaterialLayerObject * > FDMMaterialBuildState::GetLayers() const
```

AST · строки 306–311

```
308 Объявляет — TArray<const UDMMaterialLayerObject*> Keys;
309 Вызывает Layers.GetKeys(Keys)
310 Возвращает Keys
```

<a id="sym-878436"></a>

## FDMMaterialBuildState::GetLayerMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 313 · function

```
const TMap<const UDMMaterialLayerObject *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetLayerMap() const
```

Границы Ctags · строки 313–316

```
315 Возвращает Layers
```

<a id="sym-878437"></a>

## FDMMaterialBuildState::HasStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 321 · function

```
bool FDMMaterialBuildState::HasStage(const UDMMaterialStage * InStage) const
```

Возвращает результат Stages.Contains с аргументами InStage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает Stages.Contains(InStage)
```

<a id="sym-878438"></a>

## FDMMaterialBuildState::GetStageExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 326 · function

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetStageExpressions(const UDMMaterialStage * InStage) const
```

Границы Ctags · строки 326–334

```
328 Если (const TArray<UMaterialExpression*>* StageExpressions = Stages.Find(InStage))
330   Возвращает *StageExpressions
333 Возвращает UE::DynamicMaterialEditor::Private::EmptyExpressionSet
```

<a id="sym-878439"></a>

## FDMMaterialBuildState::GetLastStageExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 336 · function

```
UMaterialExpression * FDMMaterialBuildState::GetLastStageExpression(const UDMMaterialStage * InStage) const
```

AST · строки 336–346

```
338 Объявляет — const TArray<UMaterialExpression*>* StageExpressions = Stages.Find(InStage);
340 Если (ensure(StageExpressions))
342   Возвращает StageExpressions->Last()
345 Возвращает nullptr
```

<a id="sym-878440"></a>

## FDMMaterialBuildState::AddStageExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 348 · function

```
void FDMMaterialBuildState::AddStageExpressions(const UDMMaterialStage * InStage,const TArray<UMaterialExpression * > & InStageExpressions)
```

AST · строки 348–361

```
350 Если (ensure(!HasStage(InStage)))
352   Если (ensure(!InStageExpressions.IsEmpty()))
354     Вызывает Stages.Emplace(InStage, InStageExpressions)
356   Иначе
358     Вызывает Stages.Emplace(InStage, {Utils->CreateDefaultExpression()})
```

<a id="sym-878441"></a>

## FDMMaterialBuildState::GetStages

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 363 · function

```
TArray<const UDMMaterialStage * > FDMMaterialBuildState::GetStages() const
```

AST · строки 363–368

```
365 Объявляет — TArray<const UDMMaterialStage*> Keys;
366 Вызывает Stages.GetKeys(Keys)
367 Возвращает Keys
```

<a id="sym-878442"></a>

## FDMMaterialBuildState::GetStageMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 370 · function

```
const TMap<const UDMMaterialStage *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetStageMap() const
```

Границы Ctags · строки 370–373

```
372 Возвращает Stages
```

<a id="sym-878443"></a>

## FDMMaterialBuildState::HasStageSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 378 · function

```
bool FDMMaterialBuildState::HasStageSource(const UDMMaterialStageSource * InStageSource) const
```

Возвращает результат StageSources.Contains с аргументами InStageSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает StageSources.Contains(InStageSource)
```

<a id="sym-878444"></a>

## FDMMaterialBuildState::GetStageSourceExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 383 · function

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetStageSourceExpressions(const UDMMaterialStageSource * InStageSource) const
```

Границы Ctags · строки 383–391

```
385 Если (const TArray<UMaterialExpression*>* StageSourceExpressions = StageSources.Find(InStageSource))
387   Возвращает *StageSourceExpressions
390 Возвращает UE::DynamicMaterialEditor::Private::EmptyExpressionSet
```

<a id="sym-878445"></a>

## FDMMaterialBuildState::GetLastStageSourceExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 393 · function

```
UMaterialExpression * FDMMaterialBuildState::GetLastStageSourceExpression(const UDMMaterialStageSource * InStageSource) const
```

AST · строки 393–403

```
395 Объявляет — const TArray<UMaterialExpression*>* StageSourceExpressions = StageSources.Find(InStageSource);
397 Если (ensure(StageSourceExpressions))
399   Возвращает StageSourceExpressions->Last()
402 Возвращает nullptr
```

<a id="sym-878446"></a>

## FDMMaterialBuildState::AddStageSourceExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 405 · function

```
void FDMMaterialBuildState::AddStageSourceExpressions(const UDMMaterialStageSource * InStageSource,const TArray<UMaterialExpression * > & InStageSourceExpressions)
```

AST · строки 405–418

```
407 Если (ensure(!HasStageSource(InStageSource)))
409   Если (!InStageSourceExpressions.IsEmpty())
411     Вызывает StageSources.Emplace(InStageSource, InStageSourceExpressions)
413   Иначе
415     Вызывает StageSources.Emplace(InStageSource, {Utils->CreateDefaultExpression()})
```

<a id="sym-878447"></a>

## FDMMaterialBuildState::GetStageSources

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 420 · function

```
TArray<const UDMMaterialStageSource * > FDMMaterialBuildState::GetStageSources() const
```

AST · строки 420–425

```
422 Объявляет — TArray<const UDMMaterialStageSource*> Keys;
423 Вызывает StageSources.GetKeys(Keys)
424 Возвращает Keys
```

<a id="sym-878448"></a>

## FDMMaterialBuildState::GetStageSourceMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 427 · function

```
const TMap<const UDMMaterialStageSource *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetStageSourceMap() const
```

Границы Ctags · строки 427–430

```
429 Возвращает StageSources
```

<a id="sym-878449"></a>

## FDMMaterialBuildState::HasValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 435 · function

```
bool FDMMaterialBuildState::HasValue(const UDMMaterialValue * InValue) const
```

Возвращает результат Values.Contains с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает Values.Contains(InValue)
```

<a id="sym-878450"></a>

## FDMMaterialBuildState::GetValueExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 440 · function

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetValueExpressions(const UDMMaterialValue * InValue) const
```

Границы Ctags · строки 440–448

```
442 Если (ensure(HasValue(InValue)))
444   Возвращает Values[InValue]
447 Возвращает UE::DynamicMaterialEditor::Private::EmptyExpressionSet
```

<a id="sym-878451"></a>

## FDMMaterialBuildState::GetLastValueExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 450 · function

```
UMaterialExpression * FDMMaterialBuildState::GetLastValueExpression(const UDMMaterialValue * InValue) const
```

AST · строки 450–460

```
452 Объявляет — const TArray<UMaterialExpression*>* ValueExpressions = Values.Find(InValue);
454 Если (ensure(ValueExpressions))
456   Возвращает ValueExpressions->Last()
459 Возвращает nullptr
```

<a id="sym-878452"></a>

## FDMMaterialBuildState::AddValueExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 462 · function

```
void FDMMaterialBuildState::AddValueExpressions(const UDMMaterialValue * InValue,const TArray<UMaterialExpression * > & InValueExpressions)
```

AST · строки 462–475

```
464 Если (ensure(!HasValue(InValue)))
466   Если (ensure(!InValueExpressions.IsEmpty()))
468     Вызывает Values.Emplace(InValue, InValueExpressions)
470   Иначе
472     Вызывает Values.Emplace(InValue, {Utils->CreateDefaultExpression()})
```

<a id="sym-878453"></a>

## FDMMaterialBuildState::GetValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 477 · function

```
TArray<const UDMMaterialValue * > FDMMaterialBuildState::GetValues() const
```

AST · строки 477–482

```
479 Объявляет — TArray<const UDMMaterialValue*> Keys;
480 Вызывает Values.GetKeys(Keys)
481 Возвращает Keys
```

<a id="sym-878454"></a>

## FDMMaterialBuildState::GetValueMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 484 · function

```
const TMap<const UDMMaterialValue *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetValueMap() const
```

Границы Ctags · строки 484–487

```
486 Возвращает Values
```

<a id="sym-878455"></a>

## FDMMaterialBuildState::AddOtherExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 492 · function

```
void FDMMaterialBuildState::AddOtherExpressions(const TArray<UMaterialExpression * > & InOtherExpressions)
```

Передаёт управление OtherExpressions.Append с аргументами InOtherExpressions. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает OtherExpressions.Append(InOtherExpressions)
```

<a id="sym-878456"></a>

## FDMMaterialBuildState::GetOtherExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 497 · function

```
const TSet<UMaterialExpression * > & FDMMaterialBuildState::GetOtherExpressions()
```

Границы Ctags · строки 497–500

```
499 Возвращает OtherExpressions
```

<a id="sym-878457"></a>

## FDMMaterialBuildState::GetGlobalExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 505 · function

```
UMaterialExpression * FDMMaterialBuildState::GetGlobalExpression(FName InName) const
```

AST · строки 505–513

```
507 Если (UMaterialExpression* const* GlobalExpressionPtr = GlobalExpressions.Find(InName))
509   Возвращает *GlobalExpressionPtr
512 Возвращает nullptr
```

<a id="sym-878458"></a>

## FDMMaterialBuildState::SetGlobalExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 515 · function

```
void FDMMaterialBuildState::SetGlobalExpression(FName InName,UMaterialExpression * InExpression)
```

AST · строки 515–518

```
517 Записывает в GlobalExpressions.FindOrAdd(InName) значение InExpression
```

<a id="sym-878459"></a>

## FDMMaterialBuildState::BuildMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildState.cpp, строка 520 · function

```
void FDMMaterialBuildState::BuildMaterial()
```

AST · строки 520–524

```
522 Вызывает DynamicMaterial->UpdateCachedExpressionData()
523 Вызывает DynamicMaterial->CacheShaders(EMaterialShaderPrecompileMode::Background)
```

<a id="sym-878460"></a>

## FDMMaterialBuildUtils::FDMMaterialBuildUtils

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 22 · function

```
FDMMaterialBuildUtils::FDMMaterialBuildUtils(FDMMaterialBuildState & InBuildState)
```

AST · строки 22–25

```
23 Инициализирует — : BuildState(InBuildState)
24 Пустое тело функции.
```

<a id="sym-878461"></a>

## FDMMaterialBuildUtils::CreateDefaultExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 27 · function

```
UMaterialExpression * FDMMaterialBuildUtils::CreateDefaultExpression() const
```

AST · строки 27–33

```
29 Объявляет — UMaterialExpressionConstant* Constant = CreateExpression<UMaterialExpressionConstant>(UE_DM_NodeComment_Default, BuildState.GetDynamicMaterial());
30 Записывает в Constant->R значение 0.f
32 Возвращает Constant
```

<a id="sym-878462"></a>

## FDMMaterialBuildUtils::CreateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 35 · function

```
UMaterialExpression * FDMMaterialBuildUtils::CreateExpression(TSubclassOf<UMaterialExpression> InExpressionClass,const FString & InComment,UObject * InAsset) const
```

AST · строки 35–57

```
38 Вызывает check(BuildState.GetDynamicMaterial())
39 Вызывает check(InExpressionClass.Get())
40 Вызывает check(InExpressionClass.Get() != UMaterialExpression::StaticClass())
42 Объявляет — UMaterialExpression* NewExpression = UMaterialEditingLibrary::CreateMaterialExpressionEx( BuildState.GetDynamicMaterial(), /* In Material Function */ nullptr, InExpressionClass.Get(), InAsset, /* PosX */ 0, /* PosY */ 0, /* Mark Dirty */ BuildState.ShouldDirtyAssets() );
52 Записывает в NewExpression->Desc значение InComment
54 Вызывает BuildState.GetDynamicMaterial()->GetEditorOnlyData()->ExpressionCollection.AddExpression(NewExpression)
56 Возвращает NewExpression
```

<a id="sym-878463"></a>

## FDMMaterialBuildUtils::CreateExpressionParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 59 · function

```
UMaterialExpression * FDMMaterialBuildUtils::CreateExpressionParameter(TSubclassOf<UMaterialExpression> InExpressionClass,FName InParameterName,EDMMaterialParameterGroup InParameterGroup,const FString & InComment,UObject * InAsset) const
```

AST · строки 59–131

```
62 Вызывает check(BuildState.GetDynamicMaterial())
63 Вызывает check(InExpressionClass.Get())
64 Вызывает check(InExpressionClass.Get() != UMaterialExpression::StaticClass())
66 Объявляет — UMaterialExpression* NewExpression = UMaterialEditingLibrary::CreateMaterialExpressionEx( BuildState.GetDynamicMaterial(), /* In Material Function */ nullptr, InExpressionClass.Get(), InAsset, /* PosX */ 0, /* PosY */ 0, /* Mark Dirty */ true );
76 Записывает в NewExpression->Desc значение InComment
77 Вызывает NewExpression->SetParameterName(InParameterName)
79 Если (FNameProperty* GroupProperty = CastField<FNameProperty>(NewExpression->GetClass()->FindPropertyByName("Group")))
81   Объявляет — int32 PropertyIndex;
82   Объявляет — FString PropertyName;
84   Выбор ветви — switch (InParameterGroup)
86     Ветка EDMMaterialParameterGroup::Property
87       Если (const UDMMaterialProperty* Property = BuildState.GetCurrentMaterialProperty())
89         Объявляет — const EDMMaterialPropertyType PropertyType = Property->GetMaterialProperty();
90         Записывает в PropertyIndex значение static_cast<int32>(PropertyType)
91         Записывает в PropertyName значение UE::DynamicMaterialEditor::Private::GetMaterialPropertyShortDisplayName(PropertyType).ToString()
92         Выходит из ближайшего цикла или switch — break;
96       Если (!BuildState.GetPreviewObject())
98         Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Missing property for group type.")
103     Ветка EDMMaterialParameterGroup::NotExposed
104     Ветка default
105       Записывает в PropertyIndex значение 99
106       Записывает в PropertyName значение TEXT("Uncategorized")
107       Выходит из ближайшего цикла или switch — break;
109     Ветка EDMMaterialParameterGroup::Global
110       Записывает в PropertyIndex значение 0
111       Записывает в PropertyName значение TEXT("Global")
112       Выходит из ближайшего цикла или switch — break;
115   Вызывает GroupProperty->SetValue_InContainer( NewExpression, *FString::Printf( TEXT("%02d - %s"), PropertyIndex, *PropertyName ) )
125 Вызывает BuildState.GetDynamicMaterial()->GetEditorOnlyData()->ExpressionCollection.AddExpression(NewExpression)
127 Объявляет — TArray<UMaterialExpression*>& ExpressionList = BuildState.GetDynamicMaterial()->EditorParameters.FindOrAdd(InParameterName);
128 Вызывает ExpressionList.Add(NewExpression)
130 Возвращает NewExpression
```

<a id="sym-878464"></a>

## FDMMaterialBuildUtils::CreateExpressionInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 133 · function

```
TArray<UMaterialExpression * > FDMMaterialBuildUtils::CreateExpressionInputs(const TArray<FDMMaterialStageConnection> & InInputConnectionMap,int32 InStageSourceInputIdx,const TArray<UDMMaterialStageInput * > & InStageInputs,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

AST · строки 133–280

```
136 Если (InStageInputs.IsEmpty())
138   Возвращает CreateExpressionInput(nullptr)
142 Если (InStageInputs.Num() == 1)
144   Объявляет — TArray<UMaterialExpression*> InputExpressions = CreateExpressionInput(InStageInputs[0]);
145   Вызывает check(InputExpressions.IsEmpty() == false)
147   Объявляет — static constexpr int32 InputIdx = FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
148   Объявляет — const FDMMaterialStageConnectorChannel* InputChannel = nullptr;
150   Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InInputConnectionMap[InStageSourceInputIdx].Channels)
152     Если (Channel.SourceIndex == InputIdx)
154       Записывает в InputChannel значение &Channel
155       Выходит из ближайшего цикла или switch — break;
159   Если (!InputChannel)
161     Записывает в OutOutputIndex значение 0
162     Записывает в OutOutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
164   Иначе
166     Объявляет — const TArray<FDMMaterialStageConnector>& OutputConnectors = InStageInputs[0]->GetOutputConnectors();
167     Вызывает check(OutputConnectors.IsValidIndex(InputChannel->OutputIndex))
169     Записывает в OutOutputIndex значение OutputConnectors[InputChannel->OutputIndex].Index
170     Записывает в OutOutputChannel значение InputChannel->OutputChannel
173   Возвращает InputExpressions
176 Объявляет — TArray<UMaterialExpression*> Expressions;
177 Объявляет — TArray<TArray<UMaterialExpression*>> PerInputExpressions;
180 Перебор — for (UDMMaterialStageInput* StageInput : InStageInputs)
182   Объявляет — TArray<UMaterialExpression*> InputExpressions = CreateExpressionInput(StageInput);
183   Вызывает PerInputExpressions.Add(InputExpressions)
184   Вызывает Expressions.Append(InputExpressions)
187 Операция — struct FDMMaskOutput { UMaterialExpression* Mask; int32 OutputIndex; }
193 Объявляет — TArray<FDMMaskOutput> Masks;
195 Цикл — for (int32 StageInputIdx = 0; StageInputIdx < PerInputExpressions.Num(); ++StageInputIdx)
197   Объявляет — const int32 InputIdx = FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT + StageInputIdx;
198   Объявляет — const FDMMaterialStageConnectorChannel* InputChannel = nullptr;
200   Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InInputConnectionMap[InStageSourceInputIdx].Channels)
202     Если (Channel.SourceIndex == InputIdx)
204       Записывает в InputChannel значение &Channel
205       Выходит из ближайшего цикла или switch — break;
209   Объявляет — UMaterialExpression* LastExpression = PerInputExpressions[StageInputIdx].Last();
211   Если (!InputChannel || (InputChannel->OutputIndex == 0 && InputChannel->OutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL))
215     Вызывает Masks.Add({LastExpression, 0})
216     Переходит к следующей итерации — continue;
219   Объявляет — const int32 InnateOutputIndex = InStageInputs[InStageSourceInputIdx]->GetInnateMaskOutput( InInputConnectionMap[InStageSourceInputIdx].Channels[StageInputIdx].OutputIndex, InInputConnectionMap[InStageSourceInputIdx].Channels[StageInputIdx].OutputChannel );
224   Если (InnateOutputIndex != INDEX_NONE)
226     Вызывает Masks.Add({LastExpression, InnateOutputIndex})
228   Иначе
230     Объявляет — const TArray<FDMMaterialStageConnector>& OutputConnectors = InStageInputs[InStageSourceInputIdx]->GetOutputConnectors();
231     Вызывает check(OutputConnectors.IsValidIndex(InputChannel->OutputIndex))
233     Объявляет — const int32 NodeOutputIndex = OutputConnectors[InputChannel->OutputIndex].Index;
235     Объявляет — UMaterialExpressionComponentMask* Mask = CreateExpressionBitMask( LastExpression, NodeOutputIndex, InInputConnectionMap[InStageSourceInputIdx].Channels[StageInputIdx].OutputChannel );
241     Вызывает Masks.Add({Mask, 0})
242     Вызывает Expressions.Add(Mask)
246 Объявляет — TArray<UMaterialExpressionAppendVector*> Appends;
248 Цикл — for (int32 StageInputIdx = 1; StageInputIdx < InStageInputs.Num(); ++StageInputIdx)
250   Объявляет — UMaterialExpression* PreviousExpression = nullptr;
251   Объявляет — int32 PreviousOutputIndex = INDEX_NONE;
253   Если (StageInputIdx == 1)
255     Записывает в PreviousExpression значение Masks[0].Mask
256     Записывает в PreviousOutputIndex значение Masks[0].OutputIndex
258   Иначе
260     Записывает в PreviousExpression значение Appends[StageInputIdx - 1]
261     Записывает в PreviousOutputIndex значение 0
264   Объявляет — UMaterialExpressionAppendVector* Append = CreateExpressionAppend( PreviousExpression, PreviousOutputIndex, Masks[StageInputIdx].Mask, Masks[StageInputIdx].OutputIndex );
271   Вызывает Appends.Add(Append)
274 Вызывает Expressions.Append(Appends)
276 Записывает в OutOutputIndex значение 0
277 Записывает в OutOutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
279 Возвращает Expressions
```

<a id="sym-878465"></a>

## FDMMaterialBuildUtils::CreateExpressionInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 282 · function

```
TArray<UMaterialExpression * > FDMMaterialBuildUtils::CreateExpressionInput(UDMMaterialStageInput * InInput) const
```

AST · строки 282–298

```
284 Если (!InInput)
286   Объявляет — UMaterialExpressionConstant4Vector* Constant = Cast<UMaterialExpressionConstant4Vector>( CreateExpression<UMaterialExpressionConstant4Vector>(UE_DM_NodeComment_Default) );
290   Записывает в Constant->Constant значение FLinearColor::Black
291   Записывает в Constant->Constant.A значение 0.f
292   Вызывает BuildState.AddOtherExpressions({Constant})
293   Возвращает {Constant}
296 Вызывает InInput->GenerateExpressions(BuildState.AsShared())
297 Возвращает BuildState.GetStageSourceExpressions(InInput)
```

<a id="sym-878466"></a>

## FDMMaterialBuildUtils::FindOutputForBitmask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 300 · function

```
int32 FDMMaterialBuildUtils::FindOutputForBitmask(UMaterialExpression * InExpression,int32 InOutputChannels) const
```

AST · строки 300–325

```
302 Объявляет — const bool bNeedsR = !!(InOutputChannels & FDMMaterialStageConnectorChannel::FIRST_CHANNEL);
303 Объявляет — const bool bNeedsG = !!(InOutputChannels & FDMMaterialStageConnectorChannel::SECOND_CHANNEL);
304 Объявляет — const bool bNeedsB = !!(InOutputChannels & FDMMaterialStageConnectorChannel::THIRD_CHANNEL);
305 Объявляет — const bool bNeedsA = !!(InOutputChannels & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL);
307 Объявляет — const TArray<FExpressionOutput>& Outputs = InExpression->GetOutputs();
309 Цикл — for (int32 OutputIndex = 0; OutputIndex < Outputs.Num(); ++OutputIndex)
311   Объявляет — const FExpressionOutput& Output = Outputs[OutputIndex];
313   Объявляет — const bool bMaskMatchExactR = bNeedsR == (Output.MaskR == 1);
314   Объявляет — const bool bMaskMatchExactG = bNeedsG == (Output.MaskG == 1);
315   Объявляет — const bool bMaskMatchExactB = bNeedsB == (Output.MaskB == 1);
316   Объявляет — const bool bMaskMatchExactA = bNeedsA == (Output.MaskA == 1);
318   Если (bMaskMatchExactR && bMaskMatchExactG && bMaskMatchExactB && bMaskMatchExactA)
320     Возвращает OutputIndex
324 Возвращает INDEX_NONE
```

<a id="sym-878467"></a>

## FDMMaterialBuildUtils::CreateExpressionBitMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 327 · function

```
UMaterialExpressionComponentMask * FDMMaterialBuildUtils::CreateExpressionBitMask(UMaterialExpression * InExpression,int32 InOutputIndex,int32 InOutputChannels) const
```

AST · строки 327–544

```
330 Объявляет — UMaterialExpressionComponentMask* Mask = Cast<UMaterialExpressionComponentMask>( CreateExpression<UMaterialExpressionComponentMask>(UE_DM_NodeComment_Default) );
334 Вызывает BuildState.AddOtherExpressions({Mask})
336 Записывает в Mask->Input.Expression значение InExpression
338 Объявляет — const bool bNeeds[4] = { !!(InOutputChannels & FDMMaterialStageConnectorChannel::FIRST_CHANNEL), !!(InOutputChannels & FDMMaterialStageConnectorChannel::SECOND_CHANNEL), !!(InOutputChannels & FDMMaterialStageConnectorChannel::THIRD_CHANNEL), !!(InOutputChannels & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL) };
349 Объявляет — const TArray<FExpressionOutput>& Outputs = InExpression->GetOutputs();
350 Объявляет — int32 OutputCountIndices[4] = {INDEX_NONE, INDEX_NONE, INDEX_NONE, INDEX_NONE};
351 Объявляет — int32 RequiredExactOutputIndex = INDEX_NONE;
352 Объявляет — int32 RequiredOutputIndex = INDEX_NONE;
353 Объявляет — int32 UnmaskedOutputIndex = INDEX_NONE;
355 Цикл — for (int32 OutputIndex = 0; OutputIndex < Outputs.Num(); ++OutputIndex)
357   Объявляет — const FExpressionOutput& Output = Outputs[OutputIndex];
359   Если (!Output.Mask)
361     Если (UnmaskedOutputIndex == INDEX_NONE)
363       Записывает в UnmaskedOutputIndex значение OutputIndex
366     Переходит к следующей итерации — continue;
369   Если (Output.MaskR)
371     Если (OutputCountIndices[0] == INDEX_NONE)
373       Записывает в OutputCountIndices[0] значение OutputIndex
376     Если (Output.MaskG)
378       Если (OutputCountIndices[1] == INDEX_NONE)
380         Записывает в OutputCountIndices[1] значение OutputIndex
383       Если (Output.MaskB)
385         Если (OutputCountIndices[2] == INDEX_NONE)
387           Записывает в OutputCountIndices[2] значение OutputIndex
390         Если (Output.MaskA)
392           Если (OutputCountIndices[3] == INDEX_NONE)
394             Записывает в OutputCountIndices[3] значение OutputIndex
401   Если (RequiredExactOutputIndex == INDEX_NONE)
403     Объявляет — const bool bMaskMatchExactR = bNeeds[0] == (Output.MaskR == 1);
404     Объявляет — const bool bMaskMatchExactG = bNeeds[1] == (Output.MaskG == 1);
405     Объявляет — const bool bMaskMatchExactB = bNeeds[2] == (Output.MaskB == 1);
406     Объявляет — const bool bMaskMatchExactA = bNeeds[3] == (Output.MaskA == 1);
408     Если (bMaskMatchExactR && bMaskMatchExactG && bMaskMatchExactB && bMaskMatchExactA)
410       Записывает в RequiredExactOutputIndex значение OutputIndex
414   Если (RequiredOutputIndex == INDEX_NONE)
416     Объявляет — const bool bMaskMatchR = !bNeeds[0] || Output.MaskR;
417     Объявляет — const bool bMaskMatchG = !bNeeds[1] || Output.MaskG;
418     Объявляет — const bool bMaskMatchB = !bNeeds[2] || Output.MaskB;
419     Объявляет — const bool bMaskMatchA = !bNeeds[3] || Output.MaskA;
421     Если (bMaskMatchR && bMaskMatchG && bMaskMatchB && bMaskMatchA)
423       Записывает в RequiredOutputIndex значение OutputIndex
432 Если (RequiredExactOutputIndex != INDEX_NONE)
434   Записывает в Mask->Input.OutputIndex значение RequiredExactOutputIndex
436 Иначе
436   Если (RequiredOutputIndex != INDEX_NONE)
438     Записывает в Mask->Input.OutputIndex значение RequiredOutputIndex
440   Иначе
440     Если (bNeeds[3] && OutputCountIndices[3] != INDEX_NONE)
442       Записывает в Mask->Input.OutputIndex значение OutputCountIndices[3]
444     Иначе
444       Если (bNeeds[2] && OutputCountIndices[2] != INDEX_NONE)
446         Записывает в Mask->Input.OutputIndex значение OutputCountIndices[2]
448       Иначе
448         Если (bNeeds[1] && OutputCountIndices[1] != INDEX_NONE)
450           Записывает в Mask->Input.OutputIndex значение OutputCountIndices[1]
452         Иначе
452           Если (bNeeds[0] && OutputCountIndices[0] != INDEX_NONE)
454             Записывает в Mask->Input.OutputIndex значение OutputCountIndices[0]
456           Иначе
456             Если (UnmaskedOutputIndex != INDEX_NONE)
458               Записывает в Mask->Input.OutputIndex значение UnmaskedOutputIndex
460             Иначе
462               Записывает в Mask->Input.OutputIndex значение InOutputIndex
465 Записывает в Mask->R значение 0
466 Записывает в Mask->G значение 0
467 Записывает в Mask->B значение 0
468 Записывает в Mask->A значение 0
478 Объявляет — int32 StartChannel = INDEX_NONE;
480 Цикл — for (int32 MaskChannel = 0; MaskChannel < 4; ++MaskChannel)
482   Объявляет — bool bHasMaskChannel = false;
484   Если (bNeeds[MaskChannel])
486     Если (!Outputs[Mask->Input.OutputIndex].Mask)
488       Записывает в bHasMaskChannel значение true
490     Иначе
492       Выбор ветви — switch (MaskChannel)
494         Ветка 0
495           Записывает в bHasMaskChannel значение !!Outputs[Mask->Input.OutputIndex].MaskR
496           Выходит из ближайшего цикла или switch — break;
498         Ветка 1
499           Записывает в bHasMaskChannel значение !!Outputs[Mask->Input.OutputIndex].MaskG
500           Выходит из ближайшего цикла или switch — break;
502         Ветка 2
503           Записывает в bHasMaskChannel значение !!Outputs[Mask->Input.OutputIndex].MaskB
504           Выходит из ближайшего цикла или switch — break;
506         Ветка 3
507           Записывает в bHasMaskChannel значение !!Outputs[Mask->Input.OutputIndex].MaskA
508           Выходит из ближайшего цикла или switch — break;
513   Если (!bHasMaskChannel)
515     Переходит к следующей итерации — continue;
518   Если (StartChannel == INDEX_NONE)
520     Записывает в StartChannel значение MaskChannel
523   Выбор ветви — switch (MaskChannel - StartChannel)
525     Ветка 0
526       Записывает в Mask->R значение 1
527       Выходит из ближайшего цикла или switch — break;
529     Ветка 1
530       Записывает в Mask->G значение 1
531       Выходит из ближайшего цикла или switch — break;
533     Ветка 2
534       Записывает в Mask->B значение 1
535       Выходит из ближайшего цикла или switch — break;
537     Ветка 3
538       Записывает в Mask->A значение 1
539       Выходит из ближайшего цикла или switch — break;
543 Возвращает Mask
```

<a id="sym-878468"></a>

## FDMMaterialBuildUtils::CreateExpressionAppend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 546 · function

```
UMaterialExpressionAppendVector * FDMMaterialBuildUtils::CreateExpressionAppend(UMaterialExpression * InExpressionA,int32 InOutputIndexA,UMaterialExpression * InExpressionB,int32 InOutputIndexB) const
```

AST · строки 546–560

```
549 Объявляет — UMaterialExpressionAppendVector* Append = Cast<UMaterialExpressionAppendVector>( CreateExpression<UMaterialExpressionAppendVector>(UE_DM_NodeComment_Default) );
553 Записывает в Append->A.Expression значение InExpressionA
554 Записывает в Append->A.OutputIndex значение InOutputIndexA
556 Записывает в Append->B.Expression значение InExpressionB
557 Записывает в Append->B.OutputIndex значение InOutputIndexB
559 Возвращает Append
```

<a id="sym-878469"></a>

## FDMMaterialBuildUtils::UpdatePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialBuildUtils.cpp, строка 562 · function

```
void FDMMaterialBuildUtils::UpdatePreviewMaterial(UMaterialExpression * InLastExpression,int32 OutputIdx,int32 InOutputChannel,int32 InSize) const
```

AST · строки 562–611

```
565 Объявляет — FColorMaterialInput& EmissiveColor = BuildState.GetDynamicMaterial()->GetEditorOnlyData()->EmissiveColor;
567 Записывает в EmissiveColor.Expression значение nullptr
568 Записывает в EmissiveColor.OutputIndex значение 0
569 Вызывает EmissiveColor.SetMask(0, 0, 0, 0, 0)
571 Если (!InLastExpression)
573   Завершает вызов без значения
576 Если (UMaterialExpressionTextureObject* TextureObject = Cast<UMaterialExpressionTextureObject>(InLastExpression))
578   Объявляет — UMaterialExpressionTextureSample* NewSampler = CreateExpression<UMaterialExpressionTextureSample>(UE_DM_NodeComment_Default);
579   Записывает в NewSampler->Desc значение "Auto sampler"
580   Вызывает BuildState.AddOtherExpressions({NewSampler})
582   Вызывает TextureObject->ConnectExpression(NewSampler->GetInput(1), 0)
584   Записывает в EmissiveColor.Expression значение NewSampler
585   Записывает в EmissiveColor.OutputIndex значение 0
587 Иначе
587   Если (UMaterialExpressionTextureObjectParameter* TextureObjectParam = Cast<UMaterialExpressionTextureObjectParameter>(InLastExpression))
589     Объявляет — UMaterialExpressionTextureSample* NewSampler = CreateExpression<UMaterialExpressionTextureSample>(UE_DM_NodeComment_Default);
590     Записывает в NewSampler->Desc значение "Auto sampler"
591     Вызывает BuildState.AddOtherExpressions({NewSampler})
593     Вызывает TextureObjectParam->ConnectExpression(NewSampler->GetInput(1), 0)
595     Записывает в EmissiveColor.Expression значение NewSampler
596     Записывает в EmissiveColor.OutputIndex значение 0
599   Иначе
601     Записывает в EmissiveColor.Expression значение InLastExpression
603     Объявляет — const TArray<FExpressionOutput>& Outputs = InLastExpression->GetOutputs();
605     Если (Outputs.IsValidIndex(OutputIdx))
607       Записывает в EmissiveColor.OutputIndex значение OutputIdx
608       Вызывает UE::DynamicMaterialEditor::Private::SetMask(EmissiveColor, Outputs[OutputIdx], InOutputChannel)
```

<a id="sym-878470"></a>

## FDMMaterialModelCreatedCallback_StaticMeshComponent::FDMMaterialModelCreatedCallback_StaticMeshComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.cpp, строка 21 · function

```
FDMMaterialModelCreatedCallback_StaticMeshComponent::FDMMaterialModelCreatedCallback_StaticMeshComponent(uint32 InPriority)
```

AST · строки 21–24

```
22 Инициализирует — : FDMMaterialModelCreatedCallbackBase(InPriority)
23 Пустое тело функции.
```

<a id="sym-878471"></a>

## FDMMaterialModelCreatedCallback_StaticMeshComponent::~FDMMaterialModelCreatedCallback_StaticMeshComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.cpp, строка 26 · prototype

```
FDMMaterialModelCreatedCallback_StaticMeshComponent::~FDMMaterialModelCreatedCallback_StaticMeshComponent()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878472"></a>

## FDMMaterialModelCreatedCallback_StaticMeshComponent::OnModelCreated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.cpp, строка 29 · function

```
void FDMMaterialModelCreatedCallback_StaticMeshComponent::OnModelCreated(const FDMOnWizardCompleteCallbackParams & InParams)
```

AST · строки 29–56

```
31 Если (!::IsValid(InParams.EditorOnlyData))
33   Завершает вызов без значения
36 Объявляет — UStaticMeshComponent* Component = InParams.MaterialModel->GetTypedOuter<UStaticMeshComponent>();
38 Если (!::IsValid(Component))
40   Завершает вызов без значения
43 Объявляет — FVector Min, Max;
44 Вызывает Component->GetLocalBounds(Min, Max)
46 Если (FMath::IsNearlyEqual(Min.X, Max.X) || FMath::IsNearlyEqual(Min.Y, Max.Y) || FMath::IsNearlyEqual(Min.Z, Max.Z))
50   Вызывает InParams.EditorOnlyData->SetBlendMode(EBlendMode::BLEND_Translucent)
52 Иначе
54   Вызывает InParams.EditorOnlyData->SetBlendMode(EBlendMode::BLEND_Opaque)
```

<a id="sym-878473"></a>

## FDMMaterialModelCreatedCallback_DecalComponent::FDMMaterialModelCreatedCallback_DecalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.cpp, строка 62 · function

```
FDMMaterialModelCreatedCallback_DecalComponent::FDMMaterialModelCreatedCallback_DecalComponent(uint32 InPriority)
```

AST · строки 62–65

```
63 Инициализирует — : FDMMaterialModelCreatedCallbackBase(InPriority)
64 Пустое тело функции.
```

<a id="sym-878474"></a>

## FDMMaterialModelCreatedCallback_DecalComponent::~FDMMaterialModelCreatedCallback_DecalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.cpp, строка 67 · prototype

```
FDMMaterialModelCreatedCallback_DecalComponent::~FDMMaterialModelCreatedCallback_DecalComponent()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878475"></a>

## FDMMaterialModelCreatedCallback_DecalComponent::OnModelCreated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.cpp, строка 70 · function

```
void FDMMaterialModelCreatedCallback_DecalComponent::OnModelCreated(const FDMOnWizardCompleteCallbackParams & InParams)
```

AST · строки 70–85

```
72 Если (!::IsValid(InParams.EditorOnlyData))
74   Завершает вызов без значения
77 Объявляет — UDecalComponent* Component = InParams.MaterialModel->GetTypedOuter<UDecalComponent>();
79 Если (!::IsValid(Component))
81   Завершает вызов без значения
84 Вызывает InParams.EditorOnlyData->SetDomain(EMaterialDomain::MD_DeferredDecal)
```

<a id="sym-878476"></a>

## FDMMaterialModelDefaults::RegisterDefaultsDelegates

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.cpp, строка 89 · function

```
void FDMMaterialModelDefaults::RegisterDefaultsDelegates()
```

AST · строки 89–102

```
91 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
93 Вызывает UnregsiterDefaultsDelegates()
95 Записывает в DefaultsCallback_StaticMeshComponent значение IDynamicMaterialEditorModule::Get().RegisterMaterialModelCreatedCallback<FDMMaterialModelCreatedCallback_StaticMeshComponent>( 1000 )
99 Записывает в DefaultsCallback_DecalComponent значение IDynamicMaterialEditorModule::Get().RegisterMaterialModelCreatedCallback<FDMMaterialModelCreatedCallback_DecalComponent>( 2000 )
```

<a id="sym-878477"></a>

## FDMMaterialModelDefaults::UnregsiterDefaultsDelegates

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.cpp, строка 104 · function

```
void FDMMaterialModelDefaults::UnregsiterDefaultsDelegates()
```

AST · строки 104–119

```
106 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
108 Если (DefaultsCallback_StaticMeshComponent.IsValid())
110   Вызывает FDynamicMaterialEditorModule::Get().UnregisterMaterialModelCreatedCallback(DefaultsCallback_StaticMeshComponent.ToSharedRef())
111   Вызывает DefaultsCallback_StaticMeshComponent.Reset()
114 Если (DefaultsCallback_DecalComponent.IsValid())
116   Вызывает FDynamicMaterialEditorModule::Get().UnregisterMaterialModelCreatedCallback(DefaultsCallback_DecalComponent.ToSharedRef())
117   Вызывает DefaultsCallback_DecalComponent.Reset()
```

<a id="sym-878478"></a>

## FDMMaterialModelDefaults::RegisterDefaultsDelegates

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.h, строка 10 · prototype

```
void FDMMaterialModelDefaults::RegisterDefaultsDelegates()
```

[Разбор связанной реализации](symbols-0879.md#sym-878476)

<a id="sym-878479"></a>

## FDMMaterialModelDefaults::UnregsiterDefaultsDelegates

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialModelDefaults.h, строка 12 · prototype

```
void FDMMaterialModelDefaults::UnregsiterDefaultsDelegates()
```

[Разбор связанной реализации](symbols-0879.md#sym-878477)

<a id="sym-878480"></a>

## FDMMaterialNodeArranger::FDMMaterialNodeArranger

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.cpp, строка 13 · function

```
FDMMaterialNodeArranger::FDMMaterialNodeArranger(UMaterial * InDynamicMaterial)
```

AST · строки 13–17

```
14 Инициализирует — : DynamicMaterial(InDynamicMaterial) , OffsetStart({0, 0})
16 Пустое тело функции.
```

<a id="sym-878481"></a>

## FDMMaterialNodeArranger::ArrangeNodes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.cpp, строка 19 · function

```
void FDMMaterialNodeArranger::ArrangeNodes()
```

AST · строки 19–60

```
21 Объявляет — UMaterialEditorOnlyData* EditorOnlyData = DynamicMaterial->GetEditorOnlyData();
23 Если (!EditorOnlyData)
25   Завершает вызов без значения
28 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->BaseColor.Expression)
29 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->EmissiveColor.Expression)
30 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->Opacity.Expression)
31 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->OpacityMask.Expression)
32 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->Metallic.Expression)
33 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->Specular.Expression)
34 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->Roughness.Expression)
35 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->Anisotropy.Expression)
36 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->Normal.Expression)
37 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->Tangent.Expression)
38 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->WorldPositionOffset.Expression)
39 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->Refraction.Expression)
40 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->AmbientOcclusion.Expression)
41 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->PixelDepthOffset.Expression)
42 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->Displacement.Expression)
43 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->SubsurfaceColor.Expression)
44 Вызывает ArrangeMaterialInputNodes(EditorOnlyData->SurfaceThickness.Expression)
46 Объявляет — FInt32Interval Vertical = {0, 0};
48 Перебор — for (const TPair<UMaterialExpression*, FIntPoint>& Pair : NodePositions)
50   Записывает в Vertical.Min значение FMath::Min(Vertical.Min, Pair.Value.Y)
51   Записывает в Vertical.Max значение FMath::Max(Vertical.Max, Pair.Value.Y)
54 Объявляет — const int32 Offset = (Vertical.Max - Vertical.Min) / -2;
56 Перебор — for (const TPair<UMaterialExpression*, FIntPoint>& Pair : NodePositions)
58   Обновляет Pair.Key->MaterialExpressionEditorY операцией += с Offset
```

<a id="sym-878482"></a>

## FDMMaterialNodeArranger::GetNodeWidth

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.cpp, строка 62 · function

```
int32 FDMMaterialNodeArranger::GetNodeWidth(UMaterialExpression & InNode)
```

AST · строки 62–108

```
64 Объявляет — constexpr int32 LetterWidth = 8;
65 Объявляет — constexpr int32 Padding = 50;
67 Объявляет — auto EstimateNodeWidthBasedOnTitle = [](const FString& InTitle) { if (!InTitle.IsEmpty()) { return (InTitle.Len() * LetterWidth) + Padding; } return -1; };
77 Объявляет — const int32 NodeWidth = InNode.GetWidth() * 2;
80 Если (InNode.HasAParameterName())
82   Объявляет — const FString ParameterName = InNode.GetParameterName().ToString();
83   Объявляет — const int32 Width = EstimateNodeWidthBasedOnTitle(ParameterName);
85   Если (Width > 0)
87     Возвращает FMath::Max(NodeWidth, Width)
91 Объявляет — TArray<FString> Captions;
92 Вызывает InNode.GetCaption(Captions)
93 Объявляет — int32 Width = 0;
95 Перебор — for (const FString& Caption : Captions)
97   Записывает в Width значение FMath::Max(Width, EstimateNodeWidthBasedOnTitle(Caption))
100 Если (Width > 0)
102   Возвращает FMath::Max(NodeWidth, Width)
105 Записывает в Width значение EstimateNodeWidthBasedOnTitle(InNode.GetClass()->GetDescription())
107 Возвращает FMath::Max(NodeWidth, Width)
```

<a id="sym-878483"></a>

## FDMMaterialNodeArranger::GetNodeWidth::__anonfb8f8c730102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.cpp, строка 68 · function

```
FDMMaterialNodeArranger::GetNodeWidth::__anonfb8f8c730102(const FString& InTitle)
```

Лямбда AST · строки 68–75

```
67 Захват лямбды — []
69 Если (!InTitle.IsEmpty())
71   Возвращает (InTitle.Len() * LetterWidth) + Padding
74 Возвращает -1
```

<a id="sym-878484"></a>

## FDMMaterialNodeArranger::ArrangeMaterialInputNodes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.cpp, строка 110 · function

```
void FDMMaterialNodeArranger::ArrangeMaterialInputNodes(UMaterialExpression * MaterialInputExpression)
```

AST · строки 110–122

```
112 Если (!MaterialInputExpression)
114   Завершает вызов без значения
117 Объявляет — FIntPoint NodeSize = {0, 0};
118 Вызывает ArrangeNode(NodePositions, OffsetStart, MaterialInputExpression, NodeSize)
120 Обновляет OffsetStart.X операцией += с NodeSize.X
121 Обновляет OffsetStart.Y операцией += с NodeSize.Y + UE::DynamicMaterialEditor::BuildState::Private::SpaceBetweenNodes
```

<a id="sym-878485"></a>

## FDMMaterialNodeArranger::ArrangeNode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.cpp, строка 124 · function

```
void FDMMaterialNodeArranger::ArrangeNode(TMap<UMaterialExpression *,FIntPoint> & InOutNodePositions,const FIntPoint & InOffsetStart,UMaterialExpression * InNode,FIntPoint & InOutNodeSize)
```

AST · строки 124–198

```
127 Если (!InNode)
129   Завершает вызов без значения
132 Записывает в InOutNodeSize значение {0, 0}
133 Объявляет — const FIntPoint ThisNodeSize = {GetNodeWidth(*InNode), InNode->GetHeight()};
134 Объявляет — FIntPoint ChildOffsetStart = InOffsetStart;
135 Обновляет ChildOffsetStart.X операцией += с ThisNodeSize.X + UE::DynamicMaterialEditor::BuildState::Private::SpaceBetweenNodes
137 Цикл — for (FExpressionInputIterator It{ InNode }; It; ++It)
139   Если (!It->IsConnected())
141     Переходит к следующей итерации — continue;
144   Объявляет — FIntPoint ChildNodeSize;
145   Объявляет — const FIntPoint* NodePosition = InOutNodePositions.Find(It->Expression);
147   Если (NodePosition && (-NodePosition->X) > InOffsetStart.X)
149     Записывает в ChildNodeSize значение {It->Expression->GetWidth(), It->Expression->GetHeight()}
151   Иначе
153     Вызывает ArrangeNode(InOutNodePositions, ChildOffsetStart, It->Expression, ChildNodeSize)
156   Если (ChildNodeSize.X > 0)
158     Записывает в InOutNodeSize.X значение FMath::Max(InOutNodeSize.X, ChildNodeSize.X)
161   Если (ChildNodeSize.Y > 0)
163     Если (InOutNodeSize.Y > 0)
165       Обновляет InOutNodeSize.Y операцией += с UE::DynamicMaterialEditor::BuildState::Private::SpaceBetweenNodes
168     Обновляет InOutNodeSize.Y операцией += с ChildNodeSize.Y
171   Записывает в ChildOffsetStart.Y значение InOffsetStart.Y + InOutNodeSize.Y + UE::DynamicMaterialEditor::BuildState::Private::SpaceBetweenNodes
174 Если (InOutNodeSize.X > 0)
176   Обновляет InOutNodeSize.X операцией += с UE::DynamicMaterialEditor::BuildState::Private::SpaceBetweenNodes
179 Обновляет InOutNodeSize.X операцией += с ThisNodeSize.X
180 Записывает в InNode->MaterialExpressionEditorX значение -InOffsetStart.X - ThisNodeSize.X
182 Если (InOutNodeSize.Y == 0)
184   Записывает в InOutNodeSize.Y значение ThisNodeSize.Y
185   Записывает в InNode->MaterialExpressionEditorY значение InOffsetStart.Y
187 Иначе
187   Если (InOutNodeSize.Y <= ThisNodeSize.Y)
189     Записывает в InOutNodeSize значение ThisNodeSize.Y
190     Записывает в InNode->MaterialExpressionEditorY значение InOffsetStart.Y
192   Иначе
194     Записывает в InNode->MaterialExpressionEditorY значение InOffsetStart.Y + (InOutNodeSize.Y - ThisNodeSize.Y) / 2
197 Вызывает InOutNodePositions.Emplace(InNode, FIntPoint(InNode->MaterialExpressionEditorX, InNode->MaterialExpressionEditorY))
```

<a id="sym-878486"></a>

## FDMMaterialNodeArranger::FDMMaterialNodeArranger

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.h, строка 17 · prototype

```
FDMMaterialNodeArranger::FDMMaterialNodeArranger(UMaterial * InDynamicMaterial)
```

[Разбор связанной реализации](symbols-0879.md#sym-878480)

<a id="sym-878487"></a>

## FDMMaterialNodeArranger::ArrangeNodes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.h, строка 19 · prototype

```
void FDMMaterialNodeArranger::ArrangeNodes()
```

[Разбор связанной реализации](symbols-0879.md#sym-878481)

<a id="sym-878488"></a>

## FDMMaterialNodeArranger::GetNodeWidth

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.h, строка 22 · prototype

```
int32 FDMMaterialNodeArranger::GetNodeWidth(UMaterialExpression & InNode)
```

[Разбор связанной реализации](symbols-0879.md#sym-878482)

<a id="sym-878489"></a>

## FDMMaterialNodeArranger::ArrangeMaterialInputNodes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.h, строка 28 · prototype

```
void FDMMaterialNodeArranger::ArrangeMaterialInputNodes(UMaterialExpression * MaterialInputExpression)
```

[Разбор связанной реализации](symbols-0879.md#sym-878484)

<a id="sym-878490"></a>

## FDMMaterialNodeArranger::ArrangeNode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMMaterialNodeArranger.h, строка 30 · prototype

```
void FDMMaterialNodeArranger::ArrangeNode(TMap<UMaterialExpression *,FIntPoint> & InOutNodePositions,const FIntPoint & InOffsetStart,UMaterialExpression * InNode,FIntPoint & InOutNodeSize)
```

[Разбор связанной реализации](symbols-0879.md#sym-878485)

<a id="sym-878491"></a>

## FDMMaterialModelCreatedCallbackBase::FDMMaterialModelCreatedCallbackBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMOnWizardCompleteCallback.cpp, строка 5 · function

```
FDMMaterialModelCreatedCallbackBase::FDMMaterialModelCreatedCallbackBase(uint32 InPriority)
```

AST · строки 5–8

```
6 Инициализирует — : Priority(InPriority)
7 Пустое тело функции.
```

<a id="sym-878492"></a>

## FDMMaterialModelCreatedCallbackBase::GetPriority

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMOnWizardCompleteCallback.cpp, строка 10 · function

```
uint32 FDMMaterialModelCreatedCallbackBase::GetPriority() const
```

AST · строки 10–13

```
12 Возвращает Priority
```

<a id="sym-878493"></a>

## FDMMaterialModelCreatedCallbackDelegate::FDMMaterialModelCreatedCallbackDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMOnWizardCompleteCallback.cpp, строка 15 · function

```
FDMMaterialModelCreatedCallbackDelegate::FDMMaterialModelCreatedCallbackDelegate(uint32 InPriority,const FOnModelCreated & InOnModelCreatedDelegate)
```

AST · строки 15–19

```
16 Инициализирует — : FDMMaterialModelCreatedCallbackBase(InPriority) , OnModelCreatedDelegate(InOnModelCreatedDelegate)
18 Пустое тело функции.
```

<a id="sym-878494"></a>

## FDMMaterialModelCreatedCallbackDelegate::OnModelCreated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DMOnWizardCompleteCallback.cpp, строка 21 · function

```
void FDMMaterialModelCreatedCallbackDelegate::OnModelCreated(const FDMOnWizardCompleteCallbackParams & InParams)
```

Передаёт управление OnModelCreatedDelegate.ExecuteIfBound с аргументами InParams. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает OnModelCreatedDelegate.ExecuteIfBound(InParams)
```

<a id="sym-878495"></a>

## UDynamicMaterialModelFactory::UDynamicMaterialModelFactory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMateriaModelFactory.cpp, строка 14 · function

```
UDynamicMaterialModelFactory::UDynamicMaterialModelFactory()
```

AST · строки 14–22

```
16 Записывает в SupportedClass значение UDynamicMaterialModelEditorOnlyData::StaticClass()
18 Записывает в bCreateNew значение false
19 Записывает в bEditAfterNew значение true
20 Записывает в bEditorImport значение false
21 Записывает в bText значение false
```

<a id="sym-878496"></a>

## UDynamicMaterialModelFactory::FactoryCreateNew

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMateriaModelFactory.cpp, строка 24 · function

```
UObject * UDynamicMaterialModelFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 24–50

```
27 Вызывает check(InClass->IsChildOf(UDynamicMaterialModel::StaticClass()))
29 Если (InName.IsNone())
31   Записывает в InName значение MakeUniqueObjectName(InParent, UDynamicMaterialModel::StaticClass(), TEXT("MaterialDesignerModel"))
34 Объявляет — UDynamicMaterialModel* NewModel = NewObject<UDynamicMaterialModel>(InParent, InClass, InName, InFlags | RF_Transactional);
36 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = NewObject<UDynamicMaterialModelEditorOnlyData>( NewModel, UDynamicMaterialModelEditorOnlyData::StaticClass(), "EditorOnlyDataSI", RF_Transactional );
43 Записывает в NewModel->EditorOnlyDataSI значение ModelEditorOnlyData
44 Записывает в ModelEditorOnlyData->MaterialModel значение NewModel
46 Объявляет — const FDMInitializationGuard InitGuard;
47 Вызывает ModelEditorOnlyData->Initialize()
49 Возвращает NewModel
```

<a id="sym-878497"></a>

## UDynamicMaterialModelFactory::GetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMateriaModelFactory.cpp, строка 52 · function

```
FText UDynamicMaterialModelFactory::GetDisplayName() const
```

AST · строки 52–56

```
54 Объявляет — static const FText DisplayName = LOCTEXT("MaterialDesignerModel", "Material Designer Model");
55 Возвращает DisplayName
```

<a id="sym-878498"></a>

## UDynamicMaterialModelFactory::GetToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMateriaModelFactory.cpp, строка 58 · function

```
FText UDynamicMaterialModelFactory::GetToolTip() const
```

AST · строки 58–62

```
60 Объявляет — static const FText Tooltip = LOCTEXT("MaterialDesignerModelTooltip", "The Material Designer is a more intuitive way to create materials for people coming from other software.");
61 Возвращает Tooltip
```

<a id="sym-878499"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 121 · function

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(UDynamicMaterialModelBase * InModelBase)
```

AST · строки 121–129

```
123 Если (InModelBase)
125   Возвращает Get(InModelBase->ResolveMaterialModel())
128 Возвращает nullptr
```

<a id="sym-878500"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 131 · function

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(const TWeakObjectPtr<UDynamicMaterialModelBase> & InModelBaseWeak)
```

AST · строки 131–134

```
133 Возвращает Get(InModelBaseWeak.Get())
```

<a id="sym-878501"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 136 · function

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(UDynamicMaterialModel * InModel)
```

AST · строки 136–144

```
138 Если (InModel)
140   Возвращает Get(InModel->GetEditorOnlyData())
143 Возвращает nullptr
```

<a id="sym-878502"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 146 · function

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(const TWeakObjectPtr<UDynamicMaterialModel> & InModelWeak)
```

AST · строки 146–149

```
148 Возвращает Get(InModelWeak.Get())
```

<a id="sym-878503"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 151 · function

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(const TScriptInterface<IDynamicMaterialModelEditorOnlyDataInterface> & InInterface)
```

AST · строки 151–154

```
153 Возвращает Cast<UDynamicMaterialModelEditorOnlyData>(InInterface.GetObject())
```

<a id="sym-878504"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 156 · function

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(IDynamicMaterialModelEditorOnlyDataInterface * InInterface)
```

AST · строки 156–159

```
158 Возвращает Cast<UDynamicMaterialModelEditorOnlyData>(InInterface)
```

<a id="sym-878505"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 161 · function

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(UDynamicMaterialInstance * InInstance)
```

AST · строки 161–169

```
163 Если (InInstance)
165   Возвращает Get(InInstance->GetMaterialModel())
168 Возвращает nullptr
```

<a id="sym-878506"></a>

## UDynamicMaterialModelEditorOnlyData::UDynamicMaterialModelEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 171 · function

```
UDynamicMaterialModelEditorOnlyData::UDynamicMaterialModelEditorOnlyData()
```

AST · строки 171–221

```
172 Инициализирует — : State(EDMState::Idle) , Domain(EMaterialDomain::MD_Surface) , BlendMode(EBlendMode::BLEND_Opaque) , ShadingModel(EDMMaterialShadingModel::DefaultLit) , UsageFlags(0) , GeneralFlags(static_cast<uint8>(EDMMaterialFlagsGeneral::TwoSided)) , LightingFlags(0) , TranslucencyFlags(0) , MotionFlags(static_cast<uint8>(EDMMaterialFlagsMotion::OutputTranslucentVelocity | EDMMaterialFlagsMotion::ResponsiveAA)) , ForwardRendererFlags(0) , OpacityMaskClipValue(0.5f) , DisplacementCenter(0.5f) , DisplacementMagnitude(1.f) , bBuildRequested(false)
187 Записывает в BaseColor значение CreateDefaultSubobject<UDMMaterialPropertyBaseColor>( "MaterialProperty_BaseColor")
188 Записывает в EmissiveColor значение CreateDefaultSubobject<UDMMaterialPropertyEmissiveColor>( "MaterialProperty_EmissiveColor")
189 Записывает в Opacity значение CreateDefaultSubobject<UDMMaterialPropertyOpacity>( "MaterialProperty_Opacity")
190 Записывает в OpacityMask значение CreateDefaultSubobject<UDMMaterialPropertyOpacityMask>( "MaterialProperty_OpacityMask")
191 Записывает в Roughness значение CreateDefaultSubobject<UDMMaterialPropertyRoughness>( "MaterialProperty_Roughness")
192 Записывает в Specular значение CreateDefaultSubobject<UDMMaterialPropertySpecular>( "MaterialProperty_Specular")
193 Записывает в Metallic значение CreateDefaultSubobject<UDMMaterialPropertyMetallic>( "MaterialProperty_Metallic")
194 Записывает в Normal значение CreateDefaultSubobject<UDMMaterialPropertyNormal>( "MaterialProperty_Normal")
195 Записывает в PixelDepthOffset значение CreateDefaultSubobject<UDMMaterialPropertyPixelDepthOffset>( "MaterialProperty_PixelDepthOffset")
196 Записывает в WorldPositionOffset значение CreateDefaultSubobject<UDMMaterialPropertyWorldPositionOffset>("MaterialProperty_WorldPositionOffset")
197 Записывает в AmbientOcclusion значение CreateDefaultSubobject<UDMMaterialPropertyAmbientOcclusion>( "MaterialProperty_AmbientOcclusion")
198 Записывает в Anisotropy значение CreateDefaultSubobject<UDMMaterialPropertyAnisotropy>( "MaterialProperty_Anisotropy")
199 Записывает в Refraction значение CreateDefaultSubobject<UDMMaterialPropertyRefraction>( "MaterialProperty_Refraction")
200 Записывает в Tangent значение CreateDefaultSubobject<UDMMaterialPropertyTangent>( "MaterialProperty_Tangent")
201 Записывает в Displacement значение CreateDefaultSubobject<UDMMaterialPropertyDisplacement>( "MaterialProperty_Displacement")
202 Записывает в SubsurfaceColor значение CreateDefaultSubobject<UDMMaterialPropertySubsurfaceColor>( "MaterialProperty_SubsurfaceColor")
203 Записывает в SurfaceThickness значение CreateDefaultSubobject<UDMMaterialPropertySurfaceThickness>( "MaterialProperty_SurfaceThickness")
205 Записывает в Custom1 значение UDMMaterialProperty::CreateCustomMaterialPropertyDefaultSubobject(this, EDMMaterialPropertyType::Custom1, "MaterialProperty_Custom1")
206 Записывает в Custom2 значение UDMMaterialProperty::CreateCustomMaterialPropertyDefaultSubobject(this, EDMMaterialPropertyType::Custom2, "MaterialProperty_Custom2")
207 Записывает в Custom3 значение UDMMaterialProperty::CreateCustomMaterialPropertyDefaultSubobject(this, EDMMaterialPropertyType::Custom3, "MaterialProperty_Custom3")
208 Записывает в Custom4 значение UDMMaterialProperty::CreateCustomMaterialPropertyDefaultSubobject(this, EDMMaterialPropertyType::Custom4, "MaterialProperty_Custom4")
210 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this](EDMMaterialPropertyType InType) { if (UDMMaterialProperty* Property = GetMaterialProperty(InType)) { Property->SetComponentState(EDMComponentLifetimeState::Added); } return EDMIterationResult::Continue; } )
```

<a id="sym-878507"></a>

## UDynamicMaterialModelEditorOnlyData::UDynamicMaterialModelEditorOnlyData::__anonb0f656430102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 212 · function

```
UDynamicMaterialModelEditorOnlyData::UDynamicMaterialModelEditorOnlyData::__anonb0f656430102(EDMMaterialPropertyType InType)
```

Лямбда AST · строки 212–219

```
211 Захват лямбды — [this]
213 Если (UDMMaterialProperty* Property = GetMaterialProperty(InType))
215   Вызывает Property->SetComponentState(EDMComponentLifetimeState::Added)
218 Возвращает EDMIterationResult::Continue
```

<a id="sym-878508"></a>

## UDynamicMaterialModelEditorOnlyData::AssignPropertyAlphaValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 223 · function

```
void UDynamicMaterialModelEditorOnlyData::AssignPropertyAlphaValues()
```

AST · строки 223–242

```
225 Вызывает BaseColor ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalBaseColorValueName))
226 Вызывает EmissiveColor ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalEmissiveColorValueName))
227 Вызывает Opacity ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalOpacityValueName))
228 Вызывает OpacityMask ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalOpacityValueName))
229 Вызывает Metallic ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalMetallicValueName))
230 Вызывает Specular ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalSpecularValueName))
231 Вызывает Roughness ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalRoughnessValueName))
232 Вызывает Normal ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalNormalValueName))
233 Вызывает Anisotropy ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalAnisotropyValueName))
234 Вызывает WorldPositionOffset->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalWorldPositionOffsetValueName))
235 Вызывает AmbientOcclusion ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalAmbientOcclusionValueName))
236 Вызывает Refraction ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalRefractionValueName))
237 Вызывает Tangent ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalTangentValueName))
238 Вызывает PixelDepthOffset ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalPixelDepthOffsetValueName))
239 Вызывает Displacement ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalDisplacementValueName))
240 Вызывает SubsurfaceColor ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalSubsurfaceColorValueName))
241 Вызывает SurfaceThickness ->AddComponent(AlphaValueName, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalSurfaceThicknessValueName))
```

<a id="sym-878509"></a>

## UDynamicMaterialModelEditorOnlyData::OnDomainChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 244 · function

```
void UDynamicMaterialModelEditorOnlyData::OnDomainChanged()
```

AST · строки 244–281

```
246 Выбор ветви — switch (Domain)
248   Ветка EMaterialDomain::MD_PostProcess
249   Ветка EMaterialDomain::MD_LightFunction
251     Объявляет — const FDMUpdateGuard Guard;
254     Объявляет — UDMMaterialSlot* BaseColorSlot = GetSlotForMaterialProperty(EDMMaterialPropertyType::BaseColor);
255     Объявляет — UDMMaterialSlot* EmissiveSlot = GetSlotForMaterialProperty(EDMMaterialPropertyType::EmissiveColor);
257     Если (!EmissiveSlot)
259       Если (BaseColorSlot)
261         Вызывает EnsureSwapSlotMaterialProperty(EDMMaterialPropertyType::BaseColor, EDMMaterialPropertyType::EmissiveColor)
263       Иначе
265         Вызывает AddSlotForMaterialProperty(EDMMaterialPropertyType::EmissiveColor)
269     Вызывает SetShadingModel(EDMMaterialShadingModel::Unlit)
270     Вызывает SetBlendMode(EBlendMode::BLEND_Opaque)
271     Выходит из ближайшего цикла или switch — break;
274   Ветка EMaterialDomain::MD_DeferredDecal
275     Вызывает SetShadingModel(EDMMaterialShadingModel::DefaultLit)
276     Вызывает SetBlendMode(EBlendMode::BLEND_Translucent)
277     Выходит из ближайшего цикла или switch — break;
280 Вызывает RequestMaterialBuild()
```

<a id="sym-878510"></a>

## UDynamicMaterialModelEditorOnlyData::OnBlendModeChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 283 · function

```
void UDynamicMaterialModelEditorOnlyData::OnBlendModeChanged()
```

AST · строки 283–304

```
285 Выбор ветви — switch (BlendMode)
287   Ветка EBlendMode::BLEND_Opaque
288     Вызывает RemoveSlotForMaterialProperty(EDMMaterialPropertyType::Opacity)
289     Вызывает RemoveSlotForMaterialProperty(EDMMaterialPropertyType::OpacityMask)
290     Выходит из ближайшего цикла или switch — break;
292   Ветка EBlendMode::BLEND_Masked
293     Вызывает EnsureSwapSlotMaterialProperty(EDMMaterialPropertyType::Opacity, EDMMaterialPropertyType::OpacityMask)
294     Выходит из ближайшего цикла или switch — break;
296   Ветка EBlendMode::BLEND_Translucent
297   Ветка EBlendMode::BLEND_Additive
298   Ветка EBlendMode::BLEND_Modulate
299     Вызывает EnsureSwapSlotMaterialProperty(EDMMaterialPropertyType::OpacityMask, EDMMaterialPropertyType::Opacity)
300     Выходит из ближайшего цикла или switch — break;
303 Вызывает RequestMaterialBuild()
```

<a id="sym-878511"></a>

## UDynamicMaterialModelEditorOnlyData::OnShadingModelChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 306 · function

```
void UDynamicMaterialModelEditorOnlyData::OnShadingModelChanged()
```

Передаёт управление RequestMaterialBuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает RequestMaterialBuild()
```

<a id="sym-878512"></a>

## UDynamicMaterialModelEditorOnlyData::OnMaterialFlagChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 311 · function

```
void UDynamicMaterialModelEditorOnlyData::OnMaterialFlagChanged()
```

Передаёт управление RequestMaterialBuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает RequestMaterialBuild()
```

<a id="sym-878513"></a>

## UDynamicMaterialModelEditorOnlyData::OnMaterialSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 316 · function

```
void UDynamicMaterialModelEditorOnlyData::OnMaterialSettingsChanged()
```

Передаёт управление RequestMaterialBuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает RequestMaterialBuild()
```

<a id="sym-878514"></a>

## UDynamicMaterialModelEditorOnlyData::Initialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 321 · function

```
void UDynamicMaterialModelEditorOnlyData::Initialize()
```

AST · строки 321–329

```
323 Если (!Slots.IsEmpty())
325   Завершает вызов без значения
328 Вызывает AssignPropertyAlphaValues()
```

<a id="sym-878515"></a>

## UDynamicMaterialModelEditorOnlyData::GetGeneratedMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 331 · function

```
UMaterial * UDynamicMaterialModelEditorOnlyData::GetGeneratedMaterial() const
```

AST · строки 331–334

```
333 Возвращает IsValid(MaterialModel) ? MaterialModel->DynamicMaterial : nullptr
```

<a id="sym-878516"></a>

## UDynamicMaterialModelEditorOnlyData::CreateMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 336 · function

```
void UDynamicMaterialModelEditorOnlyData::CreateMaterial()
```

AST · строки 336–384

```
338 Если (!IsValid(MaterialModel))
340   Завершает вызов без значения
343 Если (FDynamicMaterialModule::IsMaterialExportEnabled() == false)
345   Объявляет — UMaterialFactoryNew* MaterialFactory = NewObject<UMaterialFactoryNew>();
346   Вызывает check(MaterialFactory)
349   Записывает в MaterialModel->DynamicMaterial значение Cast<UMaterial>(MaterialFactory->FactoryCreateNew( UMaterial::StaticClass(), MaterialModel, TEXT("GeneratedMaterial"), RF_DuplicateTransient | RF_TextExportTransient | RF_Public, nullptr, GWarn ))
358 Иначе
360   Объявляет — FString MaterialBaseName = GetName() + "-" + FGuid::NewGuid().ToString();
361   Объявляет — const FString FullName = "/Game/DynamicMaterials/" + MaterialBaseName;
363   Объявляет — UPackage* Package = LoadObject<UPackage>(GetTransientPackage(), *FullName);
365   Если (!Package)
367     Записывает в Package значение CreatePackage(*FullName)
370   Объявляет — UMaterialFactoryNew* MaterialFactory = NewObject<UMaterialFactoryNew>();
371   Вызывает check(MaterialFactory)
373   Записывает в MaterialModel->DynamicMaterial значение Cast<UMaterial>(MaterialFactory->FactoryCreateNew( UMaterial::StaticClass(), Package, *MaterialBaseName, RF_DuplicateTransient | RF_TextExportTransient | RF_Standalone | RF_Public, nullptr, GWarn ))
382   Вызывает FAssetRegistryModule::AssetCreated(MaterialModel->DynamicMaterial)
```

<a id="sym-878517"></a>

## UDynamicMaterialModelEditorOnlyData::BuildMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 386 · function

```
void UDynamicMaterialModelEditorOnlyData::BuildMaterial(bool bInDirtyAssets)
```

AST · строки 386–592

```
388 Если (State != EDMState::Idle)
390   Вызывает checkNoEntry()
391   Завершает вызов без значения
394 Если (!IsValid(MaterialModel))
396   Завершает вызов без значения
399 Вызывает UE_LOGF(LogDynamicMaterialEditor, Display, "Building Material Designer Material (%ls)...", *MaterialModel->GetFullName())
401 Вызывает CreateMaterial()
403 Записывает в State значение EDMState::Building
404 Вызывает Expressions.Empty()
405 Записывает в MaterialModel->DynamicMaterial->MaterialDomain значение Domain
406 Записывает в MaterialModel->DynamicMaterial->BlendMode значение BlendMode
408 Вызывает SetMaterialFlags(MaterialModel->DynamicMaterial)
410 Записывает в MaterialModel->DynamicMaterial->OpacityMaskClipValue значение OpacityMaskClipValue
411 Записывает в MaterialModel->DynamicMaterial->DisplacementScaling.Magnitude значение DisplacementMagnitude
412 Записывает в MaterialModel->DynamicMaterial->DisplacementScaling.Center значение DisplacementCenter
414 Выбор ветви — switch (ShadingModel)
416   Ветка EDMMaterialShadingModel::DefaultLit
417     Вызывает MaterialModel->DynamicMaterial->SetShadingModel(EMaterialShadingModel::MSM_DefaultLit)
418     Выходит из ближайшего цикла или switch — break;
420   Ветка EDMMaterialShadingModel::Unlit
421     Вызывает MaterialModel->DynamicMaterial->SetShadingModel(EMaterialShadingModel::MSM_Unlit)
422     Выходит из ближайшего цикла или switch — break;
424   Ветка default
425     Вызывает checkNoEntry()
426     Выходит из ближайшего цикла или switch — break;
429 Объявляет — TSharedPtr<FDMMaterialBuildState> BuildState = CreateBuildState(MaterialModel->DynamicMaterial, bInDirtyAssets);
434 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, &BuildState](EDMMaterialPropertyType InType) { if (FExpressionInput* Input = BuildState->GetMaterialProperty(InType)) { Input->Expression = nullptr; } if (UDMMaterialProperty* Property = GetMaterialProperty(InType)) { if (Property->IsEnabled() && Property->IsMaterialPin() && GetSlotForMaterialProperty(InType) && Property->IsValidForModel(*this)) { Property->GenerateExpressions(BuildState.ToSharedRef()); // Global opacity is handled at later if (InType != EDMMaterialPropertyType::Opacity && InType != EDMMaterialPropertyType::OpacityMask) { Property->AddAlphaMultiplier(BuildState.ToSharedRef()); } } } return EDMIterationResult::Continue; } )
461 Если (Domain != EMaterialDomain::MD_PostProcess && Domain != EMaterialDomain::MD_LightFunction)
466   Объявляет — EDMMaterialPropertyType GenerateOpacityInput = EDMMaterialPropertyType::None;
469   Если (BlendMode == EBlendMode::BLEND_Masked)
471     Если (GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::OpacityMask) == nullptr)
473       Записывает в GenerateOpacityInput значение EDMMaterialPropertyType::OpacityMask
477   Иначе
477     Если (BlendMode != EBlendMode::BLEND_Opaque)
479       Если (GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::Opacity) == nullptr)
481         Записывает в GenerateOpacityInput значение EDMMaterialPropertyType::Opacity
485   Если (GenerateOpacityInput != EDMMaterialPropertyType::None)
487     Объявляет — UDMMaterialSlot* OpacitySlot = nullptr;
488     Объявляет — EDMMaterialPropertyType OpacityProperty = EDMMaterialPropertyType::None;
490     Если (UDMMaterialSlot* BaseColorSlot = GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::BaseColor))
492       Записывает в OpacitySlot значение BaseColorSlot
493       Записывает в OpacityProperty значение EDMMaterialPropertyType::BaseColor
495     Иначе
495       Если (UDMMaterialSlot* EmissiveSlot = GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::EmissiveColor))
497         Записывает в OpacitySlot значение EmissiveSlot
498         Записывает в OpacityProperty значение EDMMaterialPropertyType::EmissiveColor
501     Если (OpacitySlot)
503       Объявляет — UMaterialExpression* OpacityOutputNode;
504       Объявляет — int32 OutputIndex;
505       Объявляет — int32 OutputChannel;
506       Вызывает UDMMaterialProperty::GenerateOpacityExpressions(BuildState.ToSharedRef(), OpacitySlot, OpacityProperty, OpacityOutputNode, OutputIndex, OutputChannel)
508       Если (OpacityOutputNode)
510         Если (FExpressionInput* OpacityPropertyPtr = BuildState->GetMaterialProperty(GenerateOpacityInput))
512           Записывает в OpacityPropertyPtr->Expression значение OpacityOutputNode
513           Записывает в OpacityPropertyPtr->OutputIndex значение 0
514           Записывает в OpacityPropertyPtr->Mask значение 0
516           Если (OutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
518             Записывает в OpacityPropertyPtr->Mask значение 1
519             Записывает в OpacityPropertyPtr->MaskR значение !!(OutputChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL)
520             Записывает в OpacityPropertyPtr->MaskG значение !!(OutputChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL)
521             Записывает в OpacityPropertyPtr->MaskB значение !!(OutputChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL)
522             Записывает в OpacityPropertyPtr->MaskA значение !!(OutputChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)
532   Объявляет — UDMMaterialProperty* OpacityProperty = nullptr;
534   Если (BlendMode == BLEND_Masked)
536     Записывает в OpacityProperty значение GetMaterialProperty(EDMMaterialPropertyType::OpacityMask)
538   Иначе
538     Если (BlendMode != BLEND_Opaque)
540       Записывает в OpacityProperty значение GetMaterialProperty(EDMMaterialPropertyType::Opacity)
543   Если (OpacityProperty != nullptr && OpacityProperty->IsEnabled())
545     Вызывает OpacityProperty->AddAlphaMultiplier(BuildState.ToSharedRef())
552 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, &BuildState](EDMMaterialPropertyType InType) { if (UDMMaterialProperty* Property = GetMaterialProperty(InType)) { if (Property->IsMaterialPin() && Property->IsEnabled() && GetSlotForMaterialProperty(InType) && Property->IsValidForModel(*this)) { Property->AddOutputProcessor(BuildState.ToSharedRef()); } } return EDMIterationResult::Continue; } )
568 Если (IsValid(MaterialModel) && IsValid(MaterialModel->DynamicMaterialInstance))
570   Вызывает MaterialModel->DynamicMaterialInstance->OnMaterialBuilt(MaterialModel)
577 Вызывает BuildState.Reset()
584 Объявляет — TStrongObjectPtr<UObject> ScopeReference(MaterialModel->DynamicMaterial);
585 Записывает в MaterialStats значение UMaterialEditingLibrary::GetStatistics(MaterialModel->DynamicMaterial)
588 Записывает в State значение EDMState::Idle
589 Записывает в bBuildRequested значение false
591 Вызывает OnMaterialBuiltDelegate.Broadcast(MaterialModel)
```

<a id="sym-878518"></a>

## UDynamicMaterialModelEditorOnlyData::BuildMaterial::__anonb0f656430202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 436 · function

```
UDynamicMaterialModelEditorOnlyData::BuildMaterial::__anonb0f656430202(EDMMaterialPropertyType InType)
```

Лямбда AST · строки 436–458

```
435 Захват лямбды — [this, &BuildState]
437 Если (FExpressionInput* Input = BuildState->GetMaterialProperty(InType))
439   Записывает в Input->Expression значение nullptr
442 Если (UDMMaterialProperty* Property = GetMaterialProperty(InType))
444   Если (Property->IsEnabled() && Property->IsMaterialPin() && GetSlotForMaterialProperty(InType) && Property->IsValidForModel(*this))
447     Вызывает Property->GenerateExpressions(BuildState.ToSharedRef())
450     Если (InType != EDMMaterialPropertyType::Opacity && InType != EDMMaterialPropertyType::OpacityMask)
452       Вызывает Property->AddAlphaMultiplier(BuildState.ToSharedRef())
457 Возвращает EDMIterationResult::Continue
```

<a id="sym-878519"></a>

## UDynamicMaterialModelEditorOnlyData::BuildMaterial::__anonb0f656430302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 554 · function

```
UDynamicMaterialModelEditorOnlyData::BuildMaterial::__anonb0f656430302(EDMMaterialPropertyType InType)
```

Лямбда AST · строки 554–565

```
553 Захват лямбды — [this, &BuildState]
555 Если (UDMMaterialProperty* Property = GetMaterialProperty(InType))
557   Если (Property->IsMaterialPin() && Property->IsEnabled() && GetSlotForMaterialProperty(InType) && Property->IsValidForModel(*this))
560     Вызывает Property->AddOutputProcessor(BuildState.ToSharedRef())
564 Возвращает EDMIterationResult::Continue
```

<a id="sym-878520"></a>

## UDynamicMaterialModelEditorOnlyData::SetMaterialFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 594 · function

```
void UDynamicMaterialModelEditorOnlyData::SetMaterialFlags(UMaterial * InMaterial)
```

AST · строки 594–645

```
597 Цикл — for (int Flag = 0; Flag < EMaterialUsage::MATUSAGE_MAX; ++Flag)
599   Объявляет — const EMaterialUsage UsageFlag = static_cast<EMaterialUsage>(Flag);
600   Объявляет — const EDMMaterialFlagsUsage DMUsageFlag = static_cast<EDMMaterialFlagsUsage>(1 << Flag);
602   Вызывает InMaterial->SetUsageByFlag(UsageFlag, HasUsageFlag(DMUsageFlag))
606 Если (UsageFlags == 0)
608   Вызывает InMaterial->SetUsageByFlag(EMaterialUsage::MATUSAGE_StaticMesh, true)
611 Записывает в InMaterial->TwoSided значение HasGeneralFlag(EDMMaterialFlagsGeneral::TwoSided)
612 Записывает в InMaterial->bTangentSpaceNormal значение HasGeneralFlag(EDMMaterialFlagsGeneral::TangentSpaceNormal)
613 Записывает в InMaterial->bUsesDistortion значение HasGeneralFlag(EDMMaterialFlagsGeneral::UsesDistortion)
614 Записывает в InMaterial->bNormalCurvatureToRoughness значение HasGeneralFlag(EDMMaterialFlagsGeneral::NormalCurvatureToRoughness)
615 Записывает в InMaterial->bFullyRough значение HasGeneralFlag(EDMMaterialFlagsGeneral::FullyRough)
616 Записывает в InMaterial->DitheredLODTransition значение HasGeneralFlag(EDMMaterialFlagsGeneral::DitheredLODTransition)
617 Записывает в InMaterial->bEnableDisplacementFade значение HasGeneralFlag(EDMMaterialFlagsGeneral::EnableDisplacementFade)
618 Записывает в InMaterial->bGenerateSphericalParticleNormals значение HasGeneralFlag(EDMMaterialFlagsGeneral::GenerateSphericalParticleNormals)
620 Записывает в InMaterial->bCastDynamicShadowAsMasked значение HasLightingFlag(EDMMaterialFlagsLighting::CastDynamicShadowAsMasked)
621 Записывает в InMaterial->bContactShadows значение HasLightingFlag(EDMMaterialFlagsLighting::ContactShadows)
622 Записывает в InMaterial->bUseEmissiveForDynamicAreaLighting значение HasLightingFlag(EDMMaterialFlagsLighting::UseEmissiveForDynamicAreaLighting)
623 Записывает в InMaterial->bCompatibleWithLumenCardSharing значение HasLightingFlag(EDMMaterialFlagsLighting::CompatibleWithLumenCardSharing)
624 Записывает в InMaterial->bAllowTranslucentLocalLightShadow значение HasLightingFlag(EDMMaterialFlagsLighting::AllowTranslucentLocalLightShadow)
625 Записывает в InMaterial->bUseLightmapDirectionality значение HasLightingFlag(EDMMaterialFlagsLighting::UseLightmapDirectionality)
626 Записывает в InMaterial->bAllowNegativeEmissiveColor значение HasLightingFlag(EDMMaterialFlagsLighting::AllowNegativeEmissiveColor)
628 Записывает в InMaterial->bDisableDepthTest значение HasTranslucencyFlag(EDMMaterialFlagsTranslucency::DisableDepthTest)
629 Записывает в InMaterial->bScreenSpaceReflections значение HasTranslucencyFlag(EDMMaterialFlagsTranslucency::ScreenSpaceReflections)
630 Записывает в InMaterial->AllowTranslucentCustomDepthWrites значение HasTranslucencyFlag(EDMMaterialFlagsTranslucency::AllowTranslucentCustomDepthWrites)
631 Записывает в InMaterial->bAllowFrontLayerTranslucency значение HasTranslucencyFlag(EDMMaterialFlagsTranslucency::AllowFrontLayerTranslucency)
632 Записывает в InMaterial->bWriteOnlyAlpha значение HasTranslucencyFlag(EDMMaterialFlagsTranslucency::WriteOnlyAlpha)
633 Записывает в InMaterial->DitherOpacityMask значение HasTranslucencyFlag(EDMMaterialFlagsTranslucency::DitherOpacityMask)
635 Записывает в InMaterial->bHasPixelAnimation значение HasMotionFlag(EDMMaterialFlagsMotion::PixelAnimation)
636 Записывает в InMaterial->bEnableResponsiveAA значение HasMotionFlag(EDMMaterialFlagsMotion::ResponsiveAA)
637 Записывает в InMaterial->bOutputTranslucentVelocity значение HasMotionFlag(EDMMaterialFlagsMotion::OutputTranslucentVelocity)
639 Записывает в InMaterial->bEnableMobileSeparateTranslucency значение HasForwardRendererFlag(EDMMaterialFlagsForwardRenderer::MobileSeparateTranslucency)
640 Записывает в InMaterial->bUseAlphaToCoverage значение HasForwardRendererFlag(EDMMaterialFlagsForwardRenderer::AlphaToCoverage)
641 Записывает в InMaterial->bForwardRenderUsePreintegratedGFForSimpleIBL значение HasForwardRendererFlag(EDMMaterialFlagsForwardRenderer::ForwardRenderUsePreintegratedGFForSimpleIBL)
642 Записывает в InMaterial->bUseHQForwardReflections значение HasForwardRendererFlag(EDMMaterialFlagsForwardRenderer::HighQualityForwardReflections)
643 Записывает в InMaterial->bForwardBlendsSkyLightCubemaps значение HasForwardRendererFlag(EDMMaterialFlagsForwardRenderer::ForwardBlendsSkyLightCubemaps)
644 Записывает в InMaterial->bUsePlanarForwardReflections значение HasForwardRendererFlag(EDMMaterialFlagsForwardRenderer::PlanarForwardReflections)
```

<a id="sym-878521"></a>

## UDynamicMaterialModelEditorOnlyData::RequestMaterialBuild

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 647 · function

```
void UDynamicMaterialModelEditorOnlyData::RequestMaterialBuild(EDMBuildRequestType InRequestType)
```

AST · строки 647–695

```
649 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
650 Объявляет — UDMBuildRequestSubsystem* BuildRequestSubsystem = UDMBuildRequestSubsystem::Get();
652 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
654   Если (IsIn(GetTransientPackage()))
656     Если (MaterialModel)
658       Вызывает MaterialModel->MarkPreviewModified()
662   Выбор ветви — switch (InRequestType)
664     Ветка EDMBuildRequestType::Immediate
665       Вызывает BuildMaterial(/* Dirty Assets */ false)
666       Выходит из ближайшего цикла или switch — break;
668     Ветка EDMBuildRequestType::Async
669       Если (BuildRequestSubsystem)
671         Вызывает BuildRequestSubsystem->AddBuildRequest(this, /* Dirty Packages */ !UE::GetIsEditorLoadingPackage())
673       Иначе
675         Вызывает BuildMaterial(/* Dirty Assets */ false)
677       Выходит из ближайшего цикла или switch — break;
679     Ветка EDMBuildRequestType::Preview
680       Если (Settings && !Settings->ShouldAutomaticallyCompilePreviewMaterial())
682         Записывает в bBuildRequested значение true
684       Иначе
684         Если (BuildRequestSubsystem)
686           Вызывает BuildRequestSubsystem->AddBuildRequest(this, /* Dirty Packages */ !UE::GetIsEditorLoadingPackage())
688         Иначе
690           Вызывает BuildMaterial(/* Dirty Assets */ false)
692       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-878522"></a>

## UDynamicMaterialModelEditorOnlyData::OnValueListUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 697 · function

```
void UDynamicMaterialModelEditorOnlyData::OnValueListUpdate()
```

Передаёт управление OnValueListUpdateDelegate.Broadcast с аргументами MaterialModel. Сам вызов записан как отдельная инструкция.

AST · строки 697–700

```
699 Вызывает OnValueListUpdateDelegate.Broadcast(MaterialModel)
```

<a id="sym-878523"></a>

## UDynamicMaterialModelEditorOnlyData::OnPropertyUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 702 · function

```
void UDynamicMaterialModelEditorOnlyData::OnPropertyUpdate(UDMMaterialProperty * InProperty)
```

AST · строки 702–707

```
704 Вызывает RequestMaterialBuild()
706 Вызывает OnPropertyUpdateDelegate.Broadcast(MaterialModel)
```

<a id="sym-878524"></a>

## UDynamicMaterialModelEditorOnlyData::CreateBuildState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 709 · function

```
TSharedRef<FDMMaterialBuildState> UDynamicMaterialModelEditorOnlyData::CreateBuildState(UMaterial * InMaterialToBuild,bool bInDirtyAssets) const
```

AST · строки 709–738

```
711 Вызывает check(MaterialModel)
712 Вызывает check(InMaterialToBuild)
714 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = MakeShared<FDMMaterialBuildState>(InMaterialToBuild, MaterialModel, bInDirtyAssets);
719 Если (UDMMaterialValue* GlobalOffsetValue = MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalOffsetValueName))
721   Вызывает GlobalOffsetValue->GenerateExpression(BuildState)
722   Вызывает BuildState->SetGlobalExpression(UDynamicMaterialModel::GlobalOffsetValueName, BuildState->GetLastValueExpression(GlobalOffsetValue))
725 Если (UDMMaterialValue* GlobalTilingValue = MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalTilingValueName))
727   Вызывает GlobalTilingValue->GenerateExpression(BuildState)
728   Вызывает BuildState->SetGlobalExpression(UDynamicMaterialModel::GlobalTilingValueName, BuildState->GetLastValueExpression(GlobalTilingValue))
731 Если (UDMMaterialValue* GlobalRotationValue = MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalRotationValueName))
733   Вызывает GlobalRotationValue->GenerateExpression(BuildState)
734   Вызывает BuildState->SetGlobalExpression(UDynamicMaterialModel::GlobalRotationValueName, BuildState->GetLastValueExpression(GlobalRotationValue))
737 Возвращает BuildState
```

<a id="sym-878525"></a>

## UDynamicMaterialModelEditorOnlyData::NeedsWizard

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 740 · function

```
bool UDynamicMaterialModelEditorOnlyData::NeedsWizard() const
```

Возвращает результат PropertySlotMap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–743

```
742 Возвращает PropertySlotMap.IsEmpty()
```

<a id="sym-878526"></a>

## UDynamicMaterialModelEditorOnlyData::OnWizardComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 745 · function

```
void UDynamicMaterialModelEditorOnlyData::OnWizardComplete()
```

AST · строки 745–751

```
747 Если (UDynamicMaterialModel* MaterialModelLocal = MaterialModel.Get())
749   Вызывает FDynamicMaterialEditorModule::Get().OnWizardComplete(MaterialModelLocal)
```

<a id="sym-878527"></a>

## UDynamicMaterialModelEditorOnlyData::SetChannelListPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 753 · function

```
void UDynamicMaterialModelEditorOnlyData::SetChannelListPreset(FName InPresetName)
```

AST · строки 753–790

```
755 Объявляет — const FDMMaterialChannelListPreset* Preset = GetDefault<UDynamicMaterialEditorSettings>()->GetPresetByName(InPresetName);
757 Если (!Preset)
759   Завершает вызов без значения
762 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, Preset](EDMMaterialPropertyType InProperty) { if (InProperty == EDMMaterialPropertyType::OpacityMask) { return EDMIterationResult::Continue; } if (Preset->IsPropertyEnabled(InProperty)) { AddSlotForMaterialProperty(InProperty); } else { RemoveSlotForMaterialProperty(InProperty); } return EDMIterationResult::Continue; })
782 Вызывает SetBlendMode(Preset->DefaultBlendMode)
783 Вызывает SetShadingModel(Preset->DefaultShadingModel)
784 Записывает в UsageFlags значение Preset->UsageFlag
785 Записывает в GeneralFlags значение Preset->GeneralFlags
786 Записывает в LightingFlags значение Preset->LightingFlags
787 Записывает в TranslucencyFlags значение Preset->TranslucencyFlags
788 Записывает в MotionFlags значение Preset->MotionFlags
789 Записывает в ForwardRendererFlags значение Preset->ForwardRendererFlags
```

<a id="sym-878528"></a>

## UDynamicMaterialModelEditorOnlyData::SetChannelListPreset::__anonb0f656430402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 764 · function

```
UDynamicMaterialModelEditorOnlyData::SetChannelListPreset::__anonb0f656430402(EDMMaterialPropertyType InProperty)
```

Лямбда AST · строки 764–780

```
763 Захват лямбды — [this, Preset]
765 Если (InProperty == EDMMaterialPropertyType::OpacityMask)
767   Возвращает EDMIterationResult::Continue
770 Если (Preset->IsPropertyEnabled(InProperty))
772   Вызывает AddSlotForMaterialProperty(InProperty)
774 Иначе
776   Вызывает RemoveSlotForMaterialProperty(InProperty)
779 Возвращает EDMIterationResult::Continue
```

<a id="sym-878529"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialStats

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 792 · function

```
const FMaterialStatistics & UDynamicMaterialModelEditorOnlyData::GetMaterialStats() const
```

Границы Ctags · строки 792–795

```
794 Возвращает MaterialStats
```

<a id="sym-878530"></a>

## UDynamicMaterialModelEditorOnlyData::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 797 · function

```
UDMMaterialComponent * UDynamicMaterialModelEditorOnlyData::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 797–848

```
800 Если (InPathSegment.GetToken() == SlotsPathToken)
802   Объявляет — int32 SlotIndex;
804   Если (InPathSegment.GetParameter(SlotIndex))
806     Если (Slots.IsValidIndex(SlotIndex))
808       Возвращает Slots[SlotIndex]->GetComponentByPath(InPath)
812   Возвращает nullptr
815 Если (InPathSegment.GetToken() == PropertiesPathToken)
817   Объявляет — FString PropertyStr;
819   Если (InPathSegment.GetParameter(PropertyStr))
821     Объявляет — UEnum* PropertyEnum = StaticEnum<EDMMaterialPropertyType>();
822     Объявляет — int64 IntValue = PropertyEnum->GetValueByNameString(PropertyStr);
824     Если (IntValue != INDEX_NONE)
826       Объявляет — EDMMaterialPropertyType EnumValue = static_cast<EDMMaterialPropertyType>(IntValue);
828       Если (UDMMaterialProperty* PropertyPtr = GetMaterialProperty(EnumValue))
830         Возвращает PropertyPtr->GetComponentByPath(InPath)
837 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
839 Если (const EDMMaterialPropertyType* PropertyPtr = TokenToPropertyMap.Find(FString(InPathSegment.GetToken())))
841   Если (const TObjectPtr<UDMMaterialSlot>* SlotPtr = PropertySlotMap.Find(*PropertyPtr))
843     Возвращает (*SlotPtr)->GetComponentByPath(InPath)
847 Возвращает nullptr
```

<a id="sym-878531"></a>

## UDynamicMaterialModelEditorOnlyData::CreateBuildStateInterface

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 850 · function

```
TSharedRef<IDMMaterialBuildStateInterface> UDynamicMaterialModelEditorOnlyData::CreateBuildStateInterface(UMaterial * InMaterialToBuild) const
```

Возвращает результат CreateBuildState с аргументами InMaterialToBuild. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает CreateBuildState(InMaterialToBuild)
```

<a id="sym-878532"></a>

## UDynamicMaterialModelEditorOnlyData::SetPropertyComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 855 · function

```
void UDynamicMaterialModelEditorOnlyData::SetPropertyComponent(EDMMaterialPropertyType InPropertyType,FName InComponentName,UDMMaterialComponent * InComponent)
```

AST · строки 855–861

```
857 Если (UDMMaterialProperty* Property = GetMaterialProperty(InPropertyType))
859   Вызывает Property->AddComponent(InComponentName, InComponent)
```

<a id="sym-878533"></a>

## UDynamicMaterialModelEditorOnlyData::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 863 · function

```
UDMMaterialComponent * UDynamicMaterialModelEditorOnlyData::GetSubComponentByPath(FDMComponentPath & InPath) const
```

AST · строки 863–880

```
865 Если (InPath.IsLeaf())
868   Возвращает nullptr
872 Объявляет — const FDMComponentPathSegment FirstComponent = InPath.GetFirstSegment();
874 Если (UDMMaterialComponent* SubComponent = GetSubComponentByPath(InPath, FirstComponent))
876   Возвращает SubComponent->GetComponentByPath(InPath)
879 Возвращает nullptr
```

<a id="sym-878534"></a>

## UDynamicMaterialModelEditorOnlyData::DoBuild_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 882 · function

```
void UDynamicMaterialModelEditorOnlyData::DoBuild_Implementation(bool bInDirtyAssets)
```

Передаёт управление BuildMaterial с аргументами bInDirtyAssets. Сам вызов записан как отдельная инструкция.

AST · строки 882–885

```
884 Вызывает BuildMaterial(bInDirtyAssets)
```

<a id="sym-878535"></a>

## UDynamicMaterialModelEditorOnlyData::SwapSlotMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 887 · function

```
void UDynamicMaterialModelEditorOnlyData::SwapSlotMaterialProperty(EDMMaterialPropertyType InPropertyFrom,EDMMaterialPropertyType InPropertyTo)
```

AST · строки 887–907

```
889 Объявляет — UDMMaterialSlot* FromSlot = GetSlotForMaterialProperty(InPropertyFrom);
891 Если (!FromSlot)
893   Завершает вызов без значения
896 Если (UDMMaterialSlot* ToSlot = GetSlotForMaterialProperty(InPropertyTo))
898   Если (ToSlot == FromSlot)
900     Завершает вызов без значения
903   Вызывает RemoveSlotForMaterialProperty(InPropertyFrom)
906 Вызывает FromSlot->ChangeMaterialProperty(InPropertyFrom, InPropertyTo)
```

<a id="sym-878536"></a>

## UDynamicMaterialModelEditorOnlyData::EnsureSwapSlotMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 909 · function

```
void UDynamicMaterialModelEditorOnlyData::EnsureSwapSlotMaterialProperty(EDMMaterialPropertyType InPropertyFrom,EDMMaterialPropertyType InPropertyTo)
```

AST · строки 909–929

```
911 Если (UDMMaterialSlot* ToSlot = GetSlotForMaterialProperty(InPropertyTo))
913   Если (UDMMaterialSlot* FromSlot = GetSlotForMaterialProperty(InPropertyFrom))
915     Если (ToSlot != FromSlot)
917       Вызывает RemoveSlotForMaterialProperty(InPropertyFrom)
921 Иначе
921   Если (GetSlotForMaterialProperty(InPropertyFrom))
923     Вызывает SwapSlotMaterialProperty(InPropertyFrom, InPropertyTo)
925   Иначе
927     Вызывает AddSlotForMaterialProperty(InPropertyTo)
```

<a id="sym-878537"></a>

## UDynamicMaterialModelEditorOnlyData::SetDomain

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 931 · function

```
void UDynamicMaterialModelEditorOnlyData::SetDomain(TEnumAsByte<EMaterialDomain> InDomain)
```

AST · строки 931–941

```
933 Если (Domain == InDomain)
935   Завершает вызов без значения
938 Записывает в Domain значение InDomain
940 Вызывает OnDomainChanged()
```

<a id="sym-878538"></a>

## UDynamicMaterialModelEditorOnlyData::SetBlendMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 943 · function

```
void UDynamicMaterialModelEditorOnlyData::SetBlendMode(TEnumAsByte<EBlendMode> InBlendMode)
```

AST · строки 943–953

```
945 Если (BlendMode == InBlendMode)
947   Завершает вызов без значения
950 Записывает в BlendMode значение InBlendMode
952 Вызывает OnBlendModeChanged()
```

<a id="sym-878539"></a>

## UDynamicMaterialModelEditorOnlyData::SetShadingModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 955 · function

```
void UDynamicMaterialModelEditorOnlyData::SetShadingModel(EDMMaterialShadingModel InShadingModel)
```

AST · строки 955–965

```
957 Если (ShadingModel == InShadingModel)
959   Завершает вызов без значения
962 Записывает в ShadingModel значение InShadingModel
964 Вызывает OnShadingModelChanged()
```

<a id="sym-878540"></a>

## UDynamicMaterialModelEditorOnlyData::GetUsageFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 967 · function

```
EDMMaterialFlagsUsage UDynamicMaterialModelEditorOnlyData::GetUsageFlags() const
```

AST · строки 967–970

```
969 Возвращает static_cast<EDMMaterialFlagsUsage>(UsageFlags)
```

<a id="sym-878541"></a>

## UDynamicMaterialModelEditorOnlyData::HasUsageFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 972 · function

```
bool UDynamicMaterialModelEditorOnlyData::HasUsageFlag(EDMMaterialFlagsUsage InFlag) const
```

AST · строки 972–975

```
974 Возвращает (UsageFlags & static_cast<int>(InFlag)) > 0
```

<a id="sym-878542"></a>

## UDynamicMaterialModelEditorOnlyData::SetUsageFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 977 · function

```
bool UDynamicMaterialModelEditorOnlyData::SetUsageFlag(EDMMaterialFlagsUsage InFlag,bool bInSet)
```

AST · строки 977–996

```
979 Если (bInSet == HasUsageFlag(InFlag))
981   Возвращает false
984 Если (bInSet)
986   Обновляет UsageFlags операцией |= с static_cast<int>(InFlag)
988 Иначе
990   Обновляет UsageFlags операцией &= с ~static_cast<int>(InFlag)
993 Вызывает OnMaterialFlagChanged()
995 Возвращает true
```

<a id="sym-878543"></a>

## UDynamicMaterialModelEditorOnlyData::GetGeneralFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 998 · function

```
EDMMaterialFlagsGeneral UDynamicMaterialModelEditorOnlyData::GetGeneralFlags() const
```

AST · строки 998–1001

```
1000 Возвращает static_cast<EDMMaterialFlagsGeneral>(GeneralFlags)
```

<a id="sym-878544"></a>

## UDynamicMaterialModelEditorOnlyData::HasGeneralFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1003 · function

```
bool UDynamicMaterialModelEditorOnlyData::HasGeneralFlag(EDMMaterialFlagsGeneral InFlag) const
```

AST · строки 1003–1006

```
1005 Возвращает (GeneralFlags & static_cast<uint8>(InFlag)) > 0
```

<a id="sym-878545"></a>

## UDynamicMaterialModelEditorOnlyData::SetGeneralFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1008 · function

```
bool UDynamicMaterialModelEditorOnlyData::SetGeneralFlag(EDMMaterialFlagsGeneral InFlag,bool bInSet)
```

AST · строки 1008–1027

```
1010 Если (bInSet == HasGeneralFlag(InFlag))
1012   Возвращает false
1015 Если (bInSet)
1017   Обновляет GeneralFlags операцией |= с static_cast<uint8>(InFlag)
1019 Иначе
1021   Обновляет GeneralFlags операцией &= с ~static_cast<uint8>(InFlag)
1024 Вызывает OnMaterialFlagChanged()
1026 Возвращает true
```

<a id="sym-878546"></a>

## UDynamicMaterialModelEditorOnlyData::GetLightingFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1029 · function

```
EDMMaterialFlagsLighting UDynamicMaterialModelEditorOnlyData::GetLightingFlags() const
```

AST · строки 1029–1032

```
1031 Возвращает static_cast<EDMMaterialFlagsLighting>(LightingFlags)
```

<a id="sym-878547"></a>

## UDynamicMaterialModelEditorOnlyData::HasLightingFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1034 · function

```
bool UDynamicMaterialModelEditorOnlyData::HasLightingFlag(EDMMaterialFlagsLighting InFlag) const
```

AST · строки 1034–1037

```
1036 Возвращает (LightingFlags & static_cast<uint8>(InFlag)) > 0
```

<a id="sym-878548"></a>

## UDynamicMaterialModelEditorOnlyData::SetLightingFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1039 · function

```
bool UDynamicMaterialModelEditorOnlyData::SetLightingFlag(EDMMaterialFlagsLighting InFlag,bool bInSet)
```

AST · строки 1039–1058

```
1041 Если (bInSet == HasLightingFlag(InFlag))
1043   Возвращает false
1046 Если (bInSet)
1048   Обновляет LightingFlags операцией |= с static_cast<uint8>(InFlag)
1050 Иначе
1052   Обновляет LightingFlags операцией &= с ~static_cast<uint8>(InFlag)
1055 Вызывает OnMaterialFlagChanged()
1057 Возвращает true
```

<a id="sym-878549"></a>

## UDynamicMaterialModelEditorOnlyData::GetTranslucencyFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1060 · function

```
EDMMaterialFlagsTranslucency UDynamicMaterialModelEditorOnlyData::GetTranslucencyFlags() const
```

AST · строки 1060–1063

```
1062 Возвращает static_cast<EDMMaterialFlagsTranslucency>(TranslucencyFlags)
```

<a id="sym-878550"></a>

## UDynamicMaterialModelEditorOnlyData::HasTranslucencyFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1065 · function

```
bool UDynamicMaterialModelEditorOnlyData::HasTranslucencyFlag(EDMMaterialFlagsTranslucency InFlag) const
```

AST · строки 1065–1068

```
1067 Возвращает (TranslucencyFlags & static_cast<uint8>(InFlag)) > 0
```

<a id="sym-878551"></a>

## UDynamicMaterialModelEditorOnlyData::SetTranslucencyFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1070 · function

```
bool UDynamicMaterialModelEditorOnlyData::SetTranslucencyFlag(EDMMaterialFlagsTranslucency InFlag,bool bInSet)
```

AST · строки 1070–1089

```
1072 Если (bInSet == HasTranslucencyFlag(InFlag))
1074   Возвращает false
1077 Если (bInSet)
1079   Обновляет TranslucencyFlags операцией |= с static_cast<uint8>(InFlag)
1081 Иначе
1083   Обновляет TranslucencyFlags операцией &= с ~static_cast<uint8>(InFlag)
1086 Вызывает OnMaterialFlagChanged()
1088 Возвращает true
```

<a id="sym-878552"></a>

## UDynamicMaterialModelEditorOnlyData::GetMotionFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1091 · function

```
EDMMaterialFlagsMotion UDynamicMaterialModelEditorOnlyData::GetMotionFlags() const
```

AST · строки 1091–1094

```
1093 Возвращает static_cast<EDMMaterialFlagsMotion>(MotionFlags)
```

<a id="sym-878553"></a>

## UDynamicMaterialModelEditorOnlyData::HasMotionFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1096 · function

```
bool UDynamicMaterialModelEditorOnlyData::HasMotionFlag(EDMMaterialFlagsMotion InFlag) const
```

AST · строки 1096–1099

```
1098 Возвращает (MotionFlags & static_cast<uint8>(InFlag)) > 0
```

<a id="sym-878554"></a>

## UDynamicMaterialModelEditorOnlyData::SetMotionFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1101 · function

```
bool UDynamicMaterialModelEditorOnlyData::SetMotionFlag(EDMMaterialFlagsMotion InFlag,bool bInSet)
```

AST · строки 1101–1120

```
1103 Если (bInSet == HasMotionFlag(InFlag))
1105   Возвращает false
1108 Если (bInSet)
1110   Обновляет MotionFlags операцией |= с static_cast<uint8>(InFlag)
1112 Иначе
1114   Обновляет MotionFlags операцией &= с ~static_cast<uint8>(InFlag)
1117 Вызывает OnMaterialFlagChanged()
1119 Возвращает true
```

<a id="sym-878555"></a>

## UDynamicMaterialModelEditorOnlyData::GetForwardRendererFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1122 · function

```
EDMMaterialFlagsForwardRenderer UDynamicMaterialModelEditorOnlyData::GetForwardRendererFlags() const
```

AST · строки 1122–1125

```
1124 Возвращает static_cast<EDMMaterialFlagsForwardRenderer>(ForwardRendererFlags)
```

<a id="sym-878556"></a>

## UDynamicMaterialModelEditorOnlyData::HasForwardRendererFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1127 · function

```
bool UDynamicMaterialModelEditorOnlyData::HasForwardRendererFlag(EDMMaterialFlagsForwardRenderer InFlag) const
```

AST · строки 1127–1130

```
1129 Возвращает (ForwardRendererFlags & static_cast<uint8>(InFlag)) > 0
```

<a id="sym-878557"></a>

## UDynamicMaterialModelEditorOnlyData::SetForwardRendererFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1132 · function

```
bool UDynamicMaterialModelEditorOnlyData::SetForwardRendererFlag(EDMMaterialFlagsForwardRenderer InFlag,bool bInSet)
```

AST · строки 1132–1151

```
1134 Если (bInSet == HasForwardRendererFlag(InFlag))
1136   Возвращает false
1139 Если (bInSet)
1141   Обновляет ForwardRendererFlags операцией |= с static_cast<uint8>(InFlag)
1143 Иначе
1145   Обновляет ForwardRendererFlags операцией &= с ~static_cast<uint8>(InFlag)
1148 Вызывает OnMaterialFlagChanged()
1150 Возвращает true
```

<a id="sym-878558"></a>

## UDynamicMaterialModelEditorOnlyData::GetOpacityMaskClipValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1153 · function

```
float UDynamicMaterialModelEditorOnlyData::GetOpacityMaskClipValue() const
```

AST · строки 1153–1156

```
1155 Возвращает OpacityMaskClipValue
```

<a id="sym-878559"></a>

## UDynamicMaterialModelEditorOnlyData::SetOpacityMaskClipValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1158 · function

```
void UDynamicMaterialModelEditorOnlyData::SetOpacityMaskClipValue(float InClipValue)
```

AST · строки 1158–1168

```
1160 Если (FMath::IsNearlyEqual(OpacityMaskClipValue, InClipValue))
1162   Завершает вызов без значения
1165 Записывает в OpacityMaskClipValue значение InClipValue
1167 Вызывает OnMaterialSettingsChanged()
```

<a id="sym-878560"></a>

## UDynamicMaterialModelEditorOnlyData::GetHasPixelAnimation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1170 · function

```
bool UDynamicMaterialModelEditorOnlyData::GetHasPixelAnimation() const
```

Возвращает результат HasMotionFlag с аргументами EDMMaterialFlagsMotion::PixelAnimation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1170–1173

```
1172 Возвращает HasMotionFlag(EDMMaterialFlagsMotion::PixelAnimation)
```

<a id="sym-878561"></a>

## UDynamicMaterialModelEditorOnlyData::SetHasPixelAnimation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1175 · function

```
void UDynamicMaterialModelEditorOnlyData::SetHasPixelAnimation(bool bInHasAnimation)
```

Передаёт управление SetMotionFlag с аргументами EDMMaterialFlagsMotion::PixelAnimation, bInHasAnimation. Сам вызов записан как отдельная инструкция.

AST · строки 1175–1178

```
1177 Вызывает SetMotionFlag(EDMMaterialFlagsMotion::PixelAnimation, bInHasAnimation)
```

<a id="sym-878562"></a>

## UDynamicMaterialModelEditorOnlyData::GetIsTwoSided

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1180 · function

```
bool UDynamicMaterialModelEditorOnlyData::GetIsTwoSided() const
```

Возвращает результат HasGeneralFlag с аргументами EDMMaterialFlagsGeneral::TwoSided. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1180–1183

```
1182 Возвращает HasGeneralFlag(EDMMaterialFlagsGeneral::TwoSided)
```

<a id="sym-878563"></a>

## UDynamicMaterialModelEditorOnlyData::SetIsTwoSided

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1185 · function

```
void UDynamicMaterialModelEditorOnlyData::SetIsTwoSided(bool bInEnabled)
```

Передаёт управление SetGeneralFlag с аргументами EDMMaterialFlagsGeneral::TwoSided, bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 1185–1188

```
1187 Вызывает SetGeneralFlag(EDMMaterialFlagsGeneral::TwoSided, bInEnabled)
```

<a id="sym-878564"></a>

## UDynamicMaterialModelEditorOnlyData::IsOutputTranslucentVelocityEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1190 · function

```
bool UDynamicMaterialModelEditorOnlyData::IsOutputTranslucentVelocityEnabled() const
```

Возвращает результат HasMotionFlag с аргументами EDMMaterialFlagsMotion::OutputTranslucentVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1190–1193

```
1192 Возвращает HasMotionFlag(EDMMaterialFlagsMotion::OutputTranslucentVelocity)
```

<a id="sym-878565"></a>

## UDynamicMaterialModelEditorOnlyData::SetOutputTranslucentVelocityEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1195 · function

```
void UDynamicMaterialModelEditorOnlyData::SetOutputTranslucentVelocityEnabled(bool bInEnabled)
```

Передаёт управление SetMotionFlag с аргументами EDMMaterialFlagsMotion::OutputTranslucentVelocity, bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 1195–1198

```
1197 Вызывает SetMotionFlag(EDMMaterialFlagsMotion::OutputTranslucentVelocity, bInEnabled)
```

<a id="sym-878566"></a>

## UDynamicMaterialModelEditorOnlyData::IsNaniteTessellationEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1200 · function

```
bool UDynamicMaterialModelEditorOnlyData::IsNaniteTessellationEnabled() const
```

Возвращает результат HasUsageFlag с аргументами EDMMaterialFlagsUsage::DMMFU_Nanite. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1200–1203

```
1202 Возвращает HasUsageFlag(EDMMaterialFlagsUsage::DMMFU_Nanite)
```

<a id="sym-878567"></a>

## UDynamicMaterialModelEditorOnlyData::SetNaniteTessellationEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1205 · function

```
void UDynamicMaterialModelEditorOnlyData::SetNaniteTessellationEnabled(bool bInEnabled)
```

Передаёт управление SetUsageFlag с аргументами EDMMaterialFlagsUsage::DMMFU_Nanite, bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 1205–1208

```
1207 Вызывает SetUsageFlag(EDMMaterialFlagsUsage::DMMFU_Nanite, bInEnabled)
```

<a id="sym-878568"></a>

## UDynamicMaterialModelEditorOnlyData::IsResponsiveAAEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1210 · function

```
bool UDynamicMaterialModelEditorOnlyData::IsResponsiveAAEnabled() const
```

Возвращает результат HasMotionFlag с аргументами EDMMaterialFlagsMotion::ResponsiveAA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1210–1213

```
1212 Возвращает HasMotionFlag(EDMMaterialFlagsMotion::ResponsiveAA)
```

<a id="sym-878569"></a>

## UDynamicMaterialModelEditorOnlyData::SetResponsiveAAEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1215 · function

```
void UDynamicMaterialModelEditorOnlyData::SetResponsiveAAEnabled(bool bInEnabled)
```

Передаёт управление SetMotionFlag с аргументами EDMMaterialFlagsMotion::ResponsiveAA, bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 1215–1218

```
1217 Вызывает SetMotionFlag(EDMMaterialFlagsMotion::ResponsiveAA, bInEnabled)
```

<a id="sym-878570"></a>

## UDynamicMaterialModelEditorOnlyData::GetDisplacementCenter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1220 · function

```
float UDynamicMaterialModelEditorOnlyData::GetDisplacementCenter() const
```

AST · строки 1220–1223

```
1222 Возвращает DisplacementCenter
```

<a id="sym-878571"></a>

## UDynamicMaterialModelEditorOnlyData::SetDisplacementCenter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1225 · function

```
void UDynamicMaterialModelEditorOnlyData::SetDisplacementCenter(float InCenter)
```

AST · строки 1225–1235

```
1227 Если (FMath::IsNearlyEqual(DisplacementCenter, InCenter))
1229   Завершает вызов без значения
1232 Записывает в DisplacementCenter значение InCenter
1234 Вызывает OnMaterialSettingsChanged()
```

<a id="sym-878572"></a>

## UDynamicMaterialModelEditorOnlyData::GetDisplacementMagnitude

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1237 · function

```
float UDynamicMaterialModelEditorOnlyData::GetDisplacementMagnitude() const
```

AST · строки 1237–1240

```
1239 Возвращает DisplacementMagnitude
```

<a id="sym-878573"></a>

## UDynamicMaterialModelEditorOnlyData::SetDisplacementMagnitude

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1242 · function

```
void UDynamicMaterialModelEditorOnlyData::SetDisplacementMagnitude(float InMagnitude)
```

AST · строки 1242–1252

```
1244 Если (FMath::IsNearlyEqual(DisplacementMagnitude, InMagnitude))
1246   Завершает вызов без значения
1249 Записывает в DisplacementMagnitude значение InMagnitude
1251 Вызывает OnMaterialSettingsChanged()
```

<a id="sym-878574"></a>

## UDynamicMaterialModelEditorOnlyData::OpenMaterialEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1254 · function

```
void UDynamicMaterialModelEditorOnlyData::OpenMaterialEditor() const
```

AST · строки 1254–1263

```
1256 Если (!IsValid(MaterialModel) || !IsValid(MaterialModel->DynamicMaterial))
1258   Завершает вызов без значения
1261 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
1262 Вызывает AssetTools.OpenEditorForAssets({MaterialModel->DynamicMaterial})
```

<a id="sym-878575"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1265 · function

```
TMap<EDMMaterialPropertyType,UDMMaterialProperty * > UDynamicMaterialModelEditorOnlyData::GetMaterialProperties() const
```

AST · строки 1265–1282

```
1267 Объявляет — TMap<EDMMaterialPropertyType, UDMMaterialProperty*> LocalProperties;
1269 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, &LocalProperties](EDMMaterialPropertyType InType) { if (UDMMaterialProperty* Property = GetMaterialProperty(InType)) { LocalProperties.Emplace(InType, Property); } return EDMIterationResult::Continue; } )
1281 Возвращает LocalProperties
```

<a id="sym-878576"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialProperties::__anonb0f656430502

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1271 · function

```
UDynamicMaterialModelEditorOnlyData::GetMaterialProperties::__anonb0f656430502(EDMMaterialPropertyType InType)
```

Лямбда AST · строки 1271–1278

```
1270 Захват лямбды — [this, &LocalProperties]
1272 Если (UDMMaterialProperty* Property = GetMaterialProperty(InType))
1274   Вызывает LocalProperties.Emplace(InType, Property)
1277 Возвращает EDMIterationResult::Continue
```

<a id="sym-878577"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1284 · function

```
UDMMaterialProperty * UDynamicMaterialModelEditorOnlyData::GetMaterialProperty(EDMMaterialPropertyType InMaterialProperty) const
```

AST · строки 1284–1354

```
1286 Выбор ветви — switch (InMaterialProperty)
1288   Ветка EDMMaterialPropertyType::BaseColor
1289     Возвращает BaseColor
1291   Ветка EDMMaterialPropertyType::EmissiveColor
1292     Возвращает EmissiveColor
1294   Ветка EDMMaterialPropertyType::Opacity
1295     Возвращает Opacity
1297   Ветка EDMMaterialPropertyType::OpacityMask
1298     Возвращает OpacityMask
1300   Ветка EDMMaterialPropertyType::Roughness
1301     Возвращает Roughness
1303   Ветка EDMMaterialPropertyType::Specular
1304     Возвращает Specular
1306   Ветка EDMMaterialPropertyType::Metallic
1307     Возвращает Metallic
1309   Ветка EDMMaterialPropertyType::Normal
1310     Возвращает Normal
1312   Ветка EDMMaterialPropertyType::PixelDepthOffset
1313     Возвращает PixelDepthOffset
1315   Ветка EDMMaterialPropertyType::WorldPositionOffset
1316     Возвращает WorldPositionOffset
1318   Ветка EDMMaterialPropertyType::AmbientOcclusion
1319     Возвращает AmbientOcclusion
1321   Ветка EDMMaterialPropertyType::Anisotropy
1322     Возвращает Anisotropy
1324   Ветка EDMMaterialPropertyType::Refraction
1325     Возвращает Refraction
1327   Ветка EDMMaterialPropertyType::Tangent
1328     Возвращает Tangent
1330   Ветка EDMMaterialPropertyType::Displacement
1331     Возвращает Displacement
1333   Ветка EDMMaterialPropertyType::SubsurfaceColor
1334     Возвращает SubsurfaceColor
1336   Ветка EDMMaterialPropertyType::SurfaceThickness
1337     Возвращает SurfaceThickness
1339   Ветка EDMMaterialPropertyType::Custom1
1340     Возвращает Custom1
1342   Ветка EDMMaterialPropertyType::Custom2
1343     Возвращает Custom2
1345   Ветка EDMMaterialPropertyType::Custom3
1346     Возвращает Custom3
1348   Ветка EDMMaterialPropertyType::Custom4
1349     Возвращает Custom4
1351   Ветка default
1352     Возвращает nullptr
```

<a id="sym-878578"></a>

## UDynamicMaterialModelEditorOnlyData::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1356 · function

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::GetSlot(int32 Index) const
```

AST · строки 1356–1364

```
1358 Если (Slots.IsValidIndex(Index))
1360   Возвращает Slots[Index]
1363 Возвращает nullptr
```

<a id="sym-878579"></a>

## UDynamicMaterialModelEditorOnlyData::GetSlotForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1366 · function

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::GetSlotForMaterialProperty(EDMMaterialPropertyType InType) const
```

AST · строки 1366–1374

```
1368 Если (const TObjectPtr<UDMMaterialSlot>* SlotPtr = PropertySlotMap.Find(InType))
1370   Возвращает *SlotPtr
1373 Возвращает nullptr
```

<a id="sym-878580"></a>

## UDynamicMaterialModelEditorOnlyData::GetSlotForEnabledMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1376 · function

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType InType) const
```

AST · строки 1376–1386

```
1378 Объявляет — UDMMaterialProperty* Property = GetMaterialProperty(InType);
1380 Если (!Property || !Property->IsEnabled() || !Property->IsValidForModel(*this))
1382   Возвращает nullptr
1385 Возвращает GetSlotForMaterialProperty(InType)
```

<a id="sym-878581"></a>

## UDynamicMaterialModelEditorOnlyData::AddSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1388 · function

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::AddSlot()
```

AST · строки 1388–1405

```
1390 Объявляет — UDMMaterialSlot* NewSlot = nullptr;
1392 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, &NewSlot](EDMMaterialPropertyType InProperty) { if (GetSlotForMaterialProperty(InProperty)) { return EDMIterationResult::Continue; } NewSlot = AddSlotForMaterialProperty(InProperty); return EDMIterationResult::Break; })
1404 Возвращает NewSlot
```

<a id="sym-878582"></a>

## UDynamicMaterialModelEditorOnlyData::AddSlot::__anonb0f656430602

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1394 · function

```
UDynamicMaterialModelEditorOnlyData::AddSlot::__anonb0f656430602(EDMMaterialPropertyType InProperty)
```

Лямбда AST · строки 1394–1402

```
1393 Захват лямбды — [this, &NewSlot]
1395 Если (GetSlotForMaterialProperty(InProperty))
1397   Возвращает EDMIterationResult::Continue
1400 Записывает в NewSlot значение AddSlotForMaterialProperty(InProperty)
1401 Возвращает EDMIterationResult::Break
```

<a id="sym-878583"></a>

## UDynamicMaterialModelEditorOnlyData::AddSlotForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1407 · function

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::AddSlotForMaterialProperty(EDMMaterialPropertyType InType)
```

AST · строки 1407–1486

```
1409 Если (InType != EDMMaterialPropertyType::EmissiveColor && (Domain == EMaterialDomain::MD_PostProcess || Domain == EMaterialDomain::MD_LightFunction))
1412   Возвращает nullptr
1414 Если (InType == EDMMaterialPropertyType::Opacity || InType == EDMMaterialPropertyType::OpacityMask)
1416   Выбор ветви — switch (BlendMode)
1418     Ветка EBlendMode::BLEND_Translucent
1419     Ветка EBlendMode::BLEND_Additive
1420     Ветка EBlendMode::BLEND_Modulate
1421       Записывает в InType значение EDMMaterialPropertyType::Opacity
1422       Выходит из ближайшего цикла или switch — break;
1424     Ветка EBlendMode::BLEND_Masked
1425       Записывает в InType значение EDMMaterialPropertyType::OpacityMask
1426       Выходит из ближайшего цикла или switch — break;
1428     Ветка EBlendMode::BLEND_Opaque
1429       Возвращает nullptr
1431     Ветка default
1432       Вызывает checkNoEntry()
1433       Выходит из ближайшего цикла или switch — break;
1437 Если (UDMMaterialSlot* ExistingSlot = GetSlotForMaterialProperty(InType))
1439   Возвращает ExistingSlot
1444 Выбор ветви — switch (InType)
1446   Ветка EDMMaterialPropertyType::Opacity
1447     Если (UDMMaterialSlot* ExistingSlot = GetSlotForMaterialProperty(EDMMaterialPropertyType::OpacityMask))
1449       Вызывает SwapSlotMaterialProperty(EDMMaterialPropertyType::OpacityMask, EDMMaterialPropertyType::Opacity)
1450       Возвращает ExistingSlot
1452     Выходит из ближайшего цикла или switch — break;
1454   Ветка EDMMaterialPropertyType::OpacityMask
1455     Если (UDMMaterialSlot* ExistingSlot = GetSlotForMaterialProperty(EDMMaterialPropertyType::Opacity))
1457       Вызывает SwapSlotMaterialProperty(EDMMaterialPropertyType::Opacity, EDMMaterialPropertyType::OpacityMask)
1458       Возвращает ExistingSlot
1460     Выходит из ближайшего цикла или switch — break;
1463 Объявляет — UDMMaterialSlot* NewSlot = NewObject<UDMMaterialSlot>(this, NAME_None, RF_Transactional);
1464 Вызывает check(NewSlot)
1466 Вызывает AssignMaterialPropertyToSlot(InType, NewSlot)
1468 Вызывает NewSlot->SetIndex(Slots.Num())
1469 Вызывает Slots.Add(NewSlot)
1470 Вызывает NewSlot->SetComponentState(EDMComponentLifetimeState::Added)
1472 Вызывает NewSlot->GetOnConnectorsUpdateDelegate().AddUObject(this, &UDynamicMaterialModelEditorOnlyData::OnSlotConnectorsUpdated)
1474 Если (UDMMaterialProperty* Property = GetMaterialProperty(InType))
1476   Вызывает Property->OnSlotAdded(NewSlot)
1479 Вызывает NewSlot->Update(NewSlot, EDMUpdateType::Structure)
1481 Вызывает OnSlotListUpdateDelegate.Broadcast(MaterialModel)
1483 Вызывает RequestMaterialBuild()
1485 Возвращает NewSlot
```

<a id="sym-878584"></a>

## UDynamicMaterialModelEditorOnlyData::RemoveSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1488 · function

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::RemoveSlot(int32 Index)
```

AST · строки 1488–1539

```
1490 Объявляет — UDMMaterialSlot* Slot = GetSlot(Index);
1492 Если (!Slot)
1494   Возвращает nullptr
1497 Если (GUndo)
1499   Вызывает Slot->Modify(/* Always mark dirty */ false)
1502 Перебор — for (EDMMaterialPropertyType MaterialProperty : GetMaterialPropertiesForSlot(Slot))
1504   Вызывает UnassignMaterialProperty(MaterialProperty)
1507 Объявляет — const EDMMaterialPropertyType* Key = PropertySlotMap.FindKey(Slot);
1509 Если (Key)
1511   Вызывает PropertySlotMap.Remove(*Key)
1514 Объявляет — const int32 SlotIndex = Slots.IndexOfByKey(Slot);
1516 Если (SlotIndex != INDEX_NONE)
1518   Вызывает Slots.RemoveAtSwap(SlotIndex)
1520   Если (Slots.IsValidIndex(SlotIndex))
1522     Если (GUndo)
1524       Вызывает Slots[SlotIndex]->Modify(/* Always mark dirty */ false)
1527     Вызывает Slots[SlotIndex]->SetIndex(SlotIndex)
1531 Вызывает Slot->GetOnConnectorsUpdateDelegate().RemoveAll(this)
1532 Вызывает Slot->SetComponentState(EDMComponentLifetimeState::Removed)
1534 Вызывает RequestMaterialBuild()
1536 Вызывает OnSlotListUpdateDelegate.Broadcast(MaterialModel)
1538 Возвращает Slot
```

<a id="sym-878585"></a>

## UDynamicMaterialModelEditorOnlyData::RemoveSlotForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1541 · function

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::RemoveSlotForMaterialProperty(EDMMaterialPropertyType InType)
```

AST · строки 1541–1549

```
1543 Если (const TObjectPtr<UDMMaterialSlot>* SlotPtr = PropertySlotMap.Find(InType))
1545   Возвращает RemoveSlot(Slots.IndexOfByKey(*SlotPtr))
1548 Возвращает nullptr
```

<a id="sym-878586"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialPropertiesForSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1551 · function

```
TArray<EDMMaterialPropertyType> UDynamicMaterialModelEditorOnlyData::GetMaterialPropertiesForSlot(const UDMMaterialSlot * InSlot) const
```

AST · строки 1551–1564

```
1553 Объявляет — TArray<EDMMaterialPropertyType> OutProperties;
1555 Перебор — for (const TPair<EDMMaterialPropertyType, TObjectPtr<UDMMaterialSlot>>& Pair : PropertySlotMap)
1557   Если (Pair.Value == InSlot)
1559     Вызывает OutProperties.Add(Pair.Key)
1563 Возвращает OutProperties
```

<a id="sym-878587"></a>

## UDynamicMaterialModelEditorOnlyData::AssignMaterialPropertyToSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1566 · function

```
void UDynamicMaterialModelEditorOnlyData::AssignMaterialPropertyToSlot(EDMMaterialPropertyType InProperty,UDMMaterialSlot * InSlot)
```

AST · строки 1566–1582

```
1568 Если (!InSlot)
1570   Вызывает UnassignMaterialProperty(InProperty)
1571   Завершает вызов без значения
1574 Объявляет — UDMMaterialProperty* Property = GetMaterialProperty(InProperty);
1575 Вызывает check(Property)
1577 Записывает в PropertySlotMap.FindOrAdd(InProperty) значение InSlot
1578 Вызывает Property->ResetInputConnectionMap()
1579 Вызывает InSlot->OnPropertiesUpdated()
1581 Вызывает RequestMaterialBuild()
```

<a id="sym-878588"></a>

## UDynamicMaterialModelEditorOnlyData::UnassignMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1584 · function

```
void UDynamicMaterialModelEditorOnlyData::UnassignMaterialProperty(EDMMaterialPropertyType InProperty)
```

AST · строки 1584–1597

```
1586 Объявляет — TObjectPtr<UDMMaterialSlot>* SlotPtr = PropertySlotMap.Find(InProperty);
1588 Если (!SlotPtr)
1590   Завершает вызов без значения
1593 Вызывает PropertySlotMap.Remove(InProperty)
1594 Вызывает (*SlotPtr)->OnPropertiesUpdated()
1596 Вызывает RequestMaterialBuild()
```

<a id="sym-878589"></a>

## UDynamicMaterialModelEditorOnlyData::HasBuildBeenRequested

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1599 · function

```
bool UDynamicMaterialModelEditorOnlyData::HasBuildBeenRequested() const
```

AST · строки 1599–1602

```
1601 Возвращает bBuildRequested
```

<a id="sym-878590"></a>

## UDynamicMaterialModelEditorOnlyData::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1604 · function

```
void UDynamicMaterialModelEditorOnlyData::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,class FEditPropertyChain * InPropertyThatChanged)
```

Передаёт управление RequestMaterialBuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1604–1607

```
1606 Вызывает RequestMaterialBuild()
```

<a id="sym-878591"></a>

## UDynamicMaterialModelEditorOnlyData::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1609 · function

```
void UDynamicMaterialModelEditorOnlyData::PostLoad()
```

AST · строки 1609–1630

```
1611 Вызывает Super::PostLoad()
1614 Если (IsValid(MaterialModel))
1616   Если (UMaterial* Material = MaterialModel->GetGeneratedMaterial())
1618     Если (Material->GetOuter() != MaterialModel)
1620       Вызывает Material->Rename(nullptr, MaterialModel, UE::DynamicMaterial::RenameFlags)
1625 Вызывает SetFlags(RF_Transactional)
1627 Вызывает AssignPropertyAlphaValues()
1629 Вызывает ReinitComponents()
```

<a id="sym-878592"></a>

## UDynamicMaterialModelEditorOnlyData::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1632 · function

```
void UDynamicMaterialModelEditorOnlyData::PostEditUndo()
```

AST · строки 1632–1637

```
1634 Вызывает Super::PostEditUndo()
1636 Вызывает RequestMaterialBuild()
```

<a id="sym-878593"></a>

## UDynamicMaterialModelEditorOnlyData::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1639 · function

```
void UDynamicMaterialModelEditorOnlyData::PostEditImport()
```

AST · строки 1639–1646

```
1641 Вызывает Super::PostEditImport()
1643 Вызывает PostEditorDuplicate()
1644 Вызывает ReinitComponents()
1645 Вызывает RequestMaterialBuild()
```

<a id="sym-878594"></a>

## UDynamicMaterialModelEditorOnlyData::PostDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1648 · function

```
void UDynamicMaterialModelEditorOnlyData::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 1648–1663

```
1650 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
1652 Если (!bInDuplicateForPIE)
1654   Вызывает PostEditorDuplicate()
1655   Вызывает ReinitComponents()
1657   Вызывает RequestMaterialBuild( bInDuplicateForPIE ? EDMBuildRequestType::Immediate : EDMBuildRequestType::Async )
```

<a id="sym-878595"></a>

## UDynamicMaterialModelEditorOnlyData::PostEditChangeChainProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1665 · function

```
void UDynamicMaterialModelEditorOnlyData::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 1665–1698

```
1667 Вызывает UObject::PostEditChangeChainProperty(InPropertyChangedEvent)
1669 Объявляет — const FName Property = InPropertyChangedEvent.GetMemberPropertyName();
1671 Если (Property == GET_MEMBER_NAME_CHECKED(ThisClass, Domain))
1673   Вызывает OnDomainChanged()
1675 Иначе
1675   Если (Property == GET_MEMBER_NAME_CHECKED(ThisClass, BlendMode))
1677     Вызывает OnBlendModeChanged()
1679   Иначе
1679     Если (Property == GET_MEMBER_NAME_CHECKED(ThisClass, ShadingModel))
1681       Вызывает OnShadingModelChanged()
1683     Иначе
1683       Если (Property == GET_MEMBER_NAME_CHECKED(ThisClass, UsageFlags) || Property == GET_MEMBER_NAME_CHECKED(ThisClass, GeneralFlags) || Property == GET_MEMBER_NAME_CHECKED(ThisClass, LightingFlags) || Property == GET_MEMBER_NAME_CHECKED(ThisClass, TranslucencyFlags) || Property == GET_MEMBER_NAME_CHECKED(ThisClass, MotionFlags) || Property == GET_MEMBER_NAME_CHECKED(ThisClass, ForwardRendererFlags))
1690         Вызывает OnMaterialFlagChanged()
1692       Иначе
1692         Если (Property == GET_MEMBER_NAME_CHECKED(ThisClass, OpacityMaskClipValue) || Property == GET_MEMBER_NAME_CHECKED(ThisClass, DisplacementCenter) || Property == GET_MEMBER_NAME_CHECKED(ThisClass, DisplacementMagnitude))
1696           Вызывает OnMaterialSettingsChanged()
```

<a id="sym-878596"></a>

## UDynamicMaterialModelEditorOnlyData::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1700 · function

```
void UDynamicMaterialModelEditorOnlyData::Serialize(FArchive & InAr)
```

AST · строки 1700–1717

```
1702 Вызывает InAr.UsingCustomVersion(FDynamicMaterialModelEditorOnlyDataVersion::GUID)
1704 Вызывает Super::Serialize(InAr)
1706 Если (!InAr.IsLoading())
1708   Завершает вызов без значения
1711 Объявляет — int32 EODVersion = InAr.CustomVer(FDynamicMaterialModelEditorOnlyDataVersion::GUID);
1713 Если (EODVersion < FDynamicMaterialModelEditorOnlyDataVersion::FlagsAdded)
1715   Вызывает ConvertDeprecatedVarsToFlags()
```

<a id="sym-878597"></a>

## UDynamicMaterialModelEditorOnlyData::OnValueUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1719 · function

```
void UDynamicMaterialModelEditorOnlyData::OnValueUpdated(UDMMaterialValue * InValue,EDMUpdateType InUpdateType)
```

AST · строки 1719–1734

```
1721 Вызывает check(InValue)
1725 Если (MaterialModel)
1727   Объявляет — const bool bMaterialInDifferentPackage = MaterialModel->DynamicMaterial ? MaterialModel->DynamicMaterial->GetPackage() != GetPackage() : true;
1729   Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure) || bMaterialInDifferentPackage)
1731     Вызывает RequestMaterialBuild()
```

<a id="sym-878598"></a>

## UDynamicMaterialModelEditorOnlyData::OnTextureUVUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1736 · function

```
void UDynamicMaterialModelEditorOnlyData::OnTextureUVUpdated(UDMTextureUV * InTextureUV)
```

AST · строки 1736–1746

```
1738 Вызывает check(InTextureUV)
1742 Если (MaterialModel->DynamicMaterial && MaterialModel->DynamicMaterial->GetPackage() != GetPackage())
1744   Вызывает RequestMaterialBuild()
```

<a id="sym-878599"></a>

## UDynamicMaterialModelEditorOnlyData::SaveEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1748 · function

```
void UDynamicMaterialModelEditorOnlyData::SaveEditor()
```

AST · строки 1748–1759

```
1750 Вызывает UEditorLoadingAndSavingUtils::SavePackages({GetPackage()}, false)
1752 Если (IsValid(MaterialModel) && IsValid(MaterialModel->DynamicMaterial))
1754   Если (MaterialModel->DynamicMaterial->GetPackage() != GetPackage())
1756     Вызывает UEditorLoadingAndSavingUtils::SavePackages({MaterialModel->DynamicMaterial->GetPackage()}, false)
```

<a id="sym-878600"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialAssetPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1761 · function

```
FString UDynamicMaterialModelEditorOnlyData::GetMaterialAssetPath() const
```

AST · строки 1761–1764

```
1763 Возвращает FPaths::GetPath(GetPackage()->GetPathName())
```

<a id="sym-878601"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialAssetName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1766 · function

```
FString UDynamicMaterialModelEditorOnlyData::GetMaterialAssetName() const
```

AST · строки 1766–1769

```
1768 Возвращает GetName() + "_Mat"
```

<a id="sym-878602"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialPackageName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1771 · function

```
FString UDynamicMaterialModelEditorOnlyData::GetMaterialPackageName(const FString & InMaterialBaseName) const
```

AST · строки 1771–1774

```
1773 Возвращает GetPackage()->GetName() + "_Mat"
```

<a id="sym-878603"></a>

## UDynamicMaterialModelEditorOnlyData::OnSlotConnectorsUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1776 · function

```
void UDynamicMaterialModelEditorOnlyData::OnSlotConnectorsUpdated(UDMMaterialSlot * InSlot)
```

AST · строки 1776–1791

```
1778 Вызывает check(InSlot)
1780 Вызывает RequestMaterialBuild()
1782 Объявляет — TArray<EDMMaterialPropertyType> SlotProperties = GetMaterialPropertiesForSlot(InSlot);
1784 Перебор — for (EDMMaterialPropertyType SlotProperty : SlotProperties)
1786   Если (UDMMaterialProperty* Property = GetMaterialProperty(SlotProperty))
1788     Вызывает Property->ResetInputConnectionMap()
```

<a id="sym-878604"></a>

## UDynamicMaterialModelEditorOnlyData::ReinitComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1793 · function

```
void UDynamicMaterialModelEditorOnlyData::ReinitComponents()
```

AST · строки 1793–1807

```
1795 Цикл — for (int32 SlotIdx = 0; SlotIdx < Slots.Num(); ++SlotIdx)
1797   Если (IsValid(Slots[SlotIdx]))
1799     Вызывает Slots[SlotIdx]->GetOnConnectorsUpdateDelegate().AddUObject(this, &UDynamicMaterialModelEditorOnlyData::OnSlotConnectorsUpdated)
1801   Иначе
1803     Вызывает Slots.RemoveAt(SlotIdx)
1804     Операция — --SlotIdx
```

<a id="sym-878605"></a>

## UDynamicMaterialModelEditorOnlyData::ConvertDeprecatedVarsToFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1809 · function

```
void UDynamicMaterialModelEditorOnlyData::ConvertDeprecatedVarsToFlags()
```

AST с фрагментами · строки 1809–1839

```
1811 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1818 Если (bTwoSided_DEPRECATED)
1820   Обновляет GeneralFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsGeneral::TwoSided)
1823 Если (bHasPixelAnimation_DEPRECATED)
1825   Обновляет MotionFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsMotion::PixelAnimation)
1828 Если (bOutputTranslucentVelocityEnabled_DEPRECATED)
1830   Обновляет MotionFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsMotion::OutputTranslucentVelocity)
1833 Если (bResponsiveAAEnabled_DEPRECATED)
1835   Обновляет MotionFlags операцией |= с static_cast<uint8>(EDMMaterialFlagsMotion::ResponsiveAA)
1838 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-878606"></a>

## UDynamicMaterialModelEditorOnlyData::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1841 · function

```
void UDynamicMaterialModelEditorOnlyData::PostEditorDuplicate()
```

AST · строки 1841–1896

```
1843 Если (GUndo)
1845   Вызывает Modify()
1848 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this](EDMMaterialPropertyType InType) { if (UDMMaterialProperty* Property = GetMaterialProperty(InType)) { if (GUndo) { Property->Modify(); } Property->PostEditorDuplicate(MaterialModel, nullptr); } return EDMIterationResult::Continue; } )
1865 Перебор — for (UDMMaterialSlot* Slot : Slots)
1867   Если (GUndo)
1869     Вызывает Slot->Modify()
1872   Вызывает Slot->PostEditorDuplicate(MaterialModel, nullptr)
1875 Вызывает PropertySlotMap.Empty()
1877 Перебор — for (UDMMaterialSlot* Slot : Slots)
1879   Объявляет — const TArray<TObjectPtr<UDMMaterialLayerObject>>& SlotLayers = Slot->GetLayers();
1881   Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& Layer : SlotLayers)
1883     Объявляет — EDMMaterialPropertyType Property = Layer->GetMaterialProperty();
1884     Объявляет — TObjectPtr<UDMMaterialSlot>* SlotPtr = PropertySlotMap.Find(Property);
1886     Если (!SlotPtr)
1888       Вызывает PropertySlotMap.Emplace(Property, Slot)
1890     Иначе
1892       Вызывает check(*SlotPtr == Slot)
```

<a id="sym-878607"></a>

## UDynamicMaterialModelEditorOnlyData::PostEditorDuplicate::__anonb0f656430702

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyData.cpp, строка 1850 · function

```
UDynamicMaterialModelEditorOnlyData::PostEditorDuplicate::__anonb0f656430702(EDMMaterialPropertyType InType)
```

Лямбда AST · строки 1850–1862

```
1849 Захват лямбды — [this]
1851 Если (UDMMaterialProperty* Property = GetMaterialProperty(InType))
1853   Если (GUndo)
1855     Вызывает Property->Modify()
1858   Вызывает Property->PostEditorDuplicate(MaterialModel, nullptr)
1861 Возвращает EDMIterationResult::Continue
```

<a id="sym-878608"></a>

## FDynamicMaterialModelEditorOnlyDataVersion::FDynamicMaterialModelEditorOnlyDataVersion

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelEditorOnlyDataVersion.h, строка 11 · prototype

```
FDynamicMaterialModelEditorOnlyDataVersion::FDynamicMaterialModelEditorOnlyDataVersion()
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-878609"></a>

## UDynamicMaterialModelFactory::UDynamicMaterialModelFactory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelFactory.h, строка 18 · prototype

```
UDynamicMaterialModelFactory::UDynamicMaterialModelFactory()
```

[Разбор связанной реализации](symbols-0879.md#sym-878495)

<a id="sym-878610"></a>

## UDynamicMaterialModelFactory::FactoryCreateNew

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelFactory.h, строка 20 · prototype

```
UObject * UDynamicMaterialModelFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0879.md#sym-878496)

<a id="sym-878611"></a>

## UDynamicMaterialModelFactory::GetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelFactory.h, строка 22 · prototype

```
FText UDynamicMaterialModelFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878497)

<a id="sym-878612"></a>

## UDynamicMaterialModelFactory::GetToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Model/DynamicMaterialModelFactory.h, строка 23 · prototype

```
FText UDynamicMaterialModelFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878498)

<a id="sym-878613"></a>

## FDMLayerEffectsDragDropOperation::FDMLayerEffectsDragDropOperation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.cpp, строка 13 · function

```
FDMLayerEffectsDragDropOperation::FDMLayerEffectsDragDropOperation(const TSharedRef<SDMMaterialSlotLayerEffectItem> & InLayerItemWidget,const bool bInShouldDuplicate)
```

AST · строки 13–30

```
14 Инициализирует — : LayerItemWidgetWeak(InLayerItemWidget), bShouldDuplicate(bInShouldDuplicate)
16 Если (!FSlateApplication::IsInitialized())
18   Завершает вызов без значения
21 Записывает в WidgetRenderer значение MakeShared<FWidgetRenderer>(true)
23 Объявляет — const FVector2D DrawSize = InLayerItemWidget->GetTickSpaceGeometry().GetLocalSize();
24 Записывает в TextureRenderTarget значение TStrongObjectPtr<UTextureRenderTarget2D>(WidgetRenderer->DrawWidget(InLayerItemWidget, DrawSize))
26 Вызывает WidgetTextureBrush.SetImageSize(DrawSize)
27 Вызывает WidgetTextureBrush.SetResourceObject(TextureRenderTarget.Get())
29 Вызывает Construct()
```

<a id="sym-878614"></a>

## FDMLayerEffectsDragDropOperation::GetMaterialEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.cpp, строка 32 · function

```
UDMMaterialEffect * FDMLayerEffectsDragDropOperation::GetMaterialEffect() const
```

AST · строки 32–40

```
34 Если (TSharedPtr<SDMMaterialSlotLayerEffectItem> LayerItemWidget = GetLayerItemWidget())
36   Возвращает LayerItemWidget->GetMaterialEffect()
39 Возвращает nullptr
```

<a id="sym-878615"></a>

## FDMLayerEffectsDragDropOperation::GetDefaultDecorator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.cpp, строка 42 · function

```
TSharedPtr<SWidget> FDMLayerEffectsDragDropOperation::GetDefaultDecorator() const
```

AST · строки 42–63

```
44 Объявляет — static const FLinearColor InvalidLocationColor = FLinearColor(1.0f, 0.0f, 0.0f, 0.5f);
46 Возвращает SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(&WidgetTextureBrush) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SColorBlock) .Color(InvalidLocationColor) .Visibility_Raw(this, &FDMLayerEffectsDragDropOperation::GetInvalidDropVisibility) ]
```

<a id="sym-878616"></a>

## FDMLayerEffectsDragDropOperation::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.cpp, строка 65 · function

```
FCursorReply FDMLayerEffectsDragDropOperation::OnCursorQuery()
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::GrabHandClosed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
```

<a id="sym-878617"></a>

## FDMLayerEffectsDragDropOperation::GetInvalidDropVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.cpp, строка 70 · function

```
EVisibility FDMLayerEffectsDragDropOperation::GetInvalidDropVisibility() const
```

Выбирает возвращаемое выражение по условию bValidDropLocation. При истинном условии вычисляется EVisibility::Hidden, при ложном — EVisibility::SelfHitTestInvisible.

AST · строки 70–73

```
72 Возвращает bValidDropLocation ? EVisibility::Hidden : EVisibility::SelfHitTestInvisible
```

<a id="sym-878618"></a>

## FDMLayerEffectsDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 22 · prototype

```
FDMLayerEffectsDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FDMLayerEffectsDragDropOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-878619"></a>

## FDMLayerEffectsDragDropOperation::IsValidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 26 · function

```
bool FDMLayerEffectsDragDropOperation::IsValidDropLocation()
```

AST · строки 26–26

```
26 Возвращает bValidDropLocation
```

<a id="sym-878620"></a>

## FDMLayerEffectsDragDropOperation::SetValidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 27 · function

```
void FDMLayerEffectsDragDropOperation::SetValidDropLocation(const bool bIsValid)
```

Выполняет присваивание bValidDropLocation из bIsValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в bValidDropLocation значение bIsValid
```

<a id="sym-878621"></a>

## FDMLayerEffectsDragDropOperation::SetToValidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 28 · function

```
void FDMLayerEffectsDragDropOperation::SetToValidDropLocation()
```

Выполняет присваивание bValidDropLocation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bValidDropLocation значение true
```

<a id="sym-878622"></a>

## FDMLayerEffectsDragDropOperation::SetToInvalidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 29 · function

```
void FDMLayerEffectsDragDropOperation::SetToInvalidDropLocation()
```

Выполняет присваивание bValidDropLocation из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в bValidDropLocation значение false
```

<a id="sym-878623"></a>

## FDMLayerEffectsDragDropOperation::GetLayerItemWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 31 · function

```
TSharedPtr<SDMMaterialSlotLayerEffectItem> FDMLayerEffectsDragDropOperation::GetLayerItemWidget() const
```

Возвращает результат LayerItemWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает LayerItemWidgetWeak.Pin()
```

<a id="sym-878624"></a>

## FDMLayerEffectsDragDropOperation::GetMaterialEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 33 · prototype

```
UDMMaterialEffect * FDMLayerEffectsDragDropOperation::GetMaterialEffect() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878614)

<a id="sym-878625"></a>

## FDMLayerEffectsDragDropOperation::GetDefaultDecorator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 36 · prototype

```
TSharedPtr<SWidget> FDMLayerEffectsDragDropOperation::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878615)

Комментарий исходника

```
~ Begin FDragDropOperation
```

<a id="sym-878626"></a>

## FDMLayerEffectsDragDropOperation::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 37 · prototype

```
FCursorReply FDMLayerEffectsDragDropOperation::OnCursorQuery()
```

[Разбор связанной реализации](symbols-0879.md#sym-878616)

<a id="sym-878627"></a>

## FDMLayerEffectsDragDropOperation::GetInvalidDropVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMLayerEffectsDragDropOperation.h, строка 51 · prototype

```
EVisibility FDMLayerEffectsDragDropOperation::GetInvalidDropVisibility() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878617)

<a id="sym-878628"></a>

## FDMSlotLayerDragDropOperation::FDMSlotLayerDragDropOperation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.cpp, строка 13 · function

```
FDMSlotLayerDragDropOperation::FDMSlotLayerDragDropOperation(const TSharedRef<SDMMaterialSlotLayerItem> & InLayerItemWidget,const bool bInShouldDuplicate)
```

AST · строки 13–31

```
14 Инициализирует — : LayerItemWidgetWeak(InLayerItemWidget), bShouldDuplicate(bInShouldDuplicate)
16 Если (!FSlateApplication::IsInitialized())
18   Завершает вызов без значения
21 Записывает в WidgetRenderer значение MakeShared<FWidgetRenderer>(true)
23 Объявляет — const FVector2D DrawSize = InLayerItemWidget->GetTickSpaceGeometry().GetLocalSize();
24 Записывает в TextureRenderTarget значение TStrongObjectPtr<UTextureRenderTarget2D>(WidgetRenderer->DrawWidget(InLayerItemWidget, DrawSize))
26 Вызывает WidgetTextureBrush.SetImageSize(DrawSize)
27 Вызывает WidgetTextureBrush.SetResourceObject(TextureRenderTarget.Get())
29 Записывает в bCreateNewWindow значение false
30 Вызывает Construct()
```

<a id="sym-878629"></a>

## FDMSlotLayerDragDropOperation::GetDefaultDecorator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.cpp, строка 33 · function

```
TSharedPtr<SWidget> FDMSlotLayerDragDropOperation::GetDefaultDecorator() const
```

AST · строки 33–55

```
35 Объявляет — static const FLinearColor InvalidLocationColor = FLinearColor(1.0f, 0.0f, 0.0f, 0.05f);
37 Возвращает SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.1f)) .Image(&WidgetTextureBrush) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SColorBlock) .Color(InvalidLocationColor) .Visibility_Raw(this, &FDMSlotLayerDragDropOperation::GetInvalidDropVisibility) ]
```

<a id="sym-878630"></a>

## FDMSlotLayerDragDropOperation::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.cpp, строка 57 · function

```
FCursorReply FDMSlotLayerDragDropOperation::OnCursorQuery()
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::GrabHandClosed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
```

<a id="sym-878631"></a>

## FDMSlotLayerDragDropOperation::GetInvalidDropVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.cpp, строка 62 · function

```
EVisibility FDMSlotLayerDragDropOperation::GetInvalidDropVisibility() const
```

Выбирает возвращаемое выражение по условию bValidDropLocation. При истинном условии вычисляется EVisibility::Hidden, при ложном — EVisibility::SelfHitTestInvisible.

AST · строки 62–65

```
64 Возвращает bValidDropLocation ? EVisibility::Hidden : EVisibility::SelfHitTestInvisible
```

<a id="sym-878632"></a>

## FDMSlotLayerDragDropOperation::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.cpp, строка 67 · function

```
UDMMaterialLayerObject * FDMSlotLayerDragDropOperation::GetLayer() const
```

AST · строки 67–75

```
69 Если (TSharedPtr<SDMMaterialSlotLayerItem> LayerItemWidget = LayerItemWidgetWeak.Pin())
71   Возвращает LayerItemWidget->GetLayer()
74 Возвращает nullptr
```

<a id="sym-878633"></a>

## FDMSlotLayerDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 23 · prototype

```
FDMSlotLayerDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FDMSlotLayerDragDropOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-878634"></a>

## FDMSlotLayerDragDropOperation::GetLayerItemWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 27 · function

```
TSharedPtr<SDMMaterialSlotLayerItem> FDMSlotLayerDragDropOperation::GetLayerItemWidget() const
```

Возвращает результат LayerItemWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает LayerItemWidgetWeak.Pin()
```

<a id="sym-878635"></a>

## FDMSlotLayerDragDropOperation::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 28 · prototype

```
UDMMaterialLayerObject * FDMSlotLayerDragDropOperation::GetLayer() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878632)

<a id="sym-878636"></a>

## FDMSlotLayerDragDropOperation::IsValidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 30 · function

```
bool FDMSlotLayerDragDropOperation::IsValidDropLocation()
```

AST · строки 30–30

```
30 Возвращает bValidDropLocation
```

<a id="sym-878637"></a>

## FDMSlotLayerDragDropOperation::SetValidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 31 · function

```
void FDMSlotLayerDragDropOperation::SetValidDropLocation(const bool bIsValid)
```

Выполняет присваивание bValidDropLocation из bIsValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bValidDropLocation значение bIsValid
```

<a id="sym-878638"></a>

## FDMSlotLayerDragDropOperation::SetToValidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 32 · function

```
void FDMSlotLayerDragDropOperation::SetToValidDropLocation()
```

Выполняет присваивание bValidDropLocation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bValidDropLocation значение true
```

<a id="sym-878639"></a>

## FDMSlotLayerDragDropOperation::SetToInvalidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 33 · function

```
void FDMSlotLayerDragDropOperation::SetToInvalidDropLocation()
```

Выполняет присваивание bValidDropLocation из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в bValidDropLocation значение false
```

<a id="sym-878640"></a>

## FDMSlotLayerDragDropOperation::GetDefaultDecorator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 36 · prototype

```
TSharedPtr<SWidget> FDMSlotLayerDragDropOperation::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878629)

Комментарий исходника

```
~ Begin FDragDropOperation
```

<a id="sym-878641"></a>

## FDMSlotLayerDragDropOperation::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 37 · prototype

```
FCursorReply FDMSlotLayerDragDropOperation::OnCursorQuery()
```

[Разбор связанной реализации](symbols-0879.md#sym-878630)

<a id="sym-878642"></a>

## FDMSlotLayerDragDropOperation::GetInvalidDropVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMSlotLayerDragDropOperation.h, строка 51 · prototype

```
EVisibility FDMSlotLayerDragDropOperation::GetInvalidDropVisibility() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878631)

<a id="sym-878643"></a>

## FDMStageDragDropOperation::FDMStageDragDropOperation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.cpp, строка 10 · function

```
FDMStageDragDropOperation::FDMStageDragDropOperation(const TSharedRef<SDMMaterialStage> & InStageWidget)
```

AST · строки 10–14

```
11 Инициализирует — : StageWidgetWeak(InStageWidget)
13 Вызывает Construct()
```

<a id="sym-878644"></a>

## FDMStageDragDropOperation::GetDefaultDecorator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.cpp, строка 16 · function

```
TSharedPtr<SWidget> FDMStageDragDropOperation::GetDefaultDecorator() const
```

AST · строки 16–45

```
18 Объявляет — static const FLinearColor InvalidLocationColor = FLinearColor(1.0f, 0.0f, 0.0f, 0.5f);
20 Объявляет — TSharedPtr<SDMMaterialStage> StageWidget = StageWidgetWeak.Pin();
21 Вызывает check(StageWidget.IsValid())
23 Объявляет — TSharedPtr<SDMMaterialSlotLayerItem> SlotEditorWidget = StageWidget->GetSlotLayerView();
24 Вызывает check(SlotEditorWidget.IsValid())
26 Объявляет — UDMMaterialStage* const Stage = StageWidget->GetStage();
27 Вызывает check(Stage)
29 Возвращает SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SDMMaterialStage, SlotEditorWidget.ToSharedRef(), Stage) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SColorBlock) .Color(InvalidLocationColor) .Visibility_Raw(this, &FDMStageDragDropOperation::GetInvalidDropVisibility) ]
```

<a id="sym-878645"></a>

## FDMStageDragDropOperation::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.cpp, строка 47 · function

```
FCursorReply FDMStageDragDropOperation::OnCursorQuery()
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::GrabHandClosed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
```

<a id="sym-878646"></a>

## FDMStageDragDropOperation::GetInvalidDropVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.cpp, строка 52 · function

```
EVisibility FDMStageDragDropOperation::GetInvalidDropVisibility() const
```

Выбирает возвращаемое выражение по условию bValidDropLocation. При истинном условии вычисляется EVisibility::Hidden, при ложном — EVisibility::SelfHitTestInvisible.

AST · строки 52–55

```
54 Возвращает bValidDropLocation ? EVisibility::Hidden : EVisibility::SelfHitTestInvisible
```

<a id="sym-878647"></a>

## FDMStageDragDropOperation::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.cpp, строка 57 · function

```
UDMMaterialStage * FDMStageDragDropOperation::GetStage() const
```

AST · строки 57–65

```
59 Если (TSharedPtr<SDMMaterialStage> StageWidget = StageWidgetWeak.Pin())
61   Возвращает StageWidget->GetStage()
64 Возвращает nullptr
```

<a id="sym-878648"></a>

## FDMStageDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 16 · prototype

```
FDMStageDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FDMStageDragDropOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-878649"></a>

## FDMStageDragDropOperation::GetStageWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 20 · function

```
TSharedPtr<SDMMaterialStage> FDMStageDragDropOperation::GetStageWidget() const
```

Возвращает результат StageWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает StageWidgetWeak.Pin()
```

<a id="sym-878650"></a>

## FDMStageDragDropOperation::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 21 · prototype

```
UDMMaterialStage * FDMStageDragDropOperation::GetStage() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878647)

<a id="sym-878651"></a>

## FDMStageDragDropOperation::IsValidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 23 · function

```
bool FDMStageDragDropOperation::IsValidDropLocation()
```

AST · строки 23–23

```
23 Возвращает bValidDropLocation
```

<a id="sym-878652"></a>

## FDMStageDragDropOperation::SetValidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 24 · function

```
void FDMStageDragDropOperation::SetValidDropLocation(const bool bIsValid)
```

Выполняет присваивание bValidDropLocation из bIsValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в bValidDropLocation значение bIsValid
```

<a id="sym-878653"></a>

## FDMStageDragDropOperation::SetToValidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 25 · function

```
void FDMStageDragDropOperation::SetToValidDropLocation()
```

Выполняет присваивание bValidDropLocation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в bValidDropLocation значение true
```

<a id="sym-878654"></a>

## FDMStageDragDropOperation::SetToInvalidDropLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 26 · function

```
void FDMStageDragDropOperation::SetToInvalidDropLocation()
```

Выполняет присваивание bValidDropLocation из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в bValidDropLocation значение false
```

<a id="sym-878655"></a>

## FDMStageDragDropOperation::GetDefaultDecorator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 29 · prototype

```
TSharedPtr<SWidget> FDMStageDragDropOperation::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878644)

Комментарий исходника

```
~ Begin FDragDropOperation
```

<a id="sym-878656"></a>

## FDMStageDragDropOperation::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 30 · prototype

```
FCursorReply FDMStageDragDropOperation::OnCursorQuery()
```

[Разбор связанной реализации](symbols-0879.md#sym-878645)

<a id="sym-878657"></a>

## FDMStageDragDropOperation::GetInvalidDropVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/DragDrop/DMStageDragDropOperation.h, строка 38 · prototype

```
EVisibility FDMStageDragDropOperation::GetInvalidDropVisibility() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878646)

<a id="sym-878658"></a>

## UDMMaterialSlotLayerAddEffectContext::SetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectContext.h, строка 23 · function

```
void UDMMaterialSlotLayerAddEffectContext::SetEditorWidget(const TSharedPtr<SDMMaterialEditor> & InEditor)
```

Выполняет присваивание EditorWidgetWeak из InEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в EditorWidgetWeak значение InEditor
```

<a id="sym-878659"></a>

## UDMMaterialSlotLayerAddEffectContext::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectContext.h, строка 25 · function

```
TSharedPtr<SDMMaterialEditor> UDMMaterialSlotLayerAddEffectContext::GetEditorWidget() const
```

Возвращает результат EditorWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает EditorWidgetWeak.Pin()
```

<a id="sym-878660"></a>

## UDMMaterialSlotLayerAddEffectContext::SetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectContext.h, строка 27 · function

```
void UDMMaterialSlotLayerAddEffectContext::SetLayer(UDMMaterialLayerObject * InLayer)
```

Выполняет присваивание LayerWeak из InLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в LayerWeak значение InLayer
```

<a id="sym-878661"></a>

## UDMMaterialSlotLayerAddEffectContext::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectContext.h, строка 29 · function

```
UDMMaterialLayerObject * UDMMaterialSlotLayerAddEffectContext::GetLayer() const
```

Возвращает результат LayerWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает LayerWeak.Get()
```

<a id="sym-878662"></a>

## FDMMaterialSlotLayerAddEffectMenus::OpenAddEffectMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 34 · function

```
TSharedRef<SWidget> FDMMaterialSlotLayerAddEffectMenus::OpenAddEffectMenu(const TSharedPtr<SDMMaterialEditor> & InEditor,UDMMaterialLayerObject * InLayer)
```

AST · строки 34–45

```
36 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
38 Вызывает RegisterAddEffectMenu()
40 Объявляет — UDMMaterialSlotLayerAddEffectContext* ContextObject = NewObject<UDMMaterialSlotLayerAddEffectContext>();
41 Вызывает ContextObject->SetEditorWidget(InEditor)
42 Вызывает ContextObject->SetLayer(InLayer)
44 Возвращает UToolMenus::Get()->GenerateWidget(AddEffectMenuName, FToolMenuContext(ContextObject))
```

<a id="sym-878663"></a>

## FDMMaterialSlotLayerAddEffectMenus::AddEffectSubMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 47 · function

```
void FDMMaterialSlotLayerAddEffectMenus::AddEffectSubMenu(UToolMenu * InMenu,UDMMaterialLayerObject * InLayer)
```

AST · строки 47–67

```
49 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
51 Если (InMenu->ContainsSection(AddEffectMenuSection))
53   Завершает вызов без значения
56 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection( AddEffectMenuSection, LOCTEXT("Effects", "Effects") );
61 Вызывает NewSection.AddSubMenu( NAME_None, LOCTEXT("AddEffect", "Add Effect"), FText::GetEmpty(), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic(&GenerateAddEffectMenu)) )
```

<a id="sym-878664"></a>

## FDMMaterialSlotLayerAddEffectMenus::CanAddEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 69 · function

```
bool FDMMaterialSlotLayerAddEffectMenus::CanAddEffect(const FToolMenuContext & InContext,TSoftObjectPtr<UMaterialFunctionInterface> InMaterialFunctionPtr)
```

AST · строки 69–113

```
71 Объявляет — UDMMaterialLayerObject* Layer = nullptr;
73 Если (UDMMenuContext* MenuContext = InContext.FindContext<UDMMenuContext>())
75   Записывает в Layer значение MenuContext->GetLayer()
77 Иначе
77   Если (UDMMaterialSlotLayerAddEffectContext* SlotContext = InContext.FindContext<UDMMaterialSlotLayerAddEffectContext>())
79     Записывает в Layer значение SlotContext->GetLayer()
82 Если (!Layer || !IsValid(Layer))
84   Возвращает false
87 Объявляет — UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack();
89 Если (!EffectStack)
91   Возвращает false
94 Объявляет — UMaterialFunctionInterface* MaterialFunction = InMaterialFunctionPtr.LoadSynchronous();
96 Если (!MaterialFunction)
98   Возвращает false
101 Перебор — for (UDMMaterialEffect* Effect : EffectStack->GetEffects())
103   Если (UDMMaterialEffectFunction* EffectFunction = Cast<UDMMaterialEffectFunction>(Effect))
105     Если (EffectFunction->GetMaterialFunction() == MaterialFunction)
107       Возвращает false
112 Возвращает true
```

<a id="sym-878665"></a>

## FDMMaterialSlotLayerAddEffectMenus::AddEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 115 · function

```
void FDMMaterialSlotLayerAddEffectMenus::AddEffect(const FToolMenuContext & InContext,TSoftObjectPtr<UMaterialFunctionInterface> InMaterialFunctionPtr)
```

AST · строки 115–186

```
117 Объявляет — UDMMaterialLayerObject* Layer = nullptr;
118 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget;
120 Если (UDMMenuContext* MenuContext = InContext.FindContext<UDMMenuContext>())
122   Записывает в Layer значение MenuContext->GetLayer()
123   Записывает в EditorWidget значение MenuContext->GetEditorWidget()
125 Иначе
125   Если (UDMMaterialSlotLayerAddEffectContext* SlotContext = InContext.FindContext<UDMMaterialSlotLayerAddEffectContext>())
127     Записывает в Layer значение SlotContext->GetLayer()
128     Записывает в EditorWidget значение SlotContext->GetEditorWidget()
131 Если (!Layer || !IsValid(Layer))
133   Завершает вызов без значения
136 Объявляет — UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack();
138 Если (!EffectStack)
140   Завершает вызов без значения
143 Объявляет — UMaterialFunctionInterface* MaterialFunction = InMaterialFunctionPtr.LoadSynchronous();
145 Если (!MaterialFunction)
147   Завершает вызов без значения
150 Объявляет — UDMMaterialEffectFunction* EffectFunction = UDMMaterialEffect::CreateEffect<UDMMaterialEffectFunction>(EffectStack);
151 Вызывает EffectFunction->SetMaterialFunction(MaterialFunction)
154 Если (EffectFunction->GetMaterialFunction() != MaterialFunction)
156   Завершает вызов без значения
159 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("AddEffectTransaction", "Add Effect"));
160 Вызывает EffectStack->Modify()
162 Вызывает EffectStack->AddEffect(EffectFunction)
164 Если (!EditorWidget.IsValid())
166   Завершает вызов без значения
169 Вызывает EditorWidget->EditComponent(EffectFunction)
171 Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = EditorWidget->GetSlotEditorWidget())
173   Если (TSharedPtr<SDMMaterialSlotLayerView> LayerView = SlotEditorWidget->GetLayerView())
175     Если (TSharedPtr<SDMMaterialSlotLayerItem> LayerWidget = LayerView->GetWidgetForLayer(Layer))
177       Вызывает LayerWidget->SetEffectsExpanded(true)
179       Если (TSharedPtr<SDMMaterialSlotLayerEffectView> EffectsView = LayerWidget->GetEffectView())
181         Вызывает EffectsView->SetSelectedEffect(EffectFunction)
```

<a id="sym-878666"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectSubMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 188 · function

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectSubMenu(UToolMenu * InMenu,int32 InCategoryIndex)
```

AST · строки 188–255

```
190 Если (!InMenu)
192   Завершает вызов без значения
195 Объявляет — const UDynamicMaterialEditorSettings* Settings = GetDefault<UDynamicMaterialEditorSettings>();
197 Если (!Settings)
199   Завершает вызов без значения
202 Объявляет — TArray<FDMMaterialEffectList> EffectLists = Settings->GetEffectList();
204 Если (!EffectLists.IsValidIndex(InCategoryIndex))
206   Завершает вызов без значения
209 Вызывает EffectLists[InCategoryIndex].Effects.StableSort([](const TSoftObjectPtr<UMaterialFunctionInterface>& InA, const TSoftObjectPtr<UMaterialFunctionInterface>& InB) { UMaterialFunctionInterface* MaterialFunctionA = InA.LoadSynchronous(); UMaterialFunctionInterface* MaterialFunctionB = InB.LoadSynchronous(); if (!MaterialFunctionA) { return false; } if (!MaterialFunctionB) { return true; } const FString MaterialFunctionNameA = MaterialFunctionA->GetUserExposedCaption(); const FString MaterialFunctionNameB = MaterialFunctionB->GetUserExposedCaption(); return MaterialFunctionNameA < MaterialFunctionNameB; })
229 Объявляет — FToolMenuSection& Section = InMenu->AddSection(TEXT("EffectList"), LOCTEXT("EffectList", "Effect List"));
231 Перебор — for (const TSoftObjectPtr<UMaterialFunctionInterface>& Effect : EffectLists[InCategoryIndex].Effects)
233   Объявляет — UMaterialFunctionInterface* MaterialFunction = Effect.LoadSynchronous();
235   Если (!MaterialFunction)
237     Переходит к следующей итерации — continue;
240   Объявляет — FToolUIAction Action;
241   Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&AddEffect, Effect)
242   Записывает в Action.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanAddEffect, Effect)
244   Объявляет — const FString& Description = MaterialFunction->GetUserExposedCaption();
245   Объявляет — const FString ToolTip = MaterialFunction->GetDescription();
247   Вызывает Section.AddMenuEntry( FName(*Description), FText::FromString(Description), FText::FromString(ToolTip), FSlateIcon(), FToolUIActionChoice(Action) )
```

<a id="sym-878667"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectSubMenu::__anona88f751c0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 210 · function

```
FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectSubMenu::__anona88f751c0102(const TSoftObjectPtr<UMaterialFunctionInterface>& InA, const TSoftObjectPtr<UMaterialFunctionInterface>& InB)
```

Лямбда AST · строки 210–227

```
209 Захват лямбды — []
211 Объявляет — UMaterialFunctionInterface* MaterialFunctionA = InA.LoadSynchronous();
212 Объявляет — UMaterialFunctionInterface* MaterialFunctionB = InB.LoadSynchronous();
214 Если (!MaterialFunctionA)
216   Возвращает false
219 Если (!MaterialFunctionB)
221   Возвращает true
224 Объявляет — const FString MaterialFunctionNameA = MaterialFunctionA->GetUserExposedCaption();
225 Объявляет — const FString MaterialFunctionNameB = MaterialFunctionB->GetUserExposedCaption();
226 Возвращает MaterialFunctionNameA < MaterialFunctionNameB
```

<a id="sym-878668"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 257 · function

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectMenu(UToolMenu * InMenu)
```

AST · строки 257–284

```
259 Если (!InMenu)
261   Завершает вызов без значения
264 Объявляет — const UDynamicMaterialEditorSettings* Settings = GetDefault<UDynamicMaterialEditorSettings>();
266 Если (!Settings)
268   Завершает вызов без значения
271 Объявляет — FToolMenuSection& Section = InMenu->AddSection(TEXT("AddEffect"), LOCTEXT("AddEffect", "Add Effect"));
273 Объявляет — TArray<FDMMaterialEffectList> EffectLists = Settings->GetEffectList();
275 Цикл — for (int32 CategoryIndex = 0; CategoryIndex < EffectLists.Num(); ++CategoryIndex)
277   Вызывает Section.AddSubMenu( NAME_None, FText::FromString(EffectLists[CategoryIndex].Name), FText::GetEmpty(), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic(&GenerateAddEffectSubMenu, CategoryIndex)) )
```

<a id="sym-878669"></a>

## FDMMaterialSlotLayerAddEffectMenus::SavePreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 286 · function

```
void FDMMaterialSlotLayerAddEffectMenus::SavePreset(const FToolMenuContext & InContext,const FString & InPresetName)
```

AST · строки 286–314

```
288 Объявляет — UDMMaterialLayerObject* Layer = nullptr;
290 Если (UDMMenuContext* MenuContext = InContext.FindContext<UDMMenuContext>())
292   Записывает в Layer значение MenuContext->GetLayer()
294 Иначе
294   Если (UDMMaterialSlotLayerAddEffectContext* SlotContext = InContext.FindContext<UDMMaterialSlotLayerAddEffectContext>())
296     Записывает в Layer значение SlotContext->GetLayer()
299 Если (!Layer || !IsValid(Layer))
301   Завершает вызов без значения
304 Объявляет — UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack();
306 Если (!EffectStack)
308   Завершает вызов без значения
311 Объявляет — FDMMaterialEffectStackJson Preset = EffectStack->CreatePreset();
313 Вызывает UDMMaterialEffectStackPresetSubsystem::Get()->SavePreset(InPresetName, Preset)
```

<a id="sym-878670"></a>

## FDMMaterialSlotLayerAddEffectMenus::VerifyFileName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 316 · function

```
bool FDMMaterialSlotLayerAddEffectMenus::VerifyFileName(const FText & InValue,FText & OutErrorText)
```

AST · строки 316–367

```
318 Объявляет — static const FText TooShortError = LOCTEXT("TooShortError", "Min 3 characters.");
319 Объявляет — static const FText TooLongError = LOCTEXT("TooLongError", "Max 50 characters.");
320 Объявляет — static const FText InvalidCharacterError = LOCTEXT("InvalidCharacterError", "Valid characters are A-Z, A-z, space, _ and -");
322 Объявляет — static const TArray<TPair<TCHAR, TCHAR>> ValidCharacterRanges = { {'A', 'Z'}, {'a', 'z'}, {'0', '9'}, {' ', ' '}, {'-', '-'}, {'_', '_'} };
331 Объявляет — const FString ValueStr = InValue.ToString();
332 Объявляет — const int32 ValueLen = ValueStr.Len();
334 Если (ValueLen < 3)
336   Записывает в OutErrorText значение TooShortError
337   Возвращает false
340 Если (ValueLen > 50)
342   Записывает в OutErrorText значение TooLongError
343   Возвращает false
346 Цикл — for (int32 Index = 0; Index < ValueLen; ++Index)
348   Объявляет — bool bInRange = false;
350   Перебор — for (const TPair<TCHAR, TCHAR>& ValidCharacterRange : ValidCharacterRanges)
352     Если (ValueStr[Index] >= ValidCharacterRange.Key && ValueStr[Index] <= ValidCharacterRange.Value)
354       Записывает в bInRange значение true
355       Выходит из ближайшего цикла или switch — break;
359   Если (!bInRange)
361     Записывает в OutErrorText значение InvalidCharacterError
362     Возвращает false
366 Возвращает true
```

<a id="sym-878671"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateSaveEffectsMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 369 · function

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateSaveEffectsMenu(FToolMenuSection & InSection)
```

AST · строки 369–450

```
371 Объявляет — FNewToolMenuChoice RenameChoice(FNewToolMenuWidget::CreateLambda( [](const FToolMenuContext& InContext) -> TSharedRef<SWidget> { UDMMaterialLayerObject* Layer = nullptr; if (UDMMenuContext* MenuContext = InContext.FindContext<UDMMenuContext>()) { Layer = MenuContext->GetLayer(); } else if (UDMMaterialSlotLayerAddEffectContext* SlotContext = InContext.FindContext<UDMMaterialSlotLayerAddEffectContext>()) { Layer = SlotContext->GetLayer(); } if (!Layer || !IsValid(Layer)) { return SNullWidget::NullWidget; } UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack(); if (!EffectStack) { return SNullWidget::NullWidget; } TWeakObjectPtr<UDMMaterialEffectStack> EffectStackWeak = EffectStack; return SNew(SEditableTextBox) .Text(LOCTEXT("NewPreset", "New Preset")) .OnVerifyTextChanged_Static(&VerifyFileName) .AllowContextMenu(false) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(100.f) .OnTextCommitted_Lambda( [EffectStackWeak](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType != ETextCommit::OnEnter) { return; } UDMMaterialEffectStack* EffectStack = EffectStackWeak.Get(); if (!IsValid(EffectStack)) { return; } FText Unused; if (!VerifyFileName(InText, Unused)) { return; } FDMMaterialEffectStackJson Preset = EffectStack->CreatePreset(); if (UDMMaterialEffectStackPresetSubsystem::Get()->SavePreset(InText.ToString(), Preset)) { FNotificationInfo Info(LOCTEXT("PresetSaved", "Preset saved!")); Info.ExpireDuration = 5.0f; FSlateNotificationManager::Get().AddNotification(Info); } else { FNotificationInfo Info(LOCTEXT("PresetNotSaved", "Failed to save preset!")); Info.ExpireDuration = 5.0f; FSlateNotificationManager::Get().AddNotification(Info); } }); }));
444 Вызывает InSection.AddSubMenu( TEXT("SavePreset"), LOCTEXT("SavePreset", "Save Preset"), TAttribute<FText>(), RenameChoice )
```

<a id="sym-878672"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateSaveEffectsMenu::__anona88f751c0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 373 · function

```
TSharedRef<SWidget> FDMMaterialSlotLayerAddEffectMenus::GenerateSaveEffectsMenu::__anona88f751c0202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 373–442

```
372 Захват лямбды — []
374 Объявляет — UDMMaterialLayerObject* Layer = nullptr;
376 Если (UDMMenuContext* MenuContext = InContext.FindContext<UDMMenuContext>())
378   Записывает в Layer значение MenuContext->GetLayer()
380 Иначе
380   Если (UDMMaterialSlotLayerAddEffectContext* SlotContext = InContext.FindContext<UDMMaterialSlotLayerAddEffectContext>())
382     Записывает в Layer значение SlotContext->GetLayer()
385 Если (!Layer || !IsValid(Layer))
387   Возвращает SNullWidget::NullWidget
390 Объявляет — UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack();
392 Если (!EffectStack)
394   Возвращает SNullWidget::NullWidget
397 Объявляет — TWeakObjectPtr<UDMMaterialEffectStack> EffectStackWeak = EffectStack;
399 Возвращает SNew(SEditableTextBox) .Text(LOCTEXT("NewPreset", "New Preset")) .OnVerifyTextChanged_Static(&VerifyFileName) .AllowContextMenu(false) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(100.f) .OnTextCommitted_Lambda( [EffectStackWeak](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType != ETextCommit::OnEnter) { return; } UDMMaterialEffectStack* EffectStack = EffectStackWeak.Get(); if (!IsValid(EffectStack)) { return; } FText Unused; if (!VerifyFileName(InText, Unused)) { return; } FDMMaterialEffectStackJson Preset = EffectStack->CreatePreset(); if (UDMMaterialEffectStackPresetSubsystem::Get()->SavePreset(InText.ToString(), Preset)) { FNotificationInfo Info(LOCTEXT("PresetSaved", "Preset saved!")); Info.ExpireDuration = 5.0f; FSlateNotificationManager::Get().AddNotification(Info); } else { FNotificationInfo Info(LOCTEXT("PresetNotSaved", "Failed to save preset!")); Info.ExpireDuration = 5.0f; FSlateNotificationManager::Get().AddNotification(Info); } })
```

<a id="sym-878673"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateSaveEffectsMenu::__anona88f751c0202::__anona88f751c0302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 407 · function

```
FDMMaterialSlotLayerAddEffectMenus::GenerateSaveEffectsMenu::__anona88f751c0202::__anona88f751c0302(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 407–441

```
406 Захват лямбды — [EffectStackWeak]
408 Если (InCommitType != ETextCommit::OnEnter)
410   Завершает вызов без значения
413 Объявляет — UDMMaterialEffectStack* EffectStack = EffectStackWeak.Get();
415 Если (!IsValid(EffectStack))
417   Завершает вызов без значения
420 Объявляет — FText Unused;
422 Если (!VerifyFileName(InText, Unused))
424   Завершает вызов без значения
427 Объявляет — FDMMaterialEffectStackJson Preset = EffectStack->CreatePreset();
429 Если (UDMMaterialEffectStackPresetSubsystem::Get()->SavePreset(InText.ToString(), Preset))
431   Объявляет — FNotificationInfo Info(LOCTEXT("PresetSaved", "Preset saved!"));
432   Записывает в Info.ExpireDuration значение 5.0f
433   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
435 Иначе
437   Объявляет — FNotificationInfo Info(LOCTEXT("PresetNotSaved", "Failed to save preset!"));
438   Записывает в Info.ExpireDuration значение 5.0f
439   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-878674"></a>

## FDMMaterialSlotLayerAddEffectMenus::LoadPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 452 · function

```
void FDMMaterialSlotLayerAddEffectMenus::LoadPreset(const FToolMenuContext & InContext,FString InPresetName)
```

AST · строки 452–493

```
454 Объявляет — UDMMaterialLayerObject* Layer = nullptr;
456 Если (UDMMenuContext* MenuContext = InContext.FindContext<UDMMenuContext>())
458   Записывает в Layer значение MenuContext->GetLayer()
460 Иначе
460   Если (UDMMaterialSlotLayerAddEffectContext* SlotContext = InContext.FindContext<UDMMaterialSlotLayerAddEffectContext>())
462     Записывает в Layer значение SlotContext->GetLayer()
465 Если (!Layer || !IsValid(Layer))
467   Завершает вызов без значения
470 Объявляет — UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack();
472 Если (!EffectStack)
474   Завершает вызов без значения
477 Объявляет — FDMMaterialEffectStackJson Preset;
479 Если (UDMMaterialEffectStackPresetSubsystem::Get()->LoadPreset(InPresetName, Preset))
481   Вызывает EffectStack->ApplyPreset(Preset)
483   Объявляет — FNotificationInfo Info(LOCTEXT("PresetApplied", "Preset applied!"));
484   Записывает в Info.ExpireDuration значение 5.0f
485   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
487 Иначе
489   Объявляет — FNotificationInfo Info(LOCTEXT("PresetNotApplied", "Failed to apply preset!"));
490   Записывает в Info.ExpireDuration значение 5.0f
491   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-878675"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateLoadEffectsMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 495 · function

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateLoadEffectsMenu(UToolMenu * InMenu)
```

AST · строки 495–526

```
497 Если (!InMenu)
499   Завершает вызов без значения
502 Объявляет — const UDMMaterialEffectStackPresetSubsystem* PresetSubsystem = UDMMaterialEffectStackPresetSubsystem::Get();
504 Если (!PresetSubsystem)
506   Завершает вызов без значения
509 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LoadPreset", LOCTEXT("LoadPreset", "Load Preset"));
511 Объявляет — TArray<FString> PresetList = PresetSubsystem->GetPresetNames();
513 Цикл — for (int32 PresetIndex = 0; PresetIndex < PresetList.Num(); ++PresetIndex)
515   Объявляет — FToolUIAction LoadAction;
516   Записывает в LoadAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&LoadPreset, PresetList[PresetIndex])
518   Вызывает Section.AddMenuEntry( *PresetList[PresetIndex], FText::FromString(PresetList[PresetIndex]), TAttribute<FText>(), FSlateIcon(), FToolUIActionChoice(LoadAction) )
```

<a id="sym-878676"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateEffectPresetMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 528 · function

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateEffectPresetMenu(UToolMenu * InMenu)
```

AST · строки 528–552

```
530 Если (!InMenu)
532   Завершает вызов без значения
535 Объявляет — const UDynamicMaterialEditorSettings* Settings = GetDefault<UDynamicMaterialEditorSettings>();
537 Если (!Settings)
539   Завершает вызов без значения
542 Объявляет — FToolMenuSection& Section = InMenu->AddSection(TEXT("Presets"), LOCTEXT("Presets", "Presets"));
544 Вызывает GenerateSaveEffectsMenu(Section)
546 Вызывает Section.AddSubMenu( TEXT("LoadPreset"), LOCTEXT("LoadPreset", "Load Preset"), TAttribute<FText>(), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic(&GenerateLoadEffectsMenu)) )
```

<a id="sym-878677"></a>

## FDMMaterialSlotLayerAddEffectMenus::RegisterAddEffectMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 554 · function

```
void FDMMaterialSlotLayerAddEffectMenus::RegisterAddEffectMenu()
```

AST · строки 554–571

```
556 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
558 Если (UToolMenus::Get()->IsMenuRegistered(AddEffectMenuName))
560   Завершает вызов без значения
563 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->RegisterMenu(AddEffectMenuName);
565 Вызывает Menu->AddDynamicSection(TEXT("AddEffectSection"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { GenerateAddEffectMenu(InMenu); GenerateEffectPresetMenu(InMenu); }))
```

<a id="sym-878678"></a>

## FDMMaterialSlotLayerAddEffectMenus::RegisterAddEffectMenu::__anona88f751c0402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.cpp, строка 567 · function

```
FDMMaterialSlotLayerAddEffectMenus::RegisterAddEffectMenu::__anona88f751c0402(UToolMenu* InMenu)
```

Лямбда AST · строки 567–570

```
566 Захват лямбды — []
568 Вызывает GenerateAddEffectMenu(InMenu)
569 Вызывает GenerateEffectPresetMenu(InMenu)
```

<a id="sym-878679"></a>

## FDMMaterialSlotLayerAddEffectMenus::OpenAddEffectMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 21 · prototype

```
TSharedRef<SWidget> FDMMaterialSlotLayerAddEffectMenus::OpenAddEffectMenu(const TSharedPtr<SDMMaterialEditor> & InEditor,UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0879.md#sym-878662)

<a id="sym-878680"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectSubMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 24 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectSubMenu(UToolMenu * InMenu,int32 InCategoryIndex)
```

[Разбор связанной реализации](symbols-0879.md#sym-878666)

<a id="sym-878681"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 26 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateAddEffectMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878668)

<a id="sym-878682"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateSaveEffectsMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 28 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateSaveEffectsMenu(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0879.md#sym-878671)

<a id="sym-878683"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateLoadEffectsMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 30 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateLoadEffectsMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878675)

<a id="sym-878684"></a>

## FDMMaterialSlotLayerAddEffectMenus::GenerateEffectPresetMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 32 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::GenerateEffectPresetMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878676)

<a id="sym-878685"></a>

## FDMMaterialSlotLayerAddEffectMenus::RegisterAddEffectMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 34 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::RegisterAddEffectMenu()
```

[Разбор связанной реализации](symbols-0879.md#sym-878677)

<a id="sym-878686"></a>

## FDMMaterialSlotLayerAddEffectMenus::AddEffectSubMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 36 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::AddEffectSubMenu(UToolMenu * InMenu,UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0879.md#sym-878663)

<a id="sym-878687"></a>

## FDMMaterialSlotLayerAddEffectMenus::CanAddEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 38 · prototype

```
bool FDMMaterialSlotLayerAddEffectMenus::CanAddEffect(const FToolMenuContext & InContext,TSoftObjectPtr<UMaterialFunctionInterface> InMaterialFunctionPtr)
```

[Разбор связанной реализации](symbols-0879.md#sym-878664)

<a id="sym-878688"></a>

## FDMMaterialSlotLayerAddEffectMenus::AddEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 40 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::AddEffect(const FToolMenuContext & InContext,TSoftObjectPtr<UMaterialFunctionInterface> InMaterialFunctionPtr)
```

[Разбор связанной реализации](symbols-0879.md#sym-878665)

<a id="sym-878689"></a>

## FDMMaterialSlotLayerAddEffectMenus::SavePreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 42 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::SavePreset(const FToolMenuContext & InContext,const FString & InPresetName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878669)

<a id="sym-878690"></a>

## FDMMaterialSlotLayerAddEffectMenus::VerifyFileName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 44 · prototype

```
bool FDMMaterialSlotLayerAddEffectMenus::VerifyFileName(const FText & InValue,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0879.md#sym-878670)

<a id="sym-878691"></a>

## FDMMaterialSlotLayerAddEffectMenus::LoadPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerAddEffectMenus.h, строка 46 · prototype

```
void FDMMaterialSlotLayerAddEffectMenus::LoadPreset(const FToolMenuContext & InContext,FString InPresetName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878674)

<a id="sym-878692"></a>

## FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 52 · function

```
TSharedRef<SWidget> FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget,UDMMaterialLayerObject * InLayer)
```

AST · строки 52–57

```
54 Возвращает InLayer ? GenerateSlotLayerMenu_Layer(InSlotWidget, InLayer) : GenerateSlotLayerMenu_AddLayer(InSlotWidget)
```

<a id="sym-878693"></a>

## FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu_AddLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 59 · function

```
TSharedRef<SWidget> FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu_AddLayer(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget)
```

AST · строки 59–91

```
61 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
63 Если (!UToolMenus::Get()->IsMenuRegistered(SlotLayerAddMenuName))
65   Объявляет — UToolMenu* NewToolMenu = UDMMenuContext::GenerateContextMenuDefault(SlotLayerAddMenuName);
67   Если (!NewToolMenu)
69     Возвращает SNullWidget::NullWidget
72   Объявляет — FToolMenuSection& AddLayerSection = NewToolMenu->FindOrAddSection(SlotLayerAddSectionName, LOCTEXT("AddLayer", "Add Layer"));
73   Вызывает AddLayerSection.AddDynamicEntry(SlotLayerAddSectionName, FNewToolMenuSectionDelegate::CreateStatic(&FDMMaterialSlotLayerMenus::AddAddLayerSection))
74   Записывает в AddLayerSection.InsertPosition.Position значение EToolMenuInsertType::First
76   Если (UE::DynamicMaterialEditor::bGlobalValuesEnabled)
78     Объявляет — FToolMenuSection& GlobalValueSection = NewToolMenu->FindOrAddSection(GlobalValuesSectionName, LOCTEXT("GlobalValue", "Add Global Value Layer"));
79     Вызывает GlobalValueSection.AddDynamicEntry(GlobalValuesSectionName, FNewToolMenuSectionDelegate::CreateStatic(&FDMMaterialSlotLayerMenus::AddGlobalValueSection))
83 Объявляет — FToolMenuContext MenuContext(UDMMenuContext::CreateLayer(InSlotWidget->GetEditorWidget(), nullptr));
85 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = InSlotWidget->GetEditorWidget())
87   Вызывает MenuContext.AppendCommandList(EditorWidget->GetCommandList())
90 Возвращает UToolMenus::Get()->GenerateWidget(SlotLayerAddMenuName, MenuContext)
```

<a id="sym-878694"></a>

## FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu_Layer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 93 · function

```
TSharedRef<SWidget> FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu_Layer(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget,UDMMaterialLayerObject * InLayer)
```

AST · строки 93–130

```
96 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
98 Если (!UToolMenus::Get()->IsMenuRegistered(SlotLayerMenuName))
100   Объявляет — UToolMenu* NewToolMenu = UDMMenuContext::GenerateContextMenuDefault(SlotLayerMenuName);
102   Если (!NewToolMenu)
104     Возвращает SNullWidget::NullWidget
107   Объявляет — FToolMenuSection& AddLayerSection = NewToolMenu->FindOrAddSection(SlotLayerAddSectionName, LOCTEXT("AddLayer", "Add Layer"));
108   Вызывает AddLayerSection.AddDynamicEntry(SlotLayerAddSectionName, FNewToolMenuSectionDelegate::CreateStatic(&FDMMaterialSlotLayerMenus::AddAddLayerSection))
109   Записывает в AddLayerSection.InsertPosition.Position значение EToolMenuInsertType::First
111   Если (UE::DynamicMaterialEditor::bGlobalValuesEnabled)
113     Объявляет — FToolMenuSection& GlobalValueSection = NewToolMenu->FindOrAddSection(GlobalValuesSectionName, LOCTEXT("GlobalValue", "Add Global Value Layer"));
114     Вызывает GlobalValueSection.AddDynamicEntry(GlobalValuesSectionName, FNewToolMenuSectionDelegate::CreateStatic(&FDMMaterialSlotLayerMenus::AddGlobalValueSection))
117   Объявляет — FToolMenuSection& ModifyLayerSection = NewToolMenu->FindOrAddSection(SlotLayerModifySectionName, LOCTEXT("ModifyLayer", "Modify Layer"));
118   Вызывает ModifyLayerSection.AddDynamicEntry(SlotLayerModifySectionName, FNewToolMenuSectionDelegate::CreateStatic(&FDMMaterialSlotLayerMenus::AddLayerModifySection))
119   Записывает в ModifyLayerSection.InsertPosition.Position значение EToolMenuInsertType::Last
122 Объявляет — FToolMenuContext MenuContext(UDMMenuContext::CreateLayer(InSlotWidget->GetEditorWidget(), InLayer));
124 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = InSlotWidget->GetEditorWidget())
126   Вызывает MenuContext.AppendCommandList(EditorWidget->GetCommandList())
129 Возвращает UToolMenus::Get()->GenerateWidget(SlotLayerMenuName, MenuContext)
```

<a id="sym-878695"></a>

## FDMMaterialSlotLayerMenus::AddAddLayerSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 132 · function

```
void FDMMaterialSlotLayerMenus::AddAddLayerSection(FToolMenuSection & InSection)
```

AST · строки 132–267

```
134 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
136 Объявляет — UDMMenuContext* MenuContext = InSection.FindContext<UDMMenuContext>();
138 Если (!MenuContext)
140   Завершает вызов без значения
143 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = MenuContext->GetEditorWidget();
145 Если (!EditorWidget.IsValid())
147   Завершает вызов без значения
150 Объявляет — UDMMaterialSlot* Slot = EditorWidget->GetSlotEditorWidget()->GetSlot();
152 Если (!Slot)
154   Завершает вызов без значения
157 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
159 Если (!ModelEditorOnlyData)
161   Завершает вызов без значения
164 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
166 Если (!MaterialModel)
168   Завершает вызов без значения
171 Вызывает InSection.AddMenuEntry( TEXT("Texture"), LOCTEXT("AddTextureSample", "Texture"), LOCTEXT("AddTextureSampleTooltip", "Add a Material Stage based on a Texture."), GetDefault<UDMMaterialStageExpressionTextureSample>()->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot, ExpressionClass = TSubclassOf<UDMMaterialStageExpression>(UDMMaterialStageExpressionTextureSample::StaticClass())] { UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression(Slot, ExpressionClass); } )) )
185 Вызывает InSection.AddMenuEntry( TEXT("SolidColor"), LOCTEXT("AddColor", "Solid Color"), LOCTEXT("AddColorTooltip", "Add a new Material Layer with a solid RGB color."), GetDefault<UDMMaterialValueFloat3RGB>()->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot] { UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue(Slot, EDMValueType::VT_Float3_RGB); } )) )
199 Вызывает InSection.AddMenuEntry( TEXT("TextureEdgeColor"), LOCTEXT("AddEdgeColor", "Texture Edge Color"), LOCTEXT("AddEdgeColorTooltip", "Add a new Material Layer with a solid color based on the edge color on a texture."), GetDefault<UDMMaterialStageExpressionTextureSampleEdgeColor>()->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot] { UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression(Slot, TSubclassOf<UDMMaterialStageExpression>(UDMMaterialStageExpressionTextureSampleEdgeColor::StaticClass())); } )) )
213 Если (ModelEditorOnlyData->GetDomain() == EMaterialDomain::MD_PostProcess)
215   Вызывает InSection.AddMenuEntry( TEXT("PostProcess"), LOCTEXT("AddSceneTexture", "Post Process"), LOCTEXT("AddSceneTextureTooltip", "Add a new Material Layer that represents the Scene Texture for a post process material."), GetDefault<UDMMaterialStageExpressionSceneTexture>()->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot] { UDMMaterialSlotFunctionLibrary::AddNewLayer_SceneTexture(Slot); } )) )
230 Вызывает InSection.AddMenuEntry( TEXT("Noise"), LOCTEXT("AddNoise", "Noise"), LOCTEXT("AddNoiseTooltip", "Add a new Material Layer with a noise pattern."), GetDefault<UDMMaterialStageExpressionWorldPositionNoise>()->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot] { UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression(Slot, TSubclassOf<UDMMaterialStageExpression>(UDMMaterialStageExpressionWorldPositionNoise::StaticClass())); } )) )
244 Объявляет — const TArray<TStrongObjectPtr<UClass>>& Gradients = UDMMaterialStageGradient::GetAvailableGradients();
246 Если (!Gradients.IsEmpty())
248   Вызывает InSection.AddSubMenu( TEXT("GradientMenu"), LOCTEXT("AddGradientStage", "Gradient"), LOCTEXT("AddGradientStageTooltip", "Add a Material Stage based on a Material Gradient."), FNewToolMenuDelegate::CreateStatic(&AddLayerMenu_Gradients) )
256 Если (UE::DynamicMaterialEditor::bGlobalValuesEnabled)
258   Вызывает AddGlobalValueSection(InSection)
261 Вызывает InSection.AddSubMenu( TEXT("AdvancedMenu"), LOCTEXT("AddAdvancedStage", "Advanced"), LOCTEXT("AddAdvancedStageTooltip", "Add an advanced Material Stage."), FNewToolMenuDelegate::CreateStatic(&AddLayerMenu_Advanced) )
```

<a id="sym-878696"></a>

## FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 179 · function

```
FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60102
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [Slot, ExpressionClass = TSubclassOf<UDMMaterialStageExpression>(UDMMaterialStageExpressionTextureSample::StaticClass())]
180 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression(Slot, ExpressionClass)
```

<a id="sym-878697"></a>

## FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 193 · function

```
FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60202
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [Slot]
194 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue(Slot, EDMValueType::VT_Float3_RGB)
```

<a id="sym-878698"></a>

## FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 207 · function

```
FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60302
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [Slot]
208 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression(Slot, TSubclassOf<UDMMaterialStageExpression>(UDMMaterialStageExpressionTextureSampleEdgeColor::StaticClass()))
```

<a id="sym-878699"></a>

## FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 223 · function

```
FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60402
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [Slot]
224 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_SceneTexture(Slot)
```

<a id="sym-878700"></a>

## FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60502

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 238 · function

```
FDMMaterialSlotLayerMenus::AddAddLayerSection::__anon23ce94e60502
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — [Slot]
239 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression(Slot, TSubclassOf<UDMMaterialStageExpression>(UDMMaterialStageExpressionWorldPositionNoise::StaticClass()))
```

<a id="sym-878701"></a>

## FDMMaterialSlotLayerMenus::AddLayerModifySection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 269 · function

```
void FDMMaterialSlotLayerMenus::AddLayerModifySection(FToolMenuSection & InSection)
```

AST · строки 269–330

```
271 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
273 Объявляет — const UDMMenuContext* const MenuContext = InSection.FindContext<UDMMenuContext>();
274 Если (!MenuContext)
276   Завершает вызов без значения
279 Объявляет — UDMMaterialLayerObject* Layer = MenuContext->GetLayer();
280 Если (!Layer)
282   Завершает вызов без значения
285 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
286 Если (!Slot)
288   Завершает вызов без значения
291 Если (Slot->CanRemoveLayer(Layer))
293   Объявляет — FSlateIcon ToggleLayerIcon = Layer->IsEnabled() ? FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Kismet.VariableList.HideForInstance")) : FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Kismet.VariableList.ExposeForInstance"));
297   Вызывает InSection.AddMenuEntry( TEXT("ToggleLayer"), LOCTEXT("ToggleLayer", "Toggle Layer"), LOCTEXT("ToggleLayerTooltip", "Toggle the Layer.\n\nAlt+Left Click"), ToggleLayerIcon, FUIAction(FExecuteAction::CreateWeakLambda( Layer, [Layer]() { FScopedTransaction Transaction(LOCTEXT("ToggleAllStageEnabled", "Toggle All Stage Enabled")); for (UDMMaterialStage* Stage : Layer->GetStages(EDMMaterialLayerStage::All)) { Stage->Modify(); Stage->SetEnabled(!Stage->IsEnabled()); } } )) )
318 Вызывает InSection.AddMenuEntry( FDynamicMaterialEditorCommands::Get().InsertDefaultLayerAbove, TAttribute<FText>(), TAttribute<FText>(), FSlateIconFinder::FindIcon("EditableComboBox.Add") )
325 Вызывает InSection.AddMenuEntry(FGenericCommands::Get().Copy)
326 Вызывает InSection.AddMenuEntry(FGenericCommands::Get().Cut)
327 Вызывает InSection.AddMenuEntry(FGenericCommands::Get().Paste)
328 Вызывает InSection.AddMenuEntry(FGenericCommands::Get().Duplicate)
329 Вызывает InSection.AddMenuEntry(FGenericCommands::Get().Delete)
```

<a id="sym-878702"></a>

## FDMMaterialSlotLayerMenus::AddLayerModifySection::__anon23ce94e60602

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 305 · function

```
FDMMaterialSlotLayerMenus::AddLayerModifySection::__anon23ce94e60602()
```

Лямбда AST · строки 305–313

```
304 Захват лямбды — [Layer]
306 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleAllStageEnabled", "Toggle All Stage Enabled"));
308 Перебор — for (UDMMaterialStage* Stage : Layer->GetStages(EDMMaterialLayerStage::All))
310   Вызывает Stage->Modify()
311   Вызывает Stage->SetEnabled(!Stage->IsEnabled())
```

<a id="sym-878703"></a>

## FDMMaterialSlotLayerMenus::AddGlobalValueSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 332 · function

```
void FDMMaterialSlotLayerMenus::AddGlobalValueSection(FToolMenuSection & InSection)
```

AST · строки 332–460

```
334 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
336 Объявляет — UDMMenuContext* MenuContext = InSection.FindContext<UDMMenuContext>();
338 Если (!MenuContext)
340   Завершает вызов без значения
343 Объявляет — UDynamicMaterialModel* MaterialModel = MenuContext->GetPreviewModel();
345 Если (!MaterialModel)
347   Завершает вызов без значения
350 Объявляет — const TArray<UDMMaterialValue*>& Values = MaterialModel->GetValues();
352 Если (Values.IsEmpty())
354   Завершает вызов без значения
357 Вызывает InSection.AddSubMenu( TEXT("GlobalValueMenu"), LOCTEXT("AddValueStage", "Global Value"), LOCTEXT("AddValueStageTooltip", "Add a Material Stage based on a Material Value defined above."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>(); if (!MenuContext) { return; } UDynamicMaterialModel* MaterialModel = MenuContext->GetPreviewModel(); if (!MaterialModel) { return; } TSharedPtr<SDMMaterialEditor> EditorWidget = MenuContext->GetEditorWidget(); if (!EditorWidget.IsValid()) { return; } const TArray<UDMMaterialValue*>& Values = MaterialModel->GetValues(); for (UDMMaterialValue* Value : Values) { InMenu->AddMenuEntry( TEXT("Value"), FToolMenuEntry::InitMenuEntry( Value->GetFName(), Value->GetDescription(), LOCTEXT("AddValueStageSpecificTooltip", "Add a Material Stage based on this Material Value."), Value->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Value, [ValueWeak = TWeakObjectPtr<UDMMaterialValue>(Value)] { // Currently unimplemented pending later re-adding. } )) )); } }) )
407 Вызывает InSection.AddSubMenu( TEXT("NewGlobalValue"), LOCTEXT("AddNewValueStage", "New Global Value"), LOCTEXT("AddNewValueStageTooltip", "Add a new global Material Value as use it as a Material Stage."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>(); if (!MenuContext) { return; } TSharedPtr<SDMMaterialEditor> EditorWidget = MenuContext->GetEditorWidget(); if (!EditorWidget.IsValid()) { return; } UDMMaterialSlot* Slot = EditorWidget->GetSlotEditorWidget()->GetSlot(); if (!Slot) { return; } for (EDMValueType ValueType : UDMValueDefinitionLibrary::GetValueTypes()) { const FText Name = UDMValueDefinitionLibrary::GetValueDefinition(ValueType).GetDisplayName(); const FText FormattedTooltip = FText::Format(LOCTEXT("AddTypeTooltipTemplate", "Add a new {0} Value and use it as a Material Stage."), Name); const FSlateIcon ValueIcon = UDMValueDefinitionLibrary::GetValueIcon(ValueType); InMenu->AddMenuEntry( TEXT("NewGlobalValue"), FToolMenuEntry::InitMenuEntry( *Name.ToString(), Name, FormattedTooltip, ValueIcon, FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot, ValueType] { UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue(Slot, ValueType); } )) ) ); } }) )
```

<a id="sym-878704"></a>

## FDMMaterialSlotLayerMenus::AddGlobalValueSection::__anon23ce94e60702

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 362 · function

```
FDMMaterialSlotLayerMenus::AddGlobalValueSection::__anon23ce94e60702(UToolMenu* InMenu)
```

Лямбда AST · строки 362–404

```
361 Захват лямбды — []
363 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
365 Если (!MenuContext)
367   Завершает вызов без значения
370 Объявляет — UDynamicMaterialModel* MaterialModel = MenuContext->GetPreviewModel();
372 Если (!MaterialModel)
374   Завершает вызов без значения
377 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = MenuContext->GetEditorWidget();
379 Если (!EditorWidget.IsValid())
381   Завершает вызов без значения
384 Объявляет — const TArray<UDMMaterialValue*>& Values = MaterialModel->GetValues();
386 Перебор — for (UDMMaterialValue* Value : Values)
388   Вызывает InMenu->AddMenuEntry( TEXT("Value"), FToolMenuEntry::InitMenuEntry( Value->GetFName(), Value->GetDescription(), LOCTEXT("AddValueStageSpecificTooltip", "Add a Material Stage based on this Material Value."), Value->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Value, [ValueWeak = TWeakObjectPtr<UDMMaterialValue>(Value)] { // Currently unimplemented pending later re-adding. } )) ))
```

<a id="sym-878705"></a>

## FDMMaterialSlotLayerMenus::AddGlobalValueSection::__anon23ce94e60702::__anon23ce94e60802

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 398 · function

```
FDMMaterialSlotLayerMenus::AddGlobalValueSection::__anon23ce94e60702::__anon23ce94e60802
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [ValueWeak = TWeakObjectPtr<UDMMaterialValue>(Value)]
398 Пустое тело функции.
```

<a id="sym-878706"></a>

## FDMMaterialSlotLayerMenus::AddGlobalValueSection::__anon23ce94e60902

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 412 · function

```
FDMMaterialSlotLayerMenus::AddGlobalValueSection::__anon23ce94e60902(UToolMenu* InMenu)
```

Лямбда AST · строки 412–458

```
411 Захват лямбды — []
413 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
415 Если (!MenuContext)
417   Завершает вызов без значения
420 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = MenuContext->GetEditorWidget();
422 Если (!EditorWidget.IsValid())
424   Завершает вызов без значения
427 Объявляет — UDMMaterialSlot* Slot = EditorWidget->GetSlotEditorWidget()->GetSlot();
429 Если (!Slot)
431   Завершает вызов без значения
434 Перебор — for (EDMValueType ValueType : UDMValueDefinitionLibrary::GetValueTypes())
436   Объявляет — const FText Name = UDMValueDefinitionLibrary::GetValueDefinition(ValueType).GetDisplayName();
437   Объявляет — const FText FormattedTooltip = FText::Format(LOCTEXT("AddTypeTooltipTemplate", "Add a new {0} Value and use it as a Material Stage."), Name);
439   Объявляет — const FSlateIcon ValueIcon = UDMValueDefinitionLibrary::GetValueIcon(ValueType);
441   Вызывает InMenu->AddMenuEntry( TEXT("NewGlobalValue"), FToolMenuEntry::InitMenuEntry( *Name.ToString(), Name, FormattedTooltip, ValueIcon, FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot, ValueType] { UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue(Slot, ValueType); } )) ) )
```

<a id="sym-878707"></a>

## FDMMaterialSlotLayerMenus::AddGlobalValueSection::__anon23ce94e60902::__anon23ce94e60a02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 451 · function

```
FDMMaterialSlotLayerMenus::AddGlobalValueSection::__anon23ce94e60902::__anon23ce94e60a02
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — [Slot, ValueType]
452 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue(Slot, ValueType)
```

<a id="sym-878708"></a>

## FDMMaterialSlotLayerMenus::AddSlotMenuEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 462 · function

```
void FDMMaterialSlotLayerMenus::AddSlotMenuEntry(const TSharedPtr<SDMMaterialSlotEditor> InSlotWidget,UToolMenu * InMenu,const FText & InName,UDMMaterialSlot * InSourceSlot,EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 462–490

```
465 Объявляет — UDMMaterialSlot* TargetSlot = InSlotWidget->GetSlot();
467 Если (!TargetSlot)
469   Завершает вызов без значения
472 Вызывает InMenu->AddMenuEntry( TEXT("Slot"), FToolMenuEntry::InitMenuEntry( TargetSlot->GetFName(), InName, LOCTEXT("AddSlotStageSpecificTooltip", "Add a Material Stage based on this Material Slot."), FSlateIcon(), FUIAction(FExecuteAction::CreateWeakLambda( TargetSlot, [TargetSlotWeak = TWeakObjectPtr<UDMMaterialSlot>(TargetSlot), SourceSlotWeak = TWeakObjectPtr<UDMMaterialSlot>(InSourceSlot), InMaterialProperty] { if (UDMMaterialSlot* SourceSlot = SourceSlotWeak.Get()) { UDMMaterialSlotFunctionLibrary::AddNewLayer_Slot(TargetSlotWeak.Get(), SourceSlot, InMaterialProperty); } } )) ))
```

<a id="sym-878709"></a>

## FDMMaterialSlotLayerMenus::AddSlotMenuEntry::__anon23ce94e60b02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 482 · function

```
FDMMaterialSlotLayerMenus::AddSlotMenuEntry::__anon23ce94e60b02
```

Лямбда AST · строки 482–487

```
481 Захват лямбды — [TargetSlotWeak = TWeakObjectPtr<UDMMaterialSlot>(TargetSlot), SourceSlotWeak = TWeakObjectPtr<UDMMaterialSlot>(InSourceSlot), InMaterialProperty]
483 Если (UDMMaterialSlot* SourceSlot = SourceSlotWeak.Get())
485   Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_Slot(TargetSlotWeak.Get(), SourceSlot, InMaterialProperty)
```

<a id="sym-878710"></a>

## FDMMaterialSlotLayerMenus::AddLayerInputsMenu_Slot_Properties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 492 · function

```
void FDMMaterialSlotLayerMenus::AddLayerInputsMenu_Slot_Properties(UToolMenu * InMenu,UDMMaterialSlot * InSlot)
```

AST · строки 492–544

```
494 Если (!IsValid(InMenu))
496   Завершает вызов без значения
499 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
501 Если (!MenuContext)
503   Завершает вызов без значения
506 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = MenuContext->GetEditorWidget();
508 Если (!EditorWidget.IsValid())
510   Завершает вызов без значения
513 Объявляет — UDynamicMaterialModel* MaterialModel = MenuContext->GetPreviewModel();
515 Если (!MaterialModel)
517   Завершает вызов без значения
520 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
522 Если (!ensure(ModelEditorOnlyData) || !ensure(InSlot->GetMaterialModelEditorOnlyData() == ModelEditorOnlyData))
524   Завершает вызов без значения
527 Объявляет — const TArray<EDMMaterialPropertyType> SlotProperties = ModelEditorOnlyData->GetMaterialPropertiesForSlot(InSlot);
529 Перебор — for (EDMMaterialPropertyType SlotProperty : SlotProperties)
531   Объявляет — UDMMaterialProperty* MaterialProperty = ModelEditorOnlyData->GetMaterialProperty(SlotProperty);
533   Если (ensure(MaterialProperty))
535     Вызывает AddSlotMenuEntry( EditorWidget->GetSlotEditorWidget(), InMenu, MaterialProperty->GetDescription(), InSlot, SlotProperty )
```

<a id="sym-878711"></a>

## FDMMaterialSlotLayerMenus::AddLayerInputsMenu_Slots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 546 · function

```
void FDMMaterialSlotLayerMenus::AddLayerInputsMenu_Slots(UToolMenu * InMenu)
```

AST · строки 546–633

```
548 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
550 Если (!IsValid(InMenu) || InMenu->ContainsSection(SlotLayerAddSectionName))
552   Завершает вызов без значения
555 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
557 Если (!MenuContext)
559   Завершает вызов без значения
562 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = MenuContext->GetEditorWidget();
564 Если (!EditorWidget.IsValid())
566   Завершает вызов без значения
569 Объявляет — UDMMaterialSlot* Slot = EditorWidget->GetSlotEditorWidget()->GetSlot();
571 Если (!Slot)
573   Завершает вызов без значения
576 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
578 Если (!ModelEditorOnlyData)
580   Завершает вызов без значения
583 Объявляет — const TArray<UDMMaterialSlot*>& Slots = ModelEditorOnlyData->GetSlots();
585 Если (Slots.Num() <= 1)
587   Завершает вызов без значения
590 Перебор — for (UDMMaterialSlot* CurrentSlot : Slots)
592   Если (Slot == CurrentSlot)
594     Переходит к следующей итерации — continue;
597   Если (CurrentSlot->GetLayers().IsEmpty())
599     Переходит к следующей итерации — continue;
602   Объявляет — const TArray<EDMMaterialPropertyType> SlotProperties = ModelEditorOnlyData->GetMaterialPropertiesForSlot(CurrentSlot);
604   Если (SlotProperties.Num() == 1)
606     Объявляет — static const FText SlotNameFormatTemplate = LOCTEXT("SlotAndProperty", "{0} [{1}]");
608     Объявляет — UDMMaterialProperty* MaterialProperty = ModelEditorOnlyData->GetMaterialProperty(SlotProperties[0]);
610     Если (ensure(MaterialProperty))
612       Вызывает AddSlotMenuEntry( EditorWidget->GetSlotEditorWidget(), InMenu, FText::Format(SlotNameFormatTemplate, CurrentSlot->GetDescription(), MaterialProperty->GetDescription()), CurrentSlot, SlotProperties[0] )
621   Иначе
623     Вызывает InMenu->AddMenuEntry( TEXT("Slot"), FToolMenuEntry::InitSubMenu( CurrentSlot->GetFName(), LOCTEXT("AddSlotStage2", "Add Slot Output"), LOCTEXT("AddSlotStageTooltip2", "Add a Material Stage based on the output of another Material Slot."), FNewToolMenuDelegate::CreateStatic(&AddLayerInputsMenu_Slot_Properties, CurrentSlot)) )
```

<a id="sym-878712"></a>

## FDMMaterialSlotLayerMenus::AddLayerMenu_Gradients

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 635 · function

```
void FDMMaterialSlotLayerMenus::AddLayerMenu_Gradients(UToolMenu * InMenu)
```

AST · строки 635–709

```
637 Если (!IsValid(InMenu))
639   Завершает вызов без значения
642 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
644 Если (!MenuContext)
646   Завершает вызов без значения
649 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = MenuContext->GetEditorWidget();
651 Если (!EditorWidget.IsValid())
653   Завершает вызов без значения
656 Объявляет — UDMMaterialSlot* Slot = EditorWidget->GetSlotEditorWidget()->GetSlot();
658 Если (!Slot)
660   Завершает вызов без значения
663 Объявляет — const TArray<TStrongObjectPtr<UClass>>& Gradients = UDMMaterialStageGradient::GetAvailableGradients();
665 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection( TEXT("Gradient"), LOCTEXT("Gradients", "Gradients") );
670 Перебор — for (const TStrongObjectPtr<UClass>& Gradient : Gradients)
672   Объявляет — UDMMaterialStageGradient* GradientCDO = Cast<UDMMaterialStageGradient>(Gradient->GetDefaultObject());
674   Если (!ensure(GradientCDO))
676     Переходит к следующей итерации — continue;
679   Объявляет — const FText MenuName = GradientCDO->GetDescription();
681   Вызывает NewSection.AddMenuEntry( GradientCDO->GetFName(), MenuName, LOCTEXT("ChangeGradientSourceTooltip", "Change the source of this stage to a Material Gradient."), GradientCDO->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot, GradientClass = TSubclassOf<UDMMaterialStageGradient>(Gradient.Get())] { UDMMaterialSlotFunctionLibrary::AddNewLayer_Gradient(Slot, GradientClass); } )) )
696 Вызывает NewSection.AddMenuEntry( TEXT("ColorAtlas"), LOCTEXT("AddColorAtlas", "Color Atlas"), LOCTEXT("AddColorAtlasTooltip", "Add a new Material Layer with a Color Atlas."), GetDefault<UDMMaterialValueColorAtlas>()->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot] { UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue(Slot, EDMValueType::VT_ColorAtlas); } )) )
```

<a id="sym-878713"></a>

## FDMMaterialSlotLayerMenus::AddLayerMenu_Gradients::__anon23ce94e60c02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 689 · function

```
FDMMaterialSlotLayerMenus::AddLayerMenu_Gradients::__anon23ce94e60c02
```

Лямбда AST · строки 689–691

```
688 Захват лямбды — [Slot, GradientClass = TSubclassOf<UDMMaterialStageGradient>(Gradient.Get())]
690 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_Gradient(Slot, GradientClass)
```

<a id="sym-878714"></a>

## FDMMaterialSlotLayerMenus::AddLayerMenu_Gradients::__anon23ce94e60d02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 704 · function

```
FDMMaterialSlotLayerMenus::AddLayerMenu_Gradients::__anon23ce94e60d02
```

Лямбда AST · строки 704–706

```
703 Захват лямбды — [Slot]
705 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue(Slot, EDMValueType::VT_ColorAtlas)
```

<a id="sym-878715"></a>

## FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 711 · function

```
void FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced(UToolMenu * InMenu)
```

AST · строки 711–840

```
713 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
715 Если (!IsValid(InMenu))
717   Завершает вызов без значения
720 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
722 Если (!MenuContext)
724   Завершает вызов без значения
727 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = MenuContext->GetEditorWidget();
729 Если (!EditorWidget.IsValid())
731   Завершает вызов без значения
734 Объявляет — UDMMaterialSlot* Slot = EditorWidget->GetSlotEditorWidget()->GetSlot();
736 Если (!Slot)
738   Завершает вызов без значения
741 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
743 Если (!ModelEditorOnlyData)
745   Завершает вызов без значения
748 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
750 Если (!MaterialModel)
752   Завершает вызов без значения
755 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection( TEXT("Advanced"), LOCTEXT("Advanced", "Advanced") );
760 Вызывает NewSection.AddMenuEntry( TEXT("Text"), LOCTEXT("AddText", "Text"), LOCTEXT("AddTextTooltip", "Add a Material Stage based on a Text Renderer."), GetDefault<UDMRenderTargetTextRenderer>()->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot] { UDMMaterialSlotFunctionLibrary::AddNewLayer_Renderer(Slot, TSubclassOf<UDMRenderTargetRenderer>(UDMRenderTargetTextRenderer::StaticClass())); } )) )
774 Вызывает NewSection.AddMenuEntry( TEXT("Widget"), LOCTEXT("AddWidget", "Widget"), LOCTEXT("AddWidgetTooltip", "Add a Material Stage based on a Widget Renderer."), GetDefault<UDMRenderTargetUMGWidgetRenderer>()->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot] { UDMMaterialSlotFunctionLibrary::AddNewLayer_Renderer(Slot, TSubclassOf<UDMRenderTargetRenderer>(UDMRenderTargetUMGWidgetRenderer::StaticClass())); } )) )
788 Вызывает NewSection.AddMenuEntry( TEXT("MaterialFunction"), LOCTEXT("AddMaterialFunction", "Material Function"), LOCTEXT("AddMaterialFunctionTooltip", "Add a new Material Layer based on a Material Function."), GetDefault<UDMMaterialStageFunction>()->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( Slot, [Slot] { UDMMaterialSlotFunctionLibrary::AddNewLayer_MaterialFunction(Slot); } )) )
802 Если (UE::DynamicMaterialEditor::bAdvancedSlotsEnabled)
804   Объявляет — bool bHasValidSlot = false;
805   Объявляет — const TArray<UDMMaterialSlot*>& Slots = ModelEditorOnlyData->GetSlots();
807   Перебор — for (UDMMaterialSlot* SlotIter : Slots)
809     Если (Slot == SlotIter)
811       Переходит к следующей итерации — continue;
814     Если (SlotIter->GetLayers().IsEmpty())
816       Переходит к следующей итерации — continue;
819     Объявляет — TArray<EDMMaterialPropertyType> SlotProperties = ModelEditorOnlyData->GetMaterialPropertiesForSlot(SlotIter);
821     Если (SlotProperties.IsEmpty())
823       Переходит к следующей итерации — continue;
826     Записывает в bHasValidSlot значение true
827     Выходит из ближайшего цикла или switch — break;
830   Если (bHasValidSlot)
832     Вызывает NewSection.AddSubMenu( TEXT("SlotOutput"), LOCTEXT("AddSlotStage", "Slot Output"), LOCTEXT("AddSlotStageTooltip", "Add a Material Stage based on the output of another Material Slot."), FNewToolMenuDelegate::CreateStatic(&AddLayerInputsMenu_Slots) )
```

<a id="sym-878716"></a>

## FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced::__anon23ce94e60e02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 768 · function

```
FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced::__anon23ce94e60e02
```

Лямбда AST · строки 768–770

```
767 Захват лямбды — [Slot]
769 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_Renderer(Slot, TSubclassOf<UDMRenderTargetRenderer>(UDMRenderTargetTextRenderer::StaticClass()))
```

<a id="sym-878717"></a>

## FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced::__anon23ce94e60f02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 782 · function

```
FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced::__anon23ce94e60f02
```

Лямбда AST · строки 782–784

```
781 Захват лямбды — [Slot]
783 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_Renderer(Slot, TSubclassOf<UDMRenderTargetRenderer>(UDMRenderTargetUMGWidgetRenderer::StaticClass()))
```

<a id="sym-878718"></a>

## FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced::__anon23ce94e61002

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.cpp, строка 796 · function

```
FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced::__anon23ce94e61002
```

Лямбда AST · строки 796–798

```
795 Захват лямбды — [Slot]
797 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer_MaterialFunction(Slot)
```

<a id="sym-878719"></a>

## FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 19 · prototype

```
TSharedRef<SWidget> FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget,UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0879.md#sym-878692)

<a id="sym-878720"></a>

## FDMMaterialSlotLayerMenus::AddAddLayerSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 21 · prototype

```
void FDMMaterialSlotLayerMenus::AddAddLayerSection(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0879.md#sym-878695)

<a id="sym-878721"></a>

## FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu_AddLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 24 · prototype

```
TSharedRef<SWidget> FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu_AddLayer(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878693)

<a id="sym-878722"></a>

## FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu_Layer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 26 · prototype

```
TSharedRef<SWidget> FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu_Layer(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget,UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0879.md#sym-878694)

<a id="sym-878723"></a>

## FDMMaterialSlotLayerMenus::AddLayerModifySection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 28 · prototype

```
void FDMMaterialSlotLayerMenus::AddLayerModifySection(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0879.md#sym-878701)

<a id="sym-878724"></a>

## FDMMaterialSlotLayerMenus::AddGlobalValueSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 30 · prototype

```
void FDMMaterialSlotLayerMenus::AddGlobalValueSection(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0879.md#sym-878703)

<a id="sym-878725"></a>

## FDMMaterialSlotLayerMenus::AddSlotMenuEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 32 · prototype

```
void FDMMaterialSlotLayerMenus::AddSlotMenuEntry(const TSharedPtr<SDMMaterialSlotEditor> InSlotWidget,UToolMenu * InMenu,const FText & InName,UDMMaterialSlot * InSourceSlot,EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878708)

<a id="sym-878726"></a>

## FDMMaterialSlotLayerMenus::AddLayerInputsMenu_Slot_Properties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 35 · prototype

```
void FDMMaterialSlotLayerMenus::AddLayerInputsMenu_Slot_Properties(UToolMenu * InMenu,UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0879.md#sym-878710)

<a id="sym-878727"></a>

## FDMMaterialSlotLayerMenus::AddLayerInputsMenu_Slots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 37 · prototype

```
void FDMMaterialSlotLayerMenus::AddLayerInputsMenu_Slots(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878711)

<a id="sym-878728"></a>

## FDMMaterialSlotLayerMenus::AddLayerMenu_Gradients

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 39 · prototype

```
void FDMMaterialSlotLayerMenus::AddLayerMenu_Gradients(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878712)

<a id="sym-878729"></a>

## FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotLayerMenus.h, строка 41 · prototype

```
void FDMMaterialSlotLayerMenus::AddLayerMenu_Advanced(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878715)

<a id="sym-878730"></a>

## FDMMaterialSlotMenus::MakeAddLayerButtonMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotMenus.cpp, строка 19 · function

```
TSharedRef<SWidget> FDMMaterialSlotMenus::MakeAddLayerButtonMenu(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget)
```

AST · строки 19–40

```
21 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
23 Если (!UToolMenus::Get()->IsMenuRegistered(SlotAddLayerMenuName))
25   Объявляет — UToolMenu* NewToolMenu = UDMMenuContext::GenerateContextMenuDefault(SlotAddLayerMenuName);
27   Если (!NewToolMenu)
29     Возвращает SNullWidget::NullWidget
32   Объявляет — FToolMenuSection& AddLayerSection = NewToolMenu->FindOrAddSection(TEXT("AddLayer"), LOCTEXT("AddLayer", "Add Layer"));
34   Вызывает AddLayerSection.AddDynamicEntry(TEXT("AddLayer"), FNewToolMenuSectionDelegate::CreateStatic(&FDMMaterialSlotLayerMenus::AddAddLayerSection))
37 Объявляет — FToolMenuContext MenuContext(UDMMenuContext::CreateEditor(InSlotWidget->GetEditorWidget()));
39 Возвращает UToolMenus::Get()->GenerateWidget(SlotAddLayerMenuName, MenuContext)
```

<a id="sym-878731"></a>

## FDMMaterialSlotMenus::MakeAddLayerButtonMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialSlotMenus.h, строка 14 · prototype

```
TSharedRef<SWidget> FDMMaterialSlotMenus::MakeAddLayerButtonMenu(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878730)

<a id="sym-878732"></a>

## FDMMaterialStageMenus::GenerateStageMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageMenus.cpp, строка 28 · function

```
TSharedRef<SWidget> FDMMaterialStageMenus::GenerateStageMenu(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget,const TSharedPtr<SDMMaterialStage> & InStageWidget)
```

AST · строки 28–54

```
31 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
33 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
35 Если (!ToolMenus->IsMenuRegistered(StageSettingsMenuName))
37   Объявляет — UToolMenu* NewToolMenu = UDMMenuContext::GenerateContextMenuDefault(StageSettingsMenuName);
39   Если (!NewToolMenu)
41     Возвращает SNullWidget::NullWidget
44   Объявляет — FToolMenuSection& ChangeSection = NewToolMenu->FindOrAddSection(StageSettingsSectionName, LOCTEXT("ModifyStage", "Modify Stage"));
45   Вызывает ChangeSection.AddDynamicEntry(StageSettingsSectionName, FNewToolMenuSectionDelegate::CreateStatic(&FDMMaterialStageMenus::AddStageSettingsSection))
47   Объявляет — FToolMenuSection& SourceSection = NewToolMenu->FindOrAddSection(StageSourceSectionName, LOCTEXT("ChangeStageSource", "Change Stage Source"));
48   Вызывает SourceSection.AddDynamicEntry(StageSourceSectionName, FNewToolMenuSectionDelegate::CreateStatic(&FDMMaterialStageMenus::AddStageSourceSection))
51 Объявляет — FToolMenuContext MenuContext(UDMMenuContext::CreateStage(InSlotWidget->GetEditorWidget(), InStageWidget));
53 Возвращает ToolMenus->GenerateWidget(StageSettingsMenuName, MenuContext)
```

<a id="sym-878733"></a>

## FDMMaterialStageMenus::AddStageSettingsSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageMenus.cpp, строка 56 · function

```
void FDMMaterialStageMenus::AddStageSettingsSection(FToolMenuSection & InSection)
```

AST · строки 56–139

```
58 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
60 Объявляет — const UDMMenuContext* const MenuContext = InSection.FindContext<UDMMenuContext>();
61 Если (!MenuContext)
63   Завершает вызов без значения
66 Объявляет — UDMMaterialStage* Stage = MenuContext->GetStage();
67 Если (!Stage)
69   Завершает вызов без значения
72 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
73 Если (!Layer)
75   Завершает вызов без значения
78 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
79 Если (!Slot)
81   Завершает вызов без значения
84 Объявляет — const EDMMaterialLayerStage StageType = Layer->GetStageType(Stage);
87 Объявляет — const bool bAllowRemoveLayer = Slot->CanRemoveLayer(Layer);
89 Вызывает InSection.InitSection(StageSettingsSectionName, LOCTEXT("MaterialStageMenu", "Stage Actions"), FToolMenuInsert())
91 Если (bAllowRemoveLayer)
93   Если (StageType == EDMMaterialLayerStage::Base)
95     Вызывает InSection.AddMenuEntry( TEXT("ToggleBase"), LOCTEXT("ToggleLayerBase", "Toggle Base"), LOCTEXT("ToggleLayerBaseTooltip", "Toggle the Layer Base.\n\nAlt+Shift+Left Click"), FSlateIcon(FDynamicMaterialEditorStyle::Get().GetStyleSetName(), TEXT("Icons.Stage.Enabled")), FUIAction(FExecuteAction::CreateWeakLambda( Layer, [Layer]() { FScopedTransaction Transaction(LOCTEXT("ToggleBaseStageEnabled", "Toggle Base Stage Enabled")); if (UDMMaterialStage* Stage = Layer->GetStage(EDMMaterialLayerStage::Base)) { Stage->Modify(); Stage->SetEnabled(!Stage->IsEnabled()); } } )) )
117 Если (StageType == EDMMaterialLayerStage::Mask)
119   Вызывает InSection.AddMenuEntry( TEXT("ToggleMask"), LOCTEXT("ToggleLayerMask", "Toggle Mask"), LOCTEXT("ToggleLayerMaskTooltip", "Toggle the Layer Mask.\n\nAlt+Shift+Left Click"), FSlateIcon(FDynamicMaterialEditorStyle::Get().GetStyleSetName(), TEXT("Icons.Stage.Enabled")), FUIAction(FExecuteAction::CreateWeakLambda( Layer, [Layer]() { FScopedTransaction Transaction(LOCTEXT("ToggleMaskStageEnabled", "Toggle Mask Stage Enabled")); if (UDMMaterialStage* Stage = Layer->GetStage(EDMMaterialLayerStage::Mask)) { Stage->Modify(); Stage->SetEnabled(!Stage->IsEnabled()); } } )) )
```

<a id="sym-878734"></a>

## FDMMaterialStageMenus::AddStageSettingsSection::__anon8de3cf7b0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageMenus.cpp, строка 103 · function

```
FDMMaterialStageMenus::AddStageSettingsSection::__anon8de3cf7b0102()
```

Лямбда AST · строки 103–111

```
102 Захват лямбды — [Layer]
104 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleBaseStageEnabled", "Toggle Base Stage Enabled"));
106 Если (UDMMaterialStage* Stage = Layer->GetStage(EDMMaterialLayerStage::Base))
108   Вызывает Stage->Modify()
109   Вызывает Stage->SetEnabled(!Stage->IsEnabled())
```

<a id="sym-878735"></a>

## FDMMaterialStageMenus::AddStageSettingsSection::__anon8de3cf7b0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageMenus.cpp, строка 127 · function

```
FDMMaterialStageMenus::AddStageSettingsSection::__anon8de3cf7b0202()
```

Лямбда AST · строки 127–135

```
126 Захват лямбды — [Layer]
128 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleMaskStageEnabled", "Toggle Mask Stage Enabled"));
130 Если (UDMMaterialStage* Stage = Layer->GetStage(EDMMaterialLayerStage::Mask))
132   Вызывает Stage->Modify()
133   Вызывает Stage->SetEnabled(!Stage->IsEnabled())
```

<a id="sym-878736"></a>

## FDMMaterialStageMenus::AddStageSourceSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageMenus.cpp, строка 141 · function

```
void FDMMaterialStageMenus::AddStageSourceSection(FToolMenuSection & InSection)
```

AST · строки 141–148

```
143 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
145 Вызывает InSection.InitSection(StageSourceSectionName, LOCTEXT("MaterialStageSource", "Change Stage Source"), FToolMenuInsert())
147 Вызывает FDMMaterialStageSourceMenus::CreateChangeMaterialStageSource(InSection)
```

<a id="sym-878737"></a>

## FDMMaterialStageMenus::GenerateStageMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageMenus.h, строка 16 · prototype

```
TSharedRef<SWidget> FDMMaterialStageMenus::GenerateStageMenu(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget,const TSharedPtr<SDMMaterialStage> & InStageWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878732)

<a id="sym-878738"></a>

## FDMMaterialStageMenus::AddStageSettingsSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageMenus.h, строка 19 · prototype

```
void FDMMaterialStageMenus::AddStageSettingsSection(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0879.md#sym-878733)

<a id="sym-878739"></a>

## FDMMaterialStageMenus::AddStageSourceSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageMenus.h, строка 21 · prototype

```
void FDMMaterialStageMenus::AddStageSourceSection(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0879.md#sym-878736)

<a id="sym-878740"></a>

## FDMMaterialStageSourceMenus::MakeChangeSourceMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 52 · function

```
TSharedRef<SWidget> FDMMaterialStageSourceMenus::MakeChangeSourceMenu(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget,const TSharedPtr<SDMMaterialStage> & InStageWidget)
```

AST · строки 52–74

```
54 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
56 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
58 Если (!ToolMenus->IsMenuRegistered(ChangeStageSourceMenuName))
60   Объявляет — UToolMenu* const NewToolMenu = UDMMenuContext::GenerateContextMenuDefault(ChangeStageSourceMenuName);
62   Если (!NewToolMenu)
64     Возвращает SNullWidget::NullWidget
67   Объявляет — FToolMenuSection& NewSection = NewToolMenu->FindOrAddSection(TEXT("ChangeStageSource"), LOCTEXT("ChangeStageSource", "Change Stage Source"));
68   Вызывает NewSection.AddDynamicEntry(TEXT("ChangeStageSource"), FNewToolMenuSectionDelegate::CreateStatic(&CreateChangeMaterialStageSource))
71 Объявляет — FToolMenuContext MenuContext(UDMMenuContext::CreateStage(InSlotWidget->GetEditorWidget(), InStageWidget));
73 Возвращает ToolMenus->GenerateWidget(ChangeStageSourceMenuName, MenuContext)
```

<a id="sym-878741"></a>

## FDMMaterialStageSourceMenus::CreateSourceMenuTree

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 76 · function

```
void FDMMaterialStageSourceMenus::CreateSourceMenuTree(TFunction<void (EDMExpressionMenu Menu,TArray<UDMMaterialStageExpression * > & SubmenuExpressionList)> InCallback,const TArray<TStrongObjectPtr<UClass>> & InAllExpressions)
```

AST · строки 76–124

```
78 Объявляет — TMap<EDMExpressionMenu, TArray<UDMMaterialStageExpression*>> MenuMap;
80 Перебор — for (const TStrongObjectPtr<UClass>& Class : InAllExpressions)
82   Объявляет — TSubclassOf<UDMMaterialStageExpression> ExpressionClass = Class.Get();
83   Если (!ExpressionClass.Get())
85     Переходит к следующей итерации — continue;
88   Объявляет — UDMMaterialStageExpression* ExpressionCDO = Cast<UDMMaterialStageExpression>(ExpressionClass->GetDefaultObject(true));
89   Если (!ExpressionCDO)
91     Переходит к следующей итерации — continue;
94   Объявляет — const TArray<EDMExpressionMenu>& Menus = ExpressionCDO->GetMenus();
95   Перебор — for (EDMExpressionMenu Menu : Menus)
97     Вызывает MenuMap.FindOrAdd(Menu).Add(ExpressionCDO)
101 Объявляет — auto CreateMenu = [&InCallback, &MenuMap](EDMExpressionMenu Menu) { TArray<UDMMaterialStageExpression*>* ExpressionListPtr = MenuMap.Find(Menu); if (!ExpressionListPtr || ExpressionListPtr->IsEmpty()) { return; } InCallback(Menu, *ExpressionListPtr); };
113 Вызывает CreateMenu(EDMExpressionMenu::Texture)
114 Вызывает CreateMenu(EDMExpressionMenu::Math)
115 Вызывает CreateMenu(EDMExpressionMenu::Geometry)
116 Вызывает CreateMenu(EDMExpressionMenu::Object)
117 Вызывает CreateMenu(EDMExpressionMenu::WorldSpace)
118 Вызывает CreateMenu(EDMExpressionMenu::Time)
119 Вызывает CreateMenu(EDMExpressionMenu::Camera)
120 Вызывает CreateMenu(EDMExpressionMenu::Particle)
121 Вызывает CreateMenu(EDMExpressionMenu::Decal)
122 Вызывает CreateMenu(EDMExpressionMenu::Landscape)
123 Вызывает CreateMenu(EDMExpressionMenu::Other)
```

<a id="sym-878742"></a>

## FDMMaterialStageSourceMenus::CreateSourceMenuTree::__anon1a9342ac0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 102 · function

```
FDMMaterialStageSourceMenus::CreateSourceMenuTree::__anon1a9342ac0102(EDMExpressionMenu Menu)
```

Лямбда AST · строки 102–111

```
101 Захват лямбды — [&InCallback, &MenuMap]
103 Объявляет — TArray<UDMMaterialStageExpression*>* ExpressionListPtr = MenuMap.Find(Menu);
105 Если (!ExpressionListPtr || ExpressionListPtr->IsEmpty())
107   Завершает вызов без значения
110 Вызывает InCallback(Menu, *ExpressionListPtr)
```

<a id="sym-878743"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewLocalValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 126 · function

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewLocalValues(UToolMenu * InMenu)
```

AST · строки 126–219

```
128 Если (!ensure(IsValid(InMenu)))
130   Завершает вызов без значения
133 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
135 Если (!ensure(MenuContext))
137   Завершает вызов без значения
140 Объявляет — UDMMaterialStage* Stage = MenuContext->GetStage();
142 Если (!Stage)
144   Завершает вызов без значения
147 Перебор — for (EDMValueType ValueType : UDMValueDefinitionLibrary::GetValueTypes())
149   Объявляет — static const FText NameTooltipFormat = LOCTEXT("ChangeSourceNewValueSourceTooltipTemplate", "Add a new {0} Value and use it as the source of this stage.");
151   Объявляет — const FText Name = UDMValueDefinitionLibrary::GetValueDefinition(ValueType).GetDisplayName();
152   Объявляет — const FText FormattedTooltip = FText::Format(NameTooltipFormat, Name);
154   Объявляет — const FSlateIcon ValueIcon = UDMValueDefinitionLibrary::GetValueIcon(ValueType);
156   Вызывает InMenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry(NAME_None, Name, FormattedTooltip, ValueIcon, FUIAction( FExecuteAction::CreateWeakLambda( MenuContext, [ValueType, MenuContext]() { UDMMaterialStage* const Stage = MenuContext->GetStage(); if (!Stage) { return; } UDMMaterialStageSource* const StageSource = Stage->GetSource(); if (!StageSource) { return; } if (StageSource->IsA<UDMMaterialStageBlend>()) { const int32 OutputChannel = ValueType == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::THREE_CHANNELS : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL; FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source")); Stage->Modify(); UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, ValueType, OutputChannel ); } else if (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>()) { const int32 OutputChannel = ValueType == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::FOURTH_CHANNEL : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL; FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source")); Stage->Modify(); UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, ValueType, OutputChannel ); } else { ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName()); } }) ) ))
```

<a id="sym-878744"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewLocalValues::__anon1a9342ac0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 164 · function

```
FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewLocalValues::__anon1a9342ac0202()
```

Лямбда AST · строки 164–215

```
163 Захват лямбды — [ValueType, MenuContext]
165 Объявляет — UDMMaterialStage* const Stage = MenuContext->GetStage();
166 Если (!Stage)
168   Завершает вызов без значения
171 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
172 Если (!StageSource)
174   Завершает вызов без значения
177 Если (StageSource->IsA<UDMMaterialStageBlend>())
179   Объявляет — const int32 OutputChannel = ValueType == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::THREE_CHANNELS : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL;
183   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
184   Вызывает Stage->Modify()
186   Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, ValueType, OutputChannel )
194 Иначе
194   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
196     Объявляет — const int32 OutputChannel = ValueType == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::FOURTH_CHANNEL : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL;
200     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
201     Вызывает Stage->Modify()
203     Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, ValueType, OutputChannel )
211   Иначе
213     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878745"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_GlobalValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 221 · function

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_GlobalValues(UToolMenu * InMenu)
```

AST · строки 221–316

```
223 Если (!ensure(IsValid(InMenu)))
225   Завершает вызов без значения
228 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
229 Если (!ensure(MenuContext))
231   Завершает вызов без значения
234 Объявляет — UDynamicMaterialModel* MaterialModel = MenuContext->GetPreviewModel();
235 Если (!ensure(MaterialModel))
237   Завершает вызов без значения
240 Объявляет — const TArray<UDMMaterialValue*>& Values = MaterialModel->GetValues();
242 Если (Values.IsEmpty())
244   Завершает вызов без значения
247 Перебор — for (UDMMaterialValue* Value : Values)
249   Если (!IsValid(Value))
251     Переходит к следующей итерации — continue;
254   Вызывает InMenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry(NAME_None, Value->GetDescription(), LOCTEXT("ChangeSourceValueSourceTooltip2", "Change the source of this stage to this Material Value."), Value->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( MenuContext, [MenuContext, Value]() { UDMMaterialStage* const Stage = MenuContext->GetStage(); if (!Stage) { return; } UDMMaterialStageSource* const StageSource = Stage->GetSource(); if (!StageSource) { return; } if (StageSource->IsA<UDMMaterialStageBlend>()) { const int32 OutputChannel = Value->GetType() == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::THREE_CHANNELS : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL; FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source")); Stage->Modify(); UDMMaterialStageInputValue::ChangeStageInput_Value( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, Value, OutputChannel ); } else if (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>()) { const int32 OutputChannel = Value->GetType() == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::FOURTH_CHANNEL : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL; FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source")); Stage->Modify(); UDMMaterialStageInputValue::ChangeStageInput_Value( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, Value, OutputChannel ); } else { ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName()); } }) ) ))
```

<a id="sym-878746"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_GlobalValues::__anon1a9342ac0302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 261 · function

```
FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_GlobalValues::__anon1a9342ac0302()
```

Лямбда AST · строки 261–312

```
260 Захват лямбды — [MenuContext, Value]
262 Объявляет — UDMMaterialStage* const Stage = MenuContext->GetStage();
263 Если (!Stage)
265   Завершает вызов без значения
268 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
269 Если (!StageSource)
271   Завершает вызов без значения
274 Если (StageSource->IsA<UDMMaterialStageBlend>())
276   Объявляет — const int32 OutputChannel = Value->GetType() == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::THREE_CHANNELS : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL;
280   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
281   Вызывает Stage->Modify()
283   Вызывает UDMMaterialStageInputValue::ChangeStageInput_Value( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, Value, OutputChannel )
291 Иначе
291   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
293     Объявляет — const int32 OutputChannel = Value->GetType() == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::FOURTH_CHANNEL : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL;
297     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
298     Вызывает Stage->Modify()
300     Вызывает UDMMaterialStageInputValue::ChangeStageInput_Value( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, Value, OutputChannel )
308   Иначе
310     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878747"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewGlobalValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 318 · function

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewGlobalValues(UToolMenu * InMenu)
```

AST · строки 318–409

```
320 Если (!ensure(IsValid(InMenu)))
322   Завершает вызов без значения
325 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
326 Если (!ensure(MenuContext))
328   Завершает вызов без значения
331 Объявляет — UDMMaterialStage* Stage = MenuContext->GetStage();
332 Если (!Stage)
334   Завершает вызов без значения
337 Перебор — for (EDMValueType ValueType : UDMValueDefinitionLibrary::GetValueTypes())
339   Объявляет — static const FText NameTooltipFormat = LOCTEXT("ChangeSourceNewValueSourceTooltipTemplate", "Add a new {0} Value and use it as the source of this stage.");
341   Объявляет — const FText Name = UDMValueDefinitionLibrary::GetValueDefinition(ValueType).GetDisplayName();
342   Объявляет — const FText FormattedTooltip = FText::Format(NameTooltipFormat, Name);
344   Объявляет — const FSlateIcon ValueIcon = UDMValueDefinitionLibrary::GetValueIcon(ValueType);
346   Вызывает InMenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry(NAME_None, Name, FormattedTooltip, ValueIcon, FUIAction( FExecuteAction::CreateWeakLambda( MenuContext, [ValueType, MenuContext]() { UDMMaterialStage* const Stage = MenuContext->GetStage(); if (!Stage) { return; } UDMMaterialStageSource* const StageSource = Stage->GetSource(); if (!StageSource) { return; } if (StageSource->IsA<UDMMaterialStageBlend>()) { const int32 OutputChannel = ValueType == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::THREE_CHANNELS : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL; FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source")); Stage->Modify(); UDMMaterialStageInputValue::ChangeStageInput_NewValue( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, ValueType, OutputChannel ); } else if (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>()) { const int32 OutputChannel = ValueType == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::FOURTH_CHANNEL : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL; FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source")); Stage->Modify(); UDMMaterialStageInputValue::ChangeStageInput_NewValue( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, ValueType, OutputChannel ); } else { ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName()); } }) ) ))
```

<a id="sym-878748"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewGlobalValues::__anon1a9342ac0402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 354 · function

```
FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewGlobalValues::__anon1a9342ac0402()
```

Лямбда AST · строки 354–405

```
353 Захват лямбды — [ValueType, MenuContext]
355 Объявляет — UDMMaterialStage* const Stage = MenuContext->GetStage();
356 Если (!Stage)
358   Завершает вызов без значения
361 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
362 Если (!StageSource)
364   Завершает вызов без значения
367 Если (StageSource->IsA<UDMMaterialStageBlend>())
369   Объявляет — const int32 OutputChannel = ValueType == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::THREE_CHANNELS : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL;
373   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
374   Вызывает Stage->Modify()
376   Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewValue( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, ValueType, OutputChannel )
384 Иначе
384   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
386     Объявляет — const int32 OutputChannel = ValueType == EDMValueType::VT_ColorAtlas ? FDMMaterialStageConnectorChannel::FOURTH_CHANNEL : FDMMaterialStageConnectorChannel::WHOLE_CHANNEL;
390     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
391     Вызывает Stage->Modify()
393     Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewValue( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, ValueType, OutputChannel )
401   Иначе
403     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878749"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slot_Properties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 411 · function

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slot_Properties(UToolMenu * InMenu,UDMMaterialSlot * InSlot)
```

AST · строки 411–530

```
413 Если (!ensure(IsValid(InMenu)))
415   Завершает вызов без значения
418 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
419 Если (!ensure(MenuContext))
421   Завершает вызов без значения
424 Объявляет — UDMMaterialStage* Stage = MenuContext->GetStage();
425 Если (!Stage)
427   Завершает вызов без значения
430 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
431 Если (!Layer)
433   Завершает вызов без значения
436 Если (!IsValid(InSlot) || Layer->GetSlot() != InSlot)
438   Завершает вызов без значения
441 Объявляет — UDynamicMaterialModelBase* MaterialModel = MenuContext->GetPreviewModelBase();
442 Если (!MaterialModel)
444   Завершает вызов без значения
447 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
448 Если (!ModelEditorOnlyData)
450   Завершает вызов без значения
453 Перебор — for (EDMMaterialPropertyType Property : ModelEditorOnlyData->GetMaterialPropertiesForSlot(InSlot))
455   Объявляет — UDMMaterialProperty* PropertyObj = ModelEditorOnlyData->GetMaterialProperty(Property);
457   Если (ensure(PropertyObj))
459     Вызывает InMenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry(NAME_None, PropertyObj->GetDescription(), LOCTEXT("ChangeSourceSlotSourceTooltip3", "Change the source of this stage to the output from this Material Slot's Property."), FSlateIcon(), FUIAction(FExecuteAction::CreateWeakLambda( MenuContext, [MenuContext, Property]() { UDMMaterialStage* const Stage = MenuContext->GetStage(); if (!Stage) { return; } UDMMaterialStageSource* const StageSource = Stage->GetSource(); if (!StageSource) { return; } UDMMaterialLayerObject* Layer = Stage->GetLayer(); if (!Layer) { return; } UDMMaterialSlot* Slot = Layer->GetSlot(); if (!Slot) { return; } if (StageSource->IsA<UDMMaterialStageBlend>()) { FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source")); Stage->Modify(); UDMMaterialStageInputSlot::ChangeStageInput_Slot( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, Slot, Property, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL ); } else if (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>()) { FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source")); Stage->Modify(); UDMMaterialStageInputSlot::ChangeStageInput_Slot( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, Slot, Property, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL ); } else { ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName()); } }) ) ))
```

<a id="sym-878750"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slot_Properties::__anon1a9342ac0502

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 466 · function

```
FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slot_Properties::__anon1a9342ac0502()
```

Лямбда AST · строки 466–525

```
465 Захват лямбды — [MenuContext, Property]
467 Объявляет — UDMMaterialStage* const Stage = MenuContext->GetStage();
468 Если (!Stage)
470   Завершает вызов без значения
473 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
474 Если (!StageSource)
476   Завершает вызов без значения
479 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
480 Если (!Layer)
482   Завершает вызов без значения
485 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
486 Если (!Slot)
488   Завершает вызов без значения
491 Если (StageSource->IsA<UDMMaterialStageBlend>())
493   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
494   Вызывает Stage->Modify()
496   Вызывает UDMMaterialStageInputSlot::ChangeStageInput_Slot( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, Slot, Property, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
506 Иначе
506   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
508     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
509     Вызывает Stage->Modify()
511     Вызывает UDMMaterialStageInputSlot::ChangeStageInput_Slot( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, Slot, Property, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
521   Иначе
523     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878751"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 532 · function

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots(UToolMenu * InMenu)
```

AST · строки 532–688

```
534 Если (!ensure(IsValid(InMenu)))
536   Завершает вызов без значения
539 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
540 Если (!ensure(MenuContext))
542   Завершает вызов без значения
545 Объявляет — UDMMaterialStage* Stage = MenuContext->GetStage();
546 Если (!Stage)
548   Завершает вызов без значения
551 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
552 Если (!Layer)
554   Завершает вызов без значения
557 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
558 Если (!Slot)
560   Завершает вызов без значения
563 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = MenuContext->GetPreviewModelBase();
564 Если (!MaterialModelBase)
566   Завершает вызов без значения
569 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModelBase);
570 Если (!MaterialModelBase)
572   Завершает вызов без значения
575 Объявляет — const TArray<UDMMaterialSlot*>& Slots = ModelEditorOnlyData->GetSlots();
576 Если (Slots.Num() <= 1)
578   Завершает вызов без значения
581 Перебор — for (UDMMaterialSlot* CurrentSlot : Slots)
583   Если (CurrentSlot == Slot)
585     Переходит к следующей итерации — continue;
588   Если (CurrentSlot->GetLayers().IsEmpty())
590     Переходит к следующей итерации — continue;
593   Объявляет — TArray<EDMMaterialPropertyType> SlotProperties = ModelEditorOnlyData->GetMaterialPropertiesForSlot(CurrentSlot);
594   Если (SlotProperties.IsEmpty())
596     Переходит к следующей итерации — continue;
599   Если (SlotProperties.Num() == 1)
601     Объявляет — static const FText SlotNameFormatTemplate = LOCTEXT("SlotAndProperty", "{0} [{1}]");
603     Объявляет — UDMMaterialProperty* PropertyObj = ModelEditorOnlyData->GetMaterialProperty(SlotProperties[0]);
605     Если (ensure(PropertyObj))
607       Вызывает InMenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry(NAME_None, FText::Format(SlotNameFormatTemplate, CurrentSlot->GetDescription(), PropertyObj->GetDescription()), LOCTEXT("ChangeSourceSlotSourceTooltip3", "Change the source of this stage to the output from this Material Slot's Property."), FSlateIcon(), FUIAction(FExecuteAction::CreateWeakLambda( CurrentSlot, [CurrentSlot, SlotProperty = SlotProperties[0], MenuContext]() { if (!IsValid(MenuContext)) { return; } UDMMaterialStage* const Stage = MenuContext->GetStage(); if (!Stage) { return; } UDMMaterialStageSource* const StageSource = Stage->GetSource(); if (!StageSource) { return; } if (StageSource->IsA<UDMMaterialStageBlend>()) { FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source")); Stage->Modify(); UDMMaterialStageInputSlot::ChangeStageInput_Slot( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, CurrentSlot, SlotProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL ); } else if (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>()) { FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source")); Stage->Modify(); UDMMaterialStageInputSlot::ChangeStageInput_Slot( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, CurrentSlot, SlotProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL ); } else { ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName()); } }) ) ))
671   Иначе
673     Объявляет — FToolMenuSection& NewSection = InMenu->FindOrAddSection("ChangeSourceSlotTooltip", LOCTEXT("ChangeSourceSlot", "Change Source Slot"));
674     Вызывает NewSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateWeakLambda( CurrentSlot, [CurrentSlot](FToolMenuSection& InSection) { InSection.AddSubMenu( NAME_None, CurrentSlot->GetDescription(), LOCTEXT("ChangeSourceSlotTooltip", "Change the source of this stage to the output from another Material Slot."), FNewToolMenuDelegate::CreateLambda([CurrentSlot](UToolMenu* InMenu) { GenerateChangeSourceMenu_Slot_Properties(InMenu, CurrentSlot); }) ); }))
```

<a id="sym-878752"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots::__anon1a9342ac0602

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 614 · function

```
FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots::__anon1a9342ac0602()
```

Лямбда AST · строки 614–666

```
613 Захват лямбды — [CurrentSlot, SlotProperty = SlotProperties[0], MenuContext]
615 Если (!IsValid(MenuContext))
617   Завершает вызов без значения
620 Объявляет — UDMMaterialStage* const Stage = MenuContext->GetStage();
621 Если (!Stage)
623   Завершает вызов без значения
626 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
627 Если (!StageSource)
629   Завершает вызов без значения
632 Если (StageSource->IsA<UDMMaterialStageBlend>())
634   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
635   Вызывает Stage->Modify()
637   Вызывает UDMMaterialStageInputSlot::ChangeStageInput_Slot( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, CurrentSlot, SlotProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
647 Иначе
647   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
649     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
650     Вызывает Stage->Modify()
652     Вызывает UDMMaterialStageInputSlot::ChangeStageInput_Slot( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, CurrentSlot, SlotProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
662   Иначе
664     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878753"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots::__anon1a9342ac0702

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 678 · function

```
FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots::__anon1a9342ac0702(FToolMenuSection& InSection)
```

Лямбда AST · строки 678–685

```
677 Захват лямбды — [CurrentSlot]
679 Вызывает InSection.AddSubMenu( NAME_None, CurrentSlot->GetDescription(), LOCTEXT("ChangeSourceSlotTooltip", "Change the source of this stage to the output from another Material Slot."), FNewToolMenuDelegate::CreateLambda([CurrentSlot](UToolMenu* InMenu) { GenerateChangeSourceMenu_Slot_Properties(InMenu, CurrentSlot); }) )
```

<a id="sym-878754"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots::__anon1a9342ac0702::__anon1a9342ac0802

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 683 · function

```
FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots::__anon1a9342ac0702::__anon1a9342ac0802(UToolMenu* InMenu)
```

Лямбда AST · строки 683–683

```
683 Захват лямбды — [CurrentSlot]
683 Вызывает GenerateChangeSourceMenu_Slot_Properties(InMenu, CurrentSlot)
```

<a id="sym-878755"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Gradients

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 690 · function

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Gradients(UToolMenu * const InMenu)
```

AST · строки 690–788

```
692 Если (!ensure(IsValid(InMenu)))
694   Завершает вызов без значения
697 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
698 Если (!ensure(MenuContext))
700   Завершает вызов без значения
703 Объявляет — const TArray<TStrongObjectPtr<UClass>>& Gradients = UDMMaterialStageGradient::GetAvailableGradients();
704 Если (Gradients.IsEmpty())
706   Завершает вызов без значения
709 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection( TEXT("Gradient"), LOCTEXT("Gradients", "Gradients") );
714 Перебор — for (TStrongObjectPtr<UClass> GradientClass : Gradients)
716   Объявляет — UDMMaterialStageGradient* GradientCDO = Cast<UDMMaterialStageGradient>(GradientClass->GetDefaultObject());
718   Если (ensure(GradientCDO))
720     Объявляет — const FText MenuName = GradientCDO->GetDescription();
722     Вызывает NewSection.AddMenuEntry( GradientCDO->GetFName(), MenuName, LOCTEXT("ChangeSourceGradientTooltip", "Change the source of this stage to a Material Gradient."), GradientCDO->GetComponentIcon(), FUIAction(FExecuteAction::CreateWeakLambda( MenuContext, [MenuContext, GradientClass]() { UDMMaterialStage* const Stage = MenuContext->GetStage(); if (!Stage) { return; } UDMMaterialStageSource* const StageSource = Stage->GetSource(); if (!StageSource) { return; } if (StageSource->IsA<UDMMaterialStageBlend>()) { FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source")); Stage->Modify(); UDMMaterialStageInputGradient::ChangeStageInput_Gradient( Stage, GradientClass.Get(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL ); } else if (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>()) { FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source")); Stage->Modify(); UDMMaterialStageInputGradient::ChangeStageInput_Gradient( Stage, GradientClass.Get(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL ); } else { ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName()); } }) ))
776 Вызывает NewSection.AddMenuEntry( TEXT("ColorAtlas"), LOCTEXT("ChangeSourceColorAtlas", "Color Atlas"), LOCTEXT("ChangeSourceColorAtlasTooltip", "Change the source of this stage to a Color Atlas."), GetDefault<UDMMaterialValueColorAtlas>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateStatic( &ChangeSourceToColorAtlasFromContext, MenuContext ) ) )
```

<a id="sym-878756"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Gradients::__anon1a9342ac0902

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 730 · function

```
FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Gradients::__anon1a9342ac0902()
```

Лямбда AST · строки 730–771

```
729 Захват лямбды — [MenuContext, GradientClass]
731 Объявляет — UDMMaterialStage* const Stage = MenuContext->GetStage();
732 Если (!Stage)
734   Завершает вызов без значения
737 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
738 Если (!StageSource)
740   Завершает вызов без значения
743 Если (StageSource->IsA<UDMMaterialStageBlend>())
745   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
746   Вызывает Stage->Modify()
748   Вызывает UDMMaterialStageInputGradient::ChangeStageInput_Gradient( Stage, GradientClass.Get(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
755 Иначе
755   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
757     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
758     Вызывает Stage->Modify()
759     Вызывает UDMMaterialStageInputGradient::ChangeStageInput_Gradient( Stage, GradientClass.Get(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
767   Иначе
769     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878757"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Advanced

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 790 · function

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Advanced(UToolMenu * const InMenu)
```

AST · строки 790–900

```
792 Если (!ensure(IsValid(InMenu)))
794   Завершает вызов без значения
797 Объявляет — UDMMenuContext* MenuContext = InMenu->FindContext<UDMMenuContext>();
798 Если (!ensure(MenuContext))
800   Завершает вызов без значения
803 Объявляет — UDMMaterialSlot* Slot = MenuContext->GetSlot();
805 Объявляет — UDynamicMaterialModel* MaterialModel = MenuContext->GetPreviewModel();
807 Если (!ensure(MaterialModel))
809   Завершает вызов без значения
812 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
814 Если (!ensure(ModelEditorOnlyData))
816   Завершает вызов без значения
819 Объявляет — FToolMenuSection& NewSection = InMenu->FindOrAddSection( NAME_None, LOCTEXT("Advanced", "Advanced") );
824 Вызывает NewSection.AddMenuEntry("Text", LOCTEXT("ChangeSourceText", "Text"), LOCTEXT("ChangeSourceTextTooltip", "Change the source of this stage to a Text Renderer."), GetDefault<UDMRenderTargetTextRenderer>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateStatic( &ChangeSourceToTextFromContext, MenuContext ) ) )
836 Вызывает NewSection.AddMenuEntry("Widget", LOCTEXT("ChangeSourceWidget", "Widget"), LOCTEXT("ChangeSourceWidgetTooltip", "Change the source of this stage to a Widget Renderer."), GetDefault<UDMRenderTargetUMGWidgetRenderer>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateStatic( &ChangeSourceToWidgetFromContext, MenuContext ) ) )
848 Вызывает NewSection.AddMenuEntry("MaterialFunction", LOCTEXT("ChangeSourceMaterialFunction", "Material Function"), LOCTEXT("ChangeSourceMaterialFunctionTooltip", "Change the source of this stage to a Material Function."), GetDefault<UDMMaterialStageFunction>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateStatic( &ChangeSourceToMaterialFunctionFromContext, MenuContext ) ) )
860 Если (UE::DynamicMaterialEditor::bAdvancedSlotsEnabled)
862   Объявляет — bool bHasValidSlot = false;
864   Если (UE::DynamicMaterialEditor::bAdvancedSlotsEnabled)
866     Объявляет — const TArray<UDMMaterialSlot*>& Slots = ModelEditorOnlyData->GetSlots();
868     Перебор — for (UDMMaterialSlot* SlotIter : Slots)
870       Если (SlotIter == Slot)
872         Переходит к следующей итерации — continue;
875       Если (SlotIter->GetLayers().IsEmpty())
877         Переходит к следующей итерации — continue;
880       Записывает в bHasValidSlot значение true
881       Выходит из ближайшего цикла или switch — break;
885   Если (bHasValidSlot)
887     Вызывает NewSection.AddDynamicEntry( NAME_None, FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { InSection.AddSubMenu("SlotOutput", LOCTEXT("ChangeSourceSlotOuptut", "Slot Output"), LOCTEXT("ChangeSourceSlotOutputTooltip", "Change the source of this stage to the output from another Material Slot."), FNewToolMenuDelegate::CreateStatic(&GenerateChangeSourceMenu_Slots) ); }))
```

<a id="sym-878758"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Advanced::__anon1a9342ac0a02

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 891 · function

```
FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Advanced::__anon1a9342ac0a02(FToolMenuSection& InSection)
```

Лямбда AST · строки 891–897

```
890 Захват лямбды — []
892 Вызывает InSection.AddSubMenu("SlotOutput", LOCTEXT("ChangeSourceSlotOuptut", "Slot Output"), LOCTEXT("ChangeSourceSlotOutputTooltip", "Change the source of this stage to the output from another Material Slot."), FNewToolMenuDelegate::CreateStatic(&GenerateChangeSourceMenu_Slots) )
```

<a id="sym-878759"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToTextureSampleFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 902 · function

```
void FDMMaterialStageSourceMenus::ChangeSourceToTextureSampleFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 902–955

```
904 Если (!IsValid(InMenuContext))
906   Завершает вызов без значения
909 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
911 Если (!Stage)
913   Завершает вызов без значения
916 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
918 Если (!StageSource)
920   Завершает вызов без значения
923 Если (StageSource->IsA<UDMMaterialStageBlend>())
925   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
926   Вызывает Stage->Modify()
928   Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::THREE_CHANNELS )
937 Иначе
937   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
939     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
940     Вызывает Stage->Modify()
942     Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
951   Иначе
953     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878760"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToNoiseFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 957 · function

```
void FDMMaterialStageSourceMenus::ChangeSourceToNoiseFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 957–1010

```
959 Если (!IsValid(InMenuContext))
961   Завершает вызов без значения
964 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
966 Если (!Stage)
968   Завершает вызов без значения
971 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
973 Если (!StageSource)
975   Завершает вызов без значения
978 Если (StageSource->IsA<UDMMaterialStageBlend>())
980   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
981   Вызывает Stage->Modify()
983   Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionWorldPositionNoise::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::THREE_CHANNELS )
992 Иначе
992   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
994     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
995     Вызывает Stage->Modify()
997     Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionWorldPositionNoise::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
1006   Иначе
1008     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878761"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToSolidColorRGBFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 1012 · function

```
void FDMMaterialStageSourceMenus::ChangeSourceToSolidColorRGBFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 1012–1063

```
1014 Если (!IsValid(InMenuContext))
1016   Завершает вызов без значения
1019 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
1021 Если (!Stage)
1023   Завершает вызов без значения
1026 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
1028 Если (!StageSource)
1030   Завершает вызов без значения
1033 Если (StageSource->IsA<UDMMaterialStageBlend>())
1035   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
1036   Вызывает Stage->Modify()
1038   Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Float3_RGB, FDMMaterialStageConnectorChannel::THREE_CHANNELS )
1046 Иначе
1046   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
1048     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
1049     Вызывает Stage->Modify()
1051     Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Float3_RGB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
1059   Иначе
1061     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878762"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToColorAtlasFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 1065 · function

```
void FDMMaterialStageSourceMenus::ChangeSourceToColorAtlasFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 1065–1116

```
1067 Если (!IsValid(InMenuContext))
1069   Завершает вызов без значения
1072 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
1074 Если (!Stage)
1076   Завершает вызов без значения
1079 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
1081 Если (!StageSource)
1083   Завершает вызов без значения
1086 Если (StageSource->IsA<UDMMaterialStageBlend>())
1088   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
1089   Вызывает Stage->Modify()
1091   Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_ColorAtlas, FDMMaterialStageConnectorChannel::THREE_CHANNELS )
1099 Иначе
1099   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
1101     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
1102     Вызывает Stage->Modify()
1104     Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_ColorAtlas, FDMMaterialStageConnectorChannel::FOURTH_CHANNEL )
1112   Иначе
1114     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878763"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToTextureSampleEdgeColorFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 1118 · function

```
void FDMMaterialStageSourceMenus::ChangeSourceToTextureSampleEdgeColorFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 1118–1183

```
1120 Если (!IsValid(InMenuContext))
1122   Завершает вызов без значения
1125 Объявляет — UDMMaterialStageSource* const StageSource = InMenuContext->GetStageSource();
1127 Если (!StageSource)
1129   Завершает вызов без значения
1132 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
1134 Если (!Stage)
1136   Завершает вызов без значения
1139 Объявляет — UDMMaterialLayerObject* const Layer = Stage->GetLayer();
1141 Если (!Layer)
1143   Завершает вызов без значения
1146 Если (StageSource->IsA<UDMMaterialStageBlend>())
1148   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
1149   Вызывает Stage->Modify()
1151   Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSampleEdgeColor::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::THREE_CHANNELS )
1160 Иначе
1160   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
1162     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
1163     Вызывает Stage->Modify()
1165     Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSampleEdgeColor::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
1174   Иначе
1176     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
1179 Если (UDMMaterialStage* MaskStage = Layer->GetStage(EDMMaterialLayerStage::Mask))
1181   Вызывает MaskStage->SetEnabled(false)
```

<a id="sym-878764"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToSceneTextureFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 1185 · function

```
void FDMMaterialStageSourceMenus::ChangeSourceToSceneTextureFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 1185–1262

```
1187 Если (!IsValid(InMenuContext))
1189   Завершает вызов без значения
1192 Объявляет — UDMMaterialStageSource* const StageSource = InMenuContext->GetStageSource();
1194 Если (!StageSource)
1196   Завершает вызов без значения
1199 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
1201 Если (!Stage)
1203   Завершает вызов без значения
1206 Объявляет — UDMMaterialLayerObject* const Layer = Stage->GetLayer();
1208 Если (!Layer)
1210   Завершает вызов без значения
1213 Если (StageSource->IsA<UDMMaterialStageBlend>())
1215   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
1216   Вызывает Stage->Modify()
1218   Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionSceneTexture::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::THREE_CHANNELS )
1227   Если (Layer->GetStageType(Stage) == EDMMaterialLayerStage::Base)
1229     Если (UDMMaterialStage* MaskStage = Layer->GetStage(EDMMaterialLayerStage::Mask, true))
1231       Вызывает MaskStage->Modify()
1233       Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( MaskStage, UDMMaterialStageExpressionSceneTexture::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::FOURTH_CHANNEL )
1244 Иначе
1244   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
1246     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
1247     Вызывает Stage->Modify()
1249     Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionSceneTexture::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::FOURTH_CHANNEL )
1258   Иначе
1260     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878765"></a>

## FDMMaterialStageSourceMenus::CanChangeSourceToSceneTextureFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 1264 · function

```
bool FDMMaterialStageSourceMenus::CanChangeSourceToSceneTextureFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 1264–1287

```
1266 Если (IsValid(InMenuContext))
1268   Если (UDMMaterialStageSource* const StageSource = InMenuContext->GetStageSource())
1270     Если (UDMMaterialStage* const Stage = InMenuContext->GetStage())
1272       Если (UDMMaterialLayerObject* const Layer = Stage->GetLayer())
1274         Если (UDMMaterialSlot* Slot = Layer->GetSlot())
1276           Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = Slot->GetMaterialModelEditorOnlyData())
1278             Возвращает EditorOnlyData->GetDomain() == EMaterialDomain::MD_PostProcess
1286 Возвращает false
```

<a id="sym-878766"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToMaterialFunctionFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 1289 · function

```
void FDMMaterialStageSourceMenus::ChangeSourceToMaterialFunctionFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 1289–1342

```
1291 Если (!IsValid(InMenuContext))
1293   Завершает вызов без значения
1296 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
1298 Если (!Stage)
1300   Завершает вызов без значения
1303 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
1305 Если (!StageSource)
1307   Завершает вызов без значения
1310 Если (StageSource->IsA<UDMMaterialStageBlend>())
1312   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
1313   Вызывает Stage->Modify()
1315   Вызывает UDMMaterialStageInputFunction::ChangeStageInput_Function( Stage, UDMMaterialStageFunction::GetNoOpFunction(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
1324 Иначе
1324   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
1326     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
1327     Вызывает Stage->Modify()
1329     Вызывает UDMMaterialStageInputFunction::ChangeStageInput_Function( Stage, UDMMaterialStageFunction::GetNoOpFunction(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
1338   Иначе
1340     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878767"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToTextFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 1344 · function

```
void FDMMaterialStageSourceMenus::ChangeSourceToTextFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 1344–1390

```
1346 Если (!IsValid(InMenuContext))
1348   Завершает вызов без значения
1351 Объявляет — UDMMaterialStageSource* const StageSource = InMenuContext->GetStageSource();
1353 Если (!StageSource)
1355   Завершает вызов без значения
1358 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
1360 Если (!Stage)
1362   Завершает вызов без значения
1365 Объявляет — UDMMaterialLayerObject* const Layer = Stage->GetLayer();
1367 Если (!Layer)
1369   Завершает вызов без значения
1372 Если (StageSource->IsA<UDMMaterialStageBlend>())
1374   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
1375   Вызывает Stage->Modify()
1377   Вызывает UDMMaterialStageFunctionLibrary::SetStageInputToRenderer(Stage, UDMRenderTargetTextRenderer::StaticClass(), UDMMaterialStageBlend::InputB)
1379 Иначе
1379   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
1381     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
1382     Вызывает Stage->Modify()
1384     Вызывает UDMMaterialStageFunctionLibrary::SetStageInputToRenderer(Stage, UDMRenderTargetTextRenderer::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource)
1386   Иначе
1388     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878768"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToWidgetFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 1392 · function

```
void FDMMaterialStageSourceMenus::ChangeSourceToWidgetFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 1392–1438

```
1394 Если (!IsValid(InMenuContext))
1396   Завершает вызов без значения
1399 Объявляет — UDMMaterialStageSource* const StageSource = InMenuContext->GetStageSource();
1401 Если (!StageSource)
1403   Завершает вызов без значения
1406 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
1408 Если (!Stage)
1410   Завершает вызов без значения
1413 Объявляет — UDMMaterialLayerObject* const Layer = Stage->GetLayer();
1415 Если (!Layer)
1417   Завершает вызов без значения
1420 Если (StageSource->IsA<UDMMaterialStageBlend>())
1422   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
1423   Вызывает Stage->Modify()
1425   Вызывает UDMMaterialStageFunctionLibrary::SetStageInputToRenderer(Stage, UDMRenderTargetUMGWidgetRenderer::StaticClass(), UDMMaterialStageBlend::InputB)
1427 Иначе
1427   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
1429     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
1430     Вызывает Stage->Modify()
1432     Вызывает UDMMaterialStageFunctionLibrary::SetStageInputToRenderer(Stage, UDMRenderTargetUMGWidgetRenderer::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource)
1434   Иначе
1436     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
```

<a id="sym-878769"></a>

## FDMMaterialStageSourceMenus::CreateChangeMaterialStageSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.cpp, строка 1440 · function

```
void FDMMaterialStageSourceMenus::CreateChangeMaterialStageSource(FToolMenuSection & InSection)
```

AST · строки 1440–1574

```
1442 Объявляет — UDMMenuContext* MenuContext = InSection.FindContext<UDMMenuContext>();
1444 Если (!ensure(MenuContext))
1446   Завершает вызов без значения
1449 Объявляет — UDMMaterialSlot* Slot = MenuContext->GetSlot();
1451 Объявляет — UDynamicMaterialModel* MaterialModel = MenuContext->GetPreviewModel();
1453 Если (!ensure(MaterialModel))
1455   Завершает вызов без значения
1458 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
1460 Если (!ensure(ModelEditorOnlyData))
1462   Завершает вызов без значения
1465 Объявляет — const TArray<TStrongObjectPtr<UClass>>& Gradients = UDMMaterialStageGradient::GetAvailableGradients();
1467 Вызывает InSection.AddMenuEntry("TextureSample", LOCTEXT("TextureSample", "Texture"), LOCTEXT("ChangeSourceTextureSampleTooltip", "Change the source of this stage to a texture."), GetDefault<UDMMaterialStageExpressionTextureSample>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateStatic( &ChangeSourceToTextureSampleFromContext, MenuContext ) ) )
1479 Вызывает InSection.AddMenuEntry("SolidColor", LOCTEXT("ChangeSourceColorRGB", "Solid Color"), LOCTEXT("ChangeSourceColorRGBTooltip", "Change the source of this stage to a Solid Color."), GetDefault<UDMMaterialValueFloat3RGB>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateStatic( &ChangeSourceToSolidColorRGBFromContext, MenuContext ) ) )
1491 Вызывает InSection.AddMenuEntry("TextureSample_EdgeColor", LOCTEXT("AddTextureSampleEgdeColor", "Texture Edge Color"), LOCTEXT("ChangeSourceTextureSampleEdgeColorTooltip", "Change the source of this stage to the edge color of a texture."), GetDefault<UDMMaterialStageExpressionTextureSampleEdgeColor>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateStatic( &ChangeSourceToTextureSampleEdgeColorFromContext, MenuContext ) ) )
1503 Если (ModelEditorOnlyData->GetDomain() == EMaterialDomain::MD_PostProcess)
1505   Вызывает InSection.AddMenuEntry("SceneTexture", LOCTEXT("AddSceneTexture", "Post Process"), LOCTEXT("ChangeSourceSceneTextureTooltip", "Change the source of this stage to Scene Texture in post process materials."), GetDefault<UDMMaterialStageExpressionSceneTexture>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateStatic( &ChangeSourceToSolidColorRGBFromContext, MenuContext ), FCanExecuteAction::CreateStatic( &CanChangeSourceToSceneTextureFromContext, MenuContext ) ) )
1522 Вызывает InSection.AddMenuEntry("Noise", LOCTEXT("ChangeSourceNoise", "Noise"), LOCTEXT("ChangeSourceNoiseTooltip", "Change the source of this stage to a Noise Renderer."), GetDefault<UDMMaterialStageExpressionWorldPositionNoise>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateStatic( &ChangeSourceToNoiseFromContext, MenuContext ) ) )
1534 Если (UE::DynamicMaterialEditor::bGlobalValuesEnabled)
1536   Объявляет — const TArray<UDMMaterialValue*>& Values = MaterialModel->GetValues();
1538   Вызывает InSection.AddSubMenu("NewLocalValue", LOCTEXT("ChangeSourceNewLocalValue", "New Local Value"), LOCTEXT("ChangeSourceNewLocalValueTooltip", "Add a new local Material Value and use it as the source of this stage."), FNewToolMenuDelegate::CreateStatic(&GenerateChangeSourceMenu_NewLocalValues) )
1544   Если (!Values.IsEmpty())
1546     Вызывает InSection.AddSubMenu("GlobalValue", LOCTEXT("ChangeSourceValue", "Global Value"), LOCTEXT("ChangeSourceValueTooltip", "Change the source of this stage to a global Material Value."), FNewToolMenuDelegate::CreateStatic(&GenerateChangeSourceMenu_GlobalValues) )
1553   Вызывает InSection.AddSubMenu("NewLocalValue", LOCTEXT("ChangeSourceNewValue", "New Global Value"), LOCTEXT("ChangeSourceNewValueTooltip", "Add a new global Material Value and use it as the source of this stage."), FNewToolMenuDelegate::CreateStatic(&GenerateChangeSourceMenu_NewGlobalValues) )
1560 Если (!Gradients.IsEmpty())
1562   Вызывает InSection.AddSubMenu("Gradient", LOCTEXT("ChangeSourceGradient", "Gradient"), LOCTEXT("ChangeSourceGradientTooltip", "Change the source of this stage to a Material Gradient."), FNewToolMenuDelegate::CreateStatic(&GenerateChangeSourceMenu_Gradients) )
1569 Вызывает InSection.AddSubMenu("Advanced", LOCTEXT("ChangeSourceAdvanced", "Advanced"), LOCTEXT("ChangeSourceAdvancedTooltip", "Add an advanced Material Stage."), FNewToolMenuDelegate::CreateStatic(&GenerateChangeSourceMenu_Advanced) )
```

<a id="sym-878770"></a>

## FDMMaterialStageSourceMenus::MakeChangeSourceMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 24 · prototype

```
TSharedRef<SWidget> FDMMaterialStageSourceMenus::MakeChangeSourceMenu(const TSharedPtr<SDMMaterialSlotEditor> & InSlotWidget,const TSharedPtr<SDMMaterialStage> & InStageWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878740)

Комментарий исходника

```
Generate right click menu for changing sources
```

<a id="sym-878771"></a>

## FDMMaterialStageSourceMenus::CreateSourceMenuTree

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 26 · prototype

```
void FDMMaterialStageSourceMenus::CreateSourceMenuTree(TFunction<void (EDMExpressionMenu InMenu,TArray<UDMMaterialStageExpression * > & SubmenuExpressionList)> InCallback,const TArray<TStrongObjectPtr<UClass>> & InAllExpressions)
```

Реализация для этой записи пока не установлена.

<a id="sym-878772"></a>

## FDMMaterialStageSourceMenus::CreateChangeMaterialStageSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 29 · prototype

```
void FDMMaterialStageSourceMenus::CreateChangeMaterialStageSource(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0879.md#sym-878769)

<a id="sym-878773"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewLocalValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 32 · prototype

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewLocalValues(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878743)

<a id="sym-878774"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_GlobalValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 34 · prototype

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_GlobalValues(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878745)

<a id="sym-878775"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewGlobalValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 36 · prototype

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_NewGlobalValues(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878747)

<a id="sym-878776"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slot_Properties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 38 · prototype

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slot_Properties(UToolMenu * InMenu,UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0879.md#sym-878749)

<a id="sym-878777"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 40 · prototype

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Slots(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878751)

<a id="sym-878778"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Gradients

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 42 · prototype

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Gradients(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878755)

<a id="sym-878779"></a>

## FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Advanced

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 44 · prototype

```
void FDMMaterialStageSourceMenus::GenerateChangeSourceMenu_Advanced(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878757)

<a id="sym-878780"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToTextureSampleFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 46 · prototype

```
void FDMMaterialStageSourceMenus::ChangeSourceToTextureSampleFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878759)

<a id="sym-878781"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToNoiseFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 48 · prototype

```
void FDMMaterialStageSourceMenus::ChangeSourceToNoiseFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878760)

<a id="sym-878782"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToSolidColorRGBFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 50 · prototype

```
void FDMMaterialStageSourceMenus::ChangeSourceToSolidColorRGBFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878761)

<a id="sym-878783"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToColorAtlasFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 52 · prototype

```
void FDMMaterialStageSourceMenus::ChangeSourceToColorAtlasFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878762)

<a id="sym-878784"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToTextureSampleEdgeColorFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 54 · prototype

```
void FDMMaterialStageSourceMenus::ChangeSourceToTextureSampleEdgeColorFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878763)

<a id="sym-878785"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToSceneTextureFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 56 · prototype

```
void FDMMaterialStageSourceMenus::ChangeSourceToSceneTextureFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878764)

<a id="sym-878786"></a>

## FDMMaterialStageSourceMenus::CanChangeSourceToSceneTextureFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 58 · prototype

```
bool FDMMaterialStageSourceMenus::CanChangeSourceToSceneTextureFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878765)

<a id="sym-878787"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToMaterialFunctionFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 60 · prototype

```
void FDMMaterialStageSourceMenus::ChangeSourceToMaterialFunctionFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878766)

<a id="sym-878788"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToTextFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 62 · prototype

```
void FDMMaterialStageSourceMenus::ChangeSourceToTextFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878767)

<a id="sym-878789"></a>

## FDMMaterialStageSourceMenus::ChangeSourceToWidgetFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMaterialStageSourceMenus.h, строка 64 · prototype

```
void FDMMaterialStageSourceMenus::ChangeSourceToWidgetFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878768)

<a id="sym-878790"></a>

## UDMMenuContext::Create

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 19 · function

```
UDMMenuContext * UDMMenuContext::Create(const TWeakPtr<SDMMaterialEditor> & InEditorWidget,const TWeakPtr<SDMMaterialStage> & InStageWidget,UDMMaterialLayerObject * InLayerObject)
```

AST · строки 19–26

```
21 Объявляет — UDMMenuContext* Context = NewObject<UDMMenuContext>();
22 Записывает в Context->EditorWidgetWeak значение InEditorWidget
23 Записывает в Context->StageWidgetWeak значение InStageWidget
24 Записывает в Context->LayerObjectWeak значение InLayerObject
25 Возвращает Context
```

<a id="sym-878791"></a>

## UDMMenuContext::GenerateContextMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 28 · function

```
UToolMenu * UDMMenuContext::GenerateContextMenu(const FName InMenuName,const TWeakPtr<SDMMaterialEditor> & InEditorWidget,const TWeakPtr<SDMMaterialStage> & InStageWidget,UDMMaterialLayerObject * InLayerObject)
```

AST · строки 28–62

```
30 Объявляет — UToolMenu* NewMenu = UToolMenus::Get()->RegisterMenu(InMenuName, NAME_None, EMultiBoxType::Menu, false);
32 Если (!NewMenu)
34   Возвращает nullptr
37 Если (!IsValid(InLayerObject))
39   Если (TSharedPtr<SDMMaterialStage> StageWidget = InStageWidget.Pin())
41     Если (UDMMaterialStage* Stage = StageWidget->GetStage())
43       Записывает в InLayerObject значение Stage->GetLayer()
48 Записывает в NewMenu->bToolBarForceSmallIcons значение true
49 Записывает в NewMenu->bShouldCloseWindowAfterMenuSelection значение true
50 Записывает в NewMenu->bCloseSelfOnly значение true
52 Объявляет — TSharedPtr<FUICommandList> CommandList = nullptr;
54 Если (TSharedPtr<SDMMaterialEditor> Editor = InEditorWidget.Pin())
56   Записывает в CommandList значение Editor->GetCommandList()
59 Записывает в NewMenu->Context значение FToolMenuContext(CommandList, TSharedPtr<FExtender>(), Create(InEditorWidget, InStageWidget, InLayerObject))
61 Возвращает NewMenu
```

<a id="sym-878792"></a>

## UDMMenuContext::CreateEmpty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 64 · function

```
UDMMenuContext * UDMMenuContext::CreateEmpty()
```

Возвращает результат Create с аргументами nullptr, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Create(nullptr, nullptr, nullptr)
```

<a id="sym-878793"></a>

## UDMMenuContext::CreateEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 69 · function

```
UDMMenuContext * UDMMenuContext::CreateEditor(const TWeakPtr<SDMMaterialEditor> & InEditorWidget)
```

Возвращает результат Create с аргументами InEditorWidget, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Create(InEditorWidget, nullptr, nullptr)
```

<a id="sym-878794"></a>

## UDMMenuContext::CreateLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 74 · function

```
UDMMenuContext * UDMMenuContext::CreateLayer(const TWeakPtr<SDMMaterialEditor> & InEditorWidget,UDMMaterialLayerObject * InLayerObject)
```

Возвращает результат Create с аргументами InEditorWidget, nullptr, InLayerObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Create(InEditorWidget, nullptr, InLayerObject)
```

<a id="sym-878795"></a>

## UDMMenuContext::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 79 · function

```
UDMMenuContext * UDMMenuContext::CreateStage(const TWeakPtr<SDMMaterialEditor> & InEditorWidget,const TWeakPtr<SDMMaterialStage> & InStageWidget)
```

Возвращает результат Create с аргументами InEditorWidget, InStageWidget, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Create(InEditorWidget, InStageWidget, nullptr)
```

<a id="sym-878796"></a>

## UDMMenuContext::GenerateContextMenuDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 84 · function

```
UToolMenu * UDMMenuContext::GenerateContextMenuDefault(const FName InMenuName)
```

Возвращает результат GenerateContextMenu с аргументами InMenuName, nullptr, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает GenerateContextMenu(InMenuName, nullptr, nullptr, nullptr)
```

<a id="sym-878797"></a>

## UDMMenuContext::GenerateContextMenuEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 89 · function

```
UToolMenu * UDMMenuContext::GenerateContextMenuEditor(const FName InMenuName,const TWeakPtr<SDMMaterialEditor> & InEditorWidget)
```

Возвращает результат GenerateContextMenu с аргументами InMenuName, InEditorWidget, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает GenerateContextMenu(InMenuName, InEditorWidget, nullptr, nullptr)
```

<a id="sym-878798"></a>

## UDMMenuContext::GenerateContextMenuLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 94 · function

```
UToolMenu * UDMMenuContext::GenerateContextMenuLayer(const FName InMenuName,const TWeakPtr<SDMMaterialEditor> & InEditorWidget,UDMMaterialLayerObject * InLayerObject)
```

Возвращает результат GenerateContextMenu с аргументами InMenuName, InEditorWidget, nullptr, InLayerObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает GenerateContextMenu(InMenuName, InEditorWidget, nullptr, InLayerObject)
```

<a id="sym-878799"></a>

## UDMMenuContext::GenerateContextMenuStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 99 · function

```
UToolMenu * UDMMenuContext::GenerateContextMenuStage(const FName InMenuName,const TWeakPtr<SDMMaterialEditor> & InEditorWidget,const TWeakPtr<SDMMaterialStage> & InStageWidget)
```

Возвращает результат GenerateContextMenu с аргументами InMenuName, InEditorWidget, InStageWidget, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает GenerateContextMenu(InMenuName, InEditorWidget, InStageWidget, nullptr)
```

<a id="sym-878800"></a>

## UDMMenuContext::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 104 · function

```
UDMMaterialSlot * UDMMenuContext::GetSlot() const
```

AST · строки 104–115

```
106 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
108   Если (TSharedPtr<SDMMaterialSlotEditor> SlotWidget = EditorWidget->GetSlotEditorWidget())
110     Возвращает SlotWidget->GetSlot()
114 Возвращает nullptr
114 Операция — ;
```

<a id="sym-878801"></a>

## UDMMenuContext::GetPreviewModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 117 · function

```
UDynamicMaterialModelBase * UDMMenuContext::GetPreviewModelBase() const
```

AST · строки 117–125

```
119 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
121   Возвращает EditorWidget->GetPreviewMaterialModelBase()
124 Возвращает nullptr
```

<a id="sym-878802"></a>

## UDMMenuContext::GetPreviewModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 127 · function

```
UDynamicMaterialModel * UDMMenuContext::GetPreviewModel() const
```

AST · строки 127–135

```
129 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
131   Возвращает EditorWidget->GetPreviewMaterialModel()
134 Возвращает nullptr
```

<a id="sym-878803"></a>

## UDMMenuContext::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 137 · function

```
UDMMaterialStage * UDMMenuContext::GetStage() const
```

AST · строки 137–145

```
139 Если (TSharedPtr<SDMMaterialStage> StageWidget = StageWidgetWeak.Pin())
141   Возвращает StageWidget->GetStage()
144 Возвращает nullptr
```

<a id="sym-878804"></a>

## UDMMenuContext::GetStageSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 147 · function

```
UDMMaterialStageSource * UDMMenuContext::GetStageSource() const
```

AST · строки 147–155

```
149 Если (UDMMaterialStage* Stage = GetStage())
151   Возвращает Stage->GetSource()
154 Возвращает nullptr
```

<a id="sym-878805"></a>

## UDMMenuContext::GetStageSourceAsBlend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 157 · function

```
UDMMaterialStageBlend * UDMMenuContext::GetStageSourceAsBlend() const
```

AST · строки 157–160

```
159 Возвращает Cast<UDMMaterialStageBlend>(GetStageSource())
```

<a id="sym-878806"></a>

## UDMMenuContext::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMMenuContext.cpp, строка 162 · function

```
UDMMaterialLayerObject * UDMMenuContext::GetLayer() const
```

Возвращает результат LayerObjectWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает LayerObjectWeak.Get()
```

<a id="sym-878807"></a>

## FDMToolBarMenus::MakeEditorLayoutMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 39 · function

```
TSharedRef<SWidget> FDMToolBarMenus::MakeEditorLayoutMenu(const TSharedPtr<SDMMaterialEditor> & InEditorWidget)
```

AST · строки 39–67

```
41 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
43 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
45 Если (!ToolMenus->IsMenuRegistered(ToolBarEditorLayoutMenuName))
47   Объявляет — UToolMenu* const NewToolMenu = UDMMenuContext::GenerateContextMenuDefault(ToolBarEditorLayoutMenuName);
49   Если (!NewToolMenu)
51     Возвращает SNullWidget::NullWidget
54   Вызывает NewToolMenu->AddDynamicSection( TEXT("MaterialDesignerSettings"), FNewToolMenuDelegate::CreateStatic(&AddMenu) )
60 Объявляет — FToolMenuContext MenuContext( FDynamicMaterialEditorModule::Get().GetCommandList(), TSharedPtr<FExtender>(), UDMMenuContext::CreateEditor(InEditorWidget) );
66 Возвращает ToolMenus->GenerateWidget(ToolBarEditorLayoutMenuName, MenuContext)
```

<a id="sym-878808"></a>

## FDMToolBarMenus::AddMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 69 · function

```
void FDMToolBarMenus::AddMenu(UToolMenu * InMenu)
```

AST · строки 69–73

```
71 Вызывает AddExportMenu(InMenu)
72 Вызывает AddSettingsMenu(InMenu)
```

<a id="sym-878809"></a>

## FDMToolBarMenus::AddExportMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 75 · function

```
void FDMToolBarMenus::AddExportMenu(UToolMenu * InMenu)
```

AST · строки 75–153

```
77 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
79 Если (!IsValid(InMenu) || InMenu->ContainsSection(ToolBarMaterialExportSectionName))
81   Завершает вызов без значения
84 Объявляет — UDMMenuContext* const MenuContext = InMenu->FindContext<UDMMenuContext>();
86 Если (!MenuContext)
88   Завершает вызов без значения
91 Объявляет — UDynamicMaterialModelBase* const MaterialModelBase = MenuContext->GetPreviewModelBase();
93 Если (!MaterialModelBase)
95   Завершает вызов без значения
98 Объявляет — UDynamicMaterialInstance* Material = MaterialModelBase->GetDynamicMaterialInstance();
100 Если (!Material)
102   Завершает вызов без значения
105 Объявляет — const bool bAllowGeneratedMaterialExport = IsValid(MaterialModelBase->GetGeneratedMaterial());
107 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection(ToolBarMaterialExportSectionName, LOCTEXT("ExportSection", "Export"));
109 Вызывает NewSection.AddMenuEntry( NAME_None, LOCTEXT("OpenInUEMaterialEditor", "Open Generated Material"), LOCTEXT("OpenInUEMaterialEditorTooltip", "Opens the Generated Material in the standard Material Editor."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic( &OpenMaterialEditorFromContext, MenuContext )) )
120 Если (bAllowGeneratedMaterialExport)
122   Вызывает NewSection.AddMenuEntry( NAME_None, LOCTEXT("ExportGeneratedMaterial", "Export Generated Material"), LOCTEXT("ExportGeneratedMaterialTooltip", "Export the Generated Material as an asset."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic( &FDMToolBarMenus::ExportMaterialModel, TWeakObjectPtr<UDynamicMaterialModelBase>(MaterialModelBase) )) )
134 Вызывает NewSection.AddMenuEntry( NAME_None, LOCTEXT("ExportMaterial", "Save As new Material Designer Asset"), LOCTEXT("ExportMaterialInstanceTooltip", "Export the Material Designer Material as a new asset."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic( &FDMToolBarMenus::ExportMaterial, TWeakObjectPtr<UDynamicMaterialInstance>(Material) )) )
145 Вызывает NewSection.AddSubMenu( NAME_None, LOCTEXT("SnapshotMaterial", "Snapshop Material Designer Material"), LOCTEXT("SnapshotMaterialTooltip", "Take a snapshot of the Material Designer Material with the current values and export it as a Texture asset."), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic( &FDMToolBarMenus::CreateSnapshotMaterialMenu )) )
```

<a id="sym-878810"></a>

## FDMToolBarMenus::AddSettingsMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 155 · function

```
void FDMToolBarMenus::AddSettingsMenu(UToolMenu * InMenu)
```

AST · строки 155–190

```
157 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
159 Если (!IsValid(InMenu) || InMenu->ContainsSection(ToolBarMaterialDesignerSettingsSectionName))
161   Завершает вызов без значения
164 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection(ToolBarMaterialDesignerSettingsSectionName, LOCTEXT("MaterialDesignerSection", "Material Designer"));
166 Вызывает NewSection.AddSubMenu( "AdvancedSettings", LOCTEXT("AdvancedSettingsSubMenu", "Advanced Settings"), LOCTEXT("AdvancedSettingsSubMenu_ToolTip", "Display advanced Material Designer settings"), FNewToolMenuDelegate::CreateStatic(&AddAdvancedSection) )
173 Вызывает NewSection.AddSubMenu( "EditorLayout", LOCTEXT("EditorLayoutSubMenu", "Editor Layout"), LOCTEXT("EditorLayoutSubMenu_ToolTip", "Change the layout of the Material Designer Editor"), FNewToolMenuDelegate::CreateStatic(&AddEditorLayoutSection) )
180 Вызывает NewSection.AddMenuEntry( NAME_None, LOCTEXT("OpenSettings", "Material Designer Editor Settings"), LOCTEXT("OpenSettingsTooltip", "Opens the Editor Settings and navigates to Material Designer section."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.Settings"), FUIAction(FExecuteAction::CreateUObject( UDynamicMaterialEditorSettings::Get(), &UDynamicMaterialEditorSettings::OpenEditorSettingsWindow) ) )
```

<a id="sym-878811"></a>

## FDMToolBarMenus::AddEditorLayoutSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 192 · function

```
void FDMToolBarMenus::AddEditorLayoutSection(UToolMenu * InMenu)
```

AST · строки 192–251

```
194 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection(TEXT("EditorLayout"), LOCTEXT("EditorLayoutSection", "EditorLayout"));
196 Объявляет — UEnum* LayoutEnum = StaticEnum<EDMMaterialEditorLayout>();
198 Цикл — for (EDMMaterialEditorLayout Layout = EDMMaterialEditorLayout::First; Layout <= EDMMaterialEditorLayout::Last; Layout = static_cast<EDMMaterialEditorLayout>(static_cast<uint8>(Layout)+1))
202   Объявляет — FUIAction Action;
204   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Layout]() { if (UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>()) { if (Settings->Layout == Layout) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; } )
219   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Layout]() { UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>(); if (!Settings || Settings->Layout == Layout) { return; } Settings->Layout = Layout; TArray<UObject*> TopLeftObjects = {Settings}; FPropertyChangedEvent PropertyChangedEvent( UDynamicMaterialEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, Layout)), EPropertyChangeType::Interactive, TopLeftObjects ); Settings->PostEditChangeProperty(PropertyChangedEvent); } )
242   Вызывает NewSection.AddMenuEntry( NAME_None, LayoutEnum->GetDisplayNameTextByValue(static_cast<int64>(Layout)), FText::GetEmpty(), FSlateIcon(), Action, EUserInterfaceActionType::RadioButton )
```

<a id="sym-878812"></a>

## FDMToolBarMenus::AddEditorLayoutSection::__anon80c11d0b0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 206 · function

```
FDMToolBarMenus::AddEditorLayoutSection::__anon80c11d0b0102()
```

Лямбда AST · строки 206–216

```
205 Захват лямбды — [Layout]
207 Если (UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>())
209   Если (Settings->Layout == Layout)
211     Возвращает ECheckBoxState::Checked
215 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-878813"></a>

## FDMToolBarMenus::AddEditorLayoutSection::__anon80c11d0b0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 221 · function

```
FDMToolBarMenus::AddEditorLayoutSection::__anon80c11d0b0202()
```

Лямбда AST · строки 221–239

```
220 Захват лямбды — [Layout]
222 Объявляет — UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>();
224 Если (!Settings || Settings->Layout == Layout)
226   Завершает вызов без значения
229 Записывает в Settings->Layout значение Layout
230 Объявляет — TArray<UObject*> TopLeftObjects = {Settings};
232 Объявляет — FPropertyChangedEvent PropertyChangedEvent( UDynamicMaterialEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, Layout)), EPropertyChangeType::Interactive, TopLeftObjects );
238 Вызывает Settings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-878814"></a>

## FDMToolBarMenus::AddAdvancedSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 253 · function

```
void FDMToolBarMenus::AddAdvancedSection(UToolMenu * InMenu)
```

AST · строки 253–267

```
255 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection(TEXT("AdvancedSettings"), LOCTEXT("AdvancedSettingsSection", "Advanced Settings"));
257 Вызывает NewSection.AddMenuEntry( NAME_None, LOCTEXT("ResetAllSettingsToDefaults", "Reset UI Settings"), LOCTEXT("ResetAllSettingsToDefaultsTooltip", "Resets all the Material Designer UI settings to their default values."), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject( UDynamicMaterialEditorSettings::Get(), &UDynamicMaterialEditorSettings::ResetAllLayoutSettings) ) )
```

<a id="sym-878815"></a>

## FDMToolBarMenus::OpenMaterialEditorFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 269 · function

```
void FDMToolBarMenus::OpenMaterialEditorFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 269–283

```
271 Если (IsValid(InMenuContext))
273   Если (UDynamicMaterialModelEditorOnlyData* const ModelEditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(InMenuContext->GetPreviewModel()))
275     Если (FEngineAnalytics::IsAvailable())
277       Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MaterialDesigner"), TEXT("Action"), TEXT("OpenedGeneratedMaterial"))
280     Вызывает ModelEditorOnlyData->OpenMaterialEditor()
```

<a id="sym-878816"></a>

## FDMToolBarMenus::ExportMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 285 · function

```
void FDMToolBarMenus::ExportMaterial(TWeakObjectPtr<UDynamicMaterialInstance> InMaterialInstanceWeak)
```

AST · строки 285–318

```
287 Если (UDynamicMaterialInstance* Material = InMaterialInstanceWeak.Get())
289   Объявляет — const FString CurrentName = TEXT("MD_") + UDMMaterialModelFunctionLibrary::RemoveAssetPrefix(Material->GetName());
291   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
292   Объявляет — FString PackageName, AssetName;
293   Вызывает AssetTools.CreateUniqueAssetName(CurrentName, TEXT(""), PackageName, AssetName)
295   Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
296   Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
297   Объявляет — const FString PathStr = CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : TEXT("/Game");
299   Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
300   Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
301   Записывает в SaveAssetDialogConfig.DefaultPath значение PathStr
302   Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
303   Записывает в SaveAssetDialogConfig.DefaultAssetName значение AssetName
305   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
306   Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
308   Если (!SaveObjectPath.IsEmpty())
310     Вызывает UDMMaterialModelFunctionLibrary::ExportMaterial(Material->GetMaterialModelBase(), SaveObjectPath)
312     Если (FEngineAnalytics::IsAvailable())
314       Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MaterialDesigner"), TEXT("Action"), TEXT("ExportedMaterial"))
```

<a id="sym-878817"></a>

## FDMToolBarMenus::ExportMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 320 · function

```
void FDMToolBarMenus::ExportMaterialModel(TWeakObjectPtr<UDynamicMaterialModelBase> InMaterialModelBaseWeak)
```

AST · строки 320–365

```
322 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = InMaterialModelBaseWeak.Get();
324 Если (!MaterialModelBase)
326   Завершает вызов без значения
329 Объявляет — UMaterial* GeneratedMaterial = MaterialModelBase->GetGeneratedMaterial();
331 Если (!GeneratedMaterial)
333   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to find a generated material to export."), true, MaterialModelBase)
334   Завершает вызов без значения
337 Объявляет — UDynamicMaterialInstance* Material = MaterialModelBase->GetDynamicMaterialInstance();
339 Объявляет — const FString CurrentName = TEXT("M_") + UDMMaterialModelFunctionLibrary::RemoveAssetPrefix(Material ? Material->GetName() : MaterialModelBase->GetName());
341 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
342 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
343 Объявляет — const FString PathStr = CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : TEXT("/Game");
345 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
346 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
347 Записывает в SaveAssetDialogConfig.DefaultPath значение PathStr
348 Записывает в SaveAssetDialogConfig.DefaultAssetName значение CurrentName
349 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
351 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
352 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
354 Если (SaveObjectPath.IsEmpty())
356   Завершает вызов без значения
359 Вызывает UDMMaterialModelFunctionLibrary::ExportGeneratedMaterial(MaterialModelBase, SaveObjectPath)
361 Если (FEngineAnalytics::IsAvailable())
363   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MaterialDesigner"), TEXT("Action"), TEXT("ExportedGeneratedMaterial"))
```

<a id="sym-878818"></a>

## FDMToolBarMenus::SnapshotMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 367 · function

```
void FDMToolBarMenus::SnapshotMaterial(TWeakObjectPtr<UDynamicMaterialModelBase> InMaterialModelBaseWeak,FIntPoint InTextureSize)
```

AST · строки 367–428

```
369 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = InMaterialModelBaseWeak.Get();
371 Если (!IsValid(MaterialModelBase))
373   Завершает вызов без значения
376 Объявляет — UMaterialInterface* Material = MaterialModelBase->GetGeneratedMaterial();
377 Объявляет — UDynamicMaterialInstance* MaterialInstance = MaterialModelBase->GetDynamicMaterialInstance();
379 Если (MaterialInstance)
381   Если (!IsValid(MaterialInstance->Parent.Get()))
383     Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Unable to find world to find material parent.")
384     Завершает вызов без значения
387   Записывает в Material значение MaterialInstance
390 Если (!Material)
392   Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Unable to find material to snapshot.")
393   Завершает вызов без значения
396 Объявляет — const FString CurrentName = TEXT("T_") + UDMMaterialModelFunctionLibrary::RemoveAssetPrefix(MaterialInstance ? MaterialInstance->GetName() : MaterialModelBase->GetName()) + TEXT("_") + FString::FromInt(InTextureSize.X) + TEXT("x") + FString::FromInt(InTextureSize.Y);
404 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
405 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
406 Объявляет — const FString PathStr = CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : "/Game";
408 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
409 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("ExportMaterialTo", "Export Material To")
410 Записывает в SaveAssetDialogConfig.DefaultPath значение PathStr
411 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
412 Записывает в SaveAssetDialogConfig.DefaultAssetName значение CurrentName
414 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
415 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
417 Если (SaveObjectPath.IsEmpty())
419   Завершает вызов без значения
422 Вызывает FDMMaterialShapshotLibrary::SnapshotMaterial(Material, InTextureSize, SaveObjectPath)
424 Если (FEngineAnalytics::IsAvailable())
426   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MaterialDesigner"), TEXT("Action"), TEXT("SnapshotMaterial"))
```

<a id="sym-878819"></a>

## FDMToolBarMenus::AddBoolOptionMenuEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 430 · function

```
void FDMToolBarMenus::AddBoolOptionMenuEntry(FToolMenuSection & InSection,const FName & InPropertyName,const FUIAction InAction)
```

AST · строки 430–444

```
432 Объявляет — const FProperty* const OptionProperty = UDynamicMaterialEditorSettings::StaticClass()->FindPropertyByName(InPropertyName);
434 Если (ensure(OptionProperty))
436   Вызывает InSection.AddMenuEntry( NAME_None, OptionProperty->GetDisplayNameText(), OptionProperty->GetToolTipText(), FSlateIcon(), InAction, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-878820"></a>

## FDMToolBarMenus::AddIntOptionMenuEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 446 · function

```
void FDMToolBarMenus::AddIntOptionMenuEntry(FToolMenuSection & InSection,const FName & InPropertyName,TAttribute<bool> InIsEnabledAttribute,TAttribute<EVisibility> InVisibilityAttribute)
```

AST · строки 446–487

```
449 Вызывает InSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda( [InPropertyName, InIsEnabledAttribute, InVisibilityAttribute](FToolMenuSection& InSection) { const FProperty* const OptionProperty = UDynamicMaterialEditorSettings::StaticClass()->FindPropertyByName(InPropertyName); FText DisplayName = FText::GetEmpty(); FText Tooltip = FText::GetEmpty(); if (ensure(OptionProperty)) { DisplayName = OptionProperty->GetDisplayNameText(); Tooltip = OptionProperty->GetToolTipText(); } FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor")); FSinglePropertyParams SinglePropertyParams; SinglePropertyParams.NamePlacement = EPropertyNamePlacement::Hidden; TSharedRef<ISinglePropertyView> SinglePropertyView = PropertyEditor.CreateSingleProperty(UDynamicMaterialEditorSettings::Get(), InPropertyName, SinglePropertyParams).ToSharedRef(); SinglePropertyView->SetToolTipText(Tooltip); SinglePropertyView->SetEnabled(InIsEnabledAttribute); SinglePropertyView->SetVisibility(InVisibilityAttribute); InSection.AddEntry(FToolMenuEntry::InitWidget(NAME_None, SNew(SBox) .HAlign(HAlign_Fill) [ SNew(SBox) .WidthOverride(80.0f) .HAlign(HAlign_Right) [ SinglePropertyView ] ], DisplayName)); }) )
```

<a id="sym-878821"></a>

## FDMToolBarMenus::AddIntOptionMenuEntry::__anon80c11d0b0302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 452 · function

```
FDMToolBarMenus::AddIntOptionMenuEntry::__anon80c11d0b0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 452–485

```
451 Захват лямбды — [InPropertyName, InIsEnabledAttribute, InVisibilityAttribute]
453 Объявляет — const FProperty* const OptionProperty = UDynamicMaterialEditorSettings::StaticClass()->FindPropertyByName(InPropertyName);
454 Объявляет — FText DisplayName = FText::GetEmpty();
455 Объявляет — FText Tooltip = FText::GetEmpty();
457 Если (ensure(OptionProperty))
459   Записывает в DisplayName значение OptionProperty->GetDisplayNameText()
460   Записывает в Tooltip значение OptionProperty->GetToolTipText()
463 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
465 Объявляет — FSinglePropertyParams SinglePropertyParams;
466 Записывает в SinglePropertyParams.NamePlacement значение EPropertyNamePlacement::Hidden
468 Объявляет — TSharedRef<ISinglePropertyView> SinglePropertyView = PropertyEditor.CreateSingleProperty(UDynamicMaterialEditorSettings::Get(), InPropertyName, SinglePropertyParams).ToSharedRef();
469 Вызывает SinglePropertyView->SetToolTipText(Tooltip)
470 Вызывает SinglePropertyView->SetEnabled(InIsEnabledAttribute)
471 Вызывает SinglePropertyView->SetVisibility(InVisibilityAttribute)
473 Вызывает InSection.AddEntry(FToolMenuEntry::InitWidget(NAME_None, SNew(SBox) .HAlign(HAlign_Fill) [ SNew(SBox) .WidthOverride(80.0f) .HAlign(HAlign_Right) [ SinglePropertyView ] ], DisplayName))
```

<a id="sym-878822"></a>

## FDMToolBarMenus::CreateSnapshotMaterialMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.cpp, строка 489 · function

```
void FDMToolBarMenus::CreateSnapshotMaterialMenu(UToolMenu * InMenu)
```

AST · строки 489–535

```
491 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
493 Объявляет — const UDMMenuContext* const MenuContext = InMenu->FindContext<UDMMenuContext>();
495 Если (!MenuContext)
497   Завершает вызов без значения
500 Объявляет — UDynamicMaterialModelBase* const MaterialModelBase = MenuContext->GetPreviewModelBase();
502 Если (!MaterialModelBase)
504   Завершает вызов без значения
507 Объявляет — TWeakObjectPtr<UDynamicMaterialModelBase> MaterialModelWeak = MaterialModelBase;
508 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection("SnapshotMaterial", LOCTEXT("SnapshotMaterialSection", "Snapshop Material"));
510 Объявляет — const FText SnapshotNameFormat = LOCTEXT("SnapshotName", "{0}x{0}");
512 Объявляет — const FText SnapshotTooltipFormat = LOCTEXT( "SnapshotMaterialMenuEntryTooltip", "Take a snapshot of the Material Designer Material with the current values and export it as a Texture asset with a resolution of {0} pixels." );
517 Объявляет — const TArray<int32> SnapshotTypeResolutions = {512, 1024, 2048, 4096};
519 Перебор — for (int32 SnapshotTypeResolution : SnapshotTypeResolutions)
521   Объявляет — const FText Name = FText::Format(SnapshotNameFormat, FText::AsNumber(SnapshotTypeResolution));
523   Вызывает NewSection.AddMenuEntry( NAME_None, Name, FText::Format(SnapshotTooltipFormat, Name), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic( &FDMToolBarMenus::SnapshotMaterial, MaterialModelWeak, FIntPoint(SnapshotTypeResolution, SnapshotTypeResolution) )) )
```

<a id="sym-878823"></a>

## FDMToolBarMenus::MakeEditorLayoutMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 24 · prototype

```
TSharedRef<SWidget> FDMToolBarMenus::MakeEditorLayoutMenu(const TSharedPtr<SDMMaterialEditor> & InEditorWidget=nullptr)
```

[Разбор связанной реализации](symbols-0879.md#sym-878807)

<a id="sym-878824"></a>

## FDMToolBarMenus::AddMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 27 · prototype

```
void FDMToolBarMenus::AddMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878808)

<a id="sym-878825"></a>

## FDMToolBarMenus::AddExportMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 29 · prototype

```
void FDMToolBarMenus::AddExportMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878809)

<a id="sym-878826"></a>

## FDMToolBarMenus::AddSettingsMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 31 · prototype

```
void FDMToolBarMenus::AddSettingsMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878810)

<a id="sym-878827"></a>

## FDMToolBarMenus::AddEditorLayoutSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 33 · prototype

```
void FDMToolBarMenus::AddEditorLayoutSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878811)

<a id="sym-878828"></a>

## FDMToolBarMenus::AddAdvancedSection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 35 · prototype

```
void FDMToolBarMenus::AddAdvancedSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878814)

<a id="sym-878829"></a>

## FDMToolBarMenus::AddBoolOptionMenuEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 37 · prototype

```
void FDMToolBarMenus::AddBoolOptionMenuEntry(FToolMenuSection & InSection,const FName & InPropertyName,const FUIAction InAction)
```

[Разбор связанной реализации](symbols-0879.md#sym-878819)

<a id="sym-878830"></a>

## FDMToolBarMenus::AddIntOptionMenuEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 39 · prototype

```
void FDMToolBarMenus::AddIntOptionMenuEntry(FToolMenuSection & InSection,const FName & InPropertyName,TAttribute<bool> InIsEnabledAttribute=TAttribute<bool> (),TAttribute<EVisibility> InVisibilityAttribute=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-0879.md#sym-878820)

<a id="sym-878831"></a>

## FDMToolBarMenus::OpenMaterialEditorFromContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 43 · prototype

```
void FDMToolBarMenus::OpenMaterialEditorFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0879.md#sym-878815)

<a id="sym-878832"></a>

## FDMToolBarMenus::ExportMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 45 · prototype

```
void FDMToolBarMenus::ExportMaterial(TWeakObjectPtr<UDynamicMaterialInstance> InMaterialInstanceWeak)
```

[Разбор связанной реализации](symbols-0879.md#sym-878816)

<a id="sym-878833"></a>

## FDMToolBarMenus::ExportMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 47 · prototype

```
void FDMToolBarMenus::ExportMaterialModel(TWeakObjectPtr<UDynamicMaterialModelBase> InMaterialModelBaseWeak)
```

[Разбор связанной реализации](symbols-0879.md#sym-878817)

<a id="sym-878834"></a>

## FDMToolBarMenus::SnapshotMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 49 · prototype

```
void FDMToolBarMenus::SnapshotMaterial(TWeakObjectPtr<UDynamicMaterialModelBase> InMaterialModelBaseWeak,FIntPoint InTextureSize)
```

[Разбор связанной реализации](symbols-0879.md#sym-878818)

<a id="sym-878835"></a>

## FDMToolBarMenus::CreateSnapshotMaterialMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Menus/DMToolBarMenus.h, строка 51 · prototype

```
void FDMToolBarMenus::CreateSnapshotMaterialMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0879.md#sym-878822)

<a id="sym-878836"></a>

## FDMComponentPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMComponentPropertyRowGenerator.cpp, строка 11 · function

```
const TSharedRef<FDMComponentPropertyRowGenerator> & FDMComponentPropertyRowGenerator::Get()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static TSharedRef<FDMComponentPropertyRowGenerator> Generator = MakeShared<FDMComponentPropertyRowGenerator>();
14 Возвращает Generator
```

<a id="sym-878837"></a>

## FDMComponentPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMComponentPropertyRowGenerator.cpp, строка 17 · function

```
void FDMComponentPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 17–47

```
19 Если (!IsValid(InParams.Object))
21   Завершает вызов без значения
24 Если (InParams.ProcessedObjects.Contains(InParams.Object))
26   Завершает вызов без значения
29 Вызывает InParams.ProcessedObjects.Add(InParams.Object)
31 Объявляет — UDMMaterialComponent* Component = Cast<UDMMaterialComponent>(InParams.Object);
33 Если (!Component)
35   Завершает вызов без значения
38 Объявляет — const TArray<FName>& Properties = Component->GetEditableProperties();
40 Перебор — for (const FName& Property : Properties)
42   Если (Component->IsPropertyVisible(Property))
44     Вызывает AddPropertyEditRows(InParams, Property)
```

<a id="sym-878838"></a>

## FDMComponentPropertyRowGenerator::AddPropertyEditRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMComponentPropertyRowGenerator.cpp, строка 49 · function

```
void FDMComponentPropertyRowGenerator::AddPropertyEditRows(FDMComponentPropertyRowGeneratorParams & InParams,const FName & InProperty)
```

AST · строки 49–83

```
51 Если (!IsValid(InParams.Object))
53   Завершает вызов без значения
56 Объявляет — FProperty* Property = InParams.Object->GetClass()->FindPropertyByName(InProperty);
58 Если (!Property)
60   Завершает вызов без значения
63 Объявляет — void* MemoryPtr = Property->ContainerPtrToValuePtr<void>(InParams.Object);
65 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
67   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, MemoryPtr);
69   Цикл — for (int32 Idx = 0; Idx < ArrayHelper.Num(); ++Idx)
71     Ветка препроцессора — #if ENGINE_MAJOR_VERSION < 5 || (ENGINE_MAJOR_VERSION == 5 && ENGINE_MINOR_VERSION <= 2)
72       Объявляет — void* ElemPtr = ArrayHelper.GetRawPtr(Idx);
73       Ветка препроцессора — #else
74         Объявляет — void* ElemPtr = ArrayHelper.GetElementPtr(Idx);
76     Вызывает AddPropertyEditRows(InParams, ArrayProperty->Inner, ElemPtr)
79 Иначе
81   Вызывает AddPropertyEditRows(InParams, Property, MemoryPtr)
```

<a id="sym-878839"></a>

## FDMComponentPropertyRowGenerator::AddPropertyEditRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMComponentPropertyRowGenerator.cpp, строка 85 · function

```
void FDMComponentPropertyRowGenerator::AddPropertyEditRows(FDMComponentPropertyRowGeneratorParams & InParams,FProperty * InProperty,void * InMemoryPtr)
```

AST · строки 85–111

```
88 Если (InProperty->IsA<FArrayProperty>())
90   Завершает вызов без значения
93 Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InProperty))
95   Если (ObjectProperty->PropertyClass->IsChildOf(UDMMaterialComponent::StaticClass()))
97     Объявляет — UObject** ValuePtr = static_cast<UObject**>(InMemoryPtr);
98     Объявляет — UObject* Value = *ValuePtr;
99     Объявляет — UDMMaterialComponent* ComponentValue = Cast<UDMMaterialComponent>(Value);
101     Объявляет — FDMComponentPropertyRowGeneratorParams ChildParams = InParams;
102     Записывает в ChildParams.Object значение ComponentValue
104     Вызывает FDynamicMaterialEditorModule::GeneratorComponentPropertyRows(ChildParams)
105     Завершает вызов без значения
109 Объявляет — FDMPropertyHandle& Handle = InParams.PropertyRows->Add_GetRef(FDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(InProperty->GetFName())));
110 Записывает в Handle.bEnabled значение !IsDynamic(InParams)
```

<a id="sym-878840"></a>

## FDMComponentPropertyRowGenerator::AllowKeyframeButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMComponentPropertyRowGenerator.cpp, строка 113 · function

```
bool FDMComponentPropertyRowGenerator::AllowKeyframeButton(UDMMaterialComponent * InComponent,FProperty * InProperty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–116

```
115 Возвращает false
```

<a id="sym-878841"></a>

## FDMComponentPropertyRowGenerator::IsDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMComponentPropertyRowGenerator.cpp, строка 118 · function

```
bool FDMComponentPropertyRowGenerator::IsDynamic(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 118–121

```
120 Возвращает InParams.PreviewMaterialModelBase && InParams.PreviewMaterialModelBase->IsA<UDynamicMaterialModelDynamic>()
```

<a id="sym-878842"></a>

## FDMInputThroughputPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMInputThroughputPropertyRowGenerator.cpp, строка 10 · function

```
const TSharedRef<FDMInputThroughputPropertyRowGenerator> & FDMInputThroughputPropertyRowGenerator::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static TSharedRef<FDMInputThroughputPropertyRowGenerator> Generator = MakeShared<FDMInputThroughputPropertyRowGenerator>();
13 Возвращает Generator
```

<a id="sym-878843"></a>

## FDMInputThroughputPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMInputThroughputPropertyRowGenerator.cpp, строка 16 · function

```
void FDMInputThroughputPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 16–53

```
18 Если (!IsValid(InParams.Object))
20   Завершает вызов без значения
23 Если (InParams.ProcessedObjects.Contains(InParams.Object))
25   Завершает вызов без значения
28 Объявляет — UDMMaterialStageInputThroughput* InputThroughput = Cast<UDMMaterialStageInputThroughput>(InParams.Object);
30 Если (!InputThroughput)
32   Завершает вызов без значения
35 Вызывает InParams.ProcessedObjects.Add(InputThroughput)
37 Если (UDMMaterialSubStage* SubStage = InputThroughput->GetSubStage())
39   Вызывает InParams.ProcessedObjects.Add(SubStage)
42 Объявляет — UDMMaterialStageThroughput* Throughput = InputThroughput->GetMaterialStageThroughput();
44 Если (!Throughput)
46   Завершает вызов без значения
49 Объявляет — FDMComponentPropertyRowGeneratorParams ThroughputParams = InParams;
50 Записывает в ThroughputParams.Object значение Throughput
52 Вызывает FDMThroughputPropertyRowGenerator::AddComponentProperties(ThroughputParams)
```

<a id="sym-878844"></a>

## FDMInputThroughputPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMInputThroughputPropertyRowGenerator.h, строка 10 · prototype

```
const TSharedRef<FDMInputThroughputPropertyRowGenerator> & FDMInputThroughputPropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878842)

<a id="sym-878845"></a>

## FDMInputThroughputPropertyRowGenerator::~FDMInputThroughputPropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMInputThroughputPropertyRowGenerator.h, строка 12 · prototype

```
FDMInputThroughputPropertyRowGenerator::~FDMInputThroughputPropertyRowGenerator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878846"></a>

## FDMInputThroughputPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMInputThroughputPropertyRowGenerator.h, строка 15 · prototype

```
void FDMInputThroughputPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878843)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-878847"></a>

## FDMMaterialEffectFunctionPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialEffectFunctionPropertyRowGenerator.cpp, строка 16 · function

```
const TSharedRef<FDMMaterialEffectFunctionPropertyRowGenerator> & FDMMaterialEffectFunctionPropertyRowGenerator::Get()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static TSharedRef<FDMMaterialEffectFunctionPropertyRowGenerator> Generator = MakeShared<FDMMaterialEffectFunctionPropertyRowGenerator>();
19 Возвращает Generator
```

<a id="sym-878848"></a>

## FDMMaterialEffectFunctionPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialEffectFunctionPropertyRowGenerator.cpp, строка 22 · function

```
void FDMMaterialEffectFunctionPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 22–124

```
24 Если (!IsValid(InParams.Object))
26   Завершает вызов без значения
29 Если (InParams.ProcessedObjects.Contains(InParams.Object))
31   Завершает вызов без значения
34 Объявляет — UDMMaterialEffectFunction* EffectFunction = Cast<UDMMaterialEffectFunction>(InParams.Object);
36 Если (!EffectFunction)
38   Завершает вызов без значения
41 Вызывает InParams.ProcessedObjects.Add(InParams.Object)
43 Объявляет — UMaterialFunctionInterface* MaterialFunction = EffectFunction->GetMaterialFunction();
45 Если (!IsValid(MaterialFunction))
47   Завершает вызов без значения
50 Объявляет — TArray<FFunctionExpressionInput> Inputs;
51 Объявляет — TArray<FFunctionExpressionOutput> Outputs;
52 Вызывает MaterialFunction->GetInputsAndOutputs(Inputs, Outputs)
54 Если (Inputs.Num() != EffectFunction->GetInputValues().Num())
56   Завершает вызов без значения
59 Объявляет — const TArray<TObjectPtr<UDMMaterialValue>>& InputValues = EffectFunction->GetInputValues();
61 Цикл — for (int32 InputIndex = 0; InputIndex < InputValues.Num(); ++InputIndex)
63   Объявляет — UDMMaterialValue* Value = InputValues[InputIndex].Get();
65   Если (!IsValid(Value))
67     Переходит к следующей итерации — continue;
70   Если (!Inputs[InputIndex].ExpressionInput)
72     Переходит к следующей итерации — continue;
75   Объявляет — TArray<FDMPropertyHandle> ValuePropertyRows;
77   Объявляет — FDMComponentPropertyRowGeneratorParams ValueParams = InParams;
78   Записывает в ValueParams.Object значение Value
79   Записывает в ValueParams.PropertyRows значение &ValuePropertyRows
81   Вызывает FDynamicMaterialEditorModule::GeneratorComponentPropertyRows(ValueParams)
83   Если (ValuePropertyRows.Num() == 1)
85     Записывает в ValuePropertyRows[0].NameOverride значение FText::FromName(Inputs[InputIndex].ExpressionInput->InputName)
87   Иначе
89     Объявляет — static const FText NameFormat = LOCTEXT("ValueFormat", "{0}[{1}]");
91     Цикл — for (int32 ValuePropertyIndex = 0; ValuePropertyIndex < ValuePropertyRows.Num(); ++ValuePropertyIndex)
93       Записывает в ValuePropertyRows[ValuePropertyIndex].NameOverride значение FText::Format( NameFormat, FText::FromName(Inputs[InputIndex].ExpressionInput->InputName), FText::AsNumber(ValuePropertyIndex + 1) )
101   Объявляет — const FText Description = FText::FromString(Inputs[InputIndex].ExpressionInput->Description);
103   Объявляет — const FText MaterialInputFormat = LOCTEXT("MaterialInputFormat", "{0} Inputs");
104   Объявляет — const FText MaterialInputText = FText::Format(MaterialInputFormat, EffectFunction->GetEffectName());
105   Объявляет — const FName MaterialInputName = *MaterialInputText.ToString();
107   Перебор — for (FDMPropertyHandle& ValuePropertyRow : ValuePropertyRows)
109     Записывает в ValuePropertyRow.NameToolTipOverride значение Description
110     Записывает в ValuePropertyRow.CategoryOverrideName значение MaterialInputName
112     Если (ValuePropertyRow.PreviewHandle.PropertyHandle.IsValid())
114       Вызывает UDMMaterialFunctionFunctionLibrary::ApplyMetaData( Inputs[InputIndex], ValuePropertyRow.PreviewHandle.PropertyHandle.ToSharedRef() )
122   Вызывает InParams.PropertyRows->Append(ValuePropertyRows)
```

<a id="sym-878849"></a>

## FDMMaterialEffectFunctionPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialEffectFunctionPropertyRowGenerator.h, строка 10 · prototype

```
const TSharedRef<FDMMaterialEffectFunctionPropertyRowGenerator> & FDMMaterialEffectFunctionPropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878847)

<a id="sym-878850"></a>

## FDMMaterialEffectFunctionPropertyRowGenerator::~FDMMaterialEffectFunctionPropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialEffectFunctionPropertyRowGenerator.h, строка 12 · prototype

```
FDMMaterialEffectFunctionPropertyRowGenerator::~FDMMaterialEffectFunctionPropertyRowGenerator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878851"></a>

## FDMMaterialEffectFunctionPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialEffectFunctionPropertyRowGenerator.h, строка 15 · prototype

```
void FDMMaterialEffectFunctionPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878848)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-878852"></a>

## FDMMaterialModelPropertyRowGenerator::AddMaterialModelProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialModelPropertyRowGenerator.cpp, строка 15 · function

```
void FDMMaterialModelPropertyRowGenerator::AddMaterialModelProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 15–81

```
17 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = Cast<UDynamicMaterialModelBase>(InParams.Object);
19 Если (!MaterialModelBase)
21   Завершает вызов без значения
24 Объявляет — UDynamicMaterialModel* MaterialModel = MaterialModelBase->ResolveMaterialModel();
26 Если (!MaterialModel)
28   Завершает вызов без значения
31 Вызывает AddGlobalValue(InParams, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalOffsetValueName), LOCTEXT("GlobalOffset", "Global Offset"))
35 Вызывает AddGlobalValue(InParams, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalTilingValueName), LOCTEXT("GlobalTiling", "Global Tiling"))
39 Вызывает AddGlobalValue(InParams, MaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalRotationValueName), LOCTEXT("GlobalRotation", "Global Rotation"))
43 Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModelBase))
45   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, Domain))
48   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, BlendMode))
51   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, ShadingModel))
54   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, UsageFlags))
57   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, GeneralFlags))
60   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, LightingFlags))
63   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, TranslucencyFlags))
66   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, OpacityMaskClipValue))
69   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, MotionFlags))
72   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, ForwardRendererFlags))
75   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, DisplacementMagnitude))
78   Вызывает AddVariable(InParams, EditorOnlyData, GET_MEMBER_NAME_CHECKED(UDynamicMaterialModelEditorOnlyData, DisplacementCenter))
```

<a id="sym-878853"></a>

## FDMMaterialModelPropertyRowGenerator::AddGlobalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialModelPropertyRowGenerator.cpp, строка 83 · function

```
void FDMMaterialModelPropertyRowGenerator::AddGlobalValue(FDMComponentPropertyRowGeneratorParams & InParams,UDMMaterialComponent * InComponent,const FText & InNameOverride)
```

AST · строки 83–122

```
86 Если (UDynamicMaterialModelDynamic* MaterialModelDynamic = Cast<UDynamicMaterialModelDynamic>(InParams.Object))
88   Записывает в InComponent значение MaterialModelDynamic->GetComponentDynamic(InComponent->GetFName())
90   Если (!InComponent)
92     Завершает вызов без значения
96 Объявляет — FDMComponentPropertyRowGeneratorParams GlobalValueParams = InParams;
97 Записывает в GlobalValueParams.Object значение InComponent
99 Объявляет — FDMPropertyHandle& ComponentHandle = InParams.PropertyRows->Add_GetRef(FDMWidgetLibrary::Get().GetPropertyHandle( GlobalValueParams.CreatePropertyHandleParams(UDMMaterialValue::ValueName) ));
103 Записывает в ComponentHandle.CategoryOverrideName значение *LOCTEXT("MaterialSettings", "Material Settings").ToString()
104 Записывает в ComponentHandle.NameOverride значение InNameOverride
106 Если (UDMMaterialValue* MaterialValue = Cast<UDMMaterialValue>(InComponent))
108   Записывает в ComponentHandle.ResetToDefaultOverride значение FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateUObject(MaterialValue, &UDMMaterialValue::CanResetToDefault), FResetToDefaultHandler::CreateUObject(MaterialValue, &UDMMaterialValue::ResetToDefault), /* Propagate to children */ false )
114 Иначе
114   Если (UDMMaterialValueDynamic* MaterialValueDynamic = Cast<UDMMaterialValueDynamic>(InComponent))
116     Записывает в ComponentHandle.ResetToDefaultOverride значение FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateUObject(MaterialValueDynamic, &UDMMaterialValueDynamic::CanResetToDefault), FResetToDefaultHandler::CreateUObject(MaterialValueDynamic, &UDMMaterialValueDynamic::ResetToDefault), /* Propagate to children */ false )
```

<a id="sym-878854"></a>

## FDMMaterialModelPropertyRowGenerator::AddVariable

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialModelPropertyRowGenerator.cpp, строка 124 · function

```
void FDMMaterialModelPropertyRowGenerator::AddVariable(FDMComponentPropertyRowGeneratorParams & InParams,UObject * InObject,FName InPropertyName)
```

AST · строки 124–135

```
126 Объявляет — FDMComponentPropertyRowGeneratorParams VariableParams = InParams;
127 Записывает в VariableParams.Object значение InObject
129 Объявляет — FDMPropertyHandle& ValueHandle = InParams.PropertyRows->Add_GetRef(FDMWidgetLibrary::Get().GetPropertyHandle( VariableParams.CreatePropertyHandleParams(InPropertyName) ));
133 Записывает в ValueHandle.CategoryOverrideName значение *LOCTEXT("MaterialType", "Material Type").ToString()
134 Записывает в ValueHandle.bEnabled значение !IsDynamic(Cast<UDynamicMaterialModelBase>(InParams.Object))
```

<a id="sym-878855"></a>

## FDMMaterialModelPropertyRowGenerator::IsDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialModelPropertyRowGenerator.cpp, строка 137 · function

```
bool FDMMaterialModelPropertyRowGenerator::IsDynamic(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 137–140

```
139 Возвращает !!Cast<UDynamicMaterialModelDynamic>(InMaterialModelBase)
```

<a id="sym-878856"></a>

## FDMMaterialModelPropertyRowGenerator::AddMaterialModelProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialModelPropertyRowGenerator.h, строка 28 · prototype

```
void FDMMaterialModelPropertyRowGenerator::AddMaterialModelProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878852)

Комментарий исходника

```
Generate properties for the given component.
@param InGlobalSettingEditorWidget The edit widget generating the properties.
@param InMaterialModelBase The model being edited.
@param InOutPropertyRows The generated rows.
```

<a id="sym-878857"></a>

## FDMMaterialModelPropertyRowGenerator::AddGlobalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialModelPropertyRowGenerator.h, строка 30 · prototype

```
void FDMMaterialModelPropertyRowGenerator::AddGlobalValue(FDMComponentPropertyRowGeneratorParams & InParams,UDMMaterialComponent * InComponent,const FText & InNameOverride)
```

[Разбор связанной реализации](symbols-0879.md#sym-878853)

<a id="sym-878858"></a>

## FDMMaterialModelPropertyRowGenerator::AddVariable

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialModelPropertyRowGenerator.h, строка 33 · prototype

```
void FDMMaterialModelPropertyRowGenerator::AddVariable(FDMComponentPropertyRowGeneratorParams & InParams,UObject * InObject,FName InPropertyName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878854)

<a id="sym-878859"></a>

## FDMMaterialModelPropertyRowGenerator::IsDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialModelPropertyRowGenerator.h, строка 37 · prototype

```
bool FDMMaterialModelPropertyRowGenerator::IsDynamic(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0879.md#sym-878855)

Комментарий исходника

```
Returns true if the component edit widget is editing a Material Designer Dynamic.
```

<a id="sym-878860"></a>

## FDMMaterialStageFunctionPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialStageFunctionPropertyRowGenerator.cpp, строка 17 · function

```
const TSharedRef<FDMMaterialStageFunctionPropertyRowGenerator> & FDMMaterialStageFunctionPropertyRowGenerator::Get()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static TSharedRef<FDMMaterialStageFunctionPropertyRowGenerator> Generator = MakeShared<FDMMaterialStageFunctionPropertyRowGenerator>();
20 Возвращает Generator
```

<a id="sym-878861"></a>

## FDMMaterialStageFunctionPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialStageFunctionPropertyRowGenerator.cpp, строка 23 · function

```
void FDMMaterialStageFunctionPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 23–146

```
25 Если (!IsValid(InParams.Object))
27   Завершает вызов без значения
30 Если (InParams.ProcessedObjects.Contains(InParams.Object))
32   Завершает вызов без значения
35 Объявляет — UDMMaterialStageInputFunction* StageInputFunction = Cast<UDMMaterialStageInputFunction>(InParams.Object);
37 Если (!StageInputFunction)
39   Завершает вызов без значения
42 Объявляет — UDMMaterialStageFunction* MaterialStageFunction = StageInputFunction->GetMaterialStageFunction();
44 Если (!MaterialStageFunction)
46   Завершает вызов без значения
49 Объявляет — TArray<FDMPropertyHandle> AllValuePropertyRows;
51 Вызывает InParams.ProcessedObjects.Add(InParams.Object)
53 Если (UMaterialFunctionInterface* MaterialFunction = MaterialStageFunction->GetMaterialFunction())
55   Объявляет — TArray<FFunctionExpressionInput> Inputs;
56   Объявляет — TArray<FFunctionExpressionOutput> Outputs;
57   Вызывает MaterialFunction->GetInputsAndOutputs(Inputs, Outputs)
59   Объявляет — TArray<UDMMaterialValue*> InputValues = MaterialStageFunction->GetInputValues();
62   Если (Inputs.Num() != (InputValues.Num() + 1))
64     Завершает вызов без значения
67   Цикл — for (int32 InputIndex = 0; InputIndex < InputValues.Num(); ++InputIndex)
69     Объявляет — FFunctionExpressionInput& Input = Inputs[InputIndex + 1];
70     Объявляет — UDMMaterialValue* Value = InputValues[InputIndex];
72     Если (!IsValid(Value))
74       Переходит к следующей итерации — continue;
77     Если (!Input.ExpressionInput)
79       Переходит к следующей итерации — continue;
82     Объявляет — TArray<FDMPropertyHandle> ValuePropertyRows;
84     Объявляет — FDMComponentPropertyRowGeneratorParams ValueParams = InParams;
85     Записывает в ValueParams.Object значение Value
86     Записывает в ValueParams.PropertyRows значение &ValuePropertyRows
88     Вызывает FDynamicMaterialEditorModule::GeneratorComponentPropertyRows(ValueParams)
90     Если (ValuePropertyRows.Num() == 1)
92       Записывает в ValuePropertyRows[0].NameOverride значение FText::FromName(Input.ExpressionInput->InputName)
94     Иначе
96       Объявляет — static const FText NameFormat = LOCTEXT("ValueFormat", "{0}[{1}]");
98       Цикл — for (int32 ValuePropertyIndex = 0; ValuePropertyIndex < ValuePropertyRows.Num(); ++ValuePropertyIndex)
100         Записывает в ValuePropertyRows[ValuePropertyIndex].NameOverride значение FText::Format( NameFormat, FText::FromName(Input.ExpressionInput->InputName), FText::AsNumber(ValuePropertyIndex + 1) )
108     Объявляет — const FText Description = FText::FromString(Input.ExpressionInput->Description);
110     Объявляет — FText MaterialInputText = FText::FromString(MaterialFunction->GetUserExposedCaption());
112     Если (MaterialInputText.IsEmpty())
114       Записывает в MaterialInputText значение LOCTEXT("Function", "Function")
117     Объявляет — const FText MaterialInputFormat = LOCTEXT("MaterialInputFormat", "{0} Inputs");
118     Записывает в MaterialInputText значение FText::Format(MaterialInputFormat, MaterialInputText)
119     Объявляет — const FName MaterialInputName = *MaterialInputText.ToString();
121     Перебор — for (FDMPropertyHandle& ValuePropertyRow : ValuePropertyRows)
123       Записывает в ValuePropertyRow.NameToolTipOverride значение Description
124       Записывает в ValuePropertyRow.CategoryOverrideName значение MaterialInputName
126       Если (ValuePropertyRow.PreviewHandle.PropertyHandle.IsValid())
129         Вызывает UDMMaterialFunctionFunctionLibrary::ApplyMetaData( Inputs[InputIndex + 1], ValuePropertyRow.PreviewHandle.PropertyHandle.ToSharedRef() )
136     Вызывает AllValuePropertyRows.Append(ValuePropertyRows)
140 Объявляет — FDMComponentPropertyRowGeneratorParams FunctionParams = InParams;
141 Записывает в FunctionParams.Object значение MaterialStageFunction
143 Вызывает FDynamicMaterialEditorModule::GeneratorComponentPropertyRows(FunctionParams)
145 Вызывает InParams.PropertyRows->Append(AllValuePropertyRows)
```

<a id="sym-878862"></a>

## FDMMaterialStageFunctionPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialStageFunctionPropertyRowGenerator.h, строка 10 · prototype

```
const TSharedRef<FDMMaterialStageFunctionPropertyRowGenerator> & FDMMaterialStageFunctionPropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878860)

<a id="sym-878863"></a>

## FDMMaterialStageFunctionPropertyRowGenerator::~FDMMaterialStageFunctionPropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialStageFunctionPropertyRowGenerator.h, строка 12 · prototype

```
FDMMaterialStageFunctionPropertyRowGenerator::~FDMMaterialStageFunctionPropertyRowGenerator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878864"></a>

## FDMMaterialStageFunctionPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialStageFunctionPropertyRowGenerator.h, строка 15 · prototype

```
void FDMMaterialStageFunctionPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878861)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-878865"></a>

## FDMMaterialValueDynamicPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValueDynamicPropertyRowGenerator.cpp, строка 13 · function

```
const TSharedRef<FDMMaterialValueDynamicPropertyRowGenerator> & FDMMaterialValueDynamicPropertyRowGenerator::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static TSharedRef<FDMMaterialValueDynamicPropertyRowGenerator> Generator = MakeShared<FDMMaterialValueDynamicPropertyRowGenerator>();
16 Возвращает Generator
```

<a id="sym-878866"></a>

## FDMMaterialValueDynamicPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValueDynamicPropertyRowGenerator.cpp, строка 19 · function

```
void FDMMaterialValueDynamicPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 19–91

```
21 Если (!IsValid(InParams.Object))
23   Завершает вызов без значения
26 Если (InParams.ProcessedObjects.Contains(InParams.Object))
28   Завершает вызов без значения
31 Объявляет — UDMMaterialValueDynamic* ValueDynamic = Cast<UDMMaterialValueDynamic>(InParams.Object);
33 Если (!ValueDynamic)
35   Завершает вызов без значения
39 Если (ValueDynamic->GetClass() == UDMMaterialValueDynamic::StaticClass())
41   Завершает вызов без значения
44 Объявляет — UDMMaterialValue* ParentValue = ValueDynamic->GetParentValue();
46 Если (!ParentValue)
48   Завершает вызов без значения
51 Вызывает InParams.ProcessedObjects.Add(InParams.Object)
53 Если (ParentValue->AllowEditValue())
55   Объявляет — FDMPropertyHandleGenerateParams Params;
56   Записывает в Params.Widget значение InParams.Owner
57   Объявляет — FDMPropertyHandle Handle = FDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(UDMMaterialValue::ValueName));
59   Записывает в Handle.ResetToDefaultOverride значение FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateUObject(ValueDynamic, &UDMMaterialValueDynamic::CanResetToDefault), FResetToDefaultHandler::CreateUObject(ValueDynamic, &UDMMaterialValueDynamic::ResetToDefault) )
64   Записывает в Handle.bEnabled значение true
66   Вызывает InParams.PropertyRows->Add(Handle)
69 Объявляет — const TArray<FName>& Properties = ParentValue->GetEditableProperties();
70 Объявляет — const int32 StartRow = InParams.PropertyRows->Num();
72 Перебор — for (const FName& Property : Properties)
74   Если (Property == UDMMaterialValue::ValueName)
76     Переходит к следующей итерации — continue;
79   Если (ValueDynamic->IsPropertyVisible(Property))
81     Вызывает AddPropertyEditRows(InParams, Property)
85 Объявляет — const int32 EndRow = InParams.PropertyRows->Num();
87 Цикл — for (int32 RowIndex = StartRow; RowIndex < EndRow; ++RowIndex)
89   Записывает в (*InParams.PropertyRows)[RowIndex].bEnabled значение false
```

<a id="sym-878867"></a>

## FDMMaterialValueDynamicPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValueDynamicPropertyRowGenerator.h, строка 10 · prototype

```
const TSharedRef<FDMMaterialValueDynamicPropertyRowGenerator> & FDMMaterialValueDynamicPropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878865)

<a id="sym-878868"></a>

## FDMMaterialValueDynamicPropertyRowGenerator::~FDMMaterialValueDynamicPropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValueDynamicPropertyRowGenerator.h, строка 12 · prototype

```
FDMMaterialValueDynamicPropertyRowGenerator::~FDMMaterialValueDynamicPropertyRowGenerator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878869"></a>

## FDMMaterialValueDynamicPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValueDynamicPropertyRowGenerator.h, строка 15 · prototype

```
void FDMMaterialValueDynamicPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878866)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-878870"></a>

## FDMMaterialValuePropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValuePropertyRowGenerator.cpp, строка 16 · function

```
const TSharedRef<FDMMaterialValuePropertyRowGenerator> & FDMMaterialValuePropertyRowGenerator::Get()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static TSharedRef<FDMMaterialValuePropertyRowGenerator> Generator = MakeShared<FDMMaterialValuePropertyRowGenerator>();
19 Возвращает Generator
```

<a id="sym-878871"></a>

## FDMMaterialValuePropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValuePropertyRowGenerator.cpp, строка 22 · function

```
void FDMMaterialValuePropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 22–96

```
24 Если (!IsValid(InParams.Object))
26   Завершает вызов без значения
29 Если (InParams.ProcessedObjects.Contains(InParams.Object))
31   Завершает вызов без значения
34 Объявляет — UDMMaterialValue* Value = Cast<UDMMaterialValue>(InParams.Object);
36 Если (!Value)
38   Завершает вызов без значения
42 Если (Value->GetClass() == UDMMaterialValue::StaticClass())
44   Завершает вызов без значения
47 Вызывает InParams.ProcessedObjects.Add(InParams.Object)
49 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = static_cast<const SDMMaterialComponentEditor*>(InParams.Owner)->GetEditorWidget())
51   Если (UDynamicMaterialModelBase* PreviewMaterialModelBase = EditorWidget->GetPreviewMaterialModelBase())
53     Если (UDynamicMaterialModelDynamic* MaterialModelDynamic = Cast<UDynamicMaterialModelDynamic>(PreviewMaterialModelBase))
55       Если (UDMMaterialComponentDynamic* ComponentDynamic = MaterialModelDynamic->GetComponentDynamic(Value->GetFName()))
57         Объявляет — FDMComponentPropertyRowGeneratorParams DynamicComponentParams = InParams;
58         Записывает в DynamicComponentParams.Object значение ComponentDynamic
60         Вызывает FDynamicMaterialEditorModule::Get().GeneratorComponentPropertyRows(DynamicComponentParams)
63       Завершает вызов без значения
68 Если (Value->AllowEditValue())
70   Объявляет — FDMPropertyHandle Handle = FDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(UDMMaterialValue::ValueName));
72   Записывает в Handle.ResetToDefaultOverride значение FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateUObject(Value, &UDMMaterialValue::CanResetToDefault), FResetToDefaultHandler::CreateUObject(Value, &UDMMaterialValue::ResetToDefault) )
77   Записывает в Handle.bEnabled значение true
79   Вызывает InParams.PropertyRows->Add(Handle)
82 Объявляет — const TArray<FName>& Properties = Value->GetEditableProperties();
84 Перебор — for (const FName& Property : Properties)
86   Если (Property == UDMMaterialValue::ValueName)
88     Переходит к следующей итерации — continue;
91   Если (Value->IsPropertyVisible(Property))
93     Вызывает AddPropertyEditRows(InParams, Property)
```

<a id="sym-878872"></a>

## FDMMaterialValuePropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValuePropertyRowGenerator.h, строка 10 · prototype

```
const TSharedRef<FDMMaterialValuePropertyRowGenerator> & FDMMaterialValuePropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878870)

<a id="sym-878873"></a>

## FDMMaterialValuePropertyRowGenerator::~FDMMaterialValuePropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValuePropertyRowGenerator.h, строка 12 · prototype

```
FDMMaterialValuePropertyRowGenerator::~FDMMaterialValuePropertyRowGenerator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878874"></a>

## FDMMaterialValuePropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMMaterialValuePropertyRowGenerator.h, строка 15 · prototype

```
void FDMMaterialValuePropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878871)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-878875"></a>

## FDMStagePropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMStagePropertyRowGenerator.cpp, строка 13 · function

```
const TSharedRef<FDMStagePropertyRowGenerator> & FDMStagePropertyRowGenerator::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static TSharedRef<FDMStagePropertyRowGenerator> Generator = MakeShared<FDMStagePropertyRowGenerator>();
16 Возвращает Generator
```

<a id="sym-878876"></a>

## FDMStagePropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMStagePropertyRowGenerator.cpp, строка 19 · function

```
void FDMStagePropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 19–54

```
21 Если (!IsValid(InParams.Object))
23   Завершает вызов без значения
26 Если (InParams.ProcessedObjects.Contains(InParams.Object))
28   Завершает вызов без значения
31 Объявляет — UDMMaterialStage* Stage = Cast<UDMMaterialStage>(InParams.Object);
33 Если (!Stage)
35   Завершает вызов без значения
38 Объявляет — UDMMaterialStageSource* Source = Stage->GetSource();
40 Если (!Source)
42   Завершает вызов без значения
45 Объявляет — FDMComponentPropertyRowGeneratorParams SourceParams = InParams;
46 Записывает в SourceParams.Object значение Source
48 Вызывает FDynamicMaterialEditorModule::GeneratorComponentPropertyRows(SourceParams)
50 Объявляет — FDMComponentPropertyRowGeneratorParams StageParams = InParams;
51 Записывает в StageParams.Object значение Stage
53 Вызывает FDMComponentPropertyRowGenerator::AddComponentProperties(StageParams)
```

<a id="sym-878877"></a>

## FDMStagePropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMStagePropertyRowGenerator.h, строка 14 · prototype

```
const TSharedRef<FDMStagePropertyRowGenerator> & FDMStagePropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878875)

<a id="sym-878878"></a>

## FDMStagePropertyRowGenerator::~FDMStagePropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMStagePropertyRowGenerator.h, строка 16 · prototype

```
FDMStagePropertyRowGenerator::~FDMStagePropertyRowGenerator()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878879"></a>

## FDMStagePropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMStagePropertyRowGenerator.h, строка 19 · prototype

```
void FDMStagePropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878876)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-878880"></a>

## FDMTextureUVDynamicPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 22 · function

```
const TSharedRef<FDMTextureUVDynamicPropertyRowGenerator> & FDMTextureUVDynamicPropertyRowGenerator::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static TSharedRef<FDMTextureUVDynamicPropertyRowGenerator> Generator = MakeShared<FDMTextureUVDynamicPropertyRowGenerator>();
25 Возвращает Generator
```

<a id="sym-878881"></a>

## UE::DynamicMaterialEditor::Private::AddTextureUVDynamicPropertyRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 30 · prototype

```
void UE::DynamicMaterialEditor::Private::AddTextureUVDynamicPropertyRow(FDMComponentPropertyRowGeneratorParams & InParams,UDMMaterialComponent * InComponent,FName InProperty,bool bInEnabled)
```

[Разбор связанной реализации](symbols-0879.md#sym-878888)

<a id="sym-878882"></a>

## UE::DynamicMaterialEditor::Private::AddTextureUVDynamicVisualizerRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 33 · prototype

```
void UE::DynamicMaterialEditor::Private::AddTextureUVDynamicVisualizerRow(FDMComponentPropertyRowGeneratorParams & InParams,UDMTextureUVDynamic * InTextureUVDynamic)
```

[Разбор связанной реализации](symbols-0879.md#sym-878889)

<a id="sym-878883"></a>

## UE::DynamicMaterialEditor::Private::CanResetTextureUVDynamicDynamicPropertyToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 35 · prototype

```
bool UE::DynamicMaterialEditor::Private::CanResetTextureUVDynamicDynamicPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0879.md#sym-878890)

<a id="sym-878884"></a>

## UE::DynamicMaterialEditor::Private::ResetTextureUVDynamicDynamicPropertyToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 37 · prototype

```
void UE::DynamicMaterialEditor::Private::ResetTextureUVDynamicDynamicPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0879.md#sym-878891)

<a id="sym-878885"></a>

## FDMTextureUVDynamicPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 40 · function

```
void FDMTextureUVDynamicPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 40–77

```
42 Если (!IsValid(InParams.Object))
44   Завершает вызов без значения
47 Если (InParams.ProcessedObjects.Contains(InParams.Object))
49   Завершает вызов без значения
52 Объявляет — UDMTextureUVDynamic* TextureUVDynamic = Cast<UDMTextureUVDynamic>(InParams.Object);
54 Если (!TextureUVDynamic)
56   Завершает вызов без значения
59 Объявляет — UDMTextureUV* TextureUV = TextureUVDynamic->GetParentTextureUV();
61 Если (!TextureUV)
63   Завершает вызов без значения
66 Вызывает InParams.ProcessedObjects.Add(InParams.Object)
68 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
70 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUVDynamic, UDMTextureUV::NAME_Offset, /* Enabled */ true)
71 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUVDynamic, UDMTextureUV::NAME_Rotation, /* Enabled */ true)
72 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUVDynamic, UDMTextureUV::NAME_Tiling, /* Enabled */ true)
73 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUVDynamic, UDMTextureUV::NAME_Pivot, /* Enabled */ true)
74 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUV, UDMTextureUV::NAME_bMirrorOnX, /* Enabled */ false)
75 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUV, UDMTextureUV::NAME_bMirrorOnY, /* Enabled */ false)
76 Вызывает AddTextureUVDynamicVisualizerRow(InParams, TextureUVDynamic)
```

<a id="sym-878886"></a>

## FDMTextureUVDynamicPropertyRowGenerator::AddPopoutComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 79 · function

```
void FDMTextureUVDynamicPropertyRowGenerator::AddPopoutComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 79–108

```
81 Если (!IsValid(InParams.Object))
83   Завершает вызов без значения
86 Объявляет — UDMTextureUVDynamic* TextureUVDynamic = Cast<UDMTextureUVDynamic>(InParams.Object);
88 Если (!TextureUVDynamic)
90   Завершает вызов без значения
93 Объявляет — UDMTextureUV* TextureUV = TextureUVDynamic->GetParentTextureUV();
95 Если (!TextureUV)
97   Завершает вызов без значения
100 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
102 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUVDynamic, UDMTextureUV::NAME_Offset, /* Enabled */ true)
103 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUVDynamic, UDMTextureUV::NAME_Rotation, /* Enabled */ true)
104 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUVDynamic, UDMTextureUV::NAME_Tiling, /* Enabled */ true)
105 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUVDynamic, UDMTextureUV::NAME_Pivot, /* Enabled */ true)
106 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUV, UDMTextureUV::NAME_bMirrorOnX, /* Enabled */ false)
107 Вызывает AddTextureUVDynamicPropertyRow(InParams, TextureUV, UDMTextureUV::NAME_bMirrorOnY, /* Enabled */ false)
```

<a id="sym-878887"></a>

## FDMTextureUVDynamicPropertyRowGenerator::AllowKeyframeButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 110 · function

```
bool FDMTextureUVDynamicPropertyRowGenerator::AllowKeyframeButton(UDMMaterialComponent * InComponent,FProperty * InProperty)
```

AST · строки 110–123

```
112 Если (InProperty)
114   Объявляет — const bool* AddKeyframeButtonPtr = UDMTextureUV::TextureProperties.Find(InProperty->GetFName());
116   Если (AddKeyframeButtonPtr)
118     Возвращает *AddKeyframeButtonPtr
122 Возвращает FDMComponentPropertyRowGenerator::AllowKeyframeButton(InComponent, InProperty)
```

<a id="sym-878888"></a>

## UE::DynamicMaterialEditor::Private::AddTextureUVDynamicPropertyRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 125 · function

```
void UE::DynamicMaterialEditor::Private::AddTextureUVDynamicPropertyRow(FDMComponentPropertyRowGeneratorParams & InParams,UDMMaterialComponent * InComponent,FName InProperty,bool bInEnabled)
```

Границы Ctags · строки 125–139

```
128 Объявляет — FDMComponentPropertyRowGeneratorParams ComponentParams = InParams;
129 Записывает в ComponentParams.Object значение InComponent
131 Объявляет — FDMPropertyHandle& NewHandle = InParams.PropertyRows->Add_GetRef(FDMWidgetLibrary::Get().GetPropertyHandle(ComponentParams.CreatePropertyHandleParams(InProperty)));
133 Записывает в NewHandle.ResetToDefaultOverride значение FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateStatic(&UE::DynamicMaterialEditor::Private::CanResetTextureUVDynamicDynamicPropertyToDefault), FResetToDefaultHandler::CreateStatic(&UE::DynamicMaterialEditor::Private::ResetTextureUVDynamicDynamicPropertyToDefault) )
138 Записывает в NewHandle.bEnabled значение bInEnabled
```

<a id="sym-878889"></a>

## UE::DynamicMaterialEditor::Private::AddTextureUVDynamicVisualizerRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 141 · function

```
void UE::DynamicMaterialEditor::Private::AddTextureUVDynamicVisualizerRow(FDMComponentPropertyRowGeneratorParams & InParams,UDMTextureUVDynamic * InTextureUVDynamic)
```

Границы Ctags · строки 141–174

```
144 Объявляет — UDMTextureUV* TextureUV = InTextureUVDynamic->GetParentTextureUV();
146 Если (!TextureUV)
148   Завершает вызов без значения
152 Объявляет — UDMMaterialStage* Stage = TextureUV->GetTypedParent<UDMMaterialStage>(/* Allow Subclasses */ false);
154 Если (!Stage)
156   Завершает вызов без значения
159 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = static_cast<const SDMMaterialComponentEditor*>(InParams.Owner)->GetEditorWidget();
161 Если (!EditorWidget.IsValid())
163   Завершает вызов без значения
166 Объявляет — FDMPropertyHandle VisualizerHandle;
167 Записывает в VisualizerHandle.NameOverride значение LOCTEXT("Visualizer", "UV Visualizer")
168 Записывает в VisualizerHandle.NameToolTipOverride значение LOCTEXT("VisualizerToolTip", "A graphical Texture UV editor.\n\n- Offset Mode: Change the Texture UV offset.\n- Pivot Mode: Change the Texture UV pivot, rotation and tiling.\n\nControl+click to reset values to default.")
169 Записывает в VisualizerHandle.ValueName значение FName(*InTextureUVDynamic->GetComponentPath())
170 Записывает в VisualizerHandle.ValueWidget значение SNew(SDMTextureUVVisualizerProperty, EditorWidget.ToSharedRef(), Stage).TextureUVDynamic(InTextureUVDynamic)
171 Записывает в VisualizerHandle.CategoryOverrideName значение TEXT("Texture UV")
172 Записывает в VisualizerHandle.bEnabled значение true
173 Вызывает InParams.PropertyRows->Add(VisualizerHandle)
```

<a id="sym-878890"></a>

## UE::DynamicMaterialEditor::Private::CanResetTextureUVDynamicDynamicPropertyToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 177 · function

```
bool UE::DynamicMaterialEditor::Private::CanResetTextureUVDynamicDynamicPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Границы Ctags · строки 177–236

```
179 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
181 Если (!Property)
183   Возвращает false
186 Объявляет — const FName PropertyName = Property->GetFName();
188 Если (PropertyName.IsNone())
190   Возвращает false
193 Объявляет — TArray<UObject*> Outers;
194 Вызывает InPropertyHandle->GetOuterObjects(Outers)
196 Если (Outers.IsEmpty())
198   Возвращает false
201 Объявляет — const UDMTextureUVDynamic* PropertyObject = Cast<UDMTextureUVDynamic>(Outers[0]);
203 Если (!PropertyObject)
205   Возвращает false
208 Объявляет — const UDMTextureUVDynamic* DefaultObject = GetDefault<UDMTextureUVDynamic>();
210 Если (!DefaultObject)
212   Возвращает false
215 Если (PropertyName == UDMTextureUV::NAME_Offset)
217   Возвращает !DefaultObject->GetOffset().Equals(PropertyObject->GetOffset())
220 Если (PropertyName == UDMTextureUV::NAME_Pivot)
222   Возвращает !DefaultObject->GetPivot().Equals(PropertyObject->GetPivot())
225 Если (PropertyName == UDMTextureUV::NAME_Rotation)
227   Возвращает DefaultObject->GetRotation() != PropertyObject->GetRotation()
230 Если (PropertyName == UDMTextureUV::NAME_Tiling)
232   Возвращает !DefaultObject->GetTiling().Equals(PropertyObject->GetTiling())
235 Возвращает false
```

<a id="sym-878891"></a>

## UE::DynamicMaterialEditor::Private::ResetTextureUVDynamicDynamicPropertyToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.cpp, строка 238 · function

```
void UE::DynamicMaterialEditor::Private::ResetTextureUVDynamicDynamicPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Передаёт управление InPropertyHandle->ResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 238–241

```
240 Вызывает InPropertyHandle->ResetToDefault()
```

<a id="sym-878892"></a>

## FDMTextureUVDynamicPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.h, строка 10 · prototype

```
const TSharedRef<FDMTextureUVDynamicPropertyRowGenerator> & FDMTextureUVDynamicPropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878880)

<a id="sym-878893"></a>

## FDMTextureUVDynamicPropertyRowGenerator::~FDMTextureUVDynamicPropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.h, строка 12 · prototype

```
FDMTextureUVDynamicPropertyRowGenerator::~FDMTextureUVDynamicPropertyRowGenerator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878894"></a>

## FDMTextureUVDynamicPropertyRowGenerator::AddPopoutComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.h, строка 14 · prototype

```
void FDMTextureUVDynamicPropertyRowGenerator::AddPopoutComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878886)

<a id="sym-878895"></a>

## FDMTextureUVDynamicPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.h, строка 17 · prototype

```
void FDMTextureUVDynamicPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878885)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-878896"></a>

## FDMTextureUVDynamicPropertyRowGenerator::AllowKeyframeButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVDynamicPropertyRowGenerator.h, строка 19 · prototype

```
bool FDMTextureUVDynamicPropertyRowGenerator::AllowKeyframeButton(UDMMaterialComponent * InComponent,FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878887)

<a id="sym-878897"></a>

## FDMTextureUVPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 22 · function

```
const TSharedRef<FDMTextureUVPropertyRowGenerator> & FDMTextureUVPropertyRowGenerator::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static TSharedRef<FDMTextureUVPropertyRowGenerator> Generator = MakeShared<FDMTextureUVPropertyRowGenerator>();
25 Возвращает Generator
```

<a id="sym-878898"></a>

## UE::DynamicMaterialEditor::Private::AddTextureUVPropertyRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 30 · prototype

```
void UE::DynamicMaterialEditor::Private::AddTextureUVPropertyRow(FDMComponentPropertyRowGeneratorParams & InParams,FName InProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878905)

<a id="sym-878899"></a>

## UE::DynamicMaterialEditor::Private::AddTextureUVVisualizerRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 32 · prototype

```
void UE::DynamicMaterialEditor::Private::AddTextureUVVisualizerRow(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878906)

<a id="sym-878900"></a>

## UE::DynamicMaterialEditor::Private::CanResetTextureUVPropertyToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 34 · prototype

```
bool UE::DynamicMaterialEditor::Private::CanResetTextureUVPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0879.md#sym-878907)

<a id="sym-878901"></a>

## UE::DynamicMaterialEditor::Private::ResetTextureUVPropertyToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 36 · prototype

```
void UE::DynamicMaterialEditor::Private::ResetTextureUVPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0879.md#sym-878908)

<a id="sym-878902"></a>

## FDMTextureUVPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 39 · function

```
void FDMTextureUVPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 39–88

```
41 Если (!IsValid(InParams.Object))
43   Завершает вызов без значения
46 Если (InParams.ProcessedObjects.Contains(InParams.Object))
48   Завершает вызов без значения
51 Объявляет — UDMTextureUV* TextureUV = Cast<UDMTextureUV>(InParams.Object);
53 Если (!TextureUV)
55   Завершает вызов без значения
58 Вызывает InParams.ProcessedObjects.Add(InParams.Object)
60 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = static_cast<const SDMMaterialComponentEditor*>(InParams.Owner)->GetEditorWidget())
62   Если (UDynamicMaterialModelBase* PreviewMaterialModelBase = EditorWidget->GetPreviewMaterialModelBase())
64     Если (UDynamicMaterialModelDynamic* MaterialModelDynamic = Cast<UDynamicMaterialModelDynamic>(PreviewMaterialModelBase))
66       Если (UDMMaterialComponentDynamic* ComponentDynamic = MaterialModelDynamic->GetComponentDynamic(TextureUV->GetFName()))
68         Объявляет — FDMComponentPropertyRowGeneratorParams DynamicComponentParams = InParams;
69         Записывает в DynamicComponentParams.Object значение ComponentDynamic
71         Вызывает FDynamicMaterialEditorModule::Get().GeneratorComponentPropertyRows(DynamicComponentParams)
74       Завершает вызов без значения
79 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
81 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_Offset)
82 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_Rotation)
83 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_Tiling)
84 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_Pivot)
85 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_bMirrorOnX)
86 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_bMirrorOnY)
87 Вызывает AddTextureUVVisualizerRow(InParams)
```

<a id="sym-878903"></a>

## FDMTextureUVPropertyRowGenerator::AddPopoutComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 90 · function

```
void FDMTextureUVPropertyRowGenerator::AddPopoutComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 90–112

```
92 Если (!IsValid(InParams.Object))
94   Завершает вызов без значения
97 Объявляет — UDMTextureUV* TextureUV = Cast<UDMTextureUV>(InParams.Object);
99 Если (!TextureUV)
101   Завершает вызов без значения
104 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
106 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_Offset)
107 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_Rotation)
108 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_Tiling)
109 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_Pivot)
110 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_bMirrorOnX)
111 Вызывает AddTextureUVPropertyRow(InParams, UDMTextureUV::NAME_bMirrorOnY)
```

<a id="sym-878904"></a>

## FDMTextureUVPropertyRowGenerator::AllowKeyframeButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 114 · function

```
bool FDMTextureUVPropertyRowGenerator::AllowKeyframeButton(UDMMaterialComponent * InComponent,FProperty * InProperty)
```

AST · строки 114–127

```
116 Если (InProperty)
118   Объявляет — const bool* AddKeyframeButtonPtr = UDMTextureUV::TextureProperties.Find(InProperty->GetFName());
120   Если (AddKeyframeButtonPtr)
122     Возвращает *AddKeyframeButtonPtr
126 Возвращает FDMComponentPropertyRowGenerator::AllowKeyframeButton(InComponent, InProperty)
```

<a id="sym-878905"></a>

## UE::DynamicMaterialEditor::Private::AddTextureUVPropertyRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 129 · function

```
void UE::DynamicMaterialEditor::Private::AddTextureUVPropertyRow(FDMComponentPropertyRowGeneratorParams & InParams,FName InProperty)
```

Границы Ctags · строки 129–139

```
131 Объявляет — FDMPropertyHandle& NewHandle = InParams.PropertyRows->Add_GetRef(FDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(InProperty)));
133 Записывает в NewHandle.ResetToDefaultOverride значение FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateStatic(&UE::DynamicMaterialEditor::Private::CanResetTextureUVPropertyToDefault), FResetToDefaultHandler::CreateStatic(&UE::DynamicMaterialEditor::Private::ResetTextureUVPropertyToDefault) )
138 Записывает в NewHandle.bEnabled значение true
```

<a id="sym-878906"></a>

## UE::DynamicMaterialEditor::Private::AddTextureUVVisualizerRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 141 · function

```
void UE::DynamicMaterialEditor::Private::AddTextureUVVisualizerRow(FDMComponentPropertyRowGeneratorParams & InParams)
```

Границы Ctags · строки 141–168

```
143 Объявляет — UDMTextureUV* TextureUV = CastChecked<UDMTextureUV>(InParams.Object);
146 Объявляет — UDMMaterialStage* Stage = TextureUV->GetTypedParent<UDMMaterialStage>(/* Allow Subclasses */ false);
148 Если (!Stage)
150   Завершает вызов без значения
153 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = static_cast<const SDMMaterialComponentEditor*>(InParams.Owner)->GetEditorWidget();
155 Если (!EditorWidget.IsValid())
157   Завершает вызов без значения
160 Объявляет — FDMPropertyHandle VisualizerHandle;
161 Записывает в VisualizerHandle.NameOverride значение LOCTEXT("Visualizer", "UV Visualizer")
162 Записывает в VisualizerHandle.NameToolTipOverride значение LOCTEXT("VisualizerToolTip", "A graphical Texture UV editor.\n\n- Offset Mode: Change the Texture UV offset.\n- Pivot Mode: Change the Texture UV pivot, rotation and tiling.\n\nControl+click to reset values to default.")
163 Записывает в VisualizerHandle.ValueName значение FName(*TextureUV->GetComponentPath())
164 Записывает в VisualizerHandle.ValueWidget значение SNew(SDMTextureUVVisualizerProperty, EditorWidget.ToSharedRef(), Stage).TextureUV(TextureUV)
165 Записывает в VisualizerHandle.CategoryOverrideName значение TEXT("Texture UV")
166 Записывает в VisualizerHandle.bEnabled значение true
167 Вызывает InParams.PropertyRows->Add(VisualizerHandle)
```

<a id="sym-878907"></a>

## UE::DynamicMaterialEditor::Private::CanResetTextureUVPropertyToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 171 · function

```
bool UE::DynamicMaterialEditor::Private::CanResetTextureUVPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Границы Ctags · строки 171–245

```
173 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
175 Если (!Property)
177   Возвращает false
180 Объявляет — const FName PropertyName = Property->GetFName();
182 Если (PropertyName.IsNone())
184   Возвращает false
187 Объявляет — TArray<UObject*> Outers;
188 Вызывает InPropertyHandle->GetOuterObjects(Outers)
190 Если (Outers.IsEmpty())
192   Возвращает false
195 Объявляет — const UDMTextureUV* PropertyObject = Cast<UDMTextureUV>(Outers[0]);
197 Если (!PropertyObject)
199   Возвращает false
202 Объявляет — const UDMTextureUV* DefaultObject = GetDefault<UDMTextureUV>();
204 Если (!DefaultObject)
206   Возвращает false
209 Если (PropertyName == UDMTextureUV::NAME_UVSource)
211   Возвращает DefaultObject->GetUVSource() != PropertyObject->GetUVSource()
214 Если (PropertyName == UDMTextureUV::NAME_bMirrorOnX)
216   Возвращает DefaultObject->GetMirrorOnX() != PropertyObject->GetMirrorOnX()
219 Если (PropertyName == UDMTextureUV::NAME_bMirrorOnY)
221   Возвращает DefaultObject->GetMirrorOnY() != PropertyObject->GetMirrorOnY()
224 Если (PropertyName == UDMTextureUV::NAME_Offset)
226   Возвращает !DefaultObject->GetOffset().Equals(PropertyObject->GetOffset())
229 Если (PropertyName == UDMTextureUV::NAME_Pivot)
231   Возвращает !DefaultObject->GetPivot().Equals(PropertyObject->GetPivot())
234 Если (PropertyName == UDMTextureUV::NAME_Rotation)
236   Возвращает DefaultObject->GetRotation() != PropertyObject->GetRotation()
239 Если (PropertyName == UDMTextureUV::NAME_Tiling)
241   Возвращает !DefaultObject->GetTiling().Equals(PropertyObject->GetTiling())
244 Возвращает false
```

<a id="sym-878908"></a>

## UE::DynamicMaterialEditor::Private::ResetTextureUVPropertyToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.cpp, строка 247 · function

```
void UE::DynamicMaterialEditor::Private::ResetTextureUVPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Передаёт управление InPropertyHandle->ResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 247–250

```
249 Вызывает InPropertyHandle->ResetToDefault()
```

<a id="sym-878909"></a>

## FDMTextureUVPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.h, строка 12 · prototype

```
const TSharedRef<FDMTextureUVPropertyRowGenerator> & FDMTextureUVPropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878897)

<a id="sym-878910"></a>

## FDMTextureUVPropertyRowGenerator::~FDMTextureUVPropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.h, строка 14 · prototype

```
FDMTextureUVPropertyRowGenerator::~FDMTextureUVPropertyRowGenerator()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878911"></a>

## FDMTextureUVPropertyRowGenerator::AddPopoutComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.h, строка 16 · prototype

```
void FDMTextureUVPropertyRowGenerator::AddPopoutComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878903)

<a id="sym-878912"></a>

## FDMTextureUVPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.h, строка 19 · prototype

```
void FDMTextureUVPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878902)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-878913"></a>

## FDMTextureUVPropertyRowGenerator::AllowKeyframeButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMTextureUVPropertyRowGenerator.h, строка 21 · prototype

```
bool FDMTextureUVPropertyRowGenerator::AllowKeyframeButton(UDMMaterialComponent * InComponent,FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878904)

<a id="sym-878914"></a>

## FDMThroughputPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMThroughputPropertyRowGenerator.cpp, строка 11 · function

```
const TSharedRef<FDMThroughputPropertyRowGenerator> & FDMThroughputPropertyRowGenerator::Get()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static TSharedRef<FDMThroughputPropertyRowGenerator> Generator = MakeShared<FDMThroughputPropertyRowGenerator>();
14 Возвращает Generator
```

<a id="sym-878915"></a>

## FDMThroughputPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMThroughputPropertyRowGenerator.cpp, строка 17 · function

```
void FDMThroughputPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 17–141

```
19 Если (!IsValid(InParams.Object))
21   Завершает вызов без значения
24 Если (InParams.ProcessedObjects.Contains(InParams.Object))
26   Завершает вызов без значения
29 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(InParams.Object);
31 Если (!Throughput)
33   Завершает вызов без значения
36 Вызывает InParams.ProcessedObjects.Add(Throughput)
38 Объявляет — const TArray<FName>& ThroughputProperties = Throughput->GetEditableProperties();
40 Перебор — for (const FName& ThroughputProperty : ThroughputProperties)
42   Если (Throughput->IsPropertyVisible(ThroughputProperty))
44     Вызывает AddPropertyEditRows(InParams, ThroughputProperty)
48 Объявляет — UDMMaterialStage* Stage = Throughput->GetStage();
50 Если (!Stage)
52   Завершает вызов без значения
55 Вызывает InParams.ProcessedObjects.Add(Stage)
57 Объявляет — static const FName StageInputsName = GET_MEMBER_NAME_CHECKED(UDMMaterialStage, Inputs);
60 Объявляет — const TArray<FDMMaterialStageConnector>& InputConnectors = Throughput->GetInputConnectors();
61 Объявляет — const TArray<FDMMaterialStageConnection>& InputMap = Stage->GetInputConnectionMap();
62 Объявляет — TArray<UDMMaterialStageInput*> Inputs = Stage->GetInputs();
64 Цикл — for (int32 InputIdx = 0; InputIdx < InputConnectors.Num(); ++InputIdx)
66   Если (!Throughput->IsInputVisible(InputIdx) || !Throughput->CanChangeInput(InputIdx))
68     Переходит к следующей итерации — continue;
71   Объявляет — const int32 StartRow = InParams.PropertyRows->Num();
73   Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InputMap[InputIdx].Channels)
75     Объявляет — const int32 StageInputIdx = Channel.SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
77     Если (Inputs.IsValidIndex(StageInputIdx))
79       Объявляет — FDMComponentPropertyRowGeneratorParams InputParams = InParams;
80       Записывает в InputParams.Object значение Inputs[StageInputIdx]
82       Вызывает FDynamicMaterialEditorModule::GeneratorComponentPropertyRows(InputParams)
86   Цикл — for (int32 PropertyRowIdx = StartRow; PropertyRowIdx < InParams.PropertyRows->Num(); ++PropertyRowIdx)
88     Объявляет — FDMPropertyHandle& PropertyRow = (*InParams.PropertyRows)[PropertyRowIdx];
90     Если (PropertyRow.NameOverride.IsSet())
92       Переходит к следующей итерации — continue;
95     Если (!PropertyRow.PreviewHandle.PropertyHandle.IsValid() || !PropertyRow.PreviewHandle.PropertyHandle->GetProperty())
98       Переходит к следующей итерации — continue;
101     Объявляет — TArray<UObject*> Outers;
102     Вызывает PropertyRow.PreviewHandle.PropertyHandle->GetOuterObjects(Outers)
104     Если (Outers.IsEmpty() || !Outers[0]->IsA<UDMMaterialValue>())
106       Переходит к следующей итерации — continue;
109     Если (!PropertyRow.NameOverride.IsSet() || PropertyRow.NameOverride.GetValue().IsEmpty())
112       Если (!PropertyRow.ValueName.IsNone())
114         Записывает в PropertyRow.NameOverride значение FText::FromName(PropertyRow.ValueName)
116       Иначе
116         Если (!InputConnectors[InputIdx].Name.IsEmpty())
118           Записывает в PropertyRow.NameOverride значение InputConnectors[InputIdx].Name
120         Иначе
120           Если (PropertyRow.PreviewHandle.PropertyHandle.IsValid())
122             Записывает в PropertyRow.NameOverride значение PropertyRow.PreviewHandle.PropertyHandle->GetPropertyDisplayName()
129 Объявляет — FDMComponentPropertyRowGeneratorParams StageParams = InParams;
130 Записывает в StageParams.Object значение Stage
132 Объявляет — const TArray<FName>& StageProperties = Stage->GetEditableProperties();
134 Перебор — for (const FName& StageProperty : StageProperties)
136   Если (StageProperty != StageInputsName)
138     Вызывает AddPropertyEditRows(StageParams, StageProperty)
```

<a id="sym-878916"></a>

## FDMThroughputPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMThroughputPropertyRowGenerator.h, строка 10 · prototype

```
const TSharedRef<FDMThroughputPropertyRowGenerator> & FDMThroughputPropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878914)

<a id="sym-878917"></a>

## FDMThroughputPropertyRowGenerator::~FDMThroughputPropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMThroughputPropertyRowGenerator.h, строка 12 · prototype

```
FDMThroughputPropertyRowGenerator::~FDMThroughputPropertyRowGenerator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878918"></a>

## FDMThroughputPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/PropertyGenerators/DMThroughputPropertyRowGenerator.h, строка 15 · prototype

```
void FDMThroughputPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878915)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-878919"></a>

## UE::DynamicMaterialEditor::Private::DropTarget::SetInvalidColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMDropTargetPrivateSetter.h, строка 16 · function

```
void UE::DynamicMaterialEditor::Private::DropTarget::SetInvalidColor(SDropTarget * InDropTarget,const FSlateColor & InNewColor)
```

AST с фрагментами · строки 16–19

```
18 Записывает в InDropTarget->*Member значение InNewColor
```

<a id="sym-878920"></a>

## UE::DynamicMaterialEditor::Private::DropTarget::SetInvalidColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMDropTargetPrivateSetter.h, строка 23 · prototype

```
void UE::DynamicMaterialEditor::Private::DropTarget::SetInvalidColor(SDropTarget * InDropTarget,const FSlateColor & InNewColor)
```

[Разбор связанной реализации](symbols-0879.md#sym-878919)

<a id="sym-878921"></a>

## FDMMaterialEditorPage::operator ==

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMEditorSelectionContext.cpp, строка 11 · function

```
bool FDMMaterialEditorPage::operator ==(const FDMMaterialEditorPage & InOther) const
```

AST · строки 11–14

```
13 Возвращает EditorMode == InOther.EditorMode && MaterialProperty == InOther.MaterialProperty
```

<a id="sym-878922"></a>

## FDMMaterialEditorPage::operator ==

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMEditorSelectionContext.h, строка 32 · prototype

```
bool FDMMaterialEditorPage::operator ==(const FDMMaterialEditorPage & InOther) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878921)

<a id="sym-878923"></a>

## FDMPreviewMaterialManager::CreatePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMPreviewMaterialManager.cpp, строка 12 · function

```
UMaterial * FDMPreviewMaterialManager::CreatePreviewMaterial(UObject * InPreviewing)
```

AST · строки 12–50

```
14 Объявляет — UMaterial* PreviewMaterial = nullptr;
16 Если (FDynamicMaterialModule::IsMaterialExportEnabled() == false)
18   Записывает в PreviewMaterial значение Cast<UMaterial>(GetMutableDefault<UMaterialFactoryNew>()->FactoryCreateNew( UMaterial::StaticClass(), GetTransientPackage(), NAME_None, RF_Transient, nullptr, GWarn ))
27   Записывает в PreviewMaterial->bIsPreviewMaterial значение true
29 Иначе
31   Объявляет — FString MaterialBaseName = InPreviewing->GetName() + "-" + FGuid::NewGuid().ToString();
32   Объявляет — const FString FullName = TEXT("/Game/MaterialDesignerMaterials/") + MaterialBaseName;
33   Объявляет — UPackage* Package = CreatePackage(*FullName);
35   Записывает в PreviewMaterial значение Cast<UMaterial>(GetMutableDefault<UMaterialFactoryNew>()->FactoryCreateNew( UMaterial::StaticClass(), Package, *MaterialBaseName, RF_Standalone | RF_Public, nullptr, GWarn ))
44   Вызывает FAssetRegistryModule::AssetCreated(PreviewMaterial)
47 Вызывает PreviewMaterials.FindOrAdd(InPreviewing).Reset(PreviewMaterial)
49 Возвращает PreviewMaterial
```

<a id="sym-878924"></a>

## FDMPreviewMaterialManager::FreePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMPreviewMaterialManager.cpp, строка 52 · function

```
void FDMPreviewMaterialManager::FreePreviewMaterial(UObject * InPreviewing)
```

AST · строки 52–63

```
54 Если (TStrongObjectPtr<UMaterial>* PreviewMaterial = PreviewMaterials.Find(InPreviewing))
56   Если (UMaterial* Material = PreviewMaterial->Get())
58     Вызывает FreePreviewMaterialDynamic(Material)
61   Вызывает PreviewMaterials.Remove(InPreviewing)
```

<a id="sym-878925"></a>

## FDMPreviewMaterialManager::CreatePreviewMaterialDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMPreviewMaterialManager.cpp, строка 65 · function

```
UMaterialInstanceDynamic * FDMPreviewMaterialManager::CreatePreviewMaterialDynamic(UMaterial * InMaterialBase)
```

AST · строки 65–76

```
67 Если (!InMaterialBase)
69   Возвращает nullptr
72 Объявляет — UMaterialInstanceDynamic* MID = UMaterialInstanceDynamic::Create(InMaterialBase, GetTransientPackage());
73 Вызывает PreviewMaterialDynamics.FindOrAdd(InMaterialBase).Reset(MID)
75 Возвращает MID
```

<a id="sym-878926"></a>

## FDMPreviewMaterialManager::FreePreviewMaterialDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMPreviewMaterialManager.cpp, строка 78 · function

```
void FDMPreviewMaterialManager::FreePreviewMaterialDynamic(UMaterial * InMaterialBase)
```

Передаёт управление PreviewMaterialDynamics.Remove с аргументами InMaterialBase. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает PreviewMaterialDynamics.Remove(InMaterialBase)
```

<a id="sym-878927"></a>

## FDMPreviewMaterialManager::CreatePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMPreviewMaterialManager.h, строка 16 · prototype

```
UMaterial * FDMPreviewMaterialManager::CreatePreviewMaterial(UObject * InPreviewing)
```

[Разбор связанной реализации](symbols-0879.md#sym-878923)

<a id="sym-878928"></a>

## FDMPreviewMaterialManager::FreePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMPreviewMaterialManager.h, строка 18 · prototype

```
void FDMPreviewMaterialManager::FreePreviewMaterial(UObject * InPreviewing)
```

[Разбор связанной реализации](symbols-0879.md#sym-878924)

<a id="sym-878929"></a>

## FDMPreviewMaterialManager::CreatePreviewMaterialDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMPreviewMaterialManager.h, строка 20 · prototype

```
UMaterialInstanceDynamic * FDMPreviewMaterialManager::CreatePreviewMaterialDynamic(UMaterial * InMaterialBase)
```

[Разбор связанной реализации](symbols-0879.md#sym-878925)

<a id="sym-878930"></a>

## FDMPreviewMaterialManager::FreePreviewMaterialDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMPreviewMaterialManager.h, строка 22 · prototype

```
void FDMPreviewMaterialManager::FreePreviewMaterialDynamic(UMaterial * InMaterialBase)
```

[Разбор связанной реализации](symbols-0879.md#sym-878926)

<a id="sym-878931"></a>

## __anondf89b1f20111::DisableMaterialCustomization

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 20 · function

```
void __anondf89b1f20111::DisableMaterialCustomization(const TSharedRef<IPropertyRowGenerator> & InRowGenerator)
```

AST · строки 20–35

```
22 Операция — class FEmptyDetailCustomization : public IDetailCustomization { public: //~ Begin IDetailCustomization virtual void CustomizeDetails(IDetailLayoutBuilder& InDetailBuilder) override {} //~ End IDetailCustomization }
30 Вызывает InRowGenerator->RegisterInstancedCustomPropertyLayout(UMaterial::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda( []() { return MakeShared<FEmptyDetailCustomization>(); }))
```

<a id="sym-878932"></a>

## __anondf89b1f20111::DisableMaterialCustomization::FEmptyDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 26 · function

```
void __anondf89b1f20111::DisableMaterialCustomization::FEmptyDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-878933"></a>

## __anondf89b1f20111::DisableMaterialCustomization::__anondf89b1f20202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 32 · function

```
__anondf89b1f20111::DisableMaterialCustomization::__anondf89b1f20202()
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Возвращает MakeShared<FEmptyDetailCustomization>()
```

<a id="sym-878934"></a>

## IDMWidgetLibrary::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 39 · function

```
IDMWidgetLibrary & IDMWidgetLibrary::Get()
```

Возвращает результат FDMWidgetLibrary::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–42

```
41 Возвращает FDMWidgetLibrary::Get()
```

<a id="sym-878935"></a>

## FDMWidgetLibrary::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 46 · function

```
FDMWidgetLibrary & FDMWidgetLibrary::Get()
```

Границы Ctags · строки 46–50

```
48 Объявляет — static FDMWidgetLibrary Instance;
49 Возвращает Instance
```

<a id="sym-878936"></a>

## FDMWidgetLibrary::GetExpansionState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 52 · function

```
bool FDMWidgetLibrary::GetExpansionState(UObject * InOwner,FName InName,bool & bOutExpanded)
```

AST · строки 52–63

```
54 Объявляет — const FExpansionItem ExpansionItem = {InOwner, InName};
56 Если (const bool* State = ExpansionStates.Find(ExpansionItem))
58   Записывает в bOutExpanded значение *State
59   Возвращает true
62 Возвращает false
```

<a id="sym-878937"></a>

## FDMWidgetLibrary::SetExpansionState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 65 · function

```
void FDMWidgetLibrary::SetExpansionState(UObject * InOwner,FName InName,bool bInIsExpanded)
```

AST · строки 65–69

```
67 Объявляет — const FExpansionItem ExpansionItem = {InOwner, InName};
68 Записывает в ExpansionStates.FindOrAdd(ExpansionItem) значение bInIsExpanded
```

<a id="sym-878938"></a>

## FDMWidgetLibrary::GetPropertyHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 71 · function

```
FDMPropertyHandle FDMWidgetLibrary::GetPropertyHandle(const FDMPropertyHandleGenerateParams & InParams)
```

AST · строки 71–140

```
73 Объявляет — TArray<FDMPropertyHandle>& PropertyHandles = PropertyHandleMap.FindOrAdd(InParams.Widget);
75 Перебор — for (const FDMPropertyHandle& ExistingHandle : PropertyHandles)
77   Если (ExistingHandle.PreviewHandle.PropertyHandle && ExistingHandle.PreviewHandle.PropertyHandle->GetProperty()->GetFName() == InParams.PropertyName)
79     Объявляет — TArray<UObject*> Outers;
80     Вызывает ExistingHandle.PreviewHandle.PropertyHandle->GetOuterObjects(Outers)
82     Если (Outers.IsEmpty() == false && Outers[0] == InParams.Object)
84       Возвращает ExistingHandle
89 Если (const FDMPropertyHandle* ParentHandle = SearchForHandle(PropertyHandles, InParams.Object))
91   Объявляет — FDMPropertyHandle NewChildHandle;
92   Записывает в NewChildHandle.PreviewHandle.PropertyRowGenerator значение ParentHandle->PreviewHandle.PropertyRowGenerator
93   Записывает в NewChildHandle.OriginalHandle.PropertyRowGenerator значение ParentHandle->OriginalHandle.PropertyRowGenerator
95   Если (NewChildHandle.PreviewHandle.PropertyRowGenerator.IsValid())
97     Если (TSharedPtr<IDetailTreeNode> DetailTreeNode = SearchGeneratorForNode(NewChildHandle.PreviewHandle.PropertyRowGenerator.ToSharedRef(), InParams.PropertyName))
99       Записывает в NewChildHandle.PreviewHandle.DetailTreeNode значение DetailTreeNode
100       Записывает в NewChildHandle.PreviewHandle.PropertyHandle значение DetailTreeNode->CreatePropertyHandle()
104   Если (NewChildHandle.OriginalHandle.PropertyRowGenerator.IsValid())
106     Если (TSharedPtr<IDetailTreeNode> DetailTreeNode = SearchGeneratorForNode(NewChildHandle.OriginalHandle.PropertyRowGenerator.ToSharedRef(), InParams.PropertyName))
108       Записывает в NewChildHandle.OriginalHandle.DetailTreeNode значение DetailTreeNode
109       Записывает в NewChildHandle.OriginalHandle.PropertyHandle значение DetailTreeNode->CreatePropertyHandle()
113   Если (NewChildHandle.PreviewHandle.PropertyHandle.IsValid())
115     Вызывает AddPropertyMetaData(InParams.Object, InParams.PropertyName, NewChildHandle)
118   Вызывает PropertyHandles.Add(NewChildHandle)
120   Возвращает NewChildHandle
123 Объявляет — FDMPropertyHandle NewHandle = CreatePropertyHandle(InParams);
125 Если (!NewHandle.PreviewHandle.PropertyHandle.IsValid() && NewHandle.PreviewHandle.DetailTreeNode.IsValid())
127   Записывает в NewHandle.PreviewHandle.PropertyHandle значение NewHandle.PreviewHandle.DetailTreeNode->CreatePropertyHandle()
130 Если (!NewHandle.OriginalHandle.PropertyHandle.IsValid() && NewHandle.OriginalHandle.DetailTreeNode.IsValid())
132   Записывает в NewHandle.OriginalHandle.PropertyHandle значение NewHandle.OriginalHandle.DetailTreeNode->CreatePropertyHandle()
135 Вызывает AddPropertyMetaData(InParams.Object, InParams.PropertyName, NewHandle)
137 Вызывает PropertyHandles.Add(NewHandle)
139 Возвращает NewHandle
```

<a id="sym-878939"></a>

## FDMWidgetLibrary::ClearPropertyHandles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 142 · function

```
void FDMWidgetLibrary::ClearPropertyHandles(const SWidget * InOwningWidget)
```

Передаёт управление PropertyHandleMap.Remove с аргументами InOwningWidget. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает PropertyHandleMap.Remove(InOwningWidget)
```

<a id="sym-878940"></a>

## FDMWidgetLibrary::FindWidgetInHierarchy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 147 · function

```
TSharedPtr<SWidget> FDMWidgetLibrary::FindWidgetInHierarchy(const TSharedRef<SWidget> & InParent,const FName & InName)
```

AST · строки 147–182

```
149 Если (InParent->GetType() == InName)
151   Возвращает InParent
154 Объявляет — FChildren* Children = InParent->GetChildren();
156 Если (!Children)
158   Возвращает nullptr
161 Объявляет — const int32 ChildNum = Children->Num();
163 Цикл — for (int32 Index = 0; Index < ChildNum; ++Index)
165   Объявляет — const TSharedRef<SWidget>& Widget = Children->GetChildAt(Index);
167   Если (Widget->GetType() == InName)
169     Возвращает Widget
173 Цикл — for (int32 Index = 0; Index < ChildNum; ++Index)
175   Если (TSharedPtr<SWidget> FoundChild = FindWidgetInHierarchy(Children->GetChildAt(Index), InName))
177     Возвращает FoundChild
181 Возвращает nullptr
```

<a id="sym-878941"></a>

## FDMWidgetLibrary::GetInnerPropertyValueWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 184 · function

```
TSharedPtr<SWidget> FDMWidgetLibrary::GetInnerPropertyValueWidget(const TSharedRef<SWidget> & InWidget)
```

AST · строки 184–195

```
186 Если (FChildren* Children = InWidget->GetChildren())
188   Если (Children->Num() > 0)
190     Возвращает Children->GetChildAt(0)
194 Возвращает nullptr
```

<a id="sym-878942"></a>

## FDMWidgetLibrary::ClearData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 197 · function

```
void FDMWidgetLibrary::ClearData()
```

AST · строки 197–201

```
199 Вызывает ExpansionStates.Empty()
200 Вызывает PropertyHandleMap.Empty()
```

<a id="sym-878943"></a>

## FDMWidgetLibrary::CreatePropertyHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 203 · function

```
FDMPropertyHandle FDMWidgetLibrary::CreatePropertyHandle(const FDMPropertyHandleGenerateParams & InParams)
```

AST · строки 203–269

```
205 Объявляет — FDMPropertyHandle PropertyHandle;
207 Если (!InParams.Object)
209   Возвращает PropertyHandle
212 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
214 Объявляет — FPropertyRowGeneratorArgs PreviewRowGeneratorArgs;
215 Записывает в PreviewRowGeneratorArgs.NotifyHook значение InParams.NotifyHook
216 Записывает в PreviewRowGeneratorArgs.bShouldShowHiddenProperties значение true
218 Записывает в PropertyHandle.PreviewHandle.PropertyRowGenerator значение PropertyEditor.CreatePropertyRowGenerator(PreviewRowGeneratorArgs)
221 Вызывает DisableMaterialCustomization(PropertyHandle.PreviewHandle.PropertyRowGenerator.ToSharedRef())
223 Вызывает PropertyHandle.PreviewHandle.PropertyRowGenerator->SetObjects({InParams.Object})
225 Если (const TSharedPtr<IDetailTreeNode> FoundTreeNode = SearchGeneratorForNode( PropertyHandle.PreviewHandle.PropertyRowGenerator.ToSharedRef(), InParams.PropertyName))
228   Записывает в PropertyHandle.PreviewHandle.DetailTreeNode значение FoundTreeNode
229   Записывает в PropertyHandle.PreviewHandle.PropertyHandle значение FoundTreeNode->CreatePropertyHandle()
232 Если (InParams.PreviewMaterialModelBase && InParams.OriginalMaterialModelBase && InParams.Object)
234   Объявляет — UObject* OriginalObject = nullptr;
236   Если (InParams.Object == InParams.PreviewMaterialModelBase)
238     Записывает в OriginalObject значение InParams.OriginalMaterialModelBase
240   Иначе
240     Если (InParams.Object->IsIn(InParams.PreviewMaterialModelBase))
242       Объявляет — const FString RelativePath = InParams.Object->GetPathName(InParams.PreviewMaterialModelBase);
243       Записывает в OriginalObject значение UDMMaterialModelFunctionLibrary::FindSubobject(InParams.OriginalMaterialModelBase, RelativePath)
246   Если (OriginalObject)
249     Объявляет — FPropertyRowGeneratorArgs OriginalRowGeneratorArgs;
250     Записывает в OriginalRowGeneratorArgs.bShouldShowHiddenProperties значение true
252     Записывает в PropertyHandle.OriginalHandle.PropertyRowGenerator значение PropertyEditor.CreatePropertyRowGenerator(OriginalRowGeneratorArgs)
255     Вызывает DisableMaterialCustomization(PropertyHandle.OriginalHandle.PropertyRowGenerator.ToSharedRef())
257     Вызывает PropertyHandle.OriginalHandle.PropertyRowGenerator->SetObjects({OriginalObject})
259     Если (const TSharedPtr<IDetailTreeNode> FoundTreeNode = SearchGeneratorForNode( PropertyHandle.OriginalHandle.PropertyRowGenerator.ToSharedRef(), InParams.PropertyName))
262       Записывает в PropertyHandle.OriginalHandle.DetailTreeNode значение FoundTreeNode
263       Записывает в PropertyHandle.OriginalHandle.PropertyHandle значение FoundTreeNode->CreatePropertyHandle()
268 Возвращает PropertyHandle
```

<a id="sym-878944"></a>

## FDMWidgetLibrary::SearchNodesForProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 271 · function

```
TSharedPtr<IDetailTreeNode> FDMWidgetLibrary::SearchNodesForProperty(const TArray<TSharedRef<IDetailTreeNode>> & InNodes,FName InPropertyName)
```

AST · строки 271–304

```
273 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : InNodes)
275   Выбор ветви — switch (ChildNode->GetNodeType())
277     Ветка EDetailNodeType::Category
279       Объявляет — TArray<TSharedRef<IDetailTreeNode>> CategoryChildNodes;
280       Вызывает ChildNode->GetChildren(CategoryChildNodes)
282       Если (TSharedPtr<IDetailTreeNode> FoundNode = SearchNodesForProperty(CategoryChildNodes, InPropertyName))
284         Возвращает FoundNode
287       Выходит из ближайшего цикла или switch — break;
290     Ветка EDetailNodeType::Item
291       Если (ChildNode->GetNodeName() == InPropertyName)
293         Возвращает ChildNode
295       Выходит из ближайшего цикла или switch — break;
297     Ветка default
299       Выходит из ближайшего цикла или switch — break;
303 Возвращает nullptr
```

<a id="sym-878945"></a>

## FDMWidgetLibrary::SearchGeneratorForNode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 306 · function

```
TSharedPtr<IDetailTreeNode> FDMWidgetLibrary::SearchGeneratorForNode(const TSharedRef<IPropertyRowGenerator> & InGenerator,FName InPropertyName)
```

AST · строки 306–309

```
308 Возвращает SearchNodesForProperty(InGenerator->GetRootTreeNodes(), InPropertyName)
```

<a id="sym-878946"></a>

## FDMWidgetLibrary::SearchForHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 311 · function

```
const FDMPropertyHandle * FDMWidgetLibrary::SearchForHandle(const TArray<FDMPropertyHandle> & InPropertyHandles,UObject * InObject)
```

AST · строки 311–333

```
313 Если (!InObject)
315   Возвращает nullptr
318 Перебор — for (const FDMPropertyHandle& PropertyHandle : InPropertyHandles)
320   Если (PropertyHandle.PreviewHandle.PropertyRowGenerator.IsValid())
322     Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : PropertyHandle.PreviewHandle.PropertyRowGenerator->GetSelectedObjects())
324       Если (WeakObject.Get() == InObject)
326         Возвращает &PropertyHandle
332 Возвращает nullptr
```

<a id="sym-878947"></a>

## FDMWidgetLibrary::AddPropertyMetaData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 335 · function

```
void FDMWidgetLibrary::AddPropertyMetaData(UObject * InObject,FName InPropertyName,FDMPropertyHandle & InPropertyHandle)
```

AST · строки 335–408

```
337 Объявляет — FProperty* Property = nullptr;
339 Если (InPropertyHandle.PreviewHandle.PropertyHandle.IsValid())
341   Объявляет — TSharedRef<IPropertyHandle> PropertyHandleRef = InPropertyHandle.PreviewHandle.PropertyHandle.ToSharedRef();
342   Записывает в InPropertyHandle.Priority значение GetPriority(PropertyHandleRef)
343   Записывает в InPropertyHandle.bKeyframeable значение IsKeyframeable(PropertyHandleRef)
345   Записывает в Property значение InPropertyHandle.PreviewHandle.PropertyHandle->GetProperty()
347   Если (UDMMaterialValueFloat* FloatValue = Cast<UDMMaterialValueFloat>(InObject))
349     Если (FloatValue->HasValueRange())
351       Объявляет — const FName UIMin = FName("UIMin");
352       Объявляет — const FName UIMax = FName("UIMax");
353       Объявляет — const FName ClampMin = FName("ClampMin");
354       Объявляет — const FName ClampMax = FName("ClampMax");
356       Вызывает InPropertyHandle.PreviewHandle.PropertyHandle->SetInstanceMetaData(UIMin, FString::SanitizeFloat(FloatValue->GetValueRange().Min))
357       Вызывает InPropertyHandle.PreviewHandle.PropertyHandle->SetInstanceMetaData(ClampMin, FString::SanitizeFloat(FloatValue->GetValueRange().Min))
358       Вызывает InPropertyHandle.PreviewHandle.PropertyHandle->SetInstanceMetaData(UIMax, FString::SanitizeFloat(FloatValue->GetValueRange().Max))
359       Вызывает InPropertyHandle.PreviewHandle.PropertyHandle->SetInstanceMetaData(ClampMax, FString::SanitizeFloat(FloatValue->GetValueRange().Max))
363 Иначе
363   Если (IsValid(InObject))
365     Записывает в Property значение InObject->GetClass()->FindPropertyByName(InPropertyName)
368 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
370   Объявляет — uint8 ComponentCount = 1;
372   Если (StructProperty->Struct == TBaseStructure<FVector2D>::Get() || StructProperty->Struct == TVariantStructure<FVector2f>::Get())
375     Записывает в ComponentCount значение 2
378   Если (StructProperty->Struct == TBaseStructure<FVector>::Get() || StructProperty->Struct == TVariantStructure<FVector3f>::Get() || StructProperty->Struct == TBaseStructure<FRotator>::Get())
382     Записывает в ComponentCount значение 3
386   Если (StructProperty->Struct == TBaseStructure<FVector4>::Get() || StructProperty->Struct == TVariantStructure<FVector4f>::Get())
389     Записывает в ComponentCount значение 4
392   Выбор ветви — switch (ComponentCount)
394     Ветка 0
395     Ветка 1
396       Выходит из ближайшего цикла или switch — break;
398     Ветка 2
399       Записывает в InPropertyHandle.MaxWidth значение 200.f
400       Выходит из ближайшего цикла или switch — break;
403     Ветка default
404       Записывает в InPropertyHandle.MaxWidth значение 275.f
405       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-878948"></a>

## FDMWidgetLibrary::GetPriority

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 410 · function

```
EDMPropertyHandlePriority FDMWidgetLibrary::GetPriority(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 410–423

```
412 Если (InPropertyHandle->HasMetaData("HighPriority"))
414   Возвращает EDMPropertyHandlePriority::High
417 Если (InPropertyHandle->HasMetaData("LowPriority"))
419   Возвращает EDMPropertyHandlePriority::Low
422 Возвращает EDMPropertyHandlePriority::Normal
```

<a id="sym-878949"></a>

## FDMWidgetLibrary::IsKeyframeable

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.cpp, строка 425 · function

```
bool FDMWidgetLibrary::IsKeyframeable(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 425–428

```
427 Возвращает !InPropertyHandle->HasMetaData("NotKeyframeable")
```

<a id="sym-878950"></a>

## FDMWidgetLibrary::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 21 · prototype

```
FDMWidgetLibrary & FDMWidgetLibrary::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878935)

<a id="sym-878951"></a>

## FDMWidgetLibrary::~FDMWidgetLibrary

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 23 · prototype

```
FDMWidgetLibrary::~FDMWidgetLibrary()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878952"></a>

## FDMWidgetLibrary::GetExpansionState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 25 · prototype

```
bool FDMWidgetLibrary::GetExpansionState(UObject * InOwner,FName InName,bool & bOutExpanded)
```

[Разбор связанной реализации](symbols-0879.md#sym-878936)

<a id="sym-878953"></a>

## FDMWidgetLibrary::SetExpansionState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 27 · prototype

```
void FDMWidgetLibrary::SetExpansionState(UObject * InOwner,FName InName,bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0879.md#sym-878937)

<a id="sym-878954"></a>

## FDMWidgetLibrary::ClearPropertyHandles

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 29 · prototype

```
void FDMWidgetLibrary::ClearPropertyHandles(const SWidget * InOwningWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878939)

<a id="sym-878955"></a>

## FDMWidgetLibrary::FindWidgetInHierarchy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 31 · prototype

```
TSharedPtr<SWidget> FDMWidgetLibrary::FindWidgetInHierarchy(const TSharedRef<SWidget> & InParent,const FName & InName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878940)

<a id="sym-878956"></a>

## FDMWidgetLibrary::GetInnerPropertyValueWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 33 · prototype

```
TSharedPtr<SWidget> FDMWidgetLibrary::GetInnerPropertyValueWidget(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878941)

<a id="sym-878957"></a>

## FDMWidgetLibrary::ClearData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 35 · prototype

```
void FDMWidgetLibrary::ClearData()
```

[Разбор связанной реализации](symbols-0879.md#sym-878942)

<a id="sym-878958"></a>

## FDMWidgetLibrary::GetPropertyHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 38 · prototype

```
FDMPropertyHandle FDMWidgetLibrary::GetPropertyHandle(const FDMPropertyHandleGenerateParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878938)

Комментарий исходника

```
~ Begin IDMWidgetLibrary
```

<a id="sym-878959"></a>

## FDMWidgetLibrary::FExpansionItem::operator ==

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 47 · function

```
bool FDMWidgetLibrary::FExpansionItem::operator ==(const FExpansionItem & InOther) const
```

AST · строки 47–51

```
49 Возвращает Owner == InOther.Owner && Name == InOther.Name
```

<a id="sym-878960"></a>

## FDMWidgetLibrary::GetTypeHash

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 53 · function

```
uint32 FDMWidgetLibrary::GetTypeHash(const FExpansionItem & InItem)
```

AST · строки 53–59

```
55 Возвращает HashCombineFast( GetTypeHash(InItem.Owner), GetTypeHash(InItem.Name) )
```

<a id="sym-878961"></a>

## FDMWidgetLibrary::CreatePropertyHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 66 · prototype

```
FDMPropertyHandle FDMWidgetLibrary::CreatePropertyHandle(const FDMPropertyHandleGenerateParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878943)

<a id="sym-878962"></a>

## FDMWidgetLibrary::SearchNodesForProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 68 · prototype

```
TSharedPtr<IDetailTreeNode> FDMWidgetLibrary::SearchNodesForProperty(const TArray<TSharedRef<IDetailTreeNode>> & InNodes,FName InPropertyName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878944)

<a id="sym-878963"></a>

## FDMWidgetLibrary::SearchGeneratorForNode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 70 · prototype

```
TSharedPtr<IDetailTreeNode> FDMWidgetLibrary::SearchGeneratorForNode(const TSharedRef<IPropertyRowGenerator> & InGenerator,FName InPropertyName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878945)

<a id="sym-878964"></a>

## FDMWidgetLibrary::SearchForHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 72 · prototype

```
const FDMPropertyHandle * FDMWidgetLibrary::SearchForHandle(const TArray<FDMPropertyHandle> & InPropertyHandles,UObject * InObject)
```

[Разбор связанной реализации](symbols-0879.md#sym-878946)

<a id="sym-878965"></a>

## FDMWidgetLibrary::AddPropertyMetaData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 74 · prototype

```
void FDMWidgetLibrary::AddPropertyMetaData(UObject * InObject,FName InPropertyName,FDMPropertyHandle & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0879.md#sym-878947)

<a id="sym-878966"></a>

## FDMWidgetLibrary::GetPriority

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 77 · prototype

```
EDMPropertyHandlePriority FDMWidgetLibrary::GetPriority(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0879.md#sym-878948)

Комментарий исходника

```
Checks the meta data of a property meta data to check for high and low priority specifiers.
```

<a id="sym-878967"></a>

## FDMWidgetLibrary::IsKeyframeable

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetLibrary.h, строка 80 · prototype

```
bool FDMWidgetLibrary::IsKeyframeable(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0879.md#sym-878949)

Комментарий исходника

```
Checks for the NotKeyframeable meta data.
```

<a id="sym-878968"></a>

## FDMWidgetSlot::FDMWidgetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 10 · function

```
FDMWidgetSlot::FDMWidgetSlot(FSlotBase * InSlot,const TSharedRef<SWidget> & InWidget)
```

AST · строки 10–18

```
12 Если (InSlot)
14   Вызывает SetSlot(InSlot)
17 Вызывает AssignWidget(InWidget)
```

<a id="sym-878969"></a>

## FDMWidgetSlot::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 20 · function

```
FSlotBase * FDMWidgetSlot::GetSlot() const
```

AST · строки 20–28

```
22 Если (Owner.IsValid())
24   Возвращает Slot
27 Возвращает nullptr
```

<a id="sym-878970"></a>

## FDMWidgetSlot::SetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 30 · function

```
void FDMWidgetSlot::SetSlot(FSlotBase * InSlot)
```

AST · строки 30–53

```
32 Если (FSlotBase* ValidSlot = GetSlot())
34   Вызывает ValidSlot->DetachWidget()
37 Вызывает Owner.Reset()
39 Записывает в Slot значение InSlot
41 Если (InSlot)
43   Если (SWidget* SlotOwner = Slot->GetOwnerWidget())
45     Записывает в Owner значение SlotOwner->AsShared()
48   Если (Widget.IsValid())
50     Вызывает Slot->AttachWidget(Widget.ToSharedRef())
```

<a id="sym-878971"></a>

## FDMWidgetSlot::IsValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 55 · function

```
bool FDMWidgetSlot::IsValid() const
```

AST · строки 55–58

```
57 Возвращает !bInvalidated && HasWidget()
```

<a id="sym-878972"></a>

## FDMWidgetSlot::HasBeenInvalidated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 60 · function

```
bool FDMWidgetSlot::HasBeenInvalidated() const
```

AST · строки 60–63

```
62 Возвращает bInvalidated
```

<a id="sym-878973"></a>

## FDMWidgetSlot::Invalidate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 65 · function

```
void FDMWidgetSlot::Invalidate()
```

Выполняет присваивание bInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в bInvalidated значение true
```

<a id="sym-878974"></a>

## FDMWidgetSlot::HasWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 70 · function

```
bool FDMWidgetSlot::HasWidget() const
```

AST · строки 70–73

```
72 Возвращает Widget.IsValid() && Widget != SNullWidget::NullWidget
```

<a id="sym-878975"></a>

## FDMWidgetSlot::ClearWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 75 · function

```
void FDMWidgetSlot::ClearWidget()
```

AST · строки 75–84

```
77 Вызывает Widget.Reset()
78 Записывает в bInvalidated значение true
80 Если (FSlotBase* ValidSlot = GetSlot())
82   Вызывает ValidSlot->DetachWidget()
```

<a id="sym-878976"></a>

## FDMWidgetSlot::FindSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 86 · function

```
FSlotBase * FDMWidgetSlot::FindSlot(const TSharedRef<SWidget> & InParentWidget,int32 InChildSlot) const
```

AST · строки 86–94

```
88 Вызывает ensure(InChildSlot >= 0)
90 Объявляет — FChildren* ParentChildren = InParentWidget->GetChildren();
91 Вызывает ensure(ParentChildren->Num() > InChildSlot)
93 Возвращает &const_cast<FSlotBase&>(ParentChildren->GetSlotAt(InChildSlot))
```

<a id="sym-878977"></a>

## FDMWidgetSlot::AssignWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 96 · function

```
void FDMWidgetSlot::AssignWidget(const TSharedRef<SWidget> & InWidget)
```

AST · строки 96–105

```
98 Записывает в Widget значение InWidget
99 Записывает в bInvalidated значение InWidget == SNullWidget::NullWidget
101 Если (FSlotBase* ValidSlot = GetSlot())
103   Вызывает ValidSlot->AttachWidget(InWidget)
```

<a id="sym-878978"></a>

## FDMWidgetSlot::operator ==

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.cpp, строка 107 · function

```
bool FDMWidgetSlot::operator ==(const TSharedRef<SWidget> & InWidget) const
```

Результат определяет оператор == для левого операнда Widget и правого операнда InWidget.

AST · строки 107–110

```
109 Возвращает Widget == InWidget
```

<a id="sym-878979"></a>

## FDMWidgetSlot::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 16 · prototype

```
FSlotBase * FDMWidgetSlot::GetSlot() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878969)

<a id="sym-878980"></a>

## FDMWidgetSlot::SetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 18 · prototype

```
void FDMWidgetSlot::SetSlot(FSlotBase * InSlot)
```

[Разбор связанной реализации](symbols-0879.md#sym-878970)

<a id="sym-878981"></a>

## FDMWidgetSlot::IsValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 21 · prototype

```
bool FDMWidgetSlot::IsValid() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878971)

Комментарий исходника

```
Returns true if the widget is valid and hasn't been invalidated.
```

<a id="sym-878982"></a>

## FDMWidgetSlot::HasBeenInvalidated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 23 · prototype

```
bool FDMWidgetSlot::HasBeenInvalidated() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878972)

<a id="sym-878983"></a>

## FDMWidgetSlot::Invalidate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 25 · prototype

```
void FDMWidgetSlot::Invalidate()
```

[Разбор связанной реализации](symbols-0879.md#sym-878973)

<a id="sym-878984"></a>

## FDMWidgetSlot::HasWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 28 · prototype

```
bool FDMWidgetSlot::HasWidget() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878974)

Комментарий исходника

```
Will return true even if the widget is invalidated.
```

<a id="sym-878985"></a>

## FDMWidgetSlot::ClearWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 30 · prototype

```
void FDMWidgetSlot::ClearWidget()
```

[Разбор связанной реализации](symbols-0879.md#sym-878975)

<a id="sym-878986"></a>

## FDMWidgetSlot::operator ==

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 32 · prototype

```
bool FDMWidgetSlot::operator ==(const TSharedRef<SWidget> & InWidget) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878978)

<a id="sym-878987"></a>

## FDMWidgetSlot::FDMWidgetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 40 · prototype

```
FDMWidgetSlot::FDMWidgetSlot()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878988"></a>

## FDMWidgetSlot::FDMWidgetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 41 · prototype

```
FDMWidgetSlot::FDMWidgetSlot(FSlotBase * InSlot,const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878968)

<a id="sym-878989"></a>

## FDMWidgetSlot::FindSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 43 · prototype

```
FSlotBase * FDMWidgetSlot::FindSlot(const TSharedRef<SWidget> & InParentWidget,int32 InChildSlot) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878976)

<a id="sym-878990"></a>

## FDMWidgetSlot::AssignWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 45 · prototype

```
void FDMWidgetSlot::AssignWidget(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878977)

<a id="sym-878991"></a>

## TDMWidgetSlot::TDMWidgetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 53 · prototype

```
TDMWidgetSlot::TDMWidgetSlot()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-878992"></a>

## TDMWidgetSlot::TDMWidgetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 55 · function

```
TDMWidgetSlot::TDMWidgetSlot(FSlotBase * InSlot,const TSharedRef<FWidgetType> & InWidget)
```

AST · строки 55–58

```
56 Инициализирует — : FDMWidgetSlot(InSlot, InWidget)
57 Пустое тело функции.
```

<a id="sym-878993"></a>

## TDMWidgetSlot::TDMWidgetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 60 · function

```
TDMWidgetSlot::TDMWidgetSlot(const TSharedRef<SWidget> & InParentWidget,int32 InChildSlot,const TSharedRef<FWidgetType> & InWidget)
```

AST · строки 60–63

```
61 Инициализирует — : FDMWidgetSlot(FindSlot(InParentWidget, InChildSlot), InWidget)
62 Пустое тело функции.
```

<a id="sym-878994"></a>

## TDMWidgetSlot::operator <<

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 65 · function

```
void TDMWidgetSlot::operator <<(const TSharedRef<FWidgetType> & InWidget)
```

Передаёт управление AssignWidget с аргументами InWidget. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает AssignWidget(InWidget)
```

<a id="sym-878995"></a>

## TDMWidgetSlot::operator &

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 70 · function

```
TSharedPtr<FWidgetType> TDMWidgetSlot::operator &() const
```

AST · строки 70–73

```
72 Возвращает StaticCastSharedPtr<FWidgetType>(Widget)
```

<a id="sym-878996"></a>

## TDMWidgetSlot::operator *

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 75 · function

```
TSharedRef<FWidgetType> TDMWidgetSlot::operator *() const
```

AST · строки 75–78

```
77 Возвращает StaticCastSharedPtr<FWidgetType>(Widget).ToSharedRef()
```

<a id="sym-878997"></a>

## TDMWidgetSlot::operator ->

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DMWidgetSlot.h, строка 80 · function

```
FWidgetType * TDMWidgetSlot::operator ->() const
```

AST · строки 80–83

```
82 Возвращает &*StaticCastSharedPtr<FWidgetType>(Widget)
```

<a id="sym-878998"></a>

## UDynamicMaterialInstanceThumbnailRenderer::Draw

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailRenderer.cpp, строка 20 · function

```
void UDynamicMaterialInstanceThumbnailRenderer::Draw(UObject * InObject,int32 InX,int32 InY,uint32 InWidth,uint32 InHeight,FRenderTarget * InRenderTarget,FCanvas * InCanvas,bool bInAdditionalViewFamily)
```

AST · строки 20–55

```
23 Объявляет — UDynamicMaterialInstance* MaterialInstance = Cast<UDynamicMaterialInstance>(InObject);
25 Если (IsValid(MaterialInstance))
27   Если (ThumbnailScene == nullptr || ensure(ThumbnailScene->GetWorld() != nullptr) == false)
29     Если (ThumbnailScene)
31       Вызывает FlushRenderingCommands()
32       Операция — delete ThumbnailScene
35     Записывает в ThumbnailScene значение new FDynamicMaterialInstanceThumbnailScene()
38   Вызывает ThumbnailScene->SetDynamicMaterialInstance(MaterialInstance)
39   Вызывает ThumbnailScene->GetScene()->UpdateSpeedTreeWind(0.0)
41   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(InRenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bInAdditionalViewFamily));
45   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
46   Вызывает ViewFamily.EngineShowFlags.SetSeparateTranslucency(false)
47   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
48   Записывает в ViewFamily.EngineShowFlags.AntiAliasing значение 0
50   Вызывает RenderViewFamily(InCanvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, InX, InY, InWidth, InHeight))
52   Вызывает ThumbnailScene->SetDynamicMaterialInstance(nullptr)
53   Вызывает ThumbnailScene->SetStaticMesh(nullptr)
```

<a id="sym-878999"></a>

## UDynamicMaterialInstanceThumbnailRenderer::CanVisualizeAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailRenderer.cpp, строка 57 · function

```
bool UDynamicMaterialInstanceThumbnailRenderer::CanVisualizeAsset(UObject * InObject)
```

AST · строки 57–60

```
59 Возвращает IsValid(InObject) && InObject->IsA<UDynamicMaterialInstance>()
```

<a id="sym-879000"></a>

## UDynamicMaterialInstanceThumbnailRenderer::BeginDestroy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailRenderer.cpp, строка 62 · function

```
void UDynamicMaterialInstanceThumbnailRenderer::BeginDestroy()
```

AST · строки 62–71

```
64 Если (ThumbnailScene != nullptr)
66   Операция — delete ThumbnailScene
67   Записывает в ThumbnailScene значение nullptr
70 Вызывает Super::BeginDestroy()
```

